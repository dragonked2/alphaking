"""Convert background CC0 roster GLBs into compact textured native mesh clips.
For the player and NPCs use bake_courier.mjs and bake_villagers.mjs.

Development-only tool: pip install numpy pillow. Runtime has no Python dependency.
Run: python tools/bake_humans.py INPUT_GLB_DIR assets [raider]
"""
import io
import json
from pathlib import Path
import struct
import sys

import numpy as np
from PIL import Image

SIZES = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}
TYPES = {5121: "u1", 5123: "<u2", 5125: "<u4", 5126: "<f4"}
CLIPS = [("Idle", 1), ("Walk", 8), ("Sword slash", 6), ("Hit reaction", 3)]


def read_glb(path):
    blob = path.read_bytes()
    magic, version, total = struct.unpack_from("<4sII", blob)
    assert (magic, version, total) == (b"glTF", 2, len(blob))
    length, tag = struct.unpack_from("<I4s", blob, 12)
    assert tag == b"JSON"
    g = json.loads(blob[20 : 20 + length])
    binary = memoryview(blob)[28 + length :]
    return g, binary


def matrix(q, t, s):
    x, y, z, w = q
    out = np.array(
        [
            [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w), t[0]],
            [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w), t[1]],
            [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y), t[2]],
            [0, 0, 0, 1],
        ]
    )
    out[:3, :3] *= np.asarray(s)[None, :]
    return out


def bake(path, out):
    g, blob = read_glb(path)
    selected = CLIPS

    def view(i):
        v = g["bufferViews"][i]
        o = v.get("byteOffset", 0)
        return blob[o : o + v["byteLength"]]

    def acc(i):
        a = g["accessors"][i]
        assert "sparse" not in a and "byteStride" not in g["bufferViews"][a["bufferView"]]
        width = SIZES[a["type"]]
        return np.frombuffer(view(a["bufferView"]), TYPES[a["componentType"]],
                             a["count"] * width, a.get("byteOffset", 0)).reshape(-1, width)

    skin = g["skins"][0]
    invbind = acc(skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
    nodes = g["nodes"]
    parents = {j: i for i, n in enumerate(nodes) for j in n.get("children", ())}
    primitives = g["meshes"][0]["primitives"]
    attrs = primitives[0]["attributes"]
    base = acc(attrs["POSITION"])
    norm = acc(attrs["NORMAL"])
    uv = acc(attrs["TEXCOORD_0"])
    weights = acc(attrs["WEIGHTS_0"])
    joints = acc(attrs["JOINTS_0"]).astype(int)
    homo = np.column_stack([base, np.ones(len(base))])
    atlas = Image.new("RGB", (1024, 1024), "#ffffff")
    color = np.empty((len(base), 4), dtype="u1")
    color[:] = (255, 255, 255, 255)
    coords = np.zeros((len(base), 2))
    faces = []
    tile = 256
    kept = 0
    light = np.maximum(0, norm @ np.array([0.38, 0.79, 0.49]))
    for prim in primitives:
        mat = g["materials"][prim["material"]]
        if mat["name"] in {"Skin details", "Eyebrows", "Eyelashes"}:
            continue
        index = acc(prim["indices"]).flatten()
        used = np.unique(index)
        pbr = mat["pbrMetallicRoughness"]
        diffuse = pbr.get("baseColorTexture")
        color_factor = np.array(pbr.get("baseColorFactor", [1, 1, 1, 1]))[:3] ** (1 / 2.2)
        base_x = (kept % 4) * tile
        base_y = (kept // 4) * tile
        assert kept < 16
        if diffuse:
            img_index = g["textures"][diffuse["index"]]["source"]
            im = Image.open(io.BytesIO(view(g["images"][img_index]["bufferView"]))).convert("RGB")
            atlas.paste(im.resize((tile, tile), Image.Resampling.LANCZOS), (base_x, base_y))
        uu = uv[used].copy()
        for axis in (0,1):
            # Keep UV seams at 1 without wrapping pixels into the next atlas tile.
            values=uu[:,axis]
            uu[:,axis] = np.where((values>=0)&(values<=1),values,np.mod(values,1))
        coords[used] = (uu * (tile-2) + [base_x+1, base_y+1]) / 1024.
        color[used, :3] = np.clip((0.66 + 0.34*light[used,None]) * color_factor * 255, 0, 255).astype("u1")
        kept += 1
        faces.append(index)
    combined = np.concatenate(faces)
    used = np.unique(combined)
    slices = []
    for offset in range(0, len(combined), 3600):
        idx = combined[offset:offset + 3600]
        ids, local = np.unique(idx,return_inverse=True)
        slices.append((ids, local.astype("<u2")))
    atlas.save(out / f"{path.stem}-atlas.jpg", quality=87, optimize=True)

    def sample(animation, tick):
        tree = [dict(rotation=n.get("rotation", [0, 0, 0, 1]),
                     translation=n.get("translation", [0, 0, 0]),
                     scale=n.get("scale", [1, 1, 1])) for n in nodes]
        for chan in animation["channels"]:
            sampler = animation["samplers"][chan["sampler"]]
            times = acc(sampler["input"]).flatten()
            data = acc(sampler["output"])
            hi = int(np.searchsorted(times, tick, side="right"))
            if hi == 0: value = data[0]
            elif hi >= len(times): value = data[-1]
            else:
                lo = hi-1
                t = (tick-times[lo])/(times[hi]-times[lo])
                a, b = data[lo], data[hi]
                if chan["target"]["path"]=="rotation" and a @ b<0: b=-b
                value = a*(1.-t)+b*t
            if chan["target"]["path"]=="rotation": value = value/np.linalg.norm(value)
            tree[chan["target"]["node"]][chan["target"]["path"]] = value
        cache = {}
        def glob(i):
            if i not in cache:
                n = tree[i]
                m = matrix(n["rotation"], n["translation"], n["scale"])
                cache[i] = glob(parents[i]) @ m if i in parents else m
            return cache[i]
        transforms = np.asarray([glob(j) for j in skin["joints"]]) @ invbind
        p = np.einsum("nvij,nj->nvi", transforms[joints], homo)
        xyz = (p * weights[:,:,None]).sum(axis=1)[:,:3] * 25.
        xyz[:,1] -= np.min(xyz[used,1])
        return xyz

    clips = {a["name"]: a for a in g["animations"]}
    with (out / f"{path.stem}.vam").open("wb") as stream:
        stream.write(struct.pack("<4sHH", b"VAM1", sum(n for _,n in selected), len(slices)))
        for ids, idx in slices:
            stream.write(struct.pack("<HH", len(ids), len(idx)))
            stream.write(np.round(coords[ids]*65535.).astype("<u2").tobytes())
            stream.write(color[ids].tobytes())
            stream.write(idx.tobytes())
        for name,n in selected:
            clip = clips[name]
            length = max(float(acc(s["input"])[-1,0]) for s in clip["samplers"])
            for i in range(n):
                t=length*(i/n if n>1 else .32)
                xyz=sample(clip,t)
                for ids,_ in slices:
                    stream.write(np.clip(np.round(xyz[ids]*128.),-32768,32767).astype("<i2").tobytes())
    print(path.stem, len(used), "vertices,", len(combined)//3, "triangles,", len(slices), "chunks")


if __name__ == "__main__":
    src, out = map(Path, sys.argv[1:3])
    out.mkdir(parents=True, exist_ok=True)
    for name in sys.argv[3:] or ("raider",):
        if name not in ("raider",):
            raise SystemExit("Expected raider")
        bake(src / f"{name}.glb", out)

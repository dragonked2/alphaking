"""Bake two Poly Haven rocks into bounded, UV-preserving static meshes.

Usage: python tools/bake_rocks.py asset.gltf asset.bin diffuse.jpg assets/
Requires NumPy and Pillow only during asset preparation.
"""
import json
from pathlib import Path
import struct
import sys

import numpy as np
from PIL import Image

gltf, binary, diffuse, output=map(Path,sys.argv[1:])
g=json.loads(gltf.read_text())
blob=binary.read_bytes()
output.mkdir(parents=True,exist_ok=True)
Image.open(diffuse).convert("RGB").resize((768,768),Image.Resampling.LANCZOS).save(output/"river-stones.jpg", quality=87,optimize=True)

def data(index):
    a=g["accessors"][index]
    view=g["bufferViews"][a["bufferView"]]
    assert "byteStride" not in view
    dtype={5126:"<f4",5125:"<u4",5123:"<u2"}[a["componentType"]]
    width={"SCALAR":1,"VEC2":2,"VEC3":3}[a["type"]]
    return np.frombuffer(blob,dtype=dtype,count=a["count"]*width,
                         offset=view.get("byteOffset",0)+a.get("byteOffset",0)).reshape(-1,width)

def baked(p,quality):
    pos=data(p["attributes"]["POSITION"]).copy()
    norm=data(p["attributes"]["NORMAL"])
    uv=data(p["attributes"]["TEXCOORD_0"])
    idx=data(p["indices"]).astype(np.int32).reshape(-1,3)
    low=pos.min(axis=0);high=pos.max(axis=0)
    pos=(pos-np.array([(low[0]+high[0])/2,low[1],(low[2]+high[2])/2]))/max(high[0]-low[0],high[2]-low[2])
    features=np.concatenate([np.floor((pos+.52)*quality),np.floor(uv*quality*.62)],axis=1)
    _,unique,inverse=np.unique(features.astype(np.int32),axis=0,return_index=True,return_inverse=True)
    v=np.column_stack([pos[unique],norm[unique],uv[unique]])
    idx=inverse[idx]
    idx=idx[(idx[:,0]!=idx[:,1])&(idx[:,0]!=idx[:,2])&(idx[:,1]!=idx[:,2])]
    _,keep=np.unique(np.sort(idx,axis=1),axis=0,return_index=True)
    idx=idx[np.sort(keep)].reshape(-1)
    chunks=[]
    for start in range(0,len(idx),2700):
        sl=idx[start:start+2700]
        ids,local=np.unique(sl,return_inverse=True)
        chunks.append((v[ids].astype("<f4"),local.astype("<u2")))
    return chunks, len(idx)//3

with (output/"river-stones.vrm").open("wb") as f:
    f.write(struct.pack("<4sH",b"VRM1",4))
    for mesh_id in (0,1):
        for detail in (28,13):
            chunks,tri=baked(g["meshes"][mesh_id]["primitives"][0],detail)
            print(mesh_id,detail,tri,"triangles")
            f.write(struct.pack("<H",len(chunks)))
            for verts,indices in chunks:
                f.write(struct.pack("<HH",len(verts),len(indices)))
                f.write(verts.tobytes())
                f.write(indices.tobytes())

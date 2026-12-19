// Developer-only native material baker. With the pinned Ara checkout described in
// tools/courier.md including its public packs and npm ci, run from the game root:
// node tools/bake_faces.mjs "$ARA" assets
//
// All four diffuse textures below are from MakeHuman (CC0 1.0, Sep 2020) via
// Ara's public/assets/textures, commit 3d78dcad462feeeb64db7fe667a7c34105a10a45.
// See scripts/ASSETS_LICENSE.txt in that checkout. No third-party game content.
// The faces are UV tiles, not portraits. The actual animated courier rig still
// generates every portrait, cornea, skin normal, brow, blink and shadow.
import { createRequire } from "node:module";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve, join } from "node:path";
import assert from "node:assert/strict";
const [ara, out = "assets"] = process.argv.slice(2);
const sharp = createRequire(resolve(ara, "package.json"))("sharp");
const sources = [
  ["skin_young_asian_male.jpg", "23d0496c7894c7add36bcb96bbb7d597503efa878042125623523f3d42c1f192"],
  ["skin_young_asian_female.jpg", "e17ba0a86f4a2c37f118dcf00a272da614109eae4ff1a337260a07d8f89f5314"],
  ["skin_old_asian_male.jpg", "717459767f01143bd8e87de2ba4f3c10b71b988d2209ac9aae20ea57a3664dc5"],
  ["skin_middleage_asian_male.jpg", "5821e455c9703031039f59c582ea1f444012b71e893b7e91f5439a8aa11fabd0"],
];
const faces = [];
for (const [name, hash] of sources) {
  const file = readFileSync(join(ara, "public/assets/textures", name));
  assert.equal(createHash("sha256").update(file).digest("hex"), hash, name);
  const patch = await sharp(file).extract({left:1536,top:800,width:512,height:512})
    .removeAlpha().raw().toBuffer();
  faces.push(patch);
}
const raw = {width:512,height:512,channels:3};
const slab = Buffer.alloc(512*1536*3);
let seed = 0x5ce71e;
const rand = () => {
  seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return seed/4294967296;
};
const bell = x => Math.exp(-x*x);
const clamp = v => Math.min(1,Math.max(0,v));
for (let s=0;s<3;s++) {
  const src = faces[s];
  if (s===2) {
    for (let i=0;i<src.length;i++) src[i]=Math.round(.55*src[i]+.45*faces[3][i]);
  }
  const diffuse = await sharp(src,{raw}).blur(3.6).raw().toBuffer();
  for (let i=0;i<512*512;i++) {
    // MakeHuman's face UV island is rotated: horizontal texels run from
    // forehead towards chin, vertical texels from one temple to the other.
    const u=i%512, v=Math.floor(i/512)-258, x=Math.abs(v);
    const around=(a,b,rx,ry)=>bell((u-a)/ry)*bell((x-b)/rx);
    const lip=around(325,0,46,22);
    const crease=around(326,0,38,3.1);
    const lid=around(177,73,38,12);
    const cheek=around(242,102,47,26);
    const underEye=around(201,75,46,10);
    const bridge=around(213,0,13,32);
    const nose=around(248,0,30,14);
    const beard=(1-lip)*clamp(around(371,40,98,55)+around(315,137,60,78)
      +.87*around(301,26,31,14)+.63*around(255,163,37,63))*[.40,.00,.87][s];
    // Local pigment and very short, irregular facial hairs stay fixed to
    // the skin through movement. All processing is offline and deterministic.
    const contrast=1+.077*bridge-.093*underEye-.104*lid-.045*lip-.18*crease;
    const pore=(rand()+rand()+rand()-1.5)*(9+6*cheek);
    const hair=beard*(.085+.53*(rand()<.20?rand():0));
    const freckle=cheek*(rand()<.029?.16*rand():0);
    const pigment=[6*cheek+6*nose,-3*cheek-6*nose,2*cheek-2*nose];
    const y=.30*src[3*i]+.55*src[3*i+1]+.15*src[3*i+2];
    for (let ch=0;ch<3;ch++) {
      const idx=3*i+ch;
      const age=s===2?.20:.10;
      let c=src[idx]+(y-src[idx])*(age+.18*lip);
      c+=.69*(src[idx]-diffuse[idx])+pigment[ch]+pore;
      // The source includes painted teeth. This rig has a closed mouth.
      c+=clamp((y-120)/38)*clamp(crease*1.5)*([91,54,44][ch]-c);
      if (s===2) {
        const whiskers=around(303+.22*x,27,30,8)+around(338,53,9,21)+around(387,0,54,27);
        c*=1-.46*clamp(whiskers)*(.6+rand()*.8);
      }
      const value=(c*contrast+[0,2,5][ch])*(1-hair-freckle);
      slab[s*src.length+idx]=Math.round(clamp(value/255)*255);
    }
  }
}
await sharp(slab,{raw:{...raw,height:1536}}).jpeg({quality:93,chromaSubsampling:"4:4:4"})
  .toFile(join(out,"courier-faces.jpg"));

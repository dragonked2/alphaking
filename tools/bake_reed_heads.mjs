// Optional development bake, from the game root:
// node tools/bake_reed_heads.mjs "$ARA" staging assets
// Same pinned Ara checkout and CC0 packs as tools/courier.md. Never shipped to clients as GLBs.
import {createRequire} from "node:module";
import {readFileSync, writeFileSync, mkdirSync} from "node:fs";
import {execFileSync} from "node:child_process";
import {resolve, join} from "node:path";
import {pathToFileURL} from "node:url";
import assert from "node:assert/strict";
const [ara, staging, output="assets"]=process.argv.slice(2);
const req=createRequire(resolve(ara,"package.json"));
const sharp=req("sharp");
const {MeshoptSimplifier:opt}=await import(pathToFileURL(req.resolve("meshoptimizer")).href);
await opt.ready;

const profiles=[
  {name:"cutter",seed:31,age:.39,weight:.43,muscle:.68,hair:"short04",facialHair:"stubble"},
  {name:"lancer",seed:37,age:.70,weight:.68,muscle:.83,hair:"rehmanpolanski_hair_bun_brown",facialHair:"full_beard"},
  {name:"sapper",seed:53,age:.51,weight:.46,muscle:.54,hair:"ponytail01",gender:0,eyebrows:"eyebrow011"}
];
function exportHead(profile){
  const params=join(staging,profile.name+".json");
  writeFileSync(params,JSON.stringify({asian:.88,african:.03,caucasian:.09,
    eyes:"darkbrown",eyebrows:"eyebrow003",beardColor:"#362825",outfit:"none",top:"tunic",
    bottom:"trousers",shoes:"shoes04",rig:"game",detail:"medium",restPose:"A",...profile}));
  execFileSync(process.execPath,["--import",resolve(ara,"node_modules/tsx/dist/loader.mjs"),
    resolve(ara,"scripts/export-cli.ts"),"--params",params,"--formats","glb","--out",staging],
    {stdio:"inherit"});
}
mkdirSync(staging,{recursive:true});
for(const p of profiles)exportHead(p);

const blob=Buffer.alloc(1<<20);
let offset=blob.write("VHD1");
const put=n=>{offset=blob.writeUInt16LE(n,offset)};
const point=n=>{offset=blob.writeInt16LE(Math.round(n*1024),offset)};
const unit=n=>{offset=blob.writeUInt8(Math.round(127+127*n),offset)};
const width=1152,height=768,layers=[];
const tex=(coord,at,size,dim)=>put(Math.round(65535*(at+2+Math.min(1,Math.max(0,coord))*(size-4))/dim));
for(const [order,p] of profiles.entries()){
  const file=readFileSync(join(staging,p.name+".glb"));
  const len=file.readUInt32LE(12),doc=JSON.parse(file.toString("utf8",20,20+len)),bin=file.subarray(28+len);
  const view=i=>{
    const {byteOffset:start=0,byteLength:n,byteStride}=doc.bufferViews[i];
    assert(!byteStride);
    return bin.subarray(start,start+n);
  };
  const acc=i=>{
    const a=doc.accessors[i],buf=view(a.bufferView);
    const T={5121:Uint8Array,5123:Uint16Array,5125:Uint32Array,5126:Float32Array}[a.componentType];
    return new T(buf.buffer,buf.byteOffset+(a.byteOffset??0),a.count*({SCALAR:1,VEC2:2,VEC3:3}[a.type]));
  };
  const prim=doc.meshes[0].primitives;
  const attr=prim[0].attributes,pos=acc(attr.POSITION),normal=acc(attr.NORMAL),uv=acc(attr.TEXCOORD_0);
  const eyes=acc(prim.find(t=>doc.materials[t.material].name==="Eyes").indices);
  const mid=k=>eyes.reduce((s,i)=>s+pos[3*i+k],0)*24/eyes.length;
  const eye=mid(1),z=mid(2)-1.78;
  // Independently posed, resting at eye height. Collar covers the neck seam.
  const tiles={
    Skin:[order*384,0,384,1850,680],Hair:[order*256,384,256,880,360],
    Eyes:[768,384,192,196,90],Beard:[960,384,192,660,228],
    Eyebrows:[order*128,640,128,108,54],Eyelashes:[384,640,128,72,0]
  };
  put(prim.filter(t=>doc.materials[t.material].name in tiles).length);
  for(const t of prim){
    const mat=doc.materials[t.material], key=mat.name;
    if(!(key in tiles))continue;
    const [left,top,size,hi,low]=tiles[key];
    const texId=mat.pbrMetallicRoughness.baseColorTexture.index;
    if(!layers.some(l=>l.left===left&&l.top===top)){
      const src=doc.images[doc.textures[texId].source];
      const input=await sharp(view(src.bufferView)).resize(size,size).ensureAlpha().png().toBuffer();
      layers.push({left,top,input});
    }
    const idx=Uint32Array.from(acc(t.indices));
    const original=key==="Skin"?idx.filter((_,i)=>{
      const v=idx[3*Math.floor(i/3)];
      return 24*pos[3*v+1]>eye-3.7;
    }):idx;
    put(Object.keys(tiles).indexOf(key));
    for(const n of [hi,low]){
      const ind=key==="Beard"?original.filter((_,i)=>Math.floor(i/18)%(n===hi?27:78)===0):
        !n?[]:opt.simplifyWithAttributes(original,pos,3,normal,3,[.005,.005,.005],null,n*3,.20,
          ["Sparse","Permissive","Regularize"])[0];
      const table=new Map([...new Set(ind)].map((v,i)=>[v,i]));
      put(table.size); put(ind.length);
      for(const i of table.keys()){
        point(pos[3*i]*24);point(pos[3*i+1]*24-eye);point(pos[3*i+2]*24-z);
        for(let k=0;k<3;k++)unit(normal[3*i+k]);
        tex(uv[2*i],left,size,width);
        tex(uv[2*i+1],top,size,height);
      }
      for(const i of ind)put(table.get(i));
      console.log(p.name,key,n,table.size,ind.length/3);
    }
  }
}
const sheet=await sharp({create:{width,height,channels:4,background:"#00000000"}})
  .composite(layers).png().toBuffer();
await sharp(sheet).removeAlpha().jpeg({quality:91}).toFile(join(output,"reed-heads.jpg"));
await sharp(sheet).extractChannel(3).png({compressionLevel:9}).toFile(join(output,"reed-heads.png"));
writeFileSync(join(output,"reed-heads.vhd"),blob.subarray(0,offset));

// Rebuild the courier's native rig (VHR1). Development only, not a game dependency.
// See tools/courier.md for the source revision, GLB recipe and texture credits.
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve, join } from "node:path";
import assert from "node:assert/strict";
const [gen, model, output="assets"] = process.argv.slice(2);
const require = createRequire(resolve(gen, "package.json"));
const sharp = require("sharp");
const { MeshoptSimplifier: simplify } = await import(
  pathToFileURL(require.resolve("meshoptimizer")).href);
await simplify.ready;
const glb = readFileSync(model);
assert.equal(glb.toString("ascii", 0, 4), "glTF");
const length = glb.readUInt32LE(12);
const doc = JSON.parse(glb.toString("utf8",20,20+length));
const bin = glb.subarray(28 + length);
function view(i) {
  const {byteOffset:o=0,byteLength:n,byteStride}=doc.bufferViews[i];
  assert.equal(byteStride,undefined);
  return bin.subarray(o,o+n);
}
function acc(i) {
  const a=doc.accessors[i], bytes=view(a.bufferView);
  const T={5121:Uint8Array,5123:Uint16Array,5125:Uint32Array,5126:Float32Array}[a.componentType];
  const size={SCALAR:1,VEC2:2,VEC3:3,VEC4:4,MAT4:16}[a.type];
  assert(!a.sparse);
  return new T(bytes.buffer,bytes.byteOffset+(a.byteOffset??0),a.count*size);
}
// Keep the source alpha cutouts (eyebrows, lashes, hair) separate from JPEG.
const tiles={
  Skin:[0,0,1024], Hair:[0,1024,512], Shoes:[512,1024,512], Eyes:[0,1536,384],
  Eyebrows:[384,1536,256], Eyelashes:[640,1536,256],
};
const layers=[];
for(const m of doc.materials) {
  if (!tiles[m.name]) continue;
  const [left,top,sz]=tiles[m.name];
  const tex=doc.textures[m.pbrMetallicRoughness.baseColorTexture.index];
  const bytes=view(doc.images[tex.source].bufferView);
  const input=await sharp(bytes).resize(sz,sz).ensureAlpha().png().toBuffer();
  layers.push({input,left,top});
}
const combined=await sharp({create:{width:1024,height:2048,channels:4,background:"#00000000"}})
  .composite(layers).png().toBuffer();
await sharp(combined).removeAlpha().jpeg({quality:88}).toFile(join(output,"courier.jpg"));
await sharp(combined).extractChannel(3).threshold(85).png({palette:true,colours:2})
  .toFile(join(output,"courier-mask.png"));

// Positions, normals and four matching skin weights share one compact bind mesh
// for both LODs. Keep the rig hierarchical so blending never collapses limbs.
const out=Buffer.alloc(8<<20);
let off=0;
function u8(n){off=out.writeUInt8(n,off)}
function u16(n){off=out.writeUInt16LE(n,off)}
function i16(n){off=out.writeInt16LE(Math.round(n),off)}
function f32(n){assert(Number.isFinite(n));off=out.writeFloatLE(n,off)}
const rig=doc.skins[0], inv=acc(rig.inverseBindMatrices);
const names=rig.joints.map(i=>doc.nodes[i].name);
const joint=(name)=>{const j=names.indexOf(name);assert(j>=0);return j;};
const clips=[["Idle",4],["Run",1],["Sword slash",1],["Sword block",2],["Hit reaction",1],["Crouch idle",6]];
off+=out.write("VHR1",off);
u8(rig.joints.length);u8(clips.length);
for(const name of ["HeadTop_End","Spine2","Hips","WeaponR","LeftArm","RightArm","LeftLeg","RightLeg","LeftFoot","RightFoot"])u8(joint(name));
for(const [idx,j] of rig.joints.entries()){
  const parent=rig.joints.findIndex(p=>doc.nodes[p].children?.includes(j));
  assert(parent<idx && (idx===0||parent>=0));
  u8(parent+1);
  for(const v of doc.nodes[j].translation??[0,0,0]) f32(v);
  for(const v of inv.subarray(idx*16,idx*16+16))f32(v);
}
for(const [name,step] of clips){
  const clip=doc.animations.find(x=>x.name===name);
  const rots=[], ts=acc(clip.samplers[0].input);
  let root;
  for(const c of clip.channels){
    const s=clip.samplers[c.sampler], ix=rig.joints.indexOf(c.target.node);
    assert.deepEqual(acc(s.input),ts);
    if(c.target.path==="rotation")rots[ix]=acc(s.output);
    else {assert.equal(c.target.path,"translation"); assert.equal(ix,0); root=acc(s.output);}
  }
  const n=Math.ceil((ts.length-1)/step)+1;
  u16(n); f32(ts.at(-1));
  for(let k=0;k<n;k++){
    const tick=Math.round(k*(ts.length-1)/(n-1));
    for(const v of root.subarray(3*tick,3*tick+3))f32(v);
    for(const r of rots) for(const v of r.subarray(4*tick,4*tick+4))i16(v*32767);
  }
}

const primitives=doc.meshes[0].primitives;
const attrs=primitives[0].attributes;
const pos=acc(attrs.POSITION), norm=acc(attrs.NORMAL), uv=acc(attrs.TEXCOORD_0);
const weights=acc(attrs.WEIGHTS_0), joints=acc(attrs.JOINTS_0);
const budgets={
  Skin:[8000,2600],Eyes:[700,260],Eyebrows:[192,88],Eyelashes:[190,65],
  Shoes:[1190,380],Hair:[1980,850],Outfit:[5300,2520],
};
const materialId={Skin:0,Eyes:1,Eyebrows:2,Eyelashes:3,Shoes:4,Hair:5,Outfit:6};
const parts=[];
for(const p of primitives){
  assert.deepEqual(p.attributes,attrs);
  const name=doc.materials[p.material].name;
  const indices=Uint32Array.from(acc(p.indices));
  const hiLo=budgets[name].map(target=>{
    if(target*3>=indices.length)return indices;
    const [result]=simplify.simplifyWithAttributes(indices,pos,3,norm,3,
       [.006,.006,.006],null,target*3,.12,["Sparse","Permissive","Regularize"]);
    return result;
  });
  const ids=Array.from(new Set([...hiLo[0],...hiLo[1]]));
  const remap=new Map(ids.map((a,i)=>[a,i]));
  const [x,y,s]=tiles[name]??[0,0,0];
  const bind=ids.map((id)=>{
    const v=Array.from(pos.subarray(id*3,id*3+3));
    const n=norm.subarray(id*3,id*3+3);
    let [u,w]=uv.subarray(id*2,id*2+2);
    const j=Array.from(joints.subarray(id*4,id*4+4));
    const wt=Array.from(weights.subarray(id*4,id*4+4),x=>Math.round(x*255));
    wt[0]+=255-wt.reduce((a,b)=>a+b);
    let tag=materialId[name];
    if(name==="Outfit"){
      // These are distinct, unwelded UV islands of the fitted crossover robe.
      // Separate the edge binding, cuffs and knot from the larger woven panels.
      if(w<.024)tag=7;
      else if(w<.049&&u<.51)tag=8;
      else if(u>.58&&u<.62)tag=9;
      if(v[1]<.88){
        // Hiking hem ends above the boot. Limit leg influence on the hanging
        // centre panel to prevent the fabric being pulled across both shins.
        const t=1-v[1]/.88;
        v[1]+=.295*t;
        v[0]*=1-.06*t;
        const lead=v[0]>0?joint("LeftUpLeg"):joint("RightUpLeg");
        const shin=v[0]>0?joint("LeftLeg"):joint("RightLeg");
        const side=Math.min(1,Math.abs(v[0])/.14);
        const leg=Math.min(1,t*6)*(.22+.71*side);
        const knee=Math.max(0,Math.min(.76,(.55-v[1])/.39));
        j.splice(0,4,0,lead,shin,0);
        wt[1]=Math.round(255*leg*(1-knee));
        wt[2]=Math.round(255*leg*knee);
        wt[0]=255-wt[1]-wt[2];wt[3]=0;
      }
    }else{
      u=(x+1+u*(s-2))/1024;w=(y+1+w*(s-2))/2048;
    }
    return {v,n,u,w,j,wt,tag};
  });
  parts.push({name,bind,idx:hiLo.map(list=>list.map(i=>remap.get(i)))});
}
// Laced calf gaiters bridge the ankle boot to the shortened hem. Each side
// follows its own shin and fades onto its thigh at the knee, not a world axis.
for (const side of [-1,1]){
  const shin=joint(side>0?"LeftLeg":"RightLeg");
  const thigh=joint(side>0?"LeftUpLeg":"RightUpLeg");
  const rings=[[.095,.046,10],[.132,.048,10],[.175,.050,11],[.184,.052,10],
    [.229,.053,10],[.285,.061,11],[.302,.064,10],[.346,.064,10],[.365,.066,11],
    [.372,.064,10],[.408,.047,10],[.433,.034,10]];
  const bind=[],idx=[[],[]];
  for (const [y,r,tag] of rings)for(let k=0;k<12;k++){
    const a=k*Math.PI/6, c=Math.cos(a),s=Math.sin(a);
    const v=[side*(.191-.095*y)+r*c,y,.012+r*s];
    const thighW=Math.round(255*Math.max(0,Math.min(1,(y-.412)/.145)));
    bind.push({v,n:[c,0,s],u:0,w:0,j:[shin,thigh,0,0],wt:[255-thighW,thighW,0,0],tag});
  }
  for (const [lod,step] of [1,2].entries()) for(let i=0;i<rings.length-1;i++)
    for(let k=0;k<12;k+=step){
      const a=i*12+k,b=i*12+(k+step)%12;
      idx[lod].push(a,a+12,b,b,a+12,b+12);
    }
  parts.push({name:"Gaiter",bind,idx});
}
// Layer the courier's own fitted, weighted clothes over the Ara base. The
// three sculpted layers use different widths and follow the spine in motion.
const kit={name:"Courier kit",bind:[],idx:[[],[]]};
const tau=2*Math.PI;
const unit=v=>v.map(x=>x/(Math.hypot(...v)||1));
const minus=(a,b)=>a.map((v,i)=>v-b[i]);
function addPoint(v,n,u,w,mat,kind="spine"){
  const [x,y,z]=v;
  let j,wt;
  if(kind==="spine"){
    const a=Math.max(0,Math.min(1,(y-.91)*6)),b=Math.max(0,Math.min(1,(y-1.04)*6));
    const chest=Math.round(b*255),waist=Math.round((a-b)*255);
    j=[joint("Hips"),joint("Spine"),joint("Spine2"),0];
    wt=[255-waist-chest,waist,chest,0];
  }else{
    j=[joint(kind),0,0,0];wt=[255,0,0,0];
  }
  const tile=mat%4;
  kit.bind.push({v,n,u:(tile%2)*.5+.02+u*.46,w:Math.floor(tile/2)*.5+.02+w*.46,
    j,wt,tag:12+mat});
}
// A closed, tapered series of sections. The fourth side of the last section
// uses a duplicated first column, so no triangle ever interpolates across a seam.
function loft(rings,mat,warp=(p)=>p,n=24,kind="spine",detail=false){
  const start=kit.bind.length;
  const at=(i,a)=>{
    const [y,rx,rz,z,x=0]=rings[i];
    return warp([x+rx*Math.sin(a),y,z+rz*Math.cos(a)],i,a);
  };
  for(let i=0;i<rings.length;i++)for(let k=0;k<=n;k++){
    const a=k*tau/n, q=at(i,a);
    const [dx,dy,dz]=minus(at(i,a+.03),at(i,a-.03));
    const [ex,ey,ez]=minus(at(Math.min(i+1,rings.length-1),a),at(Math.max(i-1,0),a));
    const normal=unit([dy*ez-dz*ey,dz*ex-dx*ez,dx*ey-dy*ex]);
    addPoint(q,normal,k/n,1-i/(rings.length-1),mat,kind);
  }
  for (const [lod,step] of [1,2].entries()){
    if(lod===1&&detail)continue;
    for(let i=0;i<rings.length-1;i++)for(let k=0;k<n;k+=step){
      const a=start+i*(n+1)+k,b=a+n+1;
      kit.idx[lod].push(a,a+step,b,b,a+step,b+step);
    }
  }
}
const wave=([x,y,z],i,a)=>{
  const drape=Math.max(0,Math.cos(a));
  return [x,y-.038*drape*drape+.012*Math.sin(a*2+i*.2),z+.008*Math.sin(a*3+i*.24)];
};
loft([[1.075,.099,.108,.018],[1.15,.097,.133,.015],[1.235,.087,.126,.013],
      [1.286,.082,.121,.011],[1.362,.071,.097,.018],[1.412,.078,.076,.013]],1,wave);
// Shoulder capelet with a point over one shoulder, and an upturned double cowl.
const mantle=([x,y,z],i,a)=>{
  const front=Math.max(0,Math.cos(a));
  const fold=.008*Math.sin(a*7-i*.3)+.005*Math.sin(a*12+i*.46);
  const slope=(1.491-y)*(.20*Math.sin(a)-.23*front+.08*Math.cos(2*a));
  return [x+fold*Math.sin(a),y+slope-.034*front+.022*Math.sin(2*a),z+fold*Math.cos(a)];
};
loft([[1.252,.278,.176,.007],[1.273,.275,.177,.007],[1.338,.257,.166,.009],
      [1.376,.245,.144,.008],[1.404,.199,.129,.008],[1.433,.161,.105,.015],
      [1.473,.108,.091,.016],[1.49,.085,.075,.023]],2,mantle,32);
loft([[1.252,.279,.178,.007],[1.263,.278,.179,.007]],3,mantle,32);
loft([[1.421,.174,.119,.014],[1.447,.149,.113,.012],[1.463,.138,.105,.012],
      [1.472,.125,.094,.018],[1.485,.113,.094,.021],[1.517,.093,.09,.019],
      [1.517,.078,.082,.021]],4,wave,24);
// Wrapped sash and a leather case resting behind the right hip.
const sash=([x,y,z],i,a)=>[x,y+.01*Math.sin(a*2)-.02*Math.sin(a)+.004*Math.cos(a*5),z];
loft([[.968,.186,.141,.019],[.977,.188,.141,.019],[1.011,.182,.14,.017],
      [1.033,.182,.14,.017],[1.069,.180,.138,.016],[1.073,.176,.133,.016]],0,sash);
for(const [y,l] of [[.977,.183],[1.067,.173]])loft([[y-.003,l,.14,.018],[y+.003,l,.14,.018]],3,sash);
loft([[.799,.048,.026,-.093,-.126],[.815,.065,.043,-.107,-.126],
      [.924,.068,.042,-.105,-.126],[.985,.059,.045,-.102,-.126],[.998,.05,.029,-.098,-.126]],0,undefined,16,"Hips");
loft([[.906,.066,.046,-.107,-.126],[.919,.071,.05,-.106,-.126],
      [.969,.067,.048,-.105,-.126],[.988,.06,.047,-.102,-.126]],4,undefined,16,"Hips");
loft([[.893,.004,.005,-.154,-.126],[.907,.014,.012,-.154,-.126],[.922,.004,.005,-.154,-.126]],3,undefined,10,"Hips");
// A diagonal belt tracks both the waist and the upper back, not a rigid plank.
function tape(points,width,mat,offset){
  const start=kit.bind.length;
  for(let i=0;i<points.length;i++){
    const [x,y,z]=points[i], d=unit(minus(points[Math.min(points.length-1,i+1)],points[Math.max(0,i-1)]));
    for(let k=0;k<2;k++){
      const dist=(k-.5)*width+offset;
      addPoint([x+d[1]*dist,y-d[0]*dist,z+(mat===3?-.003:0)],[0,.08,-.996],k,i/(points.length-1),mat);
    }
    if(i>0) for(const lod of [0,1]){
      if(lod===1&&mat===3)continue;
      const b=start+i*2;
      kit.idx[lod].push(b-2,b,b-1,b-1,b,b+1);
    }
  }
}
const route=[[-.132,.946,-.126],[-.117,1.02,-.136],[-.087,1.10,-.147],[-.038,1.175,-.146],
             [.005,1.241,-.185],[.048,1.294,-.186],[.091,1.345,-.164],[.126,1.389,-.131],[.15,1.433,-.063],[.157,1.453,.001]];
tape(route,.045,0,0);tape(route,.0028,3,.017);
parts.push(kit);

u8(parts.length);
for(const {name,bind,idx} of parts){
  u16(bind.length);
  for(const {v,n,u,w,j,wt,tag} of bind){
    for(const val of v)i16(val*16000);
    for(const val of n)i16(val*32767);
    u16(Math.round(u*65535));u16(Math.round(w*65535));
    j.forEach(u8);wt.forEach(u8);u8(tag);
  }
  for(const list of idx){
    u16(list.length);
    list.forEach(u16);
  }
  console.log(name,bind.length,idx.map(x=>x.length/3));
}
console.log("Total",off,"bytes,",[0,1].map(i=>parts.reduce((s,p)=>s+p.idx[i].length/3,0)),"triangles (Enhanced, Low)");
writeFileSync(join(output,"courier.vhr"),out.subarray(0,off));

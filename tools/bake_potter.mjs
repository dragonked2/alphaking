// Node 24 development tool only. Rebuild command and license in tools/potter.md.
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve, join } from "node:path";
import assert from "node:assert/strict";
const [ara, staging, output="assets"] = process.argv.slice(2);
const require = createRequire(resolve(ara, "package.json"));
const sharp = require("sharp");
const {Vector3:V, Matrix4:M, Quaternion:Q} = await import(pathToFileURL(require.resolve("three").replace(/three\.cjs$/, "three.module.js")).href);
const {MeshoptSimplifier:opt} = await import(pathToFileURL(require.resolve("meshoptimizer")).href);
await opt.ready;
const out=Buffer.alloc(2<<20);
let off=0;
const u8=x=>{off=out.writeUInt8(x,off)};
const u16=x=>{off=out.writeUInt16LE(x,off)};
const point=v=>{for(const x of v){assert(Number.isFinite(x));off=out.writeInt16LE(Math.round(x*256),off)}};
off+=out.write("VPT1",off);
const layers=[], clamp=x=>Math.max(0,Math.min(1,x));
const width=768,height=768;

const tau=Math.PI*2;
const scale=25;
function mesh(name){
  const file=readFileSync(join(staging,name+".glb"));
  assert.equal(file.toString("ascii",0,4),"glTF");
  const len=file.readUInt32LE(12),doc=JSON.parse(file.toString("utf8",20,20+len));
  const bin=file.subarray(28+len);
  function view(i){
    const {byteOffset:o=0,byteLength:n,byteStride}=doc.bufferViews[i];
    assert(!byteStride);
    return bin.subarray(o,o+n);
  }
  function acc(i){
    const a=doc.accessors[i], b=view(a.bufferView);
    const T={5121:Uint8Array,5123:Uint16Array,5125:Uint32Array,5126:Float32Array}[a.componentType];
    assert(!a.sparse);
    return new T(b.buffer,b.byteOffset+(a.byteOffset??0),
      a.count*({SCALAR:1,VEC2:2,VEC3:3,VEC4:4,MAT4:16}[a.type]));
  }
  const skin=doc.skins[0], inv=acc(skin.inverseBindMatrices);
  const prim=doc.meshes[0].primitives, attrs=prim[0].attributes;
  const weight=acc(attrs.WEIGHTS_0), joint=acc(attrs.JOINTS_0);
  const pos=acc(attrs.POSITION),normal=acc(attrs.NORMAL),uv=acc(attrs.TEXCOORD_0);
  // Start in neutral stance, not the stock A pose. The runtime supports a
  // deliberately smaller articulation set than the playable character.
  const clip=doc.animations.find(a=>a.name==="Idle");
  const nodes=doc.nodes;
  for(const c of clip.channels){
    const sample=acc(clip.samplers[c.sampler].output);
    nodes[c.target.node][c.target.path]=sample;
  }
  const world=[], anchors={};
  const group=skin.joints.map(ix=>{
    const node=nodes[ix];
    const parent=nodes.findIndex(n=>n.children?.includes(ix));
    world[ix]=new M().compose(new V().fromArray(node.translation??[0,0,0]),
      new Q().fromArray(node.rotation??[0,0,0,1]),new V(1,1,1));
    if(world[parent])world[ix].premultiply(world[parent]);
    const n=node.name;
    anchors[n]=new V().setFromMatrixPosition(world[ix]).multiplyScalar(scale);
    {
      const leg=["LeftUpLeg","LeftLeg","LeftFoot","RightUpLeg","RightLeg","RightFoot"].indexOf(n);
      if(leg>=0)return leg+9;
      if(n.startsWith("LeftToe"))return 11;
      if(n.startsWith("RightToe"))return 14;
    }
    if(n==="Head"||n==="HeadTop_End"||n==="Neck")return 2;
    if(n.startsWith("LeftHand"))return 7;
    if(n==="LeftForeArm")return 4;
    if(n.startsWith("RightHand"))return 8;
    if(n==="RightForeArm")return 6;
    if(n==="LeftArm")return 3;
    if(n==="RightArm")return 5;
    return n.startsWith("Spine")||n.endsWith("Shoulder")?1:0;
  });
  const bones=skin.joints.map((ix,i)=>world[ix].clone().multiply(new M().fromArray(inv,i*16)));
  const verts=Array.from({length:pos.length/3},(_,i)=>{
    const sums=Array(16).fill(0), v=new V(), n=new V();
    for(let j=4*i;j<4*i+4;j++)if(weight[j]){
      const m=bones[joint[j]], w=weight[j];
      sums[group[joint[j]]]+=w;
      v.addScaledVector(new V().fromArray(pos,i*3).applyMatrix4(m),w*scale);
      n.addScaledVector(new V().fromArray(normal,i*3).transformDirection(m),w);
    }
    const [a,b]=Object.keys(sums).map(Number).sort((a,b)=>sums[b]-sums[a]);
    return {v,n:n.normalize(),a,b,t:Math.round(255*sums[b]/(sums[a]+sums[b]))};
  });
  const floor=Math.min(...verts.map(p=>p.v.y));
  for(const {v} of verts)v.y-=floor;
  for(const v of Object.values(anchors))v.y-=floor;
  return {doc,acc,prim,view,verts,anchors,pos,normal,uv};
}

const joints=["Hips","Spine","Head","LeftArm","LeftForeArm","RightArm","RightForeArm",
 "LeftHand","RightHand","LeftUpLeg","LeftLeg","LeftFoot","RightUpLeg","RightLeg","RightFoot",
 "LeftHandMiddle1","RightHandMiddle1","HeadTop_End"];
const tiles={Skin:[0,0,512],Hair:[512,0,256],Eyes:[512,256,128],Shoes:[640,256,128],
 Eyebrows:[512,384,128],Eyelashes:[640,384,128],Weave:[0,512,256],Slip:[256,512,256]};
const limits={Skin:[2950,1190],Hair:[1120,480],Eyes:[210,100],Eyebrows:[80,42],
 Eyelashes:[64,0],Shoes:[380,155],Tunic:[925,405],Trousers:[900,400]};
const dye={Skin:0,Eyes:1,Eyebrows:2,Eyelashes:2,Shoes:3,Hair:4,Tunic:5,Trousers:6};
const weave=await sharp(join(output,"crane-brocade.jpg")).resize(256,256)
 .greyscale().linear(1.62,96).png().toBuffer();
layers.push({left:0,top:512,input:weave});
// Speckles of clay slip and wipe marks in the cotton weave are fixed
// to the apron, so they neither regenerate nor slide during walking.
let seed=23;
const rand=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296};
const dab=Array.from({length:65},(_,i)=>{
 const x=32+rand()*192,y=55+rand()*189;
 return '<ellipse cx="'+x+'" cy="'+y+'" rx="'+(i<8?1.6+rand()*5:.4+rand()*1.5)+'" ry="'+(i<8?9+rand()*13:rand()*3)+'" fill="#ecc4a0" opacity="'+(.15+rand()*.56)+'" transform="rotate(-24 '+x+' '+y+')"/>';
});
const stain=Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256">'+dab.join('')+'</svg>');
const slip=await sharp(weave).tint({r:129,g:95,b:68}).composite([{input:stain}]).png().toBuffer();
layers.push({left:256,top:512,input:slip});
const {doc,acc,prim,view,verts,anchors,pos,normal,uv}=mesh("yue");
const vertices=[], indices=[[],[]];
for(const name of joints){console.log(name,anchors[name].toArray().map(v=>v.toFixed(2)).join(" "));point(anchors[name]);}
for(const p of prim){
 const mat=doc.materials[p.material], kind=mat.name;
 assert(Object.hasOwn(limits,kind),kind);
 const [left,top,size]=tiles[kind]??tiles.Weave;
 if(tiles[kind]){
    const tx=doc.textures[mat.pbrMetallicRoughness.baseColorTexture.index];
    const input=await sharp(view(doc.images[tx.source].bufferView)).resize(size,size).ensureAlpha().png().toBuffer();
    layers.push({left,top,input});
 }
 const original=Uint32Array.from(acc(p.indices));
 const lod=limits[kind].map(limit=>{
   if(!limit)return [];
   return limit*3>=original.length?original:opt.simplifyWithAttributes(original,pos,3,normal,3,[.004,.004,.004],null,limit*3,.15,["Sparse","Permissive","Regularize"])[0];
 });
 const remap=new Map();
 for(const id of new Set(lod.flatMap(k=>Array.from(k)))){
    const {v:raw,n,a,b,t}=verts[id];
    const v=raw.clone();
    // Pull concealed underlayers in, so the simplified leggings and
    // shoulder seams cannot sparkle through the outer tunic.
    if(kind==="Trousers"){
        const inset=clamp((v.y-15.)/2.)*.16;
        v.x*=1.-inset;v.z=.79+(v.z-.79)*(1.-inset);
    }
    if(kind==="Tunic" && v.y>26.){
        v.x*=1.035;
        v.z=.55+(v.z-.55)*(1.027-.094*clamp((30-v.y)*.5));
    }
    let tag=dye[kind],u=uv[2*id],w=uv[2*id+1];
    if(tag>=5){u=.5+v.x/18;w=v.y/42}
    if(kind==="Tunic"&&v.y<18.2)tag=7;
    remap.set(id,vertices.length);
    vertices.push({v,n,a,b,t,tag,u:left+2+clamp(u)*(size-4),w:top+2+clamp(w)*(size-4)});
 }
 for(const [level,idx] of lod.entries())for(const i of idx)indices[level].push(remap.get(i));
}
// Original work clothes. The apron is blended from spine to its own
// pivot at the waist. Layered indigo ties and a brass pin hold the bun.
function patch(cols,rows,tag,bone,point,tile=tiles.Weave){
 const start=vertices.length;
 for(let j=0;j<=rows;j++)for(let i=0;i<=cols;i++){
  const u=i/cols,w=j/rows, v=point(u,w);
  const n=point(u+.001,w).sub(point(u-.001,w)).cross(point(u,w+.001).sub(point(u,w-.001))).normalize();
  const [x,y,s]=tile;
  const [a,b,t]=typeof bone==="function"?bone(v):[bone,0,0];
  vertices.push({v,n,a,b,t,tag,u:x+1+u*(s-2),w:y+1+(1-w)*(s-2)});
 }
 for(const [lod,step] of [1,2].entries()){
  for(let j=0;j<rows;j++)for(let i=0;i<cols;i+=step){
   const a=start+j*(cols+1)+i,b=a+cols+1;
   indices[lod].push(a,a+step,b,b,a+step,b+step);
  }
 }
}
function turned(n,tag,joint,profile,bend=v=>v){
 patch(n,profile.length-1,tag,joint,(u,t)=>{
   const q=t*(profile.length-1),i=Math.max(0,Math.min(profile.length-2,Math.floor(q)));
   const [y,r,d,z,x]=profile[i].map((v,k)=>v+(q-i)*(profile[i+1][k]-v));
   const a=u*tau;
   return bend(new V(x+r*Math.sin(a),y,z+d*Math.cos(a)),a,t);
 });
}
function cord(a,b,r,tag,bone,n=6){
 const v=new V(...a),d=new V(...b).sub(v);
 const rot=new Q().setFromUnitVectors(new V(0,1,0),d.clone().normalize());
 turned(n,tag,bone,[[0,r,r,0,0],[d.length(),r,r,0,0]],p=>p.applyQuaternion(rot).add(v));
}
const crown=(p,a)=>{p.y+=.27*Math.cos(a)+.14*Math.sin(a);return p};
turned(24,8,2,[[35.99,2.07,2.32,1.42,0],[36.4,2.14,2.49,1.39,0],[37.02,2.04,2.39,1.32,0],[37.16,1.91,2.17,1.31,0]],crown);
turned(24,9,2,[[36.57,2.24,2.64,1.36,0],[36.76,2.23,2.6,1.36,0]],crown);
turned(12,8,2,[[34.42,.2,.25,-1.37,0],[35.49,1.62,1.54,-1.34,0],[36.83,1.74,1.66,-1.41,0],[37.51,.17,.21,-1.27,0]]);
cord([-2.84,35.71,-1.21],[2.63,36.76,-1.81],.105,10,2);
turned(8,11,2,[[35.25,.07,.07,-1.21,-2.82],[35.77,.51,.47,-1.21,-2.82],[36.24,.08,.09,-1.21,-2.82]]);
for(const sign of [-1,1]){
 patch(4,4,8,2,(u,w)=>new V(sign*(.18+w*1.52)+(u-.5)*1.12,36.-w*(sign>0?3.8:4.96),-2.66+.67*w+.2*Math.sin(6*u)));
 // Rolled work sleeves stop clear of the clay.
 const arm=sign>0?3:5;
 turned(12,5,arm,[
  [25.59,1.26,1.31,1.06,4.73*sign],[26.2,1.48,1.61,1.01,4.60*sign],
  [28.7,1.82,1.85,.88,4.17*sign],[29.75,1.91,1.84,.86,3.73*sign],
  [30.8,1.56,1.64,.84,3.46*sign],[31.49,.64,.82,.78,3.2*sign],
  [31.55,.01,.04,.78,3.14*sign]
 ]);
 turned(12,12,arm,[[24.88,1.04,1.1,1.06,4.94*sign],[25.1,1.42,1.44,1.09,4.91*sign],[25.55,1.52,1.56,1.04,4.74*sign],[26.18,1.67,1.74,1.02,4.6*sign]]);
 turned(12,7,arm,[[25.36,1.69,1.75,1.06,4.78*sign],[25.58,1.73,1.75,1.04,4.74*sign]]);
 // Fasten the bib over the shoulders, crossed on the back.
 const strap=[[2.09*sign,28.44,3.99],[2.62*sign,30.94,2.49],[2.58*sign,31.46,.85],[2.32*sign,30.98,-.91],[1.91*sign,29.68,-1.57],[-1.78*sign,24.31,-1.49]];
 for(let i=1;i<strap.length;i++)cord(strap[i-1],strap[i],.24,13,1);
}
// Woven neck facing closes the sleeve seam at full arm extension.
turned(20,5,1,[[29.55,3.42,2.27,.81,0],[30.82,3.5,1.87,.79,0],[31.4,2.71,1.62,.77,0],[31.9,1.37,1.47,.72,0]]);
turned(20,8,1,[[31.44,2.7,1.64,.77,0],[31.97,1.52,1.55,.74,0]]);
const band=(p,a)=>{p.y+=.48*Math.sin(a);return p};
turned(20,8,1,[[22.78,4.54,3.44,.84,0],[23.67,4.22,3.49,.89,0],[24.23,4.07,3.26,.91,0]],band);
turned(20,9,1,[[22.92,4.57,3.55,.89,0],[23.09,4.52,3.57,.89,0]],band);
const apron=v=>[15,1,Math.round(255*clamp((v.y-21.)/2.8))];
const panel=(u,h)=>{
 const x=(u-.5)*2;
 const y=12.43+h*16.2+(.47-.52*h)*x*x;
 const w=4.94-2.28*clamp((h-.56)*2.26);
 const z=4.72-.21*Math.cos(h*9)-1.17*x*x+.12*Math.sin(10*u+.3*h)
       +.48*Math.exp(-((h-.61)**2)/.012)+.58*clamp((.37-h)*3.1)+.30*clamp((h-.65)*4.)-.68*clamp((h-.83)*5.8);
 return new V(x*w,y,z);
};
patch(12,8,14,apron,panel,tiles.Slip);
for(const rev of [false,true]){
 patch(2,8,13,apron,(u,h)=>panel(rev?1.-.05*u:.05*u,h).add(new V(0,0,.09)));
}
patch(12,2,9,apron,(u,h)=>panel(u,.037+h*.034).add(new V(0,0,.14)));
patch(8,3,13,apron,(u,h)=>panel(.18+.64*u,.29+h*.23).add(new V(0,0,.55)));
for(let i=0;i<3;i++)cord([-1.6+i*.84,20.22,5.53],[-2.06+i*1.11,22.87-i*.48,5.73],.13,10,15);
u16(vertices.length);
for(const {v,n,a,b,t,tag,u,w} of vertices){
 point(v);
 for(const x of n)u8(Math.round(clamp(.5+.5*x)*254));
 u16(Math.round(u*65535/width));u16(Math.round(w*65535/height));
 u8(a*16+b);u8(t);u8(tag);
}
for(const idx of indices){
 u16(idx.length);
 for(const x of idx)u16(x);
}
console.log("Yue",vertices.length,"vertices, triangles:",indices.map(x=>x.length/3));
writeFileSync(join(output,"potter.vpt"),out.subarray(0,off));
const atlas=await sharp({create:{width,height,channels:4,background:"#ffffff00"}})
  .composite(layers).png().toBuffer();
await sharp(atlas).removeAlpha().jpeg({quality:87}).toFile(join(output,"potter.jpg"));
await sharp(atlas).extractChannel(3).threshold(90).png({palette:true,colours:2})
  .toFile(join(output,"potter-mask.png"));

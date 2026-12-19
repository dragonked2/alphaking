// Node 24 development tool only. Rebuild command and license in tools/courier.md.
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
off+=out.write("VNP1",off);
const layers=[], clamp=x=>Math.max(0,Math.min(1,x));
const width=1536,height=1024;
const people=["lin","wen","porter"];
const tau=Math.PI*2;
const scale=24;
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
    if(name==="porter"){
      const leg=["LeftUpLeg","LeftLeg","LeftFoot","RightUpLeg","RightLeg","RightFoot"].indexOf(n);
      if(leg>=0)return leg+8;
      if(n.startsWith("LeftToe"))return 10;
      if(n.startsWith("RightToe"))return 13;
    }
    if(n==="Head"||n==="HeadTop_End"||n==="Neck")return 2;
    if(n.startsWith("LeftHand")||n==="LeftForeArm")return 4;
    if(n.startsWith("RightHand")||n==="RightForeArm")return 6;
    if(n==="LeftArm")return 3;
    if(n==="RightArm")return 5;
    return n.startsWith("Spine")||n.endsWith("Shoulder")?1:0;
  });
  const bones=skin.joints.map((ix,i)=>world[ix].clone().multiply(new M().fromArray(inv,i*16)));
  const verts=Array.from({length:pos.length/3},(_,i)=>{
    const sums=Array(14).fill(0), v=new V(), n=new V();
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
              "LeftHandMiddle1","RightHandMiddle1","HeadTop_End",
              "LeftUpLeg","LeftLeg","LeftFoot","RightUpLeg","RightLeg","RightFoot"];
const tiles={
  Eyes:[0,768,256], Shoes:[256,768,256], Eyebrows:[512,768,128],
  Eyelashes:[512,896,128], Beard:[640,768,128], Weave:[768,512,512],
};
const plain=[1500,960,8];
const limits={
  Skin:[3000,1040], Eyes:[240,110], Eyebrows:[100,60], Eyelashes:[60,0],
  Shoes:[450,150], Outfit:[2600,1250], Hair:[1300,650], Gold:[160,72],
  Trousers:[1090,550],Tunic:[950,380],Wrapper:[650,300],"Woven tunic":[1010,452],
};
const dye={Skin:0,Eyes:1,Eyebrows:2,Eyelashes:2,Shoes:3,Hair:4,Beard:5,Gold:6,
  Outfit:7,"Woven tunic":7,Tunic:7,Trousers:8,Wrapper:8};
// Keep the original weave grain, and apply the local trade's colours in-game.
const weave=await sharp(join(output,"crane-brocade.jpg"))
  .resize(512,512).greyscale().linear(2.25,85).png().toBuffer();
layers.push({left:768,top:512,input:weave});
for(const [order,name] of people.entries()){
  const {doc,acc,prim,view,verts,anchors,pos,normal,uv}=mesh(name);
  const vertices=[], indices=[[],[]];
  for(const j of joints)point(anchors[j]);
  tiles.Skin=[512*order,0,512]; tiles.Hair=[256*order,512,256];
  for(const p of prim){
    const mat=doc.materials[p.material], kind=mat.name;
    if(kind==="Briefs"||kind==="Skin details")continue;
    const [left,top,size]=tiles[kind]??(dye[kind]>=7?tiles.Weave:plain);
    if(tiles[kind]&&(!order||kind==="Skin"||kind==="Hair")){
      const t=doc.textures[mat.pbrMetallicRoughness.baseColorTexture.index];
      const bytes=view(doc.images[t.source].bufferView);
      let layer=sharp(bytes).resize(size,size).ensureAlpha();
      if(name==="lin"&&kind==="Hair")layer=layer.linear([.58,.58,.58,1],[119,119,119,0]);
      const input=await layer.png().toBuffer();
      layers.push({left,top,input});
    }
    const original=Uint32Array.from(acc(p.indices));
    const lod=[0,1].map(l=>{
      if(kind==="Beard"){
        // Preserve whole alpha cards, not fragments of disconnected triangles.
        const every=l?42:20;
        return original.filter((_,k)=>Math.floor(k/18)%every===0);
      }
      const target=limits[kind][l]*3;
      if(target===0)return [];
      if(target>=original.length)return original;
      return opt.simplifyWithAttributes(original,pos,3,normal,3,[.004,.004,.004],
        null,target,.16,["Sparse","Permissive","Regularize"])[0];
    });
    const remap=new Map();
    for(const id of new Set(lod.flatMap(k=>Array.from(k)))){
      const {v,n,a,b,t}=verts[id];
      let tag=dye[kind], u=uv[2*id], w=uv[2*id+1];
      if(kind==="Outfit"){
        if(w<.03)tag=9;
        else if(w<.06&&u<.53)tag=10;
        // The longer robe is safe here; the elder never runs.
      }else if(tag>=7){
        // Unlike the original repeating UVs these never cross an atlas cell.
        u=.5+v.x/16;w=v.y/44;
        if(kind==="Wrapper"){
          // Keep the overlapping skirt just under the tunic, even in waist bends.
          const shrink=1-.21*clamp((v.y-10.)/4.);
          v.x*=shrink;v.z=(v.z-.55)*shrink+.55;
        }
        if(kind==="Woven tunic"&&v.y<14.6)tag=9;
        if(kind==="Tunic"&&v.y<18.75)tag=10;
        if(kind==="Wrapper"&&v.y<4.8)tag=9;
      }
      remap.set(id,vertices.length);
      vertices.push({v,n,a,b,t,tag,u:left+2+clamp(u)*(size-4),w:top+2+clamp(w)*(size-4)});
    }
    for(const [level,idx] of lod.entries())for(const i of idx)indices[level].push(remap.get(i));
  }

  // Custom turned, pleated and hand-carried pieces. Units here are game units,
  // not metres. Group 7 follows the right palm but keeps vessels upright.
  let layer=0;
  function lathe(rings,tag,joint,steps=16,warp=p=>p,texture=false,detail=false){
    const start=vertices.length;
    const at=(i,a)=>{
      const [y,r,z=0,d=r,x=0]=rings[i];
      return warp(new V(x+r*Math.sin(a),y,z+d*Math.cos(a)),a,i);
    };
    for(let i=0;i<rings.length;i++)for(let k=0;k<=steps;k++){
      const a=k*tau/steps, v=at(i,a);
      const n=at(i,a+.02).sub(at(i,a-.02))
        .cross(at(Math.min(i+1,rings.length-1),a).sub(at(Math.max(i-1,0),a))).normalize();
      const [x,y,s]=texture?tiles.Weave:plain;
      vertices.push({v,n,u:x+1+(s-2)*k/steps,w:y+1+(s-2)*i/(rings.length-1),a:joint,b:0,t:0,tag:tag+16*layer});
    }
    for(const [level,step] of [1,2].entries()){
      if(level&&detail)continue;
      for(let i=0;i<rings.length-1;i++)for(let k=0;k<steps;k+=step){
        const a=start+i*(steps+1)+k, b=a+steps+1;
        indices[level].push(a,a+step,b,b,a+step,b+step);
      }
    }
  }
  function rod(p,q,r,tag,joint,detail=false){
    const a=new V(...p), axis=new V(...q).sub(a);
    const n=axis.length(), align=new Q().setFromUnitVectors(new V(0,1,0),axis.normalize());
    lathe([[0,r],[n,r]],tag,joint,8,v=>v.applyQuaternion(align).add(a),false,detail);
  }
  if(name==="lin"){
    // Pewter hairpiece, cream mantle, wine sash, and a bound bamboo scroll.
    lathe([[38.9,1.1,-1.18],[39.6,1.23,-1.21],[40.2,1.16,-1.21],
      [40.32,.4,-1.21]],10,2,12);
    rod([-2.12,39.3,-1.08],[2.4,39.96,-1.08],.11,6,2);
    const fall=(v,a)=>{v.y-=Math.max(0,Math.cos(a))*1.18+.3*Math.sin(3*a);return v};
    lathe([[30.5,5.95,.1,3.93],[31.18,5.72,.08,3.91],[32.24,5.1,.15,3.30],
      [33.67,3.6,.22,2.7],[34.63,2.13,.46,1.95],[34.87,1.44,.70,1.45]],11,1,24,fall,true);
    lathe([[30.46,5.99,.1,3.96],[30.76,5.92,.1,3.98]],9,1,24,fall);
    lathe([[22.7,4.50,.29,4.37],[24.45,4.19,.29,4.28]],10,1,20,undefined,true);
    lathe([[-4.35,.45],[-4.1,.89],[4.1,.89],[4.35,.47]],11,7,12);
    for(const y of [-4,-.3,3.7])lathe([[y,.96],[y+.29,.96]],10,7,12);
    lathe([[-4.9,.34],[-4.1,.34]],6,7,8);
    lathe([[4.1,.34],[4.9,.34]],6,7,8);
  }else if(name==="wen"){
    // Decorated chignon, jade throat knot, decorative fastenings and a tonic.
    rod([-2.3,37.85,0],[2.18,37.09,0],.12,6,2);
    lathe([[37.47,.04,0,.04,-2.3],[37.86,.38,0,.38,-2.3],[38.33,.05,0,.05,-2.3]],12,2,10);
    lathe([[31.6,2.42,1.0,2.02],[32.4,1.89,1.13,1.73],[33.06,1.32,1.16,1.34]],9,1,20);
    lathe([[22.6,4.3,.74,3.62],[23.6,4.4,.74,3.71],[24.9,3.64,.65,3.46]],10,1,20,undefined,true);
    lathe([[23.45,4.47,.74,3.77],[23.72,4.47,.74,3.77]],6,1,20);
    for(let i=0;i<3;i++){
      const y=26.1+i*1.62;
      rod([-.47,y,4.09],[1.16,y,4.09],.086,9,1,true);
      lathe([[y-.17,.05,4.13,.05,.81],[y,.18,4.13,.18,.81],
        [y+.19,.05,4.13,.05,.81]],6,1,8,undefined,false,true);
    }
    layer=1; // Merchant's tonic
    lathe([[-1.59,.07],[-1.53,1.03],[-.59,1.28],[.08,1.12],[.74,.45],[1.36,.49]],12,7,16);
    lathe([[-.84,1.32],[-.54,1.34]],6,7,16);
    lathe([[1.19,.51],[1.57,.57],[1.65,.1]],6,7,12);
    lathe([[1.57,.39],[1.98,.39],[2.01,.07]],10,7,12);
    layer=2; // Mail carrier: gathered cap, cloth-wrapped parcel, copper seal.
    lathe([[36.22,2.38,1.39,2.68],[36.78,2.56,1.32,3.01],[38.12,2.48,.99,2.9],
      [39.4,1.77,.78,1.99],[39.98,.02,.5,.05]],10,2,20,(p,a)=>{
        p.y+=.36*Math.cos(2*a)+.55*Math.cos(a);return p;
      },true);
    lathe([[37.6,2.53,1.16,2.99],[37.98,2.47,1.13,2.92]],6,2,20);
    const parcel=(p)=>{p.x=Math.sign(p.x)*Math.sqrt(Math.abs(p.x)*3.2);
      p.z=Math.sign(p.z)*Math.sqrt(Math.abs(p.z)*1.65);return p};
    lathe([[-1.13,.04,0,.04],[-1.08,2.84,0,1.33],[-.79,3.22,0,1.66],
      [.79,3.2,0,1.69],[1.08,2.82,0,1.33],[1.14,.03,0,.03]],11,7,16,parcel,true);
    for(const x of [-1.23,1.23]){
      rod([x,-1.17,1.74],[x,1.15,1.74],.16,10,7);
      rod([x,1.15,1.74],[x,1.15,-1.74],.16,10,7);
      rod([x,-1.17,-1.74],[x,1.15,-1.74],.16,10,7);
      rod([x,-1.17,1.74],[x,-1.17,-1.74],.16,10,7);
    }
    layer=3; // Tall office cap and folded record in a lacquered tube.
    lathe([[37.12,2.57,1.22,3.03],[37.8,2.55,1.21,2.98],[39.89,2.23,1.16,2.67],
      [41.05,1.62,1.04,1.87],[41.09,.1,1.05,.10]],10,2,20);
    lathe([[37.34,2.6,1.21,3.04],[37.69,2.6,1.21,3.04]],6,2,20);
    lathe([[-3.91,.04],[-3.85,.88],[3.83,.88],[3.9,.02]],11,7,12);
    for(const y of [-3.81,3.17])lathe([[y,.94],[y+.61,.94]],6,7,12);
  }else{
    // Broad laced hat with an underside and a rolled rim. A loaded bamboo
    // carrier hangs on two reed loops below the worker's moving right hand.
    layer=1;
    const brim=(v,a)=>{v.y+=.63+.85*Math.cos(a)+.27*Math.sin(a);return v};
    lathe([[39.64,6.37,1.34],[39.98,6.42,1.34],[41.87,3.37,1.34],
      [43.45,1.04,1.34],[43.62,.12,1.34]],11,2,32,brim,true);
    lathe([[39.51,6.39,1.34],[39.96,6.48,1.34]],10,2,32,brim);
    lathe([[39.54,6.36,1.34],[42.1,1.85,1.34]],13,2,24,brim);
    for(let i=0;i<12;i++){
      const a=i*tau/12;
      const p=(r,y)=>brim(new V(r*Math.sin(a),y,1.34+r*Math.cos(a)),a).toArray();
      rod(p(6.41,39.98),p(3.34,41.94),.067,13,2,true);
      rod(p(3.34,41.94),p(.86,43.64),.067,13,2,true);
    }
    layer=0;
    lathe([[24.35,4.65,.33,3.7],[25.31,4.57,.35,3.58],[27.6,4.12,.38,3.32]],10,1,20,undefined,true);
    layer=1;
    lathe([[-10.55,.15],[-10.5,2.51],[-9.8,2.85],[-4.92,3.54],
      [-4.57,3.6],[-4.36,3.35],[-4.8,.12]],11,7,20,undefined,true);
    for(const [y,r] of [[-10.31,2.72],[-8.8,3.13],[-6.2,3.48],[-4.73,3.72]])
      lathe([[y,r],[y+.32,r+.04]],13,7,20);
    for(const s of [-1,1]){
      rod([0,-4.61,s*3.36],[0,0,s*.71],.16,10,7);
      lathe([[-4.78,.26,0,.26,s*1.38],[-3.76,1.38,0,1.64,s*1.38],
        [-2.49,.16,.4,.16,s*1.42]],12,7,12);
    }
    rod([0,0,-.91],[0,0,.91],.25,13,7);
    layer=2; // Inn: knotted head cloth, long work apron, serving bowl.
    lathe([[39.87,2.16,1.12,2.54],[40.78,2.28,1.10,2.66],[42.08,2.10,1.04,2.39],
      [42.81,1.54,.98,1.71],[43.08,.07,.96,.09]],11,2,24,(v,a)=>{v.y+=.34*Math.cos(a);return v},true);
    lathe([[40.32,2.33,1.12,2.72],[40.67,2.37,1.12,2.75]],10,2,24);
    lathe([[12.4,5.94,.24,4.44],[17.8,5.82,.25,4.27],[21.06,5.71,.27,4.1],
      [24.89,4.94,.33,3.88],[25.27,4.73,.35,3.77]],11,1,24,undefined,true);
    lathe([[12.39,6.01,.24,4.48],[12.78,6.01,.24,4.48]],9,1,24);
    lathe([[-1.11,.18],[-1.05,1.25],[-.82,1.29],[-.25,2.34],[.54,2.73],
      [.91,2.81],[.94,2.69],[.48,2.34],[.45,.06]],11,7,20);
    lathe([[.55,2.77],[.74,2.87]],9,7,20);
    lathe([[.48,2.32],[.52,.01]],13,7,20);
  }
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
  console.log(name,vertices.length,"vertices, triangles:",indices.map(x=>x.length/3));
}
writeFileSync(join(output,"villagers.vnp"),out.subarray(0,off));
const atlas=await sharp({create:{width,height,channels:4,background:"#ffffff00"}})
  .composite([...layers,{left:1460,top:920,input:{create:{width:76,height:104,channels:4,background:"#ffffff"}}}])
  .png().toBuffer();
await sharp(atlas).removeAlpha().jpeg({quality:85}).toFile(join(output,"villagers.jpg"));
await sharp(atlas).extractChannel(3).threshold(90).png({palette:true,colours:2})
  .toFile(join(output,"villagers-mask.png"));

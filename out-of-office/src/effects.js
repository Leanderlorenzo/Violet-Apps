import {ground} from './route.js'
import {world,T,Build,solid,V,PI,TAU,clamp,reducedMotion} from './scene.js'

// A single draw call for solid facets, from short-lived glints to settled flecks.
const limit=316
const field=new T.InstancedMesh(new T.OctahedronGeometry(1,0),new T.MeshBasicMaterial(),limit)
field.frustumCulled=false
field.instanceMatrix.setUsage(T.DynamicDrawUsage)
world.add(field)
const center=new T.Object3D(),axis=V(0,1,0),dir=V()
let bits=[],seed=21
function random(){seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296}
function speck(x,y,z,vx,vy,vz,width,length,life,color,gravity){
 if(bits.length===limit)bits.shift()
 bits.push({x,y,z,vx,vy,vz,width,length,life,time:0,color:new T.Color(color),gravity})
}
function pottery(x,y,z,dir){
 const color=[0xf4e9db,0xb8cbc8,0x43828b],n=13,size=1.37
 for(let i=0;i<n;i++){
  let a=(i+random()*.98)*TAU/n
  let v=(.044+random()*.069)*size
  let vx=Math.cos(a)*v+dir*.017,vy=Math.sin(a)*v,vz=(random()-.5)*v*.82
  speck(x+vx*.5,y+vy*.5,z+vz*.5,vx,vy,vz,(.009+random()*.016)*size,(.04+random()*.112)*size,5+random()*7,color[i%color.length],.0046)
 }
}
// The contact itself is a spray of red droplets. Start the leading drops
// clear of the fist on the first frozen frame. They stretch with velocity
// and shrink into the longer, gravity-driven cheek trail.
export function impact(x,y,z,dir,type,level=0){
 const hard=type==='heavy',quiet=reducedMotion.matches
 const count=quiet?4:hard?26:16+Math.min(3,level)
 for(let j=0;j<count;j++){
  // Reserve a few long drops for the direction of travel. A tighter
  // center burst stays near the contact while the leading drops fan out.
  const lead=!quiet&&j%6===1
  const angle=lead?-.23+((j-1)/6+random())*.27:-.94+random()*2.42+(j%4===0?PI:0)
  const speed=(quiet?.026:hard?.103:.079)*(lead?.99+.24*random():.44+.67*random())
  const dx=Math.cos(angle)*dir,dY=Math.sin(angle),s=quiet?.012:.013+random()*.016
  const offset=(quiet?.035:hard?.241:.17)*((lead?.8:.21)+random())
  const color=j%4===0?0x811222:j%3===0?0xe12626:0xba101d
  speck(x+dx*offset,y+dY*offset,z+.072+random()*.071,
   dx*speed,dY*speed+.01,(random()-.18)*.032,s,s*((lead?2.25:1.35)+random()*1.6),quiet?4:8+random()*7,color,.005)
 }
}
// Small longer-lived flecks separate under gravity and settle on the floor.
export function cheekHit(p,d,heavy,level){
 const n=reducedMotion.matches?4:heavy?18:level>1?11:8
 for(let i=0;i<n;i++){
  // A couple of faster flecks clear the near shoulder. The rest
  // gather near the cheek, then separate under gravity.
  const lead=!reducedMotion.matches&&i<(heavy?3:2)
  const s=.021+random()*.012
  const vx=d*(.04+random()*(heavy?.068:.043)+(lead?.037:0))
  const vy=.008+random()*.051+(lead?.017:0)
  speck(p.x+vx*.61,p.y+.019,p.z+.068,vx,vy,(random()-.25)*.071,s,s*((lead?1.91:1.23)+random()),119+random()*130,lead?0xd32a24:i%2?0xad1720:0x710f1b,.0041)
  bits.at(-1).drop=true
 }
}
export function dust(x,z,dir=0,n=8){
 for(let i=0;i<n;i++){
  speck(x,ground(x)+.048,z,(dir*.43+random()-.5)*.126,random()*.032,(random()-.5)*.078,.024,.041,6+random()*9,i%2?0xb5b2a1:0x918f85,.0027)
 }
}
export function burst(a,dir){
 const glass=a.kind==='glass'
 const y=ground(a.x)
 let n=a.kind==='copier'?32:a.kind==='cabinet'?19:a.kind==='desk'?13:a.kind==='panel'?7:a.kind==='cart'?15:0
 if(n)leaves(a.x,y+(a.kind==='copier'?1.14:.816),a.z,dir,n)
 for(const o of a.parts){
  if(o.taken)continue
  if(o.tag==='vase')petals(o.home,dir,true)
  if(o.tag==='mug'||o.tag==='brewer')spill(o.home,dir)
  if(o.tag==='bottle')spill(o.home,dir,true)
  if(o.tag==='keys'||o.tag==='monitor'||o.tag==='phone')keycaps(o.home,dir,o.tag)
 }
 // Use the actual flying shards and splinters. A radial flare here can
 // cover the contact when a fighter is driven through a workstation.
 for(let i=0;i<(glass?24:12);i++){
  let v=random()
  speck(a.x+(random()-.5)*a.dx*1.2,y+(glass?random()*1.99:.38+random()*.51),a.z+(random()-.5)*a.dz*1.8,dir*(.021+random()*.08),.006+random()*.071,(random()-.5)*.095,.012+v*.01,.023+v*.033,23+random()*30,glass?i%2?0xbbf1fa:0xedffff:i%2?0xc59258:0x704932,.0046)
 }
}
export function resetEffects(){
 pages.length=0;paper.count=0;bits=[];field.count=0
}
export function updateEffects(dt){
 updatePages(dt)
 for(let i=bits.length-1;i>=0;i--){
  let b=bits[i]
  b.time+=dt
  if(b.time>=b.life){bits[i]=bits[bits.length-1];bits.pop();continue}
  if(b.rest){b.y=ground(b.x,true)+.004;continue}
  b.x+=b.vx*dt;b.y+=b.vy*dt;b.z+=b.vz*dt
  b.vy-=dt*b.gravity
  if(!b.gravity){let drag=Math.pow(.863,dt);b.vx*=drag;b.vy*=drag;b.vz*=drag}
  const floor=ground(b.x,true)
  if(b.y<floor+.016){
   if(b.life>90){b.rest=true;b.atRest=b.time;b.y=floor+.004}
   else if(b.vy<-.017){b.vy*=-.284;b.y=floor+.017;b.vx*=.67}
   else b.time=b.life
  }
 }
}
export function paintEffects(){
 drawPages()
 field.visible=bits.length>0;field.count=bits.length
 for(let i=0;i<bits.length;i++){
  const b=bits[i],u=clamp(1-b.time/b.life)
  center.position.set(b.x,b.y,b.z)
  if(b.rest){
   let s=clamp(u*5)
   if(b.coffee){
    let r=s*b.width*2.77*clamp(.29+(b.time-b.atRest)*.12)
    center.rotation.set(0,b.x*13,0);center.scale.set(r,.009,r*.82)
   }else{center.rotation.set(0,b.x*4,0);center.scale.set((b.drop?.024:.034)*s,.005,.019*s)}
  }else{
   center.quaternion.setFromUnitVectors(axis,dir.set(b.vx,b.vy,b.vz).normalize())
   let w=b.width*Math.sqrt(u)
   const stretch=b.drop?1+.39*(1-clamp(b.time/8)):1
   center.scale.set(w,b.length*stretch*(b.gravity?Math.sqrt(u):u),w)
  }
  center.updateMatrix()
  field.setMatrixAt(i,center.matrix);field.setColorAt(i,b.color)
 }
 field.instanceMatrix.needsUpdate=true
 if(field.instanceColor)field.instanceColor.needsUpdate=true
}

export function keycaps(p,d,tag){
 const colour=tag==='keys'?0xced0bb:tag==='monitor'?0xaedbec:0x363d46
 for(let i=0;i<(tag==='keys'?23:11);i++){
  speck(p.x+random()*.263-.131,p.y+.044,p.z,d*(random()*.097-.027),.017+random()*.084,(random()-.5)*.108,.019,.023,113+random()*53,i%4?colour:0x282828,.00417)
 }
}
export function spill(p,d,water=false){
 const dx=.036*d,dz=random()*.031-.013
 for(let i=0;i<(water?54:29);i++){
  const fan=i<17?.017:.071
  speck(p.x,p.y+.071,p.z,dx+(random()-.5)*fan,.015+random()*(i<15?.018:.062),dz+(random()-.5)*fan,(water?.031:.022)+random()*.042,.053,633+random()*214,water?(i%2?0x78b3bb:0x87c5d9):i%3?0x492a1b:0x693b1b,.0046)
  bits.at(-1).coffee=true
 }
}
// Asymmetric folded folios. The two sides and the curved spine are solid
// geometry. One instanced batch handles their flight and settling.
const pages=[],sheets=new Build()
for(let j=-1;j<=1;j++){
 sheets.box(0xe4e4d4,j*.094,Math.abs(j)*.007,0,.097,.005,.21,0,0,.142*j)
 for(let n=0;n<5;n++)sheets.box(n?0x97998f:0x547384,j*.094,Math.abs(j)*.007+.0034,-.068+n*.022,.079,.0018,n?.005:.014,0,0,.142*j)
}
const paper=new T.InstancedMesh(sheets.geometry(),solid,108)
paper.frustumCulled=false;paper.receiveShadow=true;paper.castShadow=true
paper.instanceMatrix.setUsage(T.DynamicDrawUsage);paper.count=0;world.add(paper)
export function leaves(x,y,z,d,n){
 for(let i=0;i<n;i++){
  if(pages.length>=108)pages.shift()
  let phase=random()*TAU,k=random()
  pages.push({x:x+random()*.46-.23,y:y+random()*.25,z:z+random()*.25,vx:d*(random()*.109-.031),vy:.052+random()*.115,vz:random()*.103-.036,phase,k,t:0,tilt:phase,spin:0,twist:phase})
 }
}
function updatePages(dt){
 for(const p of pages){
  if(p.rest){p.y=ground(p.x,true)+.008;continue}
  p.t+=dt
  const t=p.t*.119+p.phase
  p.x+=dt*(p.vx+Math.sin(t)*.018)
  p.z+=dt*(p.vz+Math.cos(t*.776)*.014)
  p.y+=dt*p.vy
  const drag=Math.pow(.962,dt)
  p.vx*=drag;p.vz*=drag
  p.vy+=dt*(p.vy>0?-.0056:(-.027-.018*p.k+.021*Math.sin(t*2)-p.vy)*.123)
  p.spin+=dt*(p.k-.499)*.18
  p.tilt+=dt*(p.vy>.021?.217:.048)
  p.twist=Math.sin(t)*.67
  const floor=ground(p.x,true)
  if(p.y<floor+.009){p.rest=true;p.y=floor+.008}
 }
}
function drawPages(){
 paper.count=pages.length
 for(let j=0;j<pages.length;j++){
  const p=pages[j],h=clamp((p.y-ground(p.x,true))/.258)
  center.position.set(p.x,p.y,p.z);center.rotation.set(Math.sin(p.tilt)*1.39*h,p.spin+p.phase,p.twist*h,'YXZ')
  center.scale.setScalar(.71+.31*p.k);center.updateMatrix();paper.setMatrixAt(j,center.matrix)
 }
 paper.instanceMatrix.needsUpdate=true
}


export function petals(p,d,flowers){
 if(flowers)spill(p,d,true)
 for(let j=0;j<33;j++){
  const c=flowers?[0xc62939,0xf0a091,0xb43438,0xe5cf86,0x3d7135]:[0x31482a,0x61803d,0x383b1a]
  speck(p.x,p.y+.222,p.z,d*(random()*.082-.011),.025+random()*.081,(random()-.5)*.139,.044,.096,186+random()*90,c[j%c.length],.00266)
 }
 pottery(p.x,p.y,p.z,d)
}

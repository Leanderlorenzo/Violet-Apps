import {drawCombo,prepareCombo} from './combo.js'
import {drawWordmark} from './wordmark.js'
import {display} from './display.js'
import {material} from './surface.js'
import {pad,layout} from './touch.js'
import * as T from 'three'
export {T}
export const V=(x=0,y=0,z=0)=>new T.Vector3(x,y,z), TAU=Math.PI*2, PI=Math.PI
export const clamp=(x,a=0,b=1)=>Math.min(b,Math.max(a,x)), mix=(a,b,t)=>a+(b-a)*t
export const smooth=t=>(t=clamp(t),t*t*(3-2*t))
export let randSeed=17
export function seed(n){randSeed=n}
export function rand(lo=0,hi=1){randSeed=(Math.imul(randSeed,1664525)+1013904223)>>>0;return mix(lo,hi,randSeed/4294967296)}
export const world=new T.Scene(), cam=new T.OrthographicCamera(-5,5,4,0,.1,58)
export const radiographs=new T.Scene()
export const renderer=new T.WebGLRenderer({antialias:!pad.active,alpha:false,powerPreference:'high-performance',preserveDrawingBuffer:false})
document.body.appendChild(renderer.domElement)
renderer.shadowMap.enabled=true
renderer.shadowMap.type=T.PCFShadowMap
world.background=new T.Color(0xafa392)
const tube=display(renderer)
let readout={}
const sun=new T.DirectionalLight(0xffffff,2.9)
sun.castShadow=true
Object.assign(sun.shadow.camera,{left:-8,right:8,bottom:-7,top:7,near:1,far:30})
sun.shadow.mapSize.setScalar(pad.active?768:1024)
sun.shadow.radius=2.5
sun.shadow.normalBias=.012
sun.shadow.bias=-.00026
world.add(sun,sun.target)
const s=.46,c=Math.sqrt(1-s*s),skew=.32
export const layers=[]
export const reducedMotion=matchMedia('(prefers-reduced-motion:reduce)')
export let width,height
export const hud={x:0,y:0,scale:1}
let last=-1,previousX=-.405,previousY=0,wasTitle=false,previousTick=0,coverAge=0
function bottomEdge(){
 return pad.active?-1.113-Math.max(0,height-5.17)*.537:-.945-Math.max(0,height-5.25)*.26
}
function scale(){
 // More Apps can mount the iframe at zero size. Retain the last
 // usable projection, or start at the phone's portrait preview size.
 const hidden=innerWidth<1||innerHeight<1
 const w=hidden?pad.w||360:innerWidth,h=hidden?pad.h||800:innerHeight
 layout(w,h)
 const aspect=pad.active||w<h?w/h:clamp(w/h,1.26,2.53)
 const dom=renderer.domElement
 // Background tabs can delay resize events until the first visible
 // paint. Let the portrait and touch canvas fill the glass immediately.
 const fill=hidden||pad.active||w<h
 dom.style.width=fill?'100vw':Math.round(Math.min(w,h*aspect))+'px'
 dom.style.height=fill?'100vh':Math.round(Math.min(h,w/aspect))+'px'
 width=Math.max(7.45,Math.min(12.7,4.72*aspect))
 if(pad.active||w<h)width=Math.min(Math.max(pad.panel?4.339:6.61,aspect*4.72),aspect*9.589)
 height=width/aspect
 // Budget the 3D pass by pixels, independently of the physical screen scale.
 const budget=pad.active?1180:1536
 let d=Math.min(pad.active?128:161,budget/width,(pad.active?868:942)/height,
  Math.max(102,h*devicePixelRatio*1.18/height))
 if(pad.portrait)d=Math.min(114,1140/width,1100/height)
 renderer.setSize(Math.round(width*d),Math.round(height*d),false)
 tube.resize()
 // Align the combo and gauge to the same safe area on the glass.
 const {width:pw,height:ph}=renderer.domElement
 const style=getComputedStyle(document.documentElement)
 const top=(parseFloat(style.getPropertyValue('--top'))||0)*ph/h
 const left=(parseFloat(style.getPropertyValue('--side'))||0)*pw/w
 hud.scale=pad.panel?Math.min(1.22,pw/375):clamp(Math.min(pw/685,ph/365),.79,1.09)
 hud.x=Math.round(left+19*hud.scale)
 hud.y=Math.round(ph-top-18*hud.scale)
 let bottom=bottomEdge()
 Object.assign(cam,{left:-width*.5,right:width*.5,bottom,top:bottom+height})
 cam.updateProjectionMatrix()
 const a=cam.projectionMatrix.elements
 a[4]+=2/width*skew*s
 a[8]-=2/width*skew*c
 a[12]-=2/width*skew*c*20
 cam.projectionMatrixInverse.copy(cam.projectionMatrix).invert()
}
window.addEventListener('resize',()=>{scale();render(previousX,previousY,0,wasTitle,previousTick)});scale()
// Warm the two lettering finishes against the same render target as the fight.
tube.begin()
prepareCombo(renderer)
renderer.setRenderTarget(null)
export function render(x,panY=0,punch=0,lobby=false,tick=0,opening=lobby?1:0,combo=null){
 // Widescreen keeps the two fighters low on the right and opens up
 // the desks to their left. In the upright carousel, stack them below
 // the title and bring the pair back to the center of the handset.
 const aspect=width/height
 const tall=aspect<1.32
 if(lobby)coverAge=tick
 if(opening)x=mix(x,(tall?.497:-.545)+.046*Math.sin(coverAge/124),opening)
 wasTitle=lobby;previousTick=tick
 for(const {mesh,rate,travel} of layers){
  const offset=travel&&!reducedMotion.matches?travel(tick,x):0
  mesh.position.x=x*rate+offset
  mesh.position.y=panY*.91
  if(travel)mesh.visible=!reducedMotion.matches&&Math.abs(offset-(1-rate)*x)<width*.68+3
 }
 const coverLens=opening?Math.min(width/2.94,height/(tall?4.185:3.62))*(1+.012*Math.sin(coverAge/93)):0
 const lens=mix(1+punch,coverLens,opening)
 let m=cam.projectionMatrix.elements
 m[0]=2*lens/width
 m[4]=m[0]*skew*s
 m[8]=-m[0]*skew*c
 m[12]=m[8]*20
 m[5]=2*lens/height
 m[1]=-m[5]*.096
 let base=bottomEdge()
 m[13]=-1-2*base/height-2*punch*(pad.panel?.88:.71)/height
 if(opening)m[13]=mix(m[13],Math.max(-.86,-2*coverLens*(tall?1.485:1.367)/height),opening)
 cam.projectionMatrixInverse.copy(cam.projectionMatrix).invert()
 previousX=x;previousY=panY
 cam.position.set(x,20*s+panY,20*c)
 cam.rotation.x=-Math.asin(s)
 if(Math.abs(x-last)>.29||last===-1||Math.abs(sun.target.position.y-panY)>.15){
  last=x
  sun.target.position.set(x,panY,-1)
  sun.position.set(x+6.8,11+panY,7)
 }
 renderScene()
 function renderScene(){
  tube.begin()
  renderer.render(world,cam)
  if(DEV)readout={calls:renderer.info.render.calls+1,tri:renderer.info.render.triangles+1,geos:renderer.info.memory.geometries}
  if(radiographs.children.length){
   renderer.autoClear=false;renderer.clearDepth()
   renderer.render(radiographs,cam);renderer.autoClear=true
  }
  if(lobby&&!(pad.active&&pad.portrait))drawWordmark(renderer,aspect,tick)
  if(combo)drawCombo(renderer,hud,combo,reducedMotion.matches)
  tube.end()
 }
}
export function metrics(){return readout}
export const solid=material('office'),person=material('people'),rug=material('rug')
export const complexion=material('face'),worsted=material('worsted')
const boxGeo=new T.BoxGeometry(),cache=new Map()
function baseGeo(n,ratio){
 let k=n+'-'+ratio
 if(!cache.has(k))cache.set(k,new T.CylinderGeometry(.5*ratio,.5,1,n))
 return cache.get(k)
}
const unitSphere=new T.SphereGeometry(.5,7,5)
export const rotation=(x,y,z)=>new T.Quaternion().setFromEuler(new T.Euler(x,y,z,'YXZ'))
export const align=(dir)=>new T.Quaternion().setFromUnitVectors(V(0,1,0),dir.clone().normalize())
export function rings(rows,n=12,closeBase=true){
 let g=new T.BufferGeometry(),p=[],inds=[]
 for(let [y,rx,rz,cz=0,cx=0] of rows)for(let j=0;j<n;j++){
  let a=(j+.5)/n*TAU
  p.push(Math.sin(a)*rx+cx,y,Math.cos(a)*rz+cz)
 }
 for(let i=0;i<rows.length-1;i++)for(let j=0;j<n;j++){
  let k=i*n+j,b=i*n+(j+1)%n
  inds.push(k,b,b+n,k,b+n,k+n)
 }
 const end=(rows.length-1)*n
 for(let i=1;i<n-1;i++){
  if(closeBase)inds.push(0,i+1,i)
  inds.push(end,end+i,end+i+1)
 }
 g.setAttribute('position',new T.Float32BufferAttribute(p,3));g.setIndex(inds);g.computeVertexNormals()
 return g
}
export class Build{
 constructor(panels=true){this.p=[];this.i=[];this.c=[];this.n=[];this.panels=panels?[]:null}
 add(g,col,x,y,z,w=1,h=1,d=1,q=null){
  let color=new T.Color(col),v=V(),{position:p,normal:n}=g.attributes, b=this.p.length/3
  // Preserve actual panel dimensions in the local frame of each box.
  // A scuffed desk edge must still line up when the top flies off.
  if(this.panels&&g===boxGeo){
   this.panels.length=b*4
   for(let j=0;j<p.count;j++){
    const sx=n.getX(j)?d:w,sy=n.getY(j)?d:h
    this.panels.push((g.attributes.uv.getX(j)-.5)*sx,(g.attributes.uv.getY(j)-.5)*sy,sx*.5,sy*.5)
   }
  }
  for(let j=0;j<p.count;j++){
   v.set(p.getX(j)*w,p.getY(j)*h,p.getZ(j)*d)
   if(q)v.applyQuaternion(q)
   this.p.push(x+v.x,y+v.y,z+v.z)
   v.set(n.getX(j)/w,n.getY(j)/h,n.getZ(j)/d).normalize()
   if(q)v.applyQuaternion(q)
   this.n.push(v.x,v.y,v.z)
   this.c.push(color.r,color.g,color.b)
  }
  for(let j of g.index.array)this.i.push(j+b)
  return this
 }
 box(col,x,y,z,w,h,d,ry=0,rx=0,rz=0){return this.add(boxGeo,col,x,y,z,w,h,d,rotation(rx,ry,rz))}
 oval(col,x,y,z,w,h,d,ry=0,rx=0,rz=0){return this.add(unitSphere,col,x,y,z,w,h,d,rotation(rx,ry,rz))}
 cyl(col,x,y,z,w,h,d=w,r=1,n=10){return this.add(baseGeo(n,r),col,x,y,z,w,h,d)}
 bar(col,a,b,w,d=w,cylinder=false){
  const off=b.clone().sub(a),center=a.clone().lerp(b,.5)
  return this.add(cylinder?baseGeo(7,1):boxGeo,col,center.x,center.y,center.z,w,off.length(),d,align(off))
 }
 // Sweep a varying cross-section along a spatial curve. Carry the
 // frame between samples so tapered ends don't twist at inflections.
 cord(col,points,flatten=1,n=4){
  const g=new T.BufferGeometry(),verts=[],ix=[],t=V(),u=V(),v=V(),pt=V()
  const centers=points.map(([x,y,z])=>V(x,y,z))
  for(let i=0;i<points.length;i++){
   t.subVectors(centers[Math.min(i+1,points.length-1)],centers[Math.max(i-1,0)]).normalize()
   if(!i)u.set(0,1,0)
   if(Math.abs(t.dot(u))>.995)u.set(0,0,1)
   u.addScaledVector(t,-t.dot(u)).normalize()
   v.crossVectors(t,u)
   for(let j=0;j<n;j++){
    const a=TAU*j/n,r=points[i][3]
    pt.copy(centers[i]).addScaledVector(u,r*Math.cos(a)).addScaledVector(v,r*flatten*Math.sin(a))
    verts.push(pt.x,pt.y,pt.z)
    const k=i*n+j,b=i*n+(j+1)%n
    if(i)ix.push(k-n,b-n,b,k-n,b,k)
   }
  }
  g.setAttribute('position',new T.Float32BufferAttribute(verts,3));g.setIndex(ix);g.computeVertexNormals()
  return this.add(g,col,0,0,0)
 }
 lathe(col,rows,n=8){return this.add(rings(rows,n),col,0,0,0)}
 geometry(surface=true){
  let g=new T.BufferGeometry()
  for(let [tag,arr] of [['position',this.p],['normal',this.n],['color',this.c]])g.setAttribute(tag,new T.Float32BufferAttribute(arr,3))
  if(surface&&this.panels){
   const panels=new Float32Array(this.p.length/3*4)
   for(let i=0;i<this.panels.length;i++)panels[i]=this.panels[i]||0
   g.setAttribute('panel',new T.BufferAttribute(panels,4))
  }
  g.setIndex(this.i)
  return g
 }
 mesh(parent=world,material=solid,casts=true){
  let m=new T.Mesh(this.geometry(material===solid),material)
  if(material===person||material===worsted)m.geometry.setAttribute('bindPoint',new T.Float32BufferAttribute(this.p,3))
  m.castShadow=casts;m.receiveShadow=true
  if(parent)parent.add(m)
  return m
 }
}
export function dispose(tree){
 tree.traverse(o=>{if(o.isMesh)o.geometry.dispose()})
 tree.removeFromParent()
}

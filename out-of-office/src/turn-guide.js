import {T,V,Build,smooth,reducedMotion} from './scene.js'

// The site's pen travels through the glass in 3D. Rounded joins keep
// even the short dot over the i legible when projected inside the hand.
const chalk=0xfffdf8,edge=0xd9dedc
function stroke(batch,points,width,z=0,color=chalk){
 let last
 for(const [x,y] of points){
  const p=V(x,y,z)
  if(last&&p.distanceToSquared(last)>.0001)batch.bar(color,last,p,width,width,true)
  batch.oval(color,x,y,z,width,width,width)
  last=p
 }
}
function group(parent){
 const g=new T.Group()
 parent.add(g)
 return g
}

// Same broad pass, fine retrace and three pen exposures as Violet's icons.
// Store each exposure once. No geometry is rebuilt during the turn.
function sketch(hand,arcs,mat,frame){
 const outline=new Build(),sweeps=new Build()
 let seed=frame*1193
 function pen(batch,points,width,z=0){
  const jitter=()=>((seed=seed*16807%2147483647)/1073741824-1)
  const pass=amount=>points.map(([x,y])=>[x+amount*jitter(),y+amount*jitter()])
  stroke(batch,pass(.65),width,z)
  stroke(batch,pass(1.83),width*.45,z-.55,edge)
 }
 pen(outline,[[-7,66],[-23,66],[-30,65],[-34,61],[-35,54],[-34,-4],[-35,-55],[-34,-62],[-30,-66],[-23,-67],[9,-66],[26,-66],[32,-64],[35,-58],[35,-29],[34,17],[34,58],[32,64],[27,67],[8,67],[-20,65]],5)
 pen(outline,[[-7,55],[6,56]],4.1)
 pen(outline,[[-10,-55],[10,-54]],3.7)
 // The nib lifts between the two reflections.
 pen(outline,[[-19,16],[-6,31]],3.25)
 pen(outline,[[-14,6],[5,27]],3.25)
 for(const sign of [1,-1]){
  const flip=points=>points.map(([x,y])=>[sign*x,sign*y])
  const arc=new T.CubicBezierCurve(new T.Vector2(101,1),new T.Vector2(109,52),new T.Vector2(65,98),new T.Vector2(8,99))
  const points=arc.getPoints(13).map(p=>[p.x,p.y])
  pen(sweeps,flip(points),4.8)
  pen(sweeps,flip([[31,121],[7,99],[19,89],[34,79]]),4.9)
 }
 return [outline.mesh(hand,mat,false),sweeps.mesh(arcs,mat,false)]
}
export function turnGuide(root){
 const mat=new T.MeshBasicMaterial({vertexColors:true})
 const veil=new T.MeshBasicMaterial({color:0x101519,transparent:true,opacity:.67,depthWrite:false})
 const shade=new T.Mesh(new T.PlaneGeometry(1,1),veil)
 root.add(shade)
 const turn=group(root),phone=group(turn),arcs=group(turn)
 const frames=[1,2,3].map(i=>sketch(phone,arcs,mat,i))
 const copy=new Build()
 for(const path of TURN_CAPTION)stroke(copy,path,2.94)
 const label=copy.mesh(turn,mat,false)
 label.geometry.center()
 label.scale.setScalar(1.24)
 label.position.y=-182
 return (w,h,age)=>{
  root.position.set(w*.5,h*.5,0)
  shade.position.z=-100
  shade.scale.set(w,h,1)
  turn.scale.setScalar(Math.min(w/375,h/571))
  turn.position.y=-h*.012
  const quiet=reducedMotion.matches,t=quiet?.61:(age%162)/162
  const travel=smooth((t-.105)/.34)
  const reset=t>=.902
  const size=reset?smooth((t-.902)/.072):1-smooth((t-.83)/.072)
  const bob=Math.sin(Math.PI*travel)
  phone.scale.setScalar(Math.max(.001,size))
  phone.rotation.set(-.07-.21*bob,-.12+.31*bob,(reset?0:travel)*Math.PI*.5-.104*Math.sin(Math.PI*travel*2),'ZXY')
  arcs.rotation.z=.28*(travel-smooth((t-.81)/.181))
  arcs.scale.setScalar(1+.055*bob)
  const exposure=quiet?0:Math.floor(age*6.9/60)%3
  for(let i=0;i<3;i++)for(const mesh of frames[i])mesh.visible=exposure===i
 }
}

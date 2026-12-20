import {T,clamp,smooth,reducedMotion} from './scene.js'
import {RoundedBoxGeometry} from 'three/examples/jsm/geometries/RoundedBoxGeometry.js'
import {pad} from './touch.js'
import {turnGuide} from './turn-guide.js'

// Lit geometry for touch input during a fight.
// The button and stick share metal, glass and enamel finishes.
const material=(color,specular,shininess=28)=>new T.MeshPhongMaterial({color,specular,shininess})
function add(g,geo,m,x=0,y=0,z=0){
 const o=geo?new T.Mesh(geo,m):new T.Group()
 o.position.set(x,y,z);g.add(o);return o
}
function bevel(g,m,x,y,z,w,h,d,r){
 return add(g,new RoundedBoxGeometry(w,h,d,2,r),m,x,y,z)
}
function disc(g,m,r,z,d){
 const o=add(g,new T.CylinderGeometry(r,r,d,48),m,0,0,z)
 o.rotation.x=Math.PI/2
 return o
}
function ring(g,m,r,z,t){
 return add(g,new T.TorusGeometry(r,t,7,52),m,0,0,z)
}
export function mobileHud(parent){
 const root=add(parent)
 const silver=material(0xbacdda,0xffffff,19)
 const ice=material(0xe2f3ff,0xffffff,22)
 const steel=material(0x4d6684,0xb8d6ff)
 const ink=material(0x101831,0x42506b)
 const black=material(0x070d1d,0x27364b)
 const gold=material(0xf7a024,0xffd15a,16)
 const pale=material(0xffc54a,0xffeba3,32)
 const amber=material(0xaf4114,0xffbc6a)
 const blue=material(0x537b9d,0xb1e6ff,25)
 const glow=new T.MeshBasicMaterial({color:0xffe8b7,transparent:true,opacity:0,depthWrite:false})
 const well=new T.MeshBasicMaterial({color:0x0d1637,transparent:true,opacity:.39,depthWrite:false})
 const guide=add(root),turn=turnGuide(guide)
 const play=add(root),button=add(play)
 disc(button,black,50,-3,6)
 ring(button,steel,46,0,3)
 ring(button,ice,46,1,1.45)
 disc(button,ink,43.4,1,4)
 const cap=add(button)
 disc(cap,amber,39,3,5)
 disc(cap,gold,38,6,4)
 ring(cap,pale,35.7,8,1.37)
 // A clenched glove in relief. The four curled fingers sit in front of
 // the palm, with a tucked thumb and ribbed cuff underneath.
 const glove=add(cap,null,null,0,-.5,11)
 glove.rotation.z=.138
 bevel(glove,ink,0,-2,1,36,24,12,6)
 bevel(glove,ink,1,-17,1,27,10,8,3)
 bevel(glove,steel,1,-20,4,24,2.6,3,1)
 for(let i=0;i<4;i++){
  const height=[18,21,20,16][i],x=(i-1.5)*10.3
  bevel(glove,black,x,2+height/2,5,9.6,height,10,3.8)
  bevel(glove,steel,x,height-1,9,6.8,2.4,2,1)
 }
 const thumb=bevel(glove,black,-10,-2,11,22,10,9,4)
 thumb.rotation.z=-.23
 ring(button,glow,48,4,1.9)
 const stick=add(play)
 disc(stick,well,49,-2,1)
 ring(stick,ink,48,1,2.22)
 ring(stick,silver,48,2,1.36)
 ring(stick,steel,41,1,1.1)
 const knob=add(stick)
 disc(knob,ink,25,4,4)
 disc(knob,blue,22,7,3)
 ring(knob,ice,21,9,1.25)
 disc(knob,steel,17.6,9,1.5)
 ring(knob,silver,16.1,10,.78)
 const state={x:0,y:0,dx:0,dy:0,fade:0,prior:null}
 function orientation(w,h,age){
  root.visible=guide.visible=true;play.visible=false
  turn(w,h,age)
 }
 function controls(w,h,elapsed){
  root.visible=play.visible=true;guide.visible=false
  const sx=w/pad.w,sy=h/pad.h
  const a=pad.rects.attack
  const force=pad.pressed?1:clamp(pad.pulse/7),quiet=reducedMotion.matches
  const k=quiet?0:force
  button.position.set(a.x*sx,h-a.y*sy,0)
  button.scale.setScalar(a.r*sx/50)
  cap.position.y=-2.4*k
  cap.scale.setScalar(1-.096*k)
  gold.emissive.setRGB(.292*force,.117*force,.007)
  glow.opacity=force*.93
  const s=pad.stick
  const ease=quiet?1:1-Math.exp(-Math.min(80,elapsed)/29)
  if(s){
   if(s!==state.prior){
    state.x=s.x;state.y=s.y;state.dx=s.dx;state.dy=s.dy
    state.fade=1
   }
   state.dx+=(s.dx-state.dx)*ease;state.dy+=(s.dy-state.dy)*ease
  }else{
   state.fade=quiet?0:Math.max(0,state.fade-elapsed/113)
   state.dx*=1-ease;state.dy*=1-ease
  }
  state.prior=s
  stick.visible=state.fade>0
  if(stick.visible){
   const rr=pad.rects.stick.r
   stick.position.set(state.x*sx,h-state.y*sy,0)
   stick.scale.setScalar(rr*sx/50*smooth(state.fade))
   knob.position.set(state.dx*50/rr,-state.dy*50/rr,4)
  }
 }
 return {root,orientation,controls}
}

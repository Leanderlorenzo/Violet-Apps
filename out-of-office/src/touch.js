import {touch,keys,clear,buffer} from './controls.js'
import {openAudio} from './sound.js'

const clamp=(n,a,b)=>Math.min(b,Math.max(n,a))
const mobile=matchMedia('(pointer:coarse)').matches||navigator.maxTouchPoints>0
export const pad={active:mobile,rects:{},panel:0,w:0,h:0,portrait:false,stick:null,pressed:false,pulse:0}
const actions=new Map()
let track=null,done=false

export function layout(w,h){
 const wasPortrait=pad.portrait
 pad.w=w;pad.h=h;pad.panel=0
 pad.portrait=pad.active&&h>w
 releaseTouches()
 if(wasPortrait!==pad.portrait)clear()
 if(!pad.active)return
 const style=getComputedStyle(document.documentElement)
 const safe=Math.max(0,parseFloat(style.getPropertyValue('--safe'))||0)
 const edge=Math.max(0,parseFloat(style.getPropertyValue('--right'))||0)
 const r=clamp(Math.min(w*.058,h*.115),33,57)
 const inset=Math.max(16,Math.min(w*.045,54))
 const x=w-Math.max(edge+12,inset)-r,y=h-r-Math.max(safe+14,h*.084)
 pad.rects={stick:{x:w-x,y,r:r*1.09},attack:{x,y,r}}
}
export function releaseTouches(){
 actions.clear()
 pad.stick=track=null
 pad.pressed=false;pad.pulse=0
 touch.x=touch.z=0
}
function direction(e){
 // Keep the touch origin fixed for the whole drag, including when the
 // thumb passes the screen midpoint. Only the cap moves, inside its rim.
 const s=pad.stick
 const x=e.clientX-s.x,y=e.clientY-s.y,dist=Math.hypot(x,y)
 const dead=clamp(s.r*.135,5,8),full=clamp(s.r*.69,26,39)
 const mag=clamp((dist-dead)/(full-dead),0,1)
 const u=x/(dist||1),v=y/(dist||1)
 touch.x=Math.abs(u)<.18?0:mag*u
 touch.z=Math.abs(v)<.18?0:mag*v
 s.dx=touch.x*s.r*.42;s.dy=touch.z*s.r*.42
}
export function mobileHint(won){done=won}
function strike(){
 // The entire right half uses the same press, pulse and combo queue.
 pad.pressed=true;pad.pulse=9
 const queued=buffer.length
 if(queued>=4)return null
 const cmd={name:'attack',touch:true,x:touch.x,z:touch.z,lifetime:35+queued*18}
 buffer.push(cmd)
 return cmd
}
export function advanceTouch(){
 if(!pad.active)return
 if(pad.pulse>0)pad.pulse--
}
function end(e){
 const id=e.pointerId
 if(track===id){
  touch.x=touch.z=0;track=null;pad.stick=null
  return
 }
 if(!actions.has(id))return
 const cmd=actions.get(id)
 actions.delete(id)
 pad.pressed=actions.size>0
 if(e.type!=='pointerup'){
  const at=buffer.indexOf(cmd)
  if(at>=0)buffer.splice(at,1)
  if(!pad.pressed)pad.pulse=0
 }
}
window.addEventListener('pointerdown',e=>{
 if(keys.scene!=='play'||!pad.active||pad.portrait||e.pointerType==='mouse'&&!mobile||e.button!==0)return
 e.preventDefault()
 if(e.clientX<pad.w*.5&&track!==null)return
 openAudio();keys.device='touch';keys.pause=false;keys.start=true
 try{e.target.setPointerCapture?.(e.pointerId)}catch{}
 if(e.clientX<pad.w*.5){
  track=e.pointerId
  pad.stick={x:e.clientX,y:e.clientY,dx:0,dy:0,r:pad.rects.stick.r}
  touch.x=touch.z=0
 }else{
  if(done){keys.menu=true;return}
  actions.set(e.pointerId,strike())
 }
},{passive:false})
window.addEventListener('pointermove',e=>{
 if(track===e.pointerId){direction(e);e.preventDefault()}
},{passive:false})
for(const ev of ['pointerup','pointercancel','lostpointercapture'])window.addEventListener(ev,end)
window.addEventListener('blur',releaseTouches)
window.addEventListener('contextmenu',e=>{if(pad.active)e.preventDefault()})
document.addEventListener('visibilitychange',()=>{if(document.hidden){releaseTouches();clear();if(keys.scene==='play'&&keys.start)keys.pause=true}})

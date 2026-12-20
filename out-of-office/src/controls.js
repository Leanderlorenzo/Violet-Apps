import {openAudio} from './sound.js'
export const codes={KeyW:'up',KeyA:'left',KeyS:'down',KeyD:'right',KeyJ:'punch',KeyK:'kick',Space:'jump'}
export const touch={x:0,z:0}
export const held=new Set(),buffer=[]
let previous='', prevTime=-500,clock=0
export const keys={scene:"play",device:null,menu:false,start:false,pause:false,reset:false}
export function clear(){
 touch.x=touch.z=0;held.clear();buffer.length=0;previous='';prevTime=-500
}
export function press(btn,device='gamepad'){
 if(held.has(btn))return
 if(btn==='restart'){keys.reset=true;return}
 if(btn==='pause'){keys.pause=!keys.pause;clear();return}
 keys.device=device
 const keyboard=device==='keyboard'
 keys.pause=false
 keys.start=true
 held.add(btn)
 if(['left','right','up','down'].includes(btn)){
  // A short keyboard correction should never turn into a dodge.
  if(keyboard)return
  if(clock-prevTime<15&&previous===btn){buffer.unshift({name:(btn==='up'||btn==='down')?'weave':'slide',face:(btn==='right'||btn==='down')?1:-1,lifetime:11});previous=''}
  else{previous=btn;prevTime=clock}
 }
 if(['jump','pickup','punch','kick','spin','grab'].includes(btn)&&buffer.length<(keyboard?4:3)){
  // Preserve the order of rapid taps through a longer kick recovery.
  const lifetime=keyboard?33+buffer.length*19:btn==='jump'?21:27
  const low=!keyboard&&held.has('down')&&!held.has('left')&&!held.has('right')
  buffer.push({name:btn,touch:device==='touch',keyboard,x:touch.x,z:touch.z,low,lifetime})
 }
}
window.addEventListener('keydown',e=>{
 if(keys.scene!=='play')return
 if(e.code==='Escape'){keys.menu=true;e.preventDefault();return}
 let k=codes[e.code];if(!k||e.metaKey||e.ctrlKey||e.altKey)return
 e.preventDefault()
 if(!e.repeat){openAudio();press(k,'keyboard')}
})
window.addEventListener('keyup',e=>{held.delete(codes[e.code])})
window.addEventListener('blur',()=>{clear();if(keys.scene==='play'&&keys.start)keys.pause=true})
window.addEventListener('pointerdown',()=>{openAudio();keys.pause=false})
let was={}
// A sandboxed phone can run without Gamepad permission.
let allowPad=true
export function gamepad(){
 if(!allowPad)return
 try{return navigator.getGamepads?.()?.[0]}catch{allowPad=false}
}
export function controller(sync=false){
 const gp=gamepad()
 if(!gp||!sync&&keys.scene!=='play')return
 let down=i=>!!gp.buttons[i]?.pressed
 let now={right:gp.axes[0]>.37||down(15),left:gp.axes[0]<-.37||down(14),up:gp.axes[1]<-.37||down(12),down:gp.axes[1]>.37||down(13),spin:down(3),grab:down(7),pickup:down(6),jump:down(1),kick:down(0),punch:down(2),guard:down(4)||down(5),pause:down(9),restart:down(8)}
 if(sync){was=now;return}
 if(down(16))keys.menu=true
 for(let k in now){
  if(now[k]&&!was[k]){openAudio();press(k)}
  else if(!now[k]&&was[k])held.delete(k)
 }
 was=now
}
export function age(){
 clock++
 for(let j=buffer.length-1;j>=0;j--)if(--buffer[j].lifetime<=0)buffer.splice(j,1)
}
export function axes(){
 let x=+held.has('right')-held.has('left'),z=+held.has('down')-held.has('up')
 if(!x&&!z)return [touch.x,touch.z]
 let l=Math.hypot(x,z)||1
 return [x/l,z/l]
}

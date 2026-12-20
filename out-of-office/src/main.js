import {pad,advanceTouch,releaseTouches} from './touch.js'
import {init,anchors} from './physics.js'
import {office} from './office.js'
import {sound} from './sound.js'
import {controller,keys,clear,press,held} from './controls.js'
import {draw,restart,tick,status,sampleJoints,acting,presentation} from './combat.js'
import {renderer,smooth,reducedMotion} from './scene.js'
import {initTitle,drawPhone,showTitle,titleTick,titleStatus,menuPad} from './title.js'
async function game(){
 await init(sound)
 office()
 let manual=false,reel=0,opening=0
 function begin(kind='play',zone=-1){
  releaseTouches();clear();keys.menu=false;keys.pause=false
  const fromTitle=keys.scene==='title'&&kind==='play'&&zone===0
  opening=fromTitle&&!reducedMotion.matches?20:0
  if(kind==='title'){
   keys.training=false
   showTitle();restart();tick()
   if(parent!==window)parent.postMessage('office:title','*')
   return
  }
  if(parent!==window&&kind==='play')parent.postMessage('office:play','*')
  renderer.domElement.style.cursor='none'
  keys.scene=kind==='demo'?'demo':'play'
  keys.training=kind==='training'
  reel=0
  // The title is the opening encounter, waiting for its first input.
  // Keep the cast and their idle poses intact as the camera pulls back.
  if(!fromTitle)restart(false,zone)
 }
 initTitle(begin)
 begin(DEV&&location.search!=='?intro'?'play':'title')
 function simulate(){
  if(keys.menu){begin('title');return}
  if(keys.scene==='title'){titleTick();if(!reducedMotion.matches)tick();return}
  if(pad.portrait)return
  if(opening)opening--
  advanceTouch()
  if(keys.scene==='demo'){
   if(keys.pause)return
   reel++
   if(reel===1)press('left')
   if(reel===17){held.delete('left');press('punch')}
   if(reel===19)held.delete('punch')
   if(reel===76)press('down')
   if(reel===88){held.delete('down');press('kick')}
   if(reel===150)held.delete('kick')
   if(reel===167)press('spin')
   if(reel===168)held.delete('spin')
   if(reel===206){begin('title');return}
  }
  tick()
 }
 function paint(elapsed=17){
  if(keys.scene==='title'){
   draw(reducedMotion.matches?0:titleStatus().age,true)
   drawPhone(elapsed)
  }
  else if(keys.scene==='demo')draw(reducedMotion.matches?0:.154+.211*smooth((reel-154)/52))
  else{
   draw(0,false,reducedMotion.matches?0:smooth(opening/20))
   drawPhone(elapsed)
  }
 }
 paint()
 if(parent!==window){
  parent.postMessage('violet:office-ready','*')
  window.addEventListener('keydown',e=>{
   if(e.code==='Escape'&&keys.scene==='title')parent.postMessage('violet:office-exit','*')
  })
 }
 let prev=performance.now(),debt=.5,suspended=false
 window.addEventListener('message',e=>{
  if(parent===window||e.source!==parent)return
  if(e.data==='office:reset')begin('title')
  if(e.data==='office:sleep'||e.data==='office:wake'){
   suspended=e.data==='office:sleep';prev=performance.now();debt=.5
   releaseTouches();clear()
   if(!suspended)keys.pause=false
  }
 })
 const info=()=>({...status(),scene:keys.scene,reel,title:titleStatus()})
 if(DEV){
  window.test={pad,controller,fixtures:()=>anchors.map(({kind,x,z,dx,dz,lane,loose,parts})=>({kind,x,z,dx,dz,lane,loose,n:parts.length})),status:info,sampleJoints,acting,presentation,step(n=1,show=true){manual=true
    for(let j=0;j<n;j++)simulate()
    if(show)paint()
    return info()
   },live(){manual=false},reset(zone=-1){begin('play',zone)},begin}
 }
 function run(now){
  let elapsed=Math.max(0,Math.min(115,now-prev));prev=now
  if(!manual&&!suspended){
   if(keys.scene==='play')controller();else menuPad()
   debt+=elapsed*.06
   let changed=false
   while(debt>=1){simulate();debt--;changed=true}
   if(changed&&(!keys.pause||pad.portrait))paint(elapsed)
  }
  requestAnimationFrame(run)
 }
 requestAnimationFrame(run)
}
game()

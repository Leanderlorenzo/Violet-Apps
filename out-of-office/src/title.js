import {mobileHud} from './mobile-hud.js'
import {T,renderer,reducedMotion} from './scene.js'
import {pad} from './touch.js'
import {openAudio,sound,listen} from './sound.js'
import {keys,codes,controller,gamepad} from './controls.js'
const studio=new T.Scene(),lens=new T.OrthographicCamera(0,1200,700,0,.1,4000)
lens.position.z=2200
let action,hud,w,h,layoutMode,age=0,rotateAge=0,rotating=false,sideways=false
const treated=new WeakSet()
function tone(root){
 root.traverse(o=>{
  let m=o.material
  if(!m||treated.has(m))return
  treated.add(m)
  let previous=m.onBeforeCompile
  m.onBeforeCompile=function(shader,r){
   previous.call(this,shader,r)
   shader.fragmentShader=shader.fragmentShader.replace('#include <colorspace_fragment>', `#include <colorspace_fragment>
   vec2 pixel=floor(gl_FragCoord.xy);
   float grain=fract(52.982*fract(dot(pixel,vec2(.06711,.005837))));
   gl_FragColor.rgb*=.964+.049*mod(pixel.y,2.);
   gl_FragColor.rgb+=(grain-.5)*.055;`)
  }
 }
 )}
function lighting(){
 const fill=new T.HemisphereLight(0xfff6ff,0x8c83ac,1.151);studio.add(fill)
 const light=new T.DirectionalLight(0xfff4e9,1.829);light.position.set(3.4,4.7,5.24);studio.add(light)
 const rim=new T.DirectionalLight(0x9ecaff,2.877);rim.position.set(-4.8,1.181,-2.391);studio.add(rim)
 const rose=new T.DirectionalLight(0xf1acaf,.814);rose.position.set(4.2,-.664,.071);studio.add(rose)
}
function resize(){
 const dom=renderer.domElement
 const aspect=dom.clientWidth&&dom.clientHeight?dom.clientWidth/dom.clientHeight:pad.w/pad.h
 h=aspect<1.01?Math.min(1600,720/aspect):700;w=h*aspect
 Object.assign(lens,{left:0,right:w,top:h,bottom:0});lens.updateProjectionMatrix()
 if(layoutMode!=='gamepad')layoutMode=pad.active?'touch':'keyboard'
}
export function initTitle(callback){
 action=callback
 resize()
 window.addEventListener('resize',resize)
}
export function showTitle(){
 keys.scene='title';keys.pause=false;age=0;listen(0)
 renderer.domElement.style.cursor='pointer'
}
// Only the rotation guide, movement stick and punch button appear on a phone.
// No panel is constructed on desktop, including on restart or pad changes.
export function drawPhone(elapsed){
 const cover=keys.scene==='title'
 rotating=pad.active&&pad.portrait&&(!cover||!sideways)
 if(!rotating&&(cover||!pad.active||layoutMode==='gamepad'))return
 if(!hud){
  lighting()
  hud=mobileHud(studio)
  tone(hud.root)
 }
 if(rotating){
  if(!reducedMotion.matches)rotateAge+=Math.min(elapsed,67)*.06
  hud.orientation(w,h,rotateAge)
 }else hud.controls(w,h,elapsed)
 renderer.autoClear=false;renderer.clearDepth()
 renderer.render(studio,lens)
 renderer.autoClear=true
}
export function titleTick(){age++}
export function titleStatus(){return {age,w,h,layoutMode,rotating,rotateAge}}
function start(){
 if(pad.portrait){
  if(parent!==window)parent.postMessage('office:request-wide','*')
  return
 }
 openAudio();sound('chime',0,.33);action('play',0)
}
window.addEventListener('keydown',e=>{
 if(keys.scene==='play'||e.metaKey||e.ctrlKey||e.altKey)return
 // With no printed key guide, any gameplay key also
 // opens the scene. Let the same event reach the gameplay handler.
 if(keys.scene==='title'&&codes[e.code]){
  if(!e.repeat)start()
  return
 }
 if(!['Enter','NumpadEnter'].includes(e.code))return
 e.stopImmediatePropagation();e.preventDefault()
 if(!e.repeat)start()
},true)
window.addEventListener('pointerdown',e=>{
 if(keys.scene==='play'||e.button!==0||!e.isPrimary)return
 e.preventDefault();e.stopImmediatePropagation()
 start()
},true)
window.addEventListener('message',e=>{
 if(parent===window||e.source!==parent)return
 if(e.data==='office:sideways'||e.data==='office:upright'){
  sideways=e.data==='office:sideways'
  if(!sideways)rotateAge=0
 }
 if(e.data==='office:start'&&keys.scene==='title'){
  resize()
  start()
 }
})
let previous=false
export function menuPad(){
 const gp=gamepad()
 layoutMode=gp?'gamepad':pad.active?'touch':'keyboard'
 controller(true)
 const held=!!gp&&[0,1,9].some(i=>gp.buttons[i]?.pressed)
 if(held&&!previous)start()
 previous=held
}

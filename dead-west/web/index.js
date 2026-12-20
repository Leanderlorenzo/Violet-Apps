const __PRINT__ = false
import {loadLettering,write} from './lettering.js'
import {cover,menus} from './press.js'
import {prepare} from './figures.js'
import {clamp,texture,grain} from './ink.js'
import {session,names,nextSlot} from './game.js'
import {fieldArt} from './field.js'
import {track} from './sound.js'

const prefs='highmoon.nightwire.1'
const read=()=>{try{return JSON.parse(localStorage.getItem(prefs))||{}}catch{return {}}}
export function highmoon(host) {
  const frame=document.createElement('div'),canvas=document.createElement('canvas')
  frame.className='high-moon'
  frame.style.cssText='position:absolute;inset:0;display:grid;place-items:center;overflow:hidden;background:#09090b;touch-action:none;user-select:none;-webkit-user-select:none;overscroll-behavior:none;-webkit-tap-highlight-color:transparent'
  canvas.tabIndex=0
  canvas.setAttribute('role','application')
  canvas.style.cssText='display:block;position:absolute;touch-action:none;outline:none;cursor:pointer'
  frame.append(canvas);host.replaceChildren(frame)
  const c=canvas.getContext('2d',{alpha:false}),sound=track(),keys=new Set()
  const reduced=matchMedia('(prefers-reduced-motion:reduce)').matches
  let w=360,h=800,scale=1,noise,drawField,drag=null,down=0,active=false
  let lastDraw=-1,g=null,t=0,then=0,painted=-1e5,raf=0,acc=0,status='',best=0,on=true,ready=false
  let slow=0,limited=false
  const scene=()=>g?.mode||'title'
  const enabled=()=>active&&!document.hidden&&!globalThis.__heroAway
  // The gallery and hero can both be open. Neither can roll back the record.
  const high=record=>Number.isSafeInteger(record.bestWave)?Math.max(0,record.bestWave):0
  function syncRecord(){
    if(parent!==window)parent.postMessage({type:'violet:west-record',wave:best},'*')
  }
  function receiveRecord(event){
    if(event.source!==parent||event.data?.type!=='violet:west-best')return
    const wave=event.data.wave
    if(Number.isSafeInteger(wave)&&wave>best){
      best=wave;painted=-1e5;status=''
    }
  }
  const save=()=>{
    const saved=read()
    best=Math.max(best,high(saved))
    syncRecord()
    try{localStorage.setItem(prefs,JSON.stringify({...saved,on,bestWave:best}))}catch{}
  }
  const restore=()=>{const saved=read();on=saved.on!==false;best=Math.max(best,high(saved));sound.enable(on)}
  function resize(){
    const a=frame.clientWidth,b=frame.clientHeight
    if(!a||!b||!active)return
    const fitted=Math.min(b,a*2.4)
    const width=Math.min(a,fitted*.742)
    const prevWidth=w
    w=Math.round(h*width/fitted)
    scale=Math.min(limited?1.4:2,Math.max(1.15,fitted*window.devicePixelRatio/h))
    if(canvas.width===Math.round(w*scale)&&canvas.height===Math.round(h*scale)&&canvas.style.width===width+'px'&&canvas.style.height===fitted+'px')return
    canvas.width=Math.round(w*scale);canvas.height=Math.round(h*scale)
    canvas.style.width=width+'px';canvas.style.height=fitted+'px'
    c.setTransform(canvas.width/w,0,0,canvas.height/h,0,0)
    c.lineCap=c.lineJoin='round';painted=-1e5
    if(w!==prevWidth)drawField=null
  }
  const resizeObs=new ResizeObserver(resize)
  let mouse=null
  function resetInputs(){keys.clear();down=0;drag=null;if(g)g.held=0}
  function pointer(){
    if(!g)return
    const live=scene()==='play'&&!g.player.down
    const [x,y]=mouse||[-1,-1]
    const k=mouse&&live?g.point(x,y,w):0
    const hover=k&&down!=='run'&&down!=='slide'?k:0
    if(g.hover!==hover){g.hover=hover;painted=-1e5}
    // The OS cursor is reserved for controls. Never put a joystick on the field.
    const cursor=!live||hover?'pointer':mouse&&(y<116||y>h-117)?'default':'none'
    if(canvas.style.cursor!==cursor)canvas.style.cursor=cursor
    const label=hover===2?'Pause (P)':hover===4?'Change gun (G)':hover===7?'Reload (R)':
      ''
    if(canvas.title!==label)canvas.title=label
  }
  function hoverAt(e,xy){
    mouse=e.pointerType==='touch'?null:xy
    pointer()
  }
  canvas.onpointerenter=e=>hoverAt(e,point(e))
  canvas.onpointerleave=()=>{mouse=null;pointer()}
  function flipSound(){
    on=!on;sound.enable(on);save()
    if(on){sound.unlock();sound.cue('click');if(scene()==='play')sound.wind(.118)}
    painted=-1e5
    window.violetSound?.sync()
  }
  function handle(k){
    if(!ready||!k||k==='run')return
    if(k===6){
      flipSound()
    }else{
      if(scene()!=='play'||(k<20&&k!==7))resetInputs()
      if([1,5,9,10,11,12,13,14,15].includes(k)||k>=20||(k===2&&scene()==='pause'))sound.unlock()
      const before=scene()
      if(__PRINT__&&before==='title')skip=true
      g.action(k)
      if(before!==scene()){
        if(scene()==='play')sound.wind(.118)
        else if(['pause','rack','title'].includes(scene()))sound.quiet()
        if(scene()==='title'||k===1){
          drawField=null;slow=0
          if(limited){limited=false;resize()}
        }
        acc=0;then=performance.now()
      }
    }
    painted=-1e5
  }
  function pause(){handle(2)}
  function actionAt(x,y) {
    if(!ready||x<0||x>w||y<0||y>h)return 0
    return g.point(x,y,w)||(scene()==='play'?'run':0)
  }
  function point(e){
    const b=canvas.getBoundingClientRect()
    return [(e.clientX-b.left)*w/b.width,(e.clientY-b.top)*h/b.height]
  }
  canvas.onpointerdown=e=>{
    if(!e.isPrimary||e.button!==0||!enabled())return
    e.preventDefault();canvas.focus({preventScroll:true});canvas.setPointerCapture(e.pointerId)
    const [x,y]=point(e)
    if(__PRINT__&&scene()==='title'&&!skip&&t-openedAt<2.78){skip=true;painted=-1e5;return}
    down=actionAt(x,y)
    drag={x,y,u:x,v:y,id:e.pointerId};painted=-1e5
    g.held=down;hoverAt(e,[x,y])
    if(down==='run'||down===7)sound.unlock()
  }
  canvas.onpointermove=e=>{
    if(!ready||!e.isPrimary)return
    const [x,y]=point(e)
    hoverAt(e,[x,y])
    if(!drag||drag.id!==e.pointerId)return
    drag.u=x;drag.v=y
    const d=Math.hypot(x-drag.x,y-drag.y)
    if(down===7&&d>6)down=Math.abs(drag.v-drag.y)>Math.abs(drag.u-drag.x)?'run':'slide'
    g.held=down
    if(d>44){drag.x=x-(x-drag.x)*44/d;drag.y=y-(y-drag.y)*44/d}
  }
  canvas.onpointerup=e=>{
    if(!drag||drag.id!==e.pointerId)return
    const xy=point(e),action=actionAt(...xy)
    if(down==='slide'&&scene()==='play'){
      const dx=drag.u-drag.x
      if(Math.abs(dx)>26)handle(20+nextSlot(g.player.slot,dx<0?1:-1))
    }else if(action===down)handle(action)
    drag=null;down=0;g.held=0;painted=-1e5;hoverAt(e,xy)
  }
  canvas.onlostpointercapture=canvas.onpointercancel=()=>{drag=null;down=0;if(g)g.held=0;pointer()}
  function key(e) {
    if(!enabled()||e.metaKey||e.ctrlKey||e.altKey||e.target?.closest?.('input,textarea,button,[contenteditable]'))return
    const k=e.key.toLowerCase()
    if(!['arrowup','arrowdown','arrowleft','arrowright','a','s','d','w','q','e','p','m',' ','escape','enter','1','2','3','4','5','6','7','8','9','g','n','r'].includes(k))return
    e.preventDefault();e.stopImmediatePropagation()
    if(e.type==='keyup'){keys.delete(k);return}
    if(e.repeat)return
    keys.add(k)
    if(k==='p'||k==='escape')pause()
    if(k==='m')handle(6)
    if(k==='n'&&scene()==='title')handle(5)
    if(k==='r'&&scene()==='play')handle(7)
    if(scene()==='play'&&(k==='q'||k==='e'))handle(20+nextSlot(g.player.slot,k==='q'?-1:1))
    if(k==='g')handle(scene()==='rack'?8:4)
    if(scene()==='pick'&&/^[123]$/.test(k))handle(9+Number(k))
    else if((scene()==='rack'||scene()==='play')&&/^[1-9]$/.test(k))handle(19+Number(k))
    if(k===' '||k==='enter'){
      if(['title','lost','won'].includes(scene()))handle(1)
      else if(scene()==='pause')handle(9)
    }
  }
  function input(){
    const held=(a,b)=>Number(keys.has(a)||keys.has(b))
    let x=held('arrowright','d')-held('arrowleft','a'),y=held('arrowdown','s')-held('arrowup','w')
    if(drag&&down==='run'&&Math.hypot(drag.u-drag.x,drag.v-drag.y)>6){x=drag.u-drag.x;y=drag.v-drag.y}
    return {x,y}
  }
  // Keep the same glass treatment through mid-ride menus. Notify the
  // phone only on transitions, including a swipe home during a ride.
  let inRide=false,front,openedAt=0,first=true,skip=reduced
  const pages=menus()
  function syncGlass(next){
    if(next===inRide)return
    inRide=next
    if(next)host.dispatchEvent(new Event("highmoon-start"))
    if(parent!==window)parent.postMessage({type:'violet:highmoon',inRide},'*')
  }
  function draw(){
    if(!noise)noise=grain()
    if(scene()==='play'){
      drawField??=fieldArt(w,h)
      drawField(c,g,reduced,limited)
      texture(c,noise,w,h,reduced?0:t,__PRINT__?.24:.44,limited)
    }else if(scene()==='title'){
      if(!front){
        front=cover();openedAt=t
        if(__PRINT__&&!first)skip=true
        first=false
      }
      front(c,w,t-openedAt+(skip?4:0),down,best,on,g,reduced)
    }else{
      pages(c,w,g,down,best,on)
    }
    if(scene()!=='title')front=null
    const id=scene()+' '+g.wave+' '+on+' '+g.player.slot+' '+g.night+' '+g.nightmare
    if(status!==id){
      // Keep the covers and menus silver. Preserve the ride's original red ink.
      if(!__PRINT__)frame.style.filter=scene()==='play'?'none':'grayscale(1)'
      syncGlass(['play','pick','rack','pause'].includes(scene()))
      status=id;frame.dataset.state=scene();frame.dataset.wave=g.wave
      frame.dataset.gun=names[g.player.slot];frame.dataset.hunt=String(!!g.night);frame.dataset.nightmare=String(!!g.nightmare)
      pointer()
      const scores='Wave '+g.wave+'. Your best '+best+'. High score '+Math.max(best,30)+'. '
      const label={
        title:'Dusk, Night or Nightmare. N changes time. Space to ride.',
        lost:scores+'Press Space to ride again, or choose Title to finish.',
        won:scores+'Ten waves cleared. Press Space to ride on, or choose Title to finish.',
        pick:'Pick one perk. Press 1, 2 or 3.',
        pause:'Press G to change gun or P to resume.',
        rack:'Choose a gun with keys 1 to 9. Escape to return.',
        play:names[g.player.slot]+'. Drag or use WASD to run. Release to fire. Tap a bottom weapon, press Q or E, or swipe across the cartridges to change gun. Tap the name or press G to see all nine. P to pause.'
      }[scene()]||'Space to ride again.'
      canvas.setAttribute('aria-label','Dead West. '+label+' M to toggle sound.')
    }
  }
  function tick(now){
    if(!enabled()||!ready)return
    const dt=clamp((now-then)/1000,0,.1);then=now;t+=dt
    if(scene()==='play'){
      // Fall back only under sustained load, never on a single long
      // upload. Retain the same actor sampling, motion and simulation.
      if(!limited&&g.time>.35){
        slow=Math.max(0,slow+(dt>.027?1:-2))
        if(slow>=16){limited=true;resize()}
      }
      const control=input()
      // Cap catch-up at four physics ticks. After a late WebKit paint a
      // longer integration makes a runner jump, then increases the next frame's cost.
      acc+=Math.min(dt,4/120)
      const steps=Math.round(acc*120)
      if(steps){g.advance(control.x,control.y,w,steps);acc-=steps/120}
      if(Math.floor(g.time*3)!==Math.floor((g.time-dt)*3))sound.night(g.dark*(g.boss?.life>0?1.12:.56),g.wave,g.nightmare,g.time)
      if(scene()!=='play'){
        resetInputs();sound.wind(.041)
        if(scene()!=='pick'){best=Math.max(best,g.wave);save()}
      }
    }
    const lettering=!__PRINT__&&t-openedAt<2.7
    const delay=scene()==='play'?0:scene()==='title'&&!reduced?(lettering?16:32):500
    if(now-painted>=delay && (delay || painted<0 || g.time!==lastDraw)){painted=now;lastDraw=g.time;draw()}
    raf=requestAnimationFrame(tick)
  }
  function blur(){
    resetInputs();mouse=null;pointer()
    if(scene()==='rack')handle(8)
    if(scene()==='play')pause()
  }
  function visibility(){
    cancelAnimationFrame(raf)
    if(!enabled()){blur();sound.quiet();return}
    if(!ready)return
    then=performance.now();painted=-1e5;raf=requestAnimationFrame(tick)
  }
  function onClose(){
    if(!active)return
    active=false;visibility();resizeObs.disconnect()
    window.removeEventListener('message',receiveRecord)
    syncGlass(false);status=''
    window.removeEventListener('keydown',key,true);window.removeEventListener('keyup',key,true);window.removeEventListener('blur',blur)
    document.removeEventListener('visibilitychange',visibility);window.removeEventListener('violet-visibility',visibility)
    drawField=null;sound.close()
  }
  function onOpen(){
    if(active)return
    active=true
    if(!ready)Promise.all([prepare(),loadLettering()]).then(()=>{if(!ready)g=session(sound.cue);ready=true;if(active)visibility()}).catch(err=>{
      console.error(err)
      canvas.setAttribute('aria-label','WebAssembly is required to run Dead West.')
      loadLettering().then(()=>write(c,'WEBASSEMBLY REQUIRED',w/2,h/2,20)).catch(()=>{frame.textContent='Dead West could not open its artwork.'})
    })
    window.addEventListener('message',receiveRecord)
    restore();window.violetSound?.bind(()=>on,flipSound);syncRecord();resizeObs.observe(frame);resize()
    window.addEventListener('keydown',key,true);window.addEventListener('keyup',key,true);window.addEventListener('blur',blur)
    document.addEventListener('visibilitychange',visibility);window.addEventListener('violet-visibility',visibility)
    visibility()
  }
  return {onOpen,onClose}
}

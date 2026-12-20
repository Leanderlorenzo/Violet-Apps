// Exercise the actual pointer listeners and WASM frame loop in a simulated viewport.
import fs from 'node:fs'
import vm from 'node:vm'
import assert from 'node:assert/strict'
const html=fs.readFileSync(process.argv[2]||'dist/Night Shift Ink.html','utf8')
const runtime=html.split('<script>')[1].split('</script>')[0]
async function check(w,h,safeTop,safeBottom,safeSides,hz,cost,turn){
 let next,clock=0,wall=100,drawn=0,g
 const listeners={},body={clientWidth:w-safeSides*2,clientHeight:h-safeTop-safeBottom}
 const c={style:{},getContext(){return {putImageData(img){
  assert.equal(img.width,c.width);assert.equal(img.height,c.height);drawn++
 }}},addEventListener(k,f){listeners[k]=f},setPointerCapture(){},
 getBoundingClientRect(){let width=parseFloat(c.style.width),height=parseFloat(c.style.height)
 return {left:(w-width)/2,top:safeTop+(body.clientHeight-height)/2,width,height}}}
 const page={innerWidth:w,innerHeight:h,atob,
  performance:{now(){clock+=cost;return clock}},
  localStorage:{getItem(){return null},setItem(){}},
  WebAssembly:{async instantiate(bytes){
    let q=await WebAssembly.instantiate(bytes);g=q.instance.exports;return q}},
  document:{body,hidden:false,addEventListener(k,f){listeners[k]=f},querySelector(){return c},getElementById(){return {remove(){}}}},
  requestAnimationFrame(fn){next=fn},addEventListener(k,f){listeners[k]=f},
  ImageData:class{constructor(p,w,h){assert.equal(p.length,w*h*4);this.width=w;this.height=h}}
 }
 await vm.runInNewContext(runtime,page)
 const frame=(seconds)=>{for(let i=0;i<Math.round(seconds*hz);i++){wall+=1000/hz;next(wall)}}
 const pointer=(k,x,y,id=1)=>{
  let r=c.getBoundingClientRect()
  listeners[k]({button:0,pointerId:id,clientX:r.left+x,clientY:r.top+y,preventDefault(){}})
 }
 frame(1)
 const {width:a,height:b}=c.getBoundingClientRect()
 assert.equal(a<b,w<h)
 assert.ok(drawn>=19&&drawn<=21,"Ink frame rate "+drawn)
 // First walk to open floor near the first patrol, without selecting it.
 // The ground tap sits outside the guard hit area in both layouts.
 const nearX=a/2+(a<b?.298*a:.568*b),nearY=b/2+(a<b?.386*a:.168*b)
 pointer('pointerdown',nearX,nearY)
 pointer('pointerup',nearX,nearY)
 assert.equal(g.status(10),0,'this must be an ordinary movement order')
 frame(1.19)
 assert.equal(g.status(11),1,'walking nearby should trigger contact')
 frame(1.7)
 assert.equal(g.status(4),1,'ground-only takedown')
 assert.equal(g.status(12),1)
 g.boot(0,0);g.restore(0,0,0);frame(1)
 const x=a/2+(a<b?.410*a:.784*b),y=b/2+(a<b?.345*a:.094*b)
 pointer('pointerdown',x-9,y+4)
 assert.equal(g.status(10),1,'tap should select first moving guard')
 pointer('pointermove',x-1,y-4)
 pointer('pointerdown',15,50,2)
 pointer('pointerup',15,50,2)
 frame(.24)
 assert.equal(g.status(10),1,'thumb drift or second finger must not cancel')
 pointer('pointerup',x,y)
 frame(.09)
 if(turn){
  body.clientWidth=b;body.clientHeight=a;listeners.resize()
  assert.equal(c.width>c.height,a<b)
 }
 frame(.83)
 assert.equal(g.status(11),1,'automatic contact')
 const r=c.getBoundingClientRect()
 pointer('pointerdown',r.width-22,20);pointer('pointerup',r.width-22,20)
 frame(.1);assert.equal(g.status(0),1)
 const paused=drawn;frame(.18);assert.equal(drawn,paused)
 pointer('pointerdown',r.width/2,r.height/2-37);pointer('pointerup',r.width/2,r.height/2-37)
 frame(1.65)
 assert.equal(g.status(0),0);assert.equal(g.status(4),1)
 assert.equal(g.status(11),0);assert.equal(g.status(3),3)
 console.log(w+' × '+h+' at '+hz+' Hz, '+(turn?'mid-chase rotation, ':'')+'proximity, tap, follow, hold, pause and finish passed.')
}
for(const test of [[320,568,20,0,0,30,26,0],[360,800,36,0,0,30,9,1],[390,844,47,34,0,60,9,0],[430,932,59,34,0,60,28,0],[844,390,0,21,47,30,12,1],[740,360,0,0,0,60,9,0]])await check(...test)

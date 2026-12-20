// Exercise the browser host without a DOM or device. The rasterizer runs normally,
// while the simulated paint timer reports 39 ms for the first two windows.
import fs from 'node:fs'
import vm from 'node:vm'
import assert from 'node:assert/strict'
const html=fs.readFileSync(process.argv[2]||'dist/Night Shift Ink.html','utf8')
let next,clock=0,frames=0
let inputs={}
const surface={
 style:{},getContext(){return {putImageData(image){frames++;assert.equal(image.width,surface.width)}}},
 addEventListener(name,callback){inputs[name]=callback},setPointerCapture(){},
 getBoundingClientRect(){return {left:0,top:0,width:1280,height:720}}
}
const context={
 innerWidth:1280,innerHeight:720,atob,
 performance:{now(){clock+=frames<120?39:9;return clock}},
 localStorage:{getItem(){return null},setItem(){}},
 document:{hidden:false,addEventListener(){},querySelector(){return surface},getElementById(){return {remove(){}}}},
 requestAnimationFrame(fn){next=fn},addEventListener(name,fn){inputs[name]=fn},
 ImageData:class{constructor(p,w,h){assert.equal(p.length,w*h*4);this.width=w}}
}
await vm.runInNewContext(html.split('<script>')[1].split('</script>')[0],context)
let wall=0;const advance=(n)=>{for(let i=0;i<n;i++)next((wall++)*50)}
advance(59);assert.equal(surface.width,1152)
advance(2);assert.equal(surface.width,991)
advance(60);assert.equal(surface.width,852)
advance(65);assert.equal(surface.width,852)
let contact={button:0,pointerId:8,clientX:1240,clientY:34,preventDefault(){}}
inputs.pointerdown(contact);inputs.pointerup(contact)
advance(1);const paused=frames
advance(3);assert.equal(frames,paused)
contact.clientX=640;contact.clientY=300
inputs.pointerdown(contact);inputs.pointerup(contact)
advance(3);assert.equal(frames,paused+3)
inputs.keydown({key:'Escape'})
advance(1)
const frozen=frames
inputs.keydown({key:'Escape',repeat:true})
advance(3)
assert.equal(frames,frozen)
inputs.keydown({key:'Escape'})
advance(3)
assert.equal(frames,frozen+3)
console.log('Browser timing, frame resizing, taps and Escape pause/resume passed.')

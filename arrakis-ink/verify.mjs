import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
let html=readFileSync("dist/Arrakis.html","utf8");
let data=Buffer.from(html.match(/atob\('([A-Za-z0-9+/=]+)'\)/)[1],"base64");
const game=async(w=200,h=360,m=1)=>{const {instance:{exports:g}}=await WebAssembly.instantiate(data);g.size(w,h);g.boot(m,0);g.advance(.016);g.pixels();return g};
const load=g=>new Uint8Array(g.memory.buffer,g.storage(),g.bytes());
let samples=[];
for(let rate of [20,30,40,60,90,120]){
 let g=await game();g.key(16,1);g.key(16,0);
 let pixels=new Uint32Array(g.memory.buffer,g.pixels(),360*200);
 let frames=n=>{for(let i=0;i<n;i++){
   pixels.fill(0x0cac23ef);
   g.advance(1/rate);g.pixels();
   assert(!pixels.includes(0x0cef23ac));
 }};
 frames(rate*6);assert(g.status(3)===3&&g.status(11)===1&&g.status(1)>25);
 assert.equal(g.status(27),2);
 samples.push(g.status(4));
 // Resume the dive check after the first spice truck shot.
 frames(rate*3);assert.equal(g.status(27),0);
 g.contact(1,100,231);g.contact(2,123,297);frames(rate);assert(g.status(5)>.90);
 g.contact(3,123,297);frames(rate/2);assert(g.status(6)>.90);
 g.pauseGame();for(let i=1;i<=6;i++){g.key(2048,1);frames(1);assert.equal(g.status(26),i%6)}
 let d=g.status(4);frames(1);assert.equal(g.status(4),d);
 let b=await game();load(b).set(load(g));b.restore();b.contact(1,100,80);assert.equal(b.status(1),g.status(1));assert.equal(b.status(4),d);
 g.key(512,1);g.key(16,1);assert.equal(g.status(1),20);
}
let g=await game(720,405,0);g.key(16,1);g.key(16,0);g.key(2,1);
for (let i=0;i<30;i++)g.advance(.025);
assert(g.status(2)>.6);
g.key(2048,1);g.advance(.04);assert.equal(g.status(26),1);
let b=await game();load(b).set(load(g).slice(0,-8));b.restore();b.key(16,1);
assert.equal(b.status(4),g.status(4));assert.equal(b.status(25),0);
assert(Math.max(...samples)-Math.min(...samples)<.25);
console.log("Wasm OK, no stale pixels. Distance after six seconds at 20, 30, 40, 60, 90 and 120 Hz",samples);

// Drive the bundled page's own pointer handlers and animation-frame loop.
// A minimal screen host exercises resize, checkpoint and pointer capture
// independently of WebAssembly simulation tests above.
import {runInNewContext} from 'node:vm';
const store=new Map();
async function mobilePage(){
 let events={},tick,clock=0,core,draws=0,captured=-1;
 const on=(type,cb)=>events[type]=cb;
 const canvas={
  clientWidth:390,clientHeight:789,
  addEventListener:on,setPointerCapture:id=>captured=id,
  getBoundingClientRect(){return {width:this.clientWidth,height:this.clientHeight,left:0,top:47}},
  getContext:()=>({putImageData:im=>{
   assert.equal(im.p.length,canvas.width*canvas.height*4);draws++;
  }})
 };
 const page={canvas,localStorage:{setItem:(k,v)=>store.set(k,v),getItem:k=>store.get(k)},
  document:{addEventListener:on,body:{classList:{add(){},remove(){}}},querySelector:()=>canvas},
  WebAssembly:{instantiate:async bytes=>{const app=await WebAssembly.instantiate(bytes);core=app.instance.exports;return app}},
  ImageData:class{constructor(p){this.p=p}},
  requestAnimationFrame:f=>tick=f,addEventListener:on,atob,btoa,performance:{now:()=>clock},
  innerWidth:390,innerHeight:844,devicePixelRatio:3,matchMedia:()=>({matches:false}),
  navigator:{maxTouchPoints:5},console:{error(e){throw e}}
 };
 page.window=page;
 await runInNewContext(html.split('<script>')[1].split('</script>')[0],page);
 function frames(n){for(let i=0;i<n;i++){clock+=50;tick(clock)}}
 function send(type,x,y,id=1){events[type]({type,pointerId:id,clientX:x,clientY:y+47})}
 frames(1);assert(draws&&canvas.height>canvas.width&&core.status(0)===0);
 send('pointerdown',158,582);frames(1);assert.equal(captured,1);assert.equal(core.status(0),1);
 return {core,send,frames,canvas,events};
}
{
 let {core,send,frames,canvas,events}=await mobilePage();
 send('pointermove',167,678);frames(18);assert(core.status(5)>.96);
 send('pointerdown',33,81,2);send('pointerup',33,81,2);frames(1);
 assert.equal(core.status(0),1);assert(core.status(5)>.96);
 send('pointerup',167,678);frames(10);assert(core.status(6)>.9);
 send('pointerdown',182,631);send('pointermove',209,610);frames(9);
 // A short correction should still be controllable during a breach.
 assert(core.status(2)>.19&&core.status(2)<.36);
 assert(canvas.width>=780&&canvas.height>=1578);
 canvas.clientWidth=789;canvas.clientHeight=390;events.resize();frames(4);
 assert(canvas.width>canvas.height);
 canvas.clientWidth=390;canvas.clientHeight=789;events.resize();frames(2);
 send('pointerdown',355,43);send('pointerup',355,43);frames(1);
 assert.equal(core.status(0),2);
 function tap(id){
  const r=i=>core.menuRect(id,i),x=(r(0)+r(2)/2)*390,y=(r(1)+r(3)/2)*789;
  send('pointerdown',x,y);send('pointerup',x,y);frames(1);
 }
 tap(3);tap(7);assert.equal(core.status(26),1);
 const dist=core.status(4);events.pagehide();assert(store.size);
 const again=await mobilePage();
 assert(Math.abs(again.core.status(4)-dist)<.6);assert.equal(again.core.status(26),1);
 console.log('Page controls OK. Gentle steering, touch isolation, rotation, pause, eclipse and persisted hunt.');
}

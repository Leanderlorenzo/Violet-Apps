import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import {performance} from 'node:perf_hooks'
{
 const source=readFileSync(new URL("shell.html",import.meta.url),'utf8')
 const keys=source.match(/const bindings=\{([^}]+)\}/)[1].split(',')
 assert.deepEqual(keys.filter(k=>k.endsWith(':1')),['Space:1'])
 assert(!source.includes('KeyE:'))
 assert(source.includes("riding ? +keys.has('KeyD')-keys.has('KeyA')"))
 assert(!/brace|each flash/i.test(source))
 assert(source.includes("e.code==='Enter'&&g.status(0)!==1"))
 assert(source.includes('e.repeat||keys.has(e.code)'))
}
const file=new URL('build/sand.wasm',import.meta.url)
const module=await WebAssembly.compile(readFileSync(file))
const game=()=>new WebAssembly.Instance(module).exports
assert.equal(WebAssembly.Module.imports(module).length,0)
for(const fps of [20,24,30,45,60,90,120]){
 const g=game()
 g.size(512,288);g.boot(0,0,0)
 const tick=t=>{for(let i=0;i<Math.round(t*fps);i++)g.advance(1/fps)}
 g.key(1);g.move(0,1,.67);tick(3.5)
 const z=g.status(9)
 assert(z>1250&&z<1490)
 g.key(2);tick(2);assert.equal(g.status(9),z)
 g.key(2);g.key(1);tick(.1)
 assert.equal(g.status(4),0);assert(g.status(15)>0);tick(.5)
 assert.equal(g.status(4),1)
 tick(5);assert.equal(g.status(0),2)
 tick(2);g.key(1);assert.equal(g.status(0),1)
 assert.equal(g.status(1),0);assert.equal(g.status(10),1)
 console.log('Crossing, pause, thumper, death and retry at',fps,'Hz')
}
const g=game()
g.size(509,240);g.boot(0,3,0);g.touchMode(1)
function tap(x,y){g.contact(1,x,y);g.contact(3,x,y)}
const tick=t=>{for(let i=0;i<Math.round(t*30);i++)g.advance(1/30)}
tap(360,193);g.contact(1,80,173);g.contact(2,80,150);tick(3.6);g.contact(3,80,150)
assert(!g.status(10));tap(466,205);tick(.8)
g.contact(1,108,160);g.contact(2,108,131);tick(2.97);g.contact(3,108,131)
for(let i=0;i<115&&!g.status(6);i++)g.advance(1/30)
assert(g.status(6));tap(254,208);tick(.2);assert.equal(g.status(4),5)
const before=performance.now()
for(let i=0;i<120;i++){
 g.advance(1/30)
 const start=g.pixels()
 const view=new Uint8Array(g.memory.buffer,start,509*240*4)
 assert.equal(view[3],255)
 g.audio(1600,48000)
}
console.log('Mean render, audio and simulation time during the ride',((performance.now()-before)/120).toFixed(2),'ms')
assert.equal(g.status(11),1);assert.equal(g.status(4),5);assert.equal(g.status(18),0);assert(g.status(19)>65)
assert.equal(g.status(21),1)
tick(12);assert.equal(g.status(1),4);assert.equal(g.status(10),1);assert.equal(g.status(18),0)
console.log('Touch resume, thumper, mount and hands-free landing passed')
for(let stage=0;stage<6;stage++)for(let timing=0;timing<6;timing++){
 const m=game()
 m.size(509,240);m.boot(0,stage,0);m.touchMode(1-timing%2)
 const fps=[20,24,30,45,60,120][timing]
 const play=t=>{for(let i=0;i<Math.round(t*fps);i++)m.advance(1/fps)}
 const action=()=>{if(timing%2)m.key(1);else{m.contact(1,465,204);m.contact(3,465,204)}}
 action();m.move(0,1,.68);play(3.6);m.move(0,0,0)
 assert(!m.status(10));action();if(!timing)action()
 play(.83);m.move(0,1,.68);play(2.87);m.move(0,0,0)
 for(let i=0;i<fps*3&&m.status(4)!==3;i++)m.advance(1/fps)
 assert.equal(m.status(4),3)
 assert(m.status(25)>92)
 if(timing===1){action();play(.12);assert.equal(m.status(17),0)}
 if(timing===2){play(1.72);action()}
 if(timing<3){
  play(1.9);assert.equal(m.status(11),0);assert.notEqual(m.status(4),3)
  continue
 }
 for(let i=0;i<fps*1.4&&!m.status(6);i++)m.advance(1/fps)
 assert(m.status(6),'Window missing on crossing '+(stage+1))
 play(timing===5 ? .60 : .13);action();play(.11);assert.equal(m.status(11),1)
 assert.equal(m.status(21),1-timing%2)
 if(timing===4){
  play(24)
  assert.equal(m.status(18),0)
  assert.equal(m.status(10),1)
  assert.equal(m.status(1),(stage+1)%6)
  if(stage===5)assert.equal(m.status(0),4)
 }else{
  const dir=timing===3?-1:1
  play(1.02)
  const initial=m.status(20)
  m.move(dir,0,.68);play(.73)
  assert((m.status(20)-initial)*dir>=13)
  assert(m.status(22)*dir>88)
  assert(m.status(23)*dir>32)
  m.move(-dir,0,.68);play(.8)
  assert(m.status(22)*dir<-88)
  m.move(0,0,0);play(.7)
  assert.equal(m.status(19),100)
 }
}
console.log('Six crossings tested for double tap, early, late, successful catches, steering both ways and hands-free arrivals.')
// Replay identical approaches with and without repeated action presses.
// Neither position, steering, grip nor landing may change.
for(const mobile of [0,1]){
 const pair=[game(),game()]
 for(const p of pair){
  p.size(509,240);p.boot(0,5,0);p.touchMode(mobile)
  const tick=t=>{for(let i=0;i<Math.round(t*30);i++)p.advance(1/30)}
  p.key(1);p.move(0,1,.68);tick(3.6);p.key(1);tick(3.7);p.move(0,0,0)
  for(let i=0;i<120&&!p.status(6);i++)p.advance(1/30)
  assert(p.status(6))
  p.key(1);tick(.1);assert.equal(p.status(4),5)
 }
 for(let frame=0;frame<730&&pair[0].status(4)===5;frame++){
  if(frame%4===0){pair[1].key(1);pair[1].contact(1,466,204);pair[1].contact(3,0,0)}
  for(const p of pair)p.advance(1/30)
  for(const i of [4,8,9,15,18,19,20,21,22,23])assert.equal(pair[0].status(i),pair[1].status(i))
 }
 assert.notEqual(pair[0].status(4),5)
}
console.log('Space and touch taps while riding have zero effect on both input modes.')
// Portrait, tablet, wide phone with a cutout and the Violet website frame.
for(const [w,h,l,t,r,b] of [[240,533,0,32,0,18],[260,490,0,0,0,0],[320,400,0,0,0,0],[533,240,30,0,30,12],[640,212,0,0,0,0],[360,288,0,0,0,0],[480,1066,0,62,0,40],[483,1073,0,62,0,40],[960,540,54,0,54,18],[977,439,48,0,48,16],[720,720,0,0,0,0]]){
 const m=game()
 m.size(w,h);m.insets(l,t,r,b,1);m.boot(0,0,0);m.touchMode(1)
 const tick=seconds=>{for(let i=0;i<Math.round(seconds*60);i++)m.advance(1/60)}
 const tap=(x,y)=>{m.contact(1,x,y);m.contact(3,0,0)}
 const frame=()=>{const data=new Uint8Array(m.memory.buffer,m.pixels(),w*h*4)
  let visible=0;for(let i=3;i<data.length;i+=4){assert.equal(data[i],255);if(data[i-3])visible++}assert(visible>w*h*.98)}
 const f=w>=480&&h>=424?2:1
 const x=w*.2,y=h*.65,rad=.16*Math.min(h,w*1.18)
 frame();tap(w*.6,h*.85);assert.equal(m.status(0),1)
 m.contact(1,x,y);m.contact(2,x,y-.66*rad)
 tick(3.5);frame()
 assert.equal(m.status(10),0)
 // The off hand can plant the lure while the walking thumb stays down.
 m.contact(4,w-r-43*f,h-b-36*f);tick(.54);frame()
 assert.equal(m.status(4),1);assert.equal(m.status(27),1)
 m.contact(2,x,y-rad);tick(1.85);m.contact(3,0,0)
 for(let i=0;i<230&&!m.status(6);i++)tick(.016)
 assert(m.status(6));frame()
 tap(w-r-43*f,h-b-36*f);tick(.25);assert.equal(m.status(4),5)
 assert.equal(m.status(21),1);tick(1.3);frame()
 m.contact(1,x,y);m.contact(2,x+12,y);m.contact(4,w-r-43*f,h-b-36*f)
 assert.equal(m.status(27),0);m.contact(3,0,0)
 assert.equal(m.status(19),100);frame()
 tap(w-r-18*f,t+19*f);assert.equal(m.status(0),3);frame()
 tap(w*.72,h*.68);assert.equal(m.status(2),1);assert.equal(m.status(0),3)
 tap(w*.5,h*.565);assert.equal(m.status(0),1)
 m.size(512,240);m.insets(0,0,0,0,1);m.pixels()
 assert.equal(m.status(4),5);assert.equal(m.status(21),1);tap(495,17);tap(486,17)
 assert.equal(m.status(26),1)
 console.log(w+'x'+h,'two-thumb lure, catch, automatic riding, sound, rotation, resume and exit passed')
}

import {start} from './browser.mjs'
import assert from 'node:assert/strict'
const {page:p,browser}=await start()
try{
 await p.waitForFunction(()=>window.test)
 await p.evaluate(()=>{test.step(0);test.pad.active=true;dispatchEvent(new Event('resize'));test.begin('title')})
 const step=n=>p.evaluate(n=>test.step(n),n)
 const snap=async tag=>{await step(3);await p.screenshot({path:(process.argv[2]||'tour')+tag+'.png'})}
 for(let [w,h] of [[844,390],[393,852],[320,568],[768,1024],[1024,768],[740,360]]){
  await p.setViewportSize({width:w,height:h})
  await p.waitForFunction(w=>test.pad.w===w,w)
  await p.evaluate(()=>test.begin('title'));await step(42)
  await snap(w+'title')
  let a=await step(0)
  assert.equal(a.title.layoutMode,'touch')
  await p.mouse.click(w*.735,h*.66)
  a=await step(8)
  if(h>w){assert.equal(a.scene,'title');assert.ok(a.title.rotating);continue}
  assert.equal(a.scene,'play')
  assert.equal(a.cast[0][6],'idle')
  await snap(w+'play')
 }
 console.log('PASS')
}finally{await browser.close()}

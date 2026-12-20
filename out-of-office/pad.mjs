import {start} from './browser.mjs'
import assert from 'node:assert/strict'
const {page:p,browser}=await start()
try{
 await p.waitForFunction(()=>!!window.test)
 await p.evaluate(()=>{
  const pad={axes:[0,0],buttons:Array.from({length:17},()=>({pressed:false}))}
  Object.defineProperty(navigator,'getGamepads',{value:()=>[pad]})
  window.hold=i=>{for(const [j,b] of pad.buttons.entries())b.pressed=j===i}
  test.begin('title')
 })
 const until=f=>p.waitForFunction(f,null,{timeout:6000})
 const set=async i=>{
  await p.evaluate(i=>hold(i),i)
  await p.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))))
 }
 await set(1)
 await until(()=>test.status().scene==='play')
 await p.waitForTimeout(110)
 assert.equal(await p.evaluate(()=>test.status().cast[0][6]),'idle')
 await set(-1)
 await set(1)
 await until(()=>test.status().cast[0][3]>0)
 console.log('Circle jumps, held menu press ignored')
 await set(-1)
 await p.evaluate(()=>test.reset())
 await set(4)
 await until(()=>test.status().cast[0][6]==='block')
 await set(-1)
 await p.evaluate(()=>test.reset())
 await set(0)
 await until(()=>test.status().stats.attacks.includes('knee'))
 await set(-1)
 await p.evaluate(()=>test.reset())
 await set(2)
 await until(()=>test.status().stats.attacks.includes('jab'))
 await set(-1)
 await p.evaluate(()=>test.reset())
 await set(6)
 await until(()=>test.status().stats.pickups[0]==='chair')
 await set(-1)
 console.log('Guard, kick, punch and pickup passed')
 const measure=()=>p.evaluate(()=>{
  test.step(0);test.reset();dispatchEvent(new KeyboardEvent('keydown',{code:'KeyJ'}))
  let scans=[],pull=[]
  for(let k=0;k<188;k++){
   const a=test.step(1,false)
   if(a.scans)scans.push(k)
   pull.push(a.pull)
  }
  return [scans.length,Math.max(...pull)]
 })
 const full=await measure()
 console.log('Scan frames and zoom',full)
 assert.ok(full[0]>0&&full[1]>.05)
 await p.emulateMedia({reducedMotion:'reduce'})
 await until(()=>matchMedia('(prefers-reduced-motion:reduce)').matches)
 assert.deepEqual(await measure(),[0,0])
 console.log('PASS')
}finally{await browser.close()}

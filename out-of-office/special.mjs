import {start,attachPad} from './browser.mjs'
import assert from 'node:assert/strict'
const {page:p,browser}=await start()
const render=process.argv.includes('save')
const sequences={
 juggle:[[0,'down'],[0,'punch'],[1,'-down'],[1,'-punch'],[16,'jump'],[18,'-jump'],[22,'punch'],[25,'-punch']],
 spin:[[0,'spin'],[0,'-spin']],toss:[[0,'grab'],[0,'-grab']],
 sweep:[[0,'down'],[0,'kick'],[1,'-down'],[1,'-kick']],lift:[[0,'down'],[0,'punch'],[1,'-down'],[1,'-punch']],
 rush:[[0,'right'],[1,'-right'],[3,'right'],[4,'-right'],[6,'punch'],[7,'-punch']],
 knee:[[0,'right'],[1,'-right'],[3,'right'],[4,'-right'],[6,'kick'],[7,'-kick']],
 hammer:[[0,'jump'],[3,'-jump'],[6,'punch'],[7,'-punch']],kick:[[0,'kick'],[104,'-kick']]
}
const step=(n,paint=false)=>p.evaluate(([n,paint])=>test.step(n,paint),[n,paint])
try{
 await p.waitForFunction(()=>!!window.test)
 await attachPad(p)
 await step(0)
 for(let [name,seq] of Object.entries(sequences)){
  await p.evaluate(zone=>test.reset(zone),name==='kick'?1:0)
  let s,frames=[1,6,10,13,16,19,22,26,29,33,40,51,70,82,99,111,127,146]
  for(let i=0;i<147;){
   for(let [,k] of seq.filter(a=>a[0]===i))await p.evaluate(k=>padButton(k.replace('-',''),k[0]!=='-'),k)
   let end=Math.min(...seq.filter(a=>a[0]>i).map(a=>a[0]),...frames.filter(x=>x>i),147)
   s=await step(end-i,render&&frames.includes(end));i=end
   if(render&&frames.includes(i))await p.screenshot({path:'qa-'+name+i+'.png'})
   if(i===40||i===146)console.log(name,i,s.stats.attacks,s.stats.hits,s.stats.throws,s.physics.loose,s.cast[0][6])
  }
  if(name==='juggle')assert.equal(s.stats.juggles,1)
  else if(name!=='kick'){assert.ok(s.stats.hits>0);assert.ok(s.stats.attacks.includes(name==='toss'?'grab':name))}
  if(name==='toss')assert.equal(s.stats.throws,1)
  if(name==='kick')assert.ok(s.physics.loose.includes('glass'))
 }
 await p.evaluate(()=>test.reset())
 const flick=()=>p.evaluate(()=>{padButton('down',true);padButton('down',false)})
 await flick();await step(3);await flick()
 let slip=await step(11)
 assert.equal(slip.cast[0][6],'weave');assert.ok(slip.cast[0][2]>.5)
 await p.keyboard.press('k');slip=await step(3)
 assert.equal(slip.cast[0][6],'knee')
 console.log('Sidestep to kick passed')
 console.log('PASS')
}finally{await browser.close()}

import assert from 'node:assert/strict'
import {start,attachPad} from './browser.mjs'

const {page,browser}=await start('test.html',852,393)
try{
 await page.waitForFunction(()=>window.test)
 await attachPad(page)
 const runs=await page.evaluate(()=>{
  test.step(0)
  const distance=(a,b)=>Math.hypot(...a.map((n,i)=>n-b[i]))
  const key=code=>{
   for(const type of ['keydown','keyup'])dispatchEvent(new KeyboardEvent(type,{code}))
  }
  const touch=x=>{
   for(const type of ['pointerdown','pointerup']){
    document.querySelector('canvas').dispatchEvent(new PointerEvent(type,{pointerId:5,pointerType:'touch',clientX:x,clientY:180,bubbles:true}))
   }
  }
  const log={}
  for(const mode of ['neutral','punch','swing','touch','hold','close']){
   test.reset(mode==='swing'?1:0)
   test.pad.active=mode==='touch'
   dispatchEvent(new Event('resize'))
   if(mode==='hold')padButton('guard',true)
   else if(mode==='touch')touch(100)
   else if(mode==='close')dispatchEvent(new KeyboardEvent('keydown',{code:'KeyD'}))
   else key('KeyS')
   let old,hits=0,stats,peak=0
   const frame=[],contact=[]
   for(let tick=1;tick<=164;tick++){
    if(mode==='close'&&tick===12){
     dispatchEvent(new KeyboardEvent('keyup',{code:'KeyD'}))
     key('KeyJ')
    }
    if(tick===59||tick===76){
     if(mode==='punch'||mode==='swing')key('KeyJ')
     if(mode==='touch')touch(660)
    }
    const s=test.step(1,false)
    stats=s.stats
    const [hero,rival]=test.acting()
    const [action,t]=s.cast[0].slice(6,8)
    const glove=rival.hands[0],lead=hero.hands[1]
    if(action==='riposte'||action==='deflect'){
     frame.push({t,block:stats.blocks,gap:distance(lead,glove),space:distance(hero.chin,glove),lead,glove,flash:s.flashes,action})
    }
    if(old&&['riposte','deflect','checkHook'].includes(action)){
     for(let i=0;i<2;i++)peak=Math.max(peak,distance(old[i],hero.hands[i]))
    }
    old=hero.hands
    if(stats.hits!==hits){
     hits=stats.hits
     const index=+(action==='jab'||action==='checkHook')
     contact.push({tick,action,gap:distance(hero.hands[index],rival.chin),ko:s.scans})
    }
   }
   log[mode]={frame,contact,peak,stats}
   if(mode==='hold')padButton('guard',false)
  }
  return log
 })
 for(const [mode,{frame,contact,peak,stats}] of Object.entries(runs)){
  console.log(mode,contact.map(h=>h.action+'@'+h.tick+' '+h.gap.toFixed(3)),peak.toFixed(3))
  if(mode==='close'){
   assert.equal(contact[0].action,'jab')
   assert.ok(contact[0].gap<.12)
   continue
  }
  const first=frame.filter(f=>f.block===1)
  const stop=first.filter(f=>f.t===0)
  assert.ok(stop.length>=6,mode+' missed the catch')
  for(const sample of stop){
   assert.deepEqual(sample,stop[0])
   assert.equal(sample.flash,0)
  }
  const sweep=first.filter(f=>f.t<=4)
  for(const sample of sweep){
   assert.ok(sample.gap>.075&&sample.gap<.155,mode+' lost hand contact')
   assert.ok(sample.space>.24,mode+' fist crossed guard')
  }
  assert.ok(sweep[0].glove[2]-sweep.at(-1).glove[2]>.19)
  assert.ok(peak<.46,mode+' wrist jumped')
  if(mode==='hold'){
   assert.equal(stats.counters,0)
   assert.equal(frame[0].action,'deflect')
   assert.equal(contact.length,0)
   continue
  }
  assert.equal(stats.counters,1)
  assert.equal(contact[0].action,'riposte')
  assert.ok(contact[0].gap<.12)
  if(mode==='neutral')assert.equal(contact.length,1)
  else{
   assert.deepEqual(contact.map(h=>h.action),['riposte','checkHook','upper'])
   assert.ok(contact.every(h=>h.gap<.15))
   assert.equal(stats.best,3)
   if(mode!=='swing')assert.ok(contact[2].ko>0)
  }
 }
 console.log('PASS hand contact, hold, deflection, counter and buffered follow-ups')
}finally{await browser.close()}

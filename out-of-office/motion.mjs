import {start} from './browser.mjs'
import assert from 'node:assert/strict'
const {page:p,browser}=await start(process.argv[2],852,393)
try{
 await p.waitForFunction(()=>!!window.test)
 for(const mode of ['keys','stick','slow']){
  const result=await p.evaluate(mode=>{
   test.step(0,false)
   test.begin('training',7)
   const pad=test.pad
   pad.active=mode!=='keys'
   dispatchEvent(new Event('resize'))
   const key=t=>dispatchEvent(new KeyboardEvent(t,{code:'KeyA'}))
   const touch=(type,dx=0)=>dispatchEvent(new PointerEvent(type,{pointerId:14,pointerType:'touch',button:0,clientX:165-dx,clientY:235}))
   if(pad.active){touch('pointerdown');touch('pointermove',mode==='slow'?13:32)}
   else key('keydown')
   const data=[]
   for(let i=0;i<53;i++){
    let {cast:[a]}=test.step()
    data.push({...test.presentation(),x:a[1]})
   }
   if(pad.active)touch('pointerup')
   else key('keyup')
   let frames=0,steps=0,body=0,slip=0,maxStep=0
   for(let j=9;j<data.length;j++){
    let a=data[j-1],b=data[j]
    if(b.x===a.x)continue
    if(!b.feet.flat().every(Number.isFinite))throw Error('Invalid ankle position')
    frames++
    if(Math.abs(b.root[0]-a.root[0])>.0001)steps++
    if(b.chest.some((c,i)=>Math.abs(c-a.chest[i])>1e-6))body++
    slip=Math.max(slip,Math.abs(b.root[0]-b.x))
    maxStep=Math.max(maxStep,Math.abs(b.root[0]-a.root[0]))
   }
   return {mode,frames,steps,body,slip:+slip.toFixed(4),maxStep:+maxStep.toFixed(4)}
  },mode)
  console.log(result)
  if(!process.argv.includes('--baseline')){
   assert.ok(result.frames>22)
   assert.equal(result.steps,result.frames)
   assert.equal(result.body,result.frames)
   assert.ok(result.slip<.0006)
  }
 }
 if(!process.argv.includes('--baseline')){
  const beats=await p.evaluate(()=>{
   test.pad.active=false
   dispatchEvent(new Event('resize'))
   test.begin('training',0)
   const events=[]
   let count=0
   for(let i=0;i<123;i++){
    if(i%46===0){
     for(const type of ['keydown','keyup'])dispatchEvent(new KeyboardEvent(type,{code:'KeyJ'}))
    }
    const s=test.step(1,false)
    if(s.stats.hits>count){
     const enemy=test.acting()[1]
     events.push([s.cast[0][6],enemy.zone,s.wear[1]])
     count=s.stats.hits
    }
   }
   return events
  })
  assert.deepEqual(beats,[['jab','face',1],['checkHook','cheek',2],['shovel','ribs',2]])
  console.log('PASS walk cadence and single punch contacts',beats)
 }
}finally{await browser.close()}

import {start} from './browser.mjs'
import assert from 'node:assert/strict'
const {page:p,browser}=await start()
const errors=[]
p.on('pageerror',e=>errors.push(e.message))
try{
 await p.waitForFunction(()=>window.test)
 await p.evaluate(()=>test.step(0))
 const snap=async tag=>{if(process.argv.includes('save'))await p.screenshot({path:tag+'.png'})}
 for(const [zone,command,tag] of [[6,0,'binder'],[12,0,'mug'],[5,0,'keys'],[1,31,'mug'],[0,12,'mug']]){
  const fresh=async()=>p.evaluate(zone=>{test.reset(zone);return test.step(0)},zone)
  await fresh()
  const step=n=>p.evaluate(n=>test.step(n),n)
  if(command){await p.keyboard.down('a');await step(command);await p.keyboard.up('a')}
  await p.keyboard.down('j')
  let s=await step(9)
  await snap('part'+zone+'a')
  await step(7);await snap('part'+zone+'b')
  let follow=await step(32)
  await snap('part'+zone+'c')
  await p.keyboard.up('j')
  console.log('Reach',zone,s.stats.pickups,follow.stats.attacks,follow.stats.hits,follow.physics.pieces)
  if(!command)assert.equal(s.stats.pickups[0],tag)
  if(!command)assert.ok(follow.stats.hits>=1)
  let next=await fresh()
  assert.equal(next.physics.pieces,0)
  assert.deepEqual(next.stats.pickups,[])
 }
 for(const zone of [3,7,11]){
  await p.evaluate(zone=>{test.reset(zone);if(!test.pad.active){test.pad.active=true;dispatchEvent(new Event('resize'))}test.step(0)},zone)
  let prev=-1,states=new Set(),deck=new Set(),maxJump=0
  for(let j=0;j<110;j++){
   let s=await p.evaluate(()=>{
    const canvas=document.querySelector('canvas')
    const r=test.pad.rects
    const send=(type,id,a,x=0,y=0)=>canvas.dispatchEvent(new PointerEvent(type,{pointerType:'touch',pointerId:id,clientX:a.x+x*a.r,clientY:a.y+y*a.r,bubbles:true}))
    if(!window.auto){window.auto={down:false,stick:false}}
    let a=test.status()
    if(!auto.stick){send('pointerdown',91,r.stick);auto.stick=true}
    for(let i=0;i<17;i++){
     let [f,...others]=a.cast,x=f[1],z=f[2]
     const near=others.filter(o=>o[5]>0).sort((a,b)=>Math.hypot(x-a[1],z-a[2])-Math.hypot(x-b[1],z-b[2]))[0]
     let dx=near?near[1]-x:5,dz=near?near[2]-z:.99-z
     send('pointermove',91,r.stick,Math.abs(dx)>1.18?.762*Math.sign(dx):0,Math.abs(dz)>.297?.433*Math.sign(dz):0)
     const press=near&&Math.abs(dx)<1.531&&a.frame%17<8
     if(press&&!auto.down){send('pointerdown',92,r.attack);auto.down=true}
     if(!press&&auto.down){send('pointerup',92,r.attack);auto.down=false}
     a=test.step(1,false)
    }
    return test.step(0)
   })
   states.add(s.lift.state);deck.add(s.ground.toFixed(1))
   if(prev!==-1)maxJump=Math.max(maxJump,Math.abs(prev-s.ground))
   prev=s.ground
   if([0,4,8,12,16,22,27,32,38,45,51,56,69,77,91,109].includes(j))await snap('touch'+zone+'-'+j)
   if(s.round===zone+1){console.log('Passage',zone,s.frame,s.stats.kos,deck.size,Array.from(states),s.ground);break}
   if(j===109)console.log('stuck',JSON.stringify([s.round,s.cast,s.lift]))
  }
  assert.equal(await p.evaluate(()=>test.status().round),zone+1)
  if(zone===7)assert.ok(states.has('arrive')&&states.has('open'))
  assert.ok(deck.size>4)
  await p.evaluate(()=>{window.auto=null;dispatchEvent(new Event('resize'))})
 }
 assert.equal(errors.length,0)
 console.log('PASS')
}finally{await browser.close()}

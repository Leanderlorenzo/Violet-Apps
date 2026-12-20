import assert from 'node:assert/strict'
import {start,attachPad} from './browser.mjs'

const {page,browser}=await start()
try{
 await page.waitForFunction(()=>window.test)
 await attachPad(page)
 const results=await page.evaluate(()=>{
  test.step(0)
  const chains={}
  for(const sequence of ['JJJ','KKK','KJI','KJK','KJJ','KKJ']){
   test.reset()
   let hits=0,shot
   const contacts=chains[sequence]=[]
   for(let tick=0;tick<132;tick++){
    const key=sequence[[0,11,34].indexOf(tick)]
    if(key==='I'){padButton('spin',true);padButton('spin',false)}
    else if(key)for(const type of ['keydown','keyup'])dispatchEvent(new KeyboardEvent(type,{code:'Key'+key}))
    const s=test.step(1,false)
    const [hero,victim]=test.acting()
    if(s.stats.hits>hits){
     hits=s.stats.hits
     if(s.flashes<1||Boolean(s.scans)!==(s.cast[1][5]<=0))throw Error('Incorrect hit reveal at '+sequence+' hit '+hits)
     const move=s.cast[0][6]
     const [front,back]=hero.hands
     const target=victim.zone==='gut'?victim.gut:victim.chin
     const hand=move==='jab'?back:front
     const gap=Math.hypot(...hand.map((n,i)=>n-target[i]))
     shot={move,zone:victim.zone,gap,frames:[],hold:[],wear:s.wear[1]}
     contacts.push(shot)
    }
    if(!shot||victim.age>15)continue
    const frame={t:victim.age,head:victim.head,pose:victim.posture,chin:victim.chin}
    if(s.stop)shot.hold.push(frame)
    else shot.frames.push(frame)
   }
  }
  return chains
 })
 const zones=new Set()
 for(const chain of Object.values(results)){
  for(const {zone,hold,frames} of chain){
   zones.add(zone)
   assert.ok(hold.length>=3,zone+' has no contact hold')
   for(const frame of hold)assert.deepEqual(frame,hold[0],zone+' moved during hit stop')
   for(const f of [...hold,...frames]){
    assert.ok([...f.head,...f.pose,...f.chin].every(Number.isFinite))
   }
  }
 }
 const [jab,cross,upper]=results.JJJ
 assert.deepEqual(results.JJJ.map(h=>h.zone),['face','gut','chin'])
 assert.deepEqual(results.JJJ.map(h=>h.wear),[1,1,2])
 assert.deepEqual(results.KKK.map(h=>h.zone),['chest','chest','cheek'])
 assert.ok(zones.has('ribs')&&zones.has('down'))
 for(const hit of [jab,cross,upper])assert.ok(hit.gap<.18,hit.move+' missed by '+hit.gap)
 assert.ok(jab.hold[0].head[0]<-.15,'Jab needs an immediate head reaction')
 const recoil=cross.frames.find(f=>f.t>=9)
 assert.ok(recoil.pose[2]>.85&&recoil.pose[0]<.76,'Body blow must compress the abdomen and bend the knees')
 assert.ok(recoil.chin[1]<jab.hold[0].chin[1]-.39)
 assert.ok(upper.hold[0].head[0]<-.23,'Uppercut must lift the chin')
 console.log('PASS',Array.from(zones).join(', '),results.JJJ.map(h=>[h.move,h.gap.toFixed(3)]))
}finally{await browser.close()}

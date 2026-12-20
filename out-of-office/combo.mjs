import assert from 'node:assert/strict'
import {start} from './browser.mjs'

const {browser,page}=await start('test.html',1080,588)
const errors=[]
page.on('pageerror',e=>errors.push(e.message))
try{
 await page.waitForFunction(()=>!!window.test)
 const check=()=>page.evaluate(()=>{
  test.step(0)
  test.reset()
  const c=document.querySelector('canvas'),g=document.createElement('canvas').getContext('2d',{willReadFrequently:true})
  g.canvas.width=Math.floor(c.width*.224)
  g.canvas.height=Math.floor(c.height*.17)
  const read=()=>{
   test.step(0)
   g.drawImage(c,0,-Math.floor(c.height*.046))
   const p=g.getImageData(0,0,g.canvas.width,g.canvas.height).data
   let gold=0,light=0,total=0
   for(let i=0;i<p.length;i+=4){
    if(p[i]>184&&p[i]-p[i+2]>62)gold++
    if(p[i]>195&&p[i+1]>190&&p[i+2]>170)light++
    total+=p[i]+p[i+1]+p[i+2]
   }
   return {gold,light,total}
  }
  const rows=[]
  dispatchEvent(new KeyboardEvent('keydown',{code:'KeyJ'}))
  let hits=0
  for(let t=0;t<148;t++){
   if(t===66)dispatchEvent(new KeyboardEvent('keyup',{code:'KeyJ'}))
   const s=test.step(1,false),mark=s.combo
   if(s.stats.hits!==hits){
    hits=s.stats.hits
    rows.push({hits,mark,first:read(),stop:s.stop})
   }else if(mark?.age===4){
    const last=rows.at(-1)
    last.held=read()
    last.remaining=mark.remaining
   }
   if(mark&&mark.count!==s.stats.streak)throw Error('Combo out of sync with confirmed hits')
  }
  return {rows,end:test.status().combo,after:read()}
 })
 for(const reduced of [false,true]){
  await page.emulateMedia({reducedMotion:reduced?'reduce':'no-preference'})
  await page.waitForFunction(r=>matchMedia('(prefers-reduced-motion:reduce)').matches===r,reduced)
  const {rows,end,after}=await check()
  assert.deepEqual(rows.map(row=>row.mark?.count??0),[0,2,3])
  assert.equal(end,null)
  for(const r of rows.slice(1)){
   assert.equal(r.mark.age,0)
   assert.equal(r.remaining,r.mark.remaining,'The combo window must pause on impact')
   assert.ok(r.first.gold>rows[0].first.gold+180&&r.first.light>rows[0].first.light+500,JSON.stringify(r))
   assert.ok(r.first.gold>after.gold+180)
   if(reduced)assert.deepEqual(r.held,r.first)
   else assert.notDeepEqual(r.held,r.first)
  }
  console.log(reduced?'Static counter':'Animated counter',rows.map(r=>[r.hits,r.first.gold,r.first.light]))
 }
 await page.evaluate(()=>test.reset())
 await page.keyboard.down('j')
 let s=await page.evaluate(()=>test.step(30))
 await page.keyboard.up('j')
 assert.equal(s.combo.count,2)
 await page.keyboard.press('Escape')
 s=await page.evaluate(()=>test.step(1))
 assert.equal(s.scene,'title')
 assert.equal(s.combo,null)
 await page.keyboard.press('Space')
 assert.equal(await page.evaluate(()=>test.step(8).combo),null)
 assert.deepEqual(errors,[])
 console.log('PASS contact count, hold, expiration, reduced motion and restart')
}finally{await browser.close()}

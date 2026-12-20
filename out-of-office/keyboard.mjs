import assert from 'node:assert/strict'
import {start} from './browser.mjs'
const {browser,page}=await start()
const errors=[]
page.on('pageerror',e=>errors.push(e.message))
const step=n=>page.evaluate(n=>test.step(n,false),n)
const reset=()=>page.evaluate(()=>test.reset())
const press=k=>page.keyboard.press(k)
const hold=async(k,n)=>{
 await page.keyboard.down(k)
 const state=await step(n)
 await page.keyboard.up(k)
 return state
}
try{
 await page.waitForFunction(()=>!!window.test)
 await step(0)
 for(const key of ['ArrowUp','ArrowDown','ArrowLeft','ArrowRight','q','e','o','i','l','c','u','b','z','x','v','Shift'])await press(key)
 assert.equal((await step(65)).frame,0)
 for(const [key,axis,sign] of [['s',2,1],['w',2,-1],['a',1,-1],['d',1,1]]){
  await reset()
  const f=(await hold(key,9)).cast[0]
  assert.ok(f[axis]*sign>.2,key+' did not move')
  assert.equal(f[6],'idle')
  await step(2)
  assert.equal((await hold(key,3)).cast[0][6],'idle','Repeated movement must stay precise')
 }
 for(const [key,move] of [['j','jab'],['k','knee']]){
  await reset()
  await page.keyboard.down('s')
  await press(key)
  const s=await step(12)
  await page.keyboard.up('s')
  assert.deepEqual(s.stats.attacks,[move])
  assert.equal(s.stats.hits,1)
 }
 // A held Space must not auto-repeat into a second jump on landing.
 await reset()
 await page.keyboard.down('Space')
 const apex=(await step(22)).cast[0]
 assert.equal(apex[6],'jump')
 assert.ok(apex[3]>.9)
 await step(16)
 await page.keyboard.down('Space')
 const landed=(await step(19)).cast[0]
 assert.equal(landed[3],0)
 assert.notEqual(landed[6],'jump')
 await page.keyboard.up('Space')
 for(const [key,attack] of [['j','hammer'],['k','air']]){
  await reset()
  await page.keyboard.down('a')
  await press('Space')
  const airborne=(await step(12)).cast[0]
  await page.keyboard.up('a')
  assert.ok(airborne[1]<-.25&&airborne[3]>0)
  await press(key)
  assert.deepEqual((await step(5)).stats.attacks,[attack])
 }
 console.log('PASS WASD, Space, J and K, including a held jump and both air attacks')
 // Walk out of the pocket, then kick as soon as the direction changes.
 // In the same spot, the stationary kick keeps its ordinary reach.
 for(const advance of [true,false]){
  await reset()
  const [hero,rival]=(await hold('a',18)).cast
  assert.ok(rival[1]-hero[1]>1.22&&rival[1]-hero[1]<1.94)
  if(advance)await page.keyboard.down('d')
  await press('k')
  const result=await step(15)
  if(advance)await page.keyboard.up('d')
  assert.deepEqual(result.stats.attacks,[advance?'knee':'snap'])
  if(advance)assert.equal(result.stats.hits,1)
 }
 // Reversing on the same tick at the outer edge of knee range should
 // still find the fighter behind us, even beside breakable furniture.
 await page.evaluate(()=>test.reset(1))
 const [hero,opponent]=(await hold('a',34)).cast
 assert.ok(opponent[1]-hero[1]>1.78&&hero[4]===-1)
 await page.keyboard.down('d')
 await press('k')
 const turn=await step(16)
 await page.keyboard.up('d')
 assert.deepEqual(turn.stats.attacks,['knee'])
 assert.equal(turn.stats.hits,1)
 for(const [keys,attacks] of [['jjk',['jab','cross','double']],['kkk',['knee','drive','heel']],['jkj',['jab','drive','split']]]){
  await reset()
  for(const k of keys)await press(k)
  const s=await step(115)
  assert.deepEqual(s.stats.attacks,attacks)
  assert.ok(s.stats.best>=3)
 }
 await reset()
 await press('s')
 let s=await step(71)
 assert.equal(s.stats.blocks,1)
 assert.equal(s.cast[0][5],100)
 assert.ok((await step(145)).stats.received>0,'Standing still cannot block indefinitely')
 await reset()
 await press('s')
 assert.equal((await step(49)).cast[0][6],'block')
 assert.equal((await hold('s',3)).cast[0][6],'idle')
 for(const [button,last] of [['j','hammer'],['k','air']]){
  await reset()
  await press('s')
  await step(41)
  await press('j')
  await step(17)
  await press(button)
  const s=await step(90)
  assert.deepEqual(s.stats.attacks,['lift',last])
  assert.equal(s.stats.juggles,1)
  assert.equal(s.cast[0][3],0)
 }
 assert.deepEqual(errors,[])
 console.log('PASS rapid strings, auto guard and both aerial follow-ups')
}finally{await browser.close()}

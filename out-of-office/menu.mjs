import {start} from './browser.mjs'
import assert from 'node:assert/strict'
const {page:p,browser}=await start('test.html',1440,848)
const tag=process.argv[2]||'front'
const errors=[]
p.on('pageerror',e=>errors.push(e.message))
try{
 await p.waitForFunction(()=>window.test)
 const step=n=>p.evaluate(n=>test.step(n),n)
 const snap=async n=>p.screenshot({path:tag+n+'.png'})
 await p.evaluate(()=>{test.step(0);test.begin('title')})
 let s=await step(63)
 assert.equal(s.scene,'title')
 await snap('title')
 // Each keyboard opener is a real input. No second press is required.
 for(const key of ['d','j','k','Space']){
  await p.keyboard.down(key)
  s=await step(5)
  await p.keyboard.up(key)
  assert.equal(s.scene,'play')
  if(key==='d')assert.ok(s.cast[0][1]>0)
  else if(key==='Space')assert.equal(s.cast[0][6],'jump')
  else assert.deepEqual(s.stats.attacks,[key==='j'?'jab':'knee'])
  await p.keyboard.press('Escape')
  s=await step(2)
  assert.equal(s.scene,'title')
 }
 // The office fills the entire picture before and after launch.
 const bars=()=>p.evaluate(()=>{
  test.step(1)
  const c=document.querySelector('canvas')
  const g=document.createElement('canvas').getContext('2d')
  g.canvas.width=c.width
  g.canvas.height=c.height
  g.drawImage(c,0,0)
  const bottom=g.getImageData(0,Math.floor(c.height*.915),c.width,1).data
  let blue=0
  for(let i=0;i<bottom.length;i+=4)if(bottom[i+2]>bottom[i]+32)blue++
  return blue/c.width
 })
 assert.ok(await bars()<.25,'Control legend visible on title')
 for(const k of ['ArrowDown','ArrowUp','Escape']){
  await p.keyboard.press(k);s=await step(4);assert.equal(s.scene,'title')
 }
 for(const [x,y] of [[1146,346],[176,288],[90,816]]){
  await p.mouse.click(x,y)
  s=await step(1)
  assert.equal(s.scene,'play')
  assert.deepEqual(s.meter,[1,1]);assert.equal(s.round,0);assert.equal(s.cast[0][5],100);assert.equal(s.cast[0][6],'idle')
  await p.keyboard.press('Escape');s=await step(36)
  assert.equal(s.scene,'title')
 }
 await p.keyboard.press('Enter')
 s=await step(1);assert.equal(s.scene,'play')
 await snap('game')
 assert.ok(await bars()<.25,'Control legend visible on launch')
 await step(28)
 assert.ok(await bars()<.25,'Control legend visible before moving')
 await p.keyboard.press('s')
 for(let i=0;i<600;i++){
  s=await step(1)
  if(s.cast[0][5]<100)break
 }
 assert.ok(s.cast[0][5]<100)
 assert.ok(s.meter[1]>s.meter[0]&&s.meter[0]===s.cast[0][5]/100)
 await snap('damaged')
 await step(38)
 await snap('trail')
 await p.keyboard.press('Escape');await step(1);await p.mouse.click(620,480);s=await step(1)
 assert.equal(s.cast[0][5],100)
 assert.deepEqual(s.meter,[1,1])
 await snap('reset')
 // A hidden phone must have valid geometry before the carousel opens.
 const shell=await browser.newPage()
 shell.on('console',m=>{if(m.type()==='error')errors.push(m.text())})
 shell.on('pageerror',e=>errors.push(e.message))
 await shell.goto(new URL('test.html?intro',import.meta.url).href)
 await shell.setContent('<iframe width="0" height="0" src="test.html?intro"></iframe>')
 const game=shell.frames()[1],frame=shell.locator('iframe')
 await game.waitForFunction(()=>window.test)
 for(const [width,height] of [[0,0],[360,800],[201,431],[845,390]]){
  await frame.evaluate((el,[w,h])=>{el.width=w;el.height=h},[width,height])
  if(width)await game.waitForFunction(w=>innerWidth===w&&Math.abs(test.status().title.w/test.status().title.h-innerWidth/innerHeight)<.01,width)
  const dims=await game.evaluate(()=>{
   const canvas=document.querySelector('canvas'),{w,h}=test.status().title
   const {width,height}=canvas.getBoundingClientRect()
   const glass=innerWidth>0&&innerWidth<innerHeight
   if(glass&&(Math.abs(width-innerWidth)>1||Math.abs(height-innerHeight)>1))
    throw new Error('Upright preview does not fill the glass')
   if(!innerWidth&&Math.abs(w/h-360/800)>.001)
    throw new Error('Hidden preview lost the Violet aspect ratio')
   return [canvas.width,canvas.height,w,h]
  })
  assert.ok(dims.every(v=>Number.isFinite(v)&&v>0),'Invalid phone layout at '+width+' by '+height)
 }
 await shell.close()
 assert.deepEqual(errors,[])
 console.log('PASS')
}finally{await browser.close()}

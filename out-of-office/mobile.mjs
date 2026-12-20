import {chromium,webkit} from 'playwright'
import {pathToFileURL} from 'node:url'
import assert from 'node:assert/strict'
for(const engine of process.argv.includes('both')?[chromium,webkit]:[chromium]){
 const label=engine.name()
 const browser=await engine.launch({headless:true,...(engine===chromium?{channel:'chrome',args:['--enable-webgl','--enable-unsafe-swiftshader']}: {})})
 const errors=[]
 try{
  const p=await browser.newPage({viewport:{width:393,height:852},isMobile:true,hasTouch:true,deviceScaleFactor:1})
  p.on('pageerror',e=>{errors.push(e);console.log('ERROR',e)})
  await p.goto(pathToFileURL('test.html').href)
  await p.waitForFunction(()=>!!window.test,undefined,{timeout:18000})
  const step=(n=1)=>p.evaluate(n=>test.step(n),n)
  const reset=async()=>{await p.evaluate(()=>test.reset());return step(0)}
  const pad=()=>p.evaluate(()=>test.pad)
  const resize=async(width,height)=>{
   await p.setViewportSize({width,height})
   await p.waitForFunction(([w,h])=>test.pad.w===w&&test.pad.h===h,[width,height])
   return step(0)
  }
  const snap=async n=>{await step(0);await p.screenshot({path:'touch-'+label+'-'+n+'.png'})}
  await p.evaluate(()=>{test.step(0);test.begin('title')})
  let s=await step()
  assert.ok(s.title.rotating)
  await snap('portrait')
  await p.touchscreen.tap(214,423)
  assert.equal((await step()).scene,'title')
  for(const n of [1,2,3,4]){
   await p.evaluate(()=>{for(let i=0;i<21;i++)test.step(1)})
   await snap('rotate'+n)
  }
  // The handset, pen exposures and arrows must all stay still.
  // WebKit updates existing media queries one paint after new queries.
  await p.evaluate(()=>{window.testMotion=matchMedia('(prefers-reduced-motion: reduce)')})
  await p.emulateMedia({reducedMotion:'reduce'})
  await p.waitForFunction(()=>window.testMotion.matches)
  const still=await p.evaluate(()=>{
   const canvas=document.querySelector('canvas')
   const capture=()=>{test.step(1);return canvas.toDataURL()}
   const first=capture()
   for(let i=0;i<3;i++)test.step(1)
   const second=capture()
   for(let i=0;i<52;i++)test.step(1)
   return first===second&&first===capture()
  })
  assert.ok(still,'Reduced motion must freeze the entire turn guide')
  await snap('still')
  await p.emulateMedia({reducedMotion:'no-preference'})
  await p.waitForFunction(()=>!window.testMotion.matches)
  await resize(844,390)
  assert.ok(!(await step(5)).title.rotating)
  await p.touchscreen.tap(411,150)
  assert.equal((await step()).scene,'play')
  await snap('ready')
  for(const [w,h] of [[844,390],[667,375],[1024,768]]){
   await resize(w,h)
   const a=await pad()
   assert.ok(a.active&&!a.portrait)
   assert.deepEqual(Object.keys(a.rects),['stick','attack'])
   const button=a.rects.attack
   assert.ok(button.x-button.r>w*.5&&button.x+button.r<w&&button.y+button.r<h)
   await reset()
   // The right side outside the raised jump key is one big strike target.
   for(const [u,v] of [[.54,.19],[.92,.65],[.75,.93]]){
    await p.touchscreen.tap(w*u,h*v)
    await step(9)
   }
   s=await step(88)
   console.log(label,w,h,s.stats.attacks,s.stats.hits)
   assert.deepEqual(s.stats.attacks,['jab','drive','split'])
   assert.ok(s.stats.hits>=4)
   await reset()
   await p.touchscreen.tap(button.x,button.y)
   assert.equal((await step()).cast[0][6],'jab')
   await snap(w+'tap')
   await reset()
   for(let i=0;i<3;i++)await p.touchscreen.tap(button.x,button.y)
   s=await step(115)
   assert.ok(s.stats.hits>=4,'Fast taps dropped')
   assert.equal(s.stats.attacks.length,3)
   // Separate fourth tap during a string, and four taps in one frame.
   await reset()
   for(let i=0;i<4;i++){
    await p.touchscreen.tap(button.x,button.y)
    if(w===844)await step(10)
   }
   s=await step(w===844?81:121)
   assert.equal(s.stats.attacks.at(-1),'shortCross')
   assert.equal(s.stats.hits,5)
   assert.equal(s.combo?.count,5)
   assert.equal(s.stats.kos,1)
  }
  // The base stays anchored for a whole drag. Crossing halfway
  // without lifting a finger never hands it to the attack control.
  const point=(type,id,x,y)=>p.evaluate(([type,id,x,y])=>{
   const c=document.querySelector('canvas')
   c.dispatchEvent(new PointerEvent('pointer'+type,{pointerType:'touch',pointerId:id,clientX:x,clientY:y,bubbles:true}))
  },[type,id,x,y])
  await resize(844,390)
  for(const [x,y] of [[24,21],[390,79],[132,304],[421,372]]){
   await reset()
   await point('down',7,x,y)
   await step(2)
   let stick=(await pad()).stick
   assert.equal(stick.x,x);assert.equal(stick.y,y);assert.equal(stick.dx,0)
   await point('move',7,x+63,y-16)
   s=await step(6)
   assert.ok(s.cast[0][1]>0)
   stick=(await pad()).stick
   assert.equal(stick.x,x);assert.equal(stick.y,y)
   assert.ok(stick.dx>0&&stick.dy<0&&Math.hypot(stick.dx,stick.dy)<stick.r*.43)
   assert.deepEqual(s.stats.attacks,[])
   if(x===132)await snap('stick')
   await point('down',9,730,310)
   await point('up',9,730,310)
   s=await step(3)
   assert.equal(s.stats.attacks[0],'jab')
   assert.ok((await pad()).stick)
   await point('cancel',7,x+63,y)
   assert.equal((await pad()).stick,null)
  }
  await reset()
  // Keep the stick pushed into the first opponent while tapping strike.
  await point('down',7,120,300)
  await point('move',7,164,300)
  await step(4)
  for(const frames of [11,23,82]){
   await point('down',9,730,310)
   await point('up',9,730,310)
   s=await step(frames)
  }
  await point('up',7,164,300)
  console.log(label,'approach',s.stats.attacks,s.stats.hits,s.stats.juggles)
  assert.deepEqual(s.stats.attacks,['jab','drive','split'])
  assert.equal(s.stats.hits,4)
  assert.equal(s.stats.juggles,0)
  await reset()
  await point('down',13,720,210)
  await point('cancel',13,720,210)
  assert.equal((await step(12)).stats.attacks.length,0)
  // Former jump location, center line, near the safe area and a missed
  // tap just outside the cap all deliver exactly one punch.
  const {attack}= (await pad()).rects
  for(const [x,y] of [[attack.x-attack.r*1.76,attack.y-attack.r*1.26],[422,114],[832,21],[442,369],[attack.x-attack.r*1.2,attack.y],[attack.x,attack.y]]){
   await reset()
   await p.touchscreen.tap(x,y)
   s=await step(6)
   assert.deepEqual(s.stats.attacks,['jab'])
   assert.equal(s.stats.hits,1)
   assert.ok((await pad()).pulse>0)
   assert.deepEqual((await step(14)).stats.attacks,['jab'])
  }
  // Steer vertically, even at the edge. No double-flick action, guard
  // or takeoff. The pocket around the origin filters a resting thumb.
  for(const dy of [-119,119]){
   await reset()
   await point('down',2,204,210)
   await point('move',2,206,213)
   s=await step(4)
   assert.equal(s.cast[0][1],0)
   assert.equal(s.cast[0][2],0)
   assert.equal((await pad()).stick.dx,0)
   await point('move',2,204,210+dy)
   s=await step(10)
   assert.equal(s.cast[0][6],'idle')
   assert.equal(s.cast[0][3],0)
   assert.ok(s.cast[0][2]*Math.sign(dy)>.15)
   assert.equal((await pad()).stick.y,210)
   await point('up',2,204,210+dy)
  }
  await reset()
  for(let i=0;i<2;i++){
   await point('down',4,109,253)
   await point('move',4,645,253)
   s=await step(3)
   assert.equal(s.cast[0][6],'idle')
   assert.deepEqual(s.stats.attacks,[])
   assert.equal((await pad()).stick.x,109)
   await point('move',4,109,253)
   assert.equal((await pad()).stick.dx,0)
   await point('up',4,109,253)
  }
  await reset()
  await point('down',4,136,250)
  await point('move',4,136,360)
  await point('down',5,503,142)
  await step(2)
  await snap('offbutton')
  assert.ok((await pad()).pressed)
  await point('up',5,503,142)
  assert.ok(!(await pad()).pressed&&(await pad()).stick)
  await point('up',4,136,360)
  assert.deepEqual((await step(4)).stats.attacks,['jab'])
  console.log(label,'anchored thumb, vertical travel and off-button punches passed')
  // Returning upright mid-string must preserve the exact encounter.
  await reset()
  await p.touchscreen.tap(510,196)
  await point('down',1,151,243)
  await point('move',1,176,246)
  const before=await step(13)
  await resize(390,844)
  await p.touchscreen.tap(348,310)
  s=await step(120)
  assert.ok(s.title.rotating)
  assert.deepEqual(s.cast,before.cast)
  assert.equal(s.frame,before.frame)
  assert.equal((await pad()).stick,null)
  await snap('pause')
  await resize(844,390)
  s=await step(38)
  assert.ok(!s.title.rotating&&s.frame>before.frame)
  assert.deepEqual(s.stats.attacks,['jab'])
  await snap('resumed')
  if(engine===chromium){
   // Exercise native multi-touch capture, including cancellation.
   const cd=await p.context().newCDPSession(p)
   const send=(type,touchPoints)=>cd.send('Input.dispatchTouchEvent',{type,touchPoints})
   await reset()
   const a={id:2,x:94,y:293},drag={...a,x:127,y:278},b={id:5,x:768,y:306}
   await send('touchStart',[a]);await send('touchMove',[drag]);await step(4)
   await send('touchStart',[drag,b]);await step(6)
   await snap('both')
   assert.ok((await pad()).pressed&&(await pad()).stick)
   await send('touchCancel',[])
   await step(8)
   const state=await pad()
   assert.ok(!state.stick&&!state.pressed)
  }
  assert.deepEqual(errors,[])
  console.log('PASS',label)
 }finally{await browser.close()}
}

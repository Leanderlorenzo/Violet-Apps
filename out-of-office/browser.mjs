import {chromium} from 'playwright'
import {pathToFileURL} from 'node:url'
export async function start(f='test.html',width=1280,height=696){
 const browser=await chromium.launch({channel:'chrome',headless:true,args:['--enable-webgl','--enable-unsafe-swiftshader','--autoplay-policy=no-user-gesture-required']})
 const page=await browser.newPage({viewport:{width,height}})
 page.on("pageerror",err=>console.log('ERROR',err))
 page.on("console",m=>console.log(m.type(),m.text().slice(0,600)))
 await page.goto(pathToFileURL(f).href)
 return {page,browser}
}

// Manual simulations have no animation loop to poll the controller.
// Advance the real gamepad adapter at each button edge.
export async function attachPad(page){
 await page.evaluate(()=>{
  test.step(0)
  const pad={axes:[0,0],buttons:Array.from({length:17},()=>({pressed:false}))}
  Object.defineProperty(navigator,'getGamepads',{value:()=>[pad],configurable:true})
  window.padButton=(action,on)=>{
   const i={kick:0,jump:1,punch:2,spin:3,guard:4,pickup:6,grab:7,restart:8,pause:9,up:12,down:13,left:14,right:15}[action]
   pad.buttons[i].pressed=on
   test.controller()
  }
 })
}

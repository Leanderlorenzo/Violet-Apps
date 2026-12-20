import assert from 'node:assert/strict'
import {start} from './browser.mjs'

// Inspect the final WebGL output at game speed. Joint sampling exercises
// the underlying 60 Hz solve separately, in timing.mjs and reactions.mjs.
const {page,browser}=await start('test.html',1152,626)
try{
 await page.waitForFunction(()=>window.test)
 const result=await page.evaluate(()=>{
  test.step(0,false)
  test.reset(0)
  const screen=document.querySelector('canvas')
  const probe=document.createElement('canvas')
  probe.width=screen.width;probe.height=screen.height
  const ctx=probe.getContext('2d',{willReadFrequently:true})
  const read=(x,y,w,h)=>{
   ctx.drawImage(screen,0,0)
   return ctx.getImageData(x,y,w,h).data
  }
  test.step(1)
  const w=screen.width,h=screen.height,pixels=read(0,0,w,h)
  let mean=0,wall=0,beam=0
  for(let y=0;y<h;y++){
   let row=0
   for(let x=0;x<w;x++){
    const i=(w*y+x)*4
    row+=.2126*pixels[i]+.7152*pixels[i+1]+.0722*pixels[i+2]
   }
   mean+=row/(w*h)
   if(y<h*.25)wall+=row*4/(w*h)
   beam+=row*Math.cos(170*2*Math.PI*(y+.5)/h)/(w*h)
  }
  const frames=[]
  for(let i=0;i<40;i++){
   const s=test.step(1)
   const image=read(Math.round(.506*w),Math.round(.455*h),Math.round(.08*w),Math.round(.26*h))
   let hash=0
   for(let j=0;j<image.length;j+=4)hash=Math.imul(hash,31)+image[j]|0
   frames.push(hash)
  }
  return {mean,wall,beam,poses:new Set(frames).size}
 })
 console.log('Office picture',result)
 assert.ok(result.mean>51&&result.mean<79,'Match midtones in the office')
 assert.ok(result.wall<93,'Keep background contrast subordinate to the fight')
 assert.ok(result.beam<-.65&&result.beam>-3.5,'Preserve the 170-line signal')
 assert.ok(result.poses>=6&&result.poses<17,'The guard needs distinct held poses')
}finally{await browser.close()}

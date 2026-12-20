import {start} from './browser.mjs'
import assert from 'node:assert/strict'
import {writeFileSync} from 'node:fs'
const {page:p,browser}=await start('test.html',1200,652)
try{
 await p.waitForFunction(()=>!!window.test)
 await p.evaluate(()=>test.step(0))
 const layout=await p.evaluate(()=>test.fixtures())
 let overlaps=0
 for(const a of layout.filter(a=>a.lane)){
  for(const b of layout){
   if(a===b||a.lane&&b.lane&&a.x>b.x)continue
   let dx=a.dx+b.dx-Math.abs(a.x-b.x),dz=a.dz+b.dz-Math.abs(a.z-b.z)
   if(dx>.02&&dz>.02)overlaps++,console.log('Overlapping',a.lane,a.kind,b.kind,+(a.x-8.1*a.lane).toFixed(2),+dx.toFixed(2),+dz.toFixed(2))
  }
 }
 for(let i=0;i<15;i++){
  const {c,png}=await p.evaluate(n=>{
   test.reset(n);let s=test.step(1)
   return {c:s.cast,png:document.querySelector('canvas').toDataURL().split(',')[1]}
  },i)
  if(process.argv.includes('save'))writeFileSync('lane8-'+i+'.png',Buffer.from(png,'base64'))
  for(const a of layout.filter(a=>a.lane))for(const [name,x,z] of c){
   if(Math.abs(x-a.x)<a.dx+.18&&Math.abs(z-a.z)<a.dz+.18)overlaps++,console.log('Spawn overlap',i,name,a.kind,x,z)
  }
  if(i&&i!==7){
   let items=layout.filter(a=>a.lane===i)
   assert.ok(items.length>0&&items.some(a=>Math.abs(a.z)<=a.dz+.43))
   assert.ok(items.every(a=>a.z+a.dz<1.53&&a.n>1))
  }
 }
 assert.equal(overlaps,0)
 console.log('Lanes',layout.filter(a=>a.lane).length,'PASS')
}finally{await browser.close()}

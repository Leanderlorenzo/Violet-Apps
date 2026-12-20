import {start} from './browser.mjs'
import fs from 'node:fs'
const {page:p,browser}=await start()
await p.waitForFunction(()=>window.test)
await p.evaluate(()=>test.step(1))
const save=async file=>{await p.evaluate(()=>test.step(0));await p.screenshot({path:file+'.png'})}
async function play(style,captures=false){
 await p.evaluate(mode=>{
  test.reset()
  test.pad.active=mode==='touch'
  dispatchEvent(new Event('resize'))
  window.moveStick=false
 },style)
 const result=[],samples=[]
 let last=-1,other=0,goal=0
 for(let j=0;j<155;j++){
 let s=await p.evaluate(style=>{
  function key(code,on){window.dispatchEvent(new KeyboardEvent(on?'keydown':'keyup',{code}))}
  for(let j=0;j<240;j++){
   const a=test.status(),[f,...others]=a.cast
   if(a.won)return a
   if(style==='run'||style==='touch'){
    let x=f[1],z=f[2]
    let near=others.filter(o=>o[5]>0).sort((a,b)=>Math.hypot(x-a[1],z-a[2])-Math.hypot(x-b[1],z-b[2]))[0]
    let dx=near?near[1]-x:5,dz=near?near[2]-z:1.517-z
    let right=Math.abs(dx)>1.325
    if(style==='touch'){
     if(['jump','block','slide'].includes(f[6]))throw Error('Unexpected touch gesture '+f[6])
     const {stick,attack}=test.pad.rects
     const send=(type,id,x,y)=>document.querySelector('canvas').dispatchEvent(new PointerEvent(type,{pointerType:'touch',pointerId:id,clientX:x,clientY:y,bubbles:true}))
     const vx=right?Math.sign(dx):0,vz=Math.abs(dz)>.445?Math.sign(dz):0
     const r=(vx?.68:.435)*stick.r/(Math.hypot(vx,vz)||1)
     if(vx||vz){
      if(!window.moveStick)send('pointerdown',1,stick.x,stick.y)
      window.moveStick=true
      send('pointermove',1,stick.x+vx*r,stick.y+vz*r)
     }else if(window.moveStick){
      send('pointerup',1,stick.x,stick.y)
      window.moveStick=false
     }
     if(!a.cleared&&Math.abs(dx)<1.61&&j%11===0){
      send('pointerdown',2,attack.x,attack.y)
      send('pointerup',2,attack.x,attack.y)
     }
     test.step(1,false)
     continue
    }
    key('KeyD',dx>1.325);key('KeyA',dx< -1.325)
    key('KeyS',dz>.445);key('KeyW',dz<-.445)
    key('KeyK',!a.cleared&&Math.abs(dx)<1.61&&a.frame%12<6)
    key('KeyJ',!a.cleared&&a.frame%30<5&&right)
   }else if(style==='idle'&&j===0){key('KeyJ',true);key('KeyJ',false)}
   else if(style==='spam'){
    key('KeyD',a.cleared)
    key('KeyK',a.frame%14<7)
   }
   test.step(1,false)
  }
  return test.status()
 },style)
 result.push(s)
 console.log(style,'tick',s.frame,'round',s.round,'damage',s.stats.received,'ko',s.stats.kos,'props',s.physics.loose.length,'won',s.won,JSON.stringify(s.cast.filter(c=>c[5]>0||c[0]==='violet').map(v=>v.slice(0,8))))
 if(captures&&(s.round!==last||s.won)){await save(style+s.round+(s.won?'won':''))}
 if(s.won)break
 if(style==='idle'&&j>=6)break
 last=s.round
 }
 fs.writeFileSync(style+'.json',JSON.stringify(result,null,2))
 if(style==='run'){
  const {hits,reveals,kos,headbutts,throws}=result.at(-1).stats
  console.log({hits,reveals,kos,headbutts,throws})
  if(headbutts<4||throws<4||headbutts>hits*.22)throw Error('Close move distribution')
 }
 if(style==='touch'){
  const used=new Set(result.flatMap(s=>s.stats.attacks))
  console.log('Touch moves',...used)
  for(const name of ['checkHook','shovel','overcut'])if(!used.has(name))throw Error('Missing touch punch '+name)
  if(!used.has('jab')||!used.has('drive')||used.size<10)throw Error('Insufficient move variety')
 }
 if((style==='run'||style==='touch')&&!result.at(-1).won)throw Error('Playthrough did not reach the final clear')
}
for(let s of process.argv.slice(2))await play(s,true)
await browser.close()

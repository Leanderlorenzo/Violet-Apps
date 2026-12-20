import {start} from './browser.mjs'
import assert from 'node:assert/strict'
const {page:p,browser}=await start()
try{
 await p.waitForFunction(()=>window.test)
 const tasks=[[1,-1.853,'monitor'],[2,1.88,'fridge'],[2,-2.792,'brewer'],[5,-1.441,'rack'],[6,-.371,'blind'],[10,-1.12,'copier'],[4,-3.111,'cooler']]
 for(const goal of tasks){
  const [zone,,kind]=goal
  const result=await p.evaluate(([zone,offset,kind])=>{
   test.step(0);test.reset(zone)
   // The freestanding cooler sits in the aisle. Walking all the way
   // to the back wall can put it behind us between two kick windows.
   const stopZ=kind==='cooler'
    ?test.fixtures().find(o=>o.kind===kind&&Math.abs(o.x-zone*8.1-offset)<.5).z
    :-3.13
   const down={}
   const key=(k,on)=>{if(!!down[k]!==!!on){dispatchEvent(new KeyboardEvent(on?'keydown':'keyup',{code:'Key'+k}));down[k]=on}}
   let a=test.status(),travel=0
   for(let i=0;i<4200;i++){
    let [f,...others]=a.cast,x=f[1],z=f[2]
    const near=others.filter(o=>o[5]>0).sort((a,b)=>Math.hypot(x-a[1],z-a[2])-Math.hypot(x-b[1],z-b[2]))[0]
    const dx=near?near[1]-x:5,dz=near?near[2]-z:.974-z
    if(!a.cleared){
     key('D',!!near&&dx>1.25);key('A',!!near&&dx< -1.25)
     key('S',dz>.381);key('W',dz<-.381)
     key('K',near&&Math.abs(dx)<1.59&&a.frame%14<7)
     key('J',near&&a.frame%30<5&&Math.abs(dx)>1.36)
    }else{
     travel++
     for(let c of ['J','S'])key(c,false)
     const d=zone*8.1+offset-x
     key('A',d<-.286);key('D',d>.286)
     key('W',travel>50&&Math.abs(d)<1.74&&z>stopZ)
     key('K',travel%96===84)
     if(a.physics.loose.includes(kind)||travel>910)break
    }
    a=test.step(1,false)
   }
   let r=test.step(5)
   return {zone:zone,kind,clear:a.cleared,travel,at:r.cast[0].slice(1,3),props:r.physics.loose}
  },goal)
  console.log(result.kind,result.clear,result.travel,result.at,result.props.join(','))
  if(process.argv.includes('save'))await p.screenshot({path:'fixture-'+kind+'.png'})
  if(!result.props.includes(kind))process.exitCode=1
 }
}finally{await browser.close()}

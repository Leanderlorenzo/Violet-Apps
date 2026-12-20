import {start} from './browser.mjs'
const [file='test.html']=process.argv.slice(2)
const {page,browser}=await start(file,1240,720)
try{
 await page.waitForFunction(()=>!!window.test)
 for(const touch of [false,true]){
  if(touch)await page.setViewportSize({width:852,height:393})
  const report=await page.evaluate(async touch=>{
   const w=window.test
   w.step(0,false);w.begin('training',7)
   w.pad.active=touch
   dispatchEvent(new Event('resize'))
   w.step(1)
   let prev=0,ms=0,frames=0,moved=0,poses=0,last=null,dt=[],side=0,t0
   const key=(code,down)=>dispatchEvent(new KeyboardEvent(down?'keydown':'keyup',{code}))
   const stick=(type,x=0)=>dispatchEvent(new PointerEvent(type,{pointerId:17,pointerType:'touch',clientX:210+x,clientY:300,button:0}))
   await new Promise(r=>setTimeout(r,400))
   w.live()
   return new Promise(resolve=>{
    function see(t){
     const a=w.status().cast[0],b=w.presentation()
     if(!side){
      prev=t0=t;side=-1
      if(touch){stick('pointerdown');stick('pointermove',-24)}
      else key('KeyA',true)
     }else if((a[1]-56.7)*side>2.41){
      side*=-1
      if(touch)stick('pointermove',24*side)
      else{key(side<0?'KeyD':'KeyA',false);key(side<0?'KeyA':'KeyD',true)}
     }
     if(t-t0>450){
      ms+=t-prev;dt.push(t-prev);frames++
      if(last&&Math.abs(last.root[0]-b.root[0])>.00001)moved++
      if(last&&last.chest.some((x,j)=>Math.abs(x-b.chest[j])>1e-6))poses++
     }
     prev=t;last=b
     if(ms<5500)return requestAnimationFrame(see)
     if(touch)stick('pointerup')
     else{key('KeyD',false);key('KeyA',false)}
     dt.sort((a,b)=>a-b)
     resolve({device:touch?'stick':'keys',fps:Math.round(frames*1e4/ms)/10,motion:Math.round(moved*1e4/ms)/10,poses:Math.round(poses*1e4/ms)/10,p95:dt[Math.floor(dt.length*.95)],long:dt.filter(x=>x>50).length})
    }
    requestAnimationFrame(see)
   })
  },touch)
  console.log(file,report)
 }
}finally{await browser.close()}

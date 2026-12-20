import {start,attachPad} from './browser.mjs'
import assert from 'node:assert/strict'
import {writeFileSync} from 'node:fs'
const {page:p,browser}=await start('test.html',1080,588)
const errors=[]
p.on('pageerror',e=>errors.push(e.message))
try{
 await p.waitForFunction(()=>window.test)
 await attachPad(p)
 await p.evaluate(()=>test.step(0))
 for(const [name,seq] of Object.entries({knock:[[0,'J'],[66,'-J']],step:[[0,'Q'],[0,'L'],[32,'-Q'],[32,'-L']],stationary:[[0,'L'],[32,'-L']],wheel:[[0,'K'],[2,'-K'],[14,'I'],[16,'-I']],backhand:[[0,'J'],[1,'-J'],[12,'I'],[14,'-I']],butt:[[0,'K'],[1,'-K'],[14,'U'],[15,'-U']],clinch:[[0,'J'],[1,'-J'],[12,'U'],[13,'-U']],slam:[[0,'Q'],[0,'U'],[1,'-Q'],[1,'-U']],toss:[[0,'U'],[1,'-U']]})){
  let {shots,...r}=await p.evaluate(([name,seq,save])=>{
   test.reset()
   let shots=[],poses=[],last='',impact=0,scan=0,koStop=0,s,seen=0,fail=0,guardZ
   for(let i=0;i<145;i++){
    for(let [f,k] of seq)if(f===i){
     const action={Q:'down',L:'guard',I:'spin',U:'grab'}[k.at(-1)]
     if(action)padButton(action,!k.startsWith('-'))
     else dispatchEvent(new KeyboardEvent(k.startsWith('-')?'keyup':'keydown',{code:'Key'+k.at(-1)}))
    }
    s=test.step(1,false)
    const [hero,enemy]=s.cast
    if(hero[6]!==last){poses.push(hero[6]+'@'+i);last=hero[6]}
    if(s.stats.hits>seen){impact=i;seen=s.stats.hits}
    if(s.scans){scan++;if(s.cast.every(x=>x[5]>0))fail++}
    if(s.stats.kos)koStop=Math.max(koStop,s.stop)
    if(i===30)guardZ=hero[2]
    if(save&&name==='knock'&&([4,5,6,7,8,9,10,14,16,25,26,27,28,29,30,33,40,45,50,56,57,58,59,60,61,62,65,76,77,82,93,103,112,122].includes(i)||i===impact||s.scans&&scan===2)){
     test.step(0)
     shots.push([i,document.querySelector('canvas').toDataURL().split(',')[1]])
    }
   }
   return {shots,poses,koStop,scan,fail,guardZ,impact,hits:s.stats.hits,reveals:s.stats.reveals,ko:s.stats.kos,wear:s.wear}
  },[name,seq,process.argv.includes('save')])
  console.log(name,JSON.stringify(r))
  for(const [i,data] of shots)writeFileSync('q9-'+name+i+'.png',Buffer.from(data,'base64'))
  assert.equal(r.fail,0)
  if(name==='step')assert.ok(r.guardZ>.17&&r.guardZ<.5)
  if(name==='stationary')assert.equal(r.guardZ,0)
  if(['wheel','backhand','clinch'].includes(name))assert.ok(r.hits>=3)
  if(['wheel','backhand','butt','clinch','knock'].includes(name))assert.ok(r.koStop>=24&&r.scan>=13)
  if(!r.ko)assert.equal(r.scan,0)
  if(name==='knock'){assert.equal(r.scan,20);assert.equal(r.wear[1],2,'Only jab and rising finish hit the face. The cross lands below the ribs.')}
  if(name==='slam')assert.ok(r.impact>=48)
  if(name==='toss')assert.ok(r.impact>=39)
 }
 // A fast string against a durable training partner should show three
 // distinct pulses. The heavy finisher has one extra blue tick.
 const pulses=await p.evaluate(()=>{
  test.begin('training',0)
  const spans=[]
  let count=0,previous=0
  for(let i=0;i<92;i++){
   if([0,11,34].includes(i))for(const type of ['keydown','keyup'])dispatchEvent(new KeyboardEvent(type,{code:'KeyJ'}))
   const s=test.step(1,false)
   if(s.stats.hits>previous){
    if(count||s.flashes!==1||s.scans)throw Error('Pulse timing on tick '+i)
    previous=s.stats.hits
   }
   if(s.flashes)count++
   else if(count){spans.push(count);count=0}
  }
  return spans
 })
 assert.deepEqual(pulses,[5,5,6])
 // Count the rows of white bone and blue rim in the victim's region.
 // Only a knockout should show white from head to toe.
 for(const reduced of [false,true]){
  await p.emulateMedia({reducedMotion:reduced?'reduce':'no-preference'})
  await p.waitForFunction(w=>matchMedia('(prefers-reduced-motion:reduce)').matches===w,reduced)
  const metrics=await p.evaluate(()=>{
   test.reset()
   const c=document.querySelector('canvas'),ctx=document.createElement('canvas').getContext('2d',{willReadFrequently:true})
   ctx.canvas.width=c.width;ctx.canvas.height=c.height
   const samples=[]
   dispatchEvent(new KeyboardEvent('keydown',{code:'KeyJ'}))
   for(let i=0;i<=81;i++){
    let render=[0,4,5,6,7,8,9,10,25,26,27,28,29,30,31,56,57,58,59,60,61,62,63,76,77].includes(i)
    const s=test.step(1,render)
    if(!render)continue
    ctx.drawImage(c,0,0)
    const data=ctx.getImageData(0,0,c.width,c.height).data
    let bright=0,red=0,total=0,whiteRows=new Set(),blueRows=new Set()
    for(let j=0;j<data.length;j+=4){
     let y=(data[j]+data[j+1]*2+data[j+2])*.25
     total+=y
     if(y>235)bright++
     const x=(j>>2)%c.width,row=Math.floor((j>>2)/c.width)
     if(x>c.width*.475&&x<c.width*.752&&row>c.height*.39&&row<c.height*.894){
      if(y>222&&data[j]>195)whiteRows.add(row)
      if(data[j]>115&&data[j]>data[j+1]*2.4&&data[j]>data[j+2]*2)red++
      if(data[j+2]>data[j]+45&&data[j+2]>data[j+1]+21)blueRows.add(row)
     }
    }
    samples.push({i,span:whiteRows.size/c.height,mean:total*4/data.length,bright:bright*4/data.length,red,blue:blueRows.size/c.height,top:Math.min(...whiteRows)/c.height,bottom:Math.max(...whiteRows)/c.height,flashes:s.flashes,scans:s.scans})
   }
   dispatchEvent(new KeyboardEvent('keyup',{code:'KeyJ'}))
   return samples
  })
  for(const m of metrics){
   assert.ok(m.bright<metrics[0].bright+.06)
   assert.ok(Math.abs(m.mean-metrics[0].mean)<12)
   const hit=!reduced&&[[5,5],[26,5],[57,5]].some(([i,n])=>i<=m.i&&m.i<i+n)
   assert.equal(m.flashes,Number(hit),JSON.stringify(m))
   const ko=!reduced&&m.i>=57&&m.i<77
   assert.equal(m.scans,Number(ko),JSON.stringify(m))
   assert.ok(hit||ko?m.blue>.1:m.blue<.02,JSON.stringify(m))
   if(ko)assert.ok(m.span>.25,JSON.stringify(m))
   else if(hit){
    assert.ok(m.span>.036&&m.span<.12,JSON.stringify(m))
    // The jab exposes the skull and the cross exposes only the lower ribs.
    assert.ok(m.i<26?m.bottom<.565:m.top>.565&&m.bottom<.72,JSON.stringify(m))
   }else assert.ok(m.span<.035,JSON.stringify(m))
  }
  if(!reduced)for(let i of [5,26,57]){
   const hit=metrics.find(m=>m.i===i)
   const before=metrics.find(m=>m.i===i-1)
   assert.ok(hit.red>before.red,JSON.stringify({hit,before}))
  }
  console.log(reduced?'Reduced motion':'Blue hits, local white bones, red droplets and full KO',Math.max(...metrics.map(m=>m.red)))
 }
 assert.deepEqual(errors,[])
 console.log('PASS')
}finally{await browser.close()}

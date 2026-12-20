import {start,attachPad} from './browser.mjs'
import assert from 'node:assert/strict'
import {writeFileSync} from 'node:fs'
const {page:p,browser}=await start('test.html',968,526)
const cases=[
 ['laptop',1,'a',41,'pickup'],
 ['chair',0,'',0,'pickup'],['paper',0,'d',22,'pickup'],
 ['chair',0,'a',16],['mug',0,'a',11],['vase',8,'',0],['stool',2,'',0],
 ['monitor',14,'wd',41],['phone',9,'aw',34],['keys',5,'',0],['binder',6,'',0],
 ['lamp',4,'aw',34],['calculator',4,'wa',22],['carton',4,'a',22],['tablet',13,'w',22],
 ['planter',12,'dw',22],['cushion',12,'w',28],['lid',10,'w',34],['radio',5,'a',22],
 ['server',5,'w',34],['chair',13,'',0],['flag',0,'wd',69],['chair',1,'w',11]
]
const errors=[]
p.on('pageerror',e=>errors.push(e))
try{
 await p.waitForFunction(()=>window.test)
 await attachPad(p)
 await p.evaluate(()=>test.step(0))
 for(let [tag,z,dir,t,k='j'] of cases){
  const outcome=await p.evaluate(([tag,z,dir,t,save,k])=>{
   const key=(k,on)=>dispatchEvent(new KeyboardEvent(on?'keydown':'keyup',{code:'Key'+k.toUpperCase()}))
   test.reset(z)
   if(dir){
    key(dir[0],true);test.step(Math.round(t*.52),false)
    if(dir[1])key(dir[1],true)
    test.step(t-Math.round(t*.52),false)
    for(let k of dir)key(k,false)
   }
   if(k==='pickup'){padButton(k,true);padButton(k,false)}else{key(k,true);key(k,false)}
   let s=test.step(1),frames=[],carry=s.carry
   for(let k=1;k<=69;k++){
    let shot=save&&[4,9,12,15,17,21,22,25,29,33,39,43,50,66].includes(k)
    s=test.step(1,shot)
    if(shot)frames.push([k,document.querySelector('canvas').toDataURL().split(',')[1]])
    if(!s.cast.every(c=>Number.isFinite(c[1]+c[2]+c[3])))throw Error('Invalid position')
   }
   let result=[s.stats.hits,s.stats.pickups[0],s.physics.pieces,s.scans,s.physics.fragments]
   test.reset(z)
   let clean=test.step(1)
   return {result,frames,carry,left:clean.physics.pieces}
  },[tag,z,dir,t,process.argv.includes('save'),k])
  for(const [n,png] of outcome.frames)writeFileSync('obj'+tag+z+'_'+n+'.png',Buffer.from(png,'base64'))
  console.log(z,tag,outcome.result.join(','),outcome.carry?.[1])
  assert.equal(outcome.result[1],tag)
  if(tag!=='flag')assert.ok(outcome.result[0]>=1)
  if(tag==='phone'||tag==='radio'||tag==='calculator')assert.equal(outcome.result[0],2)
  if(['monitor','phone','laptop'].includes(tag))assert.equal(outcome.result[4],2)
  assert.ok(outcome.left===0&&!outcome.result[3])
 }
 assert.deepEqual(errors,[])
 console.log('PASS')
}finally{await browser.close()}

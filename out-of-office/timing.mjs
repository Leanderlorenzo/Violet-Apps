import {start,attachPad} from './browser.mjs'
import assert from 'node:assert/strict'
const {page:p,browser:b}=await start()
try{
 await p.waitForFunction(()=>!!window.test)
 await attachPad(p)
 const list={JJK:'double',KJJ:'hammer',KJK:'air',KKJ:'vaultSmash',KKK:'heel',JKJ:'split',JJJ:'upper',JKK:'scissor',JJI:'torrent',JKI:'piston',KJI:'ricochet',KKI:'pendulum',JJKJ:'double',JKKK:'scissor',JKJJ:'split',JJJJ:'upper',JJJK:'upper',KKKK:'heel',JKJK:'split',JJKK:'double'}
 let out=await p.evaluate(list=>{
  test.step(0)
  function keys(code,on){
   const action={I:'spin',U:'grab',S:'down'}[code]
   if(action)padButton(action,on)
   else dispatchEvent(new KeyboardEvent(on?'keydown':'keyup',{code:'Key'+code}))
  }
  const log={}
  for(let seq of [...Object.keys(list),'I','U','SU','AD','WALK','NEUTRAL']){
   test.reset()
   let prev,prevState,last,max=Array(9).fill(0),when=Array(9),hit=[]
   for(let i=0;i<136;i++){
    if(seq==='WALK'||seq==='AD'){
     if(i===0)keys('A',true)
     if(i===41&&seq==='AD'){keys('A',false);keys('D',true)}
     if(i===70){keys('A',false);keys('D',false)}
    }else if(seq==='SU'){
     if(i===0){keys('S',true);keys('U',true)}
     if(i===1){keys('S',false);keys('U',false)}
    }else if(seq!=='NEUTRAL'){
     const k=[0,11,34,seq.startsWith('JJJ')?43:58].indexOf(i)
     if(k>=0&&seq[k]){keys(seq[k],true);keys(seq[k],false)}
    }
    let s=test.step(1,false),a=s.cast[0],pts=test.sampleJoints()
    if(a[5]<100)break
    if(s.stop&&!prevState?.stop)hit.push(i)
    if(prev)pts.forEach((v,n)=>{
     let delta=Math.hypot(...v.map((x,j)=>x-prev[n][j]))
     if(delta>max[n]){max[n]=delta;when[n]=[i,a[6],a[7]].join('-')}
     if(!Number.isFinite(delta))throw new Error('Invalid joint')
    })
    prev=pts;prevState=s;last=s
    if(seq==='NEUTRAL'&&i===90)break
   }
   log[seq]={max:max.map(x=>+x.toFixed(3)),when,hit,hits:last.stats.hits,best:last.stats.best,moves:last.stats.attacks,knockouts:last.stats.kos,boards:last.physics.boards,panels:last.physics.panels,slams:last.stats.slams}
  }
  return log
 },list)
 for(let [key,o] of Object.entries(out)){
  console.log(key,o.moves.join('+'),o.hits,o.best,o.hit.join(','),o.max.map((x,i)=>x+(x>.282?'@'+o.when[i]:'')).join(' '))
 }
 for(let [k,m] of Object.entries(list)){
  assert.equal(out[k].moves[2],m)
  const count=k.endsWith('I')||k.length===4?5:['JJK','JKJ','JKK','KJJ','KJK'].includes(k)?4:3
  assert.ok(out[k].best>=count,k+' dropped before hit '+count)
 }
 // A quick fourth tap gets a wind-up, two contacts and a distinct
 // finishing trajectory. Three-tap routes above must stay available.
 const ends={JJJJ:'leapCross',JJJK:'fallingHeel',KKKK:'flyingHeel',JKJJ:'shortCross',JKJK:'shortDrop',JJKK:'shortHeel'}
 for(const [keys,finish] of Object.entries(ends)){
  assert.equal(out[keys].moves.at(-1),finish,keys)
  assert.equal(out[keys].knockouts,1,keys)
  assert.equal(out[keys].hits,5,keys)
 }
 assert.equal(out.SU.slams,1)
 assert.ok(out.KKK.boards>1&&out.KKK.panels>1)
 assert.ok(Math.max(...out.NEUTRAL.max)<.04)
 // The player runs into the front workstation and comes back to
 // guard. Both elbows should travel in a continuous arc at the stop.
 for(const key of ['AD','WALK']){
  const {max}=out[key]
  assert.ok(Math.max(...max)<.32)
  assert.ok(Math.max(max[3],max[7])<.26,key+' elbow crossed the shoulder')
 }
 assert.ok(Math.max(...out.U.max)<.391)
 for(let key of Object.keys(list))assert.ok(Math.max(...out[key].max)<.46)
 console.log('PASS')
}finally{await b.close()}

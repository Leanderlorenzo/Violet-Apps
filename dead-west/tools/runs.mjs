import {prepare,hunterSheet} from '../web/figures.js'
import {session,names,pole} from '../web/game.js'
import {times} from '../web/samples.js'
import assert from 'node:assert/strict'
await prepare()
for(const [key,n] of Object.entries({case:5,fire0:3,howl:14,angry:14,die:7,warning:7})){
  assert.equal(times[key].length,n)
}
let activeSounds=new Set(),hits=0
const g=session((name)=>{assert.ok(times[name]||['fire8','load8','set8','gulpSip','scald','flareCry','brushFire','snarl'].includes(name),name+' missing');activeSounds.add(name);if(name==='hit'||name==='drop')hits++})
const restart=(i,night)=>{
  if(g.mode==='pick')g.action(10)
  if(g.mode==='rack')g.action(8)
  if(g.mode==='play')g.action(2)
  g.action(3)
  g.action(night?(i%4===2?15:14):13)
  assert.equal(!!g.nightmare,night&&i%4===2)
  g.action(1,i)
  assert.equal(g.player.slot,0)
  assert.equal(g.player.ammo,6)
  assert.equal(g.dark===1,night)
}
function control(i){
 const p=g.player
 let closest=500,a=0
 for(const e of [...g.runners,g.boss]){
   if(!e||e.dead||e.hidden)continue
   const x=p.x-e.x,y=p.y-e.y,d=Math.hypot(x,y)-(e.kind?38:0)
   if(d<closest){closest=d;a=Math.atan2(y,x)}
 }
 const escape=closest<(p.spin?120:40)||g.boss?.wind>0
 a+=g.boss?.wind>0?1.15:i%2?.5:.35
 return escape?[Math.cos(a),Math.sin(a)]:[0,0]
}
const kinds=new Set()
const checked=new Set()
const peakSpine=new Map()
let padding=hunterSheet[1]
function inspectPose(b){
 // Measure the projected torso from the feet, independent of the leg tips.
 // Sample the highest stride so turns and dipping to feed remain possible.
 peakSpine.set(b.kind,Math.max(peakSpine.get(b.kind)??0,b.y-b.backY))
 const [w,h]=hunterSheet
 const api=g.cast.api,ptr=api.frame(-2,b.dead)
 const px=new Uint32Array(api.memory.buffer,ptr,w*h)
 const first=px.findIndex(v=>(v>>>24)>16)
 assert.ok(first>=0,'empty pose')
 padding=Math.min(padding,Math.floor(first/w))
 assert.ok(padding>0,'hunter clipped at top: '+b.kind)
 checked.add(b.kind)
}
let long=0,fresh=0,measured=0,maxWave=0,followUps=0
function distance(a,b){return Math.hypot(a.x-b.x,a.y-b.y)}
function clear(body,radius) {
 const post=pole(Math.round((body.x+121)/536),Math.round((body.y+55)/284))
 assert.ok(distance(body,post)>=radius+5.49,'inside pole')
 for(const stone of g.graves)assert.ok(distance(body,stone)>=radius+stone.r-.01,'inside headstone')
}
const panels=new Set(),wounds=new Set(),hitsAtDeath=new Set()
let crawlDistance=0,reeling=0
const soak=process.env.SOAK==='1'
for(let i=0;i<(soak?72:12);i++){
 const night=soak?i%2===0:i>=6
 restart(i,night)
 assert.equal(g.graves.length,5)
 let picks=0,arrival=null,drag=new Map()
 hits=0
 for(let j=0;j<(soak?6500:5200);j++){
  if(g.mode==='won'){assert.equal(g.wave,10);g.action(1)}
  if(g.mode==='pick'){
    assert.equal(g.wave,[1,3,6,9][picks])
    if(!panels.has(g.wave)){
      for(let k=0;k<3;k++){
        assert.equal(g.point(184,273+140*k,360),10+k)
        g.cast.api.panel(10+k,1,0,true)
      }
      panels.add(g.wave)
    }
    drag.clear()
    g.action([10,11,10,10][picks++])
  }
  if(g.mode!=='play'||g.wave>=21)break
  assert.equal(!!g.nightmare,!!((night&&i%4===2)||g.wave>=20))
  let [x,y]=control(i)
  if(g.boss&&!g.boss.dead&&distance(g.player,g.boss)<72&&g.player.spin){
    x=g.player.x-g.boss.x;y=g.player.y-g.boss.y
  }
  g.advance(x,y,360,12)
  if(!night&&g.wave===1 && hits===1){assert.equal(g.dead,0);fresh++}
  for(const v of g.remains)assert.ok(Number.isFinite(v.X+v.Y+v.bend+v.spin))
  for(const m of g.runners){
    assert.ok(m.role>=4&&m.role<=8)
    if(m.wound&&!wounds.has(m.wound)){
      g.cast.api.frame(m.id,m.dead)
      wounds.add(m.wound)
    }
    if(m.wound===8&&!m.dead&&m.since>0.1)reeling++
    if(m.wound===4&&!m.hidden&&!m.dead&&m.since>.54){
      if(!drag.has(m.id))drag.set(m.id,{x:m.x,y:m.y})
      crawlDistance=Math.max(crawlDistance,distance(m,drag.get(m.id)))
    }
    if(m.dead&&m.wound===8&&m.hits<3&&g.wave===1){
      assert.ok((m.hits===1||m.hits===2)&&m.since>=3.09,'headless walk must precede collapse')
    }else if(m.dead&&m.wound!==15&&g.wave===1){hitsAtDeath.add(m.hits);assert.ok(m.hits===3||m.hits===4)}
  }
  assert.ok(g.player.ammo>=0&&g.player.ammo<=g.player.cap)
  assert.ok(g.runners.length<=22)
  clear(g.player,9)
  if(g.boss){
    const b=g.boss
    assert.ok(g.time>=5.49)
    kinds.add(b.kind)
    if(!b.dead){
      const r=b.kind>=7?39:26
      assert.ok(distance(g.player,b)>=r+11.90,'overlap '+distance(g.player,b))
      clear(b,r)
      if(j%12===0||!checked.has(b.kind))inspectPose(b)
      measured++
      arrival=null
    }else if(b.kind>=7&&arrival===null){arrival=g.wave}
  }
  if(arrival!==null&&g.wave>arrival&&g.issued>0){followUps++;arrival=null}
 }
 // A fatal capture can land on the last control tick. Allow just the
 // non-interactive ending to run, still failing if that sequence stalls.
 for(let j=0;j<42&&g.mode==='play'&&g.player.down>0;j++)g.advance(0,0,360,12)
 assert.ok(g.mode==='lost'||g.wave>=21,'stalled ride '+i+' at '+g.time)
 if(g.wave>10){assert.equal(picks,4);long++}
 maxWave=Math.max(maxWave,g.wave)
}
console.log('Creature clearance',padding,'pixels across',checked.size,'types')
// Bound both ends so a regression to the previous stilted stance also fails.
for(const [index,[min,max]] of [[65,88],[72,95],[112,146],[100,128],[98,135],[115,150],[145,180]].entries()){
 const kind=index+3
 const height=peakSpine.get(kind)
 assert.ok(height>=min&&height<=max,'unexpected torso height for hunter '+kind+' at '+height)
}
console.log('Max wave',maxWave,'beyond ten',long,'new waves after large hunters',followUps,'hunter types',[...kinds],'collision samples',measured)
assert.ok(fresh&&long&&followUps)
assert.equal(panels.size,4)
assert.equal(hitsAtDeath.size,2)
assert.ok(crawlDistance>35&&reeling>0)
for(const id of [1,2,4,8])assert.ok([...wounds].some(n=>(n&id)!==0))
console.log("Damage poses:",[...wounds],"longest crawl",Math.round(crawlDistance),"first-stage hits",[...hitsAtDeath],"perk screens",panels.size)

assert.ok([...kinds].some(n=>n>=7)&&[...kinds].some(n=>n<7))
for(let slot=0;slot<names.length;slot++){
 restart(721,true)
 assert.equal(g.point(28,747,360),28)
 assert.equal(g.point(326,748,360),21)
 assert.equal(g.point(186,748,360),7)
 g.action(4);assert.equal(g.mode,'rack')
 g.action(20+slot);assert.equal(g.mode,'play');assert.equal(g.player.slot,slot)
 let before=-1,steps=0
 activeSounds.clear()
 for(let j=0;j<430&&g.mode==='play';j++){
  g.advance(0,0,360,4)
  if(g.player.spin){assert.ok(g.player.shown>=before);before=g.player.shown;steps++}
  else before=-1
  if(j%20===0)g.cast.api.frame(-1,0)
 }
 assert.ok(steps>0,names[slot]+' no reload')
 assert.ok(activeSounds.has('fire'+slot))
 assert.equal(activeSounds.has('case'),slot<7)
 assert.equal(g.ejected>0,slot<7)
 assert.ok(g.cases.length<=48)
}
// The weight lands once per animation. Menu time and interrupted poses
// must never produce a delayed catch or advance the ammunition counter.
{
 const sounds=[]
 const r=session(name=>{
  if(name==='load8'||name==='set8')sounds.push([name,r.player.spin])
 })
 r.action(1,721);r.action(4);r.action(28)
 for(let j=0;j<10;j++)r.advance(1,0,360,4)
 r.action(2)
 const paused=r.player.spin
 r.advance(1,0,360,12)
 assert.equal(r.player.spin,paused)
 r.action(2);r.action(4);r.action(20)
 for(let j=0;j<30;j++)r.advance(1,0,360,4)
 assert.deepEqual(sounds.map(s=>s[0]),['load8'])
 r.action(4);r.action(28)
 for(let j=0;j<161;j++)r.advance(1,0,360,1)
 assert.deepEqual(sounds.map(s=>s[0]),['load8','load8','set8'])
 assert.ok(Math.abs(sounds[2][1]-.64)<.007)
 assert.equal(r.player.ammo,1)
}
let rider=0,meals=0
for(let id=0;id<16;id++){
 restart(id,true)
 let prior=-1,exposures=0
 for(let j=0;j<520&&g.mode==='play';j++){
  const a=6*g.time
  g.advance(Math.cos(a),Math.sin(a),360,6)
  if(g.boss?.prey===-1){
    assert.ok(g.player.down>0)
    assert.ok(g.boss.age>prior)
    prior=g.boss.age;exposures++
    if(exposures%8===0)g.cast.api.frame(-2,0)
  }
  if(g.boss?.prey>=0 && g.boss.age>.15)assert.ok(g.runners.some(m=>m.id===g.boss.prey&&m.hidden))
 }
 if(g.eaten){assert.equal(g.mode,'lost');assert.ok(exposures>40);rider++}
 if(g.taken)meals++
}
assert.ok(meals && rider)
console.log('Night Hunt',meals,'rides with runner captures and',rider,'rider captures. All nine guns fired and reloaded.')


// Hold the rider in place past the former fade duration, leave the body,
 // then retrace the path without changing levels or resetting the session.
{
 const trip=session()
 trip.action(14);trip.action(1,3);trip.action(27)
 let span=0,maxSamples=0
 const step=x=>{
   if(trip.mode==='pick')trip.action(10)
   trip.advance(x,0,360,3)
   if(trip.wake.length)span=Math.max(span,Math.abs(trip.aim-trip.wake[0].aim))
   maxSamples=Math.max(maxSamples,trip.wake.length)
 }
 for(let i=0;i<820&&(!trip.husks.length||trip.time-trip.husks[0].born<2.25);i++)step(0)
 assert.ok(span>2&&maxSamples<=21)
 assert.ok(trip.time-trip.husks[0].born>2)
 assert.equal(trip.husks[0].bare,false)
 for(let i=0;i<112;i++)step(1)
 assert.ok(trip.husks[0].bare)
 for(let i=0;i<200&&trip.cam.x>trip.husks[0].x+105;i++)step(-1)
 assert.ok(Math.abs(trip.cam.x-trip.husks[0].x)<160)
 assert.equal(trip.husks[0].bare,true)
 trip.action(2);trip.action(3);trip.action(1,2)
 assert.equal(trip.husks.length,0)
}
console.log('Swept wake, remains and new ride resets passed.')

// The ninth rack row must share the quick switch ring and keep flying after
// selection changes. Observe the live simulation, including splash groups.
{
 let launched=0,booms=0,groups=0,hunters=0
 for(let seed=1;seed<=8;seed++){
   const r=session(name=>{if(name==='fire8')launched++;if(name==='boom')booms++})
   r.action(14);r.action(1,seed);r.action(4)
   assert.equal(r.point(194,670,360),28)
   assert.equal(r.point(181,745,360),8)
   r.action(28)
   assert.equal(r.point(331,747,360),20)
   assert.equal(r.point(28,747,360),27)
   let swapped=false
   for(let i=0;i<1400;i++){
     if(r.mode==='pick')r.action(10)
     if(r.mode!=='play')break
     const kills=r.dead,prev=r.boss
     r.advance(0,0,360,3)
     if(seed===1&&!swapped&&r.traces.some(b=>b.slot===8)){
       r.action(20);swapped=true
     }
     if(r.flares.length){
       if(r.dead-kills>=2)groups++
       if(prev&&!prev.dead&&r.boss&&r.boss.life<prev.life)hunters++
       for(const a of r.flares)assert.ok(a.radius>0&&a.t>=0&&Number.isFinite(a.x+a.y))
       if(swapped){
         assert.equal(r.player.slot,0)
         r.action(2);r.action(3);r.action(1,33)
         assert.equal(r.flares.length,0)
         break
       }
     }
   }
   if(seed===1)assert.ok(swapped&&booms>0,'lost flight on swap')
 }
 assert.ok(groups>0&&hunters>0&&booms>0&&booms<=launched,JSON.stringify({launched,booms,groups,hunters}))
 console.log('Rocket tests passed',{launched,booms,groups,hunters})
}

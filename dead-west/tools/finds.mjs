import {prepare} from '../web/figures.js'
import {session} from '../web/game.js'
import assert from 'node:assert/strict'
await prepare()
const events=[],g=session(name=>events.push({name,t:g.time}))
const cues=key=>events.filter(e=>e.name===key)
const move=(x=0,y=0,n=1)=>g.advance(x,y,360,n)
function checkFields(){
 const api=g.cast.api,sites=[]
 for(let i=-3;i<=3;i++)for(let j=-3;j<=3;j++){
    const ptr=api.crop_rows(i,j)
    const rows=new Float32Array(api.memory.buffer,ptr,30)
    for(let k=0;k<27;k+=3){
      const [x,y,w,a,b,v]=rows.subarray(k,k+6)
      if(w&&v)sites.push({lo:Math.max(x,a)+25.99,hi:Math.min(x+w*115,a+v*115)-21.99,y:(y+b)/2+3})
    }
 }
 for(const p of g.patches)assert.ok(sites.some(r=>p.x>=r.lo&&p.x<=r.hi&&Math.abs(p.y-r.y)<.012),'outside corn')
}
function ride(seed,takeHit=false){
 if(g.mode==='play')g.action(2)
 g.action(3);g.action(13);g.action(1,seed)
 events.length=0
 assert.ok(!g.armed&&!g.toss&&!g.blast&&!g.haze&&!g.sip&&!g.glass&&!g.rush&&!g.healed)
 checkFields()
 const p=g.player,at={...g.patches.reduce((a,b)=>Math.hypot(a.x,a.y)<Math.hypot(b.x,b.y)?a:b)}
 if(takeHit)for(let i=0;i<1200&&p.hp===5;i++)move(20-p.x,57*Math.sin(g.time*2)-p.y)
 for(let i=0;i<245&&!g.find;i++)move(at.x-p.x,at.y-p.y)
 assert.equal(g.find,at.kind)
 assert.equal(cues(['','bundle','ember','bottle'][at.kind]).length,1)
 assert.ok(!g.patches.some(q=>Math.hypot(q.x-at.x,q.y-at.y)<.2))
 const snapshot=()=>[g.time,g.haze,g.sip,g.armed,g.rush,g.toss?.rest]
 const before=snapshot()
 g.action(2);move(1,1,20);assert.deepEqual(snapshot(),before);g.action(2)
 return g.time
}
for(let i=1;i<=54;i++)ride(i)
// Approach a cigar while the new weapon is still mid-reload.
g.action(2);g.action(3);g.action(1,1);g.action(21)
const cigar=g.patches.reduce((a,b)=>Math.hypot(a.x,a.y)<Math.hypot(b.x,b.y)?a:b)
let spinning=0
for(let i=0;i<245&&!g.rush;i++){
 spinning=g.player.spin
 move(cigar.x-g.player.x,cigar.y-g.player.y)
}
assert.ok(spinning>0&&g.rush===8)
assert.equal(g.player.spin,0)
assert.equal(g.player.ammo,g.player.cap)
const start=ride(1)
assert.equal(g.rush,8)
for(let i=0;i<1200&&g.rush;i++){
 assert.equal(g.player.ammo,g.player.cap)
 assert.equal(g.player.spin,0)
 if(i===300)g.action(7)
 if(i===385)g.action(21)
 move()
}
assert.ok(!events.some(({name})=>name.startsWith('load')))
assert.ok(Math.abs(g.time-start-8)<.014)
const fast=cues('fire0').slice(0,2)
assert.ok(fast[1].t-fast[0].t<.15)
for(const wounded of [true,false]){
 const t=ride(wounded?5:2,wounded)
 assert.equal(g.haze,0)
 assert.ok(g.sip>1)
 for(let i=0;i<140&&!g.haze;i++){
   const hp=g.player.hp
   move()
   if(g.haze){
     assert.equal(g.player.hp,Math.min(hp+1,5))
     assert.equal(g.healed>0,wounded)
   }
 }
 assert.equal(cues('gulpSip').length,1)
 assert.equal(g.haze,5)
 assert.ok(Math.abs(g.time-t-.65)<.015)
 assert.ok(!cues('fire0').some(s=>s.t>t))
 const drink=g.time
 for(let i=0;i<65&&!g.glass;i++)move()
 assert.ok(g.glass&&!g.glass.landed)
 const stamp=g.glass.born
 assert.ok(Math.abs(stamp-t-1.08)<.02)
 g.action(2);move(1,0,55);assert.equal(g.glass.born,stamp);g.action(2)
 for(let i=0;i<65&&!g.glass.landed;i++)move()
 assert.ok(g.glass.landed&&Math.abs(g.time-stamp-.43)<.01)
 for(let i=0;i<800&&g.haze;i++)move()
 assert.equal(g.glass,null)
 assert.ok(Math.abs(g.time-drink-5)<.015)
}
ride(6)
assert.equal(g.armed,1)
for(let i=0;i<240&&!g.toss;i++)move()
assert.ok(g.toss&&!g.armed)
assert.equal(cues('lob')[0].t,cues('fire0')[0].t)
for(let i=0;i<128&&g.toss.u<1;i++)move()
const landed=g.time
assert.equal(g.toss.u,1)
const {X,Y}=g.toss
g.action(2);move(1,0,50);assert.equal(g.time,landed);g.action(2)
for(let i=0;i<420&&g.toss;i++){
 assert.equal(g.toss.X,X);assert.equal(g.toss.Y,Y)
 assert.equal(cues('boom').length,0)
 move()
}
assert.ok(Math.abs(g.time-landed-2)<.012)
assert.ok(g.blast&&g.runners.some(e=>e.wound===15))
assert.equal(g.player.hp,5)
for(let i=0;i<75;i++)move(0,0,2)
assert.equal(cues('boom').length,1)
assert.ok(!g.toss&&!g.blast)
// Follow the same throw into the blast this time.
ride(6)
for(let i=0;i<240&&!g.toss;i++)move()
const landing={...g.toss}
for(let i=0;i<450&&g.toss;i++){
 const dx=landing.X-g.player.x,dy=landing.Y-g.player.y
 if(Math.hypot(dx,dy)>72)move(dx,dy)
 else move()
}
assert.ok(g.blast)
assert.ok(Math.hypot(landing.X-g.player.x,landing.Y-g.player.y)<=g.radius)
assert.equal(g.player.hp,4)
assert.equal(cues('damage').length,1)
console.log('54 seeded corn layouts, heal + cap, sip, rush, fuse, blast, reset and pause passed.')

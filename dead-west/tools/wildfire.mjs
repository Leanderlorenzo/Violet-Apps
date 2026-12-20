import assert from 'node:assert/strict'
import {session} from '../web/game.js'
import {prepare} from '../web/figures.js'
await prepare()
const notes=[]
const g=session((name,volume,pan,pitch)=>notes.push({name,t:g.time,volume,pan,pitch}))
function ride(i) {
 if(g.mode==='pick')g.action(10)
 if(g.mode==='play')g.action(2)
 if(g.mode!=='title')g.action(3)
 assert.equal(g.night,1)
 // Veil moved the mode row down. The old row is empty and the new one
 // selects Nightmare without starting a ride.
 assert.equal(g.point(241,564,360),0)
 assert.equal(g.point(241,610,360),15)
 assert.equal(g.point(180,694,360),1)
 g.action(1,i)
 assert.equal(g.dark,1)
 assert.equal(g.scars.length,0)
 assert.equal(g.wake.length,0)
 g.action(27)
 assert.equal(g.player.cap,15)
 notes.length=0
}
ride(2)
let scorched=false,charred=false,caught=false,struck=0,worst=0,end=0,range=0
for(let i=0;i<476;i++){
 if(g.mode==='pick')g.action(10)
 g.advance(0,0,360,3)
 if(g.jet)range=Math.max(range,Math.hypot(g.jet.X-g.player.x,g.jet.Y+28-g.player.y))
 if(g.runners.some(e=>e.burn>0))caught=true
 if(g.piles.some(b=>b.charred))charred=true
 if(g.boss){
   assert.ok(Number.isFinite(g.boss.backX)&&Number.isFinite(g.boss.backY))
   worst=Math.max(worst,g.boss.rage)
   if(g.boss.burn>0)scorched=true
   if(g.boss.rage>0&&!struck){
     struck=g.time
     const snapshot=()=>[g.time,g.boss.life,g.boss.burn,g.scars.length,g.player.ammo]
     const state=snapshot()
     g.action(2);g.advance(0,0,360,180);assert.deepEqual(snapshot(),state);g.action(2)
   }
 }
 if(g.scars.length&&!end)end=Math.max(...g.scars.map(r=>r.start+r.width/128+3.45))
}
assert.ok(caught&&struck&&worst>.7)
assert.ok(range>245&&range<247)
assert.ok(end>0&&end<g.time&&g.scars.length>=5)
assert.ok(new Set(g.scars.map(r=>r.start)).size>3)
for(const key of ['brushFire','scald','flareCry'])assert.ok(notes.some(v=>v.name===key),key)
assert.ok(scorched&&charred)
// The ignition cry takes the place of an immediate, overlapping rage snarl.
assert.ok(notes.filter(v=>v.name==='flareCry').length<=2)
const shots=notes.filter(n=>n.name==='fire7')
assert.ok(shots.length>15&&shots[15].t-shots[14].t>2)
ride(7)
let meal=false,trail=false
for(let i=0;i<500&&g.mode==='play';i++){
 g.advance(i<235?1:0,0,360,3)
 if(g.boss?.full>0){
   meal=true
   assert.ok(!g.drops.some(d=>d.dy===0&&d.dx===0))
   if(g.stains.some(d=>d.t<.05&&Math.hypot(d.x-g.boss.x,d.y-g.boss.y)<18&&d.k>=2.1&&d.k<5.5))trail=true
 }
}
assert.ok(meal&&trail)

// Cross a newly ignited row before any attacker can reach the player.
// The first hot root costs a heart. Nearby rows cannot stack in the same hit.
ride(3)
let root
for(let i=0;i<195;i++){
 const p=g.player
 if(!root&&g.scars.length)root={...g.scars[0]}
 g.advance(root?root.x+25-p.x:0,root?root.y-p.y:0,360,3)
 if(p.hp===5)continue
 assert.ok(root&&g.time>root.start)
 assert.ok(g.runners.every(m=>m.dead||Math.hypot(m.x-p.x,m.y-p.y)>50))
 assert.equal(p.hp,4)
 for(let k=0;k<32;k++)g.advance(0,0,360,3)
 assert.equal(p.hp,4)
 break
}
assert.equal(g.player.hp,4)
console.log('Night, sweep, ignition voices, limited fuel, paused fire, ash, rage and ground trails passed')

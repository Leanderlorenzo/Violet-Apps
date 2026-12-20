import {prepare} from '../web/figures.js'
import {session,names} from '../web/game.js'
import assert from 'node:assert/strict'
await prepare()

// Sample the same compiled simulation as the phone, including the audio bridge.
const human=new Set(),hunter=new Set()
let bossFire=0,lateTick=0,ash=0,mounted=0,pressed=0,prey=0,snarl=0
// Rocket groups have one shared impact sound, tested separately in runs.mjs.
const direct=names.filter(name=>name!=='ROCKET LAUNCHER')
for(let slot=0;slot<direct.length;slot++){
 for(let seed=1;seed<=6;seed++){
  const g=session((name,volume,pan,pitch,kind,weapon)=>{
    if(name==='snarl')snarl++
    if(weapon==null)return
    assert.equal(weapon,slot)
    assert.ok(Number.isFinite(volume+pan+pitch))
    if(name==='wet')hunter.add(weapon)
    else {assert.ok(name==='hit'||name==='drop');human.add(weapon)}
  })
  g.action(1,seed)
  g.action(20+slot)
  for(let i=0;i<1350;i++){
    if(g.mode==='pick')g.action(g.wave===1?12:10)
    if(g.mode!=='play')break
    const b=g.boss,p=g.player
    const approach=p.pony&&b&&!b.dead
    g.advance(approach?b.x-p.x:0,approach?b.y-p.y:0,360,3)
    if(g.piles.some(r=>r.charred))ash++
    const h=g.boss
    if(!h||h.dead||p.down)continue
    if(h.burn&&h.kind>=7&&h.life<1)bossFire++
    const clearance=h.kind>=7?48:30
    const distance=Math.hypot(h.x-p.x,h.y-p.y)
    const gap=distance-clearance-(p.pony?15:12)
    if(gap<2)pressed++
    if(p.pony&&distance<clearance+52)mounted++
    assert.ok(gap>-.12,'Rider clipped through the hunter '+JSON.stringify({seed,slot,i,gap}))
    for(const e of g.runners){
      if(e.dead||e.hidden||e.id===h.prey)continue
      const margin=Math.hypot(h.x-e.x,h.y-e.y)-clearance-9
      if(margin<1)prey++
      assert.ok(margin>-.12,'Runner clipped through the hunter '+JSON.stringify({seed,slot,i,margin}))
    }
  }
 }
}
console.log({human:[...human],hunter:[...hunter],mounted,pressed,prey,bossFire,ash,snarl})
assert.equal(human.size,direct.length)
assert.equal(hunter.size,direct.length)
assert.ok(mounted&&pressed&&prey&&bossFire&&ash&&snarl)

// Turn away and change slot after ignition, before the next damage pulse.
for(let seed=1;seed<=6;seed++){
 const g=session()
 g.action(1,seed);g.action(27)
 for(let i=0;i<1150;i++){
   if(g.mode==='pick')g.action(10)
   if(g.mode!=='play')break
   g.advance(0,0,360,3)
   const h=g.boss
   if(!h?.burn||h.kind<7||h.dead)continue
   g.action(20)
   for(let j=0;j<20;j++)g.advance(1,0,360,3)
   if(g.boss?.kind===h.kind&&g.boss.life<h.life&&g.boss.burn<h.burn)lateTick++
   break
 }
}
assert.ok(lateTick>0)
console.log('Persistent heat after weapon switch on',lateTick,'rides')

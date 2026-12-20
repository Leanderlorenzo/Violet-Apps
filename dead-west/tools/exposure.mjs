import assert from 'node:assert/strict'
import {prepare} from '../web/figures.js'
import {session,names} from '../web/game.js'
await prepare()
const events=[]
const g=session(name=>events.push([name,g.time]))
assert.equal(g.night,1)
assert.equal(g.nightmare,0)
const api=g.cast.api
function cover(t){
 const ptr=api.panel(0,t,0,true)
 return new Uint32Array(api.memory.buffer,ptr,720*1600).slice()
}
const first=cover(.06),next=cover(3.43)
const moved=(lo,hi)=>first.subarray(lo*720,hi*720).some((v,i)=>v!==next[lo*720+i])
assert.ok(!moved(125,310)&&!moved(1295,1405),'moving cover lettering')
assert.ok(moved(375,1000),'frozen illustration')
assert.ok(api.lamp_power(0,0,4)>.8)
assert.equal(api.lamp_power(0,0,5.7),0)
assert.ok(api.lamp_power(0,0,7.6)>.8)
assert.ok(api.lamp_power(0,1,5.7)>.6,'synchronised blackout')
// At the first outage only the lamp's own pool should dim. Larger alpha
// means darker paper. Sample the player's light and an unlit corner too.
for(const mode of [14,15]){
  const ride=session()
  ride.action(mode);ride.action(1,2)
  const lights=ride.cast.api
  function opacity(x,y){
    const ptr=lights.lightmap(x,y,1,1,1)
    return new Uint8Array(lights.memory.buffer,ptr,4)[3]
  }
  const sample=()=>[opacity(-98,-145),opacity(0,-16),opacity(141,373)]
  const lit=sample()
  while(ride.time<5.9&&ride.mode==='play')ride.advance(0,0,360,12)
  const unlit=sample()
  assert.equal(lights.lamp_power(0,0,ride.time),0)
  assert.ok(unlit[0]>lit[0]+15,'lamp pool stayed bright')
  assert.ok(unlit[1]<=lit[1]+3&&unlit[1]<62,'rider light failed')
  assert.ok(unlit[2]<=235&&unlit[2]<=lit[2]+3,'moonlight failed')
}
// The shared failure is separate from each pole's normal flicker.
for(const t of [8,10.5,13,40,45]){
  assert.equal(api.outage(t),1)
  for(let i=-2;i<=2;i++)for(let j=-3;j<=3;j++)assert.equal(api.lamp_power(i,j,t),0)
}
for(const t of [0,7.5,13.7,39,46])assert.equal(api.outage(t),0)
for(const mode of [13,14,15]){
  const ride=session()
  ride.action(mode);ride.action(1,3)
  const lights=ride.cast.api
  const opacity=(x,y)=>{
    const ptr=lights.lightmap(x,y,1,1,4)
    return new Uint8Array(lights.memory.buffer,ptr,4)[3]
  }
  let trail=false,eyes=false,quiet=false,restored=false
  for(let i=0;i<600&&ride.mode==='play';i++){
    ride.advance(0,0,360,3)
    const p=ride.player
    if(ride.time>13.8){restored=opacity(p.x,p.y-16)<70;break}
    if(ride.time<8||ride.time>13)continue
    assert.ok(opacity(p.x+155,p.y+320)>240,'shot exposed the whole scene')
    if(ride.time>8.4&&ride.time<9&&!ride.traces.length){
      quiet=opacity(p.x,p.y-16)>155&&opacity(p.x+105,p.y)>240
    }
    for(const b of ride.traces){
      const u=Math.min(1,b.t*b.speed/b.range)
      const x=b.x+b.mx*(1-u),y=b.y+b.my*(1-u)-b.height*u
      if(Math.hypot(x-p.x,y-p.y)>80&&opacity(x,y)<90&&opacity(x+14,y)<130)trail=true
    }
    if(ride.boss&&!ride.boss.dead&&!eyes&&i%8===0){
      const ptr=lights.frame(-2,0),count=lights.eye_count()
      if(!count)continue
      const mask=new Uint32Array(lights.memory.buffer,lights.eye_pixels(),count)
      const pixels=new Uint32Array(lights.memory.buffer,ptr,664*928)
      assert.ok(mask.every(k=>pixels[k]===0xfff6f6f6),'eye mask escaped the pupils')
      eyes=true
    }
  }
  assert.deepEqual({quiet,eyes,trail,restored},{quiet:true,eyes:true,trail:true,restored:true})
}
function begin(light,seed,slot) {
  if(g.mode==='pick')g.action(10)
  if(g.mode==='play')g.action(2)
  g.action(3)
  g.action(light)
  g.action(1,seed)
  g.action(20+slot)
  events.length=0
}
const moving=new Set()
let gap=Infinity,cries=0
for(let run=0;run<54;run++){
  const slot=run%names.length, light=13+Math.floor(run/names.length)%3
  begin(light,run+1,slot)
  const wounded=new Map()
  let arrival=0,beam=false,trace=false
  for(let frame=0;frame<660&&g.mode==='play';frame++){
    g.advance(0,0,360,3)
    if(g.boss&&!arrival)arrival=g.time
    if(g.jet)beam=true
    for(const t of g.traces){
      assert.equal(t.slot,slot)
      trace=true
    }
    for(const e of g.runners){
      if(e.dead||e.hidden||![4,7,8].includes(e.wound)||e.since<.23)continue
      const prev=wounded.get(e.id)
      if(!prev)wounded.set(e.id,{...e})
      else if(e.since-prev.since>.15&&Math.hypot(prev.x-e.x,prev.y-e.y)>3)moving.add(e.wound)
    }
  }
  assert.ok(arrival>=5.5&&arrival<5.56,'first encounter '+arrival+' in mode '+light)
  assert.equal(beam,slot===6||slot===7)
  assert.ok(trace||beam,names[slot])
  assert.ok(events.some(([n])=>n==='fire'+slot))
  let last=-Infinity
  for(const [event,time] of events)if(event==='angry'){
    cries++
    gap=Math.min(gap,time-last)
    last=time
  }
}
assert.ok(cries>5&&Number.isFinite(gap)&&gap>1.2,'hunter vocal spacing '+gap)
assert.deepEqual(moving,new Set([4,7,8]))
console.log('54 rides, all nine effects, three lighting modes, hunter delay and three wounded gaits passed. Pain calls',cries,'min gap',gap.toFixed(2))

import {prepare,hunterSheet} from '../web/figures.js'
import {session} from '../web/game.js'
await prepare()
import assert from 'node:assert/strict'
// Fixed input policy tested on the production module. No wave skip or extra life.
const seed=Number(process.env.RIDE_SEED||2),slot=4
{
 const groups=[[],[]]
 const g=session((key,vol,pan,pitch,kind)=>{
   if(key==='warning'){
     assert.ok(kind>=3&&kind<=9)
     const major=kind>=7,group=groups[+major],count=major?3:4
     assert.notEqual(group.at(-1),kind,'repeat across a shuffle')
     assert.ok(!group.slice(group.length-group.length%count).includes(kind),'repeat within a shuffle')
     group.push(kind)
   }
 })
 g.action(14);g.action(1,seed);g.action(4);g.action(20+slot)
 let picks=0,last=1,dawns=0
 const waves=new Map()
 const arrivals=new Map()
 for(let i=0;i<10000&&g.wave<21;i++){
  if(g.wave<=10)waves.set(g.wave,g.issued)
  if(g.mode==='won'){
    assert.equal(g.wave,10)
    assert.equal([...waves.values()].reduce((a,b)=>a+b),90)
    assert.deepEqual(groups.map(list=>list.length),[5,5])
    assert.equal(g.husks.length,10)
    for(let index=0;index<10;index++){
      assert.ok(g.cast.api.husk(index))
      const bone=g.cast.api.fossil(index)
      const sheet=new Uint32Array(g.cast.api.memory.buffer,bone,hunterSheet[0]*hunterSheet[1])
      assert.ok(sheet.filter(pixel=>(pixel>>>24)>128&&(pixel&255)<70).length>430,'missing charcoal bones')
    }
    assert.equal(g.point(180,552,360),3)
    assert.ok(g.cast.api.panel(0,1,0,true))
    const stats=[g.earned,g.player.hp,g.serial]
    assert.equal(g.point(180,472,360),1)
    g.action(1)
    assert.equal(g.wave,11)
    assert.deepEqual([g.earned,g.player.hp,g.serial],stats)
    last=11;dawns++
  }
  if(g.mode==='pick')g.action([10,10,10,11][picks++])
  if(g.mode!=='play')break
  let danger=400,a=0
  for(let e of [...g.runners,g.boss]){
   if(!e||e.dead||e.hidden)continue
   let x=g.player.x-e.x,y=g.player.y-e.y,d=Math.hypot(x,y)-(e.kind?48:0)
   if(d<danger){danger=d;a=Math.atan2(y,x)}
  }
  a+=g.boss?.wind>0?1.35:.42
  const retreat=danger<(g.player.spin?120:39)||g.boss?.wind>0

  g.advance(retreat?Math.cos(a):0,retreat?Math.sin(a):0,360,10)
  if(g.boss&&!arrivals.has(g.wave)){
    // The wave change and first sighting are each sampled in 10-tick batches.
    const delay=g.time-g.waveBegan
    const expected=g.wave===1?5.5:2.5
    assert.ok(Math.abs(delay-expected)<.09,'wave '+g.wave+' hunter arrived at '+delay)
    arrivals.set(g.wave,delay)
  }
  if(g.wave!==last){
    assert.equal(g.wave,last+1);last=g.wave
  }
  assert.equal(!!g.nightmare,g.wave>=20)
 }
 assert.equal(dawns,1)
 assert.equal(last,21)
 assert.equal(arrivals.size,20)
 assert.equal(new Set(groups.flat()).size,7)
 console.log('Default hunter rotation',groups.map(g=>g.join(' ')))
 console.log('Nightmare crossed on wave 20 and held on wave 21 after',Math.round(g.time),'seconds')
 g.action(2);g.action(3);g.action(1,seed)
 assert.equal(g.wave,1)
 assert.equal(g.ejected+g.cases.length+g.piles.length+g.husks.length,0)
 assert.equal(g.nightmare,0)
}

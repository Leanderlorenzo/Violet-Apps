// Reproduce riding beyond the original spawn ring. Only the player's inputs
// and the game packet are used. No changes to the clock, AI, or damage rules.
import assert from 'node:assert/strict'
import {session} from '../web/game.js'
import {prepare} from '../web/figures.js'
await prepare()
const g=session()
function begin(mode,seed){
  if(g.mode==='pick')g.action(10)
  if(g.mode==='play')g.action(2)
  g.action(3);g.action(mode);g.action(1,seed)
  assert.equal(g.mode,'play')
}
function onScreen(x,y,w){
  return Math.abs(x-g.cam.x)<w/2 && y>g.cam.y-400 && y<g.cam.y+442
}
function run(dx,dy,w,seconds){
  let near=0,gap=0,dry=0,blind=0,blank=0,redirects=0
  let previous=new Map()
  for(let j=0;j<seconds*10;j++){
    const lastCam={...g.cam}
    g.advance(dx,dy,w,12)
    assert.equal(g.mode,'play')
    assert.ok(g.runners.length<=22)
    const actors=g.runners.filter(e=>!e.hidden&&!e.dead)
    const current=new Map()
    for(const m of actors){
      assert.ok(Number.isFinite(m.x+m.y))
      assert.ok(!current.has(m.id))
      current.set(m.id,{...m})
      const prev=previous.get(m.id)
      if(!prev||Math.hypot(prev.x-m.x,prev.y-m.y)>140){
        assert.ok(!onScreen(m.x,m.y,w),'entrance on screen')
        if(prev){
          assert.ok(Math.abs(prev.x-lastCam.x)>w/2||prev.y-lastCam.y < -400||prev.y-lastCam.y>442,'visible warp')
          assert.equal(prev.role,m.role)
          assert.equal(prev.hits,m.hits)
          redirects++
        }
      }
    }
    previous=current
    if(g.boss&&!g.boss.dead)actors.push(g.boss)
    if(actors.some(a=>Math.hypot(a.x-g.cam.x,a.y-g.cam.y)<196)){
      near++;gap=0
    }else gap++
    blind=actors.some(a=>onScreen(a.x,a.y,w))?0:blind+1
    dry=Math.max(dry,gap)
    blank=Math.max(blank,blind)
  }
  const stats={nearby:Math.round(10*near/seconds)+'%',longestGap:dry/10,emptyScreen:blank/10,redirects}
  console.log(dx,dy,w,stats)
  assert.ok(blank<40 && dry<65,'unopposed for too long')
  assert.ok(redirects>0)
}
for(const [mode,seed,x,y,width] of [[13,26,1,0,360],[13,81,0,1,360],[13,8,-.6,-.8,360],[14,6,1,0,360],[15,1,0,-1,360],[13,19,-1,.1,333],[13,1,1,1,594]]){
  begin(mode,seed)
  run(x,y,width,90)
  if(mode===13){
    assert.equal(g.wave,1)
    assert.equal(g.earned,0)
    assert.equal(g.issued,5)
  }
}
// Standing to fight still finishes the wave after a long chase. Verify the
// next group can keep up with a mounted rider too.
begin(13,26)
run(1,0,360,11)
for(let j=0;j<250&&g.mode==='play';j++)g.advance(0,0,360,12)
assert.equal(g.mode,'pick')
g.action(12)
assert.equal(g.wave,2)
assert.ok(g.player.pony)
run(1,0,360,70)
console.log('Pursuit, offscreen entry, wave clear and mounted travel passed.')

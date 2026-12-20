import fs from 'node:fs'
import assert from 'node:assert/strict'
const buf=fs.readFileSync('build/game.wasm')
const {instance:{exports:g}}=await WebAssembly.instantiate(buf)
for(const hz of [20,24,30,45,60,90,120]){
 g.size(1152,648);g.boot(0,0);g.restore(0,0,0)
 const advance=t=>{for(let f=0;f<Math.round(t*hz);f++)g.advance(1/hz)}
 const tap=(x,y)=>{g.contact(1,x,y);g.contact(3,x,y)}
 advance(1);tap(1083,385);advance(1.02);advance(.65);advance(1.15)
 console.log(hz,'Hz',g.status(4),'takedown',g.status(3),'health')
 assert.equal(g.status(4),1)

 assert.equal(g.status(3),3)
}

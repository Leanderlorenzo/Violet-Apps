import fs from 'node:fs'
import assert from 'node:assert/strict'
const html=fs.readFileSync(process.argv[2]||'dist/Night Shift Ink.html','utf8')
const encoded=html.match(/atob\("([A-Za-z0-9+=/]+)"\)/)[1]
const {instance:{exports:g}}=await WebAssembly.instantiate(Buffer.from(encoded,'base64'))
g.size(764,360)
g.boot(0,0)
g.contact(1,455,241)
g.contact(3,455,241)
g.advance(1/60)
assert.equal(g.status(6),1)
g.togglePause()
assert.equal(g.status(0),1)
g.togglePause()
assert.equal(g.status(0),0)
assert.equal(g.status(6),1,'Escape must preserve movement on the current floor')
const taps=new Map([
 [60,[1082.7,385.1]],
 [213,[361.0,290.1]],
 [289,[494.2,226.9]],
 [370,[337.0,201.7]],
 [459,[687.9,241.7]],
 [588,[372.0,164.7]],
 [699,[161.7,202.1]],
 [858,[693.0,138.4]],
 [925,[624.3,218.1]],
 [1145,[579.8,298.0]],
 [1245,[887.2,536.4]],
 [1336,[875.0,436.4]],
 [1404,[879.2,493.3]],
 [1468,[954.6,591.4]],
 [1745,[665.7,531.3]],
 [1783,[1035.3,547.9]],
 [2124,[617.2,417.1]],
 [2234,[408.0,201.1]],
 [2331,[256.7,517.2]],
 [2418,[293.2,543.7]],
 [2492,[470.8,609.9]],
 [2554,[176.5,393.1]],
 [2708,[142.7,263.7]],
 [2790,[181.8,187.8]],
 [2884,[828.0,200.2]],
 [2964,[824.2,186.3]],
 [3051,[643.0,173.0]],
 [3155,[372.0,59.7]],
 [3241,[600.5,173.9]],
 [3465,[376.3,267.6]],
 [3573,[334.1,554.2]],
 [3656,[905.2,529.0]],
 [3839,[468.6,319.7]],
 [3868,[857.8,198.2]],
 [3939,[873.1,289.9]],
 [4004,[870.4,604.8]],
 [4092,[941.8,538.7]],
 [4163,[1027.0,552.7]],
 [4236,[1085.4,614.9]],
 [4498,[639.4,433.9]],
 [4606,[512.4,568.5]],
 [4620,[393.8,636.8]],
 [4695,[409.3,455.9]],
 [4754,[244.1,475.5]],
 [4848,[287.0,491.8]],
 [4914,[385.8,375.4]],
 [4997,[256.3,243.1]],
 [5120,[250.6,282.8]],
 [5181,[238.6,309.2]],
 [5369,[63.1,249.0]],
 [5492,[517.9,124.4]],
 [5569,[785.5,423.7]],
 [5859,[618.7,202.5]],
 [5914,[631.6,257.8]],
 [5963,[393.7,130.3]],
 [6026,[888.0,218.1]]
])
g.size(1152,648)
g.boot(0,0)
assert.equal(g.status(12),2)
let tookHit=false
let rms=0,previous=0,start=performance.now()
for(let f=0;f<6351;f++){
 const tap=taps.get(f)
 if(tap){g.contact(1,...tap);g.contact(3,...tap)}
 g.advance(1/60)
 const remaining=g.status(1)===4 ? Number(g.status(4)<15) : Math.max(0,2-g.status(4)+g.status(7))
 assert.equal(g.status(12),remaining,'incorrect remaining count at frame '+f)
 assert.equal(g.status(13),Number(g.status(1)<4&&remaining===0))
 if(g.status(3)==2)tookHit=true
 if(process.argv.includes('--fast')||f%3) continue
 const ptr=g.pixels()
 const buffer=new Uint32Array(g.memory.buffer,ptr,1152*648)
 assert.equal(buffer[11001]>>>24,255)
 const samples=new Int16Array(g.memory.buffer,g.audio(2400,48000),2400)
 for(const v of samples)rms+=v*v
 if(g.status(1)!==previous){
  previous=g.status(1)
  console.log('Entered floor',previous+1,'on frame',f)
  assert.equal(g.status(7),[0,3,6,9,11][previous])
 }
}
assert.deepEqual([0,1,3,4,5].map(k=>g.status(k)),[4,4,2,15,4])
if(!process.argv.includes('--fast')) assert.ok(rms>0)
assert.equal(tookHit,true)
if(!process.argv.includes('--fast')) console.log('6351 simulation steps and 2117 ink frames. 15 takedowns and 4 alerts. Render + audio took',((performance.now()-start)/1000).toFixed(2),'seconds.')
g.contact(1,576,356)
assert.equal(g.status(1),0)
assert.deepEqual([4,7,12,13].map(k=>g.status(k)),[0,0,2,0])
g.contact(1,1118,37)
assert.equal(g.status(0),1)
g.contact(1,576,279)
assert.equal(g.status(0),0)
g.boot(4,1)
g.restore(5,3,16)
assert.deepEqual([1,2,7,8,9].map(k=>g.status(k)),[4,1,5,3,16])
console.log('Replay, pause, resume and checkpoint restoration passed.')

import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
const mod=new WebAssembly.Module(Buffer.from(readFileSync("dist/Arrakis.html","utf8").match(/atob\('([^']+)'\)/)[1],"base64"));
function init(){
 const g=new WebAssembly.Instance(mod).exports;
 g.size(170,210);g.boot(1,0);g.browserStep(0);g.browserStep(1);return g;
}
let g=init();
let s=g.status,k=g.browserStep;
assert.equal(s(0),1);
k(2);assert(s(2)<-.2);
k(4);assert(Math.abs(s(2))<.04);
k(5);assert(s(5)>.8);k(3);assert(s(5)>.9);k(5);assert(s(5)<.1&&s(6)>.5);
// A breach directly under the truck enters the multi-turn feeding shot.
if(s(27)){
 assert.equal(s(27),2);
 for(let i=0;i<5&&s(27);i++)k(7);
 assert.equal(s(27),0);
}
for(let i=0;i<6;i++){k(9);assert.equal(s(26),(i+1)%6)}
for(let i=0;i<3;i++){k(8);assert.equal(s(7),(i+1)%3)}
k(10);assert.equal(s(0),3);k(12);assert.equal(s(0),1);
k(10);k(11);assert(s(4)<10);
g=init();s=g.status;k=g.browserStep;
let shots=[0,0,0,0],last=0;
for(let i=0;i<500&&s(0)===1;i++){
 let prev=s(27);
 k(prev?7:6);
 let phase=s(28);
 if(s(27)&&s(0)===1){assert(phase>last);last=phase;shots[s(27)]++;}else last=0;
 if(i===5)assert(s(3)>0);
}
assert(shots[3]>=3&&s(11)>0);
console.log('Steering, dive, persistent depth, breach, sky, views, restart, feeding passed. Distance',Math.round(s(4)), 'eaten', s(3),'size',s(1),'shots',shots,'mode',s(0));
if(s(0)===4){k(1);assert(s(0)===1&&s(1)===20);console.log('Loss and new hunt passed.')}

// The first thumper now has a rider. Test the smaller worm sequence
// on its own approach so a different patrol route cannot skip the shot.
g=init();s=g.status;k=g.browserStep;
g.pauseGame();
const checkpoint=new DataView(g.memory.buffer,g.storage(),g.bytes());
const firstRival=g.bytes()-8-7*16;
checkpoint.setFloat32(firstRival,0,true);
checkpoint.setFloat32(firstRival+4,56,true);
checkpoint.setFloat32(firstRival+8,Math.PI,true);
checkpoint.setFloat32(firstRival+12,12,true);
g.boot(1,0);g.restore();k(1);
last=0;let phases=0;
for(let i=0;i<110&&s(0)===1&&phases<3;i++){
 k(s(27)?7:6);
 if(s(27)===1){assert(s(28)>last);last=s(28);phases++;}
}
assert(phases===3&&s(22)>0);

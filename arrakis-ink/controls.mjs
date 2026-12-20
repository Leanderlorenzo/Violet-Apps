import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
const html=readFileSync(process.argv[2]||'dist/Arrakis.html','utf8');
async function test(pointer,points,calm=false) {
 const beats=[];
 const hosted=html.includes("notify('thump'");
 const vibrate=pattern=>{ beats.push(pattern);return true; };
 let core,draw,events={},timer=0;
 const hook=(t,f)=>events[t]=f;
 const canvas={clientWidth:360,clientHeight:800,style:{},addEventListener:hook,
   setPointerCapture(){},getContext:()=>({putImageData(){}}),
   getBoundingClientRect:()=>({width:360,height:800,left:0,top:0})};
 const origin='https://studio.example';
 const parent={postMessage(data){
  if(data.type==='violet:arrakis-thump'){
   const {ms,heavy}=data;
   assert(Number.isInteger(ms)&&ms<=38&&ms>=8&&typeof heavy==='boolean');
   vibrate(heavy?[ms,204-ms,Math.round(ms*.73)]:ms);
  }
  if(data.type==='violet:arrakis-boot')events.message({origin,source:parent,data:{type:'violet:arrakis-load',value:null}});
 }};
 let page={parent,window:{},location:{origin,search:'?violet=1'},URLSearchParams,setTimeout,clearTimeout,
   document:{querySelector:()=>canvas,body:{classList:{add(){},remove(){}},append(){}},createElement:()=>({setAttribute(){},style:{}}),addEventListener:hook},
   removeEventListener(){},addEventListener:hook,requestAnimationFrame:f=>draw=f,ImageData:class{},atob,btoa,
   console:{error(e){throw e}},performance:{now:()=>timer},innerWidth:360,innerHeight:800,devicePixelRatio:1,
   matchMedia:q=>({matches:q==='(pointer:'+pointer+')'||calm&&q==='(prefers-reduced-motion:reduce)'}),navigator:{maxTouchPoints:points,vibrate},
   WebAssembly:{instantiate:async data=>{let wasm=await WebAssembly.instantiate(data);core=wasm.instance.exports;return wasm}}};
 await runInNewContext(html.split('<script>')[1].split('</script>')[0],page);
 const frame=(n=1)=>{for(let i=0;i<n;i++)draw(timer+=50)};
 const key=(code,down=true)=>{const type=down?'keydown':'keyup';events[type]({type,code,preventDefault(){}})};
 const ptr=(type,x,y,pointerType='touch')=>events['pointer'+type]({pointerType,type:'pointer'+type,clientX:x,clientY:y,pointerId:1});
 frame();
 let s=core.status;
 assert.equal(s(29),pointer==='fine'?0:1);
 if(pointer==='fine'){
  key('Space');key('Space',false);key('KeyW');key('KeyD');frame(6);
  assert(s(2)>.25&&s(17)>11&&s(29)===0);
  key('KeyD',false);key('KeyW',false);
  key('KeyA');key('KeyS');frame(11);assert(s(2)<0&&s(17)<10);
  key('KeyA',false);key('KeyS',false);
  key('Space');frame(16);assert(s(5)>.95);key('Space',false);frame(11);assert(s(6)>.8);
 }
 if(pointer==='fine')assert.equal(beats.length,0);
 if(pointer==='coarse'){
  ptr('down',180,600);ptr('up',180,600);frame(18);
  assert(s(0)===1&&s(34)===1&&s(35)===0&&s(37)<0);
  assert.equal(beats.length,calm?0:1);
  if(!calm){
   assert(typeof beats[0]==='number');
   assert(beats[0]>9&&beats[0]<=28);
   for(let i=0;i<416&&!beats.some(Array.isArray);i++)frame();
   const pair=beats.find(Array.isArray);
   assert(pair&&pair.length===3&&pair[0]+pair[1]===204&&pair[2]<pair[0]);
   assert(s(35)===1);
  }
  console.log(hosted?'Violet':'Standalone',calm?'Calm camera suppressed haptics':'Regular and heavy haptics',JSON.stringify(beats));
 }
 ptr('down',180,600);frame();assert(s(29)===1);
 const move=(x,y)=>ptr('move',180+x,600+y);
 move(3,1);assert(s(30)===0);
 move(6,0);assert.equal(s(30),0);
 move(10,0);assert(s(30)>.04&&s(30)<.09);
 move(25,0);assert(s(30)>.43&&s(30)<.5);
 move(-25,0);assert(s(30)<-.43&&s(30)>-.5);
 move(130,0);assert(Math.abs(s(30)-.76)<.0001);
 // The origin follows a long drag. Reverse without crossing the screen.
 move(97,0);assert(s(30)===0);
 move(64,0);assert(Math.abs(s(30)+.76)<.0001);
 ptr('up',244,600);ptr('down',180,600);
 move(31,24);assert(s(30)>.63&&!s(32));
 move(4,30);assert(s(32)===1&&s(30)===0);
 move(4,180);assert(s(30)===0&&s(32)===1);
 move(32,180);assert(s(30)>.7&&s(32)===1);
 move(-32,180);assert(s(30)<-.7&&s(32)===1);
 move(0,134);assert(s(32)===1&&s(30)===0);
 ptr('up',180,734);assert(s(32)===0&&s(30)===0);
 key('KeyD');assert.equal(s(29),0);key('KeyD',false);
 ptr('down',210,510);assert.equal(s(29),1);ptr('cancel',210,510);
 ptr('down',210,510,'mouse');assert.equal(s(29),0);
 console.log(pointer,points,'touch points passed');
}
await test('fine',0);await test('fine',10);await test('coarse',5);await test('coarse',5,true);

import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
const html=readFileSync(process.argv[2]||'dist/Arrakis.html','utf8');
async function test(pointer,points,length,calm=false) {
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
 const touch=pointer==='coarse';
 // Run a normal opening or restore a test checkpoint just before the lure.
 if(length!==0){
  core.key(16,1);core.key(16,0);core.advance(.15);
  const bytes=new Uint8Array(core.memory.buffer,core.storage(),core.bytes()).slice();
  const cp=new DataView(bytes.buffer);
  cp.setFloat32(4,length,true);
  cp.setFloat32(12,79,true);cp.setFloat32(20,79,true);
  // An existing first lure remains fixed when loading an older hunt.
  cp.setUint32(1324,1,true);cp.setFloat32(1328,.74,true);cp.setFloat32(1332,96,true);
  cp.setUint32(1348,17,true);
  core.boot(touch?1:0,0);
  new Uint8Array(core.memory.buffer,core.storage(),core.bytes()).set(bytes);
  core.restore();
 }
 if(touch){ptr('down',180,600);ptr('up',180,600);}
 else{key('Space');key('Space',false);key('KeyW');}
 if(length&&length<20){
  for(let i=0;i<275&&s(45)!==0;i++){frame();assert(s(45)<2);}
  assert.equal(s(45),0);assert(s(1)<20);
  if(touch){ptr('down',180,600);ptr('move',180,682);}else key('Space');
  frame(11);assert(s(5)>.8);
  console.log(hosted?'Violet':'Standalone',pointer,length,'m passed the thumper and dived freely');return;
 }
 let truckShot=false;
 let elapsed=0;
 for(;elapsed<620&&s(45)!==2;elapsed++){frame();truckShot ||= s(27)===2;}
 if(!length)assert(elapsed>=515&&elapsed<=570);
 if(!length)assert(truckShot);
 assert.equal(s(45),2);
 if(!length)assert(s(11)===1&&s(3)>=3&&s(1)>25);
 if(!touch)key('KeyW',false);
 for(let i=0;i<47&&s(45)===2;i++)frame();
 assert.equal(s(45),3);
 frame(7);
 const start=s(19);
 if(touch)ptr('down',180,592);else key('Space');
 let n=0;
 while(s(45)===3&&n<70){
   let left=Math.floor(n++/7)%2===1;
   if(touch)ptr('move',left?146:214,631);
   else{key('KeyA',left);key('KeyD',!left);}
   frame();
   assert(s(5)<.39);
 }
 assert.equal(s(45),4);
 const effort=s(19)-start;
 assert(effort<3);
 frame(24);assert(s(5)>.8);
 if(touch)ptr('up',154,636);
 else{key('KeyA',false);key('KeyD',false);key('Space',false);}
 frame(8);assert(s(6)>.3);
 frame(12);assert.equal(s(45),0);
 assert.equal(core.bytes(),1476);
 console.log(hosted?'Violet':'Standalone',pointer,'thumper, ride, shake-off and breach',effort.toFixed(2)+' seconds');
}
await test('fine',0,18);await test('coarse',5,19.999);
await test('fine',0,70);await test('coarse',5,20);await test('coarse',5,0);

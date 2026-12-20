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
 const canvas={clientWidth:162,clientHeight:352,style:{},addEventListener:hook,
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
 let blocks=0,maxDiff=0,top=0;
 class AudioContext{
  state='running';sampleRate=48000;destination={};
  get currentTime(){return timer/1000}
  createBuffer(n,len,rate){
   assert.equal(n,2);
   const data=[new Float32Array(len),new Float32Array(len)];
   return {getChannelData(i){return data[i]},data}
  }
  createBufferSource(){
   return {connect(){},start(){
    const [left,right]=this.buffer.data;
    for(let i=0;i<left.length;i++){
     maxDiff=Math.max(maxDiff,Math.abs(left[i]-right[i]));
     top=Math.max(top,Math.abs(left[i]),Math.abs(right[i]));
    }
    blocks++;
   }}
  }
 }
 let page={AudioContext,parent,window:{},location:{origin,search:'?violet=1'},URLSearchParams,setTimeout,clearTimeout,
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

 key("Space");key("Space",false);for(let n=0;n<3;n++){key("KeyT");key("KeyT",false)}frame(46);
 assert.equal(core.status(42),1);assert(core.status(44)>3);
 assert(blocks>12&&maxDiff>.005&&top<1);
 key("KeyM");key("KeyM",false);const was=blocks;frame(4);assert.equal(blocks,was);
 key("KeyM");key("KeyM",false);frame(47);assert(blocks>was&&core.status(44)>5);
 assert(top<1&&Number.isFinite(top));
 console.log('Web Audio passed',blocks,'stereo blocks, peak',top,'stereo delta',maxDiff,'mute + unmute OK');
}
await test('fine',0);

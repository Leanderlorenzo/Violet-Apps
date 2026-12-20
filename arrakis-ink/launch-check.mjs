// Run the real browser entry point, including its animation scheduling and
// dynamic resolution. Assigning either canvas dimension clears its bitmap.
import {strict as assert} from 'node:assert';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
const html=readFileSync(process.argv[2]||'dist/Arrakis.html','utf8');
const script=html.split('<script>')[1].split('</script>')[0];
async function play(touch,resume){
 let lastPaint=false,draws=0,callback,core,t=0,clock=0,load=40,cold=null,drops=[];
 let w=300,h=150,span=[],f=0,counts=[],scene=[],ready=0;
 const events={};
 const on=(type,fn)=>events[type]=fn;
 const canvas={clientWidth:360,clientHeight:800,style:{},
  get width(){return w},set width(n){lastPaint=false;w=n},
  get height(){return h},set height(n){lastPaint=false;h=n},
  addEventListener:on,setPointerCapture(){},getBoundingClientRect(){return {left:0,top:0,width:this.clientWidth,height:this.clientHeight}},
  getContext(){return {putImageData(buf){
   assert.equal(buf.data.length,w*h*4);
   if(core.status(0)===1&&span.length<4){
    let lo=255,hi=0;
    for(let k=0;k<buf.data.length;k+=4*41){lo=Math.min(lo,buf.data[k]);hi=Math.max(hi,buf.data[k]);}
    span.push(hi-lo);
   }
   lastPaint=true;clock+=load;draws++;counts.push(w);scene.push(core.status(55));
  }}}
 };
 const origin='https://studio.example';
 const parent={postMessage(msg){
  if(msg.type==='violet:arrakis-boot')events.message({origin,source:parent,data:{type:'violet:arrakis-load',value:null}});
  if(msg.type==='violet:arrakis-ready'){ready++;assert(lastPaint);}
 }};
 const page={parent,window:{},URLSearchParams,location:{origin,search:'?violet=1'},setTimeout,clearTimeout,
  document:{querySelector:()=>canvas,addEventListener:on,body:{classList:{add(){},remove(){}},append(){}},createElement:()=>({setAttribute(){},style:{}})},
  localStorage:{getItem(){},setItem(){}},navigator:{maxTouchPoints:touch?5:0},
  WebAssembly:{instantiate:async data=>{let app=await WebAssembly.instantiate(data);core=app.instance.exports;return app}},
  innerWidth:360,innerHeight:800,devicePixelRatio:2,
  matchMedia:q=>({matches:q===(touch?'(pointer:coarse)':'(pointer:fine)')}),
  addEventListener:on,removeEventListener(){},ImageData:class{constructor(p){this.data=p}},atob,btoa,
  performance:{now:()=>clock},requestAnimationFrame(fn){callback=fn},console:{error(e){throw e}}
 };
 await runInNewContext(script,page);
 function check(stage){if(!lastPaint)drops.push(stage)}
 function frame(){callback(t+=33.33);check('frame '+f++);}
 if(resume){
  core.key(16,1);core.key(16,0);core.advance(.15);
  core.boot(touch|0,0);core.restore();
 }
 frame();assert.equal(core.status(0),0);
 if(touch){
  const p={pointerType:'touch',pointerId:1,clientX:160,clientY:610};
  events.pointerdown({...p,type:'pointerdown'});events.pointerup({...p,type:'pointerup'});
 }else{
  for(let type of ['keydown','keyup'])events[type]({type,code:'Space',preventDefault(){}});
 }
 assert.equal(core.status(0),1);
 for(let j=0;j<23;j++)frame();
 events.resize();check('unchanged resize');frame();
 canvas.clientWidth=390;canvas.clientHeight=780;events.resize();check('rotating');frame();
 const tested=counts.slice(1);
 console.log(touch?'touch':'keys',resume?'continue':'new', 'early contrast',span,'cleared after paint',drops,'resolutions',[...new Set(tested)]);
 assert(draws>24);
 if(touch){
  // A busy device can vary the 3D resolution without ever degrading the HUD.
  assert(tested[0]===720&&tested.slice(0,23).every(x=>x===720));
  assert(scene[11]<scene[1]&&scene[21]<scene[11]);
  for(let j=0;j<35;j++)frame();
  assert(scene.at(-1)>=380&&w===780&&h===1560);
  const low=scene.at(-1);load=8;
  for(let j=0;j<71;j++)frame();
  assert(scene.at(-1)>low&&w===780&&h===1560);
 }else assert(tested[10]<tested[0]&&tested[20]<tested[10]);
 if(script.includes("notify('ready')"))assert.equal(ready,1);
 return drops.length===0&&span[0]>85;
}
const first=await play(false,false),continued=await play(true,true);
assert(first&&continued,'A blank frame or near-solid flash reached the screen');

// Run the production entry point with a controllable presentation clock.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
const html=readFileSync(process.argv[2]||'dist/Sunslip.html','utf8');
const script=html.split('<script>')[1].split('</script>')[0];
async function test(touch,host){
 let value,record;
 for(const second of [false,true]){
  const el={},buttons=[],parentEvents=[],imgs=[];
  let g,draw,clock=0,ms=0,first=0;
  const on=(name,f)=>el[name]=f;
  const cvs={clientWidth:360,clientHeight:800,style:{},addEventListener:on,
   setPointerCapture(){},getContext:()=>({putImageData(buf){
    assert.equal(buf.data.length,cvs.width*cvs.height*4);
    if(g.status(0)!==2)return;
    if(!first)first=g.status(3);
    if(imgs.length%17===0){
     let mn=255,mx=0;
     for(let k=0;k<buf.data.length;k+=477*4){mn=Math.min(mn,buf.data[k]);mx=Math.max(mx,buf.data[k])}
     assert(mx-mn>61);
    }
    imgs.push(ms)
   }}),getBoundingClientRect(){return {width:this.clientWidth,height:this.clientHeight,top:0,left:0}}};
  let origin='https://violet.example';
  const parent={postMessage(obj){
   if(obj.type==='violet:sunslip-boot')el.message({source:parent,origin,data:{type:'violet:sunslip-load',data:value}});
   if(obj.type==='violet:sunslip-save')value=obj.data;
   parentEvents.push(obj.type);
  }};
  const env={window:{},parent,location:{search:host?'?violet=1':'',origin},URLSearchParams,
   setTimeout,clearTimeout,navigator:{maxTouchPoints:touch?5:0},atob,btoa,console:{error:e=>{throw e}},
   document:{querySelector:()=>cvs,createElement:()=>({style:{},setAttribute(k,v){this[k]=v}}),
    body:{append:b=>buttons.push(b),classList:{toggle(){}}},addEventListener:on},
   matchMedia:s=>({matches:s===(touch?'(pointer:coarse)':'(pointer:fine)')}),
   localStorage:{getItem(){return value},setItem(k,v){value=v}},
   WebAssembly:{instantiate:async code=>{let app=await WebAssembly.instantiate(code);g=app.instance.exports;return app}},
   devicePixelRatio:1,addEventListener:on,removeEventListener(){},ImageData:class{constructor(d){this.data=d}},
   requestAnimationFrame(cb){draw=cb},performance:{now:()=>clock}};
  await runInNewContext(script,env);
  function frames(n=1){for(let j=0;j<n;j++)draw(ms+=93)}
  const show=()=>buttons.filter(b=>!b.hidden).map(b=>b['aria-label']);
  function tap(label){
   const b=buttons.find(b=>!b.hidden&&b['aria-label']===label);assert(b,label+': '+show().join());
   b.onpointerdown({pointerType:touch?'touch':'mouse'});b.onpointerup();b.onclick();frames()
  }
  function key(code,on){let k=on?'keydown':'keyup';el[k]({type:k,code,preventDefault(){}})}
  const point=(type,x,y)=>el[type]({pointerId:13,pointerType:'touch',type,clientX:x,clientY:y});
  frames();
  assert.equal(g.status(0),0);assert.equal(g.status(12),second?record:0);
  if(host)assert(parentEvents.includes('violet:sunslip-ready'));
  if(second){assert.equal(g.status(1),1);break}
  if(touch){
   const start=buttons.find(b=>!b.hidden&&b['aria-label']==='Start flight');
   start.onpointerdown({type:'pointerdown',pointerId:13,pointerType:'touch',clientX:180,clientY:233,preventDefault(){}});
   frames();assert.equal(g.status(25),5);
   point('pointermove',210,236);frames(5);assert(g.status(8)>.02);
   el.resize();frames();point('pointermove',148,235);frames(4);assert(g.status(8)<-.04);
   point('pointercancel',148,235);assert.equal(g.status(16),0);frames(11);
  }else{
   key('Space',true);key('Space',false);frames();assert.equal(g.status(25),5);frames(21);
  }
  assert(g.status(0)===2&&g.status(3)>100);
  if(touch){point('pointerdown',168,590);point('pointermove',216,514);}
  else{key('KeyD',true);key('Space',true)}
  frames(5);
  assert(g.status(2)>5&&g.status(8)>.3&&g.status(9)>.92);
  if(touch)point('pointerup',216,514);else{key('KeyD',false);key('Space',false)}
  tap('Pause');const dist=g.status(3);
  tap('Sound on');frames(5);assert.equal(g.status(3),dist);assert(g.status(1));
  tap('Resume');frames(4);assert(g.status(3)>dist);
  [cvs.clientWidth,cvs.clientHeight]=[381,836];el.resize();frames();
  el.blur();frames();assert.equal(g.status(0),5);tap('Restart');assert.equal(g.status(0),1);
  frames(31);
  for(let i=0;i<1000&&g.status(0)!==4;i++){
   assert(g.status(25)>=1&&g.status(25)<=5);
   if(i%17===0)key('Space',true);
   if(i%17===12)key('Space',false);
   frames()
  }
  record=g.status(12);assert(g.status(0)===4&&record>500&&record<2e5);
  assert(g.status(5)>900);assert(value&&atob(value).length===12);
  tap('Fly again');assert.equal(g.status(0),1);tap('Pause');tap('Title');
  if(host){tap('Home');assert(parentEvents.includes('violet:sunslip-exit'))}
  console.log(host?'Violet':'Standalone',touch?'touch':'keyboard',imgs.length,'flight frames, crash, restart, pause and best',record);
 }
}
await test(true,true);await test(false,false);

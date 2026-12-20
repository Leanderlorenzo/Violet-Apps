import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {runInNewContext} from 'node:vm';
const html=readFileSync(process.argv[2]||'dist/Arrakis.html','utf8');
const script=html.split('<script>')[1].split('</script>')[0];
const hosted=script.includes("notify('ready')");
assert(!html.includes('switch views')&&!script.includes('artSwitch'));
async function test(mobile){
 let save=null;
 for(const reload of [false,true]){
  const events={},dom=[],posted=[],origin='https://studio.example';
  const on=(k,f)=>events[k]=f;
  let g,next,t=0;
  const canvas={clientWidth:mobile?360:918,clientHeight:mobile?800:482,style:{},addEventListener:on,
   getContext:()=>({putImageData(){}}),getBoundingClientRect(){return {width:this.clientWidth,height:this.clientHeight,left:0,top:31}}};
  const parent={postMessage(msg){
   posted.push(msg.type);
   if(msg.type==='violet:arrakis-save')save=msg.value;
   if(msg.type==='violet:arrakis-boot')events.message({origin,source:parent,data:{type:'violet:arrakis-load',value:save}});
  }};
  const context={parent,window:{},URLSearchParams,location:{origin,search:'?violet=1'},setTimeout,clearTimeout,
   document:{querySelector:()=>canvas,addEventListener:on,body:{classList:{add(){},remove(){}},append(b){dom.push(b)}},
    createElement:tag=>({tagName:tag.toUpperCase(),style:{},setAttribute(k,v){this[k]=v}})},
   localStorage:{getItem(){return save},setItem(k,v){save=v}},navigator:{maxTouchPoints:mobile?5:0},
   WebAssembly:{instantiate:async bytes=>{const app=await WebAssembly.instantiate(bytes);g=app.instance.exports;return app}},
   innerWidth:canvas.clientWidth,innerHeight:canvas.clientHeight,devicePixelRatio:1,
   matchMedia:q=>({matches:q===(mobile?'(pointer:coarse)':'(pointer:fine)')}),
   addEventListener:on,removeEventListener(){},ImageData:class{},atob,btoa,
   performance:{now:()=>t},requestAnimationFrame(fn){next=fn},console:{error(e){throw e}}
  };
  await runInNewContext(script,context);
  const frames=(n=1)=>{for(let i=0;i<n;i++)next(t+=112)};
  const buttons=()=>dom.filter(b=>!b.hidden&&b['aria-label']!=='Return to Violet Home');
  const names=()=>buttons().map(b=>b['aria-label']);
  function check(...list){
   assert.deepEqual(names(),list);
   const boxes=[];
   for(const {style:s} of buttons()){
    let x=parseFloat(s.left),y=parseFloat(s.top)-31,w=parseFloat(s.width),h=parseFloat(s.height);
    assert(w>28&&h>=28&&x>=-.1&&y>=-.1&&x+w<=canvas.clientWidth+.1&&y+h<=canvas.clientHeight+.1);
    for(let a of boxes)assert(x>=a.x+a.w||a.x>=x+w||y>=a.y+a.h||a.y>=y+h,'overlapping buttons');
    boxes.push({x,y,w,h});
   }
  }
  function hit(name){
   const b=buttons().find(b=>b['aria-label']===name);
   assert(b,name+' missing from '+names());b.onfocus();b.onpointerdown({pointerType:mobile?'touch':'mouse'});b.onpointerup();b.onclick();frames();
  }
  function key(code){
   for(const type of ['keydown','keyup'])events[type]({type,code,preventDefault(){}});
   frames();
  }
  frames();
  if(reload){
   check('Begin');hit('Begin');check('Pause');assert(g.status(4)>4);assert.equal(g.status(8),1);
   hit('Pause');hit('New hunt');hit('Start over');check('Pause');assert(g.status(4)<1);
   break;
  }
  check('Begin');hit('Begin');frames(9);check('Pause');hit('Pause');
  const root=()=>check('Resume','Controls','Settings','New hunt');
  const frozen=[1,4,15,16,19].map(g.status);
  root();hit('Controls');check('Back');hit('Back');root();
  hit('Settings');check('Sound on','Motion full','Sky Daylight','Back');
  hit('Sound on');hit('Motion full');hit('Sky Daylight');check('Sound off','Motion reduced','Sky Solar eclipse','Back');
  key('Escape');root();assert(!posted.includes('violet:arrakis-exit'));
  hit('New hunt');check('Start over','Cancel');hit('Cancel');root();
  assert.deepEqual([1,4,15,16,19].map(g.status),frozen);
  hit('Resume');check('Pause');assert.equal(g.status(5),0);assert(g.status(4)>frozen[1]);
  key('Escape');root();key('Escape');check('Pause');events.blur();frames();root();assert(save);
 }
 console.log(hosted?'Studio':'Standalone',mobile?'touch':'desktop','begin, pause, controls, settings, cancel, resume, Escape, restore, restart passed');
}
await test(true);await test(false);

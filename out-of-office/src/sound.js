import {collision,grunt} from './foley.js'
let ctx,noise,out,limit,muted=false,listener=0
export function listen(x){listener=x}
export function openAudio(){
 if(!window.AudioContext)return
 if(ctx){if(ctx.state==='suspended')ctx.resume();return}
 ctx=new AudioContext()
 out=ctx.createGain();out.gain.value=.66
 limit=ctx.createDynamicsCompressor()
 limit.threshold.value=-13;limit.ratio.value=5;limit.attack.value=.001;limit.release.value=.12
 // A collision can start several desk, glass and hit sounds in the same
 // sample. Keep ordinary transients intact and soften only the peaks.
 const reserve=ctx.createGain(),peak=ctx.createWaveShaper()
 reserve.gain.value=.5
 peak.curve=Float32Array.from({length:4097},(_,i)=>{
  const x=i/1024-2,excess=Math.abs(x)-.594
  return excess<=0?x:Math.sign(x)*(.594+.256*Math.tanh(excess/.256))
 })
 out.connect(limit);limit.connect(reserve);reserve.connect(peak);peak.connect(ctx.destination)
 noise=ctx.createBuffer(1,ctx.sampleRate*.96,ctx.sampleRate)
 const d=noise.getChannelData(0)
 for(let i=0;i<d.length;i++)d[i]=Math.random()*2-1
}
export const isMuted=()=>muted
export function mute(){muted=!muted;if(out)out.gain.setTargetAtTime(muted?0:.66,ctx.currentTime,.023)}
let lastVocal=-1
export function voice(f,mode,strong=false){
 if(!ctx||muted||Math.abs(f.x-listener)>7)return
 const now=ctx.currentTime,effort=mode==='effort',ko=mode==='finish'
 if(!ko&&(now-lastVocal<.149||Math.random()>(effort?strong?.56:.24:strong?.685:.425)))return
 const tone=((f.tone??0)+1+Math.floor(Math.random()*3))%4
 f.tone=tone;lastVocal=now
 grunt(ctx,out,f.rig.highVoice,mode,f.x-listener,effort?.183:ko?.354:.267,(1.037/f.rig.size)*(.962+.012*f.seed),tone)
}
export function sound(name,x=0,volume=1,contact=null){
 if(!ctx||muted||Math.abs(x-listener)>7)return
 let p=ctx.createStereoPanner()
 p.pan.value=Math.max(-.84,Math.min(.84,(x-listener)*.16))
 p.connect(out)
 const detune=.94+Math.random()*.12
 function layer(n,f,end,gain,duration,delay=0,rise=.001,q=.94){
  const t=ctx.currentTime+delay
  const g=ctx.createGain()
  g.gain.setValueAtTime(.00001,t)
  g.gain.exponentialRampToValueAtTime(Math.max(.0001,volume*gain),t+rise)
  g.gain.exponentialRampToValueAtTime(.00001,t+duration)
  g.connect(p)
  let v,fr
  if(n===0){
   v=ctx.createBufferSource();v.buffer=noise
   let filter=ctx.createBiquadFilter()
   filter.type='bandpass';filter.Q.value=q;v.connect(filter);filter.connect(g)
   fr=filter.frequency
  }else{
   v=ctx.createOscillator();v.type=n===2?'triangle':'sine';v.connect(g)
   fr=v.frequency
  }
  fr.setValueAtTime(f*detune,t)
  fr.exponentialRampToValueAtTime(end*detune,t+duration)
  if(n===0)v.start(t,Math.random()*Math.max(0,noise.duration-duration-.01))
  else v.start(t)
  v.stop(t+duration+.01)
 }
 switch(name){
  case 'contact':collision(layer,contact.move,contact.strong,contact.ko,contact.room);break
  case 'cloth':
   layer(0,1378,417,.214,.158,0,.017,.73);layer(0,3855,1700,.113,.127,.034,.024);break
  case 'scrape':
   layer(0,1774,583,.231,.188,0,.02);layer(0,439,162,.34,.176);break
  case 'casters':
   layer(0,841,113,.464,.181);layer(2,223,64,.407,.173)
   for(let i=0;i<4;i++)layer(0,2527,643,.39,.074,i*.046)
   break
  case 'ring':
   for(let i=0;i<2;i++){layer(1,793,792,.157,.173,.148*i);layer(1,1047,1044,.103,.138,.148*i)}
   break
  case 'ceramic':
   for(const [i,n] of [1025,1721,2701,3438].entries())layer(1,n,n*.959,.125,.339,i*.022)
   layer(0,3708,1461,.427,.215);break
  case 'keys':
   for(let k=0;k<7;k++)layer(0,1837+k*281,1481,.233,.054,k*.024);break
  case 'pickup':layer(0,426,2141,.33,.103);layer(2,474,602,.19,.101);break
  case 'coffee':
   for(let k=0;k<8;k++)layer(1,206+k*79,581+k*151,.139,.117,k*.021)
   layer(0,2814,737,.274,.343,.017,.057);break
  case 'chime':layer(1,784,784,.246,.88);layer(1,1176,1176,.088,.718);layer(1,587,587,.191,.694,.211);break
  case 'motor':layer(1,58,99,.187,1.98,0,.22);layer(0,97,331,.221,1.9,0,.47);break
  case 'slideDoor':layer(0,412,1032,.26,.461,0,.126);layer(2,97,51,.128,.212,.316);break
  case 'spin':
   layer(0,330,2811,.38,.24,0,.078)
   layer(0,1917,192,.383,.23,.13,.067)
   break
  case 'throw':
   layer(0,332,1496,.54,.227,0,.08)
   layer(0,1489,214,.453,.209,.124,.049)
   layer(2,116,41,.18,.197,.109)
   break
  case 'grab':layer(0,1343,360,.63,.156);layer(2,168,78,.249,.178);break
  case 'miss':layer(0,1040+Math.random()*826,276,.312,.158,0,.039);layer(0,3177,807,.14,.117,.015,.023);break
  case 'foot':layer(0,1040,198,.178,.105);layer(1,133,55,.1,.09);break
  case 'chain2':case 'chain3':case 'chain4':case 'chain5':case 'chain6':{
   const level=+name.at(-1),base=[0,0,370,440,554,659,740][level]
   if(level>=4)layer(1,152+level*6,48,.26,.14,.011)
   layer(2,base,base*.574,.182,.096,.013)
   layer(0,5703,1262,.438,.094,.009,.002,2.14)
   break
  }
  case 'kick':
   layer(0,4132,462,.86,.104)
   layer(1,172,39,.692,.219)
   layer(0,472,191,.913,.196,.009)
   layer(2,94,54,.342,.233)
   break
  case 'smack':case 'heavy':{
   let low=name==='heavy'
   layer(0,2841,384,.88,.105)
   layer(0,604,184,.95,low?.253:.164,.006)
   layer(2,199,46,.56,low?.256:.16)
   layer(1,99,36,low?.92:.51,low?.35:.184,.009)
   if(low){layer(0,681,130,.48,.257,.055);layer(0,3891,1718,.292,.139,.031);layer(1,59,34,.416,.42,.052)}
   break
  }
  case 'guard':layer(0,4811,1189,.57,.098);layer(2,281,82,.44,.16);break
  case 'parry':layer(0,7802,1134,.7,.12);layer(1,723,450,.21,.222);layer(2,324,83,.51,.116);break
  case 'monitor':case 'brewer':case 'board':case 'cooler':case 'fridge':case 'rack':case 'cart':case 'pot':case 'sofa':case 'copier':case 'panel':case 'desk':case 'cabinet':case 'chair':
   layer(1,126,36,.57,.31)
   layer(0,923,170,.71,.395)
   for(let j=0;j<7;j++)layer(0,2100+Math.random()*3500,498,.32,.13,j*.026)
   break
  case 'glass':
   layer(0,4856,932,.53,.404)
   for(let j=0;j<6;j++)layer(1,2131+j*479,1824+j*503,.071,.209,j*.051,.006)
   for(let j=0;j<7;j++)layer(0,2110+Math.random()*5690,1471,.49,.145,j*.017,.001,4);break
  case 'wood':case 'clack':
   layer(0,1776,446,.43,.103)
   layer(2,207,86,.36,.147)
   layer(0,834,242,.344,.20,.027)
   break
  case 'land':layer(0,628,177,.86,.273);layer(1,132,35,.54,.226);layer(0,1283,326,.24,.212,.081);break
 }
}

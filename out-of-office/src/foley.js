// Procedural vocal efforts. A short, irregular glottal pulse train
// and aspiration pass through moving vowel resonances. Different sizes
// and registers are held consistent for each coworker.
const syllables=new Map()
const range=(a,b)=>a+(b-a)*Math.random()
function vocal(ctx,high,mode,tone){
 const key=[high,mode,tone].join('-')
 if(syllables.has(key))return syllables.get(key)
 const hit=mode!=='effort',ko=mode==='finish'
 const sr=ctx.sampleRate,seconds=(ko?.306:hit?.177:.112)*[.97,1.16,.86,1.04][tone]
 const b=ctx.createBuffer(1,Math.ceil(sr*seconds),sr),out=b.getChannelData(0)
 const freq=(high?194:111)*[1,.951,1.12,.899][tone]
 const vowel=[[562,1143,2422],[686,1279,2581],[456,938,2076],[558,1424,2388]][tone]
 const bands=vowel.map((f,i)=>({x:0,y:0,c:0,f:f*(high?1.123:1),r:Math.exp(-Math.PI*[123,162,231][i]/sr)}))
 let phase=0,noise=0,flutter=0,peak=0,prev=0
 for(let i=0;i<out.length;i++){
  const t=i/sr,u=t/seconds
  const voiced=Math.max(0,Math.min(1,(u-.023)*11,(.897-u)*4))
  const air=Math.random()*2-1
  noise=.62*noise+.38*air
  flutter=flutter*.966+air*.034
  const intonation=hit?1.41-.674*u+.178*Math.sin(6.03*u):1.09+.343*Math.sin(4.9*u)
  phase+=freq*(intonation+flutter*.189+.017*Math.sin(t*193))/sr
  phase-=Math.floor(phase)
  const p=phase/(.581+flutter*.068)
  const pulse=p<1?Math.sin(6.283*p)*Math.sqrt(p):0
  const source=voiced*pulse*(.71+flutter)+noise*((hit?.19:.46)+.41*(1-voiced))
  let sum=0
  for(let j=0;j<3;j++){
   let f=bands[j]
   if(!(i%24))f.c=2*f.r*Math.cos(Math.PI*2*f.f*(1.063-(j?.092:.246)*u)/sr)
   const wave=(1-f.r)*source+f.c*f.x-f.r*f.r*f.y
   f.y=f.x;f.x=wave
   sum+=wave*[1,.772,.33][j]
  }
  const env=Math.min(1,u*18)*Math.pow(1-u,hit?1.19:1.41)
  out[i]=Math.tanh((sum-prev*.67)*1.61)*env
  prev=sum;peak=Math.max(peak,Math.abs(out[i]))
 }
 for(let i=0;i<out.length;i++)out[i]/=Math.max(.01,peak)
 syllables.set(key,b)
 return b
}
export function grunt(ctx,output,high,mode,x,gain,register,tone){
 const src=ctx.createBufferSource(),level=ctx.createGain(),pan=ctx.createStereoPanner()
 src.buffer=vocal(ctx,high,mode,tone)
 src.playbackRate.value=register*range(.951,1.047)
 level.gain.value=gain
 pan.pan.value=Math.max(-.83,Math.min(.83,x*.168))
 src.connect(level);level.connect(pan);pan.connect(output)
 src.start(ctx.currentTime+(mode==='effort'?0:range(.014,.036)))
}
// A short skin transient, a softer body resonance, a clothing snap,
// and two quiet reflections. The variant, pitch, room and voice are
// independent of the combat random stream.
let last=-1
export function collision(layer,id,large,finish,room){
 const variant=(last+1+Math.floor(range(0,4)))%5;last=variant
 const profile={
  checkHook:[2840,188,1.13,.94],shovel:[1172,136,.89,1.24],overcut:[2186,143,1.24,1.16],
  jab:[3250,209,.98,.81],cross:[2484,171,1.08,.97],hook:[1831,148,1.27,1.07],
  upper:[3062,131,1.32,1.28],backhand:[3752,162,1.03,1.02],wheel:[3530,116,1.12,1.26],
  boot:[1588,134,.88,1.26],snap:[2691,172,1.023,1.05],drive:[1282,128,.82,1.29],
  heel:[2394,109,1.14,1.38],knee:[961,114,.86,1.39],body:[1033,134,.84,1.28],
  butt:[2325,183,1.35,1.24],slam:[765,98,1.2,1.64],toss:[618,114,1.04,1.5],
  shove:[1929,113,.98,1.43],clinch:[2288,146,1.12,1.23],prop:[2389,146,1.073,1.12],
  elbow:[1963,157,.98,1.13],chop:[3610,197,1.22,1.08],round:[1822,116,1.04,1.21],
  spin:[1303,112,.99,1.22],lift:[2496,142,1.19,1.27],sweep:[838,119,.71,.99],
  hammer:[2321,125,1.11,1.13],rush:[916,102,.73,1.45],double:[2027,154,.81,1.06],
  axe:[1504,94,1.16,1.42],crush:[1122,109,1.09,1.4],air:[1971,126,1.22,1.29],
  clash:[968,183,.76,.84]
 }
 const [crack,body,slap,weight]=profile[id]||[large?2156:2749,large?129:179,1,large?1.21:.973]
 const k=[1.061,.892,1.146,.952,1][variant],d=range(.009,.018)
 const hit=finish?1.21:large?1.07:1
 layer(0,crack*k*1.81,crack*.53,.87*slap,range(.047,.078),0,.0006,.612)
 layer(0,850*k,179,.841*weight,range(.128,.209),.003,.0013,.71)
 layer(1,body*k,range(35,56),.656*hit*weight,range(.16,.242),.002,.0016)
 layer(0,crack*.89,349,.464*slap,.094,d,.003,1.56)
 layer(0,1166,402,.284,.191,d*2,.008,1.78)
 if(large||finish){
  layer(1,104,38,finish?.776:.398,finish?.372:.276,.011,.002)
  layer(0,413,120,.464,.273,.028,.009)
 }
 if(finish){
  layer(0,3182,753,.431,.188,.047,.001,1.33)
  layer(1,68,35,.463,.413,.08,.014)
 }
 if(id==='butt')layer(2,328,98,.213,.115,.007)
 if(id==='slam'||id==='toss')layer(0,172,84,.829,.309,.031,.003,1.6)
 const decay=room===7?.025:room===3||room===11?.095:.054
 layer(0,crack,384,.163,.149,decay,.006)
 layer(0,641,262,.105,.256,decay*1.783,.017)
}

// Offline foley, transient shaping and field reflections for the phone.
// The sprite keeps the original timing. Each cue is windowed to avoid bleeding
// into its neighbours at loop boundaries or on a rapid change of speed.
import {readFileSync,writeFileSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {renderBank} from './voices.mjs'
import {seed} from '../web/ink.js'
const {exp,sin,min,max,round,tanh}=Math
const hz=48000, tau=2*Math.PI, r=seed(395151)
const tape=readFileSync('mix.raw'), samples=new Int16Array(tape.buffer,tape.byteOffset,tape.byteLength/2)
const times={}
for(const line of readFileSync("sounds","utf8").trim().split("\n")){
 const [id,t,d]=line.split(" ")
 ;(times[id]??=[]).push([t/1000,d/1000])
}
for(const [name,list] of Object.entries(times)){
 for(const [start,duration] of list){
  const at=round(start*hz),n=round(hz*duration)
  const raw=Float32Array.from(samples.subarray(at,at+n),s=>s/32768)
  const a=raw.slice(), shot=name.startsWith('fire'),slot=+name.at(-1)
  function grit(after,amt,attack,decay,low,high){
   let f=0,b=0
   const hi=1-exp(-tau*high/hz),lo=1-exp(-tau*low/hz)
   for(let j=round(after*hz),i=j;i<n;i++){
    const t=(i-j)/hz
    f+=((r()*2-1)-f)*hi;b+=(f-b)*lo
    a[i]+=(f-b)*amt*(1-exp(-t/attack))*exp(-t/decay)
   }
  }
  function body(after,amp,f0,f1,length){
   let phase=0
   for(let j=round(after*hz),i=j;i<n;i++){
    const t=(i-j)/hz
    phase+=tau*(f1+(f0-f1)*exp(-t/(length*.32)))/hz
    a[i]+=amp*sin(phase)*exp(-t/length)*(1-exp(-t/.0018))
   }
  }
  if(shot){
   const weight=[1,.54,.74,1.08,.92,.73,.47,.54][slot]
   const f=[58,89,78,51,66,82,63,55][slot]*(.97+r()*.06)
   const rate=[.89,.97,.92,.94,.86,.97,.92,.95][slot]+.035*r()
   for(let i=0;i<n;i++){
    const j=i*rate,x=Math.floor(j)
    a[i]=(.74*raw[x]+.26*raw[x+1]||0)*(.69+.17*exp(-i/2800))
   }
   if(slot!==7){
    grit(0,.81*weight,.00055,.013,690,9400)
    grit(.005,.82*weight,.005,.054,112,1760)
    body(.002,.204*weight,f*3.2,f,.044+.027*weight)
    // A lighter secondary contact and small slap in the corn.
    grit(.037+r()*.021,.27*weight,.0006,.013,1670,6300)
    grit(.073,.31*weight,.025,.096,130,920)
   }else{
    grit(0,.51,.012,.17,120,1450)
    grit(.007,.16,.021,.09,820,4500)
   }
   let tail=0
   const far=round((.118+r()*.022)*hz)
   for(let i=far;i<n;i++){
    tail+=.094*(a[i-far]-tail)
    a[i]+=tail*.148
   }
  }else if(name==='skitter'||name==='trot'||name==='hoof'){
   const claw=name==='skitter',hoof=name==='hoof'
   a.fill(0)
   // Soil compression and loose husk movement. No pitched ticking loop.
   for(let j=0;j<(claw?3:1);j++){
    const t=j*(.054+.023*r()),u=(1-j*.24)*(hoof?1.36:claw?.89:.53)
    grit(t,1.06*u,.003,.033,50,423+r()*350)
    grit(t+.011,.38*u,.008,.041,360,2230)
    grit(t+.025,.062*u,.024,.047,2000,6700)
    if(hoof)body(t,.14,181,96,.044)
   }
  }else if(['hit','drop','wet','gulp'].includes(name)){
   for(let i=0;i<n;i++)a[i]*=name==='gulp'?.66:.79
   body(.001,.155,204,78+r()*17,.031)
   grit(.002,.63,.001,.023,120,2450)
   for(let j=0;j<8;j++)grit(.015+.087*r(),.16+r()*.16,.001,.003+r()*.009,620,3490)
  }
  for(let i=0;i<n;i++){
   const window=min(1,i/36,(n-1-i)/900)
   samples[at+i]=round(32766*.91*window*tanh(a[i]*1.19))
  }
 }
}
const bank=renderBank(samples,times)
writeFileSync('dusk.raw',bank.tape)
execFileSync('ffmpeg',['-v','error','-y','-f','s16le','-ar','48000','-ac','1','-i','dusk.raw','-ar','32000','-b:a','80k','-map_metadata','-1','mix.mp3'])
writeFileSync('../web/samples.js','export const times='+JSON.stringify(bank.times)+',mp3='+JSON.stringify(readFileSync('mix.mp3').toString('base64'))+'\n')

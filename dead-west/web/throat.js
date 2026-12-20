// A voice has two reeds, a turbulent air supply and three resonant cavities.
// Each take is baked once, and pitched a little differently at playback.
const {sin,cos,exp,PI,abs,max,min}=Math
const rate=22050,step=PI*2/rate
const profiles={
  scald:    [.59,245,.57,.27],
  flareCry: [1.17,112,.82,.68],
  snarl:    [.84,119,.58,.92],
  angry:    [.47,134,.27,1.2],
  howl:     [.94,133,.31,1.2],
  die:      [1.05,83,.35,.8],
  brushFire:[.54,0,.38,.21]
}
function formant(hz,band){
  const r=exp(-PI*band/rate),a=2*r*cos(hz*step),b=r*r
  let a1=0,a2=0
  return v=>{
    const y=v*(1-r)+a*a1-b*a2
    a2=a1;a1=y
    return y
  }
}
function record(ctx,name,take){
  const [time,base]=profiles[name],dur=time*(.92+.081*take)
  const buffer=ctx.createBuffer(1,Math.round(dur*rate),rate)
  const out=buffer.getChannelData(0),human=name==='scald',loud=name==='flareCry'
  const snarling=name==='snarl'
  const rough=name==='snarl'||name==='angry',fall=name==='die'
  const size=(human?1.42:rough?.8:1)*(.92+take*.07)
  const first=formant(size*502,105),next=formant(size*1190,184),air=formant(size*2280,330)
  let upper=0,f=0,b=0,breath=0,shiver=0,peak=.01,crack=0,old=0
  for(let i=0;i<out.length;i++){
    const t=i/rate,u=t/dur,r=Math.random()*2-1
    breath+=.073*(r-breath)
    shiver+=.005*(r-shiver)
    let sample
    if(!base){
      if(r>.998)crack=Math.random()**2
      crack*=.973
      sample=breath*.7+(r-old)*crack*.36+air(r)*.085
      old=r
    }else{
      const rasp=sin(2*PI*t*(rough?28:17)+take+sin(t*21)*1.6)
      const lilt=take===0?sin(11*u)*.08:take===1?sin(16*u+.45)*.19:sin(6*u)*.11
      const arc=fall?1.46-1.17*u:rough?1.32-.61*u+.18*sin(8*u):
        .73+(loud?1.9:1.18)*(1-exp(-u*19))*((1-u)**1.18)
      const d=base*step*(arc+lilt+shiver*.83+.037*rasp)
      f+=d;b+=d*(human?.997:.53+take*.043)+shiver*.035
      const valve=max(0,sin(f)+.26*sin(2*f)-.5)
      const reed=valve**2*(.91+.38*rasp)+sin(b)*.11
      const source=reed+(r-breath)*(.033+.08*u+valve*.162)
      const body=first(source),mouth=next(source),hiss=air(source)
      sample=Math.tanh(5*(body*(1.6-u)+mouth*(.58+u)+hiss*.48+
        (human?.014:.043)*sin(b+1.04*sin(f))+.12*breath))
      if(snarling){
        // A rasp under the full call, with a short high break of its own.
        const arch=(1-exp(-u*14))*(1-u)**1.4
        upper+=step*(289+1170*arch)*(1+shiver*.84+.07*rasp+.078*take)
        const rasping=sin(upper+.89*sin(f)+r*.29)
        sample=.81*sample+arch*(.55+rasp*.21)*Math.tanh(rasping*(1.09+.64*sin(b))+.27*r)
      }
      sample*=.85+.09*rasp+.08*sin(t*(take+6)*4)
    }
    const v=sample*min(1,t*49)*((1-u)**(base?.72:.43))*min(1,(dur-t)*21)
    out[i]=v;peak=max(peak,abs(v))
  }
  for(let i=0;i<out.length;i++)out[i]/=peak
  return buffer
}
export function throat(ctx,bus,room,playing){
  const library=new Map(),last={},takes={}
  return (name,volume,pan,pitch,kind)=>{
    if(!profiles[name])return
    const now=ctx.currentTime,[,,level,gap]=profiles[name]
    if(now-(last[name]??-3)<gap)return
    if(name==='snarl'&&now-(last.flareCry??-3)<.91)return
    last[name]=now
    const take=takes[name]=((takes[name]??0)+1+Math.floor(Math.random()*2))%3
    const key=name+take
    if(!library.has(key))library.set(key,record(ctx,name,take))
    const source=ctx.createBufferSource(),v=ctx.createGain()
    source.buffer=library.get(key)
    source.playbackRate.value=pitch*(kind>=7?.78:kind?1.04+(kind-4)*.043:1)*(.935+.13*Math.random())
    v.gain.value=volume*level
    source.connect(v)
    if(ctx.createStereoPanner){
      const p=ctx.createStereoPanner();p.pan.value=pan;v.connect(p);p.connect(bus)
    }else v.connect(bus)
    v.connect(room)
    playing.add(source);source.onended=()=>playing.delete(source);source.start(now)
  }
}

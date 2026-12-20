// Render to the existing mono sprite offline. The phone still decodes one
// buffer, plays a single source for a call and applies the shared field return.
import {seed} from '../web/ink.js'
const {sin,cos,PI,exp,tanh,round,sqrt,min,max}=Math
const hz=48000,step=2*PI/hz
const samples=t=>round(t*hz)
const open=(t,a)=>(1-exp(-max(0,t)/a))

// Stable two-pole band with a moving centre. Input and output are signed.
function throat(width){
  const k=exp(-PI*width/hz)
  let a=0,b=0
  return (x,f)=>{
    const y=x+2*k*cos(step*f)*a-k*k*b
    const v=(1-k)*(y-b)
    b=a;a=y
    return v
  }
}
function band(lo,hi){
  const h=1-exp(-hi*step),l=1-exp(-lo*step)
  let a=0,b=0
  return x=>{a+=(x-a)*h;b+=(a-b)*l;return a-b}
}
function room(a,delay,g,vary){
  const out=a.slice()
  for(const [t,amp,hz] of [[.42,.23,2600],[1,1,2900],[1.17,.55,1480],[1.81,.46,1240],[2.76,.27,770],[4.17,.15,550]]){
    const after=samples(delay*t+vary()*.004),f=band(74,hz)
    for(let i=after;i<out.length;i++)out[i]+=f(a[i-after])*amp*g
  }
  return out
}
function dust(a,r,t,bottom,top,attack,decay,amp){
  const f=band(bottom,top),start=samples(t)
  for(let k=start;k<a.length;k++){
    const u=(k-start)/hz
    a[k]+=f(2*r()-1)*amp*open(u,attack)*exp(-u/decay)
  }
}
function tone(a,t,f,amp,tau,end=f){
  let ph=0
  for(let k=samples(t),j=k;k<a.length;k++){
    const u=(k-j)/hz
    ph+=step*(end+(f-end)*exp(-u/(tau*.28)))
    a[k]+=sin(ph)*amp*open(u,.00032)*exp(-u/tau)
  }
}
function brass(r){
  const a=new Float32Array(samples(.248))
  const scale=.9+.2*r()
  // Short rim strike, then the second edge tips down. Damped, inharmonic
  // partials die at different rates, leaving room for the next impact.
  for(const [at,level] of [[.002,1],[.017+.011*r(),.46]]){
    dust(a,r,at,800,8200,.0004,.005,.81*level)
    dust(a,r,at,170,1750,.0005,.023,.53*level)
    for(const [f,g,d] of [[1591,.16,.037],[2527,.161,.056],[3708,.098,.023],[6013,.05,.017]])
      tone(a,at,f*scale,g*level,d)
  }
  return a
}
// Short, separately voiced transients. Longer resonances and the rolling
// field returns taper off independently instead of filling every gap.
function report(r,raw,id){
  const a=new Float32Array(samples([.94,.33,.436,.84,.69,.54,.21,.265][id]))
  const shift=.957+.086*r()
  const grain=(at,low,high,length,gain,rise=.00029)=>dust(a,r,at,low,high,rise,length,gain)
  const ring=(at,f,g,d,end=f)=>tone(a,at,f*shift,g,d,end*shift)
  const layer=(lag,g,rate)=>{
    for(let i=samples(lag),j=0;i<a.length&&j<raw.length;i++,j+=rate*shift)a[i]+=raw[Math.floor(j)]*g
  }
  switch(id){
    case 0:
    case 5:{
      // Hollow low register, tearing midrange, and a ragged hillside echo.
      layer(.004,.51,.8)
      grain(0,1200,9600,.003,1.61)
      ring(.001,1750,.23,.007)
      grain(.004,590,11400,.013,2.67,.00011)
      grain(.005,101,2750,.059,2.87)
      grain(.009,39,530,.126,3.7,.002)
      ring(.004,362,.68,.038,103);ring(.012,141,.74,.087,51)
      for(let j=0;j<5;j++)grain(.011+j*.008+r()*.008,183,3600,.011,1.35-r()*.55)
      grain(.103,66,1300,.124,.92,.012)
      grain(.212,78,860,.195,.51,.026)
      break
    }
    case 1:
      // A short, rounded wooden knock with a late metal answer.
      layer(.001,.39,1.14)
      grain(0,390,8300,.007,1.83)
      grain(.001,124,1520,.03,3.05)
      ring(.001,331,.62,.024,122);ring(.003,195,.32,.026,93)
      grain(.042,700,6300,.0045,.97)
      ring(.042,1100,.105,.008,780)
      grain(.066,129,1100,.059,.59)
      break
    case 2:
      layer(.003,.49,1.04)
      grain(0,1500,11900,.011,1.59)
      grain(.003,355,4580,.024,2.1)
      ring(.002,455,.59,.022,156)
      grain(.034,82,910,.061,1.26)
      grain(.057,1170,4500,.011,.51)
      break
    case 3:
      // A single tearing onset opens into a broad low report. Stagger the
      // reflections on either side of the dry sound, well behind the attack.
      grain(0,1710,11200,.006,3.55,.00013)
      grain(.001,330,5200,.024,3.54)
      grain(.004,72,1220,.077,4.06)
      grain(.006,34,351,.158,4.8,.004)
      ring(.003,224,.64,.047,99);ring(.011,104,.72,.097,49)
      layer(.013,.31,.77)
      grain(.063,141,3110,.058,1.16,.009)
      grain(.128,66,1380,.138,1.21,.016)
      grain(.245,51,594,.166,.86,.027)
      break
    case 4:
      layer(.001,.5,.91)
      grain(0,720,7900,.021,2.24)
      grain(.004,117,1890,.058,2.47)
      ring(.004,242,.66,.054,78)
      grain(.078,520,4900,.017,.7);ring(.079,802,.1,.029,619)
      grain(.112,62,710,.145,1.06)
      break
    case 6:
      // The fast double impulse interleaves with the continuous rotor.
      for(const t of [0,.032+r()*.004]){
        grain(t,280,6730,.0095,1.65)
        grain(t+.002,91,1380,.022,2.34)
        ring(t+.002,164,.51,.019,62)
      }
      grain(.044,510,6400,.023,.48)
      break
    case 7:
      grain(0,97,980,.081,3.34,.016)
      grain(.018,671,4300,.055,.72,.009)
      grain(.065,87,1500,.051,1.18,.012)
  }
  const edge=throat([207,114,410,309,152,207,280,544][id])
  const colour=[572,402,2380,237,741,572,874,377][id]*shift
  for(let i=0;i<a.length;i++){
    const x=a[i]+edge(a[i],colour)*.87
    a[i]=tanh(x*(id===0?1.52:1.18))
  }
  return room(a,[.142,.053,.084,.157,.129,.078,.04,.044][id],id===0?.45:id===7?.16:.29,r)
}

// Compression, hide and a soft after-blow. Fixed, damped resonances
// avoid the rising whistle of the old spray, even on repeated impacts.
function impact(r,key){
  const heavy=key==='wet',fatal=key==='drop'
  const a=new Float32Array(samples(fatal?.32:heavy?.27:.206))
  const scale=(heavy?.72:fatal?.88:1)*(.94+r()*.12)
  const delay=.004+r()*.004
  // One short broadband crack and the weight of contact. No falling
  // whistle or delayed squelch on repeated hits.
  dust(a,r,0,770,5200,.00033,.0046,1.83)
  dust(a,r,.0006,186,1650,.0006,.011,3.94)
  dust(a,r,.0012,59,428,.001,.021,3.31)
  tone(a,.001,143*scale,.33,.014)
  tone(a,.002,87*scale,.21,.023)
  dust(a,r,delay,515,2700,.001,.01,.53)
  if(heavy) dust(a,r,.009,122,865,.002,.034,2.04)
  if(fatal) dust(a,r,.013,61,760,.002,.031,1.89)
  const chest=throat(248*scale)
  for(let i=0;i<a.length;i++){
    a[i]=tanh(1.32*(a[i]+chest(a[i],282*scale)*.48))
  }
  return room(a,.037,.072,r)
}

// One seamless second for each continuous sound. Acceleration and release
// are driven by actual fire events, independent of the browser frame rate.
function sustain(r,rotor){
  const a=new Float32Array(hz),low=band(55,509),air=band(340,rotor?3660:2130)
  const notes=throat(rotor?99:213)
  for(let i=0;i<hz;i++){
    const t=i*step,wind=2*r()-1
    const pulse=(.5+.5*cos(t*26+.2*sin(t*4)))**4
    const u=low(wind)*1.7+air(wind)*.36
    a[i]=rotor?u*(.56+1.85*pulse)+.108*sin(t*132+.54*sin(26*t))+.076*sin(t*262)+.05*sin(t*519)+notes(wind,1090)*.43:
      (u*1.7+.88*notes(wind,330+145*sin(t*3)))*(.85+.17*sin(t*9)+.12*cos(t*4))
  }
  return a
}


// Needle, Ossuary, Crookback, Bell, Hearse, Widow, Eclipse.
// Fundamental, throat cavities, secondary rasp, pulse separation and breath.
const voices=[
  [101,607,1680,3220,32,.57],[48,347,937,1890,13,.28],
  [63,461,1030,2320,20,.42],[78,514,1455,2730,9,.18],
  [39,302,731,1710,12,.36],[83,550,1320,2930,25,.54],[52,385,875,2020,7,.6]
]
function call(r,kind,mode,alt){
  const pain=mode==='angry',dying=mode==='die',far=mode==='warning'
  const duration=far?1.98:dying?1.69:pain?1.06:1.39
  const [hz0,v1,v2,v3,rattle,breath]=voices[kind]
  const a=new Float32Array(samples(duration))
  const noise=band(190,6100),air=band(75,1300),silt=band(61,2800)
  const f=throat(94),g=throat(132),h=throat(230),sub=throat(72),mouth=throat(327)
  const intake=far?.53:dying?.045:pain?.048:.085+r()*.086
  const shift=(alt?.922:1.043)*(.95+.1*r())*(far?.76:1)
  const life=duration-intake
  let p=0,q=0,trem=0,flap=0,jitter=0,drift=0
  const edge=throat(180),roof=throat(235),keel=throat(67)
  const peak=(t,m,s)=>exp(-(((t-m)/s)**2))
  // A second strained register. Its two folds drift apart under pressure
  // and catch again at the end of the breath.
  const scream=throat(214),palate=throat(338)
  const register=[896,728,1055,848,694,992,815][kind]*(alt?.94:1.05)
  let shriek=0,wail=0,highFold=0,lowFold=0
  for(let i=0;i<a.length;i++){
    const t=i/hz,u=(t-intake)/life,v=max(0,u)
    const hiss=noise(2*r()-1),wind=air(2*r()-1)
    jitter+=.019*(2*r()-1-jitter);drift+=.0017*(2*r()-1-drift)
    const gape=open(v,.046)*exp(-v*(dying?2.6:1.86))
    const shudder=.5+.5*sin(v*18+kind*.92+alt*3)
    const yelp=exp(-((v-(alt?.44:.337))**2)/.004)
    const bend=dying?1.35-v*.97:pain?1.07+gape*.48-v*.32:
      .86+gape*.58+.33*yelp+.2*shudder-.27*v
    // Distinct phrasing: four quick catches, a second low answer, a
    // strangled sob, a held overtone, one long rush, two cries, a broken choir.
    const a1=alt?.046:0
    let surge,contour,tear,rough
    switch(kind){
      case 0: surge=.32+.95*max(0,sin(42*v+1+7*v*v))**2;contour=1.04+v*.55;tear=345+290*shudder;rough=.43;break
      case 1: surge=.22+peak(v,.12,.08)+1.9*peak(v,.53+a1,.137);contour=.91+v*.37;tear=136+71*shudder;rough=.17;break
      case 2: surge=.49+.75*peak(v,.18,.085)+2*peak(v,.45-a1,.052);contour=.82+.55*yelp;tear=300+135*sin(11*v);rough=.27;break
      case 3: surge=.4+1.58*peak(v,.32,.235);contour=.94+v*.25;tear=297+92*gape+12*sin(43*t);rough=.57;break
      case 4: surge=.83+1.39*peak(v,.33+a1,.18);contour=.94-.26*v;tear=164-55*v;rough=.1;break
      case 5: surge=.31+peak(v,.1,.06)+2.35*peak(v,.41+a1,.124);contour=.83+.41*shudder;tear=382+174*sin(14*v+.54)+89*gape;rough=.53;break
      default: surge=.45+.79*peak(v,.18,.12)+2.44*peak(v,.59,.17);contour=.87+v*.28;tear=264+140*sin(8*v+.31);rough=.45
    }
    const pitch=hz0*shift*bend*contour*(1+.042*sin(37*t)+.31*jitter+.95*drift)
    p+=step*pitch;q+=step*pitch*(.492+.04*shudder+.056*jitter)
    flap+=step*rattle*(.73+.57*gape+drift*2.4+v*.24)
    trem+=step*(232+v3*.51)*(1+.31*gape+.23*drift)
    // Two non-synchronous folds chatter against a whistle and wind. The
    // mouth narrows as the call tails off instead of fading a fixed pitch.
    const gates=max(0,sin(p+.9*sin(q)))**6+.57*max(0,sin(q+.43*sin(p)))**4
    const rasp=(.52+.48*sin(flap+.45*sin(q*.19)))
    const throatAir=hiss*breath*(.55+.95*rasp)+wind*.72
    const source=(gates-.25)*(.42+rasp)+throatAir
    const jaw=.78+.39*gape+.13*shudder+drift*1.13
    const lo=f(source,v1*jaw),mid=g(source,v2*(1.18-.46*gape+drift))
    const high=h(source,v3*(.89+.16*shudder)),chest=sub(source,123+62*gape+kind*5)
    const raspAir=mouth(hiss,1270+1370*(1-shudder))
    const inhale=exp(-Math.abs(u)*12)*open(t,.015)
    const whistle=sin(trem+.71*sin(q))*max(0,rasp-.3)*breath*(.032+.19*yelp)
    const strain=tanh((lo*5.7+mid*3.1+high*1.75+chest*6.5+sin(q)*.125+whistle)*1.2)
    const envelope=open(v,pain?.004:.012)*exp(-v*(pain?3.3:2.95))*(.7+.23*shudder+.45*yelp)
    // A fraying upper register breaks away from the low voice. It gets
    // hoarse at the top, falls apart at release and drops away on a short hit.
    const rise=dying?1.45-v:pain?(1.49-.8*v+.086*sin(t*54)):far?.79:1
    shriek+=step*tear*rise*shift*(1+(pain?1.17:.44)*jitter+.054*sin(61*t)+drift)
    wail+=step*tear*rise*shift*(kind===6?1.51:.489)
    const split=max(0,sin(shriek+.41*sin(wail)+.8*jitter))**4
    const broken=(split-.18)*(1+.73*rasp)+hiss*.41
    const shrill=edge(broken,883+291*jaw)+.66*roof(broken,2192-513*shudder)+.55*keel(broken,480+132*gape)
    const cry=tanh(shrill*5+.19*sin(shriek+.8*sin(p))+.13*sin(wail))
    const body=silt(strain)*envelope*surge
    const highCry=cry*open(v,.041)*exp(-v*2.58)*surge*(pain?.81+rough:rough*.94)
      + (pain?shrill*open(v,.023)*peak(v,.33,.19)*1.48:0)
    const lunge=open(v,far?.18:pain?.029:.061)
    const splitAt=[.29,.42,.24,.51,.4,.31,.47][kind]+a1
    const catchBreath=peak(v,splitAt,.037)
    const tension=lunge*(1-.55*v-.33*catchBreath+.14*shudder+.08*yelp)
    const highHz=(306+register*tension)*(alt?.93:1)*(dying?1.12-.67*v:far?.83:1)
    highFold+=step*highHz*(1+.045*sin(49*t)+.47*jitter+1.18*drift)
    lowFold+=step*highHz*(.486+.035*sin(27*t+kind)+.13*jitter)
    const grit=sin(highFold+.68*sin(lowFold)+jitter*2.5)
    const folds=(max(0,grit)**3-.21+.19*sin(lowFold))*(.43+rasp)+.43*hiss
    const screamTone=scream(folds,1050+390*tension)+.7*palate(folds,2010+620*shudder)
    const splitVoice=tanh(screamTone*4.1+grit*.18+.17*raspAir)
    const pressure=open(v,.019)*exp(-v*(dying?3.8:2.1))*(1-.84*catchBreath)
    const screamLevel=pressure*(.56+.47*surge)*(far?.57:dying?.75:pain?.97:1.08)
    a[i]=body*.88+highCry*.81+splitVoice*screamLevel+(pain?(.33+.24*rasp)*hiss*envelope+peak(v,.44,.17)*(.6*wind+.58*raspAir)*rasp:0)+(.64*raspAir+.56*wind)*inhale+(.07+breath*.23)*hiss*envelope
  }
  if(dying||pain){
    dust(a,r,.001,81,2180,.0003,.042,.85)
    tone(a,.005,148,.19,.058,49)
  }
  return room(a,.075+.02*r(),far?.52:pain?.4:.23,r)
}

export function renderBank(input,times){
  const r=seed(270124),entries=[],schedule={}
  let offset=0
  function take(key,a,peak){
    const n=a.length
    let high=.001
    for(let j=0;j<n;j++)high=max(high,Math.abs(a[j]))
    // Peak and short-term level are both bounded, so bright voices don't
    // drown out the rest of the field on small phone speakers.
    if(peak){
      let energy=0
      for(let j=0;j<n;j++)energy+=a[j]*a[j]
      const db=({fire0:-18.9,fire1:-20.4,fire2:-20,fire3:-19.5,fire4:-19.8,fire5:-20.3,fire6:-18,fire7:-18,rotor:-15,roar:-14,hit:-22,wet:-21,drop:-20.5,case:-25.6,warning:-24,angry:-18.9,howl:-20.4,die:-20})[key]
      peak=min(peak,high*10**(db/20)/sqrt(energy/n))
    }
    const pcm=new Int16Array(n+1920)
    for(let i=0;i<n;i++){
      const gain=peak?peak/high*min(1,i/20,(n-1-i)/1800):1
      pcm[i]=round(max(-32766,min(32766,a[i]*32768*gain)))
    }
    ;(schedule[key]??=[]).push([offset/hz,n/hz])
    offset+=pcm.length;entries.push(Buffer.from(pcm.buffer))
  }
  for(const [key,list] of Object.entries(times)){
    for(const [t,d] of list){
      const a=Float32Array.from(input.subarray(samples(t),samples(t+d)),s=>s/32768)
      if(key.startsWith('fire'))take(key,report(r,key==='fire5'?Float32Array.from(
        input.subarray(samples(times.fire0[0][0]),samples(times.fire0[0][0]+times.fire0[0][1])),s=>s/32768):a,+key.at(-1)),.92)
      else if(['hit','drop','wet'].includes(key))take(key,impact(r,key),.89)
      else if(!['howl','warning','die','angry'].includes(key))take(key,a)
    }
  }
  for(let i=0;i<5;i++)take('case',brass(r),.64)
  for(const mode of ['howl','warning','angry','die']){
    for(let voice=0;voice<7;voice++){
      take(mode,call(r,voice,mode,0),mode==='warning'?.55:.71)
      if(mode==='howl'||mode==='angry')take(mode,call(r,voice,mode,1),.68)
    }
  }
  // The clump rustles first, then paper, the ember or the glass.
  for(const [key,f] of [['bundle',408],['ember',610],['bottle',1120]]){
    for(let j=0;j<2;j++){
      const a=new Float32Array(samples(.66))
      dust(a,r,.002,320,5800,.004,.05,.53)
      dust(a,r,.041,360,2100,.013,.082,.39)
      tone(a,.02,f*.5,.16,.083)
      if(key==='bottle'){
        tone(a,.058,f,.221,.107)
        tone(a,.06,f*2.66,.063,.012)
        tone(a,.14,318,.13,.058,589)
        tone(a,.223,261,.114,.053,435)
      }else if(key==='ember'){
        for(let q=0;q<16;q++)dust(a,r,.015+.21*r(),630,8800,.00047,.008,.3+r()*.44)
        dust(a,r,.071,133,6800,.041,.125,.14)
        tone(a,.057,99,.22,.081,190)
      }else{
        tone(a,.077,191,.32,.091,87)
        dust(a,r,.095,140,5500,.002,.046,.68)
        tone(a,.107,593,.08,.11)
      }
      take(key,a,.56)
    }
  }
  for(let i=0;i<3;i++){
    const whip=new Float32Array(samples(.33))
    dust(whip,r,.001,327,1900,.037,.064,.72)
    tone(whip,.003,130,.17,.054,296)
    const blast=new Float32Array(samples(1.28))
    dust(blast,r,.001,300,9700,.001,.021,2.48)
    dust(blast,r,.004,110,1990,.002,.115,2.92)
    tone(blast,.008,183,.89,.139,49)
    tone(blast,.028,123,.68,.108,62)
    dust(blast,r,.076,58,500,.068,.22,1.38)
    for(let j=0;j<21;j++)dust(blast,r,.081+.42*r(),630,6130,.001,.018,.18+r()*.33)
    for(let j=0;j<blast.length;j++)blast[j]=tanh(blast[j])
    take('lob',whip,.4)
    take('boom',room(blast,.117,.44,r),.94)
  }
  for(const key of ['rotor','roar'])take(key,sustain(r,key==='rotor'),.86)
  return {tape:Buffer.concat(entries),times:schedule}
}

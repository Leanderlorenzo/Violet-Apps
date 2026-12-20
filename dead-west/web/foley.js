// A separate close sound for each arcade shot. Use the wind buffer as a
// noise source so none of these short gestures needs another file or decoder.
export function foley(ctx,wind,out,room,playing){
  let count=0
  function voice(when,kind,lo,hi,level,decay,attack=.001,pan=0,wet=0){
    if(level<=0)return
    const noise=kind==='air',v=noise?ctx.createBufferSource():ctx.createOscillator()
    const envelope=ctx.createGain(),g=envelope.gain
    g.setValueAtTime(0,when)
    g.linearRampToValueAtTime(level,when+attack)
    g.exponentialRampToValueAtTime(.00005,when+attack+decay)
    if(noise){
      v.buffer=wind
      const bp=ctx.createBiquadFilter()
      bp.type='bandpass';bp.frequency.value=Math.sqrt(lo*hi);bp.Q.value=Math.sqrt(lo*hi)/(hi-lo)
      v.connect(bp);bp.connect(envelope)
      v.start(when,Math.random()*2)
    }else{
      v.type=kind;v.frequency.setValueAtTime(lo,when)
      v.frequency.exponentialRampToValueAtTime(hi,when+attack+decay*.56)
      v.connect(envelope);v.start(when)
    }
    if(wet){const send=ctx.createGain();send.gain.value=wet;envelope.connect(send);send.connect(room)}
    if(pan&&ctx.createStereoPanner){
      const p=ctx.createStereoPanner();p.pan.value=pan;envelope.connect(p);p.connect(out)
    }else envelope.connect(out)
    playing.add(v);v.onended=()=>playing.delete(v)
    v.stop(when+attack+decay+.005)
  }
  function accent(name,volume,t){
    const q=.95+Math.random()*.1
    const note=(dt,hz,to,g,d,pan=0,wet=0)=>voice(t+dt,'sine',hz*q,to*q,g*volume,d,.0016,pan,wet)
    const rush=(dt,lo,hi,g,d,attack=.001,pan=0,wet=0)=>voice(t+dt,'air',lo*q,hi*q,g*volume,d,attack,pan,wet)
    switch(name){
      case 'gulpSip':
        for(const dt of [0,.128]){
          note(dt,305,124,.075,.12);note(dt+.072,511,704,.029,.063)
          rush(dt,.8e3,1.9e3,.092,.11,.014)
        }
        return
      case 'load8':
        // Cloth and a low creak as the shoulders dip.
        rush(0,290,1650,.19,.25,.045,-.12)
        note(.065,231,119,.095,.18)
        rush(.097,790,3450,.125,.145,.023,-.05)
        return
      case 'set8':
        // A dry double knock, with a much quieter ringing aftertone.
        note(0,194,61,.29,.17)
        rush(0,520,4300,.35,.073)
        note(.003,940,682,.073,.083)
        rush(.044,1350,5800,.26,.047)
        note(.045,1540,1340,.049,.145,.09,.12)
        return
      case 'fire8':
        note(0,151,38,.34,.31)
        rush(.01,190,1350,.42,.28,.009,0,.35)
        note(.04,409,171,.06,.31,.09,.6)
        rush(.04,1270,4580,.37,.44,.034,-.12,.39)
        rush(.13,830,170,.24,.49,.042,.17,.51)
        break
      case 'fire0':
        note(0,135,48,.18,.22)
        rush(.038,113,660,.34,.32,.007,.07,.53)
        rush(.169,83,970,.17,.42,.018,-.32,.85)
        break
      case 'fire1':
        note(.001,254,120,.22,.094)
        rush(.046,1230,2700,.28,.042)
        note(.048,935,677,.049,.045)
        break
      case 'fire2':
        rush(0,2200,8200,.31,.051)
        note(.005,469,154,.141,.11)
        rush(.092,900,3900,.16,.096,.001,-.18,.4)
        break
      case 'fire3':
        rush(.001,94,3150,.42,.18,.001,0,.43)
        note(.005,113,55,.21,.27)
        rush(.116,110,1730,.29,.34,.017,-.36,.79)
        rush(.197,78,970,.21,.45,.025,.33,.71)
        break
      case 'fire4':
        note(0,183,67,.29,.25)
        rush(.073,370,2000,.47,.092,.001,.11,.37)
        note(.075,791,611,.072,.115)
        break
      case 'fire5':{
        const side=count++%2?1:-1
        note(0,145+side*5,49,.224,.21,side*.23)
        rush(.004,370,2350,.31,.063,.001,.12*side,.18)
        rush(.038,103,745,.39,.32,.007,.22*side,.47)
        rush(.148,83,945,.13,.33,.016,-.33*side,.75)
        break
      }
      case 'fire6':
        note(0,167,64,.22,.105)
        rush(.023,578,3710,.25,.058,.002)
        break
      case 'fire7':
        // Initial valve snap and the ignition bloom only once per continuous burst.
        rush(0,2670,6770,.35,.091)
        rush(.023,108,1080,1.17,.53,.021,.05,.56)
        note(.036,118,41,.217,.33)
        break
    }
  }
  return accent
}

// Render a small dry contact bank on demand. A hard edge, a downward
// pitch bend and a short torn-paper tail each have independent envelopes.
// The eight palettes stay separate from the report and the room return.
export function marks(ctx,out,room,playing){
  const takes=new Map(),recent=new Map(),last={}
  // body, pitch floor, decay, edge, rasp, secondary tap time, tap weight
  const voices=[
    [196,68,.174,1760,.27,.041,.16],
    [313,119,.076,2410,.22,.018,.12],
    [355,98,.105,4340,.31,.027,.18],
    [152,53,.220,1390,.51,.029,.46],
    [242,62,.191,2980,.37,.058,.21],
    [218,76,.141,2160,.31,.038,.31],
    [282,87,.069,1530,.36,.014,.17],
    [130,64,.215,3960,.73,.052,.35]
  ]
  function make(slot,shell,take){
    const [initial,low,decay,edge,rasp,lag,bounce]=voices[slot]
    const sr=ctx.sampleRate
    const buf=ctx.createBuffer(1,Math.ceil(sr*(decay+lag+.055)),sr)
    const samples=buf.getChannelData(0)
    let v=631+take*281+slot*757+shell*149
    const noise=()=>{v=(Math.imul(v,1664525)+1013904223)>>>0;return v/2147483648-1}
    const colour=1+.049*noise(),flame=slot===7,scatter=slot===3
    const pole=f=>1-Math.exp(-6.283*f/sr)
    const mid=pole(shell?870:580),hi=pole(edge*colour),bass=pole(153)
    let lo=0,skin=0,top=0,phase=0,peak=0
    for(let i=0;i<samples.length;i++){
      const t=i/sr,x=t/decay,k=t-lag,w=noise()
      lo+=(w-lo)*bass;skin+=(w-skin)*mid;top+=(w-top)*hi
      const hz=(low+(initial-low)*Math.exp(-x*13))*colour*(shell?.78:1)
      phase+=6.283*hz/sr
      const hit=Math.exp(-x*6),click=Math.exp(-x*32),tear=Math.exp(-x*4.6)
      const tap=k<0?0:bounce*Math.exp(-k*67)
      const rough=(skin-lo)*(1.43*tear+tap)
      const thud=.54*Math.sin(phase)+.16*Math.sin(1.84*phase+.13)
      let s=thud*hit+rough+(top-skin)*(click*1.35+rasp*tear+tap)
      if(shell)s+=.21*Math.sin(3.49*phase+.3)*Math.exp(-x*9)+(w-top)*click*.38
      if(scatter&&t>.012)s+=(top-lo)*.73*Math.exp(-Math.abs(t-.019)*175)
      if(flame)s=(top-skin)*tear*(.87+.37*Math.sin(t*157))+rough*.69+thud*.13*hit
      samples[i]=Math.tanh(s*1.47)*Math.min(1,t/.00095,Math.max(0,1-x))
      peak=Math.max(peak,Math.abs(samples[i]))
    }
    for(let i=0;i<samples.length;i++)samples[i]/=Math.max(.01,peak)
    return buf
  }
  return (slot,target,amount,pan,t)=>{
    const shell=+(target==='wet'),kill=target==='drop'
    const id=slot*2+shell,interval=slot===7?.129:slot===6?.048:.054
    if(t-(last[id]??-1)<interval&&!kill)return
    if(t-(last[id]??-1)<.018)return
    last[id]=t
    const take=((recent.get(id)??0)+1+Math.floor(Math.random()*2))%3
    recent.set(id,take)
    const key=id*3+take
    if(!takes.has(key))takes.set(key,make(slot,shell,take))
    const v=ctx.createBufferSource(),amp=ctx.createGain()
    v.buffer=takes.get(key)
    v.playbackRate.value=(.963+.074*Math.random())*(kill?.89:1)
    amp.gain.value=amount*[.46,.33,.37,.5,.47,.43,.3,.26][slot]
    v.connect(amp)
    if(ctx.createStereoPanner){
      const p=ctx.createStereoPanner()
      p.pan.value=Math.max(-.82,Math.min(.82,pan))
      amp.connect(p);p.connect(out)
    }else amp.connect(out)
    if(shell||kill)amp.connect(room)
    playing.add(v);v.onended=()=>playing.delete(v);v.start(t)
  }
}

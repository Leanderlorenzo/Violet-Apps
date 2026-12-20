import {throat} from './throat.js'
import {foley,marks} from './foley.js'
import {times,mp3} from './samples.js'
import {clamp} from './ink.js'
let decoded
// One audio sprite recorded in the game's Rust mixer. Decode on first interaction,
// the continuous air and the field reflections are mixed separately.
export function track() {
  let hollow,previous=-1,lastWave=0,nextCall=9,side=-1
  let voice,accent,contact,ctx,bus,air,gain,room,world,bed,on=true,epoch=0
  const last={},playing=new Set(),recent={}
  function unlock(){
    if(!on)return
    try{
      if(!ctx){
        ctx=new (window.AudioContext||window.webkitAudioContext)()
        bus=ctx.createGain();bus.gain.value=.82
        const cap=ctx.createDynamicsCompressor()
        cap.threshold.value=-13;cap.ratio.value=4;cap.attack.value=.004;cap.release.value=.17
        bus.connect(cap);cap.connect(window.violetSound ? window.violetSound.output(ctx) : ctx.destination)
        world=ctx.createGain();world.connect(bus)
        // Two diffuse, filtered returns. Wet sends are kept below the original
        // short room response in the game samples.
        room=ctx.createGain()
        for(const [lag,lr,level] of [[.106,-.43,.081],[.183,.49,.045]]){
          const echo=ctx.createDelay(.3),tone=ctx.createBiquadFilter(),tail=ctx.createGain()
          echo.delayTime.value=lag;tone.frequency.value=1620;tail.gain.value=level
          room.connect(echo);echo.connect(tone);tone.connect(tail)
          if(ctx.createStereoPanner){const pan=ctx.createStereoPanner();pan.pan.value=lr;tail.connect(pan);pan.connect(world)}
          else tail.connect(world)
        }
        const bytes=Uint8Array.from(atob(mp3),x=>x.charCodeAt(0))
        decoded??=ctx.decodeAudioData(bytes.buffer).catch(()=>{decoded=undefined})
        // A loop of band-limited wind with slowly moving resonances in the field.
        air=ctx.createBufferSource();const b=ctx.createBuffer(1,ctx.sampleRate*6,ctx.sampleRate)
        let noise=b.getChannelData(0)
        for(let i=0;i<noise.length;i++)noise[i]=(Math.random()-.5)
        const filter=ctx.createBiquadFilter();filter.type='lowpass';filter.frequency.value=365
        const drift=ctx.createOscillator(),depth=ctx.createGain()
        drift.frequency.value=.104;depth.gain.value=185;drift.connect(depth);depth.connect(filter.frequency);drift.start()
        gain=ctx.createGain();gain.gain.value=0
        voice=throat(ctx,bus,room,playing)
        accent=foley(ctx,b,world,room,playing);contact=marks(ctx,world,room,playing);air.buffer=b;air.loop=true;air.connect(filter);filter.connect(gain);gain.connect(world);air.start()
        bed=ctx.createGain();bed.gain.value=0;bed.connect(world)
        // The same air excites three drifting resonances. Slow, unrelated
        // modulations let them pass one another without a repeating cue.
        hollow=ctx.createGain();hollow.gain.value=0;hollow.connect(world)
        for(const [hz,span,rate,amp,lr] of [[147,32,.059,.112,-.6],[293,72,.031,.063,.64],[785,210,.083,.024,-.28]]){
          const f=ctx.createBiquadFilter(),motion=ctx.createOscillator(),depth=ctx.createGain()
          f.type='bandpass';f.frequency.value=hz;f.Q.value=6
          motion.frequency.value=rate;depth.gain.value=span
          motion.connect(depth);depth.connect(f.frequency);motion.start()
          const level=ctx.createGain();level.gain.value=amp
          air.connect(f);f.connect(level)
          if(ctx.createStereoPanner){
            const pan=ctx.createStereoPanner();pan.pan.value=lr
            level.connect(pan);pan.connect(hollow)
          }else level.connect(hollow)
          // Reflections follow the entire fade into Nightmare.
        }
        hollow.connect(room)
        for(const [freq,amp,period] of [[73.416,.011,.088],[110,.006,.062],[146.75,.004,.039]]){
          const tone=ctx.createOscillator(),swell=ctx.createOscillator(),a=ctx.createGain(),mod=ctx.createGain()
          tone.frequency.value=freq;swell.frequency.value=period;mod.gain.value=amp*.75
          swell.connect(mod);mod.connect(a.gain);a.gain.value=amp;tone.connect(a);a.connect(bed)
          swell.start();tone.start()
        }
      }
      ctx.resume().catch(()=>{})
    }catch{ /* Hosts with no Web Audio can still play. */ }
  }
  // The rotor and fire bed each occupy a single voice. A subsequent shot
  // extends the current envelope rather than restarting the same sample.
  let continuous=null
  function sustain(buffer,key,t){
    const spin=key==='rotor'
    let v=continuous
    const start=!v||v.key!==key||t-v.last>(spin?.24:.195)
    if(start){
      const source=ctx.createBufferSource(),gain=ctx.createGain()
      const [at,len]=times[key][0]
      source.buffer=buffer;source.loop=true
      source.loopStart=at+.01;source.loopEnd=at+len-.01
      source.playbackRate.value=spin?.58:.9
      gain.gain.value=0;source.connect(gain);gain.connect(world);gain.connect(room)
      v=continuous={key,source,gain,last:t}
      if(!spin){
        // Keep a filtered escaping-gas voice alive alongside the combustion loop.
        const gas=ctx.createBufferSource(),tone=ctx.createBiquadFilter(),hiss=ctx.createGain()
        gas.buffer=air.buffer;gas.loop=true;tone.type='bandpass';tone.Q.value=.66
        tone.frequency.value=3700;hiss.gain.value=0
        gas.connect(tone);tone.connect(hiss);hiss.connect(world);hiss.connect(room)
        playing.add(gas);gas.onended=()=>playing.delete(gas)
        gas.start(t,Math.random()*3)
        Object.assign(v,{gas,cut:tone.frequency,hiss:hiss.gain})
      }
      playing.add(source)
      source.onended=()=>{playing.delete(source);if(continuous===v)continuous=null}
      source.start(t,at+.01)
    }
    v.last=t
    const rate=v.source.playbackRate,amp=v.gain.gain
    for(const x of spin?[rate,amp]:[rate,amp,v.hiss,v.cut]){
      if(x.cancelAndHoldAtTime)x.cancelAndHoldAtTime(t)
      else x.cancelScheduledValues(t)
    }
    rate.setTargetAtTime(spin?1.18:1.04,t,spin?.115:.09)
    amp.setTargetAtTime(spin?.61:.94,t,spin?.05:.032)
    if(!spin){
      v.hiss.setTargetAtTime(start?.175:.093,t,.013)
      v.cut.setTargetAtTime(2370+Math.random()*650,t,.049)
      v.cut.setTargetAtTime(5100,t+.106,.097)
      v.hiss.setTargetAtTime(.14,t+.101,.038)
      v.hiss.setTargetAtTime(0,t+.208,.148)
      v.gas.stop(t+1.12)
    }
    const release=t+(spin?.106:.128)
    rate.setTargetAtTime(spin?.34:.58,release,spin?.14:.27)
    amp.setTargetAtTime(0,release,spin?.105:.154)
    v.source.stop(t+1.1)
    return start
  }
  function cue(name,volume=1,pan=0,pitch=1,kind=0,slot=-1){
    if(!on||!ctx||!decoded)return
    const stamp=epoch
    decoded.then(buffer=>{
      if(!buffer||!ctx||!on||stamp!==epoch)return
      if(slot>=0){
        contact(slot,name,volume,pan,ctx.currentTime)
        if(slot===7||name==='wet')return
        // The existing performance adds a quiet, irregular body behind the strike.
        volume*=name==='drop'?.46:.23
      }
      if(name==='gulpSip'||name==='fire8'||name==='load8'||name==='set8'){
        accent(name,volume,ctx.currentTime)
        return
      }
      voice(name,volume,pan,pitch,kind)
      if(!times[name])return
      const priority=['angry','damage','warning','howl','die','gulp','fail','boom'].includes(name)
      const gun=name.startsWith('fire')?Number(name.slice(4)):-1
      if(!priority&&gun<0&&playing.size>=49)return
      const now=ctx.currentTime
      const floor=name==='wet'||name==='hit'?.076:name==='case'?.074:name==='skitter'?.128:name==='trot'?.109:.039
      if(now-(recent[name]??-1)<floor)return
      recent[name]=now
      if(gun===7){
        if(sustain(buffer,'roar',now))accent(name,volume,now)
        return
      }
      if(gun===6)sustain(buffer,'rotor',now)
      if(gun>=0)accent(name,volume,now)
      if(name==='damage'||name==='gulp'||name==='boom'){
        world.gain.cancelScheduledValues(now)
        world.gain.setTargetAtTime(.48,now,.014);world.gain.setTargetAtTime(1,now+.106,.11)
      }
      const list=times[name]
      // Gameplay calls share a throat with this hunter. Unseen, distant
      // voices can be any of the seven. Never play the same take twice in a row.
      const specific=kind>=3&&kind<=9&&['warning','howl','angry','die'].includes(name)
      const count=specific?list.length/7:list.length,key=specific?name+kind:name
      const previous=last[key]
      const next=previous===undefined?Math.floor(Math.random()*count):
        (previous+1+Math.floor(Math.random()*Math.max(1,count-1)))%count
      last[key]=next
      const i=(specific?(kind-3)*count:0)+next
      const [start,duration]=list[i],s=ctx.createBufferSource(),v=ctx.createGain()
      const profile=[.973,.84,1.156,.94,.911,i%2?.931:.996,1.07]
      const t=ctx.currentTime,rate=pitch*(.964+.072*Math.random())*(profile[gun]??1),end=t+duration/rate
      s.buffer=buffer;s.playbackRate.value=rate
      const short=name==='skitter'||name==='trot'
      const level=volume*(short?.79:([.97,.81,.89,.86,.92,.88,.85][gun]??1))
      v.gain.setValueAtTime(0,t);v.gain.linearRampToValueAtTime(level,t+.001)
      v.gain.setValueAtTime(level,end-.042);v.gain.linearRampToValueAtTime(0,end)
      if(gun>=0){
        const colour=ctx.createBiquadFilter()
        colour.type=['peaking','lowpass','highshelf','peaking','peaking','peaking','peaking'][gun]
        colour.frequency.value=[150,1580,3200,124,662,150,244][gun]
        colour.gain.value=[1.7,0,2.6,2.2,4.6,1.7,3.7][gun]
        colour.Q.value=.73;s.connect(colour);colour.connect(v)
      }else s.connect(v)
      const target=priority?bus:world
      if(priority||name.startsWith('fire')||name==='land'||name==='case')v.connect(room)
      if(ctx.createStereoPanner){
        const p=ctx.createStereoPanner();p.pan.value=clamp(pan,-.85,.85);v.connect(p);p.connect(target)
      }else v.connect(target)
      playing.add(s);s.onended=()=>playing.delete(s)
      s.start(t,start,duration)
    })
  }
  function night(v,wave,dread,time){
    if(!ctx||!on)return
    if(time<previous){lastWave=0;nextCall=9}
    previous=time
    const t=ctx.currentTime
    bed.gain.setTargetAtTime(v*(dread?1.35:.84),t,.64)
    hollow.gain.setTargetAtTime(dread?1:v*.31,t,.79)
    // Schedule from the simulation clock. No cries while in a menu or
    // catch-up bursts after switching tabs. Leave the near field for combat.
    if(wave===20&&lastWave!==20){
      cue('howl',.42,-.21,.58)
      nextCall=time+4.5
    }else if(time>=nextCall&&v>.43){
      side*=-1
      const voice=['angry','howl','warning'][Math.floor(Math.random()*3)]
      cue(voice,dread?.18:.094,side*(.48+.34*Math.random()),.46+.26*Math.random())
      nextCall=time+(dread?6+Math.random()*7:15+Math.random()*13)
    }
    lastWave=wave
  }
  function quiet(){
    epoch++;continuous=null
    for(const key in recent)delete recent[key]
    if(!ctx)return
    for(const s of playing){try{s.stop()}catch{}}
    playing.clear()
    for(const a of [gain,bed,hollow]){
      a.gain.cancelScheduledValues(ctx.currentTime);a.gain.value=0
    }
    ctx.suspend().catch(()=>{})
  }
  return {cue,unlock,quiet,night,wind(v){if(ctx&&on)gain.gain.setTargetAtTime(v,ctx.currentTime,.3)},
    enable(v){on=v;if(!v)quiet()},
    close(){quiet();ctx?.close().catch(()=>{});ctx=null}
  }
}

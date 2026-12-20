import {eject,settle} from './brass.js'
import {actors,hunterSheet} from './figures.js'
import {seed} from './ink.js'
export const {sin,cos,hypot,abs,max,min}=Math
export const switchWidth=w=>min(84,Math.floor(w*.205))
export const XSTEP=536,YSTEP=284
export function pole(i,j){
  return {x:i*XSTEP-121+sin(j*1.37+i*4)*39+sin(j*.49+i)*21,
    y:j*YSTEP-55+sin(i*2.7)*33+sin(i*.72+j*2.38)*39,
    height:380+24*cos(i*44+j*1.91)+18*sin(i+7*j)}
}
export const names=['MAGNUM','TOMMY GUN','R5','BLUNDERBUSS','BAR','TWIN REVOLVERS','MINIGUN','FLAMETHROWER','ROCKET LAUNCHER']
export const nextSlot=(slot,dir)=>(slot+dir+names.length)%names.length
const sounds=['','hit','drop','land','trot','cry','','','click','damage','clear','gift','fail','call','hoof','crit',
  'warning','skitter','howl','wet','angry','gulp','die','crash',...['fire','load','set'].flatMap(key=>names.slice(0,8).map((_,i)=>key+i)),'bundle','ember','bottle','lob','boom','gulpSip','scald','flareCry','brushFire','snarl']
const states=['title','play','pause','rack','pick','lost','won']
const fullBeast={left:-180,right:180,top:-hunterSheet[2]/2-14,bottom:148}
const fullRunner={left:-82,right:82,top:-99,bottom:74}
function flock(g,x,y){
  const r=g.random
  for(let i=-1;i<=1;i++)for(let j=-1;j<=1;j++){
    const u=Math.round((x+121)/XSTEP)+i,v=Math.round((y+55)/YSTEP)+j
    const o=pole(u,v),key=u+','+v
    if(hypot(x-o.x,y-o.y)>204||g.flew.has(key))continue
    if(g.dark<.42)continue
    g.flew.set(key,g.time)
    for(let k=0;k<2;k++){
      const side=k===0?-1:1
      g.birds.push({x:o.x+(o.x-x)*.08+side*12,y:o.y-148+(o.y-y+28.4)*.08,z:0,
        phase:2.4*k,s:side*(42+r()*49),v:52+r()*36,bat:true})
    }
  }
}
// Read a snapshot once per rendered frame. All gameplay, menu hit testing and
// touch actions use the exact same Rust simulation that ships in the phone bundle.
export function session(play=()=>{}){
  const cast=actors(17),api=cast.api
  const g={cast,perks:[],offer:0,viewWidth:360,wake:[],cases:[],ejected:0,random:seed(932),player:{},cam:{},time:0,birds:[],flew:new Map(),serial:0}
  const gravestones=new Float32Array(api.memory.buffer,api.markers(),4*api.count_markers())
  g.graves=[]
  for(let i=0;i<gravestones.length;i+=4){
    const [x,y,r,k]=gravestones.subarray(i,i+4)
    g.graves.push({x,y,r,k})
  }
  function sync(){
    const start=api.packet(), data=new Float32Array(api.memory.buffer,start)
    let i=0
    const n=()=>data[i++]
    const list=(key,fn)=>{
      const a=g[key]??=[],length=n()
      for(let k=0;k<length;k++)fn(a[k]??={})
      a.length=length;g[key]=a
    }
    const past=g.time,oldWave=g.wave,oldSip=g.sip
    g.mode=states[n()];g.time=n();g.wave=n()
    if(g.mode==='pick')g.offer=Math.max(0,[1,3,6,9].indexOf(g.wave))*3
    if(oldWave!==g.wave||past>g.time)g.waveBegan=g.time
    const p=g.player
    p.x=n();p.y=n();g.cam.x=n();g.cam.y=n();p.hp=n();p.hit=n();p.down=n();p.pony=n()
    p.slot=n();p.ammo=n();p.shown=n();p.cap=n();p.spin=n()
    g.dark=n();g.shakeX=n();g.shakeY=n();g.earned=n();g.dead=n();g.taken=n();g.issued=n();g.night=n();g.eaten=n();g.arrival=n();g.nightmare=n();g.rest=n();g.aim=n()
    if(abs(cos(g.aim))>.175)g.hand=cos(g.aim)<0?-1:1
    g.boss=n()?{x:n(),y:n(),kind:n(),life:n(),dead:n(),prey:n(),age:n(),wind:n(),burn:n(),full:n(),rage:n(),backX:n(),backY:n()}:null
    // Recycled array slots may receive an entirely different body. Carry the
    // visibility latch with the actual time of death, including when piles shift.
    // A blast can drop two people in the same tick. Include position in the key.
    const previous=new Map()
    for(const r of g.piles||[])if(r.bare||r.bounds)
      previous.set(r.born+','+r.x+','+r.y,{bare:r.bare,bounds:r.bounds})
    function remains(r,hunter){
      const born=r.born
      r.x=n();r.y=n();r.born=n();r.charred=!hunter&&n()===1
      const old=hunter?(born===r.born?r:null):previous.get(r.born+','+r.x+','+r.y)
      r.bounds=old?.bounds
      const x=r.x-g.cam.x,y=r.y-g.cam.y,w=g.viewWidth*.5
      // The first texture upload measures the feet and every outstretched leg.
      // Until then the uncropped sheet is a conservative visibility test.
      const b=r.bounds||(hunter?fullBeast:fullRunner)
      r.bare=!!old?.bare||x+b.right < -w||x+b.left>w||y+b.bottom < -400||y+b.top>400
    }
    list('husks',r=>remains(r,true))
    list('piles',r=>remains(r,false))
    list('runners',e=>{e.id=n();e.role=n();e.x=n();e.y=n();e.dead=n();e.hidden=n();e.wound=n();e.hits=n();e.since=n();e.burn=n()
    })
    list('remains',v=>{v.part=n();v.role=n();v.age=n();v.flight=n();v.x=n();v.y=n();v.X=n();v.Y=n();v.angle=n();v.spin=n();v.bend=n()})
    list('traces',b=>{b.x=n();b.y=n();b.dx=n();b.dy=n();b.mx=n();b.my=n();b.t=n();b.range=n();b.speed=n();b.hot=n();b.height=n();b.slot=n();b.burst=n()})
    const prevJet=g.jet,prior=g.jetTime,elapsed=max(0,g.time-past)
    g.jet=n()?{x:n(),y:n(),X:n(),Y:n(),age:n(),slot:p.slot}:null
    const same=prevJet&&g.jet&&prevJet.slot===p.slot&&(prevJet.age<.14||g.jet.age>=prevJet.age)
    g.jetTime=g.jet?(same?prior+elapsed:g.jet.age):0
    // Sample the swept arc in world space, independently of display refresh.
    const wake=g.wake,jet=g.jet
    if(p.down||past>g.time)wake.length=0
    while(wake.length&&g.time-wake[0].t>.55)wake.shift()
    if(jet?.slot===7&&jet.age<.109&&elapsed>0&&
        (!wake.length||g.time-wake[wake.length-1].t>.027)){
      if(wake.length&&g.time-wake[wake.length-1].t>.24)wake.length=0
      wake.push({...jet,t:g.time,aim:g.aim})
    }
    for(const key of ['stains','prints'])list(key,m=>{m.x=n();m.y=n();m.k=n();m.t=n();m.a=n()})
    list('drops',d=>{d.x=n();d.y=n();d.z=n();d.dx=n();d.dy=n();d.dz=n();d.k=n()})
    list('scars',r=>{r.i=n();r.j=n();r.k=n();r.x=n();r.y=n();r.width=n();r.start=n();r.origin=n()})
    g.armed=n();g.rush=n();g.haze=n();g.find=n();g.notice=n();g.radius=n();g.sip=n();g.healed=n()
    if(oldSip>0&&!g.sip&&elapsed&&!p.down){
      const side=g.hand||1
      g.glass={side,x:p.x+side*22,y:p.y+3,born:g.time,height:p.pony?62:36,landed:false}
    }
    if(g.glass){
      const b=g.glass,age=g.time-b.born
      if(!b.landed&&age>=.43){
        b.landed=true
        play('case',.26,b.side*.24,1.39)
      }
      if(age>1.64)g.glass=null
    }
    list('patches',a=>{a.x=n();a.y=n();a.kind=n()})
    g.toss=n()?{x:n(),y:n(),X:n(),Y:n(),u:n(),rest:n()}:null
    g.blast=n()?{x:n(),y:n(),t:n()}:null
    list('flares',a=>{a.x=n();a.y=n();a.t=n();a.radius=n()})
    for(let k=n();k>0;k--){
      const index=n()
      if(index>=82){play(['fire8','load8','set8'][index-82],n(),n(),n());continue}
      if(index>=58){
        const impact=index-58
        play(['hit','drop','wet'][impact>>3],n(),n(),n(),0,impact%8)
        continue
      }
      play(sounds[index],n(),n(),n(),(index>=16&&index<=23||index===55||index===57)?g.boss?.kind:0)
    }
    for(let k=n();k>0;k--){
      const x=n(),y=n()
      const mx=n(),my=n()
      flock(g,x,y);eject(g,x,y,mx,my)
      if(g.rush>0)g.snap={t:g.time,x:x+mx,y:y+my,angle:g.aim}
    }
    settle(g,play)
    const dt=max(0,g.time-past)
    for(const [key,t] of g.flew)if(g.time-t>15)g.flew.delete(key)
    if(g.dark>.92&&g.time>g.nextBat){
      const dir=g.random()<.5?-1:1
      g.birds.push({x:p.x-dir*355,y:p.y-152-53*g.random(),z:0,s:dir*148,v:15,phase:1.2,bat:true})
      g.nextBat=g.time+12+g.random()*15
    }
    g.birds=g.birds.filter(b=>{
      b.z+=dt
      const lift=b.bat?1:Math.min(1,b.z*3)
      b.x+=dt*b.s*lift
      b.y+=dt*(-b.v+(b.bat?96*Math.sin(3.78*b.z):21*Math.sin(4*b.z+b.phase)))
      return b.z<5
    })
    return g
  }
  g.action=(k,seed=Date.now()>>>0)=>{
    const newRide=k===1&&g.mode!=='won'
    if(newRide||k===3){
      g.glass=g.snap=g.jet=null
      g.wake.length=g.husks.length=g.piles.length=0
    }
    if(newRide||k===3){g.cases.length=0;g.ejected=0}
    if(newRide){g.nextBat=4.1;g.serial++;g.flew.clear();g.birds.length=0}
    if(newRide||k===3)g.perks.length=0
    if(k===4)g.returnTo=g.mode
    if(g.mode==='pick'&&k>=10&&k<=12)g.perks.push(g.offer+k-10)
    api.command(k,seed);return sync()
  }
  g.advance=(x,y,w,steps)=>{g.viewWidth=w;api.advance(x,y,w,steps);return sync()}
  g.point=(x,y,w)=>{
    if(g.mode==='play'){
      if(y<86&&x>w-52)return 2
      if(Math.abs(x-w/2)<Math.min(w/2-103,78)&&y<86)return 4
      if(y>712){
        if(x<=switchWidth(w))return 20+nextSlot(g.player.slot,-1)
        if(x>=w-switchWidth(w))return 20+nextSlot(g.player.slot,1)
        return 7
      }
      return 0
    }
    const X=180+(x-w/2)*360/min(w,390)
    if(g.mode==='title'&&y>=87){
      if(y>595&&y<654)return X<117?13:X<213?14:15
      if(y>=654&&y<734&&abs(X-180)<143)return 1
      return 0
    }
    return api.point(X,y)
  }
  return sync()
}

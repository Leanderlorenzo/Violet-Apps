import {aimPunch,alignHands,incoming,lockContact} from './exchange.js'
import {health,meter,paintHealth} from './health.js'
import {objectType,plan,carry} from './props.js'
import {showHits,advanceHit,flashing,showingBones,reveal} from './radiograph.js'
import {route,endX,last,ground,onStairs,elevator,liftX,drop,resetLift} from './route.js'
import {positionLift} from './architecture.js'
import {pad,mobileHint} from './touch.js'
import {impact,cheekHit,dust,paintEffects,resetEffects,updateEffects} from './effects.js'
import {V,world,clamp,mix,rand,seed,smooth,PI,render,reducedMotion,metrics,dispose,width} from './scene.js'
import {span} from './office.js'
import {objectContact,takeProp,dropProp,eject,anchors,damage,distTo,launch,removeFlight,physics,resetFurniture,debris} from './physics.js'
import {voice,sound,listen} from './sound.js'
import {held,buffer,keys,axes,age,clear} from './controls.js'
import {makeRig} from './rig.js'
import {linkLength,linkTime,pose,settle} from './poses.js'

// Timing is in 60 Hz frames. The simulation clock stops on contact, input stays live.
// windup, last active, earliest link, recovery end, range, damage, freeze, prop impulse
// A beat owns its contact window and striking limb. The first beats
// keep the opponent standing. Only the last one can launch or spike.
const flurries={
 // The knee plants into a short body shot. Its recoil loads the
 // uppercut, leaving enough health on a fresh target for a pursuit.
 kneeRise:[[6,8,'lead',1.02,8,4],[18,22,'lift',1.45,26,10]],
 vaultSmash:[[18,23,'spike',1.284,44,13]],
 switchback:[[6,9,'front',.98,6,4],[16,19,'fist',1.48,7,5],[32,36,'rear',1.48,42,12]],
 corkscrew:[[6,8,'lead',1.42,6,4],[14,16,'fist',1.05,7,5],[25,29,'lift',1.44,38,12]],
 split: [[7,9,'lead',.98,9,4],[21,25,'lift',1.45,40,11]],
 scissor:[[8,11,'front',.92,8,4],[24,29,'rear',1.49,43,12]],
 torrent:[[6,8,'lead',.99,7,4],[15,17,'fist',1.38,7,5],[29,34,'lift',1.47,39,12]],
 piston:[[6,9,'knee',1.04,7,4],[16,18,'lead',1.46,7,5],[30,34,'spike',1.14,42,13]],
 ricochet:[[7,10,'fist',1.02,8,4],[16,18,'lead',1.41,7,5],[31,35,'rear',1.49,41,12]],
 pendulum:[[7,10,'front',.96,7,4],[17,19,'front',1.42,7,5],[34,38,'drop',1.08,43,13]],
 pistonLift:[[7,9,'lead',1.43,7,4],[20,24,'lift',1.46,39,12]],
 pistonHeel:[[7,10,'fist',1.05,7,4],[23,28,'rear',1.49,43,13]]
}
// The long entry adds a lead straight. After a connected low blow
// we are already in close, so go directly into the rib shot instead.
const flights=[
 ['leapCross','shortCross','fist',26,1.51,1.31,'straight'],
 ['flyingHeel','shortHeel','rear',29,1.49,1.272,'heel'],
 ['fallingHeel','shortDrop','drop',31,1.294,1.029,'axe']
]
const arcs={}
for(const [long,short,part,at,height,reach,mode] of flights){
 const tail=[[7,9,'fist',1.064,7,5],[at,at+4,part,height,49,15]]
 flurries[short]=tail
 flurries[long]=[[6,8,'lead',1.49,7,4],...tail.map(([start,end,...beat])=>[start+8,end+8,...beat])]
 arcs[short]=arcs[long]={reach,mode}
}
const beats={}
for(const [name,steps] of Object.entries(flurries)){
 const end=steps.at(-1)[1]+18
 beats[name]=steps.map(([first,last,part,h,damage,stop],index)=>{
  const final=index===steps.length-1
  const leg=['front','rear','drop'].includes(part)
  const gap=final&&arcs[name]?arcs[name].reach:part==='knee'?.76:part==='lift'?.823:leg?1.057:.962
  const reach=arcs[name]&&final?gap+.17:leg?1.386:1.205
  return {part,h,final,gap,data:[first,last,end,end,reach,damage,stop,final?2.64:.91]}
 })
}
// Independent taps earn the second and third air contacts. The pose,
// active frames and sound all name the same limb. Keep these attacks
// short enough to resolve on an uninterrupted ballistic jump.
const skyMoves={
 vaultKnee: ['knee',5,9,1.33,14,5,'skyHook'],
 skyHook:   ['fist',6,9,1.49,16,6,'diveHeel'],
 diveHeel:  ['rear',7,12,1.42,43,12],
 jumpCross: ['fist',5,9,1.47,14,5,'switchBoot'],
 switchBoot:['front',6,9,1.31,16,6,'meteor'],
 meteor:    ['spike',7,12,1.17,43,13]
}
for(const [name,[part,first,last,h,damage,stop,next]] of Object.entries(skyMoves)){
 const gap=part==='knee'?.737:part==='rear'||part==='front'?.992:.91
 beats[name]=[{part,h,gap,final:!next,next,data:[first,last,first+3,34,gap+.363,damage,stop,next?1:2.37]}]
}
const moves={
 riposte:[12,15,20,30,1.198,17,7,.95],
 checkHook:[7,10,14,21,1.129,15,6,.63],
 shovel:[8,11,16,25,1.181,21,7,.98],
 overcut:[10,14,19,28,1.235,21,8,1.14],
 liver:[7,10,15,24,1.178,18,6,.91],
 highSnap:[9,13,18,29,1.311,21,7,1.18],
 ...Object.fromEntries(Object.entries(beats).map(([n,steps])=>[n,steps[0].data])),
 backhand:[9,12,47,47,1.161,16,7,1.07],
 wheel:  [9,13,53,53,1.287,17,7,1.12],
 prop:   [14,19,25,33,1.422,31,9,2.09],
 hook:   [12,17,36,36,1.161,46,10,2.52],
 axe:    [19,23,41,41,1.3,49,11,2.91],
 double: [7,10,44,44,1.24,11,4,.92],
 crush:  [16,22,40,40,1.22,51,11,2.68],
 spin:   [11,25,46,46,1.37,29,7,1.94],
 sweep:  [13,19,40,41,1.32,23,6,1.22],
 lift:   [11,17,39,39,1.04,30,9,1.68],
 rush:   [7,14,29,30,1.03,33,8,2.31],
 knee:   [9,15,21,34,1.119,19,7,1.48],
 hammer: [8,16,31,31,1.15,26,7,1.24],
 grab:   [5,8,26,26,.91,0,0,0],
 elbow:  [18,24,41,41,1.03,12,5,1.1],
 chop:   [29,36,58,58,1.26,24,10,2.16],
 round:  [20,26,48,48,1.38,17,7,1.82],
 jab:    [5,8,12,18,1.17,15,5,.54],
 cross:  [7,11,16,24,1.23,21,7,.97],
 upper:  [13,18,35,35,1.087,42,12,2.4],
 snap:   [8,13,22,30,1.28,19,7,.89],
 drive:  [9,14,24,35,1.39,25,9,1.35],
 heel:   [19,26,46,48,1.4,52,13,2.77],
 air:    [5,19,28,32,1.23,29,7,1.89],
 strike: [21,26,46,46,1.16,11,5,.74],
 swing:  [26,32,55,55,1.22,22,10,2.38],
 boot:   [23,30,51,51,1.37,16,7,1.39]
}
const secondFist=[26,32,47,47,1.299,48,14,2.58],secondHeel=[29,35,53,53,1.463,51,14,2.81]
const secondKick=[20,25,44,44,1.293,39,10,2.47]
const durations={brushed:24,deflect:15,weave:17,twist:26,slide:22,land:11,stagger:24,fold:42,skid:13,getup:25,leap:53}
const rounds=[
 [['orange',.793,0,39],['blue',-2.883,1.259,81],['green',3.424,-1.085,98],['black',4.928,1.549,172]],
 [['burgundy',.924,.113,31],['plum',2.571,1.37,74],['white',-2.687,1.657,148]],
 [['ochre',1.076,.119,31],['tech',2.05,1.023,78],['denim',-2.15,1.378,124],['pink',3.616,1.306,196]],
 [['mint',1.155,.32,27],['silver',3.54,1.47,84]],
 [['mustard',.899,.041,30],['rose',2.169,1.113,77],['tan',-2.46,1.585,102],['black',3.412,1.583,187]],
 [['cyan',1.013,.136,27],['moss',2.527,1.116,61],['graphite',-2.456,1.551,137]],
 [['coral',.997,.14,18],['jade',2.465,1.018,68],['black',-1.843,1.556,124],['plum',3.518,1.519,187]],
 [['silver',1.193,.122,39],['cyan',2.328,1.091,75]],
 [['cobalt',.951,.322,32],['wine',2.872,1.023,73],['rose',-2.423,1.592,114],['tech',3.356,1.537,189]],
 [['moss',.849,.31,26],['denim',2.773,1.244,59],['mint',-2.428,1.41,153],['graphite',3.661,1.683,187]],
 [['pink',.921,.112,19],['mustard',2.351,.854,87],['ochre',-2.012,1.62,112]],
 [['tan',1.11,.19,28],['plum',3.42,1.501,79]],
 [['rose',.814,.096,23],['jade',2.416,1.126,64],['blue',-2.548,1.501,129],['green',3.36,1.622,174]],
 [['black',.989,.319,26],['cobalt',2.343,1.106,76],['wine',-2.17,1.426,104],['silver',3.554,1.643,165]],
 [['linen',.831,.191,23],['burgundy',-2.716,1.02,89],['boss',2.265,.851,216]]
]
const arrivals={1:['mint'],3:['denim'],4:['wine'],5:['tech','blue'],6:['cobalt'],8:['silver'],9:['black'],10:['graphite','mint'],11:['pink'],12:['burgundy'],13:['coral'],14:['tan','graphite']}
const styles={mustard:'power',mint:'technical',graphite:'power',rose:'standard',cobalt:'technical',moss:'power',silver:'power',cyan:'quick',wine:'quick',tan:'technical',blue:'power',burgundy:'power',tech:'power',boss:'power',green:'quick',coral:'quick',ochre:'quick',white:'quick',plum:'technical',jade:'technical',linen:'technical',black:'technical'}
const attacks={power:['swing','chop','elbow'],quick:['round','elbow','boot'],technical:['boot','strike','elbow','round'],standard:['strike','strike','boot'],boss:['chop','round','swing','elbow']}
let attire=0,pending=null,player,cast=[],round=0,roundTime=0,cleared=false,defeat=0,won=false,quiet=0,frame=0,stop=0,shake=0,camX=-.405,camY=0,nextStrike=0,focus=null
let wave=[],delayWave=0
const contacts=[]
let pull=0,panSpeed=0,stats={},zoom=0,impulse=0,lookAhead=0
const active=f=>f.action!=='caught'&&f.action!=='floor'&&f.action!=='thrown'&&f.action!=='getup'&&f.action!=='leap'&&f.hp>0
const enemies=()=>cast.filter(f=>!f.player&&active(f))
const gap=(a,b)=>Math.hypot(a.x-b.x,(a.z-b.z)*1.25)
const act=(f,name)=>{
 if(name!=='block')f.guardTravel=0
 if(f.prop&&name!=='prop')dropProp(f,1.126)
 let crossFade=0
 if(f.action&&(moves[name]||name==='toss'||name==='slam'||name==='weave'||['idle','block','skid','deflect','brushed','slide','jump','jab','cross','upper','drive','snap','heel','getup','air','land','swing','boot','strike','leap'].includes(name))){
  crossFade=name==='idle'?6:name==='getup'?3:['jab','cross','checkHook','shovel','overcut'].includes(name)?3:5
 }
 if(f.action&&['butt','shove','clinch','caught','fold','twist','stagger','thrown','floor'].includes(name))crossFade=['caught','floor'].includes(name)?6:name==='thrown'?3:4
 f.previousPose=crossFade?(f.displayPose||pose(f)):null;f.transition=crossFade
 f.aim=null;f.covering=null
 f.slope=null
 if(moves[name]&&onStairs(f.x)){
  f.slope={action:name,hit:name==='prop'?f.tool.data[0]:moves[name][0],dy:clamp(ground(f.x+f.face)-ground(f.x),-.49,.49)}
 }
 f.reaction=null;f.canExtend=false;f.action=name;f.beat=null;f.branch=false;f.time=0;f.contact=false;f.connected=new Set()
 if(name!=='idle'){f.speed=0;f.runTime=0;f.runWeight=0}
}
function fighter(name,x,z,delay){
 const hero=name==='violet',rig=makeRig(world,name,round,hero?-1:attire++)
 const f={name,x,z,y:0,roll:0,rig,player:hero,face:hero?1:x>player.x?-1:1,
  style:styles[name]||'standard',runWeight:0,runTime:0,look:0,torque:0,tieLift:0,tieSide:0,liftV:0,sideV:0,lastX:x,lastZ:z,dx:0,dz:0,
  finishTurn:0,nextHead:8,nextClose:4,linkCycle:0,life:0,seed:rand(0,6),cool:delay,hp:hero?100:name==='boss'?166:styles[name]==='power'?94:styles[name]==='technical'?82:70,
  speed:0,walkX:1,walkZ:0,rushing:false,vx:0,vz:0,swing:0,invul:0,delay,combo:0,chain:0,
  stride:0,lagGuard:34,floor:0,drift:0,strikes:0,alt:0,flight:null,jump:0,skip:false,vy:0,lag:0}
 act(f,'idle')
 cast.push(f)
 return f
}
function begin(n){
 attire=0;pending=null;round=n;roundTime=0;cleared=won=false;nextStrike=25
 const x=span*round
 wave=keys.training?[]:[...(arrivals[n]||[])];delayWave=0
 cast=cast.filter(f=>{
  if(!f.player&&f.hp<=0&&Math.abs(f.x-x)>12.3&&!f.flight){dispose(f.rig.base);return false}
  return true
 })
 for(let [color,offset,z,delay] of rounds[round]){
  if(keys.training&&offset!==.793)continue
  let entry=x+offset
  if(n>0&&offset<0){pending={color,offset,z,delay};continue}
  else if(n>0&&player.x>=x-.09&&offset<1.3)entry=x+offset
  else if(n>0&&offset>0)entry=Math.max(entry,player.x+1.87)
  let a=fighter(color,entry,z,delay)
  if(keys.training)a.hp=260
  a.vault=color==='green'&&z<0
  a.arrive=delay>72?delay-55:0
  a.wait=n>0&&offset>0
  a.entry=n>0&&offset<0
  if(a.vault)a.arrive=round===0?57:delay-34
 }
 player.hp=100;health(100,true)
 player.lastHit=-200;stats.streak=0
}
export function restart(checkpoint=false,zone=-1){
 let n=zone>=0?zone:checkpoint?round:0
 resetLift(n>7)
 for(let f of cast){removeFlight(f);dispose(f.rig.base)}
 contacts.length=0;resetEffects();pull=panSpeed=director=zoom=impulse=lookAhead=0;cast=[];resetFurniture()
 clear();keys.reset=false;keys.pause=false;keys.start=checkpoint
 seed(901+n)
 stats={reveals:0,faceHits:0,specials:[],headbutts:0,pickups:[],slams:0,streak:0,best:0,throws:0,juggles:0,hits:0,counters:0,kos:0,received:0,blocks:0,attacks:[],breaks:0}
 camX=span*n-.405;camY=ground(span*n);stop=shake=defeat=quiet=frame=0;focus=null
 player=fighter('violet',span*n,0,0)
 begin(n)
}
function freeze(n,a){
 stop=Math.max(stop,n)
 if(reducedMotion.matches)return
 shake=Math.max(shake,a)
 impulse=Math.max(impulse,a*.929)
}
function choose(dir=0,w=1.96){
 let best=null,r=w
 for(let a of enemies()){
  let dx=a.x-player.x,dz=a.z-player.z
  if(dir&&dir*dx<-.11||Math.abs(dz)>.985)continue
  let value=Math.hypot(dx,dz*1.36)+(player.face*dx<0?.195:0)-(a===focus?.234:0)-(moves[a.action]?.length?.108:0)
  if(value<r){best=a;r=value}
 }
 return best
}
function release(f,source,up=false,weak=false,dir=source.face,mode='normal'){
 const low=mode==='sweep',toss=mode==='toss'
 f.spiked=['slam','crush','axe'].includes(mode)
 f.face=-dir;f.y=Math.max(0,f.y);f.jump=0;f.pursuit=null;f.roll=0
 f.slideDir=dir
 act(f,'thrown')
 const wide=clamp((f.z-source.z)*1.89+((f.z>.96)?-1.15:-.37),-1.56,1.39)
 f.flight=launch(f,f.x,f.z,dir*(toss?7.01:low?2.97:weak?3.46:up?3.74:5.622),toss?1.58:low?1.274:weak?3.35:up?6.935:5.328,wide)
 // The horizontal punch carries through the furniture. The rising
 // heel lofts the opponent, while the downward heel uses the floor slam.
 if(mode==='straight')f.flight.setLinvel(V(dir*7.53,3.59,wide),true)
 if(mode==='heel')f.flight.setLinvel(V(dir*6.24,6.24,wide),true)
 f.acrobat=up||mode==='rush'||mode==='heel'
 f.throwStart=toss?1.526:mode==='juggle'?.962:0
 if(f.spiked){
  f.throwStart=mode==='slam'?1.511:.114
  f.flight.setLinvel(V(dir*(mode==='slam'?2.882:4.95),mode==='slam'?-6.544:1.07,wide),true)
 }
 f.roll=f.throwStart;f.rollTime=f.spiked?13:low?16:toss?13:28
 f.collided=new Set()
 if(f.hp<=0&&f.rig.specs&&!f.lostGlasses){
  f.lostGlasses=true;f.rig.specs.visible=false
  eject(f.rig.specs,f.x+f.face*.087,ground(f.x)+f.y+1.615*f.rig.size,f.z+.095,dir)
 }
 if(f.hp<=0&&!f.player){
  stats.kos++
  if(!toss&&round===rounds.length-1&&!pending&&!wave.length&&!cast.some(a=>!a.player&&a.hp>0))freeze(16,.052)
 }
}
// The number kicks on the contact tick, even while both rigs are frozen.
// Only active fight time counts against the window for the next hit.
const chainWindow=47
let hitAge=0
function comboReadout(){
 if(stats.streak<2||keys.scene!=='play')return null
 const remaining=chainWindow-(frame-player.lastHit)
 return remaining>0?{count:stats.streak,age:hitAge,remaining}:null
}
function connect(f){
 if(!f.player)return
 stats.hits++
 hitAge=0
 stats.streak=frame-f.lastHit<chainWindow?stats.streak+1:1
 f.lastHit=frame;f.lastBlow=f.life;stats.best=Math.max(stats.best,stats.streak)
}
// Resolve contact after both rigs have been posed for the hit frame. The
// burst stays on the striking surface, including during vertical movement.
function paintContacts(){
 for(const {f,name,dir,x,y,z,type,level} of contacts){
  const [near,far]=f.rig.limbs
  let point
  if(f.beat){
   const limb=f.beat.part
   if(limb==='knee')point=far.foot.parent.localToWorld(far.leg.joint.clone())
   else if(['front','rear','drop'].includes(limb))point=(limb==='rear'?near:far).foot.localToWorld(V(0,-.053,.097))
   else point=(limb==='lead'?far:near).fist.localToWorld(V(0,.082,0))
  }else if(name==='prop'&&f.prop){
   point=f.prop.node.position.clone()
   point.y+=f.tool.path==='bouquet'?.214:.056
  }else if(['highSnap','wheel','snap','drive','heel','air','spin','double','round','axe','boot','sweep'].includes(name)){
   let limb=['heel','spin','round'].includes(name)||name==='wheel'&&f.time>=29?near:far
   point=limb.foot.localToWorld(V(0,-.053,.097))
  }else if(name==='knee'){
   point=far.foot.parent.localToWorld(far.leg.joint.clone())
  }else if(name==='rush'||name==='elbow'){
   point=near.fist.parent.localToWorld(near.arm.joint.clone())
  }else{
   point=(name==='jab'||name==='checkHook'?far:near).fist.localToWorld(V(0,.082,0))
  }
  const px=x+clamp(point.x-x,-.175,.175)*.614
  const pz=clamp(Math.max(z,point.z+.089),z,z+.27)
  const base=ground(x);const py=clamp(point.y+.056,base+.125,Math.min(base+3.44,y+.588))
  impact(px,py,pz,dir,type,level)
 }
 contacts.length=0
}
// One confirmed contact, one reaction. No camera-wide exposure pass.
// Knockouts hold the full skeleton before recoil.
// One contact classification drives the body, face, sound and particles.
// A multi-hit move keeps the height and side of each individual beat.
function contactZone(f){
 const m=f.action,b=f.beat
 if(b){
  if(b.part==='lift')return 'chin'
  if(b.part==='spike'||b.part==='drop')return 'down'
  if(b.h<1.16)return b.part==='fist'?'ribs':'gut'
  return b.part==='lead'?'face':'cheek'
 }
 if(m==='liver'||m==='shovel')return 'ribs'
 if(m==='sweep')return 'leg'
 if(m==='upper'||m==='lift'||m==='prop'&&f.tool.path==='heave')return 'chin'
 if(m==='axe'||m==='chop'||m==='crush'||m==='prop'&&f.tool.path==='crash')return 'down'
 if(m==='knee')return 'chest'
 if(m==='snap'||m==='cross'||m==='double'&&f.time<19||m==='wheel'&&f.time<20)return 'gut'
 if(m==='backhand'&&f.time<20||m==='hammer'||m==='elbow')return 'ribs'
 if(m==='drive'||m==='boot'||m==='rush'||m==='air')return 'chest'
 return m==='jab'||m==='strike'?'face':'cheek'
}
const hitY={face:1.51,cheek:1.49,chin:1.443,gut:1.069,ribs:1.147,chest:1.28,leg:.246,down:1.149}
function response(f,move,d,strong,faceHit,weight=1,zone=faceHit?'face':'chest',side=1){
 const ko=f.hp<=0
 f.impactAt=f.life;f.hardHit=strong||ko;f.faceHit=faceHit
 f.bendSide=side
 f.impactZone=zone
 f.impactX=f.x
 // Anchor only grounded strikes. Throws have their own paired poses.
 f.reaction=['stagger','fold','twist','thrown'].includes(f.action)&&!['toss','slam','clash','shove','clinch'].includes(move)?zone:null
 if(faceHit){
  f.wear=Math.min(3,1+(f.wear||0))
  f.trace={d,heavy:f.hardHit}
  stats.faceHits++
 }
 reveal(f,ko)
 if(f.scan>0)stats.reveals++
 if(ko){
  freeze(['slam','butt','toss'].includes(move)?31:27,.049)
  // Hold a modest push through the reveal. Keep wide groups and
  // portrait screens in frame.
  if(!reducedMotion.matches&&Math.abs(f.x-f.z*.32-camX)<width*.36)
   impulse=Math.max(impulse,pad.panel?.064:clamp(.128-pull*.34,.071,.128))
 }
 sound('contact',f.x,weight,{move,strong,ko,room:round})
 voice(f,ko?'finish':'hit',strong)
}
function effort(f,strong){
 f.effortAt=f.life
 voice(f,'effort',strong)
 sound('cloth',f.x,strong?.66:.49)
}
function intercept(attacker,defender){
 const counter=defender.covering===attacker||defender.time<=9
 stats.blocks++
 act(attacker,'brushed')
 attacker.cool=50
 attacker.drift=attacker.vx=attacker.vz=0
 defender.drift=defender.vx=defender.vz=0
 if(counter){
  stats.counters++
  focus=defender.target=attacker
  defender.invul=14
  defender.chain=0;defender.combo=1;defender.link=null
  defender.kneeStart=false;defender.sequence='J';defender.string='JJJ'
  // A real attack, subject to the usual reach check, hit stop and
  // link window. Taps during the catch can feed the follow-through.
  remember(defender,'riposte')
 }else act(defender,'deflect')
 sound(counter?'parry':'guard',attacker.x)
 freeze(counter?8:6,counter?.024:.018)
}
function strike(f,target,data,dir){
 let name=f.action,finisher=f.beat?.final||name==='backhand'&&f.time>=26||name==='wheel'&&f.time>=29||name==='prop'&&f.tool.heavy||['heel','upper','swing','chop','rush','lift','crush','hook','axe'].includes(name)||name==='double'&&f.time>=20
 const zone=contactZone(f),height=f.beat?.h??hitY[zone]
 const side=(f.beat?['lead','front'].includes(f.beat.part):['jab','checkHook','snap','drive','boot','double','strike'].includes(name))?-1:1
 const queueContact=type=>contacts.push({f,name,dir,x:target.x-dir*.137,y:ground(target.x)+target.y+height*target.rig.size,z:target.z+.103,type,level:f.player?stats.streak:0})
 if(!target.player&&target.action==='block'&&target.face===-dir&&f.combo===1){
  sound('guard',target.x);target.drift=dir*.024
  freeze(5,.019);target.time=8;return
 }
 if(target.player&&(target.action==='block'||target.action==='skid')&&target.face*(f.x-target.x)>-.091){
  if(target.action==='block'&&incoming(f)&&target.face===-dir){
   intercept(f,target)
  }else if(target.action==='block'&&target.time<=9){
   sound('parry',f.x)
   act(f,'fold');f.cool=32
   target.invul=13;stats.counters++;target.chain=27;target.combo=1;focus=f
   freeze(8,.024)
  }else{
   act(target,'skid');target.drift=dir*.032;stats.blocks++
   freeze(5,.018);sound('guard',target.x)
  }
  return
 }
 if(target.player){
  stats.received++;quiet=0;target.lastHit=-200;stats.streak=0
  target.combo=target.chain=0;target.invul=20;buffer.length=0
  nextStrike=Math.max(nextStrike,43)
 }else{
  connect(f);if(target===f.target)f.branch=true;focus=target;target.cool=Math.max(33,target.cool)
 }
 target.face=-dir
 target.hp-=data[5]
 if(target.player)health(target.hp)
 let terminal=target.hp<=0
 let heavy=finisher||terminal
 target.vx=target.vz=target.drift=0
 if(target.jump&&target.y<=.1)target.jump=target.y=0
 const fold=['gut','ribs','chest','down'].includes(zone)&&name!=='elbow'&&name!=='hammer'
 if(heavy||name==='air'||name==='sweep'||name==='spin'||target.y>.1){
  const launchUp=f.beat?.part==='lift'||name==='upper'||name==='lift'||name==='prop'&&f.tool.path==='heave'
  const spike=['drop','spike'].includes(f.beat?.part)||name==='prop'&&f.tool.path==='crash'
  const mode=f.beat?.final&&arcs[name]?arcs[name].mode:spike?'crush':name
  release(target,f,launchUp,!heavy,dir,mode)
 }
 else{
  act(target,fold?'fold':name==='hammer'||name==='elbow'||name==='snap'?'twist':'stagger')
  target.drift=dir*(fold?.017:.023)
 }
 const faceHit=zone==='face'||zone==='cheek'||zone==='chin'
 const voiceMove={lead:fold?'body':'jab',knee:'knee',front:'snap',rear:'heel',drop:'axe',lift:'upper',spike:'crush',fist:fold?'body':'hook'}[f.beat?.part]
 response(target,voiceMove||(name==='backhand'&&f.time<20?'body':name),dir,heavy,faceHit,heavy?.93:.815,zone,side)
 queueContact(heavy?'heavy':'hit')
 // Extend contact without changing startup, recovery or the input buffer.
 const hold=heavy?4:name==='jab'||name==='cross'?2:1
 freeze(data[6]+hold,heavy?.049:fold?.024:.018)

 if(f.player&&stats.streak>1){
  const count=Math.min(stats.streak,6)
  sound('chain'+count,target.x,.58+.035*count)
  if(!reducedMotion.matches){
   const accent=heavy?.058:.009
   impulse=Math.max(impulse,accent+count*.006)
  }
 }
 if(pad.active&&f.player&&!reducedMotion.matches)navigator.vibrate?.(heavy?24:fold?12:9)
}
function contact(f,data){
 const [start,last,,end,reach,,,,]=data
 if(f.time===start-4){
  sound(f.action==='spin'?'spin':'miss',f.x,.668)
  if(f.action!=='grab')effort(f,data[5]>=35)
 }
 const spin=f.action==='spin'
 if(spin&&f.time>13&&f.time<19)return
 const dir=spin&&f.time<=14?-f.face:f.face
 if(f.time<start||f.time>last)return
 let power=data[7],wide=power>=1.82
 if(f.jump&&f.pursuit){
  const a=f.pursuit
  if(a.flight&&a.hp>0&&a.y>.087&&Math.abs(f.y-a.y)<.834&&gap(f,a)<1.56){
   removeFlight(a)
   a.hp-=f.action==='hammer'?48:43;a.cool=52
   f.contact=true;f.connected.add(a);f.pursuit=null
   connect(f);stats.juggles++;response(a,f.action,dir,true,true)
   impact(a.x-.132*dir,ground(a.x)+a.y+1.12,a.z+.179,dir,'heavy')
   release(a,f,false,false,dir,'juggle')
   a.flight.setLinvel(V(dir*6.811,f.action==='hammer'?-6.47:1.07,-1.216),true)
   freeze(14,.045)
   return
  }
 }
 let victims=f.player?enemies():[player]
 for(let a of victims){
  const dx=(a.x-f.x)*dir,dz=Math.abs(a.z-f.z)
  if(f.connected.has(a)||!active(a)||a.invul>0||dx<-.113||dx>(f.link?1.18:reach)||dz>(spin?.798:wide?.604:.486))continue
  if(a.y>.651&&f.action!=='upper'&&f.action!=='lift'||f.y>1.025)continue
  if(f.action==='grab'){
   if(f.link&&a!==f.target)continue
   if(a.y>.01||a.jump||a.vault)continue
   f.target=a;focus=a;f.invul=23
   a.face=-dir;a.vx=a.vz=a.drift=0
   const pair=f.link||(f.takeDown?'slam':'toss')
   if(f.link){
    if(pair!=='butt'&&pair!=='shove')f.linkCycle++
    f.nextClose=stats.hits+3+(stats.specials.length%2)
    stats.specials.push(pair)
   }
   f.linkX=f.x;f.link=null;f.combo=f.chain=0
   act(f,pair);act(a,'caught');a.carry=pair;f.invul=linkLength(pair)+2
   sound('grab',a.x);sound('scrape',f.x,.632);freeze(4,.012)
   a.gripX=a.x;a.gripZ=a.z
   return
  }
  if(f.contact&&!wide)break
  aimPunch(f,a,data,contactZone(f),true)
  f.contact=true;f.connected.add(a)
  strike(f,a,data,dir)
  if(!moves[f.action])return
 }
 if(f.action==='grab'||f.time!==start&&!(spin&&f.time===20)||(!f.player&&!wide))return
 let min=reach+.068,target=null
 for(let a of anchors){
  if(a.loose||Math.abs(a.z-f.z)>a.dz+(f.player&&!f.contact?(wide?.827:.621):wide?.39:.23))continue
  let x=(a.x-f.x)*dir
  if(x<-(f.player&&!f.contact?a.dx+.132:.05)||Math.max(0,x-a.dx)+.47*Math.abs(a.z-f.z)>min+.181)continue
  if(f.y>.51&&a.kind!=='panel')continue
  target=a;min=Math.max(0,x-a.dx)+.47*Math.abs(a.z-f.z)
 }
 if(target&&(!f.contact||min<reach*.64)){
  damage(target,dir,-.19,power)
  if(wide&&f.player)for(const a of anchors){
   if(a===target||a.loose||distTo(a,f.x+dir*.79,f.z)>.649)continue
   damage(a,dir,(a.z-f.z)*.616,power*.97)
  }
  f.contact=true;freeze(spin&&dir!==f.face?2:wide?6:3,wide?.023:.014)
 }
}
function shatterGround(f,radius){
 for(let a of anchors)if(!a.loose&&distTo(a,f.x,f.z)<radius)damage(a,Math.sign(a.x-f.x)||f.face,(a.z-f.z)*.81,2.65)
 dust(f.x,f.z,0,23)
}
function slamMove(f){
 const a=f.target,t=linkTime('slam',f.time)
 if(t<=24){
  const prep=smooth(t/7),up=smooth((t-7)/9),drop=smooth((t-17)/7)
  a.x=mix(a.gripX,f.x+f.face*(.574-.136*up+.586*drop),prep)
  a.z=mix(a.gripZ,f.z+.079,prep)
  a.roll=1.506*smooth((t-8)/15)
  a.y=.837*up-1.253*drop
  if(t===10){sound('throw',f.x);effort(f,true)}
  if(t===17)sound('miss',f.x,.944)
  if(t===24){
   a.hp-=52;connect(f);stats.slams++;response(a,'slam',f.face,true,false)
   release(a,f,false,false,f.face,'slam')
   a.y=-.48
   a.flight.setTranslation(V(a.x,ground(a.x)+.482,a.z),true)
   shatterGround(a,1.471);impact(a.x,ground(a.x)+.183,a.z+.103,f.face,'heavy')
   freeze(18,.054)
  }
 }
 if(t===46)act(f,'idle')
}
function throwMove(f){
 const a=f.target,t=linkTime('toss',f.time)
 if(t<=20){
  const prepare=smooth(t/8),v=smooth((t-7)/13)
  a.x=mix(a.gripX,f.x+f.face*(.57*Math.cos(v*PI)-.221*v),prepare)
  a.z=mix(a.gripZ,f.z+.108,prepare)
  a.roll=-1.526*smooth((t-8)/12)
  a.y=.053*prepare+1.007*Math.sin(v*PI*.805)+.042*v
  if(t===6){sound('throw',f.x);effort(f,true)}
  if(t===20){
   a.hp-=43;connect(f)
   a.cool=38;stats.throws++;a.impactThrow=true
   release(a,f,false,false,-f.face,'toss')
   freeze(7,.036)
  }
 }
 if(t===29){f.face*=-1;act(f,'land');f.time=1}
}
// Select a string at the opener and advance it on confirmed links.
// An interrupted string, miss or late tap starts a new pattern. No input
// is spent or added while the attack is frozen on its contact pose.
const openerCycle=['jab','checkHook','shovel','jab','overcut','checkHook']
// One tap always leads with a hand strike. Extra taps choose the mix.
const strings=['JKJ','JJI','JKK','JJJ','JKI','JJK','JJI','JKI','JJK','JJJ','JKI','JJI']
function remember(f,n){
 act(f,n)
 stats.attacks.push(n)
 if(stats.attacks.length>16)stats.attacks.shift()
}
function autoStrike(f,chain){
 if(!chain||!f.string){
  const turn=f.stringTurn??0
  f.string=strings[turn%strings.length]
  f.stringTurn=turn+1
 }
 return {J:'punch',K:'kick',I:'spin'}[f.string[chain]]
}
// Cycle on touch, or use the fourth key to choose a specific finish.
function flightMove(f,extra,short){
 const index=extra==='attack'?f.finishTurn%3:extra==='punch'?0:f.sequence.endsWith('K')?1:2
 f.finishTurn++
 return flights[index][short?1:0]
}
function canFinish(f){
 return f.target&&active(f.target)&&f.target.hp>7&&gap(f,f.target)<1.52
}
function startAttack(f,key,low=false,dash=false,cmd=null){
 const pick=key==='pickup'
 const keyboard=cmd?cmd.keyboard:keys.device==='keyboard'
 if(pick){key='punch';low=false;dash=false;f.chain=0}
 // A slight course correction should not change the combo target.
 const [x,z]=cmd?.touch?[cmd.x,cmd.z]:axes()
 const dx=cmd?.touch&&Math.abs(x)<=.52?0:x
 let chain=f.chain>0&&f.combo<3?f.combo:0
 if(key==='attack'&&f.jump&&!f.pursuit){
  f.airTurn=(f.airTurn||0)+1
  f.target=choose(Math.sign(dx))||choose()
  if(f.target)f.face=Math.sign(f.target.x-f.x)||f.face
  f.combo=f.chain=0;f.string=null;f.link=null
  const late=f.jump>=25,first=f.airTurn%2
  remember(f,late?(first?'diveHeel':'meteor'):(first?'vaultKnee':'jumpCross'))
  return
 }
 const auto=key==='attack'
 if(auto){
  key=f.pursuit?(f.followKey||'punch'):autoStrike(f,chain)
 }else f.string=null
 f.takeDown=key==='grab'&&low
 if(f.jump&&f.pursuit)f.target=f.pursuit
 else if(chain&&focus&&active(focus)&&gap(f,focus)<1.718&&(focus.x-f.x)*dx>=-.12)f.target=focus
 else f.target=choose(Math.sign(dx))
 // A turn and a kick may arrive on the same tick. The normal target
 // score still penalizes the old rear side until the facing updates.
 if(!f.target&&!chain&&!f.jump&&dx*f.face<0&&(key==='kick'||auto)){
  const ahead=choose(Math.sign(dx),2.22)
  if(ahead&&gap(f,ahead)<1.94&&Math.abs(f.z-ahead.z)<.82)f.target=ahead
 }
 if(f.target){
  if(Math.abs(f.target.x-f.x)>.074)f.face=Math.sign(f.target.x-f.x)
  focus=f.target
 }else if(dx)f.face=Math.sign(dx)
 // A committed step into reach and a kick from the pocket share the
 // same opener. Direction and range are evaluated when the input fires.
 const a=f.target
 const distance=a?gap(f,a):Infinity
 const along=a?(a.x-f.x)*x+(a.z-f.z)*z:0
 const closing=a&&(along>.07||f.vx*(a.x-f.x)+f.vz*(a.z-f.z)>.012)
 const inLane=a&&Math.abs(f.z-a.z)<.82
 const forward=inLane&&closing&&distance<1.94
 const opener=!chain&&!low&&!f.jump&&!pick
 const kneeStart=opener&&key==='kick'&&(forward||distance<=1.22||dash)
 // Read the fight when a strike starts, never when the key was buffered.
 // WASD is pure movement, including while lining up an attack in depth.
 if(keyboard&&!chain&&!f.jump&&!kneeStart){
  const a=f.target,windup=a&&moves[a.action]?.[0]
  const wide=key==='kick'&&(a?gap(a,f)<1.49&&choose(-f.face,1.64):anchors.some(o=>!o.loose&&distTo(o,f.x,f.z)<1.08))
  if(wide)key='spin'
  else if(Math.abs(dx)>.79&&f.runWeight>.56)dash=true
  else if(windup&&windup-a.time>=(key==='punch'?moves.lift[0]:moves.sweep[0])&&gap(f,a)<1.21)low=true
 }
 let n
 if(f.jump>0)n=key==='punch'?'hammer':'air'
 else if(key==='grab'||key==='spin')n=key
 else if(kneeStart)n='knee'
 else if(dash)n=key==='punch'?'rush':'knee'
 else if(low)n=key==='punch'?'lift':'sweep'
 else n=(key==='punch'?['jab','cross','upper']:['snap','drive','heel'])[chain]
 if(chain===1&&cmd?.touch&&f.stringTurn%3!==1){
  if(n==='cross')n='liver'
  if(n==='drive')n='highSnap'
 }
 f.link=null
 if(chain&&key==='spin'&&!low&&!f.jump){
  if(cmd?.touch&&f.stringTurn%4===2)n=f.sequence==='KJ'?'corkscrew':'switchback'
  else n=({JJ:'torrent',JK:'piston',KJ:'ricochet',KK:'pendulum'})[f.sequence]||(f.sequence?.endsWith('K')?'wheel':'backhand')
 }
 if(chain&&key==='grab'&&!low&&!f.jump&&f.target&&gap(f,f.target)<1.421){
  f.link=f.sequence?.endsWith('K')?'butt':'clinch'
  n='grab'
 }
 if((!auto||chain)&&!pick&&!f.jump&&!low&&!dash&&!kneeStart&&(key==='kick'||key==='punch')){
  f.link=contextual(f,key,chain)
  if(f.link)n='grab'
  else if(keyboard&&chain===1&&f.target?.action==='block'){
   n=key==='punch'?'backhand':'wheel'
   key='spin'
  }
 }
 if(n==='jab'&&!chain&&(!auto||!inLane||distance>1.45)){
  f.prop=takeProp(f,pick)
  if(!f.prop&&keyboard&&!f.target)f.prop=takeProp(f,true)
  if(f.prop){
   n='prop';f.tool=plan(objectType(f.prop));stats.pickups.push(f.tool.tag)
   if(f.tool.two)f.invul=Math.max(f.invul,8)
   f.propFrom=f.prop.node.position.clone();f.propRotation=f.prop.node.quaternion.clone()
  }
 }
 // Count only committed unarmed links. A pickup, parry, jump or paired
 // move never spends a variation. Preserve the first straight one-two.
 if(n==='jab'&&!chain){
  f.leadCount=(f.leadCount||0)+1
  const open=openerCycle[(f.leadCount-1)%openerCycle.length]
  if(!f.target||gap(f,f.target)<1.346)n=open
 }
 // A rising follow-up has its own timing. Preserve the rear-hand
 // variation for the next regular punch string.
 if(chain===1&&f.kneeStart&&(n==='cross'||n==='liver')&&
    !(auto&&f.string?.[2]==='I'))n='kneeRise'
 if(chain===1&&f.action==='riposte'&&(n==='cross'||n==='liver'))n='checkHook'
 if(chain===1&&(n==='cross'||n==='liver')){
  f.rearCount=(f.rearCount||0)+1
  const turn=f.rearCount%4
  if(turn===2)n='shovel'
  if(turn===3)n='overcut'
  if(f.action==='shovel'||f.action==='overcut')n='checkHook'
 }
 if(!chain){
  f.sequence=''
  f.kneeStart=n==='knee'
 }
 f.sequence=(f.sequence||'')+(key==='punch'?'J':'K')
 if(!f.link&&chain===2&&!low&&!dash&&!f.jump&&(key==='punch'||key==='kick')){
  n=({JJK:'double',JKJ:'split',JKK:'scissor',KJJ:'hook',KJK:'axe',KKJ:'crush'})[f.sequence]||n
  if(cmd?.touch&&f.stringTurn%3===0)n=key==='punch'?'corkscrew':'switchback'
  // Vary repeated strings with the matching fist or heel finish.
  if(keyboard){
   const variant={JJJ:'torrent',JKJ:'piston',KJK:'ricochet',KKK:'pendulum'}[f.sequence]
   if(variant){
    f.alternate??=new Set()
    if(f.alternate.delete(variant))n=variant
    else f.alternate.add(variant)
   }
  }
 }
 if(f.kneeStart&&n==='crush')n='vaultSmash'
 // Leave the opening three-tap routes intact. Later in the fight, vary
 // confirmed finishes automatically on foes in knockout range.
 const linked=chain===2&&f.branch&&f.connected.has(f.target)&&canFinish(f)&&!f.link
 const extend=linked&&['upper','heel','vaultSmash','crush','hook','axe'].includes(n)
 if(linked&&stats.kos>0&&f.target.hp>14&&f.target.hp<=63&&!buffer.length&&
    (auto||keyboard)&&!low&&!dash&&!f.jump){
  f.finishChance=(f.finishChance||0)+1
  if(f.finishChance%2===1)n=flightMove(f,'attack',false)
 }
 f.combo=n==='knee'?1:n==='kneeRise'||dash||low||key==='grab'||key==='spin'?3:chain+1
 f.chain=0
 if(dash){f.invul=Math.max(5,f.invul);dust(f.x-.28*f.face,f.z,-f.face,7)}
 f.vx=f.vz=0
 remember(f,n)
 f.canExtend=extend&&!arcs[n]
}
const punchSpacing={riposte:1.034,strike:1.031,swing:1.066,checkHook:.897,shovel:.94,overcut:1.094}
function attack(f){
 let data=moves[f.action]
 // Accept a fourth tap during the third wind-up only. After contact
 // a late tap belongs to the usual launcher chase or the next string.
 if(f.canExtend&&f.time<data[0]&&canFinish(f)&&f.target.hp>14&&
    ['punch','kick','attack'].includes(buffer[0]?.name)){
  remember(f,flightMove(f,buffer.shift().name,false))
  return
 }
 const steps=beats[f.action]
 if(steps){
  // Start tracking the next target position during the recoil, never
  // during hit-stop. Each beat has one chance to hit each opponent.
  const beat=steps.find(b=>f.time<=b.data[1])||steps.at(-1)
  if(beat!==f.beat){f.connected.clear();f.contact=false;f.beat=beat}
  data=beat.data
 }
 if(f.action==='prop'){
  const kit=f.tool
  data=kit.data
  if(kit.second&&f.time>=16){
   if(f.time===16)f.connected.clear()
   data=kit.second
  }
  if(f.prop&&f.time===kit.release)dropProp(f,f.contact?kit.two?3.624:4.711:3.182)
 }
 if((f.action==='backhand'||f.action==='wheel')&&f.time>=18){
  if(f.time===18)f.connected.clear()
  data=f.action==='backhand'?secondFist:secondHeel
 }
 if(f.action==='double'&&f.time>=14){
  if(f.time===14)f.connected.clear()
  data=secondKick
 }
 if(f.jump&&f.target&&active(f.target)&&f.time<=data[0]){
  const reach=(f.target.x-f.x)*f.face
  if(skyMoves[f.action]&&reach>0&&reach<1.73){
   move(f,f.face*clamp((reach-f.beat.gap)*.41,-.057,.069),clamp((f.target.z-f.z)*.39,-.051,.051))
  }else if(reach>1&&reach<1.68)move(f,f.face*Math.min(.052,(reach-1)*.22),clamp((f.target.z-f.z)*.42,-.032,.032))
 }
 const lunging=f.action==='rush'||f.action==='knee'
 if(f.action==='rush'&&f.time<=data[0]+3){
  let room=f.target?(f.target.x-f.x)*f.face-.796:2
  move(f,f.face*clamp(room,0,f.contact?.014:.062),0)
 }
 if(f.time<=data[0]&&f.y<=.1&&!f.jump){
  if(f.target&&active(f.target)){
   let x=(f.target.x-f.x)*f.face,z=f.target.z-f.z
   let desired=f.beat?.gap??punchSpacing[f.action]??(f.action==='grab'?.593:lunging?.828:f.action==='cross'?1.126:f.action==='prop'?f.tool.path==='pole'?1.49:f.tool.two?1.211:1.016:f.action==='upper'||f.action==='lift'?.814:f.action==='double'?.997:f.action==='hook'?.871:f.action==='heel'||f.action==='round'?1.109:f.action==='drive'||f.action==='boot'?1.13:f.action==='snap'?1.031:f.action==='jab'?1.04:.967)
   const step=f.action==='knee'&&x>1.079?.108:f.player?.052:.011
   if(x>0&&x<1.944)move(f,f.face*clamp((x-desired)*.33,-step*.64,step),clamp(z*.34,-step,step))
  }else if(f.player)move(f,f.face*(f.action==='knee'?.061:.014),0)
 }
 if(f.target&&active(f.target)&&f.time<data[0])aimPunch(f,f.target,data,contactZone(f))
 contact(f,data)
 if(!moves[f.action])return
 if(f.jump&&f.beat?.next&&f.contact&&f.time>=data[2]&&f.jump<34&&buffer[0]?.name==='attack'){
  const n=f.jump>26?skyMoves[f.beat.next][6]||f.beat.next:f.beat.next
  buffer.shift()
  remember(f,n)
  return
 }
 if(f.player&&!f.jump){
  // A fresh press on the light beat branches out of a two-part finish.
  // Held inputs keep the standard finisher. A whiff cannot be cancelled.
  const windowStart={split:9,scissor:11,backhand:12,wheel:13,double:10}[f.action]
  let extra=buffer[0]?.name
  if(windowStart&&f.time>=windowStart&&f.time<=windowStart+5&&['attack','punch','kick'].includes(extra)&&
     f.target?.hp>0&&f.branch&&active(f.target)&&gap(f,f.target)<1.52){
   buffer.shift()
   const flight=canFinish(f)&&(extra==='attack'||f.action==='split'||
    f.action==='scissor'&&extra==='punch'||f.action==='double'&&extra==='kick')
   remember(f,flight?flightMove(f,extra,true):extra==='punch'?'pistonLift':'pistonHeel')
   return
  }
  const chase=buffer[0]
  if(f.action==='kneeRise'&&chase?.name==='spin'&&f.branch&&f.time>=9&&f.time<=13){
   buffer.shift()
   remember(f,'ricochet')
   return
  }
  if((f.beat?.part==='lift'||f.action==='lift'||f.action==='upper')&&f.time>=data[0]+3&&f.time<=data[0]+15&&f.contact&&chase&&!chase.touch&&['jump','punch','kick'].includes(chase.name)){
   const a=[...f.connected].find(a=>a.flight&&a.hp>0)
   if(a){
    // The queued strike is the follow-up itself. Leave it
    // pending through takeoff, then spend it once in the air.
    if(chase.name!=='jump')chase.lifetime=Math.max(chase.lifetime,5)
    else buffer.shift()
    f.followKey=f.action==='kneeRise'&&f.string?.[2]==='K'?'kick':'punch'
    f.pursuit=a;f.chain=f.combo=0
    act(f,'jump');f.jump=3;f.airX=f.face*.083;f.airZ=0;f.vy=0
    f.invul=8;sound('miss',f.x,.57);dust(f.x,f.z,-f.face)
    return
   }
  }
  // Jump-cancel a landed jab or kick. A buffered follow-up now belongs
  // to the aerial route, and a missed swing still has normal recovery.
  if(chase?.name==='jump'&&f.contact&&f.combo<3&&f.time>=data[1]+1){
   f.combo=f.chain=0;act(f,'idle');playerIdle(f);return
  }
  if(f.time>=data[2]-2&&held.has('guard')&&f.contact){act(f,'block');return}
  let next=buffer[0]
  if(f.time>=data[2]&&f.combo<3&&f.contact&&(!f.target||f.target.hp>0||choose())){
   let key=next?.name||(held.has('kick')?'kick':held.has('punch')?'punch':null)
   if(key==='attack'||key==='kick'||key==='punch'||key==='spin'||key==='grab'){
    if(next)buffer.shift()
    f.chain=1
    startAttack(f,key,next?.low,false,next);return
   }
  }

 }
 if(f.time>=data[3]&&!f.jump){
  if(f.player){
   f.chain=f.contact&&f.combo<3?16:0
   if(!f.chain)f.combo=0
  }else f.cool=Math.round(rand(24,48))
  act(f,'idle')
 }
}
// Sweep the walkable plane in two axes. Desk bays have an open aisle along their front.
function move(f,dx,dz){
 const x0=f.x,z0=f.z
 const left=f.player?span*round-(round?3.316:5.03):round===0?-7.81:span*round-4.62,right=f.player?(cleared?span*round+5.15:span*round+3.617):endX-.737
 f.x=clamp(f.x+dx,Math.min(f.x,left),Math.max(f.x,right))
 if(round===7&&elevator.state!=='open'){
  if(elevator.state!=='waiting')f.x=clamp(f.x,liftX-3.385,liftX+3.387)
  else if(f.player)f.x=Math.min(liftX+3.387,f.x)
 }
 const back=onStairs(f.x)||Math.abs(f.x-liftX)<4.053?-1.785:-3.208
 f.z=clamp(f.z+dz,back,2.061)
 if(f.vault||f.action==='leap')return
 for(let a of anchors){
  if(f.jump&&f.y>.78&&(a.kind==='chair'||a.kind==='desk'))continue
  if(f.pursuit&&f.y>.353&&!a.loose&&distTo(a,f.x,f.z)<.193){damage(a,f.face,0,2.23);continue}
  if(a.loose||Math.abs(f.x-a.x)>a.dx+.237||Math.abs(f.z-a.z)>a.dz+.237)continue
  const r=a.kind==='chair'?.133:.181
  let w=a.dx+r,d=a.dz+r
  if(Math.abs(f.x-a.x)>=w||Math.abs(f.z-a.z)>=d)continue
  if((f.action==='slide'||f.player&&cleared||!f.player&&Math.abs(f.vx)>.01)&&a.kind==='chair'){damage(a,f.face,0,1);continue}
  if(Math.abs(z0-a.z)>=d-.0001||Math.abs(x0-a.x)<w-.0001&&d-Math.abs(f.z-a.z)<w-Math.abs(f.x-a.x)){
   f.z=a.z+Math.sign(z0-a.z||1)*d
  }else f.x=a.x+Math.sign(x0-a.x||1)*w
 }
}
function walk(f,x,z,rate){
 let len=Math.hypot(x,z)
 let reverse=f.vx*x+f.vz*z<-.006
 let k=f.player?reverse?.596:.388:.263
 f.runWeight=mix(f.runWeight,f.rushing?1:0,.163)
 f.vx=mix(f.vx,x*rate,k);f.vz=mix(f.vz,z*rate,k)
 if(len===0){f.vx*=.62;f.vz*=.62}
 let a=f.x,b=f.z
 move(f,f.vx,f.vz)
 if(f.player&&Math.abs(x)>.5&&z===0&&Math.abs(f.x-a)<.002){
  if(cleared||f.z>.61||f.x<round*span-2.34){
   const prior=f.z
   move(f,0,.044)
   if(cleared&&Math.abs(prior-f.z)<.006)for(const obstacle of anchors)if(!obstacle.loose&&distTo(obstacle,f.x,f.z)<.247)damage(obstacle,f.face,0,1.062)
  }
 }
 let dist=Math.hypot(f.x-a,f.z-b)
 // Blend into a complete walk even on partial stick travel. Stride
 // phase already accounts for speed. Blending with guard causes skating.
 const moving=smooth((dist-.0007)/.006)
 f.speed=mix(f.speed,moving,moving>f.speed?.315:.285)
 if(dist<.001)return
 let kDir=f.speed<.34?1:.356
 f.walkX=mix(f.walkX,(f.x-a)*f.face/dist,kDir)
 f.walkZ=mix(f.walkZ,(f.z-b)/dist,kDir)
 let old=f.stride
 f.cycle=onStairs(f.x)?mix(1.322,1.982,f.runWeight):mix(1.408,2.009,f.runWeight)*f.rig.size
 f.stride+=dist/f.cycle
 if(Math.floor(old*2)!==Math.floor(f.stride*2)){
  sound('foot',f.x,f.player?.61:.313)
  if(f.player&&f.runWeight>.72)dust(f.x-.23*f.face,f.z,-f.face,3)
 }
}
// Cover a single telegraphed frontal blow in neutral. Movement wins
// over the assist. Keep a late punch buffered through the hand catch.
function cover(f){
 if(f.action==='block')return f.time<20
 if(f.lagGuard>0)return false
 const threat=cast.find(a=>{
  const data=moves[a.action]
  if(a.player||!data||a.target!==f||a.connected.has(f))return false
  const until=data[0]-a.time,dx=(a.x-f.x)*f.face
  return until>0&&until<=13&&dx>=0&&dx<data[4]+.08&&Math.abs(a.z-f.z)<.48
 })
 if(!threat)return false
 f.lagGuard=96
 f.vx=f.vz=0
 act(f,'block');f.covering=threat
 return true
}
function playerIdle(f){
 let [x,z]=axes()
 if((keys.device==='keyboard'||keys.device==='touch'&&!pad.stick)&&!x&&!z){
  const a=f.covering
  const catching=a&&incoming(a)&&a.time>=moves[a.action][0]-5&&['punch','kick','attack'].includes(buffer[0]?.name)
  if((!buffer.length||catching)&&cover(f))return
 }
 if(held.has('guard')){
  if(f.action!=='block')act(f,'block')
  const a=choose()
  if(a)f.face=Math.sign(a.x-f.x)||f.face
  else if(x)f.face=Math.sign(x)
  const prior=f.z
  move(f,x*.014,z*.014)
  if(Math.abs(prior-f.z)>.0003){
   const old=f.guardTravel||0
   f.guardTravel=old+Math.abs(prior-f.z)
   if(Math.floor(old*2.61)!==Math.floor(f.guardTravel*2.61))sound('scrape',f.x,.44)
  }else f.guardTravel=0
  return
 }
 if(f.action==='block')act(f,'idle')
 let cmd=buffer.shift()
 if(cmd){
  if(cmd.name==='weave'){
   f.stepDir=cmd.face;f.invul=12;act(f,'weave')
   f.vx=f.vz=0;sound('miss',f.x,.51)
  }else if(cmd.name==='slide'){
   f.face=cmd.face;f.invul=15;act(f,'slide');sound('miss',f.x,.76)
  }else if(cmd.name==='jump'){
   f.combo=f.chain=0;act(f,'jump');f.jump=1;f.airX=x*.047;f.airZ=z*.037;f.vy=0
   if(x)f.face=Math.sign(x)
   sound('foot',f.x,.59)
  }else startAttack(f,cmd.name,cmd.low,false,cmd)
  return
 }
 if(x){f.face=Math.sign(x);if(f.chain&&focus&&x*(focus.x-f.x)<-.1)f.chain=0}
 else{
  let a=choose(0,1.61)
  if(a&&Math.abs(a.x-f.x)>.15)f.face=Math.sign(a.x-f.x)
 }
 f.runTime=Math.abs(x)>.66&&f.vx*x>=0?f.runTime+1:0
 f.rushing=f.runTime>11&&!onStairs(f.x)&&!choose(Math.sign(x),1.559)
 walk(f,x,z,(onStairs(f.x)?.044:.049)+.023*f.runWeight)
}


function enemyIdle(f){
 const x=player.x-f.x,z=player.z-f.z,dx=Math.abs(x),dz=Math.abs(z)
 const dir=Math.sign(x)||1
 if(dx>.132)f.face=dir
 if(round===7&&elevator.state==='waiting'&&player.x<liftX-3.312)return
 if(f.wait&&player.x<round*span-1.89&&roundTime<131&&gap(f,player)>2.12)return
 f.wait=false
 if(roundTime<f.arrive&&gap(f,player)>1.47)return
 if(f.vault){
  act(f,'leap');f.fromX=f.x;f.fromZ=f.z
  f.endX=f.x-1.27;f.endZ=1.39
  return
 }
 if(!active(player)){
  walk(f,0,0,.022);return
 }
 let competing=enemies().filter(a=>a!==f&&Math.sign(a.x-player.x)===-dir&&gap(a,player)<gap(f,player)-.07&&!a.vault)
 let closest=!competing.length
 const want=closest?.896:1.647+(Math.round(f.seed)%3)*.28
 if((f.style==='technical'||f.name==='boss'||f.name==='pink')&&f.lagGuard<=0&&f.cool<14&&closest&&dx<1.357&&dz<.383&&
   player.face===-f.face&&player.time<4&&(player.action==='snap'||player.action==='jab'||player.action==='checkHook')){
  f.lagGuard=f.name==='boss'?76:135;act(f,'block');return
 }
 if(f.cool<=0&&nextStrike<=0&&dx<1.067&&dz<.388&&closest&&player.invul<11){
  let big=f.style==='power'
  const cycle=attacks[f.name==='boss'?'boss':f.style]
  let action=cycle[f.alt%cycle.length]
  act(f,action);f.target=player;f.alt++
  f.vx=f.vz=0
  nextStrike=(big?55:46)-Math.min(12,round*3)
  return
 }
 let lane=clamp(player.z+(closest?0:(f.seed>3?.52:-.53)),-1.18,1.906)
 for(let a of anchors){
  if(a.loose||a.z+a.dz<Math.min(-.24,player.z-.221)||a.z-a.dz>1.87)continue
  let side=(a.x-f.x)*dir
  if(side< -a.dx-.124||side>dx+a.dx-.155)continue
  if(Math.abs(a.z-lane)<a.dz+.194||Math.abs(a.z-f.z)<a.dz+.164)lane=Math.max(lane,Math.min(1.984,a.z+a.dz+.248))
 }
 // Round a desk end before matching the target depth.
 if(closest&&dx<1.18&&dz>.33)lane=clamp(player.z,-3.207,1.90)
 let steer=lane-f.z
 let mx=dx>want+.055?dir:dx<want-.19&&(!closest||dx<.57)?-dir:0
 let mz=clamp(steer*6,-1,1)
 if(Math.abs(steer)<.045)mz=0
 if(closest&&dx>.67&&dz>.355&&dx<1.23)mx=dir*.52
 if((dx>1.12||dz>.32)&&closest&&(f.lag>18||player.z<-.63&&f.life%85===0)){
  for(let a of anchors)if(!a.loose&&distTo(a,f.x,f.z)<.258){damage(a,dir,.25,2);break}
  f.lag=0
 }
 let speed=(f.style==='power'?.024:f.style==='quick'?.032:.027)+.0023*Math.min(5,round)+(f.name==='boss'&&f.hp<85?.009:0)
 f.rushing=dx>3.94
 let l=Math.hypot(mx,mz)||1
 let bx=f.x,bz=f.z
 walk(f,mx/l,mz/l,speed*(f.rushing?1.48:1))
 if(Math.hypot(f.x-bx,f.z-bz)<.003&&(mx||mz))f.lag++
 else f.lag=0
}
function floorRoll(f){
 return PI*.5+Math.atan(ground(f.x+.503)-ground(f.x-.503))*f.face
}
function thrown(f){
 let body=f.flight,p=body.translation(),v=body.linvel(),s=f.rig.size
 if(f.player){
  const bound=span*round+3.77*f.slideDir
  const margin=(bound-p.x)*f.slideDir
  if(margin<1.64&&v.x*f.slideDir>0){
   v.x=f.slideDir*Math.min(Math.max(margin*3.7,0),Math.abs(v.x))
   body.setLinvel(v,true)
  }
 }
 // The capsule is shorter than a fully horizontal pose. Reserve room
 // for the head and shoes as the fighter turns across the cabin.
 const clearance=3.574-.893*s*Math.abs(Math.sin(f.roll))
 if(round===7&&elevator.state!=='open'&&elevator.state!=='waiting'&&Math.abs(p.x-liftX)>clearance){
  const side=Math.sign(p.x-liftX)
  p.x=liftX+side*clearance
  body.setTranslation(p,true)
  if(v.x*side>0){
   if(Math.abs(v.x)>2.73){sound('clack',p.x,.76);shake=Math.max(shake,.013)}
   v.x*=-.318;body.setLinvel(v,true)
  }
 }
 f.x=p.x;f.z=p.z
 p.y-=ground(p.x)
 let t=smooth(f.time/f.rollTime)
 f.roll=mix(f.throwStart,floorRoll(f)+.122*Math.sin(f.time*.064),t)
 f.y=Math.max(p.y-.95*s,.18-.95*s,.11-.95*s+Math.abs(Math.cos(f.roll))*.829*s)
 // The rapidly moving fighter loads the structure before it releases.
 for(let a of anchors){
  if(a.loose||distTo(a,p.x,p.z)>(f.spiked?.971:.753)||f.slideDir*(a.x-p.x)<-.184)continue
  if(p.y>((a.kind==='panel'||a.kind==='glass')?2.49:1.464))continue
  if(Math.abs(v.x)>1.37)damage(a,f.slideDir,v.z,2.51)
 }
 for(let a of enemies()){
  if(f.collided.has(a)||a===player||a.vault||gap(f,a)>.93||p.y>2||Math.abs(v.x)<2.713)continue
  if(f.slideDir*(a.x-f.x)<.122)continue
  f.collided.add(a);a.hp-=19
  if(a.hp<=0)release(a,{face:f.slideDir,z:f.z},false,true)
  else{act(a,'stagger');a.drift=.046*f.slideDir}
  response(a,'clash',f.slideDir,false,false,.693);impact(a.x,ground(a.x)+a.y+1.11,a.z+.11,f.slideDir,'hit')
 }
 if((f.time>(f.spiked?9:17)&&p.y<.328&&v.y<1.91)||f.time>=96){
  removeFlight(f)
  f.roll=floorRoll(f)
  f.y=.163-.95*s
  if(f.player||f.hp>0){f.z=clamp(f.z,-2.989,2.061);f.x=clamp(f.x,Math.max(-7.79,span*round-4.13),Math.min(endX-.773,span*round+3.954))}
  if(f.impactThrow){
   f.impactThrow=false;response(f,'toss',f.slideDir,true,false);freeze(15,.036)
   impact(f.x,ground(f.x)+.23,f.z+.17,f.slideDir,'heavy')
  }
  if(f.spiked)shatterGround(f,1.276)
  act(f,'floor')
  dust(f.x,f.z,f.slideDir,14)
  sound('land',f.x,.902);shake=Math.max(shake,.022)
  if(f.player&&f.hp<=0)defeat=90
 }
}
function secondary(f){
 // Inertia from displacement, not key state. The cloth continues through a stop.
 let vx=f.x-f.lastX,vz=f.z-f.lastZ,ax=(vx-f.dx)*f.face,az=vz-f.dz
 const contact=(f.action==='prop'?f.tool.data[0]:moves[f.action]?.[0])===f.time
 const side=clamp(ax*3.5+az*4,-.487,.487)
 f.torque=mix(f.torque,clamp(-side*.28+(f.speed?Math.sin(f.stride*PI*2)*.073:0),-.149,.149),.201)
 f.sideV=(f.sideV-side*.54-f.tieSide*.135)*.771
 f.tieSide=clamp(f.tieSide+f.sideV,-.665,.665)
 const air=f.flight?.32:f.jump?.193:0
 f.liftV=(f.liftV+(air-f.tieLift)*.117+Math.abs(side)*.223+(contact?.105:0))*.794
 f.tieLift=clamp(f.tieLift+f.liftV,-.053,.758)
 let who=f.player?focus:player
 let gaze=who&&active(who)&&gap(f,who)<3.5?Math.atan2(f.z-who.z,Math.abs(f.x-who.x)+.16):0
 f.look=mix(f.look,clamp(gaze,-.383,.383),.182)
 f.lastX=f.x;f.lastZ=f.z;f.dx=vx;f.dz=vz
 settle(f)
 if(f.trace){
  const pt=f.rig.head.localToWorld(V(.024*(f.bendSide||1),-.055,.125))
  cheekHit(pt,f.trace.d,f.trace.heavy,f.wear)
  f.trace=null
 }
 if(f.prop){
  carry(f)
  if(f.contact&&f.time>=f.tool.data[0])objectContact(f)
 }
}
function update(f){
 f.life++;f.time++;f.cool--;f.lagGuard--;f.invul--;f.chain--
 f.swing=mix(f.swing,Math.sin(f.life*.16)*.019+Math.abs(f.vx)*1.68+Math.abs(f.drift)*3,.2)
 let state=f.action
 if(state==='land'&&f.time>=6&&buffer.length){act(f,'idle');playerIdle(f);return}
 if(state==='clinch'||state==='butt'||state==='shove'){clinchMove(f);return}
 if(state==='slam'){slamMove(f);return}
 if(state==='toss'){throwMove(f);return}
 if(state==='caught')return
 if(state==='thrown'){thrown(f);return}
 if(!f.player&&state==='block'){
  if(f.time>20||gap(f,player)>1.72){act(f,'idle');f.cool=0}
  return
 }
 if(state==='floor'){
  if(f.time<12){f.roll=floorRoll(f)-.07*Math.sin(f.time*.27);f.y=.17-.95*f.rig.size+.056*Math.sin(f.time*.27)}
  if(f.time>(f.player?31:42)&&f.hp>0){
   act(f,'getup');f.invul=38;f.cool=45
  }
  return
 }
 if(state==='getup'){
  let u=smooth(f.time/13)
  f.roll=floorRoll(f)*(1-u)
  f.y=(.163-.95*f.rig.size)*(1-u)+.164*Math.sin(u*PI)
  if(f.time>=14)move(f,0,0)
 }
 if(f.drift){
  move(f,f.drift,0);f.drift*=.84
  if(Math.abs(f.drift)<.001)f.drift=0
 }
 if(f.jump){
  const [x,z]=axes()
  f.jump++
  if(f.jump>=5){
   if(f.jump===5)f.vy=.104
   f.y+=f.vy;f.vy-=.00562
   if(f.pursuit?.flight){
    f.airX=clamp((f.pursuit.x-f.x-f.face*.897)*.281+f.face*.057,-.087,.087)
    f.airZ=clamp((f.pursuit.z-f.z)*.226,-.042,.042)
   }else{
    const closing=skyMoves[state]&&f.target&&active(f.target)&&gap(f,f.target)<1.21
    f.airX=closing?f.airX*.57:mix(f.airX,x*.054,.115)
    f.airZ=closing?f.airZ*.57:mix(f.airZ,z*.046,.113)
   }
   if(f.y<.792&&f.vy<0&&f.y-f.vy>=.792){
    for(let a of anchors)if(!a.loose&&distTo(a,f.x,f.z)<.118&&(a.kind==='chair'||a.kind==='desk')){
     damage(a,f.face,f.airZ*13,1.67);freeze(4,.016)
    }
   }
   move(f,f.airX,f.airZ)
   if(f.y<=0){
    f.pursuit=null;f.y=f.jump=0;act(f,'land');dust(f.x,f.z,0,10);sound('foot',f.x,.95);return
   }
   if(state==='jump'&&buffer.length>0&&['punch','kick','attack'].includes(buffer[0].name)){
    const a=buffer.shift();startAttack(f,a.name,false,false,a);return
   }
  }
  if(state!=='air'&&state!=='hammer'&&!skyMoves[state])return
 }
 if(state==='leap'){
  let t=clamp(f.time/45)
  f.y=4*t*(1-t)*1.491
  f.x=mix(f.fromX,f.endX,smooth(t))
  f.z=mix(f.fromZ,f.endZ,smooth(t))
  if(f.time===45){sound('land',f.x,.588);f.vault=false}
 }else if(state==='weave'){
  move(f,0,f.stepDir*.103*Math.sin(PI*f.time/17))
  if(f.time===4)dust(f.x,f.z,0,4)
  if(f.time>=11&&buffer[0]&&['kick','punch','spin','grab'].includes(buffer[0].name)){
   const a=buffer.shift()
   startAttack(f,a.name,false,false,a);return
  }
 }else if(state==='slide'){
  if(f.time===4)dust(f.x,f.z,-f.face)
  if(f.time>3&&f.time<19&&['punch','kick','attack'].includes(buffer[0]?.name)){const a=buffer.shift();startAttack(f,a.name,false,true,a);return}
  move(f,f.face*.114*Math.sin(PI*f.time/22),0)
 }
 else if(moves[state]){attack(f);return}
 else if(state==='idle'||state==='block'){
  if(f.player)playerIdle(f)
  else enemyIdle(f)
  return
 }
 if(f.time>=durations[state])act(f,'idle')
}
function spaceOut(){
 const a=cast.filter(f=>active(f)&&!f.vault&&f.y<.297&&f.action!=='slide'&&f.action!=='weave')
 for(let i=0;i<a.length;i++)for(let j=i+1;j<a.length;j++){
  let u=a[i],v=a[j],dx=v.x-u.x,dz=v.z-u.z
  let len=Math.hypot(dx,dz)
  // Preserve the entry distance of throws and knees. Upright boxers
  // need room for folded elbows even if both are attacking at once.
  const boxing=u.player&&(u.aim||v.aim||incoming(v)||u.action==='riposte'||u.action==='block')&&
   !['grab','knee','butt','slam','clinch','toss','shove'].includes(u.action)
  const sep=u.player?(boxing?.713:.587):.755
  if(len>sep)continue
  let amount=(sep-len)*.38
  let q=dx/(len||1),r=dz/(len||1)
  if(len<.001)q=1
  if(boxing&&moves[u.action]&&moves[v.action]){
   amount=Math.min(amount,.023)
   move(u,-amount*q,-amount*r);move(v,amount*q,amount*r);continue
  }
  if(!moves[u.action])move(u,-amount*q,-amount*r)
  if(!moves[v.action])move(v,amount*q,amount*r)
 }
}
export function tick(){
 if(keys.reset){restart();return}
 if(keys.pause)return
 health(player.hp)
 if(!keys.start){for(let f of cast){f.life++;f.time++;settle(f)}return}
 zoom=mix(zoom,impulse,impulse>zoom?.51:.214)
 impulse*=stop>0?(impulse>.06?.985:.964):.731
 hitAge++
 for(const f of cast)advanceHit(f,stop)
 updateEffects(stop>0?.363:1)
 if(stop>0){stop--;return}
 if(defeat>0&&--defeat===0){restart(true);return}
 frame++;roundTime++;nextStrike--;quiet++
 if(keys.training){player.hp=100;for(let a of cast)if(!a.player)a.cool=100}
 if(quiet>315&&player.hp>0&&player.hp<100&&frame%18===0)player.hp++
 if(round===7)liftTick()
 physics(cast)
 for(let f of cast)if(f.player||f.action!=='floor'||f.time<50||f.hp>0)update(f)
 spaceOut();alignHands(cast,moves);age()
 for(const f of cast)if(!f.aim?.victim&&(f.action!=='floor'||f.time<14))secondary(f)
 for(const f of cast)if(f.aim?.victim){lockContact(f);secondary(f)}
 if(contacts.length)paintContacts()
 if(pending&&(roundTime>pending.delay+28||player.x>round*span-.596&&roundTime>pending.delay*.67||enemies().length===0)){
  const {color,z}=pending
  const extra=fighter(color,Math.max(-6.51,camX-6.29),z,38)
  extra.arrive=roundTime;extra.entry=true;pending=null
 }
 const living=cast.filter(f=>!f.player&&f.hp>0).length
 if(!cleared&&wave.length&&!pending&&living<=1){
  delayWave++
  if(delayWave>36||!living){
   let side=player.x>span*round+.731?-1:1
   if(route[round]==='stairs')side=1
   const a=fighter(wave.shift(),clamp(camX+side*5.966,-6.8,endX-.781),1.528,37)
   a.arrive=roundTime;delayWave=0
  }
 }else delayWave=0
 if(!cleared&&!pending&&!wave.length&&cast.every(f=>f.player||f.hp<=0&&!f.impactThrow)&&(round!==7||elevator.state==='open')){
  if(keys.training){if(cast.every(f=>f.player||f.action==='floor'&&f.time>=12))restart(true,0);return}
  cleared=true
  if(round===rounds.length-1){won=player.finished=true;player.endTime=player.life+24}
 }
 if(cleared&&!won&&player.x>span*round+3.227)begin(round+1)
 // Track the projected span of the current fight. Wait for approaching
 // workers to be in the arena before trading close detail for coverage.
 const px=player.x-.32*player.z,cx=round*span
 let left=px,right=px,nearby=0
 for(const a of cast){
  if(a.player||a.hp<=0&&!a.flight||a.wait&&a.x-px>4.6)continue
  const x=a.x-.32*a.z,d=Math.abs(x-px)
  if(d>6.29)continue
  const weight=1-smooth((d-4.86)/1.43)
  const pos=mix(px,x,weight)
  left=Math.min(pos,left);right=Math.max(pos,right)
  nearby+=weight
 }
 const duel=clamp((nearby-1)/2)
 const group=(right+left)/2
 const inCar=round===7&&elevator.state!=='waiting'&&elevator.state!=='open'
 let targetPull=clamp(1-width/(right-left+2.363),0,.18)
 targetPull=Math.max(targetPull,duel*.076,inCar?.063:0)
 if(pad.panel)targetPull=Math.min(.113,targetPull)
 let mid=px+clamp((group-px)*(.47+.24*duel),-1.3,1.3)
 let path=cleared||px<cx-1.948
 mid+=path?.584:player.face*.109
 if(inCar&&!pad.panel)mid=mix(mid,liftX,.44)
 const view=width/(1-pull)
 const center=pad.panel?clamp(mid,px-view*.244,px+view*.244):mid
 const aim=clamp(center,-4.7,last*span+3.45)
 let dist=aim-camX
 if(Math.abs(dist)<.061)dist=0
 panSpeed=clamp(panSpeed*.68+dist*.039,-.121,.121)
 camX+=panSpeed
 pull=mix(pull,reducedMotion.matches?0:targetPull,pull<targetPull?.047:.022)
 camY=mix(camY,ground(player.x)-Math.max(0,player.z-.77)*.412+Math.max(0,-player.z-.64)*.355,onStairs(player.x)?.247:round===7?.139:.096)
 // Follow a launched opponent a fraction of the way to the scenery.
 let flight=focus?.flight&&focus.time<68?focus:null
 const target=flight?clamp((flight.x-player.x)*.173,-.423,.423)*smooth((68-flight.time)/21):0
 lookAhead=mix(lookAhead,target,flight?.107:.055)
 shake*=.711;listen(camX+lookAhead)
}
let worldStats=null
export function draw(intro=0,lobby=false,opening=lobby?1:0){
 positionLift()
 for(let f of cast){
  f.rig.base.visible=Math.abs(f.x-camX)<8.41
  if(f.rig.base.visible&&(f.action!=='floor'||!f.resting||f.time<=15)){
   f.rig.present(f)
   f.resting=f.action==='floor'&&f.time>=15
  }
 }
 showHits(cast,stop)
 paintEffects()
 if(pad.active)mobileHint(won&&player.action==='idle')
 // Separate the lead feet in the cover shot. Never move the colliders,
 // and finish bringing the opponent in before the earliest jab connects.
 const rival=opening&&cast[1].rig.base
 if(rival){
  const step=lobby?1:clamp((opening-.83)/.17)
  rival.position.set(cast[1].x+.218*step,rival.position.y,cast[1].z-.159*step)
 }
 if(lobby)render(0,0,0,true,intro)
 else render(camX+lookAhead+shake*Math.cos(frame*2.99),camY+shake*.45*Math.sin(frame*1.9),zoom-pull+intro,false,frame,opening,comboReadout())
 if(rival)rival.position.set(cast[1].x,rival.position.y,cast[1].z)
 for(const f of cast)f.rig.release()
 if(DEV)worldStats=metrics()
 if(keys.scene==='play')paintHealth()
}
// Sample the matrices submitted for rendering. Querying localToWorld here
// would recalculate the live simulation pose and hide dropped walk frames.
export function presentation(){
 const {base,body,limbs}=player.rig
 const pos=o=>V().setFromMatrixPosition(o.matrixWorld).toArray()
 return {root:pos(base),feet:limbs.map(l=>pos(l.foot)),chest:body.matrixWorld.elements.slice(0,11),speed:player.speed,stride:player.stride}
}
export function acting(){
 return cast.map(f=>{
  const {head,body,limbs}=f.rig
  const vec=o=>o.toArray().slice(0,3).map(v=>+v.toFixed(3))
  return {
   zone:f.impactZone,age:f.life-f.impactAt,posture:f.displayPose?.slice(0,5),head:vec(head.rotation),chest:vec(body.rotation),
   chin:vec(head.localToWorld(V(0,-.086,.104))),gut:vec(body.localToWorld(V(0,.186,.154))),
   hands:limbs.map(l=>vec(l.fist.localToWorld(V(0,.087,0)))),
   feet:limbs.map(l=>vec(l.foot.localToWorld(V(0,-.049,.118))))
  }
 })
}
export function sampleJoints(){
 const f=player,{base,limbs,head}=f.rig
 f.rig.animate(f)
 base.updateWorldMatrix(true,true)
 const pts=[head.getWorldPosition(V())]
 for(let {foot,fist,arm,leg} of (f.face===1?limbs:[limbs[1],limbs[0]])){
  const space=foot.parent.matrixWorld
  pts.push(leg.joint.clone().applyMatrix4(space),foot.getWorldPosition(V()),arm.joint.clone().applyMatrix4(space),fist.getWorldPosition(V()))
 }
 return pts.map(p=>p.toArray())
}
export function status(){
 return {meter:meter(),combo:comboReadout(),frame,pull,carry:player.prop?[player.tool.tag,player.tool.path,...player.prop.node.position.toArray()]:null,wear:cast.map(f=>f.wear||0),flashes:cast.filter(flashing).length,scans:cast.filter(showingBones).length,round,room:route[round],lift:{...elevator},ground:ground(player.x),roundTime,stop,cleared,won,defeat,camX,camY,stats,physics:debris(),...(worldStats||metrics()),cast:cast.map(f=>[f.name,+f.x.toFixed(3),+f.z.toFixed(3),+f.y.toFixed(3),f.face,f.hp,f.action,f.time,f.cool])}
}


// One kinematic cabin. The middle landing admits two more riders. Both
// door pairs finish moving before the platform can change elevation.
function liftTick(){
 const e=elevator,previous=e.y,t=++e.t
 const beginState=(name,cue)=>{e.t=0;e.state=name;if(cue)sound(cue,liftX)}
 switch(e.state){
  case 'waiting':
   if(player.x>liftX-2.873)beginState('close','slideDoor')
   break
  case 'close':
   e.side=smooth(t/28)
   if(t>=28)beginState('depart','motor')
   break
  case 'depart':case 'down':{
   const lower=e.state==='down'
   e.y=-drop*(1+(+lower+smooth(t/123))*.5)
   if(t===108)sound('chime',liftX)
   if(t>=123)beginState(lower?'landing':'arrive','slideDoor')
   break
  }
  case 'arrive':
   e.door=smooth(t/26)
   if(t===22){
    for(let i of [-1,1]){
     const f=fighter(i>0?'mustard':'wine',liftX+i*.607,-1.768,i>0?83:44)
     f.arrive=roundTime
    }
   }
   if(t>92)beginState('departing','slideDoor')
   break
  case 'departing':
   e.door=1-smooth(t/26)
   if(t>=26)beginState('down','motor')
   break
  case 'landing':
   if(cast.every(f=>f.player||f.hp<=0&&!f.impactThrow))beginState('exit','slideDoor')
   break
  case 'exit':
   e.exit=smooth(t/31)
   if(t>=31)beginState('open','chime')
 }
 e.delta=e.y-previous
 // Resting rigs no longer solve joints. Keep their root in the local
 // frame of the car, including when several ticks precede a draw.
 if(e.delta)for(const f of cast){
  if(f.action==='floor'&&f.time>=14&&Math.abs(f.x-liftX)<span/2)f.rig.base.position.y+=e.delta
 }
}


// Automatic links consume confirmed hits. A missed grab leaves the next
// opportunity armed. Explicit directional specials always win.
function contextual(f,key,chain){
 const a=f.target
 if(!a||!active(a)||a.jump||a.vault||a.invul>0||Math.abs(f.z-a.z)>.524||gap(f,a)>1.34||Math.abs(ground(f.x)-ground(a.x))>.21)return null
 if(stats.hits+1>=f.nextHead)return 'butt'
 const inside=gap(f,a)<.93&&stats.hits>=3
 if(stats.hits+1+(inside?1:0)<f.nextClose||f.nextHead<=stats.hits+2)return null
 let wall=null,near=1.158
 for(const prop of anchors){
  if(prop.loose||!['panel','glass','fridge','cabinet','rack','copier'].includes(prop.kind))continue
  const d=(prop.x-a.x)*f.face-prop.dx
  if(d<-.14||d>near||Math.abs(a.z-prop.z)>prop.dz+.239)continue
  near=d;wall=prop
 }
 const door=round===7&&elevator.state!=='open'&&elevator.state!=='waiting'&&((a.x-liftX)*f.face>1.956)
 if(door||wall){f.barrier=wall;f.wallDist=wall?near:3.322-(a.x-liftX)*f.face;return 'shove'}
 return ['toss','clinch','slam','toss'][f.linkCycle%4]
}
function clinchMove(f){
 const t=linkTime(f.action,f.time),a=f.target,d=f.face,bump=f.action==='butt',shove=f.action==='shove'
 const last=shove?20:bump?14:28
 if(t<=last){
  const close=smooth(t/9)
  let x=.713,y=0
  if(bump){
   x=.754-.178*smooth((t-5)/9)
  }else if(shove){
   const drive=smooth((t-6)/14)
   const delta=clamp(f.wallDist-.131,.013,1.201)
   move(f,d*clamp((f.linkX+d*delta*drive-f.x)*d,0,.159),0)
   x=.571+.236*drive
  }else{
   x=.819-.328*smooth(t/12)+.067*smooth((t-14)/6)+.313*smooth((t-21)/7)
   y=.122*smooth((t-10)/5)*(1-smooth((t-16)/6))
  }
  a.x=mix(a.gripX,f.x+d*x,close);a.z=mix(a.gripZ,f.z-.032,close);a.y=y
  if(f.time===(bump?19:shove?23:34)){sound('miss',f.x,.853);effort(f,true)}
  if(f.time===9)sound('cloth',f.x,.91)
  if(!bump&&!shove&&t===14){
   a.hp=Math.max(1,a.hp-18);connect(f)
   impact(a.x-.132*d,ground(a.x)+1.119,a.z+.171,d,'hit',2)
   freeze(9,.021);response(a,'knee',d,false,false,.82)
  }
  if(t===last){
   connect(f)
   if(bump){stats.headbutts++;f.nextHead=stats.hits+8}
   a.hp-=shove?58:bump?57:42
   if(shove&&f.barrier&&!f.barrier.loose)damage(f.barrier,d,-.29,3.42)
   release(a,f,false,false,d,f.action)
   a.flight.setLinvel(V(d*(shove?3.435:bump?5.191:5.664),shove?3.019:bump?4.383:5.922,-.437),true)
   a.cool=57
   response(a,f.action,d,true,!shove);freeze(bump?18:16,.052)
   impact(a.x-d*.163,ground(a.x)+(bump?1.617:shove?1.193:1.471),a.z+.19,d,'heavy',3)
   sound('chain4',a.x,.81)
  }
 }
 if(f.time>=linkLength(f.action)){f.combo=f.chain=0;act(f,'idle')}
}

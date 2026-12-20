import {V,clamp,smooth} from './scene.js'
import {ground} from './route.js'

// Wrist tracks specify the arc. Only the short section at contact is
// constrained to the opponent, so a miss still follows the original arc.
const hands={jab:1,checkHook:1,cross:0,overcut:0,shovel:0,riposte:0,strike:0,swing:0}
const point=V()
export const incoming=f=>f.action==='strike'||f.action==='swing'
export function aimPunch(f,target,data,zone,landed=false){
 const index=f.beat?(f.beat.part==='lead'?1:f.beat.part==='fist'?0:null):hands[f.action]
 if(index==null||!target||target.hp<=0||f.jump||target.y>.25||f.contact)return
 const dx=(target.x-f.x)*f.face,dz=target.z-f.z
 if(dx<.28||dx>data[4]+.05||Math.abs(dz)>.51)return
 const elapsed=f.time-data[0]
 if(elapsed< -4||elapsed>data[1]-data[0])return
 const body=zone==='gut'||zone==='ribs'
 const a=f.aim={index,body,ribs:zone==='ribs',start:landed?f.time:data[0],victim:landed?target:null}
 if(!landed)locate(f,a,target)
}

function locate(f,a,target){
 if(a.body)target.rig.body.localToWorld(point.set(0,a.ribs?.249:.186,.154))
 else target.rig.head.localToWorld(point.set(0,-.069,.104))
 const base=ground(target.x)+target.y
 const height=(a.body?1.065:1.517)*target.rig.size
 // During the wind-up leave space for the final snap. The knuckles
 // reach the near surface of the face on the contact frame itself.
 const travel=clamp((a.start-f.time)/2)
 a.x=target.x+clamp(point.x-target.x,-.29,.29)-f.face*((a.body?.028:.054)+.196*travel)
 a.y=clamp(point.y,base+height-.25,base+height+.145)
 a.z=point.z
}

// Resolve the struck pose first. Only sample it once, so the glove
// does not follow a recoiling head through the rest of the swing.
export function lockContact(f){
 const a=f.aim
 locate(f,a,a.victim)
 a.victim=null
}

function meet(a,d,t,index=0,body=false){
 // One point in the aisle, two knuckles on opposite sides. The incoming
 // arm follows the lead hand out of the way of the returning shoulder.
 const sweep=smooth(t/5),release=1-smooth((t-5)/3)
 const x=d.x+(a.x-d.x)*.443-d.face*.048*sweep
 const y=ground(d.x)+(body?1.189:1.497)*d.rig.size-.127*sweep
 const z=(d.z+a.z)*.5+.048-.267*sweep
 d.handCue={index:1,x,y,z,weight:smooth((t+8)/7)*release}
 const travel=clamp(-t/3)
 a.handCue={index,x:x+d.face*(.105+.365*travel+.123*smooth((t-3)/4)),y:y-.048*travel,z:z+travel*(index?-.168:.168),weight:smooth((t+6)/4)*release}
}

// Run after body separation, before either rig solves. Hit-stop pauses
// both tracks together including when several simulation ticks are drawn.
export function alignHands(cast,moves){
 for(const f of cast){
  f.handCue=null
  if(!f.aim)continue
  const t=f.time-f.aim.start
  if(t>=6){f.aim=null;continue}
  // Multi-hit arcs already include a pass through the contact. Give the
  // next hand room to come through by releasing the correction earlier.
  const weight=f.beat
   ? .45*smooth((t+3)/3)*(1-smooth(t/3))
   : smooth((t+4)/4)*(1-smooth((t-2)/4))
  if(weight){
   f.aim.weight=weight
   f.handCue=f.aim
  }
 }
 for(const a of cast){
  const d=a.target
  if(a.action==='brushed'&&a.time<8&&(d.action==='riposte'||d.action==='deflect')){
   meet(a,d,a.time)
  }else if(a.player&&a.aim&&a.combo===1&&d?.action==='block'&&d.face===-a.face){
   // Opponents with a raised guard also stop the attacking hand.
   const t=a.time-a.aim.start
   if(t<=0||a.connected.has(d))meet(a,d,t,a.aim.index,a.aim.body)
  }else if(incoming(a)&&d.action==='block'&&d.face===-a.face&&(!d.covering||d.covering===a)){
   const t=a.time-moves[a.action][0]
   if(t>=-8&&t<=0&&Math.abs(a.x-d.x)<moves[a.action][4]+.03&&Math.abs(a.z-d.z)<.49)meet(a,d,t)
  }
 }
}

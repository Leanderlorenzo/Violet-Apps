import {objectType} from './props.js'
import {elevator,liftX,span,ground} from './route.js'
import {burst,petals,spill,leaves,keycaps} from './effects.js'
import R from '@dimforge/rapier3d-compat'
import {world,T,V,clamp,rand,rotation,PI} from './scene.js'
export const anchors=[]
const dormant=tag=>tag==='fragment'||tag==='shard'||tag==='rail'||tag==='fabric'||tag==='splinter'||tag==='section'
const cover=tag=>tag==='glazing'||tag==='joint'
const airborne=[],items=new Map(), awake=[], events=[], walkers=new Map()
let space,queue,platform,play=()=>{}
export async function init(sound){
 await R.init()
 play=sound
 space=new R.World({x:0,y:-13.7,z:0})
 space.timestep=1/60
 queue=new R.EventQueue(true)
 platform=space.createRigidBody(R.RigidBodyDesc.kinematicPositionBased().setTranslation(liftX,elevator.y-.12,0))
 space.createCollider(R.ColliderDesc.cuboid(span/2,.12,4.45).setFriction(.76),platform)
}
export function anchor(kind,x,z,w,d,hp){
 const o={kind,x,z,dx:w/2,dz:d/2,parts:[],hp,max:hp,loose:false}
 anchors.push(o);return o
}
export function addSurface(x,y,z,w,h,d){
 space.createCollider(R.ColliderDesc.cuboid(w/2,h/2,d/2).setTranslation(x,y,z).setFriction(.74))
}
export function part(a,node,w,h,d,mass,tag){
 let p=node.position,q=node.quaternion
 let paper=tag==='paper'
 let body=space.createRigidBody(R.RigidBodyDesc.fixed().setTranslation(p.x,p.y,p.z).setRotation(q)
  .setAngularDamping(paper?2.3:1.03).setLinearDamping(paper?1.8:.28))
 let desc=tag==='shard'?R.ColliderDesc.convexHull(node.geometry.attributes.position.array):R.ColliderDesc.cuboid(w*.475,Math.max(.007,h*.48),d*.475)
 if(tag==='fruit')desc=R.ColliderDesc.ball(.061)
 let collider=space.createCollider(desc
 .setCollisionGroups(0x00040007).setMass(mass).setFriction(tag==='fruit'?.41:.64).setRestitution(tag==='fruit'?.57:paper?.035:.174).setActiveEvents(R.ActiveEvents.CONTACT_FORCE_EVENTS)
 .setContactForceEventThreshold(54),body)
 if(dormant(tag)){body.setEnabled(false);node.visible=false}
 let piece={a,node,body,collider,tag,mass,home:p.clone(),q:q.clone(),age:0}
 items.set(collider.handle,piece);a.parts.push(piece)
}
export function eject(specs,x,y,z,dir){
 const node=new T.Mesh(specs.geometry,specs.material)
 world.add(node)
 const body=space.createRigidBody(R.RigidBodyDesc.dynamic().setTranslation(x,y,z)
  .setLinvel(dir*2.932,3.631,1.152).setAngvel(V(9.32,3.58,dir*14.224)).setAngularDamping(1.27).setCcdEnabled(true))
 space.createCollider(R.ColliderDesc.cuboid(.102,.024,.084).setFriction(.79).setRestitution(.29).setMass(.046).setCollisionGroups(0x00040005),body)
 airborne.push({node,body})
}
export function resetFurniture(){
 for(let a of airborne){world.remove(a.node);space.removeRigidBody(a.body)}
 airborne.length=0
 for(let w of walkers.values())space.removeRigidBody(w.body)
 walkers.clear()
 for(const a of anchors){
  a.hp=a.max
  if(!a.loose&&!a.dirty)continue
  a.loose=a.dirty=false
  if(a.pane)a.pane.visible=true
  for(let o of a.parts){
   let {body,node,home,q,tag}=o
   o.spent=o.fx=o.taken=o.carried=o.stowed=false
   body.setEnabled(true);node.visible=true
   if(dormant(tag)||cover(tag)){node.visible=cover(tag);body.setEnabled(node.visible)}
   body.setGravityScale(1,false);body.setBodyType(R.RigidBodyType.Fixed,false)
   body.setTranslation(home,false);body.setRotation(q,false)
   node.position.copy(home);node.quaternion.copy(q)
  }
 }
 awake.length=0;platform.setTranslation(V(liftX,elevator.y-.12,0),true)
}
export function distTo(a,x,z){
 return Math.hypot(Math.max(0,Math.abs(a.x-x)-a.dx),Math.max(0,Math.abs(a.z-z)-a.dz))
}
function free(a,dir,vz,force){
 if(a.loose)return
 a.loose=true
 burst(a,dir)
 if(a.pane)a.pane.visible=false
 play(a.kind,a.x,clamp(force*.52,.4,1))
 for(let o of a.parts){
  let {body,tag,mass}=o,paper=tag==='paper',panel=tag==='panel'
  if(o.taken||tag==='fragment')continue
  if(cover(tag)){o.node.visible=false;body.setEnabled(false);continue}
  if(dormant(tag)){o.node.visible=true;body.setEnabled(true)}
  body.setBodyType(R.RigidBodyType.Dynamic,true)
  let speed=clamp(force,.54,2.3)*rand(.7,1.3)
  let lateral=(paper?1.54:mass>6?.61:1.33)*speed
  let vy=tag==="shard"?rand(.4,4.2):paper?rand(4.5,8.7):panel?.45:rand(.12,2.03)*speed
  let spin=paper?9:tag==='fabric'?3.82:tag==='rail'?5:tag==='splinter'?5.41:4.32
  let scatter=(o.home.z-a.z)
  if(tag==='fruit'){vy+=2.041;spin=13}
  if(tag==='rail'||tag==='fabric'){
   lateral*=.678+(o.home.y-ground(o.home.x))*.359
   vy=vy*.673+.429
   scatter*=1.83
  }
  body.setLinvel(V(dir*lateral+rand(-.46,.46),vy,rand(-.73,.73)+vz*.67+scatter*1.73),true)
  body.setAngvel(V(rand(-spin,spin),rand(-spin,spin),panel?-dir*2.72:rand(-spin,spin)),true)
  body.enableCcd(!paper&&mass>1)
  awake.push(o);o.age=0
 }
}
export function damage(a,dir,vz,how){
 if(a.loose)return
 a.hp-=how
 if(a.hp<=.001)free(a,dir,vz,how)
 else play('wood',a.x,.73)
}
export function launch(f,x,z,vx,vy,vz){
 const body=space.createRigidBody(R.RigidBodyDesc.dynamic().setTranslation(x,ground(x)+.91+f.y,z).setLinvel(vx,vy,vz).lockRotations().setCcdEnabled(true).setLinearDamping(.09))
 const c=space.createCollider(R.ColliderDesc.capsule(.355,.235).setRotation(rotation(0,0,PI*.5))
  .setCollisionGroups(0x00010005).setMass(59).setRestitution(.13).setFriction(.39).setActiveEvents(R.ActiveEvents.CONTACT_FORCE_EVENTS).setContactForceEventThreshold(28),body)
 items.set(c.handle,{f,body})
 return body
}
export function removeFlight(f){
 if(!f.flight)return
 items.delete(f.flight.collider(0).handle)
 space.removeRigidBody(f.flight)
 f.flight=null
}
let clock=0,lastSound=-20
export function physics(fighters){
 clock++
 // Let released furniture meet the walking bodies, leaving the feet free to step over small rubble.
 for(let f of fighters){
  let w=walkers.get(f)
  let enable=f.hp>0&&!f.flight&&f.action!=='caught'&&f.action!=='floor'&&f.action!=='getup'
  if(!enable){
   if(w){space.removeRigidBody(w.body);walkers.delete(f)}
   continue
  }
  let pos=V(f.x,ground(f.x)+f.y+.933*f.rig.size,f.z)
  if(!w){
   const body=space.createRigidBody(R.RigidBodyDesc.kinematicPositionBased().setTranslation(pos.x,pos.y,pos.z))
   const collider=space.createCollider(R.ColliderDesc.capsule(.44,.181).setCollisionGroups(0x00020004).setFriction(.18),body)
   w={body,collider};walkers.set(f,w)
  }else{
   if(pos.distanceTo(w.body.translation())>.174)w.body.setTranslation(pos,true)
   w.body.setNextKinematicTranslation(pos)
  }
 }
 platform.setNextKinematicTranslation(V(liftX,elevator.y-.12,0))
 space.step(queue)
 for(let {node,body} of airborne){node.position.copy(body.translation());node.quaternion.copy(body.rotation())}
 events.length=0
 queue.drainContactForceEvents(e=>{
  let a=items.get(e.collider1()),b=items.get(e.collider2()),imp=e.totalForceMagnitude()/60
  if(a?.a&&!a.a.loose&&b)events.push([a,b,imp])
  if(b?.a&&!b.a.loose&&a)events.push([b,a,imp])
  if(imp>1.56&&clock-lastSound>5&&(!a||!b)){
   let o=a||b
   if(!o?.a||!o.a.loose||o.age<6)return
   play(o.tag==='monitor'?'glass':'clack',o.node.position.x,clamp(imp*.092,.16,.87))
   lastSound=clock
  }
 })
 for(let [hit,other,imp] of events){
  if(hit.a.loose||hit.taken||other.age<3||(!other.f&&imp<4.3))continue
  let v=other.body.linvel(),point=other.body.translation()
  if(!other.f&&Math.hypot(v.x,v.z)<.68)continue
  let dir=Math.sign(hit.a.x-point.x)||1
  if(other.f&&imp>3)damage(hit.a,dir,v.z,2.77)
  else if(imp>6.4)damage(hit.a,dir,v.z,clamp(imp*.131,.32,1.82))
 }
 for(let o of awake){
  if(o.stowed)continue
  if(o.age>30&&o.node.position.x<fighters[0].x-15.4){
   o.body.setEnabled(false);o.node.visible=false;o.stowed=true;continue
  }
  if(o.body.isSleeping())continue
  let {node,body}=o
  o.age++
  if(o.tag==='paper'&&o.age<180){
   if(o.age===15)body.setGravityScale(.17,true)
   if(o.age>15&&node.position.y>ground(node.position.x)+.14&&o.age%4===0){
    body.applyImpulse(V(Math.cos(o.age*.19+o.home.x)*.009,.0001,Math.sin(o.age*.14+o.home.z)*.006),true)
   }
  }else if(o.age===180)body.setGravityScale(1,true)
  node.position.copy(body.translation())
  node.quaternion.copy(body.rotation())
 }
}
export function debris(){return {fragments:awake.filter(o=>o.tag==='fragment').length,boards:awake.filter(o=>o.tag==='splinter').length,panels:awake.filter(o=>o.tag==='fabric').length,glasses:airborne.length,loose:anchors.filter(a=>a.loose).map(a=>a.kind),pieces:awake.length,moving:awake.filter(o=>!o.stowed&&!o.body.isSleeping()).length}}


// A carried object owns its original mesh and rigid body. An intact chair
// temporarily vacates its anchor; its seat, back and casters only become
// dynamic when it breaks. Reset restores the original assembly.
export function takeProp(f,deliberate=false){
 let best=deliberate?1.54:1.096,candidate=null
 const assess=(o,loose)=>{
  if(o.taken||o.stowed||loose&&o.age<17)return
  const tag=objectType(o)
  if(!tag||tag==='stand'&&!loose||tag==='paper'&&!deliberate&&!loose)return
  const p=o.node.position,x=(p.x-f.x)*f.face,z=p.z-f.z
  const height=p.y-ground(f.x)
  if(height>1.578||height<-.128||x<(deliberate?-1.46:-.742)||(!deliberate&&x>1.085))return
  let cost=Math.hypot(x,z*1.035)+Math.max(0,-x*.214)
  if(loose)cost+=.139
  if(tag==='carton'&&o.a.kind==='cart')cost+=.27
  if(tag==='vase')cost-=.065
  if(tag==='paper'||tag==='mouse')cost+=.254
  if(tag==='chair')cost-=deliberate?.634:.034
  if(deliberate&&tag==='laptop')cost-=.159
  if(deliberate&&['monitor','laptop','tower','flag','bottle','vase','lamp'].includes(tag))cost-=.384
  if(cost>=best)return
  best=cost;candidate=o
 }
 for(const a of anchors){
  if(a.loose||distTo(a,f.x,f.z)>1.544)continue
  for(const o of a.parts)if(o.node.visible)assess(o,false)
 }
 for(const o of awake)assess(o,true)
 if(candidate){
  const i=awake.indexOf(candidate)
  if(i>=0)awake.splice(i,1)
  candidate.taken=candidate.carried=candidate.a.dirty=true
  candidate.spent=i>=0
  candidate.body.setEnabled(false)
  if(['chair','pot','flag'].includes(candidate.a.kind))candidate.a.loose=true
  const tag=objectType(candidate)
  play(tag==='chair'?'casters':'pickup',candidate.node.position.x,.74)
 }
 return candidate
}
export function objectContact(f){
 const {prop:o,tool}=f
 if(!o||o.fx)return
 const pt=o.node.position,tag=tool.tag,d=f.face
 o.fx=true
 if(tag==='mug'&&!o.spent)spill(pt,d)
 if(tag==='bottle'&&!o.spent)spill(pt,d,true)
 if(tag==='vase'||tag==='pot'||tag==='planter')petals(pt,d,tag==='vase')
 if(['phone','radio','keys','monitor','laptop','tower','server','calculator','tablet'].includes(tag))
  keycaps(pt,d,['monitor','laptop','tablet'].includes(tag)?'monitor':tag)
 if(['binder','tray','calculator','folder','paper','carton','lid'].includes(tag))
  leaves(pt.x,pt.y,pt.z,d,tag==='paper'?6:16)
 play(({chair:'casters',stool:'chair',mug:'coffee',phone:'ring',keys:'keys',vase:'ceramic',lamp:'ceramic',laptop:'glass',monitor:'glass',calculator:'keys',radio:'ring',bottle:'coffee',flag:'wood',binder:'board'})[tag]||'clack',pt.x,.89)
}
export function dropProp(f,force){
 const o=f.prop
 if(!o)return
 const {node,body,a}=o,pt=node.position,d=f.face,tag=f.tool.tag
 if(force>2&&!o.fx)objectContact(f)
 f.prop=null;o.carried=false
 function send(piece,p,q,vel,spin){
  const {node,body}=piece
  node.visible=true;node.position.copy(p);node.quaternion.copy(q)
  body.setEnabled(true);body.setBodyType(R.RigidBodyType.Dynamic,true)
  body.setGravityScale(1,true);body.setTranslation(p,true);body.setRotation(q,true)
  body.setLinvel(vel,true);body.setAngvel(spin,true);body.enableCcd(true)
  awake.push(piece);piece.age=0
 }
 if(f.contact&&o.breakaway){
  node.visible=false
  for(const {o:piece,center} of o.breakaway){
   const vel=piece===o.breakaway[0].o?V(d*force*.789,1.393,-1.023):V(d*force*1.18,3.047,.167)
   const at=center.clone().applyQuaternion(node.quaternion).add(pt)
   piece.taken=true
   send(piece,at,node.quaternion,vel,V(6.09,rand(-5,5),-d*rand(6.1,11)))
  }
  return
 }
 if(f.contact&&o.tag==='joint'&&['chair','pot'].includes(a.kind)){
  const delta=node.quaternion.clone().multiply(o.q.clone().invert())
  node.visible=false
  for(const part of a.parts)if(part!==o){
   const rel=part.home.clone().sub(o.home).applyQuaternion(delta)
   const v=V(d*force+rel.x*2.36,1.17+rand(.15,2.58),-.51+rel.z*2.719)
   send(part,rel.add(pt),delta.clone().multiply(part.q),v,V(rand(-8,8),rand(-6,6),-d*rand(5,13)))
  }
  return
 }
 if(f.contact&&['vase','pot'].includes(tag)){node.visible=false;return}
 const weight=clamp(o.mass/4),tilt=tag==='flag'?1.7:9
 send(o,pt,node.quaternion,V(d*force,force*.32+.54,-.56+rand(-.893,.244)),V(-4,rand(-7,7),-d*tilt*(1-weight*.44)))
}

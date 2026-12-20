import {hairStyle} from './portrait.js'
import {limbSurface} from './limb.js'
import {torso,tailoring,pelvis,bindWaist,footwear,hand} from './anatomy.js'
import {tailor,styleHead} from './tailor.js'
import {sculpt} from './face.js'
import {uniform,dress} from './wardrobe.js'
import {ground,onStairs} from './route.js'
import {T,V,TAU,PI,Build,person,worsted,rotation,clamp,mix,smooth} from './scene.js'
import {pose,exposure} from './poses.js'
const ink=0x141316
// Performer proportions and colouring stay consistent across departments.
// Each entry holds the model variant, hair, complexion and scale.
const looks={
 mustard:[false,null,0xb56d42,1.063],
 mint:[true,0x403029,0xd99b6b,.987],
 graphite:[false,0x9d9b95,0x7f4628,1.112],
 rose:[true,0x7e331c,0xf6b787,1.014],
 cobalt:[false,0x231711,0x9f5532,1.09],
 moss:[false,0x654729,0xe79d6c,1.014],
 silver:[false,0xbab3a7,0xbc7247,1.082],
 cyan:[true,0x171319,0x9d4b29,1.026],
 wine:[true,0xc8b47c,0xe6ae78,1.033],
 tan:[false,0x301a16,0xab622e,1.045],
 burgundy:[false,0x201910,0x894931,1.08],
 linen:[false,0x6f6c63,0xca8151,1.03],
 tech:[false,0x191314,0x965431,.982],
 plum:[true,0x1f1518,0x995a3c,1.031],
 ochre:[true,0x4b2215,0xe1a469,.996],
 denim:[false,0x3d312b,0xd09362,1.022],
 jade:[false,0x131019,0xc08155,1.054],
 coral:[true,0xe1b670,0xf0b282,1.009],
 boss:[false,0xa09a93,0xd49965,1.148],

 lime:[false,0x2e2014,0xad5426,1],
 violet:[false,0x1b1716,0xb38672,1.064],
 orange:[false,null,0x704a39,1.065],
 blue:[false,0x372923,0xc39e8a,1.115],
 green:[true,0x7e7b73,0xb09079,.975],
 black:[false,null,0xe1a16e,1.015],
 white:[true,0x944922,0xe0a16e,.97],
 pink:[false,0x3b211a,0xa66137,1.035]
}
const sideVec=V(),vert=V(),tangent=V()
function chain(root,options){
 const {arm}=options
 const surface=limbSurface(root,options)
 const u=V(),v=V(),axis=V(),mid=V(),dir=V(),bend=V()
 // Solve each hinge in a stable plane, easing into extension before
 // the endpoint reaches the physical length of the chain.
 const upper=arm?.348:.452,lower=arm?.329:.44
 const soft=arm?.022:.014
 const joint=V(),history=V(),prior=V(),origin=V(),lastDir=V(),transport=new T.Quaternion()
 // The preferred bend plane becomes ambiguous as the target passes the
 // shoulder or hip. Transport the previous plane, then turn toward the
 // authored pole along the shorter arc, bounded per simulation tick.
 function solve(a,b,pole,tip=0){
  // A contact is measured at the knuckles. Solve through that endpoint,
  // then back up along the forearm so the sleeve retains its real length.
  const distal=lower+tip,reach=upper+distal
  dir.subVectors(b,a)
  const distance=dir.length()
  if(distance<.0001)dir.set(0,-1,0)
  else dir.multiplyScalar(1/distance)
  const excess=Math.max(0,distance-(reach-soft))
  const len=clamp(distance-excess+soft*(1-Math.exp(-excess/soft)),arm?.165:.236,reach-.0006)
  b.copy(a).addScaledVector(dir,len)
  if(!arm){
   // The thigh leads a lifting kick. As the ankle rises the bend
   // vector rotates with it rather than crossing the shin.
   const lead=Math.max(.12,-dir.y)
   bend.set(lead,Math.max(0,dir.x)+.065,pole.z*lead+.038*pole.x)
  }else{
   // Keep the elbow down and on its side of the rib cage.
   bend.copy(pole)
   bend.x-=.21*dir.y
   bend.y-=.23*dir.x
  }
  bend.addScaledVector(dir,-bend.dot(dir))
  if(bend.lengthSq()<.0009){
   bend.set(0,0,1);bend.addScaledVector(dir,-bend.dot(dir))
  }
  bend.normalize()
  // Parallel transport of the pole makes the elbow follow the
  // shoulder through the folded part of a punch without a pole flip.
  prior.copy(history)
  if(lastDir.lengthSq()>.77&&lastDir.dot(dir)>-.85)prior.applyQuaternion(transport.setFromUnitVectors(lastDir,dir))
  prior.addScaledVector(dir,-prior.dot(dir))
  lastDir.copy(dir)
  if(prior.lengthSq()>.017){
   prior.normalize()
   const angle=Math.atan2(axis.crossVectors(prior,bend).dot(dir),prior.dot(bend))
   let limit=arm?.32:.293
   limit+=.554*clamp((len-reach+.105)/.105)
   bend.copy(prior).applyAxisAngle(dir,clamp(angle*.503,-limit,limit))
  }
  history.copy(bend)
  const along=(upper*upper-distal*distal+len*len)/(2*len)
  mid.copy(a).addScaledVector(dir,along).addScaledVector(bend,Math.sqrt(Math.max(0,upper*upper-along*along)))
  joint.copy(mid)
  u.subVectors(mid,a).normalize()
  v.subVectors(b,mid).normalize()
  if(tip)b.addScaledVector(v,-tip)
  axis.crossVectors(dir,bend).normalize()
  origin.copy(a)
  return v
 }
 solve.deform=()=>surface(origin,mid,u,v,axis,upper,lower)
 solve.origin=origin
 solve.lastDir=lastDir
 solve.history=history
 solve.joint=joint
 return solve
}
export function makeRig(parent,name,zone=0,slot=-1){
 const [fem,hair,skin,size]=looks[name]
 const hero=name==='violet',big=['blue','boss','burgundy'].includes(name)
 const outfit=hero?null:uniform(zone,Math.max(0,slot))
 const suit=hero||outfit.cut==='blazer',rolled=outfit?.cut==='shirt'
 const shirt=hero?0xd2c4a9:outfit.shirt
 const pants=hero?0xb6a990:outfit.casual?0x293541:suit?new T.Color(shirt).multiplyScalar(.77):0x29292a
 const tie=fem||outfit?.casual?null:hero?0x7a2732:outfit.accent
 const double=hero||outfit?.has('double')
 const striped=hero||outfit?.has('stripe')
 const full=['blue','mustard','mint','graphite','rose','moss','silver','burgundy'].includes(name)
 const skirt=!outfit?.casual&&['white','green','coral'].includes(name)
 const glasses=hero||name==='pink' // Rare tinted lenses.
 const clearFrames=outfit?.has('specs')||['silver','mint','denim','cobalt'].includes(name)
 const robust=name==='boss'||name==='tech',thick=full?(big?1.122:1.27):robust?1.104:name==='linen'?.93:1
 const bright=new T.Color(shirt).multiplyScalar(1.26)
 const model=new T.Group(), body=new T.Group(), base=new T.Group()
 parent.add(base);base.add(model);model.add(body)
 const b=new Build(),h=new Build(),frames=new Build()
 // Tailored waist, shaped chest and separately turning pelvis.
 torso(b,shirt,hero,full,fem,suit)
 const fabric=tailoring(b,hero,full,fem,suit)
 if(suit)tailor(b,fabric,shirt,hero?0x1d2229:outfit.linen,skin,{double,fem,hero,full})
 else{
  b.lathe(0x211f1d,[[-.039,.214,.148],[.016,.201,.145]])
  b.box(0x827560,0,-.01,.151,.065,.031,.011)
 }
 // The neck narrows behind the jaw and ends inside the skull.
 const neck=(fem?.053:hero?.064:.058)/(full?1.084:1)
 // The low collar shares the neck rings to avoid a horizontal seam.
 const open=suit&&fem
 const collar=open?[[.526,.076,.089,.055],[.562,.073,.089,.048],[.586,neck*1.2,.079,.036]]
  :[[.528,.08,.07,0],[.563,.067,.065,.007]]
 b.lathe(new T.Color(skin).multiplyScalar(open?.904:.79),[...collar,
  [.601,neck*1.06,.067,open?.029:.016],[.637,neck,.063,.023],[.656,neck*.97,.059,.03],
  [.684,neck*.81,.05,.037],[.709,neck*.62,.038,.042]],10)
 if(rolled){
  b.lathe(shirt,[[.535,.112,.094,.018],[.575,.104,.087,.019],[.608,.082,.078,.017]],10)
  for(const i of [-1,1])fabric.panel(bright,[[.469,.054,.057,.023],[.526,.029,.094,.033],[.59,.06,.082,.044]],i)
 }
 if(full)body.scale.set(big?1.135:1.016,1,big?1.128:1.031)
 else if(big||robust)body.scale.set(1.017*thick,1,1.019*thick)
 else if(fem)body.scale.set(.861,1,.914)
 let necktie=null
 if(tie){
  // A pointed blade, dimple and Windsor knot. Fit the opening to the
  // chest rather than hanging a straight tie through a larger waist.
  const z=.173,knot=suit?.568:.549,tip=suit?-.315:-.428
  const sections=[[tip,.002,.005],[tip+.038,.036,.008],[-.167,.031,.009],
   [-.063,.018,.007],[-.039,.015,.008],[-.036,.021,.012],[-.009,.035,.017],[.013,.034,.017],[.023,.024,.011]]
  const t=new Build().lathe(tie,sections.map(([y,w,d])=>[y,w,d,fabric.at(0,knot+y,.048)-z]),8)
  if(hero||outfit?.has('clip'))t.box(hero?0xc3a367:0xa8a9a3,0,.371-knot,fabric.at(0,.371,.058)-z,.056,.006,.005,0,0,.041)
  // Indicate the knot, centre fold and dark edges on the hanging silk.
  for(let i=0;i<t.p.length;i+=3){
   const x=Math.abs(t.p[i]),y=t.p[i+1]
   const band=y>-.035?.7:y>-.045?.44:.9
   const fold=band*(x<.008?.7:x>.028?.76:1.16)
   for(let j=0;j<3;j++)t.c[i+j]*=fold
  }
  necktie=t.mesh(body,person);necktie.position.set(0,knot,z+.006)
 }
 const hip=pelvis(model,pants,skirt,full)
 // Head-mounted pieces move with the jaw and eye line.
 if(clearFrames)styleHead(h,true)
 if(glasses)styleHead(frames)
 if(fem)for(const i of [-1,1])h.oval(0xbd9044,.076*i,-.052,-.012,.008,.019,.008)
 hairStyle(h,hair,name,fem,hero,outfit,full)
 if(outfit)dress(b,h,outfit,fem,fabric)
 // Extend the draw range one cluster at a time. Each stain sits on the
 // moving lapel, shares its material and adds no render pass.
 const wearCounts=[b.i.length]
 for(const [x,y,dx] of [[-.118,.441,-1],[.091,.407,1],[-.069,.33,1]]){
  for(const [u,v,w] of [[0,0,.018],[.006,-.009,.011],[.022,.022,.006],[-.015,-.019,.012],[.031,-.028,.006],[.047,.041,.011],[-.011,-.049,.006]]){
   const X=x+dx*u*(x>0?.63:1),Y=y+v*(x>0?-1.33:1)
   b.oval(v>0?0x76121b:0x931520,X,Y,fabric.at(X,Y,suit?.043:.025),w,w*1.37,.009,0,0,dx*.42)
  }
  wearCounts.push(b.i.length)
 }
 const cloth=b.mesh(body,striped?worsted:person)
 cloth.geometry.setDrawRange(0,wearCounts[0])
 const waist=bindWaist(cloth,body,hip)
 const head=new T.Group()
 body.add(head)
 const expression=sculpt(h,head,skin,hair,fem,full,hero,name)
 h.mesh(head,person)
 const specs=glasses?frames.mesh(head,person):null
 head.position.set(0,.737,.057/body.scale.z)
 head.scale.set(1.008/body.scale.x,1.023,1.022/body.scale.z)
 const limbs=[-1,1].map(i=>{
  const shoe=skirt?0x23191b:name==='linen'||name==='burgundy'?0x582c18:ink
  const foot=footwear(model,shoe,i,hero),fist=hand(model,skin,i,rolled,hero)
  const grip=hero?1.105:full?1.117:fem?.997:1.071
  fist.scale.setScalar(grip)
  const arm=chain(model,{arm:true,body,color:shirt,suit,short:fem&&rolled,slim:fem,
   rolled,skin,side:i,hero,striped,thick:hero?.958:big?1.082:thick})
  const leg=chain(model,{arm:false,hip,full,color:pants,slim:skirt,skin:0x332c2b,side:i,hero,striped,
   thick:hero?.932:big?1.143:thick})
  return {i,foot,fist,arm,leg}
 })
 const lateralAxis=V(1,0,0),wristAxis=V(0,1,0),transportWrist=new T.Quaternion()
 const wristFrame=new T.Matrix4(),handRotation=new T.Quaternion()
 const turnBack=new T.Quaternion(),offset=V()
 let lift=0,flex=0,legSide=0
 const shoulder=V(),socket=V(),pole=V(),wrist=V(),contactPoint=V()
 let prepared=false,changed=true,side=0
 function prepare(f){
  if(side&&side!==f.face){
   for(let part of ['arm','leg']){
    const a=limbs[0][part].history,b=limbs[1][part].history
    pole.copy(a);a.copy(b);b.copy(pole)
    a.x*=-1;b.x*=-1;limbs[0][part].lastDir.setScalar(0);limbs[1][part].lastDir.setScalar(0)
   }
  }
  side=f.face;prepared=changed=true
  const p=f.displayPose||pose(f)
  let [height,shift,lean,yaw,nod]=p
  const floor=ground(f.x),step=onStairs(f.x)&&!f.jump&&!f.flight&&Math.abs(f.roll)<.38
  function ankle(x,y){
   if(!step)return y
   const u=f.x+f.face*x*size
   // A small sole spans the lip of the next tread before planting.
   const at=(ground(u-.071,true)+ground(u+.071,true)+ground(u,true)+ground(u))/4
   return y+(at-floor)*clamp(1-(y-.123)/.249)/size
  }
  const facing=f.face===-1?.337:0
  const torque=f.torque||0
  yaw-=facing
  // Keep both hip sockets coupled to the chest on a pivot, allowing
  // a much smaller independent counter-rotation for the planted knee.
  const twist=f.action==='spin'?1:.692
  hip.rotation.y=1.18+(yaw-1.18)*twist-torque*.27
  if(f.action==='idle'&&f.speed>.01)hip.rotation.y+=f.speed*(.169+.284*Math.cos((f.stride-.031)*TAU)-.25*Math.atan2(f.walkZ,Math.max(.08,f.walkX)))
  for(let {i} of limbs){
   let [x,y,z]=p[i<0?7:8]
   y=ankle(x,y)
   if(y>.279||Math.abs(f.roll)>.13)continue
   socket.set((full?.122:.087)*i,-.018,0).applyQuaternion(hip.quaternion)
   let lateral=(x-shift-socket.x)**2+(z-socket.z)**2
   let fit=y+.018+Math.sqrt(Math.max(.229,.885**2-lateral))
   if(height>fit)height-=Math.min(.091,height-fit)*clamp((.279-y)/.129)
  }
  base.position.set(f.x,floor+f.y+height*size,f.z)
  base.scale.set(f.face*size,size,size)
  base.rotation.z=f.roll*f.face
  model.position.set(shift,0,0)
  // The chest gives way at contact, before the main stagger. Use the
  // existing shoulder solve so the hands stay attached through hit stop.
  const elapsed=f.life-(f.impactAt??-99)
  const zone=f.impactZone
  const recoil=(1-clamp(elapsed/6))**2*(f.hardHit?1.07:.91)
  const flinch=(1-clamp(elapsed/16))**2*(f.bendSide||1)
  const turn=zone==='cheek'?.216:zone==='ribs'?.168:.067
  const tilt=zone==='ribs'?.265:zone==='cheek'?.174:.047
  const give=f.faceHit?.082:zone==='chest'?.126:zone==='gut'?-.147:-.072
  body.rotation.set(torque*.19+flinch*tilt,yaw+torque+flinch*turn,-lean+recoil*give,'ZYX')
  // Slip the sternum off the line while the glove carries the other
  // arm away. Return over the planted leg as the back shoulder fires.
  if(f.action==='riposte'||f.action==='deflect'){
   const slip=smooth(f.time/5)*(1-smooth((f.time-5)/6))
   body.rotateOnWorldAxis(lateralAxis,.179*slip)
  }
  body.position.set(-.075*Math.sin(lean),.025*(1-Math.cos(lean)),0)
  offset.copy(body.position).applyQuaternion(turnBack.copy(body.quaternion).invert())
  lift=Math.max(0,Math.min(.157,(Math.max(p[7][1],p[8][1])-.356)*.22))
  flex=clamp(lean*1.21);legSide=p[7][1]>p[8][1]?-1:1
  const gaze=1.28-facing-yaw-torque*.56+(f.look||0)
  const aim=f.action==='spin'&&f.time<=38?gaze-TAU*clamp((f.time-8)/11):gaze
  head.rotation.set(-.047+nod,clamp(aim,-1.028,1.028),-.049+lean*.44,'YXZ')
  expression(f)
  cloth.geometry.setDrawRange(0,wearCounts[f.wear||0])
  if(necktie)necktie.rotation.set(-Math.max(.008,lean*.55+Math.abs(f.roll)*.39+f.swing+(f.tieLift||0)),0,.05+f.swing*.65+(f.tieSide||0),'ZXY')
  for(let {i,foot,fist,leg,arm} of limbs){
   const [x,y,z,angle,turn]=p[i<0?7:8]
   foot.position.set(x-shift,ankle(x,y)-height,z)
   foot.rotation.set(angle,turn-facing*.49,0,'YXZ')
   socket.set((full?.122:.087)*i,-.018,0).applyQuaternion(hip.quaternion)
   pole.set(-i,0,clamp(Math.cos(turn)*.4-i*.178,-.451,.474))
   if(f.action==='idle'&&f.speed>.01)pole.z+=.68*f.walkZ*f.speed
   leg(socket,foot.position,pole)
   shoulder.set((hero?.208:.191)*i,.469,.008).multiply(body.scale).applyQuaternion(body.quaternion).add(body.position)
   const [hx,hy,hz]=p[i<0?5:6]
   wrist.set(hx,hy,hz)
   if(full){
    wrist.z-=i*.081
    wrist.x+=.072*clamp(1-Math.abs(hy-.319)*1.82)
   }
   // Route a retracted glove past the shoulder rather than snapping
   // through the singularity when a running arm comes up into guard.
   const clearance=clamp((.218-shoulder.distanceTo(wrist))/.218)
   if(clearance>0){
    wrist.z-=i*.048*clearance
    wrist.x+=.067*clearance
   }
   if(i<0&&f.action==='elbow'&&f.time>=15&&f.time<30)pole.set(1,-.03,.379)
   else if(f.action==='idle'&&f.speed>.08)pole.set(-.635,-1.34,-i*.64)
   else pole.set(-.553,-1.26,-i*.417)
   if(i>0&&f.action==='checkHook'||i<0&&f.action==='swing'){
    // The short hook travels around the guard, elbow outside the hand.
    const t=f.time-(i>0?7:26)
    const arc=smooth((t+6)/5)*(1-smooth((t-1)/6))
    pole.set(-.553+.349*arc,-1.26+1.25*arc,-i*(.417+.872*arc))
   }
   const cue=f.handCue
   const weight=cue&&cue.index===(i<0?0:1)?cue.weight:0
   const tip=.087*fist.scale.y*weight
   if(weight){
    contactPoint.set((cue.x-f.x)*f.face/size-shift,(cue.y-base.position.y)/size,(cue.z-f.z)/size)
    wrist.lerp(contactPoint,weight)
   }
   // Scapular travel absorbs the last few centimetres of a reach.
   const extra=clamp((shoulder.distanceTo(wrist)-tip-.662)*.59,0,.055)
   shoulder.lerp(wrist,extra)
   const fore=arm(shoulder,wrist,pole,tip)
   fist.position.copy(wrist)
   // Resolve the wrist in the bend plane, including when the arm
   // points straight down where a fixed up-to-target rotation can flip.
   tangent.subVectors(arm.joint,arm.origin).normalize()
   sideVec.crossVectors(fore,tangent).normalize().multiplyScalar(i)
   if(sideVec.lengthSq()>.5){
    vert.crossVectors(sideVec,fore).normalize()
    wristFrame.makeBasis(vert,fore,sideVec.negate())
    handRotation.setFromRotationMatrix(wristFrame)
    handRotation.multiply(transportWrist.setFromAxisAngle(wristAxis,-i*(1.203-.72*clamp((arm.origin.distanceTo(wrist)-.45)*6))))
    fist.quaternion.slerp(handRotation,f.life<2?1:.794+.206*weight)
   }
  }
 }
 function animate(f){
  if(!prepared)prepare(f)
  if(!changed)return
  waist(lift,flex,legSide,offset)
  if(skirt)hip.drape(limbs)
  for(let {leg,arm} of limbs){leg.deform();arm.deform()}
  changed=false
 }
 // Reuse a complete solved silhouette, including its deformed clothing.
 // Temporary local matrices are confined to the render pass. Contact points
 // and prop attachments can still query the continuous rig between exposures.
 const joints=[model,body,hip,head,...limbs.flatMap(l=>[l.foot,l.fist])]
 if(necktie)joints.push(necktie)
 const held=joints.map(()=>new T.Matrix4())
 const live=V()
 let lastAction,lastFace,lastKey,lastContact,lastTime,rootHeight
 let holding=false
 function present(f){
  const key=exposure(f)
  if(!prepared||lastAction!==f.action||f.time<lastTime||lastFace!==f.face||lastContact!==f.contact||key!==lastKey){
   animate(f)
   for(let n=0;n<joints.length;n++){
    joints[n].updateMatrix()
    held[n].copy(joints[n].matrix)
   }
   rootHeight=base.position.y-ground(f.x)-f.y
   lastAction=f.action;lastFace=f.face;lastContact=f.contact;lastKey=key
  }else{
   holding=true
   live.copy(base.position)
   // A held silhouette can still travel through space.
   base.position.y=ground(f.x)+f.y+rootHeight
   for(let n=0;n<joints.length;n++){
    const o=joints[n]
    o.matrixAutoUpdate=false
    o.matrix.copy(held[n])
    o.matrixWorldNeedsUpdate=true
   }
  }
  lastTime=f.time
 }
 function release(){
  if(!holding)return
  base.position.copy(live)
  for(const o of joints)o.matrixAutoUpdate=true
  holding=false
 }
 return {base,body,model,outfit,highVoice:fem,prepare,animate,present,release,size,limbs,head,specs}
}

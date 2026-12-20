import {T,V,Build,reducedMotion,radiographs} from './scene.js'
// A second pose pass, reading the actual solved joints. Only build a new
// skeleton on the first frozen frame. Reuse the bones during hit stop.
const white=0xfcffff,ice=0xbce7ff,shadow=0x82b9d4,black=0x08213c
const bone=new T.MeshBasicMaterial({vertexColors:true})
// Both types of hit share the knockout's deep blue and ice-blue rim.
// Mark the visible surface so a local reveal stays inside the fighter.
const silhouette=new T.ShaderMaterial({
 stencilWrite:true,stencilRef:1,stencilFunc:T.AlwaysStencilFunc,stencilZPass:T.ReplaceStencilOp,
 vertexShader:'varying float edge;void main(){edge=1.-abs(normalize(normalMatrix*normal).z);gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}',
 fragmentShader:'varying float edge;void main(){gl_FragColor=vec4(mix(vec3(.023,.049,.122),vec3(.41,.71,.99),smoothstep(.52,1.,edge)),1.);}'
})
const skull=new Build()
skull.oval(white,0,.039,-.009,.215,.202,.211)
skull.oval(ice,0,-.022,.041,.182,.115,.137)
skull.box(white,0,-.058,.068,.118,.048,.089)
skull.box(ice,0,-.102,.063,.112,.032,.086)
for(const side of [-1,1]){
 skull.oval(black,.053*side,-.009,.091,.076,.064,.062,side*.382,0,.164*side)
 skull.oval(ice,.075*side,-.043,.067,.046,.035,.047)
 skull.bar(white,V(.081*side,-.022,.012),V(.046*side,-.108,.069),.022)
 for(let i=0;i<3;i++)skull.box(white,side*(.009+i*.018),-.078,.111-.005*i,.014,.018,.016)
}
skull.oval(black,0,-.041,.113,.029,.035,.023)
const ribs=new Build()
for(let j=0;j<15;j++)ribs.cyl(j%2?white:ice,0,.037+.042*j,-.035,.053,.036,.058,.85)
for(let sign of [-1,1]){
 ribs.bar(white,V(0,.491,.081),V(.204*sign,.487,0),.033,.028,true)
 ribs.oval(ice,.109*sign,.035,-.004,.121,.104,.108,0,0,sign*.38)
 ribs.bar(white,V(.146*sign,.046,0),V(0,-.058,.029),.043,.047,true)
 for(let j=0;j<7;j++){
  const r=.174-.007*(j-3)**2,y=.466-j*.042
  let a=V(0,y,-.036)
  for(let i=1;i<=7;i++){
   const t=i*.427
   const end=V(sign*Math.sin(t)*r,y-.028*Math.sin(t),.021-.081*Math.cos(t))
   ribs.bar(i>4?white:ice,a,end,.018,.017,true);a=end
  }
 }
}
ribs.bar(white,V(0,.489,.099),V(0,.302,.097),.024)
const ribGeo=ribs.geometry(),skullGeo=skull.geometry()
function build(rig){
 const {body,head,limbs,model}=rig
 model.updateWorldMatrix(true,true)
 const out=new Build()
 function link(a,b,r,pair=false){
  if(pair){
   const d=V().subVectors(b,a).normalize().cross(V(.033,.213,1)).normalize().multiplyScalar(.015)
   out.bar(shadow,a.clone().sub(d),b.clone().sub(d),r*.59,r*.55,true)
   out.bar(white,a.clone().add(d),b.clone().add(d),r*.73,r*.7,true)
  }else out.bar(white,a,b,r,r*.96,true)
  for(let p of [a,b])out.oval(ice,p.x,p.y,p.z,1.63*r,1.43*r,1.64*r)
 }
 for(const {arm,leg,fist,foot} of limbs){
  link(arm.origin,arm.joint,.033);link(arm.joint,fist.position,.029,true)
  link(leg.origin,leg.joint,.046);link(leg.joint,foot.position,.038,true)
  const h=V(0,.041,0).applyQuaternion(fist.quaternion).add(fist.position)
  link(fist.position,h,.041)
  for(let i=-1;i<=1;i++){
   const toe=V(i*.033,-.055,.192).applyQuaternion(foot.quaternion).add(foot.position)
   out.bar(white,foot.position,toe,.019,.017,true)
   out.bar(white,h,V(i*.025,.095,.013).applyQuaternion(fist.quaternion).add(fist.position),.018,.016,true)
  }
 }
 const m=new T.Mesh(out.geometry(),bone)
 const chest=new T.Mesh(ribGeo,bone),face=new T.Mesh(skullGeo,bone)
 m.add(chest);chest.add(face)
 chest.position.copy(body.position);chest.scale.copy(body.scale);chest.quaternion.copy(body.quaternion)
 face.position.copy(head.position);face.quaternion.copy(head.quaternion);face.scale.copy(head.scale).multiply(V(.727,.862,.834))
 m.matrixAutoUpdate=false;m.matrix.copy(model.matrixWorld)
 radiographs.add(m)
 return m
}
// Draw inside the visible blue pixels only. Move the bone depth toward
// the eye by half a metre without moving it sideways in the oblique lens.
// The jaw, sockets and ribs still occlude one another in 3D.
const localBone=new T.ShaderMaterial({
 vertexColors:true,stencilWrite:true,stencilRef:1,stencilFunc:T.EqualStencilFunc,
 vertexShader:`varying vec3 pigment;
 void main(){
  pigment=color;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
  gl_Position.z-=.018*gl_Position.w;
 }`,
 fragmentShader:`varying vec3 pigment;
 void main(){
  gl_FragColor=vec4(pigment,1.);
  #include <colorspace_fragment>
 }`
})
// Make gaps large enough to survive the CRT pass at phone size.
function cranium(){
 const g=new Build(false)
 g.oval(white,0,.031,-.009,.212,.193,.214)
 g.oval(ice,0,-.025,.041,.179,.119,.134)
 g.box(white,0,-.075,.066,.119,.067,.088)
 for(const side of [-1,1]){
  g.bar(white,V(.084*side,-.021,.003),V(.046*side,-.105,.065),.026)
  g.oval(black,side*.058,-.008,.082,.092,.069,.083,.62*side,0,.23*side)
  g.box(black,.042*side,-.078,.095,.056,.011,.039)
  g.box(black,.017*side,-.078,.111,.009,.024,.009)
 }
 g.oval(black,0,-.045,.105,.028,.036,.024)
 return g.geometry(false)
}
function cage(low){
 const g=new Build(false)
 const start=low?.339:.453,n=low?3:5
 // Separate curved ribs above the vertebrae. A stomach hit exposes
 // the lower arch and lumbar spine, never the upper chest or skull.
 for(let i=0;i<n;i++){
  const y=start-.056*i,r=.177-.005*(i+(low?2:0)-2)**2
  for(const side of [-1,1]){
   let a=V(0,y,-.083)
   for(let j=1;j<=8;j++){
    const t=j*(low?.311:.364)
    const b=V(side*r*Math.sin(t),y-.028*Math.sin(t)-.013*t,.007-.104*Math.cos(t))
    g.bar(white,a,b,.022,.023,true);a=b
   }
  }
 }
 if(!low){
  g.bar(white,V(0,.452,.096),V(0,.263,.106),.036)
  for(const side of [-1,1])g.bar(white,V(0,.474,.092),V(side*.18,.503,.021),.026)
 }
 const y0=low?.036:.17
 g.bar(white,V(0,y0,-.072),V(0,start,-.08),.03)
 for(let y=y0;y<start;y+=.046)g.cyl(ice,0,y,-.076,.063,.032,.058)
 return g.geometry(false)
}
const headBones=cranium(),lowerBones=cage(true),chestBones=cage(false)
function localBones(f){
 const {model,head,body,limbs}=f.rig
 const zone=f.impactZone
 let mesh
 if(zone==='leg'){
  // Use the leg closest to the attacking foot in the victim's space.
  const limb=limbs[0].foot.position.x>limbs[1].foot.position.x?limbs[0]:limbs[1]
  const a=limb.leg.joint,b=limb.foot.position
  const g=new Build(false)
  g.bar(white,a,b,.034,.034,true)
  const offset=V(-.042,0,0)
  g.bar(ice,a.clone().add(offset),b.clone().add(offset),.016,.016,true)
  for(const p of [a,b])g.oval(ice,p.x,p.y,p.z,.079,.061,.072)
  mesh=new T.Mesh(g.geometry(false),localBone)
  model.add(mesh)
 }else{
  const high=zone==='chin'||zone==='cheek'||zone==='face'
  mesh=new T.Mesh(high?headBones:zone==='gut'?lowerBones:chestBones,localBone)
  if(high){mesh.scale.set(.86,.91,.875);mesh.position.y=-.008;head.add(mesh)}
  else body.add(mesh)
 }
 mesh.renderOrder=201
 return mesh
}
const contactFrames=5,koFrames=contactFrames+15
const passes=[]
export function reveal(f,ko){
 if(reducedMotion.matches){f.flash=f.scan=0;return}
 f.flash=contactFrames+(!ko&&f.hardHit?1:0)
 // Show the full rig from first contact through the longer knockout hold.
 f.scan=ko?koFrames:0
 f.unseenHit=true
}
export function advanceHit(f,stop){
 if(!stop)f.unseenHit=false
 if(f.flash>0)f.flash--
 if(f.scan>0)f.scan--
}
export function showingBones(f){
 return f.scan>0&&!reducedMotion.matches
}
export function flashing(f){
 return f.flash>0&&!reducedMotion.matches
}
// Only swap materials on the affected character. Do not edit the shared
// suit materials, the prop in a hand, the droplets or the room lighting.
export function showHits(cast,stop){
 for(let i=passes.length-1;i>=0;i--){
  const {f,at,mesh,detail,original}=passes[i]
  if(at===f.impactAt&&cast.includes(f)&&(mesh?showingBones(f):flashing(f)))continue
  for(const [o,m,order] of original){o.material=m;o.renderOrder=order}
  if(detail){
   detail.removeFromParent()
   if(detail.geometry!==headBones&&detail.geometry!==lowerBones&&detail.geometry!==chestBones)detail.geometry.dispose()
  }
  if(mesh){mesh.geometry.dispose();radiographs.remove(mesh)}
  passes.splice(i,1)
 }
 for(const f of cast){
  // If a slow display skipped the flash, use one remaining held
  // frame. Never displace a skeleton frame or delay the next input.
  const missed=f.unseenHit&&stop>0&&f.hp>0&&!reducedMotion.matches
  f.unseenHit=false
  const bones=showingBones(f)
  if(!bones&&!flashing(f)&&!missed)continue
  if(passes.some(o=>o.f===f))continue
  const original=[]
  f.rig.model.traverse(o=>{
   if(!o.isMesh)return
   original.push([o,o.material,o.renderOrder])
   o.renderOrder=200
   o.material=silhouette
  })
  passes.push({f,at:f.impactAt,original,mesh:bones?build(f.rig):null,detail:bones?null:localBones(f)})
 }
}

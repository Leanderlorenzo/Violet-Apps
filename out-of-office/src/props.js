import {T,V,smooth} from './scene.js'
// Active frames, link and recovery, reach, hit, freeze, scenery force.
// A different lead-in and follow-through accompany each contact path.
const motion={
 hinge:   [17,21,29,38,1.418,41,11,2.433],
 swipe:  [14,19,25,33,1.438,32,9,2.06],
 scoop:  [11,14,19,27,1.187,25,7,1.12],
 ring:   [11,14,29,36,1.189,12,5,1.04],
 crack:  [21,25,29,36,1.284,27,8,1.82],
 press:  [16,21,27,39,1.43,43,11,2.4],
 crash:  [21,25,35,46,1.566,56,13,3.331],
 heave:  [18,23,30,42,1.447,46,11,2.68],
 bouquet:[16,20,25,35,1.477,38,10,2.26],
 fan:    [12,16,21,28,1.32,21,6,1.073],
 pole:   [20,23,33,43,2.044,41,11,2.313]
}
const profiles={
 chair:'crash',stool:'heave',monitor:'press',tower:'heave',laptop:'hinge',
 mug:'scoop',keys:'swipe',binder:'swipe',phone:'ring',tablet:'swipe',radio:'ring',
 planter:'heave',pot:'bouquet',vase:'bouquet',lamp:'bouquet',calculator:'ring',bottle:'heave',
 fruit:'scoop',flag:'pole',tray:'press',carton:'heave',cushion:'press',wood:'swipe',
 hingeer:'fan',paper:'fan',slat:'swipe',panel:'press',wheel:'heave',mouse:'scoop',brewer:'heave',
 lid:'press',server:'press',seat:'press',stand:'swipe',plate:'swipe'
}
export function objectType(o){
 const {tag,a}=o
 if(tag==='joint')return a.kind==='chair'?'chair':a.kind==='pot'?'planter':null
 if(tag==='monitor'&&a.kind==='monitor')return null
 if(tag==='section'){
  if(a.kind==='chair')return o.mass>1.5?'wheel':'seat'
  return a.kind==='cabinet'&&o.mass===2.26?'tray':a.kind==='copier'&&o.mass===1.86?'tray':null
 }
 if(tag==='splinter')return 'wood'
 if(tag==='fabric')return 'panel'
 if(tag==='rail')return 'slat'
 return profiles[tag]?tag:null
}
export function plan(tag){
 const path=profiles[tag]||'swipe',data=motion[path]
 return {tag,path,data,second:path==='ring'?motion.crack:null,
   release:path==='ring'?25:data[1]+1,
   two:['hinge','crash','press','heave','pole'].includes(path),
   heavy:['hinge','crash','heave','press','pole'].includes(path)}
}
const end=V(),hold=V(),q=new T.Quaternion()
export function carry(f){
 const {node}=f.prop,{path,tag,two,data}=f.tool,d=f.face,t=f.time
 const [a,b]=f.rig.limbs
 const u=smooth((t-2)/(two?5:4)),s=smooth((t-(data[0]-6))/6)
 const hand=a.fist.localToWorld(V(0,.071,.012))
 const raised=smooth((t-5)/6)
 if(two)hand.lerp(b.fist.localToWorld(V(0,.071,.012)),.5)
 hold.set(0,0,0)
 let rx=0,ry=0,rz=0
 if(path==='crash'){
  // Grip the two edges of the seat. Carry the weight forward over
  // both arms and keep the underside clear of the fighter's head.
  ry=d*(.678-.411*s);rz=d*(.173-1.407*s)
  hold.set(.073*d*s,.091*raised,.021+.124*s)
 }else if(path==='hinge'){
  ry=d*(.711+.857*s);rz=d*(.547-1.051*s);rx=-.887*s
  hold.set(d*.059,.102,.096)
 }else if(path==='press'){
  ry=(tag==='laptop'?.615:.827)*d;rz=d*(.388-.541*s)
  hold.set(.079*d,.019,.064)
 }else if(path==='heave'){
  ry=.661*d;rz=d*(.422-.888*s)
  hold.set(.079*d,.121,0)
 }else if(path==='pole'){
  ry=d*1.484;rx=-.443;rz=d*(.889-2.433*s)
  hold.set(d*(s-.5)*.74,.081,0)
 }else if(path==='bouquet'){
  ry=d*.438;rz=d*(.715-1.934*s);rx=.11
  hold.set(d*.063,.039,.01)
 }else if(path==='ring'){
  const cross=smooth((t-16)/5)
  ry=d*(.139+1.307*s-1.39*cross);rz=d*(.246-.952*s+1.756*cross)
  hold.set(.041*d,.012,.016)
 }else if(path==='scoop'){
  ry=1.28*d;rz=d*(.541-1.467*s)
  hold.set(d*.088,.029,0)
 }else{
  ry=d*(.22+1.339*s);rz=d*(.41-1.506*s)
  rx=path==='fan'?1.352:.961
  hold.set((tag==='keys'?.145:.089)*d,.047,.028)
 }
 q.setFromEuler(angles.set(rx,ry,rz,'ZXY'))
 end.copy(hand).add(hold)
 node.position.copy(f.propFrom).lerp(end,u)
 node.position.y+=Math.sin(u*Math.PI)*.084
 node.quaternion.copy(f.propRotation).slerp(q,u)
}
const angles=new T.Euler()

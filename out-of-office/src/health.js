import {T,Build,renderer,clamp,reducedMotion,hud} from './scene.js'

// A narrow enamel gauge in the same pixel grid as the office. The dark
// recess, raised rim and glassy bands are separate faces of solid meshes.
const gauge=new T.Scene(),cam=new T.OrthographicCamera(0,1,1,0,.1,110)
const enamel=new T.MeshBasicMaterial({vertexColors:true})
const rail=new T.Group()
gauge.add(rail)
const length=106
cam.position.z=70
function bevel(b,col,x,y,z,w,h,d){
 const block=new T.BoxGeometry(1,1,1)
 const p=block.attributes.position
 for(let j=0;j<p.count;j++)p.setX(j,p.getX(j)+p.getY(j)*h*.34/w)
 b.add(block,col,x+w*.5,y,z,w,h,d)
 block.dispose()
}
const trim=new Build()
bevel(trim,0x101526,-5,-1,0,length+10,12,2)
bevel(trim,0x576176,-5,0,1,length+10,11.6,1.5)
bevel(trim,0xd5e6ed,-4,.45,2,length+8,10.5,1.2)
bevel(trim,0x647584,-2,.26,3,length+4,8.9,1)
bevel(trim,0x15192c,-1,0,4,length+2,8,1.1)
bevel(trim,0xffffff,-3,5.2,4,length+8,.85,.7)
bevel(trim,0x677891,-5,-5,4,length+9,1,.7)
for(let i=0;i<3;i++)bevel(trim,0x9aabd3,length+7+i*3,0,2,1.4,9-i*2,1.1)
trim.mesh(rail,enamel,false)
function bar(colors,z){
 const b=new Build()
 b.box(colors[2],.5,0,0,1,6.8,1)
 b.box(colors[0],.5,2.8,.54,1,1.2,.3)
 b.box(colors[1],.5,1.1,.55,1,2.25,.31)
 b.box(colors[3],.5,-2.61,.56,1,1.49,.32)
 const m=b.mesh(rail,enamel,false);m.position.z=z
 return m
}
const lost=bar([0xffe6eb,0xe79686,0xc65b57,0x852c40],5.2)
const live=bar([0xfff7ca,0xffde72,0xffad36,0xe45d24],6.7)
const low=bar([0xffc19b,0xff805a,0xf84631,0xb5222b],6.7)
let value=1,trail=1,wait=0,lastW=0,lastH=0
export function health(hp,reset=false){
 const ratio=clamp(hp/100)
 if(ratio<value)wait=14
 if(reset||ratio>value||reducedMotion.matches){wait=0;trail=ratio}
 else if(wait>0)wait--
 else trail=Math.max(ratio,trail-Math.max(.006,(trail-ratio)*.152))
 value=ratio
}
export function meter(){return [value,trail]}
export function paintHealth(){
 const {width:w,height:h}=renderer.domElement
 if(lastW!==w||lastH!==h){
  lastW=w;lastH=h
  Object.assign(cam,{right:w,top:h});cam.updateProjectionMatrix()
 }
 rail.scale.set(hud.scale,hud.scale,1)
 rail.position.set(hud.x,hud.y,0)
 live.visible=value>.25;low.visible=value>0&&value<=.25
 lost.visible=trail>value+.001
 low.scale.x=live.scale.x=Math.max(.01,length*value)
 lost.scale.x=Math.max(.01,length*trail)
 renderer.autoClear=false
 renderer.clearDepth()
 renderer.render(gauge,cam)
 renderer.autoClear=true
}

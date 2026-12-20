import * as T from 'three'
import {castType,enamel} from './wordmark.js'

// Set the two lines together, then let the raised numerals move independently.
// All geometry is cached. Repeated hits only change transforms and highlights.
const stage=new T.Scene(),lens=new T.OrthographicCamera(0,1,1,0,.1,500)
const mark=new T.Group(),digits=new T.Group(),ivory=enamel(),gold=enamel(true)
const numbers=[]
let label,previous=0,places=1
lens.position.z=200
export function prepareCombo(renderer){
 label=new T.Mesh(castType([
  {text:'HIT',x:0,y:18,width:164,size:.81},
  {text:'-',x:182,y:79,width:194,size:.94},
  {text:'-',x:182,y:48,width:157,size:.94},
  {text:'-',x:182,y:17,width:120,size:.94},
  {text:'COMBO',x:0,y:-100,width:370}
 ]),ivory)
 mark.add(digits,label)
 stage.add(mark)
 for(let n=0;n<10;n++){
  numbers.push(castType([{text:String(n),x:-34,y:-50,width:68}]))
 }
 setNumber(2)
 renderer.compile(stage,lens)
}
function setNumber(count){
 const text=String(count)
 while(digits.children.length<text.length)digits.add(new T.Mesh(numbers[0],gold))
 for(let i=0;i<digits.children.length;i++){
  const m=digits.children[i]
  m.visible=i<text.length
  if(!m.visible)continue
  m.geometry=numbers[Number(text[i])]
  m.position.x=80*(i-(text.length-1)*.5)
 }
 places=text.length
 previous=count
}
function ease(t){
 t=Math.max(0,Math.min(1,t))
 return t*t*(3-2*t)
}
export function drawCombo(renderer,hud,{count,age,remaining},still){
 if(count!==previous)setNumber(count)
 const {width:w,height:h}=renderer.domElement
 if(lens.right!==w||lens.top!==h){
  Object.assign(lens,{right:w,top:h})
  lens.updateProjectionMatrix()
 }
 // A two-tick accent, a short recoil and a long readable hold.
 const peak=still?0:1-ease((age-2)/6)
 const recoil=still?0:ease((age-5)/3)*(1-ease((age-8)/6))
 const exit=still?0:1-ease(remaining/8)
 const force=Math.min(1,(count-2)/3)
 const kick=peak*(.186+force*.085)-recoil*.038
 const scale=Math.min(w/910,h/470)*.222
 const size=2.36*(1+kick)
 const advance=places===1?0:112
 digits.scale.set(size*(places===1?1:1.44/places),size,size)
 digits.position.set(101+advance*.5,0,22)
 digits.rotation.y=-peak*.29
 label.position.set(215+advance+kick*(places===1?71:109),-5,0)
 const zoom=scale*(1+force*.043+peak*.042-exit*.14)
 mark.scale.setScalar(zoom)
 mark.rotation.z=.063+peak*.029-recoil*.018
 mark.position.set(hud.x+(17-730*exit*exit)*scale,hud.y-19*hud.scale-198*scale,0)
 gold.uniforms.sweep.value=still?-2:(age-3)*.129
 ivory.uniforms.sweep.value=still?-2:(age-6)*.163
 renderer.autoClear=false
 renderer.clearDepth()
 renderer.render(stage,lens)
 renderer.autoClear=true
}

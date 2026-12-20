import {buttons} from './lettering.js'
import {paper} from './ink.js'

// The original Night Prints brush and its scored lettering share one sheet.
// Keep the tooth of the paper, even on the inverted Nightmare cover.
let negative
function brush(c,y,w,h,inverse){
 if(inverse&&!negative){
   const ctx=paper(960,278)
   ctx.drawImage(buttons,0,0)
   const image=ctx.getImageData(0,0,960,278),d=image.data
   for(let i=0;i<d.length;i+=4)d[i]=d[i+1]=d[i+2]=255-d[i]
   ctx.putImageData(image,0,0)
   negative=ctx.canvas
 }
 c.drawImage(inverse?negative:buttons,0,0,960,278,-w/2,y-h/2,w,h)
}
export function underline(c,y,w,inverse){
 brush(c,y,w,9,inverse)
}
const letters='ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'
const widths={D:.61,E:.53,A:.53,W:.85,S:.5,T:.58,I:.13,J:.45,M:.74,O:.55,N:.57,' ':.32,1:.34}
const units=k=>widths[k]??.51
const labels=new Map()
function inscription(text,height,max,inverse){
 const key=[text,height,max,inverse].join('/')
 if(!labels.has(key)){
   const gap=text==='RIDE OUT'?.138:.11
   const length=[...text].reduce((n,k)=>n+units(k)+gap,-gap)
   const span=Math.min(length*height,max)
   const s=paper(Math.ceil(span*3+12),Math.ceil(height*3.84+8))
   s.translate(6,s.canvas.height*.5);s.scale(span*3/length,height*3)
   const weight=Math.max(.3,1.37-height*.029)
   for(let i=0;i<text.length;i++){
     const k=text[i],w=units(k),index=letters.indexOf(k)
     if(index>=0){
       const size=1+.038*Math.sin(i*2.24+k.charCodeAt(0))
       s.save();s.translate(w*.5,.022*Math.cos(i*8));s.rotate((i%3-1)*.026-.035)
       // The thin pen needs a little extra coverage at phone scale.
       for(let z=0;z<9;z++){
         const a=z*Math.PI/4,r=z===8?0:weight/(3*height)
         s.globalAlpha='DEAWST'.includes(k)?(z===8?.88:.32):.96
         s.drawImage(buttons,2+96*(index%10),282+160*Math.floor(index/10),92,156,
           -w/2+r*Math.cos(a),-size/2+r*Math.sin(a),w,size)
       }
       s.restore()
     }
     s.translate(w+gap,0)
   }
   s.resetTransform()
   s.globalCompositeOperation='source-in'
   s.fillStyle=inverse?'#fafafa':'#101010'
   s.fillRect(0,0,s.canvas.width,s.canvas.height)
   labels.set(key,s.canvas)
 }
 return labels.get(key)
}
export function action(c,x,y,text,pressed,size=28,width=268,inverse=false){
 const title=text==='RIDE OUT'
 const label=inscription(text,size,width*.59,inverse)
 c.save();c.translate(x,y);c.rotate(title?-.025:-.018)
 if(pressed){c.scale(.955,.955);c.globalAlpha*=.85}
 const dy=title?-3:-2,h=Math.min(116,size*4)
 // A second pass under long words fills the gap between the two dry tips.
 if(label.width/3>width*.46)brush(c,dy+h*.065,width*.9,h*.78,inverse)
 brush(c,dy,width,h,inverse)
 c.drawImage(label,-label.width/6,-label.height/6,label.width/3,label.height/3)
 c.restore()
}

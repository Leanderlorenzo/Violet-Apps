// The same two pigment samples are used at every zoom. Terrain follows the
// world, including wear in the shadow ink. No per-frame readback of the playfield.
import {plate} from './lettering.js'
import {paper,clamp} from './ink.js'
let sky,wear
function weave(){
 const s=paper(620,1272)
 s.drawImage(plate,0,0)
 sky=s.getImageData(0,0,620,342).data
 const stock=s.getImageData(0,1020,620,252).data
 const c=paper(904,1452),a=c.createImageData(904,1452)
 // Stagger each impression. Cross-fade across the last fibres of the
 // preceding one so no edge cuts through the lamp circle.
 for(let y=0;y<1452;y++)for(let x=0;x<904;x++){
   const i=(y*904+x)*4
   const Y=y+Math.round(7*Math.sin(x*.018)+3*Math.sin(.042*x))+226
   const row=Math.floor(Y/202),u=Y%202
   const xx=(x+row*193)%600,vv=fold(x+row*197,618)
   const v1=stock[(u*620+vv)*4+1],v2=u<48?stock[((u+202)*620+fold(x+(row-1)*197,618))*4+1]:0
   const f=clamp(u/48)
   const relief=(u>=48?v1:v1*f+v2*(1-f))-26
   const fiber=sky[((y%282+43)*620+xx)*4+1]-89
   const v=relief*.74+fiber*.58
   a.data[i]=v>0?241:15
   a.data[i+1]=v>0?235:12
   a.data[i+2]=v>0?216:17
   a.data[i+3]=Math.min(118,Math.abs(v)*1.52)*clamp(Math.min(y,1451-y,x,903-x)/38)
 }
 c.putImageData(a,0,0)
 wear=c.canvas
}
const fold=(x,n)=>Math.abs(((x%(2*n))+2*n)%(2*n)-n)
export function vermilion(raw,key,dread){
 if(!sky)weave()
 const [i,j]=key.slice(1).split(',').map(Number)
 const d=new Uint8ClampedArray(raw.length),base=dread?225:191
 for(let y=0,p=0;y<384;y++){
   const v=(fold(y+j*384+123,289)+44)*620
   for(let x=0;x<384;x++,p+=4){
     const u=fold(x+i*384,619),k=(u+v)*4
     const l=raw[p],shade=(l-base)*.63
     const ink=clamp((base-l-24)/85)
     const white=dread?.22:0
     const r=sky[k],g=sky[k+1],b=sky[k+2]
     d[p]=(r+shade+white*86)*(1-ink)+ink*26
     d[p+1]=(g+shade+white*125)*(1-ink)+ink*21
     d[p+2]=(b+shade+white*99)*(1-ink)+ink*25
     d[p+3]=255
   }
 }
 return d
}
export function stainLight(map){
 // Preserve each bulb's intensity and distance, but give the edge of its
 // pool a narrow dry pigment ridge before the black field starts.
 const out=new Uint8ClampedArray(map.length)
 for(let i=0;i<map.length;i+=4){
   let a=map[i+3]/255
   const dark=clamp((a-.22)*1.88)
   out[i]=21+(1-dark)*29
   out[i+1]=19+(1-dark)*7
   out[i+2]=24+(1-dark)*7
   out[i+3]=255*(.56*a+.44*dark)
 }
 return out
}
export function varnish(c,w,h,x,y){
 if(!wear)weave()
 c.save();c.globalAlpha=.68
 const dx=452,dy=726
 for(let v=Math.floor((y-38)/dy)*dy;v<y+h+38;v+=dy)
   for(let u=Math.floor((x-38)/dx)*dx;u<x+w+38;u+=dx)c.drawImage(wear,u,v,dx,dy)
 c.restore()
}

import {paper,clamp} from './ink.js'
const {cos,sin,PI,exp,hypot,min,max}=Math
const beat=(t,at,d)=>exp(-(((t-at)/d)**2))
// Registration in quarter-scan coordinates. Work on a double-density plate.
// Each part stores the original marks within its outline; no synthetic eyes.
function part(source,pts){
 const xs=pts.filter((_,i)=>i%2===0),ys=pts.filter((_,i)=>i%2)
 const x=Math.floor(min(...xs)),y=Math.floor(min(...ys)),s=paper(Math.ceil(max(...xs))-x,Math.ceil(max(...ys))-y,2)
 s.translate(-x,-y);s.beginPath()
 for(let i=0;i<pts.length;i+=2)s.lineTo(pts[i],pts[i+1])
 s.closePath();s.clip();s.drawImage(source,0,0,380,800)
 return c=>c.drawImage(s.canvas,x,y,s.canvas.width/2,s.canvas.height/2)
}
function hinge(c,art,x,y,a){
 c.save();c.translate(x,y);c.rotate(a);c.translate(-x,-y);art(c);c.restore()
}
function limb(source,[x,y],[u,v],r){
 const L=hypot(u-x,v-y),a=(u-x)/L,b=(v-y)/L,over=min(3,r*.52)
 const pair=(x,y,q)=>[x+a*q+b*r,y+b*q-a*r,x+a*q-b*r,y+b*q+a*r]
 const [m,n,j,k]=pair(u,v,over)
 const art=part(source,[...pair(x,y,-over),j,k,m,n])
 return (c,[X,Y],[U,V])=>{
   const angle=Math.atan2(V-Y,U-X)-Math.atan2(b,a)
   c.save();c.translate(X,Y);c.rotate(angle)
   const delta=hypot(U-X,V-Y)/L-1
   c.transform(1+a*a*delta,b*a*delta,a*b*delta,1+b*b*delta,0,0)
   c.translate(-x,-y);art(c);c.restore()
 }
}
function ridge(base,ink){
 const body=part(ink,[126,362,130,337,165,303,222,310,238,352,233,370,229,386,214,394,183,397,159,386,132,378])
 const head=part(ink,[207,355,236,362,246,371,246,382,250,386,231,388,214,395])
 const jawL=part(ink,[228,384,237,383,240,402,228,398])
 const jawR=part(ink,[237,380,253,383,252,401,242,399,240,386])
 const chains=[
   [[140,372],[132,454],[119,505],[117,536]],
   [[169,379],[162,456],[154,510],[153,534]],
   [[200,387],[198,454],[205,504],[207,534]],
   [[219,381],[224,441],[228,501],[232,535]],
   [[234,371],[257,350],[272,436],[277,492],[283,541]]
 ]
 const stems=chains.map((p,i)=>p.slice(1).map((pt,j)=>limb(ink,p[j],pt,i===4&&j<2?7:5.4)))
 return (c,t)=>{
   c.drawImage(base,0,0,380,800)
   const phase=t%9,look=beat(phase,3.72,.45)+.55*beat(phase,6.98,.89)
   const dx=4.6*sin(t*1.02)+3.6*look,dy=3.3*sin(t*1.52)+3.6*look
   const angle=.052*sin(t*1.26)+.085*look
   const hx=dx+52*(cos(angle)-1)-13*sin(angle),hy=dy+52*sin(angle)+13*(cos(angle)-1)
   chains.forEach((p,i)=>{
     const lift=beat(phase,1.65+i*.36,.23)
     const m=p.map(([x,y],j)=>{
       const s=(p.at(-1)[1]-y)/(p.at(-1)[1]-p[0][1])
       const bend=(j===1?1:j===2?.56:0)*(3.8*sin(t*1.57-i)+lift*7)
       return [x+dx*s-(y-355)*angle*s+bend,y+dy*s+(x-180)*angle*s-1.25*Math.abs(bend)]
     })
     stems[i].forEach((f,j)=>f(c,m[j],m[j+1]))
   })
   c.save();c.translate(dx,dy);hinge(c,body,180,355,angle);c.restore()
   c.save();c.translate(hx,hy);c.translate(226,370);c.rotate(angle*1.38);c.translate(-226,-370)
   const gape=.09+.3*look+.07*sin(t*4.7)
   hinge(c,jawL,234,386,gape);hinge(c,jawR,242,386,-gape)
   head(c);c.restore()
 }
}
function overhead(base,ink,moon){
 const [px,py]=moon?[202,391]:[199,270]
 const eyes=moon?[[190.7,430.4,8],[210.5,428.4,8]]:[[192.9,296.3,5.3],[211.45,297,5.3]]
 const pupils=eyes.map(([x,y,r])=>part(ink,Array.from({length:24},(_,i)=>[x+r*.84*cos(i*PI/12),y+r*.84*sin(i*PI/12)]).flat()))
 const body=ink.getContext('2d')
 for(const [x,y,r] of eyes)body.drawImage(ink,(x-r)*2,(y-r-15)*2,4*r,4*r,(x-r)*2,(y-r)*2,4*r,4*r)
 const face=part(ink,moon?[175,375,223,375,231,399,245,421,236,440,229,447,215,449,193,451,175,445,162,428,168,403]:
 [156,248,217,248,225,285,219,304,216,310,206,311,197,312,187,310,171,300,153,285])
 const fangs=moon?[
   [191,444,1,[182,437,201,443,200,477,182,484,179,461]],
   [221,445,-1,[214,441,229,439,233,469,215,487,211,479]],
   [236,433,-.82,[231,428,250,428,252,477,237,478,235,446,230,439]],
   [180,439,.77,[171,433,183,434,183,459,171,459]]
 ]:[
   [190,306,1,[181,301,201,301,202,329,181,326]],
   [212,306,-1,[202,300,221,301,220,327,204,330]]
 ]
 const jaws=fangs.map(([x,y,d,shape])=>[x,y,d,part(ink,shape)])
 // The distant joints share silhouette edges with the ground. Apply a lateral
 // bend only along the upper and lower lengths. The ends stay planted.
 const bends=moon?[[42,129,402,460,546],[289,361,404,497,585]]:[[19,103,261,411,552],[229,292,308,423,551],[296,380,258,392,621]]
  return (c,t)=>{
   c.drawImage(base,0,0,380,800)
   const q=t%8.92,shift=beat(q,3.41,.55)+.63*beat(q,6.68,.34)
   const sway=sin(t*.94),breath=sin(t*1.65)
   const x=3.5*sway-3.5*shift,y=3*breath+(moon?11:8)*shift
   bends.forEach(([l,r,top,joint,end],k)=>{
     const bend=sin(t*1.38+k*2)+1.6*beat(q,2.1+k*.39,.32)
     const dx=bend*(moon?1.45:2.8)
     for(const [a,b,offset,slope] of [[top,joint,0,dx/(joint-top)],[joint,end,dx,-dx/(end-joint)]]){
       c.save()
       c.translate(l+offset,a)
       c.transform(1,0,slope,1,0,0)
       c.drawImage(base,l*2,a*2,(r-l)*2,(b-a)*2,0,0,r-l,b-a)
       c.restore()
     }
   })
   if(moon){
     c.save();c.beginPath();c.moveTo(168,389);c.quadraticCurveTo(192,395,234,388);c.quadraticCurveTo(229,399,225+x,413+y);c.lineTo(176+x,413+y);c.closePath();c.clip()
     c.drawImage(base,319,714,140,66,167,385,70,44);c.restore()
   }
   c.save();c.translate(px+x,py+y);c.rotate(sway*.069+.13*shift-.095*beat(q,5.09,.31));c.translate(-px,-py)
   const gape=.041+.042*sin(t*3.75)+.29*shift+.14*beat(q,4.18,.09)
   for(const [a,b,d,f] of jaws)hinge(c,f,a,b,d*gape)
   face(c)
   eyes.forEach(([a,b],i)=>{
     const blink=1-.985*beat(q,1.84+i*.028,.085)-.965*beat(q,5.84,.112)
     c.save();c.translate(a,b);c.scale(1,blink);c.translate(-a,-b);pupils[i](c);c.restore()
   })
   c.restore()
 }
}


export function puppet(edition,plate){
 const moon=edition==='moon',far=edition==='ridge'
 const base=paper(760,1600),ink=paper(760,1600)
 base.drawImage(plate,0,0,760,1600)
 const pixels=base.getImageData(0,0,760,1600),d=pixels.data,raw=new Uint8ClampedArray(760*1600)
 const overlay=ink.createImageData(760,1600),fg=overlay.data
 for(let i=0;i<raw.length;i++){
   let k=i*4
   const v=.22*d[k]+.69*d[k+1]+.09*d[k+2]
   raw[i]=moon?v:far?(v-18)*1.13:(v-33)*1.14
 }
 const sample=(x,y)=>raw[Math.round(y*2)*760+Math.round(x*2)]
 for(let j=0;j<1600;j++)for(let i=0;i<760;i++){
   const x=i/2,y=j/2,k=(j*760+i)*4
   let v=raw[k/4],ref=v,alpha=0
   if(moon&&y>258&&y<365&&x>104&&x<249){
     const w=clamp(min(y-258,365-y,x-104,249-x)/10)
     v=v*(1-w)+sample(x,y-207)*w
   }
   if(far&&x>111&&x<292&&y>302&&y<543&&(y>367||x>126)){
     if(y<511||Math.abs(x-(117+(536-y)*.105))<4||Math.abs(x-154)<4||
        Math.abs(x-207)<4||Math.abs(x-231)<4||Math.abs(x-(283+(y-541)*.12))<4){
       ref=sample(300+x%60,y<515?y:510+y%5)
       alpha=clamp((175-v)/76)
     }
   }else if(moon){
     if(x>=163&&x<251&&y>=377&&y<485){
       const r=hypot(x-198.8,y-468.5)
       const sky=sample(x,510+y%27)
       const disk=sample(199+(x-199)*.51,483+y%6)
       const light=clamp((32-r)/2)
       const fill=sky*(1-light)+disk*light
       const a=clamp((y-395)/5)*clamp((y-394-Math.abs(x-203)*.14)/5)
       ref=v+(fill-v)*a
       alpha=clamp((y-378)/8)*clamp((fill-v-9)/(fill-44))*clamp((y-378-Math.abs(x-204)*.47)/5)
       v=v+(ref-v)*(1-clamp(alpha*4))*clamp((y-399)/5)
       if(hypot(x-190.7,y-430.4)<6||hypot(x-210.5,y-428.4)<6){alpha=1;v=raw[k/4]}
     }
   }else if(!far&&x>151&&x<235&&y>248&&y<329){
     const sky=sample(151+x%37,y+39)-19
     const a=clamp((y-270-Math.abs(x-202)*.35)/7)*clamp((x-151)/22)*clamp((Math.min(235,227+(y-281)*.46)-x)/7)
     ref=v+(sky-v)*a
     alpha=clamp((sky-v-21)/(sky-55))*clamp((y-248)/11)*clamp((226-x)/3)*clamp((x-151)/22)
     v=v+(ref-v)*(1-clamp(alpha*4))*clamp((y-278)/5)*clamp((329-y)/8)
     if(hypot(x-193,y-296)<5||hypot(x-211.5,y-297)<5){alpha=1;v=raw[k/4]}
   }
   if(alpha){
     const s=alpha===1?v:clamp((v-ref*(1-alpha))/alpha,15,255)
     fg[k]=fg[k+1]=fg[k+2]=s;fg[k+3]=255*alpha
     v=v+(ref-v)*clamp(alpha*(far?11:4))
   }
   d[k]=d[k+1]=d[k+2]=v
 }
 base.putImageData(pixels,0,0);ink.putImageData(overlay,0,0)
 return far?ridge(base.canvas,ink.canvas):overhead(base.canvas,ink.canvas,moon)
}

// Shared charcoal, bone and the occasional dark red stain. All coordinates are logical pixels.
export const K='#09090b', W='#f5f4f0', TAU=2*Math.PI
export const clamp=(v,a=0,b=1)=>Math.min(b,Math.max(a,v))
export function seed(n){return ()=>{n=(Math.imul(n,1664525)+1013904223)>>>0;return n/4294967296}}
export function paper(w,h,scale=1) {
  const canvas=document.createElement('canvas')
  canvas.width=Math.round(w*scale);canvas.height=Math.round(h*scale)
  const c=canvas.getContext('2d')
  c.scale(scale,scale);c.lineCap='round';c.lineJoin='round'
  return c
}
export function line(c,color,width,...pts){
  c.strokeStyle=color;c.lineWidth=width;c.beginPath();c.moveTo(pts[0],pts[1])
  for(let i=2;i<pts.length;i+=2)c.lineTo(pts[i],pts[i+1])
  c.stroke()
}
export function fill(c,color,...pts){
  c.fillStyle=color;c.beginPath();c.moveTo(pts[0],pts[1])
  for(let i=2;i<pts.length;i+=2)c.lineTo(pts[i],pts[i+1])
  c.closePath();c.fill()
}
export function oval(c,color,x,y,w,h=w,r=0){
  c.beginPath();c.ellipse(x,y,Math.abs(w),Math.abs(h),r,0,TAU);c.fillStyle=color;c.fill()
}
export function stroke(c,ink,x,y,X,Y,a,b) {
  const dx=X-x,dy=Y-y,h=Math.hypot(dx,dy)||1,p=dy/h,q=-dx/h
  fill(c,ink,x+p*a,y+q*a,X+p*b,Y+q*b,X-p*b,Y-q*b,x-p*a,y-q*a)
}
export function mist(c,x,y,r,colors){
  const g=c.createRadialGradient(x,y,0,x,y,r)
  for(const [at,s] of colors)g.addColorStop(at,s)
  c.fillStyle=g;c.fillRect(x-r,y-r,r*2,r*2)
}
export function wash(c,x,y,w,h,colors){
  const g=c.createLinearGradient(x,y,x,y+h)
  for(const [at,s] of colors)g.addColorStop(at,s)
  c.fillStyle=g;c.fillRect(x,y,w,h)
}
export function grain(){
  const c=paper(342,397),img=c.createImageData(342,397),d=img.data,r=seed(46)
  for(let i=0;i<d.length;i+=4){
    const v=r()<.49?0:255
    d[i]=d[i+1]=d[i+2]=v;d[i+3]=(r()**1.6)*44
  }
  c.putImageData(img,0,0)
  for(let i=0;i<130;i++){
    let x=r()*342,y=r()*397
    line(c,r()<.5?'#0002':'#fff2',.4+r(),x,y,x+r()*7,y+r()*3)
  }
  return c.canvas
}
export function texture(c,noise,w,h,t,alpha=.82,native=false){
  c.save();c.globalAlpha=alpha
  // On slower renderers sample the grain pixel-for-pixel, without
  // filtering the whole field a second time.
  if(native)c.resetTransform()
  else c.scale(.79,.79)
  const x=(t*9|0)*71%342,y=(t*9|0)*47%397
  c.translate(-x,-y)
  c.fillStyle=c.createPattern(noise,'repeat')
  c.fillRect(x,y,native?c.canvas.width:w/.79,native?c.canvas.height:h/.79);c.restore()
}
export function swatch(c,x,y,w,h,color){
  const r=seed(71);c.save();c.translate(x,y);c.rotate(-.021)
  c.fillStyle=color;c.fillRect(-w*.46,-h*.46,w*.92,h*.92)
  for(let i=0;i<h*2;i++){
    const yy=(r()-.5)*h
    line(c,color,.4+r()*2.3,-w*.45-r()*w*.071,yy,0,yy+1-r()*2,w*.45+r()*w*.061,yy-r()*3)
  }
  for(let i=0;i<48;i++){
    const k=(r()-.5)*w,x=r()*15,u=(r()-.5)*h
    line(c,'#07070943',r()*.68,k,u,k+x,u-.5)
  }
  c.restore()
}
export function star(c,x,y,s,color=W){fill(c,color,x,y-s,x+s*.2,y-s*.2,x+s*.72,y,x+s*.2,y+s*.2,x,y+s,x-s*.2,y+s*.2,x-s*.72,y,x-s*.2,y-s*.2)}

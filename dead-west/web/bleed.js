import {seed,clamp,oval,paper} from './ink.js'
const {sin,cos,abs}=Math

// Ink follows the original impact. One translucent ragged edge plus thin
// filaments share the same centreline as the airborne fan. Reuse the dry prints.
function print(index){
  const p=paper(162,104,1.25),r=seed(51984+index*451)
  p.translate(62,52)
  const contour=[]
  for(let j=0;j<128;j++){
    const a=j*Math.PI/64
    const u=14+3.1*sin(5*a+index)+2*sin(a*9)+1.6*cos(a*13)+r()*3
    contour.push([(u+6)*cos(a)+5*sin(a*3),u*.68*sin(a)])
  }
  for(let i=0;i<25;i++){
    const a=(r()-.48)*(i<16?1.52:6.28),l=16+55*r()**2
    const x=l*cos(a),y=l*.6*sin(a)
    const size=.23+r()*1.39,tip=.04+r()*.45
    const bend=r()*5-2.5
    const tx=x*.48,ty=y*.48+bend
    // Stain filaments feather into broken ovals. No hard wedge at either end.
    p.beginPath();p.moveTo(0,0);p.quadraticCurveTo(tx,ty,x,y)
    p.strokeStyle='#65132654';p.lineWidth=tip+.43;p.stroke()
    for(let j=0;j<=17;j++){
      const f=j/17,b=1-f,s=size*(b*b+tip*.4)
      oval(p,'#61122788',x*f+.39*sin(i+j),y*f+2*b*f*bend,s*2.06+.34,s*.81+.12,a)
    }
    for(let k=0;k<5;k++){
      const s=1+r()*.36
      oval(p,'#67112aba',x*s+r()*3,y*s+r()*4-2,.32+r()*size,.2+r()*.68,a)
    }
  }
  for(let i=0;i<5;i++){
    const spread=1.17-i*.12
    p.fillStyle=['#59132a20','#81152a49','#75152786','#57122490','#3c0a1e86'][i]
    p.beginPath()
    for(const [x,y] of contour)p.lineTo(x*spread+r()*1.9,y*spread+r()*1.7)
    p.closePath();p.fill()
  }
  for(let i=0;i<290;i++){
    const [x,y]=contour[i%128],u=.43+r()*.84
    oval(p,i%3===0?'#d6aeab23':'#32091951',x*u,y*u,r()*.93,r()*.49)
  }
  return p.canvas
}
export function bleeds(){
  const stamps=[]
  return (c,g,visible)=>{
    for(const m of g.stains){
      if(!visible(m.x,m.y,123))continue
      const u=clamp((8.2-m.t)*.27)
      const k=m.k*(.7+.35*(1-Math.exp(-m.t*4.8))+.085*clamp(m.t/4))
      if(m.k<3.3){
        c.globalAlpha=u*.83
        oval(c,'#651226',m.x,m.y,k*.67,k*.39,m.a)
        oval(c,'#90233244',m.x,m.y,k*.94,k*.55,m.a)
        if(m.k>1.6)oval(c,'#73132693',m.x+cos(m.a)*k*.65,m.y+sin(m.a)*k*.65,k*.44,k*.26,m.a)
        continue
      }
      c.save();c.globalAlpha=u*(m.k>15?.92:.67)
      c.translate(m.x,m.y);c.rotate(m.a*.68)
      const id=abs(Math.round(m.x*11+m.y*23))%9,scale=k/21
      c.drawImage(stamps[id]??=print(id),-62*scale,-52*scale,162*scale,104*scale)
      c.restore()
    }
    c.globalAlpha=1
  }
}
export function spray(c,g){
  for(const d of g.drops){
    const x=d.x,y=d.y-d.z
    // The same droplet goes from a stretched bead to a wet footprint.
    // Cap the stretch, even on the fastest impacts. No separate hit sprite.
    const dy=d.dy-d.dz,angle=Math.atan2(dy,d.dx)
    const k=d.k*(.88+.12*clamp(d.z/7)),w=k*(.65+.56*clamp(Math.hypot(d.dx,dy)/176))
    oval(c,'#8c192c56',x,y,w*1.25,k*.69,angle)
    oval(c,'#71162adb',x,y,w,k*.49,angle)
    if(k>1.18){
      oval(c,'#4c0c1e95',x+cos(angle)*w*.44,y+sin(angle)*w*.44,k*.48,k*.34,angle)
      const gap=k*(1.38+clamp(d.z/13))
      oval(c,'#88182ab6',x-gap*cos(angle+.32),y-gap*sin(angle+.32),.27*k,.21*k,angle)
    }
  }
}

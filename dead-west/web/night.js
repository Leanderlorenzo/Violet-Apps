import {K,W,line,fill,stroke,oval,clamp,seed,mist} from './ink.js'
const {sin,cos,abs,hypot,max,min}=Math

// A short dry-brush contact. Irregular but stable in local space.
export function shadow(c,x,y,r,weight=1,phase=null){
  c.save();c.translate(x,y+1);c.rotate(-.13)
  const k=r*weight
  // Hold a drawing for several frames. Only the free ends of the hatching
  // move. Neither the grounding stroke nor the feet change registration.
  const cel=phase===null?0:Math.floor(phase)
  const life=phase===null?0:1
  for(let j=0;j<11;j++){
    const t=j*.61-3.1,reach=(1-.053*t*t)
    const drag=life*sin(j*13.57+cel*2.77)
    const left=-k*reach*(.58+.19*sin(j*86))+drag*1.52
    const right=k*reach*(1.06+.24*sin(j*37))+life*2.45*sin(cel*1.86+j*7.2)
    stroke(c,j%2?'#15131ca1':'#11101999',left,t+.47*cos(j*5)+.52*drag,right,t-.5+sin(j*6)-.71*drag,.52+.23*sin(j)+.085*drag,.08)
  }
  stroke(c,'#131219c9',-k*.53,.86,k*.89,-.5,.79,.16)
  stroke(c,'#191821af',k*.75,-1.8,-k*.74,.4,.74,.14)
  c.restore()
}
export function bat(c,x,y,s,t,bank){
  c.save();c.translate(x,y);c.scale(s,s)
  c.rotate(bank*.35+sin(t*.52)*.07)
  // Shoulder, wrist, and individual tips reverse on different beats.
  const flap=cos(t),tip=cos(t-.72),up=sin(t),spread=.83+.15*sin(t-.25)
  for(const d of [-1,1]){
    c.save();c.scale(d*spread*(1+bank*d*.18),1)
    const wrist=-3-flap*8,end=wrist-7*tip
    c.fillStyle=K;c.beginPath();c.moveTo(0,-2)
    c.quadraticCurveTo(3,-3-flap*3,8+up,wrist)
    c.quadraticCurveTo(13,wrist-(tip*6+1),20,end)
    c.quadraticCurveTo(14,end+1,14,wrist+4)
    c.quadraticCurveTo(10,wrist+1,9,wrist+6)
    c.quadraticCurveTo(6,wrist+3,5,3.4)
    c.quadraticCurveTo(2,1.8,0,5)
    c.fill();c.restore()
  }
  oval(c,K,0,0,2.2,4.6,-bank*.35)
  fill(c,K,-2,-2,-2,-6,0,-4,2,-6,2,-1)
  c.restore()
}

export function graveSoil(c,g,a){
  const {x,y,r,k}=a,rnd=seed((x*131+y*431)|0)
  c.save();c.translate(x,y)
  for(let i=0;i<9;i++){
    oval(c,'#28243514',rnd()*8-4,rnd()*20+3,r*(1.24-.45*rnd()),7+rnd()*8,rnd()*.6-.3)
  }
  for(let i=0;i<44;i++){
    const u=rnd()*6.28,q=r*(.77+rnd()*.94)
    const px=cos(u)*q,py=sin(u)*q+9
    stroke(c,'#202027ab',px,py,px+rnd()*5-1,py-(2+rnd()*10)*(i%2?.34:1),.18+rnd()*.62,.05)
  }
  c.restore()
}

// An extruded headstone. Its top and side faces follow the same camera as
// the utility poles. The contact point always remains on the grave's plinth.
export function stone(c,g,a){
  const {x,y,r,k}=a,t=g.time,rnd=seed((x*131+y*431)|0)
  const lean=(rnd()-.5)*.26,angle=(rnd()-.5)*.72
  const dx=(x-g.player.x)*.00053+lean,dy=1-(y-g.player.y)*.00053
  const proj=([u,z],v=0)=>[x+cos(angle)*u-sin(angle)*v+dx*z,y-dy*z+.48*(sin(angle)*u+cos(angle)*v)]
  function plate(points,depth,tone){
    const front=points.map(p=>proj(p,depth)),back=points.map(p=>proj(p,-depth))
    const edges=[]
    for(let i=0;i<points.length;i++){
      const j=(i+1)%points.length
      const v=[front[i],back[i],back[j],front[j]]
      const h=points[j][1]-points[i][1]
      const top=points[j][0]-points[i][0]
      edges.push({v,top:top>abs(h),order:(points[i][0]+points[j][0])*sin(angle)})
    }
    edges.sort((a,b)=>a.order-b.order)
    for(const e of edges){
      const q=e.v.flat()
      fill(c,e.top?'#99999c':'#292930',...q)
      line(c,K,.95,...q,q[0],q[1])
    }
    fill(c,tone,...front.flat())
    line(c,'#121218',1.6,...front.flat(),...front[0])
    c.save()
    c.beginPath()
    for(const p of front)c.lineTo(...p)
    c.closePath();c.clip()
    for(let j=0;j<70;j++){
      const u=(rnd()-.5)*r*2.2,z=rnd()*66
      stroke(c,j%4?'#10111566':'#d6d5cf88',...proj([u,z],depth),...proj([u-1-rnd()*4,z-2-rnd()*9],depth),.37+rnd()*.52,.06)
    }
    c.restore()
    return (path,w=.85,col='#18171e')=>line(c,col,w,...path.map(v=>proj(v,depth)).flat())
  }
  plate([[-r,0],[-r,5],[r-1,5],[r,0]],r*.51,'#45454a')
  if(k===1||k===3){
    const h=k===3?64:45,w=k===3?4.2:3
    const etch=plate([[-w,5],[-w,h-20],[-15,h-20],[-15,h-14],[-w,h-14],[-w,h],[w,h],[w,h-14],[15,h-14],[15,h-20],[w,h-20],[w-.5,5]],3.2,'#35343b')
    etch([[-w+1,10],[-w+1,h-1]],.7,'#96959d')
    etch([[-13,h-15],[11,h-15]],.85,'#79787c')
    for(let j=0;j<4;j++)etch([[-w,h-12-j*1.6],[w,h-17-j*1.5]],.9,'#94939b')
    if(k===3){
      const [u,v]=proj([0,h-17],4)
      c.save();c.translate(u,v);c.rotate(lean)
      for(let i=0;i<22;i++){
        const a=i*.286,q=12+rnd()*2
        line(c,'#131319',1.4,cos(a)*q,sin(a)*q,cos(a+.44)*12,sin(a+.44)*12)
        stroke(c,K,cos(a)*q,sin(a)*q,cos(a-.25)*15,sin(a-.25)*15,1,.1)
      }
      c.restore()
      line(c,K,3,x+17,y-3,x+17,y-13)
      mist(c,x+17,y-14,17,[[0,'#fffc'],[1,'#fff0']])
      oval(c,W,x+17,y-15,1,2.7+.9*sin(7*t),.2*sin(3*t))
      for(let i=0;i<5;i++){
        const v=(t*.23+i*.31)%1,q=x+sin(t*1.37+i)*11
        c.save();c.globalAlpha*=sin(v*3.14)*g.dark
        mist(c,q,y-12-v*56,6,[[0,'#eaeaffca'],[1,'#faf9ff00']]);c.restore()
      }
    }
  }else{
    const h=k===0?34:26
    const etch=plate([[-10,5],[-10,h-7],[-8,h-3],[-4,h],[2,h+1],[7,h-1],[10,h-5],[10,h-12],[8,h-14],[10,h-16],[10,5]],4.8,'#626268')
    etch([[-8,7],[-8,h-8],[-5,h-4],[1,h-2],[7,h-6]],.72,'#b4b5bb')
    etch([[0,h-5],[0,h-14]],1.34);etch([[-3,h-8],[3,h-8]],1.18)
    for(let j=0;j<3;j++)etch([[-5,8+j*2.25],[4-rnd()*2,8+j*2.25]],.7)
    etch([[9,h-11],[5,h-14],[6,h-16],[2,h-18]],.8)
  }
}

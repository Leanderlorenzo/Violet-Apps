import {seed,clamp,stroke,line,oval} from './ink.js'

// One case per discharge, even for volleys. Keep the motion on the simulation
// clock so a pause, a frame skip or a camera pan cannot dislodge the brass.
export function eject(g,x,y,mx,my){
  const slot=g.player.slot
  if(slot>=7)return
  const n=++g.ejected,r=seed(Math.imul(n,0x9e3779b9))
  const hand=slot===5?(n%2?1:-1):mx<0?-1:1
  const h=g.player.pony?42:26
  const height=Math.max(13,Math.min(h+12,.53*h-.47*my))
  const a=-hand*(65+48*r()),b=(r()-.36)*54
  const v=74+r()*43,gravity=765,arrival=Math.sqrt(v*v+2*gravity*height)
  const flight=(v+arrival)/gravity
  const rebound=arrival*(.32+.075*r())
  const hop=2*rebound/gravity
  const tAngle=r()*3,spin=hand*(19+15*r())
  g.cases.push({x:x+mx*.48,y,height,gravity,flight,hop,rebound,v,a,b,
    tAngle,spin,stamp:g.time,length:slot===3?1.28:slot===6?.82:1,
    rate:.88+.19*r(),stage:0})
  if(g.cases.length>48)g.cases.shift()
}

export function settle(g,play){
  while(g.cases.length&&g.time-g.cases[0].stamp>5.2)g.cases.shift()
  for(const q of g.cases){
    if(q.stage===3)continue
    const t=g.time-q.stamp,after=t-q.flight
    const next=after<0?0:after<q.hop?1:after<q.hop*1.39?2:3
    if(next>q.stage&&next<3){
      const pan=(q.x+q.a*q.flight-g.player.x)/142
      play('case',(next===1?.235:.085)*(q.length<1?.58:1),pan,q.rate*(next===2?1.14:1))
    }
    q.stage=next
  }
}
export function cases(c,g,visible,layer){
  for(const q of g.cases){
    const t=g.time-q.stamp,f=Math.min(t,q.flight)
    const u=clamp((t-f)/q.hop),w=clamp((t-f-q.hop)/(.39*q.hop))
    const dx=f+q.hop*(.61*u+.13*w)
    const x=q.x+dx*q.a,y=q.y+dx*q.b
    if(!visible(x,y,70))continue
    const z=Math.max(0,q.height+q.v*f-.5*q.gravity*f*f)+
      q.rebound*q.hop*(u*(1-u)+.1521*w*(1-w))
    const angle=q.tAngle+dx*q.spin,shine=Math.sin(angle*1.93)
    const alpha=clamp((5.2-t)/1.65)*(t<.83?1:.69)
    c.globalAlpha=alpha*.68
    stroke(c,'#140f1694',x-3,y+1,x+4.8,y,.82,.14)
    c.globalAlpha=1
    const draw=()=>{
      c.save();c.globalAlpha=alpha;c.translate(x,y-z);c.rotate(angle)
      c.scale(q.length*(.77+.23*Math.abs(shine)),1)
      if(t<q.flight)stroke(c,'#f4f0df91',2,0,5.5,-3,.63,.03)
      line(c,'#19181e',3.24,-2.38,0,2.35,0)
      line(c,'#19181e',1.28,-2.98,-1.68,-2.98,1.7)
      line(c,shine>-.44?'#fffcee':'#aba99e',1.36,-2,-.24,2.17,-.24)
      stroke(c,'#f7f2df',-3.1,-1,-3,1,.44,.24)
      if(shine>.72&&z>3)oval(c,'#fff',1,-.64,1.07,.8)
      c.restore()
    }
    if(z>1)layer.push([y+24,draw])
    else draw()
  }
}

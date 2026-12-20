// World-space washes sit above the night ink. The wrist and first exposure
// are drawn by the actor. Keep the previous shot's identity across switches.
import {clamp,stroke,oval,fill,mist} from './ink.js'
const {min,max,hypot,cos,sin,atan2}=Math
const halo=[[0,'#ffffffff'],[.23,'#ffffffe0'],[.54,'#ffffff41'],[1,'#ffffff00']]
const tail=[36,13,46,10,31,21,54,0,61]
function tracer(c,b){
  const u=clamp(b.t*b.speed/b.range)
  const x=b.x+b.mx*(1-u),y=b.y+b.my*(1-u)-b.height*u
  const dx=b.dx*b.range-b.mx,dy=b.dy*b.range-b.height-b.my
  const k=b.slot,len=min(tail[k],b.t*b.speed*.69)
  c.save()
  c.translate(x,y);c.rotate(atan2(dy,dx))
  switch(k){
    case 0:
      mist(c,0,0,10,halo)
      stroke(c,'#ffffff98',0,0,-len,0,2.45,.09)
      fill(c,'#fff',4,0,-1,-2.45,-len*.78,0,-1,2.45)
      break
    case 1:
      stroke(c,'#ffffff88',-2,0,-len*1.4,0,1.63,.08)
      oval(c,'#fff',0,0,4.6,1.77)
      oval(c,'#fffe',-len,.2,1.23,.87)
      break
    case 2:
      stroke(c,'#fff',3,0,-len,0,1.37,.03)
      stroke(c,'#ffffff91',-len*.4,-1.45,-len*1.15,-2,1.02,.06)
      break
    case 3:
      stroke(c,'#ffffff9e',1,0,-len,0,1.47,.06)
      fill(c,'#fff',2,0,0,1.6,-3,.6,-1,-1.8)
      break
    case 4:
      stroke(c,'#fff',2,0,-len*.61,0,2.18,.65)
      stroke(c,'#ffffffca',-len*.75,0,-len*1.3,0,1.39,.07)
      oval(c,'#fff',1,0,2.7,1.9)
      break
    case 5:{
      const side=b.burst%2===0?1:-1
      stroke(c,'#fff',1,0,-len,0,1.85,.04)
      stroke(c,'#ffffffc7',-4,.2*side,-len*.79,3.45*side,.8,.07)
      break
    }
    case 8:{
      // Torn-paper head, stuttering wake and a fine white spine.
      for(let i=0;i<10;i++){
        const f=i/10,yr=sin(b.burst+i*4.33)*f*6
        c.globalAlpha=(1-f)*.57
        oval(c,i%3?'#e5e5e5':'#555',-9-len*f,yr,3+f*5,1.6+f*4,i)
      }
      c.globalAlpha=1
      mist(c,-7,0,14,halo)
      stroke(c,'#fff',-6,0,-len-6,0,3.2,.01)
      fill(c,'#fff',11,0,2,-4.4,-4,-4,-9,-6,-7,0,-9,6,-4,4,2,4.4)
      fill(c,'#131313',9,0,1,-3,-5,-2,-6,2,1,3)
      stroke(c,'#eee',1,-2,1,2,1,1)
      break
    }
    case 6:
      c.globalAlpha=clamp(1.35-b.t*6.8)
      stroke(c,'#ffffffab',0,0,-len,0,1.73,.03)
      stroke(c,'#fff',3,0,-len*.53,0,1.45,.23)
  }
  c.restore()
}

import {plume} from './fire.js'
export function exposure(c,g,reduced){
  plume(c,g,reduced)
  const a=g.jet
  if(a){
    const dx=a.X-a.x,dy=a.Y-a.y,l=hypot(dx,dy),theta=atan2(dy,dx)
    c.save();c.translate(a.x,a.y);c.rotate(theta)
    if(g.player.slot===6){
      const k=clamp(1-a.age/.103),n=sin(Math.floor(g.time*38)*4)
      const end=l*min(1,.16+g.jetTime*11)
      c.globalAlpha=k
      stroke(c,'#ffffff41',0,0,end,0,5.2,1.31)
      stroke(c,'#fff',0,0,end,0,1.5,.39)
      stroke(c,'#ffffffbb',4,n*3,end*.76,n,1.1,.05)
      mist(c,end,0,11,halo)
    }
    c.restore()
  }
  for(const b of g.traces)if(!b.hot)tracer(c,b)
}

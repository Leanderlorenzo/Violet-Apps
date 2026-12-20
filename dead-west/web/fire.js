import {stroke,mist,clamp,oval} from './ink.js'
const {sin,cos,abs,min,max,hypot,floor,PI}=Math
const glow=[[0,'#ffffffbd'],[.48,'#ffffff41'],[1,'#ffffff00']]
// Integrate the last fraction of a second of actual wrist poses along the
// length of the stream. The shoulder changes direction before the tip does.
function trailPose(a,t){
  for(let i=a.length-1;i>=1;i--){
    const old=a[i-1],now=a[i]
    if(old.t>t)continue
    const k=clamp((t-old.t)/(now.t-old.t))
    return {x:old.x+(now.x-old.x)*k,y:old.y+(now.y-old.y)*k,
      X:old.X+(now.X-old.X)*k,Y:old.Y+(now.Y-old.Y)*k}
  }
  return a[0]
}

// White paper cut back out of charcoal. Each pass has its own uneven edge,
// delayed wrist position and lift. Keep the centre anchored to the live pose.
export function plume(c,g,reduced){
  const poses=g.wake
  if(!poses.length)return
  const last=poses[poses.length-1],cool=clamp((g.time-last.t)/.54)
  if(cool>=1)return
  const t=reduced?0:floor(g.time*21)/21
  const tail=1-(1-cool)**2,front=min(1,.29+7*(g.time-poses[0].t))
  if(front<=tail)return
  const spine=[]
  for(let i=0;i<=36;i++){
    const u=tail+(front-tail)*i/36
    const a=trailPose(poses,g.time-u*(reduced?.07:.136))
    const dx=a.X-a.x,dy=a.Y-a.y,l=max(1,hypot(dx,dy)),nx=-dy/l,ny=dx/l
    const sway=(3*sin(17*u-21*t)+4.8*sin(11*u-12*t))*u
    const x=a.x+dx*u+nx*sway,y=a.y+dy*u+ny*sway-(10+cool*43)*u*u
    const h=min(l*.19,22)*u**.78*(1-.56*cool)
    spine.push({x,y,nx,ny,h})
  }
  c.save()
  c.globalAlpha=(1-cool)**1.2
  for(const i of [11,23,30]){
    const p=spine[i]
    mist(c,p.x,p.y,15+2.6*p.h,glow)
  }
  c.lineJoin='round'
  for(let k=6;k>=0;k--){
    const side=k===0?0:k%2?-1:1
    const start=k?3+2*k:0,end=k?29-k%3+Math.round(5*sin(13*t+k*2.6)):36
    const tooth=floor(t*18)*1.39+k*3.8
    c.beginPath()
    for(const edge of [-1,1]){
      for(let j=start;j<=end;j++){
        const i=edge===-1?j:end+start-j,v=(i-start)/(end-start)
        const {x,y,nx,ny,h}=spine[i]
        const roll=sin(v*13-t*17+k)*.24+sin(v*21-t*24+k*3)*.14
        const spread=side*h*(.11+.17*k+roll)*v**.67
        const tip=sin(PI*v)**.73
        const w=h*tip*(k?.31:.68)*(1+roll)+(k?0:2.2*(1-v)*(1-tail))
        const slip=(.74*sin(i*23.7+tooth)+.48*sin(i*4.38-tooth))*edge*tip
        const d=spread+w*edge+slip
        c.lineTo(x+nx*d,y+ny*d-(k?1.58*k:0)*v*v)
      }
    }
    c.closePath()
    c.strokeStyle=k?'#1c1c1c99':'#57575767'
    c.lineWidth=k?.84:.56;c.stroke()
    c.fillStyle=k%3===2?'#ededede8':'#fff';c.fill()
  }
  // Short flames peel upward from the outside of a fast sweep.
  for(let i=0;i<9;i++){
    const u=(t*1.53+i*.619)%1,p=spine[10+floor(u*25)]
    const d=p.h*(i%2?-.59:.55)
    const x=p.x+p.nx*d,y=p.y+p.ny*d
    c.globalAlpha=(1-cool)*.75*(1-u)
    c.beginPath();c.moveTo(x,y)
    c.quadraticCurveTo(x+6+p.ny*7,y-5,x+u*12+p.ny*9,y-u*18-p.nx*9)
    c.strokeStyle=i%3?'#fff':'#444';c.lineWidth=i%3?1.13:.61;c.stroke()
  }
  c.globalAlpha=1-cool
  for(let i=0;i<23;i++){
    const u=(t*1.67+i*.618)%1,p=spine[13+floor(u*23)]
    const d=(i%2?1:-1)*p.h*(.48+.43*sin(i*3.7)+u*.63)
    const x=p.x+p.nx*d,y=p.y+p.ny*d-u*u*17
    stroke(c,i%4?'#ffffffdd':'#27272779',x,y,x+p.ny*(4+7*u),y-p.nx*(4+7*u)-4*u,.29+.6*(1-u),.04)
  }
  c.restore()
}

// Short, irregular pen strokes. The tip drifts out with the wind while
// the foot stays on its source, even when a runner folds to the ground.
function wisp(c,x,y,height,key,t,power){
  if(power<.01)return
  const cycle=(t*1.58+key*.63)%1
  const h=height*(.82+.2*sin(key+t*14)+.12*cos(key*3-t*23))
  let px=x,py=y
  c.globalAlpha=power
  c.beginPath()
  for(let j=0;j<=16;j++){
    const u=(j<=8?j:16-j)/8
    const bend=u*(h*.18*sin(u*7-t*9+key)+h*.26*u)
    const half=(1-u)*(.61+h*.071)*(1+.36*sin(12*u+key-t*17))
    px=x+bend+(j<8?-1:1)*half
    py=y-u*h
    c.lineTo(px,py)
  }
  c.closePath();c.lineWidth=.64;c.strokeStyle='#151515bd';c.stroke()
  c.fillStyle='#fff';c.fill()
  c.globalAlpha=power*(1-cycle)
  px=x+h*(.15+.23*cycle)+sin(t*7+key)*3;py=y-h*(.62+.94*cycle)
  stroke(c,'#fff',px,py,px+1.6,py-3.6,.78,.07)
  stroke(c,'#1c1c1cc7',x,y,x+2,y-h*.43,.51,.06)
}
export function burnActor(c,m,g,reduced,pixels,w,base){
  const low=!!(m.wound&4),t=reduced?0:floor(g.time*18)/18
  const strength=clamp(m.burn*2)*c.globalAlpha
  c.save()
  // Find actual ink at the shin, hip and rib heights in the current pose.
  // Draw behind those limbs so the original linework occludes the flame.
  for(let j=0;j<4;j++){
    const dy=(low?4:10)+j*(low?4:10),row=(base-dy)*w
    const side=j%2?1:-1
    for(let i=43;i>=-43;i--){
      const dx=side*i
      if(pixels[(row+w/2+dx)*4+3]<142)continue
      const x=m.x+dx/2,y=m.y-dy/2
      if(j===1){c.globalAlpha=.72*strength;mist(c,x,y,24,glow)}
      wisp(c,x,y,10+j*3,m.id*7+j,t,strength)
      break
    }
  }
  c.restore()
}

// Same hash as ink::rnd, so the embers still sit on the correct stalks
// in a sparse row and never appear in missing plants.
function rnd(x){
  x=(x+12345)>>>0
  x=Math.imul(x^(x>>>16),0x45d9f3b)
  x=Math.imul(x^(x>>>16),0x45d9f3b)
  return ((x^(x>>>16))&65535)/65536
}
export function scorched(c,row,t,reduced,n){
  const clock=reduced?.23:floor(t*17)/17
  const elapsed=t-row.start
  c.save()
  for(let j=0;j<10;j++){
    const k=n+j*73
    if(rnd(k+23)<.075)continue
    const x=row.x+(j+.4*rnd(k))*row.width/10,y=row.y+rnd(k+11)*7.6
    const age=elapsed-abs(x-row.origin)/128
    if(age<0)continue
    const fall=clamp((age-.08)/(.78+.31*rnd(k+7)))
    c.globalAlpha=.71*fall
    for(let a=0;a<5;a++){
      const d=rnd(k+a*21)*8
      stroke(c,a%3?'#1e1e1edc':'#47474794',x-d-3,y+a-1,x+d+6,y+a-4,.53+rnd(k+a*3),.07)
    }
    if(age>=3.45)continue
    const power=clamp(age*10)*clamp((3.45-age)*1.74)
    const height=15+32*(1-fall)+9*rnd(k+2)
    const hotY=y-2-16*(1-fall)
    c.globalAlpha=power*.76
    mist(c,x,hotY,11+height*.42,glow)
    wisp(c,x,hotY,height,k%89,clock,power)
    if(age<1.92)wisp(c,x-3,y-4,height*.61,j+7,clock,power*.89)
    const u=(clock*.67+rnd(k+3))%1
    c.globalAlpha=power*.46*(1-u)
    oval(c,'#101010',x+u*14,y-16-u*42,1.12,1.68,.66)
  }
  c.restore()
}

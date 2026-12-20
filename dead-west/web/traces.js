import {K,line,stroke,oval,clamp,seed} from './ink.js'
const {sin,cos,abs,min}=Math
const carmine='#631729'

// Long tracks that break off in pairs. One drag ends beside the first
// fallen hat, the second leads away towards the dark side of the rows.
export function evidence(c,g,stamp,visible) {
  for(const [x,y,id,angle] of [[52,-136,-10,-.31],[267,285,-11,2.22]]){
    if(!visible(x,y,170))continue
    const r=seed(443+id)
    c.save();c.translate(x,y);c.rotate(angle)
    for(let j=0;j<3;j++){
      const offset=6*j-7
      stroke(c,'#251a2080',-64,offset+17,-3,offset,1.45,.28)
      stroke(c,'#28151c8f',-7,offset,48+r()*19,offset+2,.45,.06)
      for(let k=0;k<15;k++){
        const t=r(),a=-67+t*58,b=offset+17*(1-t)+r()*2
        oval(c,'#271c2270',a,b,.6+2*r(),r(),-.44)
      }
    }
    for(let j=0;j<41;j++){
      const u=r()-.5
      oval(c,'#4f172422',u*45-7,(r()-.5)*14,1+r()*12,1+r()*4,u*.63)
      if(j<14)oval(c,'#58172476',u*58-14,(r()-.5)*26,1+r()*1.45,.4+r(),u)
    }
    for(let i=0;i<3;i++){
      const x=39+i*38,y=sin(i*3)*16
      for(const d of [-1,1]){
        const u=x+8*d,v=y+d*(29-i*4)+r()*10
        for(let k=0;k<3;k++){
          const tip=v+d*(k*2.6+r()*1.1),span=7+r()*11
          stroke(c,'#17151d7c',u-span,tip+d*k,u+1,tip,.65+r()*.5,.05)
          oval(c,'#16151872',u-span,tip+d*k,1.2+r()*1.1,.6+r(),-.34*d)
        }
        for(let n=0;n<7;n++)oval(c,'#3917226f',u-18+r()*12,v+d*r()*9,r(),r()*.87)
      }
    }
    c.restore()
    c.globalAlpha=.85;stamp(c,g.cast.api,id,x,y,0,id===-10?1.02:.94);c.globalAlpha=1
  }
}

// Travel and settle in world space so the crawler can keep moving.
// A second, shorter bounce gives the hat time to tumble clear.
export function fragments(c,g,stamp,visible,layer){
  for(const v of g.remains){
    if(!visible(v.x,v.y,144))continue
    const head=v.part===8,leg=v.part===4
    const u=clamp(v.age/v.flight),s=1-(1-u)**1.42
    const after=Math.max(0,v.age-v.flight)
    const bounce=abs(sin(after*21))*Math.exp(-after*10)
    const dx=v.X-v.x,x=v.x+dx*s,y=v.y+(v.Y-v.y)*u
    const z=(head?94:57)*u*(1-u)+bounce*12
    const spin=v.angle+v.spin*(.45*s+.55*u)+bounce*.34
    const alpha=clamp((4.7-v.age)/1.12)
    c.globalAlpha=alpha*.36*u
    oval(c,K,x,v.Y+2,head?8:7,1.46,-.13)
    c.globalAlpha=1
    layer.push([v.Y+(u<1?72:0),()=>{
      c.save();c.globalAlpha=alpha;c.translate(x,y-z);c.rotate(spin)
      if(head){
        oval(c,carmine,0,5.8,3,2)
        stamp(c,g.cast.api,-20-v.role,0,0)
      }else{
        const l=leg?10.8:8.6,theta=v.bend*(1-.41*s)+sin(v.spin*u)*.24
        const a=l+l*cos(theta),b=l*sin(theta)
        stroke(c,K,0,0,l,.25,.96,.72)
        line(c,K,1.54,l,0,a,b)
        if(leg)line(c,K,1.72,a,b,a+2.7,a*.06+b)
        oval(c,carmine,0,0,1.68,1.14)
      }
      c.restore()
      if(head){
        const dir=v.spin<0?-1:1
        c.save();c.globalAlpha=alpha
        c.translate(x-28*dir*s,y-z-9-96*u*(1-u)-bounce*5+6*s)
        c.rotate(-v.spin*s*.71)
        line(c,K,1.85,-12,-1,-7,1,5,1,12,-2)
        c.fillStyle=K;c.beginPath();c.moveTo(-6,0);c.lineTo(-5,-7)
        c.quadraticCurveTo(2,-10,6,-6);c.lineTo(7,0);c.fill()
        line(c,'#dedbda',.75,-5,-2,5,-2.4);c.restore()
      }
    }])
  }
}

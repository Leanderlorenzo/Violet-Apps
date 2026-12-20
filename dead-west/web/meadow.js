import {K,W,clamp,seed,fill,line,oval,mist,stroke,paper} from './ink.js'
const {PI,sin,cos,abs,min,max}=Math
const black='#19161b',chalk='#f8f5eb'

// Rough block prints in two inks. Redraw the dry edges on held exposures.
function find(c,kind,t,fuse=-1){
  c.save()
  const r=seed(331+kind*911+Math.floor(t*7)%4)
  const cut=(points,col=K)=>{
    const linework=points.map(x=>x+(r()-.5)*.85)
    linework.push(linework[0],linework[1])
    line(c,chalk,3.9,...linework);fill(c,col,...linework);line(c,K,1.45,...linework)
    for(let i=2;i<linework.length;i+=2){
      let [x,y,X,Y]=linework.slice(i-2,i+2)
      stroke(c,K,x+(r()-.5)*2.3,y-1,X+.5,Y,.39,.04)
    }
  }
  if(kind===1){
    c.rotate(-.51)
    for(let i=-1;i<=1;i++){
      const x=i*5,y=i===0?-2:0
      cut([x-2.3,y-7,x+1.7,y-8,x+2.7,y+8,x-2,y+8.4])
      stroke(c,W,x-1.3,y-6,x-.5,y+7,.62,.15)
      line(c,W,.8,x-2,y-6,x+1,y-6)
    }
    for(const y of [-3.4,4.2]){
      line(c,K,3.8,-8,y+1,8,y)
      line(c,W,1.4,-7,y+1,1,y-.1,7,y)
    }
    let k=fuse<0?1:clamp(1-fuse/2)
    const X=5*k,Y=-10-8*k
    const rope=[0,-8,-1*k,-9-4*k,4*k,-10-5*k,X,Y]
    line(c,W,2.8,...rope);line(c,K,1.25,...rope)
    if(fuse>=0){
      mist(c,X,Y,10,[[0,'#fff'],[1,'#fff0']])
      star(c,X,Y,2.6+r()*2.4)
      for(let i=0;i<7;i++){
        const q=(t*4+i/7)%1,angle=i*2.4
        stroke(c,W,X+q*11*cos(angle),Y+q*12*sin(angle),X+q*15*cos(angle),Y+q*17*sin(angle),1-q,.03)
      }
    }
  }else if(kind===2){
    c.rotate(-.49)
    cut([-12,-2,-10,-3.5,9,-4,12,-2,12,2,10,3.5,-10,2.8])
    for(let j=-8;j<9;j+=4)stroke(c,'#bab9b5',j,-2.6,j-3,2.3,.61,.08)
    fill(c,W,-5,-3,-1,-3,-2,3,-6,3)
    stroke(c,K,-3,-3,-4,3,.6,.6)
    line(c,W,1.6,9,-3,8,0,9,3);line(c,W,1.12,11,-2,10,0,11,2)
    for(let k=0;k<2;k++){
      const x=12+k*3
      for(let i=0;i<7;i++){
        let a=i*1.14+t*2.2+k,y=-2-i*2.2
        stroke(c,k?W:K,x+sin(a)*2,y,x+sin(a+1.14)*2,y-2.4,.78-i*.08,.53-i*.06)
      }
    }
  }else{
    c.rotate(.37)
    cut([-6,11,-6,-3,-2.6,-6,-2.5,-12,2,-12,2.7,-6,6,-3,6,11,2,12])
    line(c,W,1.24,-2,-9,2,-9);stroke(c,W,-1,-7,-5,-2,.59,.27)
    fill(c,W,-5,0,5,-1,5,6,-5,7)
    line(c,K,1,-3,1,-1,5,0,2,1,5,3,1)
    line(c,W,.73,-5,9,-3,10,4,9.5)
  }
  c.restore()
}
function star(c,x,y,size){
  stroke(c,chalk,x-size,y+.58,x,y,.06,.86)
  stroke(c,chalk,x,y,x+size,y-.93,.86,.06)
  stroke(c,chalk,x-.7,y-size*1.42,x,y,.06,.87)
  stroke(c,chalk,x,y,x+.5,y+size*1.39,.87,.06)
}
export function meadow(c,g,visible,layer,reduced){
  for(const {x,y,kind} of g.patches){
    const d=Math.hypot(g.player.x-x,g.player.y-y)
    if(d>=82||!visible(x,y,25))continue
    const t=reduced?0:g.time,near=clamp((82-d)/35)
    layer.push([y+47,()=>{
      c.save();c.translate(x,y-6)
      c.globalAlpha=near
      for(let i=0;i<7;i++)stroke(c,'#1a182062',-12+3*sin(i),4+i,11+4*cos(i*53),2+i,.8,.12)
      mist(c,0,0,19,[[0,'#fff9'],[1,'#fff0']])
      c.translate(0,-3-near*4)
      c.rotate(.047*sin(t*4+x))
      find(c,kind,t)
      const k=max(0,sin(t*5+x))**9
      if(k>.08)star(c,10,-13,k*5)
      c.restore()
    }])
  }
}

function ember(c,x,y,n){
  oval(c,'#891526',x,y,n)
  oval(c,chalk,x,y,n*.56)
}
// Let the ground take the flash first. Ragged smoke edges lag behind
// the pressure front, then drift up in separated wisps.
export function eruption(c,g,reduced){
  if(g.toss){
    const a=g.toss,u=clamp(a.u),x=a.x+(a.X-a.x)*u
    const age=a.rest,land=a.Y-5
    const bounce=age<.38?Math.abs(sin(age*17))*9*Math.exp(-age*7):0
    const y=a.y+(land-a.y)*u-4*u*(1-u)*47-bounce
    const floor=a.y+(a.Y-a.y)*u+27*(1-u)
    c.save();c.translate(x,y)
    for(let i=0;i<6;i++)stroke(c,'#141414ac',-10+i*.8,floor-y-1+i*.68,12-i*.7,floor-y-3+i*.93,.71,.14)
    c.rotate(reduced?0:PI*2.58*u+bounce*.064)
    if(age>1.25)mist(c,0,0,13+9*sin(age*29),[[0,'#fff'],[1,'#fff0']])
    find(c,1,reduced?0:g.time,age)
    c.restore()
  }
  if(g.blast)burst(c,g.blast,reduced,g.radius)
}
export function burst(c,a,reduced,radius){
  const t=a.t,r=seed(64001+Math.floor(a.x+a.y)),k=clamp(t/.42)
  c.save();c.translate(a.x,a.y-4)
  if(t<.24){
    c.globalAlpha=(reduced?.38:.79)*clamp(1-t/.24)
    const d=radius*(.46+.58*(1-(1-k)**4))
    mist(c,0,0,d*1.24,[[0,'#ffffff'],[.42,'#ffffffcd'],[1,'#ffffff00']])
  }
  c.globalAlpha=clamp(1-t/.45)
  for(let i=0;i<48;i++){
    const angle=i*2.39996,reach=radius*(.48+r()*.69),u=1-(1-k)**(3+r()*2)
    const d=reach*(.18+.82*u)
    const x=cos(angle)*d,y=sin(angle)*d
    const v=clamp(k*1.35+r()*.28)
    stroke(c,i%3===0?black:i%4?chalk:'#812335',x*v,y*v,x,y,(1-v)*(2+r()*8),.09)
    if(i%3===0)stroke(c,'#101010a1',x-1,y,x*1.18,y*1.18,1.53,.18)
  }
  for(let i=0;i<14;i++){
    const a=i*1.84,age=clamp((t-.022*(i%6))/.73),s=age**.63
    const x=cos(a)*radius*(.23+.75*r())*s,y=sin(a)*60*s-51*age
    const w=4+21*s
    c.globalAlpha=.7*(1-age)**2*clamp(age*14)
    for(let j=0;j<10;j++){
      oval(c,j%5?'#191919a0':'#ffffffaa',x+(r()-.5)*w*1.95,y+(r()-.5)*w,w*(.27+r()*.55),w*.47,r())
    }
  }
  for(let i=0;i<31;i++){
    const a=i*2.4,life=.46+r()*.34,u=clamp(t/life),d=radius*r()*(u*1.78-u*u*.74)
    const x=cos(a)*d,y=sin(a)*d-165*u*(1-u)
    c.globalAlpha=(1-u)**.65
    if(i%4===0)ember(c,x,y,2.35)
    else stroke(c,black,x,y,x-5*cos(a),y-4*sin(a),r()*1.8+.55,.12)
  }
  c.restore()
}

// The rider releases the bottle in the last wrist flick of the sip pose.
// Its projected foot, impact and fragments share one position in the field.
export function castOff(c,g,layer,reduced){
  const b=g.glass
  if(!b)return
  const t=g.time-b.born,u=clamp(t/.43),s=b.side
  const x=b.x+s*43*u,y=b.y+6*u
  const height=b.height*(1-u)+71*u*(1-u)
  const after=max(0,t-.43)
  c.save()
  c.globalAlpha=clamp(1-after)*(.25+.35*u)
  stroke(c,K,x-5,y+1,x+5,y,1.35,.56)
  stroke(c,K,x-3,y+2,x+8,y+1,.69,.15)
  c.restore()
  if(u<1){
    layer.push([y,()=>{
      c.save()
      c.translate(x,y-height)
      c.scale(s*.566,.566)
      c.rotate(-.95+u*(reduced?2.44:8.61))
      find(c,3,reduced?0:g.time)
      c.restore()
    }])
    return
  }
  c.save()
  const fade=clamp((1.21-after)*1.84)
  for(let j=0;j<10;j++){
    const a=j*2.4,r=(j%5+2)*3.25
    const k=clamp(after/(.18+.038*(j%6)))
    const dx=(1-(1-k)**2)*(s*6+cos(a)*r)
    const dy=k*sin(a)*r*.5-4*k*(1-k)*(4+j%4*3)
    c.save();c.translate(x+dx,y+dy);c.rotate(a+s*5.6*k)
    c.globalAlpha=fade*(.94-k*.51)
    fill(c,K,-1.2,-1.7,1.7,-.4,-1,3.1)
    stroke(c,chalk,-1,-1,1,.3,.69,.13)
    c.restore()
  }
  if(after<.14){
    c.globalAlpha=1-after/.14
    for(let i=0;i<5;i++){
      const a=-.35-.59*i,r=6+after*64
      stroke(c,W,x+cos(a)*r*.58,y+sin(a)*r*.58,x+cos(a)*r,y+sin(a)*r,1,.08)
    }
  }
  c.restore()
}

// A brief echo at the firing arm, only when the cigar actually speeds a shot.
export function rushEcho(c,g,reduced){
  if(!g.rush||!g.snap||g.player.down||reduced)return
  const {x,y,t,angle}=g.snap
  const u=clamp((g.time-t)/.124)
  if(u===1)return
  c.save();c.translate(x,y);c.rotate(angle)
  for(const side of [-1,1]){
    for(let j=0;j<3;j++){
      const y=side*(5+j*2.9+u*(4+j))
      const x=-17+u*(16+j*6)-j*4
      c.globalAlpha=(1-u)**.74*clamp(g.rush*3)
      stroke(c,'#14111ba1',x-.5,y+1,x+11-j*2.2,y+.5+side*2,.89,.15)
      stroke(c,W,x,y,x+10-j*2.2,y+side*2,.84,.07)
    }
  }
  c.restore()
}

export function effectScreen(c,g,w,h,shade,reduced){
  if(g.player.down)return
  const t=g.time
  // One intake of light, pulling away from the rider toward the edges.
  // Keep the centre readable and the HUD out of the effect.
  if(g.rush>7.25&&!reduced){
    const u=clamp((8-g.rush)/.75),r=seed(87342)
    const pressure=clamp(u*8)*(1-u)**2
    c.save();c.translate(w/2,h/2)
    c.globalAlpha=pressure*.42
    mist(c,0,0,w*.74,[[0,'#fff'],[.41,'#ffffffcc'],[1,'#ffffff00']])
    const rim=c.createRadialGradient(0,0,w*.26,0,0,h*.54)
    rim.addColorStop(0,'#0000');rim.addColorStop(1,'#000')
    c.globalAlpha=pressure*.94;c.fillStyle=rim;c.fillRect(-w/2,-h/2,w,h)
    for(let i=0;i<46;i++){
      const a=i*2.4+r()*.11,x=cos(a)*w*.54,y=sin(a)*h*.54
      const f=.31+r()*.37+u*.85
      c.globalAlpha=pressure*(.28+.64*r())
      stroke(c,i%3?W:K,x*f,y*f,x*(f+.18),y*(f+.18),.38+1.24*r(),.02)
    }
    c.restore()
  }
  if(g.haze>0){
    const power=clamp((5-g.haze)*3.7)*clamp(g.haze*1.55)
    const lens=shade.lens??=paper(w,h)
    lens.drawImage(c.canvas,0,0,w,h)
    c.save()
    c.globalAlpha=power*(reduced?.045:.22)
    for(let y=0;y<h;y+=8){
      const x=reduced?2:sin(t*3.8+y*.037)*5.4+cos(t*2.3+y*.018)*4.3
      c.drawImage(lens.canvas,0,y,w,8,x*power,y,w,8)
    }
    c.fillStyle='#be9469';c.globalAlpha=power*.12;c.fillRect(0,0,w,h)
    c.restore()
  }
}

// Pair of accelerating scratches next to the ammo. No timed item tray.
export function charge(c,g,w,h,reduced){
  const t=reduced?0:g.time
  if(g.armed){
    c.save();c.translate(w*.5,h-88);c.scale(.71,.71);find(c,1,t);c.restore()
  }
  if(g.rush<=0)return
  const shade=g.dark>.57?W:K
  const span=min(g.player.cap, g.player.cap>16?Math.ceil(g.player.cap/2):g.player.cap)
  const width=min((w-2*min(84,Math.floor(w*.205))-46)/2,span*(g.player.cap>16?5.75:7.5))
  for(const s of [-1,1]){
    c.save();c.translate(w*.5+s*(width+5),h-53);c.scale(s,1)
    for(let j=0;j<3;j++){
      const x=2+j*5
      c.globalAlpha=clamp(g.rush*2)*(reduced?.8:.32+.68*max(0,cos(t*17-j*1.15)))
      line(c,shade,1.8,x,-5,x+3,0,x-1,5)
    }
    c.restore()
  }
}

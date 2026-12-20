const __PRINT__ = false
import {vermilion,stainLight,varnish} from './print.js'
import {K,W,seed,clamp,line,stroke,oval,fill,paper,mist} from './ink.js'
import {write} from './lettering.js'
import {sin,cos,abs,hypot,min,max,pole,XSTEP,YSTEP,names,nextSlot,switchWidth} from './game.js'
import {painter,hunterSheet} from './figures.js'
import {fragments,evidence} from './traces.js'
import {bleeds,spray} from './bleed.js'
import {engraved} from './gouge.js'
import {meadow,charge,eruption,burst,effectScreen,castOff,rushEcho} from './meadow.js'
import {burnActor,scorched} from './fire.js'
import {exposure} from './exposure.js'
import {cases} from './brass.js'
import {bat,shadow,stone,graveSoil} from './night.js'

// Use the native paper tiles and camera-projected Outlands field pieces.
// Reuse the field surfaces. Animation state and all player pixels are live.
function surface(cache,key,w,h,api,frame,paint,body){
  let patch=cache.get(key)
  if(!patch){
    patch={ctx:paper(w,h)}
    cache.set(key,patch)
  }
  if(patch.frame!==frame){
    const offset=paint()
    const pixels=new Uint8ClampedArray(api.memory.buffer,offset,w*h*4)
    if(body&&!body.bare&&!body.bounds){
      // Read covered pixels from the existing sheet, once only. Keep a little
      // margin outside the complete silhouette for camera shake.
      let l=w,r=0,t=h,b=0
      for(let y=0;y<h;y++){
        const row=y*w
        let x=0
        while(x<w&&pixels[4*(row+x)+3]<16)x++
        if(x===w)continue
        l=min(l,x);t=min(t,y);b=y
        x=w-1
        while(x>r&&pixels[4*(row+x)+3]<16)x--
        r=max(r,x)
      }
      const base=h===hunterSheet[1]?hunterSheet[2]/2:85.5
      if(l<r)body.bounds={left:l/2-w/4-12,right:r/2-w/4+12,top:t/2-base-12,bottom:b/2-base+12}
    }
    const ground=__PRINT__&&key[0]==='d'
    patch.ctx.putImageData(new ImageData(ground?vermilion(pixels,key,frame):pixels,w,h),0,0)
    if(__PRINT__&&(key[0]==='c'||key[0]==='p')){
      // Pigment stays inside each animated plant and mast.
      patch.ctx.globalCompositeOperation='source-atop'
      patch.ctx.fillStyle=key[0]==='c'?'#1a101785':'#120e166b'
      patch.ctx.fillRect(0,0,w,h)
      patch.ctx.globalCompositeOperation='source-over'
    }
    patch.frame=frame
  }
  patch.visible=true
  return patch.ctx.canvas
}
function tip(g,a){
  const z=a.height-24,h=z*.00021,p=g.player
  return {x:a.x+(a.x-p.x)*h,y:a.y-z*.376+(a.y-p.y+28.408)*h}
}
function lamppost(c,a,g,cache) {
  const t=g.time,{x,y}=a,api=g.cast.api
  const bend=9*cos(x*.06+y*.032)+1.65*sin(t*2.04+x*.0075)
  const pole=surface(cache,'p'+x+','+y,208,448,api,Math.floor(t*8+(a.height%1)),()=>api.mast(x,y,a.height,bend))
  c.drawImage(pole,x-52,y-206,104,224)
  const top=tip(g,a)
  c.save();c.translate(top.x,top.y)
  line(c,K,1.7,0,27,22,25,24,32)
  line(c,K,1,0,35,16,26)
  fill(c,K,23,28,27,29,33,36,16,36)
  oval(c,'#343436',24,37,3.2,2.5)

  c.restore()
}
function wire(c,g,from,to){
  const a=tip(g,from),b=tip(g,to)
  for(let k=0;k<3;k++){
    const x=a.x+k*17-17,y=a.y-4,X=b.x+k*17-17,Y=b.y-4
    c.beginPath();c.moveTo(x,y);c.quadraticCurveTo((x+X)/2+32-k*5,(y+Y)*.5+31+sin(from.y*.07)*17,X,Y)
    c.strokeStyle='#13121aaf';c.lineWidth=.6+(k===0?.4:0);c.stroke()
  }
}
function heart(c,x,y,full,ink,base) {
  c.save();c.translate(x,y);c.rotate(-.12);c.scale(.8,.82)
  c.beginPath();c.moveTo(0,8);c.bezierCurveTo(-19,-3,-6,-12,0,-5)
  c.bezierCurveTo(8,-14,15,-1,0,8)
  c.fillStyle=full?ink:base;c.fill()
  c.lineWidth=1.15;c.strokeStyle=ink;c.stroke();c.restore()
}
// Preserve the field right up to the bezel. A soft paper reserve under
// each control keeps the strokes legible as poles and corn pass behind it.
function reserves(w,base){
  const c=paper(w,192)
  function feather(x,y,rx,ry){
    c.save();c.translate(x,y);c.scale(rx,ry)
    mist(c,0,0,1,[[0,base+'d0'],[.49,base+'ae'],[.77,base+'36'],[1,base+'00']])
    c.restore()
  }
  feather(60,49,87,39);feather(w/2,52,91,46);feather(w-55,49,91,37)
  feather(w/2,140,Math.min(152,w*.42),41)
  for(const d of [-1,1])feather(w/2+d*w*.409,140,28,38)
  return c.canvas
}
function quickArt(cache,api,id,light){
  const key='gun'+id+light
  if(cache[key])return cache[key]
  const s=paper(272,288),ptr=api.quick_art(id)
  const data=new Uint8ClampedArray(api.memory.buffer,ptr,272*288*4).slice()
  let l=272,h=0,u=288,b=0
  for(let i=0,j=0;i<data.length;i+=4,j++){
    if(data[i+3]<8)continue
    const x=j%272,y=(j/272)|0
    l=min(x,l);h=max(x,h);u=min(u,y);b=max(b,y)
    const stroke=Math.min(data[i]*.62,142)
    data[i]=data[i+1]=data[i+2]=light?249-stroke:9+stroke
  }
  s.putImageData(new ImageData(data,272,288),0,0)
  const icon=paper(h-l+1,b-u+1)
  icon.drawImage(s.canvas,-l,-u)
  return cache[key]=icon.canvas
}
function coat(c,w,h,g,shade){
  const p=g.player,X=w/2,night=__PRINT__||g.dark>.57
  const ink=night?W:K,base=night?K:'#dddde0'
  const backing=shade[base]??=reserves(w,base)
  // Fade the reserve with the sky so dusk doesn't acquire pale pools.
  c.save();c.globalAlpha=__PRINT__?.72:night?.48:.79-.55*clamp((g.dark-.19)/.34)
  c.drawImage(backing,0,0,w,98,0,0,w,98)
  c.drawImage(backing,0,98,w,94,0,h-94,w,94)
  c.restore()
  for(let i=0;i<5;i++){
    const restored=i===p.hp-1&&g.healed>0
    const u=restored?clamp(1-g.healed/.88):0
    const full=p.hp===5&&g.haze>4.57&&!g.healed
    const size=1+(restored?.54*sin(Math.PI*u**.48)*(1-u):full?.12*sin((5-g.haze)*7):0)
    c.save();c.translate(23+i*19,49)
    if(restored){
      c.globalAlpha=1-u
      for(let j=0;j<8;j++){
        let a=j*.785,r=11+u*14
        stroke(c,ink,r*cos(a),r*sin(a),(r+6)*cos(a),(r+6)*sin(a),1,.1)
      }
      c.globalAlpha=1
    }
    c.scale(size,size);heart(c,0,0,i<p.hp,ink,base);c.restore()
  }
  const room=min(114,w-229)
  const active=g.held||g.hover
  c.save()
  if(active===4){c.translate(X,50);c.scale(.95,.95);c.translate(-X,-50)}
  engraved(c,shade,names[p.slot],X,night,room)
  c.restore()
  const age=g.time-g.waveBegan,clear=g.rest>0
  const major=g.boss&&g.boss.life>0&&g.boss.kind>=7
  if(clear||age<1.86){
    const u=clear?g.rest:age
    const alpha=clamp(u/.14)*clamp(((clear?.98:1.86)-u)/.37)
    c.save();c.globalAlpha=alpha
    const y=(major?141:108)-(1-alpha)*8
    const msg='WAVE '+g.wave+(clear?' CLEAR':g.wave===20?' / NIGHTMARE':'')
    c.translate(X,y)
    for(let i=0;i<12;i++){
      const reach=(clear?93:g.wave===20?119:63)*(1-.004*(i-6)**2)
      stroke(c,'#0b0b10dd',-reach+sin(i*3)*5,i*2.45-12,reach+cos(i*4)*5,i*2.5-13,2.7,1.9)
    }
    write(c,msg,0,0,18,W,g.wave===20?209:157)
    c.restore()
  }
  if(major){
    const b=g.boss
    write(c,['THE HEARSE','THE WIDOW','THE ECLIPSE'][b.kind-7],X,96,19,W,202)
    line(c,'#e5e4e352',2,X-75,111,X+75,111)
    stroke(c,ink,X-75,111,X-75+150*b.life,111,1.6,1.2)
  }
  c.strokeStyle=ink;c.lineWidth=1.5;c.beginPath();c.arc(w-88,49,8.4,0,6.3);c.stroke()
  line(c,ink,1.1,w-92,48,w-84,48,w-91,52,w-88,44,w-85,52,w-92,48)
  write(c,''+g.earned,w-63,50,18.75,ink,29)
  for(const x of [w-27,w-20])line(c,ink,active===2?3.8:3,x,42,x,56)
  // Stamped rounded noses, a narrow rim and a dark case seam. Compact
  // double rows stay legible for the large magazines. The brass itself refills.
  // Both the silhouette and its chevron switch immediately. The artist's
  // cutouts also serve as previews before a swipe across the centre.
  const edge=switchWidth(w)
  for(const d of [-1,1]){
    const slot=nextSlot(p.slot,d),hot=active===20+slot
    const x=d<0?edge/2:w-edge/2,y=h-53
    const icon=quickArt(shade,g.cast.api,slot,night)
    const scale=min(17/icon.height,(edge-39)/icon.width)
    const xx=x+d*(edge/2-12)
    c.save()
    c.globalAlpha=hot?1:.81
    line(c,ink,hot?2.1:1.65,xx-d*2,y-6,xx+d*3,y,xx-d*2,y+6)
    const iw=scale*icon.width,ih=scale*icon.height
    c.drawImage(icon,x-d*8-iw/2,y-ih/2,iw,ih)
    c.restore()
  }
  if(active===7)write(c,'RELOAD',X,h-83,13,ink,75)
  const rows=p.cap>16?2:1,cols=Math.ceil(p.cap/rows)
  const space=min(rows===1?15:11.5,min(206,w-switchWidth(w)*2-(g.rush?46:10))/cols)
  const size=rows===1?1:.79
  for(let i=0;i<p.cap;i++){
    const n=Math.floor(i/cols),count=min(cols,p.cap-n*cols)
    const x=X+(i%cols-(count-1)/2)*space
    const rise=p.spin>0&&i===p.shown-1?2.6:0
    c.save();c.translate(x,h-52+(n-(rows-1)/2)*19-rise);c.rotate(.12);c.scale(size,size)
    const full=i<p.shown,glass=full?ink:ink+'84'
    if(p.slot===8){
      c.beginPath();c.moveTo(0,-12);c.lineTo(3.7,-5);c.lineTo(3,3)
      c.lineTo(6,9);c.lineTo(0,6);c.lineTo(-6,9);c.lineTo(-3,3);c.lineTo(-3.7,-5);c.closePath()
      if(full){c.fillStyle=ink;c.fill();line(c,base,1.2,-3,-4,3,-4)}
      c.lineWidth=1;c.strokeStyle=glass;c.stroke()
      c.restore();continue
    }
    c.beginPath();c.moveTo(-3.14,6);c.lineTo(-3.14,-3)
    c.quadraticCurveTo(-2.64,-8.25,-.38,-9.88)
    c.quadraticCurveTo(2.9,-8.64,3.05,-3)
    c.lineTo(3.05,6);c.closePath()
    if(full){c.fillStyle=glass;c.fill()}
    c.strokeStyle=glass;c.lineWidth=full?.71:1.05;c.stroke()
    if(full){
      stroke(c,night?'#66636b':'#939298',1.86,-5,2.45,5,.36,.82)
      line(c,base,.91,-3,-3.25,2.9,-3.42)
      line(c,base+'ba',.78,-2,4.75,2.5,4.55)
    }
    line(c,glass,1.9,-3,8,3.2,8)
    c.restore()
  }
}
// Print only the visible pupils back over the night wash. Use their actual
// sheet coverage so a blink or a turn never leaves floating lights behind.
function nightEyes(c,api,boss,dim){
  const count=api.eye_count()
  if(!count)return
  const ptr=api.eye_pixels()
  const mask=new Uint32Array(api.memory.buffer,ptr,count)
  const [width,,base]=hunterSheet
  c.save()
  c.translate(boss.x-width/4,boss.y-base/2)
  c.globalAlpha=dim*.94
  c.fillStyle='#fff'
  c.beginPath()
  for(const i of mask)c.rect((i%width)/2,Math.floor(i/width)/2,.55,.55)
  c.fill()
  c.restore()
}

export function fieldArt(w,h){
  const shade={},drawActor=painter(),cache=new Map(),blood=bleeds()
  let pitch,nx,ny,veil
  function grid(step){
    pitch=step;nx=Math.ceil((w+66)/pitch);ny=Math.ceil((h+66)/pitch)
    veil=paper(nx,ny)
  }
  let ride

  return function draw(c,g,reduced=false,limited=false){
    const step=limited?6:4
    if(pitch!==step)grid(step)
    const {time:t,player:p,cam}=g,left=cam.x-w/2,top=cam.y-h/2
    const visible=(x,y,pad=66)=>x>left-pad&&x<left+w+pad&&y>top-pad&&y<top+h+pad
    const dark=g.dark
    const layer=[],posts=[];let inCorn=false
    c.save()
    const feeding=g.boss?.prey===-1||g.eaten
    if(!reduced){
      c.translate(g.shakeX,g.shakeY)
      if(g.haze>0&&!p.down){
        const k=clamp(g.haze*1.55)*clamp((5-g.haze)*3.7)
        c.translate(w*.5,h*.5)
        c.rotate(.014*k*sin(t*3.35))
        c.scale(1+.024*k,1+.024*k)
        c.translate(-w*.5,-h*.5)
      }
      const close=clamp(p.down*1.28)
      const zoom=1.022+.105*Math.pow(p.hit/.4,1.7)+(feeding?.71*close*close*(3-2*close):0)
      c.translate(w/2,h/2);c.scale(zoom,zoom);c.translate(-w/2,-h/2)
    }
    c.translate(-left,-top)
    if(ride!==g.serial){cache.clear();ride=g.serial}
    for(const patch of cache.values())patch.visible=false
    const api=g.cast.api
    for(let i=Math.floor(left/192);i<=(left+w)/192;i++)
      for(let j=Math.floor(top/192);j<=(top+h)/192;j++){
        const tile=surface(cache,'d'+i+','+j,384,384,api,g.nightmare,()=>api.dirt_tile(i,j))
        c.drawImage(tile,i*192,j*192,192.45,192.45)
      }
    const x0=Math.floor(left/XSTEP),y0=Math.floor(top/YSTEP)
    for(let i=x0-1;i<=x0+2;i++)for(let j=y0-1;j<=y0+5;j++){
      const a=pole(i,j)
      if(visible(a.x,a.y,440)){

        a.light=api.lamp_power(i,j,t)
        posts.push([a,pole(i,j+1)])
        if(abs(a.x-cam.x)<w/2+78&&a.y>top-40&&a.y<top+h+209){
          c.globalAlpha=.9-.64*dark
          fill(c,'#1718215c',a.x-5,a.y+1,a.x+1,a.y-3,a.x+90,a.y+35,a.x+88,a.y+39)
          for(let k=-2;k<3;k++)line(c,'#1b1a234d',1,a.x+k*3,a.y,a.x+93+k*3,a.y+37)
          line(c,'#16172169',2.2,a.x+58,a.y+32,a.x+94,a.y+23)
          c.globalAlpha=1
          layer.push([a.y,()=>{
            if(abs(p.x-a.x)<24&&a.y>p.y&&a.y-p.y<200)c.globalAlpha=.35
            lamppost(c,a,g,cache);c.globalAlpha=1
          }])
        }
      }
      const seedNum=(i+3122)*8275+(j+101)*3105,r=seed(seedNum)
      // Keep the original four random draws before scattering the ground strokes.
      r();r();r();r()
      const ptr=api.crop_rows(i,j),rows=new Float32Array(api.memory.buffer,ptr,30)
      for(let k=0;k<10;k++){
        const x=rows[k*3],y=rows[k*3+1],wide=rows[k*3+2]
        if(!wide||x>left+w+54||x+178*wide<left-20||y<top-20||y>top+h+104)continue
        const char=g.scars.find(row=>row.i===i&&row.j===j&&row.k===k&&t>=row.start)
        if((!char||t-char.start<1.7)&&p.x>x+4&&p.x<x+120*wide&&p.y-y>=-14&&p.y-y<20)inCorn=true
        const near=hypot(p.x-x-60*wide,p.y-y+18)
        const n=(seedNum+k*4099)>>>0,rPhase=k*.618+((seedNum%31)/31)
        layer.push([y,()=>{
          const age=char?t-char.start:-1
          // Never squash a bitmap strip. Render the actual bent and broken
          // stalks at each root, then keep a single cached drawing of the ash.
          const frame=age>2.4?-2:char?-3-Math.floor(age*14):
            Math.floor(t*(near<98?(limited?14:22):(limited?4:7))+rPhase)
          const strip=surface(cache,'c'+i+','+j+','+k,392,208,api,frame,
            ()=>api.corn(x,y,n,age,(char?.origin??x)-x,wide))
          if(char)scorched(c,char,t,reduced,n)
          c.globalAlpha=(.98-.69*clamp((75-near)/39)*(1-clamp(age)))*(1-dark*.11)
          c.drawImage(strip,x-39.2*wide,y-89.5,196*wide,104)
          c.globalAlpha=1
        }])
      }
      for(let k=0;k<14;k++){
        const x=i*XSTEP+r()*XSTEP,y=j*YSTEP+r()*YSTEP
        const bend=seed(k+seedNum+535)
        if(!visible(x,y,21))continue
        const d=sin(t*2.1+x*.029+y*.013)*3.2
        for(let j=0;j<3+k%4;j++)stroke(c,'#343239ac',x+j*2,y,x+j*3+sin(k)*4+d,y-bend()*12,.7,.04)
      }
    }
    for(const a of g.graves){
      if(!visible(a.x,a.y,125))continue

      graveSoil(c,g,a)
      layer.push([a.y,()=>{
        if(abs(p.x-a.x)<19&&a.y>p.y&&a.y-p.y<73)c.globalAlpha=.47
        stone(c,g,a);c.globalAlpha=1
      }])
    }
    if(inCorn)meadow(c,g,visible,layer,reduced)
    evidence(c,g,drawActor,visible)
    fragments(c,g,drawActor,visible,layer)
    for(const f of g.prints){
      c.globalAlpha=clamp(1-f.t/4.6);oval(c,'#181a207e',f.x,f.y,4.5,1.6,f.a)
    }
    blood(c,g,visible)
    // Once grounded, capture each pose once. Never dissolve flesh into bones
    // on camera. The two sheets share a foot origin and one cache slot.
    for(let i=0;i<g.piles.length;i++){
      const rem=g.piles[i],age=t-rem.born
      if(age<2.6||!visible(rem.x,rem.y,100))continue
      const bone=rem.bare&&!rem.charred
      const image=surface(cache,'bone'+i,272,288,api,(bone?'-':'+')+rem.born+','+rem.x+','+rem.y,
        ()=>bone?api.bones(i):api.settled(i),rem)
      c.globalAlpha=.88*clamp((16-age)/4)
      c.drawImage(image,rem.x-68,rem.y-85.5,136,144)
      c.globalAlpha=1
    }
    for(let i=0;i<g.husks.length;i++){
      const rem=g.husks[i]
      if(!visible(rem.x,rem.y,hunterSheet[2]/2+14))continue
      const image=surface(cache,'h'+i,hunterSheet[0],hunterSheet[1],api,rem.bare?-rem.born:rem.born,
        ()=>rem.bare?api.fossil(i):api.husk(i),rem)
      c.globalAlpha=rem.bare?.98:.86
      c.drawImage(image,rem.x-hunterSheet[0]/4,rem.y-hunterSheet[2]/2,hunterSheet[0]/2,hunterSheet[1]/2)
      c.globalAlpha=1
    }
    for(const a of g.graves)if(visible(a.x,a.y,125))shadow(c,a.x,a.y,a.r+1,a.k===3?1.22:.87)
    cases(c,g,visible,layer)
    castOff(c,g,layer,reduced)
    if(!p.down)shadow(c,p.x,p.y,p.pony?29:11,1+.045*sin(t*9),reduced?null:t*7.5)
    for(const e of g.runners){
      if(e.dead>=2.6||e.hidden||!visible(e.x,e.y,90))continue
      const alpha=feeding?1-.56*clamp(p.down*3):1
      if(!e.dead){
        const low=e.wound&4?clamp(e.since*3):0
        shadow(c,e.x,e.y,10+11*low,1-.25*low+.05*sin(t*8+e.id),reduced?null:t*7.5+e.id*2.41)
      }
      layer.push([e.y,()=>{
        c.globalAlpha=alpha*(1-.12*clamp((e.dead-1)/1.5))
        drawActor(c,g.cast.api,e.id,e.x,e.y,e.dead,1,null,
          !e.dead&&e.burn>0?(pixels,w,base)=>burnActor(c,e,g,reduced,pixels,w,base):null)
        c.globalAlpha=1
      }])
    }
    const boss=g.boss
    if(boss){
      if(!boss.dead)shadow(c,boss.x,boss.y,18,1.36)
      const depth=boss.y+(boss.prey!==-3?42:0)-950*clamp((boss.dead-.62)*1.4)
      const behind=!p.down&&depth>p.y&&depth-p.y<hunterSheet[2]/2+14&&abs(boss.x-p.x)<132
      layer.push([depth,()=>{
        c.globalAlpha=1-.14*clamp((boss.dead-.66)/.88)
        drawActor(c,api,-2,boss.x,boss.y,boss.dead,1,behind?p:null)
        c.globalAlpha=1
      }])
    }
    if(!g.eaten&&!(feeding&&boss?.age>=.15))
      layer.push([p.y+(p.down?90:0),()=>drawActor(c,api,-1,p.x,p.y,feeding?0:p.down,1.11+.09*p.hit/.4)])
    if(g.blast)layer.push([g.blast.y,()=>eruption(c,g,reduced)])
    for(const a of g.flares)layer.push([a.y+8,()=>burst(c,a,reduced,a.radius)])
    layer.sort((a,b)=>a[0]-b[0]);for(const item of layer)item[1]()
    for(const [a,b] of posts)wire(c,g,a,b)
    for(const [key,patch] of cache)if(!patch.visible)cache.delete(key)
    for(const b of g.birds)bat(c,b.x,b.y+sin(b.z*12)*1.8,.58-b.z*.045,
      b.z*27+1+b.phase,sin(3.78*b.z)*.75)
    // One shared light field for corn, wires, figures and ground. Align to the
    // same grid while moving and let lamps and muzzle flares open the contour.
    const lx=Math.floor((left-28)/pitch)*pitch,ly=Math.floor((top-28)/pitch)*pitch
    const dim=api.outage(t)
    if(dim>0)spray(c,g)
    const ptr=api.lightmap(lx,ly,nx,ny,pitch)
    const light=new Uint8ClampedArray(api.memory.buffer,ptr,nx*ny*4)
    veil.putImageData(new ImageData(__PRINT__?stainLight(light):light,nx,ny),0,0)
    c.drawImage(veil.canvas,lx-pitch*.5,ly-pitch*.5,nx*pitch,ny*pitch)
    // Carry the cool wash through the lit paper as dusk fades.
    if(!__PRINT__&&!g.nightmare&&dark>.2){
      c.globalAlpha=(dark-.2)*.044
      c.fillStyle='#5e7194';c.fillRect(left-25,top-25,w+50,h+50);c.globalAlpha=1
    }
    if(__PRINT__)varnish(c,w,h,left,top)
    for(const [a] of posts){
      const q=tip(g,a),x=q.x+24,y=q.y+37
      if(a.light>0&&visible(x,y,40)){
        c.globalAlpha=a.light
        mist(c,x,y,11+16*a.light,[[0,'#fff'],[.20,'#ffffff99'],[1,'#ffffff00']])
        oval(c,W,x,y,2.55,2.15)
        c.globalAlpha=1
      }
    }
    if(dim>0&&boss&&!boss.dead)nightEyes(c,api,boss,dim)
    exposure(c,g,reduced)
    rushEcho(c,g,reduced)
    if(g.toss&&!g.blast)eruption(c,g,reduced)
    if(!dim)spray(c,g)
    c.restore()
    effectScreen(c,g,w,h,shade,reduced)
    if(p.hit>.015){c.fillStyle='rgba(110,8,20,'+p.hit*.7+')';c.fillRect(0,0,w,h)}
    if(!p.down){coat(c,w,h,g,shade);charge(c,g,w,h,reduced)}
    else{
      const fade=clamp((p.down-(feeding?2.67:1.05))/.42)
      c.fillStyle='rgba(9,9,11,'+fade+')';c.fillRect(0,0,w,h)
    }
  }
}

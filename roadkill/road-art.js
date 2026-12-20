import {alpine} from './pass.js'
import {deputies} from './road-patrol.js'
import {roadInk} from './road-ink.js'
import {print,masthead} from './hop-print.js'
import {roadKid,dryPoint} from './road-kid.js'

export function roadArt(main,colour,reduced){
 let c=main,t=0,mods=new Set()
 const black=colour?'#26361e':'#141414',white='#fff',sky=colour?'#89d4e1':white,snow=white,
 blue=colour?'#398a9a':white,shade=colour?'#c6dcdf':white,
 deep=colour?'#789da8':black,red=colour?'#c8422b':black,
 gold=colour?'#ffdb38':white,skin=white,hair=colour?'#373b30':black,brown=colour?'#955737':black
 const paths=new Map(),plates=new Map(),nib=dryPoint(1.46,.46)
 function path(d){
  if(!paths.has(d))paths.set(d,new Path2D(d))
  return paths.get(d)
 }
 function cut(d,color=black,w=1.25,edge=black){
  const p=typeof d==='string'?(color||c===main?path(d):null):d
  if(color){c.fillStyle=color;c.fill(p)}
  if(w){
   c.strokeStyle=edge;c.lineWidth=w
   c.stroke(c!==main&&typeof d==='string'?nib(d):p)
  }
 }
 const pen=(d,col=black,w=.9)=>cut(d,null,w,col)
 const oval=(x,y,a,b,col=black,w=0)=>{
  c.beginPath();c.ellipse(x,y,a,b,0,0,6.284)
  c.fillStyle=col;c.fill()
  if(w){c.lineWidth=w;c.strokeStyle=black;c.stroke()}
 }
 function at(x,y,angle,sx=1,sy=sx){c.save();c.translate(x,y);c.rotate(angle);c.scale(sx,sy)}
 function pop(){c.restore()}
 // Composite static shapes once per stock at 2x. The foreground pose,
 // wheel impacts and smoke stay articulated on the live timeline.
 function plate(key,x,y,w,h,paint,density=2){
  let tile=plates.get(key)
  if(!tile){
   tile=document.createElement('canvas')
   tile.width=Math.ceil(w*density);tile.height=Math.ceil(h*density)
   const holder=c;c=tile.getContext('2d')
   c.scale(tile.width/w,tile.height/h);c.translate(-x,-y);c.lineJoin=c.lineCap='round'
   paint()
   c=holder;plates.set(key,tile)
  }
  c.drawImage(tile,x,y,w,h)
 }
 const sketch=roadInk({cut,pen,oval,at,pop},black,white,colour)
 const pass=alpine({at,pop,cut,pen,oval,plate},black,colour)
 const kid=roadKid({cut,pen,oval,at,pop,plate},black,white,red)
 function player(...args){kid.pose(t,colour||mods.has('santa'),reduced,...args)}
 function cap(){kid.cap(colour||mods.has('santa'))}
 function flat(dir,time,advance){kid.flat(dir,reduced?1:time,colour||mods.has('santa'),advance)}
 function smoke(x,y,air){
  if(reduced)return
  for(let j=0;j<3;j++){
   const k=(t*.61+j/3)%1
   at(x+Math.sin(k*7)*3+k*10*air,y-k*22,.33*k,.45+k)
   c.globalAlpha=.74*(1-k)
   plate('puff',-8,-9,17,16,()=>cut('M-2 1Q-6-4-1-4Q3-9 5-3Q8 2 3 2Q0 5-2 1',white,.42,black),5)
   pop()
  }
 }
 function tire(x,fat=1,travel=0){
  at(x,-6,0,fat)
  plate('hub',-8,-9,16,18,()=>{oval(0,0,6.6,7,black);oval(0,0,3.7,4,white)},5)
  c.rotate(reduced?0:travel/6.6)
  pen('M-2 0H2M0-2V2',black,1.3)
  pop()
 }
 // Every car uses the same ground plane as the sleepers. In this space
 // horizontal lines follow the rails, and verticals stay plumb. The rear
 // roof edge is one track gauge behind the visible wall.
 const carriageRed=colour?'#ba4230':white,shadow=colour?'#692e28':black
 function carriage(n){
  const engine=n===0,tail=n===4
  // Couplers and underframe
  cut('M-41 0L39 0L38-4L-40-5Z',black,.7)
  cut('M-31-9L32-9L35-3L-31-3Z',shadow,1.1)
  if(engine){
   // Boiler, short cab, snow bonnet and plough.
   cut('M-31-30L-26-45L-5-45L-7-28L-2-9L-30-8Z',carriageRed,1.3)
   cut('M-7-30L-4-44L0-40L-1-14L-7-8Z',shadow,1.3)
   cut('M-34-33L-30-46Q-18-49 1-46L-3-33Z',black,1.2)
   cut('M-34-34L-31-44L-19-46L1-45L-2-37Q-8-40-16-37L-27-38Z',snow,.8)
   cut('M-28-29L-12-29L-12-17L-28-16Z',blue,1)
   cut('M-6-26Q-3-36 4-35L25-35Q37-31 32-18L30-10L-8-9Z',black,1.35)
   cut('M-4-24Q-1-34 5-34L23-34L21-26Z',colour?'#506260':white,0)
   pen('M2-27L16-28M-30-12L26-12',gold,2)
   pen('M6-34L3-11M18-33L15-12',gold,1.25)
   oval(27,-22,7.8,12,shadow,1.6)
   oval(28,-23,5.6,8.8,black,.5)
   oval(30,-25,3,4.6,gold,.7);oval(30,-26,1.6,2,white)
   cut('M12-33L9-46L6-47L5-53L24-52L23-46L20-45L19-32Z',black,.8)
   pen('M9-48L21-47M13-43L14-39',white,1.35)
   cut('M28-10L35-10L40 6L23 6Z',carriageRed,1.6)
   pen('M29-6L28 4M32-7L33 4M34-7L37 4',white,1.15)
   cut('M-34-7H30L26-2H-35Z',carriageRed,.9)
  }else{
   cut('M-33-29L-29-43L35-43L32-28V-5L-33-4Z',tail?gold:carriageRed,1.5)
   cut('M31-28L35-43L35-18L31-5Z',shadow,1.05)
   cut('M-36-29L-32-44Q-1-48 37-44L33-29Z',black,1)
   cut('M-35-31L-31-42L-16-44L30-43L36-41L34-34L20-35L16-33L13-34L5-32L-9-34Z',white,.72)
   pen('M-31-11H31',tail?carriageRed:gold,2.6)
   for(let j=0;j<4;j++){
    at(-24+j*15,-20,0)
    cut('M-6 5L-6-6Q-1-8 6-6L6 5Z',blue,1.15)
    if((j+n)%3===0){
     oval(0,1,4.6,4.5,white,.75)
     pen('M-3 1L-2 1M1 0L2 0M-2 4Q0 2 2 4',black,1.12)
     if(j===2)pen('M-3-1L-4-5M0-3L2-6',black,1.5)
    }else pen('M-4-2L-1-5M0-1L2-3',white,.9)
    pop()
   }
   pen('M27-26L27-6M-32-7L-16-7',black,1.1)
  }
  for(const x of engine?[-25,-8,15]:[-24,-14,14,24]){
   oval(x,engine?-1:1,engine?7.6:5.4,engine?8:5.6,black)
   oval(x,engine?-1:1,engine?5.7:3.3,engine?6:3.4,engine?carriageRed:shade)
   oval(x,engine?-1:1,1.45,1.6,black)
  }
 }
 function trainCar(n,direction,travel){
  c.transform(direction,.175*direction,0,1,0,0)
  cut('M-38 7L-35-7L37-8L34 9Z','#11111140',0)
  // Wheels touch the near rail. The roof recedes behind them.
  plate('coach'+n,-44,-62,88,74,()=>{
   carriage(n)
   if(!n){
    cut('M-34-34L-28-49L-1-50L-4-36Z',shade,1)
    cut('M-32-37L-28-49L-2-49L-4-41L-16-42L-22-39Z',snow,.55)
    oval(14,-52,9.2,3.4,shade,1.2);oval(14,-52,6.2,2.2,black)
    pen('M-9-8L-5-24L19-25',white,.92)
    for(const a of [-13,0,12])oval(a,-11,.91,.98,white)
   }else{
    cut('M-36-29L-29-48L34-49L27-31L-5-28Z',shade,1.3)
    cut('M-34-32L-28-48L34-48L29-38L12-39L4-35L-7-37L-21-33Z',snow,.6)
    pen('M-27-44L-30-36M-10-41L-13-32M13-46L9-37',deep,1.5)
    cut('M27-30L34-49L36-23L29-5Z',shadow,1.2)
    cut('M29-29L33-36L34-25L30-21Z',blue,.9)
    pen('M-32-8L27-9',shadow,1.7)
    for(const x of [-26,-9,6,22])oval(x,-8,.8,.8,white)
    if(n===3){
     cut('M-16-39L-21-53L0-57L6-42Z',brown,1.2)
     pen('M-14-53L-10-41M-4-55L0-42',white,1.4)
     pen('M-15-54L-15-58L-6-59L-6-55',black,1.5)
    }
   }
  })
  // One passenger sticks a mitten out of the third carriage, answering
  // the wave with a crooked elbow as the coach rolls past.
  if(n===2){
   at(-8,-16,-.17+.32*Math.sin(t*8))
   plate('mitten',-5,-15,15,19,()=>{
    cut('M-2 1L-1-8L3-7L3 0Z',black)
    cut('M-1-6Q-5-8-2-10L0-9Q-2-16 4-13Q8-11 4-6Z',gold,1.06)
    pen('M-2-6L4-5',white,1.6)
   },4)
   pop()
  }
  if(n!==0)return
  const wheel=reduced?0:travel/8
  at(3.7*Math.cos(wheel),-1+3.7*Math.sin(wheel),0)
  plate('crank',-29,-5,48,10,()=>{
   pen('M-25 0H15',black,4.5);pen('M-25 0H15',white,2.25)
   for(const x of [-25,-8,15])oval(x,0,1.18,1.2,black)
  },4)
  pop()
  at(-19,-21+Math.cos(t*8)*.7,0)
  oval(0,0,4.7,5,white,.9)
  pen('M-4-3L6-4M2 0H3M-1 3L3 2',black,1.4)
  pop()
  if(!reduced)for(let j=0;j<4;j++){
   const a=(t*1.48+j*.25)%1
   at(14-81*a,-54-24*Math.sqrt(a)+Math.sin(a*8)*2,.27*a,.58+.98*a)
   c.globalAlpha=1-a
   plate('steam',-13,-12,28,23,()=>{
    cut('M-6 3Q-12-3-6-6Q-3-11 2-7Q9-9 8-2Q13 5 4 5Q-1 9-6 3Z',white,.7)
    pen('M-3 4Q2 8 6 4M-5-4L-2-6',black,.55)
   },4)
   pop()
  }
 }

 function shell(i){
  const paint=colour?[red,white,blue,gold][i]:white
  if(i===2){
   // A delivery lorry with an enormous sardine on the side.
   cut('M-37-5L-38-42L4-41L5-7Z',white,1.8)
   cut('M-34-39L1-38L1-13L-33-14Z',red,.8)
   cut('M-31-33L-25-29Q-14-37-3-26Q-13-17-25-24L-31-20Z',white,1)
   oval(-10,-27,1.5,1.4)
   pen('M-15-31L-15-23M-22-28L-19-25M-32-10H-12')
   cut('M5-6L6-35L23-34L30-19L36-17L37-6Z',paint,1.55)
   cut('M9-31H21L26-20L9-21Z',colour?sky:white,1.2)
   pen('M7-16L14-16',white,1.7)
  }else{
   const taxi=i===3,cop=i===1
   cut('M-36-7L-36-17L-28-19L-19-32L9-33L20-20L33-18L37-13L36-6L-31-4Z',paint,1.55)
   cut('M-25-19L-17-30L-9-29L-9-19Z',blue)
   cut('M-6-19L-6-30L8-30L16-19Z',colour?sky:white)
   cut('M10-32L15-33L25-21L20-20Z',blue)
   pen('M12-30L19-22M-21-22L-17-27',white,1)
   pen('M-34-15L-22-16M-8-17L-8-6M11-18L10-7M19-16L32-16')
   if(cop){
    cut('M-34-16L-10-16L-11-6L-35-6ZM12-18L32-16L32-7L11-7Z',black)
    cut('M1-18L4-15L8-15L5-11L6-7L1-9L-3-7L-2-11L-5-15L-1-15Z',gold,.75)
    cut('M-12-33L-11-38L1-38L3-33Z',black,1.2)
   }
   if(taxi){
    cut('M-14-33L-12-40L0-39L3-33Z',gold,1)
    for(let j=0;j<11;j++){c.fillStyle=black;c.fillRect(j*4-27,-16+j%2*3,4,3)}
    pen('M-10-36H-2',black,1.5)
   }
   if(!cop&&!taxi){
    pen('M-32-13L29-14',white,1.4)
    cut('M-21-33L-26-40L-19-42L0-40L3-33Z',hair,1)
    pen('M-17-40L-16-34M-6-40L-5-34',white,1.2)
   }
  }
  cut('M26-16L37-16L37-7L26-5Z',black)
  pen('M29-13L35-13M29-10L35-10',white,.9)
  pen('M25-5L38-7M-37-6L-32-6',black,2.3)
  oval(25,-13,2.4,2.8,gold,.9)
  oval(36,-14,1.45,2,gold,.7)
  cut('M-37-14L-34-14L-34-10L-37-10Z',red,.75)
 }
 // The second traffic pass gives each vehicle its own silhouette, cargo
 // and reaction. Keep the tyres on the surface throughout the drive.
 function customBody(i){
  const cab=i===2,police=i===1,taxi=i===3
  const paint=[carriageRed,white,colour?'#087269':blue,gold][i]
  if(cab){
   cut('M-37-8L-36-18L6-17L6-34L22-35L31-20L37-17V-6Z',paint,1.6)
   cut('M7-35L12-40L25-39L32-24L30-19L21-33Z',shade,1.2)
   cut('M9-31L20-32L26-21L9-20Z',sky,1.25)
   pen('M-33-16H1M-30-12H-3M10-16L14-16',white,1.55)
  }else{
   // Fat fenders on the cab, square station wagon, low patrol sedan.
   if(taxi)cut('M-36-7Q-39-19-25-20L-17-32Q-9-37 6-33L18-22Q38-22 37-9L34-6Z',paint,1.4)
   else if(police)cut('M-36-7L-37-17L-22-19L-11-31L11-30L21-19L35-18L38-7Z',white,1.6)
   else cut('M-36-6L-35-27L-29-34L8-34L20-21L35-18L37-6Z',paint,1.55)
   cut('M-6-30L6-30L15-21L-6-20Z',sky,1.1)
   cut(!i?'M-31-20L-30-30L-10-30V-21Z':'M-20-20L-13-29L-9-29L-9-20Z',blue,1)
   pen('M-8-19V-6M11-17L10-6M-6-16H-2',black,.94)
   if(taxi){
    cut('M-16-34L-13-41L0-42L3-34Z',white)
    pen('M-10-38L-4-38',black,2.1)
    for(let k=0;k<12;k++){c.fillStyle=black;c.fillRect(k*4-27,-16+k%2*3,4,3)}
   }else if(police){
    cut('M-36-17H-10V-6H-36ZM11-19L37-17V-7H12Z',black,.6)
    cut('M0-18L3-15H7L4-12L5-8L1-10L-4-7L-3-12L-6-15L-2-15Z',gold,1)
    cut('M-10-31L-9-37H3L4-31Z',black,1)
   }else{
    pen('M-33-16L27-16M-31-14H-14',white,1.4)
    pen('M-28-35V-38H4V-34',black,2)
   }
  }
  cut('M26-16L37-16V-7L25-6Z',black,1)
  pen('M29-13H35M29-10H35M-36-9L-33-9',white,1)
  pen('M23-5L38-6M-36-6L-26-6',black,2.6)
  oval(25,-13,2.4,2.8,white,1)
  oval(36,-14,1.8,2.3,gold,.8)
  cut('M-37-14L-33-14L-33-10L-37-10Z',red,.7)
 }
 function cargo(i,lean){
  if(i===2){
   // The delivery truck is carrying one very unsettled fish.
   at(-15,-25,lean*.14)
   at(-16,0,.4*Math.sin(t*10))
   cut('M1-1L-12-8L-9 0L-12 7L2 1Z',gold,1.35);pop()
   plate('sardine',-21,-16,44,30,()=>{
    cut('M-17 0Q-10-7-4-7L-9-13L5-9L6-7Q17-6 19 1Q9 15-17 0Z',white,1.45)
    oval(11,-1,3.3,3.6,white,1);oval(12,0,1.34,1.37,black)
    pen('M5-5Q0 2 6 6M13 4L18 2M-9-1L-6 1L-4-1',black,1.1)
   },4)
   pop()
  }else if(!i){
   at(-12,-38,lean*.12)
   plate('luggage',-18,-24,33,29,()=>{
    cut('M-13-1L-14-9L7-12L10-1Z',colour?'#d6a23b':white,1.35)
    cut('M-5-11L-6-17L8-18L11-10Z',colour?'#347872':shade,1)
    pen('M-8-1L-10-9M5-1L2-16M-2-17V-20H4V-18',black,1.1)
   },4)
   pop()
  }else if(i===3){
   at(-34,-14,.29*Math.sin(t*5))
   pen('M0 0Q-4-15-11-22',black,1)
   oval(-11,-22,2.6,2.6,red,.75);pop()
  }
 }
 function car(id=0,impact=null,travel=t*89,braking=0,stop=-1){
  const i=(id%4+4)%4
  const wild=mods.has('cars')
  const axle=d=>impact===null||reduced?0:Math.max(0,1-Math.abs(impact+d)/13)
  const front=axle(17),rear=axle(-23)
  // Held poses for anticipation, a hard weight transfer, then counter-steer.
  const key=Math.floor(stop*14)
  const dive=reduced?0:([0,-.14,-.24,.35,1,.84,.38,-.34,-.2,.12,.09,-.05][key]||0)
  const roll=reduced?0:([0,-.18,-.39,-.24,0,.23,.32,.14,.03,.09][(Math.floor(t*12)+i*3)%10])
  const spring=roll*(wild?1:.54)*(1-braking)
  const siren=i===1&&stop>=0&&stop<2.3
  const lean=wild?Math.sin(travel*.066+i)*.42+braking:0
  oval(0,0,36,3.8,colour?'#14162455':'#15151540')
  at(0,-3*(front+rear),.11*(rear-front)+dive*.125)
  if(!reduced&&stop>.16&&stop<.56){
   pen('M-44-15L-54-17M-43-10L-68-11M-38-22L-57-26',black,1.3)
  }
  at(4*dive,Math.sin(travel*.074+i)*.53-2*spring,.058*lean+.038*dive+.067*spring,1+.17*dive-.12*spring,1-.205*dive+.23*spring)
  plate('car'+i+wild,-43,-47,87,51,()=>{
   if(wild)customBody(i)
   else shell(i)
   if(!colour){
    pen('M-36-4L-30-7M-14-6L-8-10L-11-6L-1-11L-6-6L3-8L1-6L13-8M29-5L36-5',black,1.03)
    if(!wild&&i!==2)pen('M-30-18L-22-19M-7-27L-13-21M-3-27L-7-23M27-18L34-17',black,.8)
   }
  })
  if(wild)cargo(i,lean)
  if(!siren||stop<.53){
  at((i===2?16:3)+lean*1.5,-24+Math.cos(t*6)*.55,lean*.17)
  plate('driver',-7,-6,14,12,()=>{
   oval(0,0,3.75,4,skin,1)
   pen('M-4-1L0-2L5-2M2 1L3 1',black,1.25)
  },4)
  if(wild&&braking>.4){
   at(0,0,-.13+.43*Math.sin(t*12))
   pen('M-4 0L-9-10',black,2)
   oval(-9,-10,2.3,2.3,skin,1)
   pen('M-10-11L-12-15M-8-11L-8-15',black,1.25)
   pop()
  }
  pop()
  }
  if(i===1){
   if(siren)pen('M-12-39L-18-45M-4-40V-48M4-39L11-44',black,1.6)
   const flash=Math.sin(6*t)>0
   pen('M-9-34H-5',flash?red:white,3)
   pen('M-3-34H1',flash?white:blue,3)
  }
  if(wild&&braking>.25){
   oval(-35,-12,3,2,red)
   pen('M-40-12L-46-12M-39-16L-42-19',red,1.4)
   if(braking>.67)pen('M40-23L45-28M41-17L50-18M41-13L47-10',black,1.5)
  }
  if(i===2&&impact!=null&&impact>-25&&impact<112&&!reduced){
   const u=(impact+25)/137
   for(let j=0;j<3;j++){
    const f=Math.min(1,Math.max(0,u*1.32-j*.13))
    if(!f||f===1)continue
    at(-32-f*(78+12*j),-31-4*f*(1-f)*(40+j*9)+26*f,10*f+j)
    cut('M-10-4L-6-1Q1-8 10 0Q2 7-6 1L-10 4Z',j===1?gold:shade,1)
    oval(6,0,1,1)
    pen('M3-2L3 2',black,.7)
    pop()
   }
  }
  pop()
  for(const x of [-23,17]){
   const squash=x>0?dive*.21:-dive*.09
   at(x,0,0,1+squash,1-squash)
   tire(0,x<0&&i===2?1.13:1,travel)
   pop()
  }
  if(wild&&braking<.2&&!siren)smoke(-36,-4,-1)
  if(stop>.18&&stop<.57)powder(stop-.18,1.25)
  pop()
  if(siren)skid(stop)
 }

 // A held contour first, then the little pieces of snow separate and
 // drop. Anchor the marks to the landing rather than to the camera.
 const spray=[
  'M10 2Q17-6 21-2L26-7L25 0L30-1L25 3M13 4L20 3',
  'M15 1Q20-7 24-6Q25-10 31-10L28-3L35-6L31 0M19-3L22-4M14 4L27 2',
  'M19-1L24-5Q23-8 29-9L27-5M34-6L39-10L38-6M23 2L29 0M14 4L20 3',
  'M26-2L30-4M34-5L37-8M39-4L42-5M23 3L33 2M17 5L20 4',
  'M33 1L36 0M40-2L44-3M30 4L35 3'
 ]
 function powder(age,scale=1){
  if(reduced||age<0||age>=.31)return
  const k=Math.floor(age*16)
  for(const dir of [-1,1]){
   at(0,0,.17,dir*scale,scale)
   plate('snow'+k,6,-14,42,22,()=>{
    if(k<2)cut(spray[k],snow,0)
    pen(spray[k],colour?'#466271':black,1.08)
    if(k===1||k===2)pen('M20-10L22-12M31-8L34-10',black,1.1)
   },4)
   pop()
  }
 }
 function footing(){
  plate('feet',-23,-5,47,17,()=>{
   pen('M-17-1Q-10 2 16-1M-12 1L16 0M-13-1L-19 2L-7-1L-18 4L-1 0L-16 5L5 0L-14 6L10-1L-9 6L12 1L-7 8L11 3L-2 8L5 7',colour?'#1c25189c':'#111111a0',.92)
   pen('M-10 8L-5 7M-3 10L2 8M14 3L17 2',black,.65)
  })
 }
 const officer=deputies({cut,pen,at,pop},black,white,reduced,kid,footing,()=>t)
 function skid(age){
  if(age<0||age>2.3)return
  const u=Math.min(1,age/.48)
  c.save()
  c.globalAlpha=Math.min(1,4*(2.3-age))
  at(-22,0,0,Math.max(.02,u),1)
  pen('M-26 0H0M-27-4L1-4M12 0L31 0','#22222299',1.7)
  pop()
  if(!reduced&&age<.87)for(let j=0;j<5;j++){
   const a=Math.min(1,Math.max(0,(age-.045*j)/.62))
   if(!a||a===1)continue
   at(-20-a*(13+j*5),-2-a*(16+j%2*13),j*.5,a+.38)
   c.globalAlpha=1-a
   cut('M-7 1Q-8-6-2-5Q4-11 6-4Q13-3 7 3Q4 8-2 5Q-7 6-7 1',white,1.1)
   pop()
  }
  if(age>.42&&age<1.74){
   at(9,-8,0,Math.min(1,(age-.42)*7,(1.74-age)*6),1)
   cut('M0-16L-16-12L-25 12L0 2Z',white,1.25)
   cut('M-3-12L-14-10L-17-4L-4-6Z',deep,.86)
   pen('M-19 6L-4 1',black,1.8)
   pop()
  }
  c.restore()
 }

 // The same cut branches are used for the near trees and the tree line.
 // Leave green tips poking through the snow at different heights.
 const spruce=sketch.pine
 function pine(s){
  at(0,0,0,s*.52*(s>1?-1:1),s*.5)
  plate(s>1?'fir':'pine',-46,-123,92,127,()=>spruce(s>1))
  pop()
 }
 const crossing=sketch.sign
 function sign(){
  at(0,0,-.016,.238)
  plate('sign',-83,-86,165,340,crossing)
  pop()
 }
 const crests=[
  'M0 2Q5 3 10-1Q14-5 19-4L16-1Q22 3 29 1M8 4L14 2',
  'M0 1Q8 4 12-3Q15-7 21-5Q16-1 21 1L30 2M9 3L15 1',
  'M2 0Q9 3 14-4Q20-7 23-2Q17-4 20 0Q25 3 33 0M15 2L18 3',
  'M4 2Q12 3 17-2Q22-4 24 0L32 1M17 2L24 3M30-3L33-5',
  'M7 2L20 0L25 2L35 0M22-2L24-4M28 4L32 3',
  'M11 1L18 0L24 2L32 1M31-1L34-2M24 4L29 3'
 ]
 function current(left,speed){
  const d=Math.sign(speed),drift=(t*speed*18)%92,frame=Math.floor(t*9)
  // The water still moves continuously. Six hand-inked phases travel
  // independently of the logs. Keep the downstream fringe on screen.
  for(let j=-2;j<7;j++){
   const x=left%92+j*92+drift
   if(x+(d>0?72:2)<0||x-(d>0?2:72)>360)continue
   at(x,Math.sin(t*2+j)*1.1,0,d,1)
   const phase=(frame+j+12)%6
   plate('wave'+phase,-2,-17,74,34,()=>{
    for(let k=0;k<2;k++){
     at(k*41,k?10:-8,0,k?.63:.91,k?.73:1)
     pen(crests[(phase+3*k)%6],colour?white:black,1.29)
     pop()
    }
    pen('M5 10Q9 13 20 12M41-6L54-8M27-2L39-3',colour?'#245972':deep,.92)
    pen(['M31 6L37 5M53-5L64-7','M36 6L39 6M56-7L67-8','M39 7L44 6M60-7L67-8'][phase%3],colour?white:black,1.06)
   },3)
   pop()
  }
 }
 function raft({drop,tilt,age,dir}){
  const fancy=mods.has('logs')
  c.transform(1,.175,0,1,0,0)
  const ripple=Math.sin(t*4)*.7
  at(0,drop*.22,0)
  plate("hull",-59,-7,118,18,()=>{
   if(colour)oval(0,1,55,6,'#091f3560')
   else pen('M-52 4L-38 6M-29 5L33 5M35 4L43 4',black,1.1)
   pen('M-52 1Q-51 8-32 6M-22 7L6 8L18 7M36 6Q49 9 54 2',white,1.35)
  },3)
  pop()
  at(0,ripple+drop,tilt)
  plate('raft'+fancy,-58,-34,116,44,()=>{
   sketch.log(fancy)
  })
  pop()
  at(0,0,0,dir,1)
  const wake=Math.floor(t*8)%4
  plate('wake'+wake,-78,-10,148,22,()=>{
   pen([
    'M-47-2Q-55 4-63 0M-59 4L-69 5M48 2Q54-4 58-4M54 3L61 2',
    'M-46 0Q-56 4-63-1L-69 1M-63 5L-72 6M46 1Q55-6 61-3L56-2M54 4L63 3',
    'M-47 1Q-56 4-65 0L-72 1M-57 5L-63 6M49 1Q57-8 62-6L59-3M55 3Q58 4 65 1',
    'M-48 0Q-55 4-60 0M-64 1L-74 3M-59 5L-66 6M50 0L55-5L61-6M53 4L64 2'
   ][wake],colour?white:black,colour?1.55:1)
  },3)
  pop()
  if(!reduced&&age>=0&&age<.62){
   const u=age/.62
   c.globalAlpha=1-u
   for(const side of [-1,1]){
    at(side*(41+u*15),2-u*3,0,side,1)
    pen('M-6 2Q10 6 17-3',colour?white:black,1.65)
    for(let i=0;i<3;i++)oval((3+i*9)*u,-4*u*(1-u)*(12+i*5),1.6,2.65,white,colour?0:.87)
    pop()
   }
  }
 }

 function lane(r,left){
  const n=(r.type==='grass')?(r.id%7+7)%7:(r.id%4+4)%4
  const offset=Math.floor(-left/120)*120
  c.translate(offset,0)
  // Each strip is wider than the glass plus the repeat. Its starting
  // coordinate stays married to this row when the camera moves.
  plate(r.type+n,-1,-22,487,44,()=>{
   for(let i=0;i<4;i++){
    at(i*120,0,0)
    const fill=col=>{c.fillStyle=col;c.fillRect(-1,-21,121,42)}
    {
     fill(colour?({river:'#518eb0',road:'#c2c4c7',train:'#dae4e9'}[r.type]||white):white)
     if(r.type==='grass'){
      // Vary the scatter per bank without preparing an endless set of plates.
      const k=[0,2,1,3,1,0,3][n]
      const flip=(n+i*3)%3===1
      at(flip?120:0,0,0,flip?-1:1,n%3===2?.81:1)
      sketch.ground(r.type,(k+i)%4)
      pop()
     }else sketch.ground(r.type,(n+i)%4)
    }
    pop()
   }
  })
 }

 function cover(idle){
  c.fillStyle=snow;c.fillRect(0,0,360,800)
  plate('pass',0,0,360,435,()=>{
   c.fillStyle=sky;c.fillRect(0,0,360,340)
   sketch.ridge();pass.village()
   const grove=
    [[-4,364,.9],[112,367,.76],[125,371,.46],[269,364,.69],[284,368,.37],[325,355,.79],[363,358,1.03]]
   for(const [x,y,s] of grove){
    at(x,y,0,s);spruce(x%2===1,.081*Math.cos(x));pop()
   }
  })
  pass.lift(t)
  if(!reduced){
   // One fill keeps the individual sizes, drifts and exposure times.
   if(colour){c.beginPath();c.fillStyle=snow}
   for(let j=0;j<(colour?43:30);j++){
    const y=(j*109+t*(13+j%9)+(colour?0:53*Math.sin(j*9)+55))%399
    const sx=(363+j*137+8*Math.sin(j+t*.87))%363
    if(colour){
     const rx=1+j%3*.37
     c.moveTo(sx+rx,y);c.ellipse(sx,y,rx,1+j%3*.41,0,0,Math.PI*2)
    }else{
     at(sx,y,j,.61+.14*(j%4))
     pen(j%3?'M-1-1Q2-3 1 1Q-1 3-1-1':'M-2 1L2-2M0-3L1 2M-2-1L2 1',black,1.06)
     pop()
    }
   }
   if(colour)c.fill()
  }
  const x=(t*93+250)%476-62
  at(x,392,0,1.13);car(0);pop()
  plate('verge',0,250,360,411,()=>{
   cut('M-2 402Q75 403 154 401L363 402V482H-2Z',snow,0)
   for(const [x,y,s] of ([[-10,439,1.29],[0,430,.83],[345,417,1.12],[368,432,.95]])){
    at(x,y,0,s);spruce(x%2===1,.081*Math.cos(x));pop()
   }
   sketch.verge()
   at(55,342,-.11,.64);crossing();pop()
  })
  plate('masthead',12,76,336,129,()=>masthead(c,black,nib))
  at(179,648,0)
  kid.pose(t,colour||mods.has('santa'),reduced,0,0,'front',idle,false,true)
  pop()
 }
 function begin(frame,options){t=reduced?0:frame/16;mods=options}
 function arrest(x,y,age){
  if(reduced)return
  const i=Math.floor(age*16)
  if(i<3||i>16)return
  const burst=Math.sin(Math.min(1,(age-.18)/.53)*Math.PI)
  at(x,y-10,0)
  if(burst>0)for(let n=0;n<6;n++){
   at(0,0,n*1.13+i*.08)
   at(20+burst*16,0,0,burst)
   cut('M-8-1L-3-3L-1-10L3-3L8-4L5 1L9 7L1 4L-4 7L-4 3Z',white,1.4)
   pop();pop()
  }
  if(i>=7){
   at(0,-16,i%2?.03:-.03)
   pen('M-38 0Q-47-12 6-12Q38-11 32-1Q29 5 1 5M-31 2L-23 4',black,1.25)
   for(let j=0;j<3;j++){
    const a=i*.64+j*2.09
    at(32*Math.cos(a),-4+8*Math.sin(a),a,.64)
    cut('M0-8L2-2L8-1L3 2L5 8L-1 4L-6 7L-4 1L-7-3L-2-2Z',gold,1.7)
    pop()
   }
   pop()
  }
  pop()
 }
 function punch(x,y,age,water,rail){
  if(reduced)return
  const dt=age-(water?.24:.19)
  if(dt<=0||dt>.59)return
  const n=dt/.59
  const zoom=Math.min(1,dt*11)*(1+.13*Math.sin(n*12))*(1-Math.max(0,n-.8)*5)
  at(Math.max(74,Math.min(286,x)),y-57-16*n,-.13+.045*Math.sin(n*12),zoom)
  cut('M-59 9L-44-1L-62-24L-29-15L-30-26L-10-19L0-31L12-19L49-29L41-13L64-15L49 1L60 13L35 12L32 23L9 17L-10 31L-12 17L-49 24L-41 13Z',gold,2)
  print(c,water?'GLUG':rail?'CLANK':'SPLAT',-4,-11,71,22,black)
  cut('M36-12L42-12L40 3L36 3ZM36 6H40V10H36Z',black,.6)
  pop()
 }
 return {begin,cover,lane,verge:pass.verge,powder,current,footing,skid,player,car,trainCar,officer,arrest,raft,flat,pine,sign,cap,punch}
}

// Rip off the photocopy along a torn edge. No pixel readback.
export function develop(canvas){
 const before=document.createElement('canvas')
 before.width=canvas.width;before.height=canvas.height
 before.getContext('2d').drawImage(canvas,0,0)
 return (c,age)=>{
  if(age>=.92)return false
  const y=900*(1-(1-age/.92)**2)-50
  c.save();c.beginPath();c.moveTo(0,y)
  for(let i=0;i<31;i++)c.lineTo(i*12,y+Math.sin(38*i)*6-i*1.25)
  c.lineTo(360,800);c.lineTo(0,800);c.closePath()
  c.clip();c.drawImage(before,0,0,360,800)
  c.strokeStyle='#fffef8';c.lineWidth=11;c.stroke()
  c.restore();return true
 }
}

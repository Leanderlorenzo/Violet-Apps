import {T,V,world,Build,solid,rug,rand,seed,layers,rotation} from './scene.js'
import {span,endX,route,level,drop,steps,run,liftX,elevator} from './route.js'
export {span}
const sill=0x253039,porcelain=0xd9dace
const glow=new T.MeshBasicMaterial({vertexColors:true,color:0x9f998b})
const skylineMaterial=new T.MeshBasicMaterial({vertexColors:true})
function choose(list){return list[Math.floor(rand()*list.length)]}
// Model the city behind the curtain wall in three depth ranges. In oblique projection,
// distance alone doesn't give parallax, so distant blocks translate with the camera.
function skyline(){
 for(let row=0;row<3;row++){
  let rate=[.51,.75,.89][row],z=-5.68-row*2.86
  let b=new Build(false)
  let x=-10,start=x
  while(x<(endX+5)*(1-rate)+10){
   let w=rand(.341,.969),d=rand(.211,.504)
   // Setbacks and smaller window bays suggest distance across the river.
   const high=row===0&&Math.sin(x*6.31+1)>.41
   const ridge=high?rand(3.561,4.439):rand(2.133,3.147)+.14*row
   let sx=x+.32*z,top=(ridge+.46*z)/.888
   let col=choose([[0x5c5966,0x666674,0x54535d,0x716a74],[0x817b83,0x7d7d87,0x867d85],[0x999391,0x959296,0x969296]][row])
   let c=new T.Color(col)
   let light=c.clone().multiplyScalar(1.135),dark=c.clone().multiplyScalar(.714)
   const begin=b.c.length
   b.box(col,sx,top-2,z,w,4,d)
   b.box(light,sx,top,z,w+.02,.051,d+.02)
   if(row!==2){
    let side=rand()>.55
    let n=Math.ceil(w/.103)
    b.box(dark,sx+w*.5,top-2,z,.012,3.96,d)
    for(let i=0;i<11;i++){
     let y=top-.084-.113*i
     if(side){
      b.box(dark,sx,y,z+d*.5,w-.048,.067,.014)
      b.box(c,sx+w*.5+.009,y,z,.011,.067,d-.048)
     }else for(let k=0;k<n;k++)b.box(rand()<.12?choose([0x928677,0x957966,0x808087,0x989392]):dark,sx+w*((k+.5)/n-.5),y,z+d*.5,w/n*.64,.069,.017)
    }
    if(side)for(let i=0;i<=n;i++)b.box(light,sx+w*(i/n-.5),top-.642,z+d*.5+.012,.014,1.269,.012)
    b.box(col,sx+.1,top+.087,z,w*.39,.177,d*.56)
    const style=high?2:Math.floor(rand()*6)
    if(style===0){
     // A little water tower standing on four steel legs.
     const tx=sx-w*.218
     for(const i of [-1,1])for(const k of [-1,1])b.box(dark,tx+i*.09,top+.122,z+.093*k,.018,.217,.018)
     b.cyl(dark,tx,top+.322,z,.257,.235,.257,1,12)
     b.cyl(c,tx,top+.484,z,.303,.103,.303,.024,12)
     for(const y of [.233,.414])b.cyl(c,tx,top+y,z,.263,.016)
    }else if(style<3){
     for(const [h,scale] of [[.317,.53],[.422,.331]])b.box(c,sx,top+h*.5,z,w*scale,h,d*scale)
     b.box(dark,sx,top+.58,z,.019,.37,.02)
     b.box(0xc37553,sx,top+.761,z,.028,.028,.029)
    }else if(style===4){
     for(let k=0;k<3;k++)b.box(dark,sx-w*.28+.094*k,top+.146,z,.061,.267+.039*k,.097)
    }
   }
   // Paint the city per vertex. Keep detail at roof level, lose it
   // progressively in the recessed streets between buildings.
   for(let i=begin;i<b.c.length;i+=3){
    const depth=Math.max(0,Math.min(1,(top-b.p[i+1])*.61))
    const shade=1.015+.119*depth+.13*b.n[i+1]-.17*Math.abs(b.n[i])
    b.c[i]*=shade
    b.c[i+1]*=shade+.012
    b.c[i+2]*=shade+.046
   }
   x+=w+rand(.058,.468)
   if(x-start>=3.754){
    layers.push({mesh:b.mesh(world,skylineMaterial,false),rate})
    b=new Build(false);start=x
   }
  }
  if(!b.p.length)continue
  const mesh=b.mesh(world,skylineMaterial,false)
  layers.push({mesh,rate})
 }
 commuter()
}

// The viaduct, carriage bodies, glazing and railings sit between the
// window wall and the nearest rooftops. Travel is measured in game time.
function commuter(){
 const track=new Build(false),train=new Build(false),z=-4.716,y=.353
 const graphite=0x28343a,steel=0x556163
 for(let j=-3;j<17;j++){
  const u=j*4
  track.box(graphite,u,y-.06,z,4,.104,.301)
  track.box(steel,u,y-.046,z+.148,4,.038,.029)
  track.box(graphite,u,y-.539,z,.166,.988,.193)
  for(const s of [-1,1])track.bar(graphite,V(u,y-.547,z),V(u+s*.443,y-.11,z),.063,.065)
  track.box(steel,u,y+.425,z,4,.008,.012)
  track.box(steel,u+.15,y+.208,z-.071,.021,.44,.019)
 }
 layers.push({mesh:track.mesh(world,skylineMaterial,false),rate:.628})
 for(let j=0;j<4;j++){
  const x=-.32*4.716+(j-1.5)*1.442
  train.box(0x788384,x,y+.147,z,1.407,.218,.212)
  train.box(graphite,x,y+.181,z+.106,1.39,.101,.013)
  train.box(0xb0683c,x,y+.108,z+.113,1.394,.021,.009)
  train.box(0x465459,x,y+.267,z,1.331,.024,.187)
  train.box(0x495450,x,y+.298,z,.419,.036,.119)
  for(let i=0;i<11;i++){
   const u=x+(i-5)*.121
   if(i===2||i===8)train.box(steel,u,y+.143,z+.115,.133,.207,.016)
   train.box([0xb4a782,0x9e926e,0xb3ae9b,0x686e63][(7*i+j)%4],u,y+.183,z+.127,.096,.062,.009)
   if((i+j)%3)train.box(0x474945,u+.021,y+.168,z+.139,.032,.034,.009)
  }
  for(const s of [-1,1])train.box(graphite,x+s*.467,y+.032,z,.216,.051,.177)
 }
 const mesh=train.mesh(world,skylineMaterial,false)
 layers.push({mesh,rate:.628,travel:(t,x)=>((t*.037+100-.372*x)%43)-20+.372*x})
}
// Honed stone slabs and narrow smoked planks. Open joints reveal the
// darker bedding. A cooler strip at the curtain wall catches the sky.
function flooring(cx,zone,color){
 const plank=zone===4||zone===1
 const base=new T.Color(color||[0x686b69,0x50524e,0x97917f,0x646974,0x4c4d4a][zone])
 const b=new Build(false),count=plank?37:zone===0?13:11
 const depth=8.912/count,width=plank?2.025:span/(zone===0?8:7)
 const bed=base.clone().multiplyScalar(plank?.721:.465)
 b.box(bed,cx,-.056,.256,span,.083,8.912)
 const gap=plank?.006:.014
 for(let j=0;j<count;j++){
  const z=-4.2+(j+.5)*depth
  for(let a=plank?-width*((7*j)%5)/5:0;a<span-.001;a+=width){
   const lo=Math.max(0,a),hi=Math.min(span,a+width)
   const tone=base.clone().multiplyScalar(rand(.92,1.067))
   if(z< -2.7)tone.multiplyScalar(.95-(z+2.7)*.121)
   const p=b.c.length
   b.box(tone,cx+(lo+hi-span)*.5,-.009,z,hi-lo-gap,.016,depth-gap)
   for(let k=p;k<b.c.length;k+=3){
    const u=b.p[k]-cx,v=b.p[k+2]
    const pool=.922+.125*Math.cos(2.327*u-.62*v)+.064*Math.sin(2.421*v+u)
    b.c[k]*=pool;b.c[k+1]*=pool;b.c[k+2]*=pool
   }
  }
 }
 b.mesh(world,rug,false)
}
const leaf=new T.BufferGeometry()
const leafTones=[.48,.72,1.35,.73,.86,1.43,.97,1.05,.63,.71]
leaf.setAttribute('position',new T.Float32BufferAttribute([
 0,-.5,0, -.43,-.14,0, 0,-.14,.45, .43,-.14,0,
 -.39,.22,.12, 0,.22,.47, .39,.22,.12, .09,.54,-.1, 0,-.14,-.32, 0,.22,-.28
],3))
leaf.setIndex([0,2,1,0,3,2,1,2,4,4,2,5,2,3,5,5,3,6,4,5,7,5,6,7,
 0,1,8,0,8,3,1,4,8,4,9,8,8,9,3,9,6,3,4,7,9,9,7,6])
leaf.computeVertexNormals()
export function plant(b,x,y,z,h,ceramic=0xa9ada1){
 let r=h*.145
 b.cyl(ceramic,x,y+r,z,r*1.65,r*2,r*1.65,1.15,12)
 b.cyl(0x282717,x,y+2*r,z,r*1.83,.014)
 for(let i=0;i<14;i++){
  let a=i*2.4,len=h*rand(.14,.307),t=h*rand(.47,1),iX=Math.sin(a),iZ=Math.cos(a)
  let root=V(x+iX*r*.18,y+1.85*r,z+iZ*r*.18),mid=V(x+iX*len*.53,y+t*.81,z+iZ*len*.53)
  b.bar(0x44522a,root,mid,.012,.012,true)
  let q=V(x+iX*len,y+t,z+iZ*len)
  const shade=choose([0x415c37,0x6d8543,0x315943,0x264d3b,0x647637])
  // Fold each lance-shaped leaf along a real midrib. The two planes
  // take different vertex values from the stem out to the point.
  const start=b.c.length
  b.add(leaf,shade,q.x,q.y,q.z,h*.114,h*rand(.24,.413),h*.029,rotation(.56+i%4*.241,a,0))
  for(let j=0;j<leafTones.length;j++)for(let k=0;k<3;k++)b.c[start+3*j+k]*=leafTones[j]
  b.bar(0x859752,mid,V(q.x,q.y,q.z),.008,.008)
 }
}
// Fluted reveals at the edges of each masonry pier and a recessed
// shadow joint between each pair of stone panels.
function pier(b,x,z,w,h=3.6){
 const broad=w>1.4,panels=broad?Math.ceil(w/1.24):1
 const tone=broad?0x575e60:0x848989
 b.box(0x232931,x,h*.5,z-.025,w,h,.159)
 for(let j=0;j<panels;j++){
  const u=x+(j+.5-panels*.5)*w/panels
  for(let k=0;k<4;k++){
   let y=h*(k+.5)/4
   b.box(tone,u,y,z+.062,w/panels-.013,h/4-.017,.103)
   b.box(0x62696b,u+w/panels*.5-.012,y,z+.088,.019,h/4-.019,.062,.366)
  }
 }
 b.box(0x242b30,x,.083,z+.057,w+.014,.165,.171)
 b.box(0x73767a,x,.168,z+.131,w+.012,.015,.026)
}
let fixtures=[]
export function detachableFixtures(add){for(const fixture of fixtures)add(...fixture)}
function facade(x,zone){
 let b=new Build(),lights=new Build()
 // The glazing is set well behind dark mullions. Leave the full
 // upper panes open to the hazy, layered skyline.
 const low=zone===0?.642:.391
 b.box(0x273e52,x,low*.5,-4.124,span,low,.181)
 b.box(0x22282c,x,.084,-4.022,span,.168,.033)
 b.box(0x65686a,x,low+.019,-4.082,span,.049,.216)
 for(let i=-3;i<=3;i++){
  let u=x+span*i/6
  b.box(0x14171b,u,1.91,-4.145,.099,3.82,.223)
  b.box(0x484949,u+.043,1.91,-4.04,.014,3.82,.037)
  if(i===-3||i===1)pier(b,u,-4.006,i===1?.391:.638)
 }
 if(zone===0){
  pier(b,x-2.862,-4.012,1.701)
  plant(b,x-2.912,0,-3.477,1.838,0x3a4243)
  b.box(0x1f272b,x+2.765,.325,-3.681,2.246,.633,.547)
  b.box(0x857061,x+2.765,.661,-3.677,2.273,.041,.586)
  for(let i=0;i<4;i++){
   const u=x+1.932+i*.557
   b.box(0x364350,u,.363,-3.396,.54,.513,.038)
   b.box(0x91918e,u,.524,-3.368,.196,.025,.025)
  }
  plant(b,x+3.387,.688,-3.651,.833,0x837b70)
 }
 if(zone===1){
  pier(b,x-2.029,-3.957,3.251)
  const screen=new Build()
  screen.box(0x13191e,x-1.872,1.67,-3.752,2.43,1.43,.08)
  screen.box(0x2b3036,x-1.872,1.67,-3.704,2.363,1.356,.026)
  // Recessed conference display in standby, set into a panelled wall.
  // The return and slim highlight belong to the breakable cabinet.
  screen.box(0x25292d,x-1.872,1.666,-3.68,2.318,1.307,.018)
  screen.box(0x45494a,x-1.872,1.024,-3.665,2.321,.019,.017)
  screen.box(0x915847,x-.808,1.006,-3.658,.018,.009,.013)
  for(const side of [-1,1]){
   b.box(0x23272b,x-1.872+side*1.271,1.619,-3.825,.02,2.736,.073)
   b.box(0x656869,x-1.872+side*1.284,1.619,-3.799,.011,2.732,.021)
  }
  screen.box(0x17181a,x-1.87,2.448,-3.707,.17,.105,.11)
  fixtures.push(['monitor',screen,x-1.872,1.674,-3.724,2.451,1.584,.149])
  plant(b,x+2.629,0,-3.342,1.742)
 }
 if(zone===2){
  b.box(0x62655f,x-1.154,1.758,-4.01,5.286,3.516,.114)
  for(let j=0;j<8;j++){
   b.box(0x98876d,x-3.444+j*.606,.483,-3.634,.591,.956,.663)
   b.box(sill,x-3.445+j*.606,.867,-3.285,.211,.023,.027)
  }
  b.box(0xa8a290,x-1.313,.972,-3.636,4.954,.076,.716)
  for(let j of [1.572,2.257]){
   b.box(0x745437,x-1.189,j,-3.78,4.801,.082,.423)
   lights.box(0xffe2a4,x-1.182,j-.055,-3.665,4.692,.038,.041)
   for(let k=0;k<18;k++){
    let u=x-3.407+k*.245
    if(k%5===0)plant(b,u,j+.05,-3.72,.337,0x947756)
    else b.cyl(choose([0x34464b,0xc65b37,0xffedc8,0xdee1d1]),u,j+.136,-3.731,.135,.182)
   }
  }
  let brewer=new Build()
  brewer.box(0x212021,x-2.815,1.241,-3.542,.633,.463,.37).box(0x918c83,x-2.815,1.388,-3.321,.652,.178,.137)
  for(let i of [-1,1])brewer.cyl(porcelain,x-2.815+i*.157,1.088,-3.317,.12,.14)
  fixtures.push(['brewer',brewer,x-2.815,1.242,-3.457,.689,.494,.531])
  const fridge=new Build()
  fridge.box(0x262f34,x+1.884,1.151,-3.663,1.034,2.302,.852)
  for(let i of [-1,1])fridge.box(0x848886,x+1.884+i*.258,1.16,-3.23,.502,2.237,.034).box(0x232c31,x+1.884+i*.061,1.141,-3.163,.034,.589,.05)
  fixtures.push(['fridge',fridge,x+1.884,1.151,-3.663,1.034,2.302,.852])
  plant(b,x+3.082,0,-3.396,1.686,0xb96037)
 }
 if(zone===3){
  // Three individually breakable Venetian blinds, staggered to let
  // the city show through behind the desks.
  for(let i=0;i<3;i++){
   const u=x+(i-1)*span/6,h=[1.35,.83,1.14][i],top=2.48
   const blind=new Build(),w=span/6-.074
   blind.box(0x3a4142,u,top,-3.893,w,.074,.091)
   for(let k=0;k<Math.floor(h/.091);k++)
    blind.box(0x9c9c90,u,top-.071-.091*k,-3.873,w,.016,.097,0,.56)
   for(const side of [-1,1])blind.box(0x605e56,u+side*.448,top-h/2,-3.857,.011,h,.013)
   blind.box(0x686d6b,u,top-h,-3.866,w,.04,.086)
   fixtures.push(['blind',blind,u,top-h/2,-3.87,w,h+.05,.12])
  }
  plant(b,x+2.449,0,-3.176,1.766,sill)
 }
 if(zone===5){
  pier(b,x-1.35,-4.003,.49)
  for(const i of [-1,1]){
   const u=x+i*2.76
   b.box(0x282f35,u,.292,-3.756,2.419,.584,.556)
   b.box(0x807566,u,.596,-3.74,2.455,.046,.601)
   for(let j=-1;j<=1;j++){
    b.box(0x4c5557,u+j*.792,.316,-3.47,.777,.481,.045)
    b.box(0x232c31,u+j*.792,.491,-3.442,.213,.027,.024)
   }
  }
 }
 if(zone===4){
  pier(b,x-2.758,-3.937,2.381)
  // Recessed double doors, nickel handles and a blue upholstered banquette.
  b.box(0x222527,x-2.711,1.174,-3.782,1.966,2.348,.093)
  for(const s of [-1,1]){
   const u=x-2.711+s*.463
   b.box(0x414649,u,1.151,-3.746,.914,2.271,.092)
   b.box(0x777d7f,x-2.711+s*.084,1.027,-3.661,.024,.316,.059)
  }
  b.box(0x192b3a,x+2.598,.228,-3.578,2.435,.429,.723)
  b.box(0x263d4e,x+2.598,.655,-3.879,2.429,.581,.159)
  for(let k=0;k<3;k++)b.box(0x34495c,x+1.79+k*.808,.435,-3.512,.792,.145,.613)
  plant(b,x+.939,0,-3.489,1.739,0x3c4743)
 }
 if(zone===2){
  for(let u of [x-1.91,x-.812,x+.279]){
   b.box(0x1b1b18,u,3.071,-2.273,.012,1.273,.012)
   b.cyl(0x232223,u,2.382,-2.273,.483,.267,.483,.345,14)
   lights.cyl(0xffda86,u,2.237,-2.273,.456,.074)
  }
 }
 b.mesh(world,solid,false)
 if(lights.p.length)lights.mesh(world,glow,false)
}
function staircase(x,late){
 const b=new Build(),l=new Build(),accent=late?0xca823c:0x30736d
 const side=x-run/2,stone=late?0x736956:0x627074
 // Half treads at each landing keep the center of each step on the walk curve.
 for(let i=0;i<=steps;i++){
  const left=i?side+(i-.5)*run/steps:x-span/2
  const right=i===steps?x+span/2:side+(i+.5)*run/steps
  const y=-drop*i/steps,w=right-left
  b.box(stone,(left+right)/2,y-.269,-.885,w,.531,6.732)
  // The cut edge faces the camera. The side of the flight is built up
  // to the lower landing so the riser thickness remains legible.
  b.box(late?0x685649:0x525d60,(left+right)/2,(y-drop-2.683)/2,2.459,w,y+drop+2.683,.156)
  b.box(late?0xb69664:0x889392,(left+right)/2,y-.044,2.526,w,.097,.081)
  b.box(sill,(left+right)/2,y-.174,2.51,w,.106,.062)
  if(i%3===1)l.box(0xffdf95,(left+right)/2,y-.175,2.546,.183,.047,.021)
  for(let z of [-1.973,2.359]){
   b.box(late?0xc3a071:0x858e8d,(left+right)/2,y+.025,z,w,.047,.122)
   if(i%2===1)b.cyl(0x424c50,(left+right)/2,y+.054,z,.041,.012)
  }
  for(let z of [-1.516,-.293,.929,2.15])b.box(late?0x918269:0x808d8c,(left+right)/2,y+.001,z,w,.003,.012)
  b.box(late?0xb49670:0x9aa2a0,(left+right)/2,y-.015,-.852,w,.03,6.758)
  if(i<steps){
   b.box(late?0x796854:0x657074,right-.027,y+.001,-.852,.043,.007,6.758)
   b.box(late?0xb69869:0x8c917e,right-.011,y-.019,-.852,.022,.039,6.758)
  }
 }
 b.box(0x444e50,x,-.12,-4.24,span,7.58,.19)
 for(let i=0;i<9;i++){
  const u=x+(i-4)*.9
  for(let j=0;j<6;j++)b.box((j+i)%3?0x8a918d:0x848b88,u,2.72-j*1.12,-4.13,.894,1.116,.09)
  b.box(0x202b2e,u,1.689-(i-1)*.428,-4.041,.71,1.969,.142)
  for(let j=0;j<3;j++)b.box(0xb8d3cf,u,1.689-(i-1)*.428+(j-1)*.622,-3.959,.64,.581,.074)
 }
 for(let [x1,y1,x2,y2] of [[x-span/2,0,side,0],[side,0,side+run,-drop],[side+run,-drop,x+span/2,-drop]]){
  b.bar(accent,V(x1,y1+.731,-4.022),V(x2,y2+.731,-4.022),.34,.12)
  for(let y of [.1,.53,.98])b.bar(y>.8?0xdab687:sill,V(x1,y,-2.155).add(V(0,y1,0)),V(x2,y+y2,-2.155),y>.8?.074:.038,.049,true)
 }
 for(let j=0;j<=6;j++){
  const u=side+run*j/6,y=-drop*j/6
  b.box(sill,u,y+.486,-2.155,.045,.971,.049)
  b.cyl(sill,u,y+.019,-2.155,.135,.038)
  if(j%2===0)l.box(0xffeac1,u,y+.262,-3.996,.32,.072,.066)
 }
 b.mesh();l.mesh(world,glow,false)
}
let car,leaves,indicator,shutters
function cabin(x){
 const b=new Build(),g=new Build(),edge=0x25272c,inset=0x5a584d,brass=0xb38652
 car=new T.Group();car.position.x=x;world.add(car)
 const well=new Build()
 well.box(0x1e262b,x,-4.218,-3.782,span,10,.32)
 // Alternating landings visible through the observation windows.
 for(let i=-4;i<=4;i++){
  const y=-drop+1.53*i
  well.box(0x48525b,x,y,-3.531,span,.217,.178)
  for(let k=-3;k<=3;k++){
   well.box(i%2?0x738994:0xa1b8bd,x+k*1.15,y+.732,-3.525,1.106,1.20,.092)
   well.box(i%2?0xf7c894:0xf3eed8,x+k*1.15,y+.36,-3.448,.99,.097,.067)
  }
 }
 for(let k of [-3.87,-3.57,-2.52,-2.398,2.398,2.52,3.57,3.87])well.box(0x283339,x+k,-drop*1.5,-3.216,.052,11,.097)
 // Faceted shaft reveal between the two levels and beneath the upper floor.
 const reveal=x-span/2
 well.box(0x30383b,reveal-.201,-drop-3,-.26,.4,5.976,9.723)
 for(let k=0;k<17;k++){
  const v=-3.641+k*.491
  well.box(k%2?0x3b444a:0x414a50,reveal+.006,-drop-2.827,v,.018,5.632,.474)
  well.box(edge,reveal+.019,-drop-2.397,v-.214,.033,4.722,.041)
  for(let j=0;j<5;j++)well.box(0x757365,reveal+.034,-drop-.297-j*.631,v-.214,.019,.048,.052)
 }
 for(let y of [-drop-.126,-drop-1.523,-2*drop+.173])well.box(0x262d35,reveal+.034,y,.266,.068,.117,8.333)
 well.mesh(world,solid,false)
 b.box(edge,0,-1.661,0,span,3.303,8.921)
 for(let j=0;j<15;j++)b.box(0x414a4c,span*.5,-1.671,-3.871+j*.56,.029,3.282,.546)
 for(let j=0;j<8;j++)for(let k=0;k<11;k++)b.box((j+k)%2?0x656568:0x605f62,(j-3.5)*span/8,-.008,-3.76+k*.813,span/8-.008,.016,.805)
 for(let i of [-1,1]){
  b.box(brass,0,.004,i*2.259,7.74,.012,.031)
  b.box(brass,i*3.862,.004,0,.034,.012,4.55)
  b.box(edge,i*2.72,.364,-2.151,2.641,.728,.173)
  b.box(inset,i*2.72,.345,-2.037,2.591,.567,.068)
  b.box(edge,i*2.72,2.835,-2.151,2.661,.487,.188)
  b.box(0x99937c,i*2.705,.926,-1.972,2.649,.071,.114)
  for(let u of [1.299,1.711,3.761,3.991])b.box(u<1.4?brass:edge,i*u,1.536,-2.094,.098,3.064,.208)
  b.box(0x6d695e,i*1.536,1.394,-2.091,.394,2.793,.19)
  b.box(0x27282a,i*1.53,1.27,-1.966,.238,.82,.079)
  for(let k=0;k<5;k++)for(let d of [-1,1])b.oval(k===3&&d===1?0xffb850:0xc8ba9f,i*1.53+.052*d,1.051+.108*k,-1.914,.065,.065,.034)
  g.box(0xffe6b7,i*1.53,1.588,-1.912,.135,.052,.023)
  g.box(0xffe5b1,i*2.72,2.578,-2.053,2.385,.064,.081)
  for(let k=0;k<4;k++)b.box(k%2?0x484443:0x51514e,i*3.609,.331,-1.845+k*.198,.725,.662,.191)
 }
 b.box(0x201e1c,0,2.678,-2.125,2.662,.357,.206)
 b.box(0xb28a5e,0,2.437,-2.071,2.736,.104,.163)
 b.box(0x4b5357,0,1.234,-3.11,2.641,3.228,.073)
 for(let i of [-1,1]){
  b.box(0x333636,i*.591,1.21,-3.011,1.151,2.361,.132)
  for(let k=0;k<6;k++)b.box(k%2?0x576566:0x5c6765,i*(.122+k*.193),1.31,-2.917,.185,2.074,.049)
  b.box(0x98a19b,i*.531,1.011,-2.88,1.061,.082,.051)
  g.box(0xffe3a2,i*1.122,1.36,-2.841,.033,2.074,.056)
  for(let j=0;j<4;j++)b.box(0x24272b,i*(3.664+j*.072),.003,0,.022,.01,4.456)
 }
 g.box(0xfff6db,0,2.005,-2.844,1.841,.068,.051)
 b.box(0xac9474,0,.018,-2.115,2.604,.033,.275)
 for(let k=-3;k<=3;k++){
  b.box(0x4f4b42,k*.182,2.692,-2.014,.102,.084,.048)
  for(let i of [-1,1])b.box(0x403e38,1.814*i+k*.051,2.81,-2.013,.019,.197,.112)
 }
 indicator=new Build().box(0xffba5c,0,2.692,-1.98,.109,.086,.027).mesh(car,glow,false)
 b.mesh(car,solid,false);g.mesh(car,glow,false)
 leaves=[];shutters=[]
 for(let i of [-1,1]){
  const gate=new Build()
  for(let k=0;k<14;k++)gate.box([0x877960,0x948567,0x9f957d,0x908268,0x8f8167,0x98876d,0x837458][Math.floor(k/2)],i*(.053+.091*k),1.193,-2.284,.092,2.38,.119)
  gate.box(0x484135,i*.015,1.193,-2.199,.021,2.374,.058)
  gate.box(0xb6a27c,i*.042,1.193,-2.208,.028,2.383,.035)
  leaves.push(gate.mesh(car,solid,false))
  const door=new Build()
  for(let j=0;j<8;j++)door.box(j%2?0x635b4e:0x817156,3.946*i,1.252,-1.876+j*.363,.057,2.494,.358)
  door.box(brass,3.946*i,1.252,.875,.099,2.496,.083)
  shutters.push(door.mesh(car,solid,false))
 }
}
export function positionLift(){
 if(!car)return
 const {y,door,side,exit}=elevator
 car.position.y=y
 indicator.position.x=.182*(Math.round((-y-drop)/drop*6)-3)
 for(let i=0;i<2;i++){
  leaves[i].position.x=(i?1:-1)*1.226*door
  shutters[i].position.z=-3.14*(i?exit:1-side)
 }
}

function backdrop(x,key){
 let b=new Build(),l=new Build()
 const server=key==='server',records=key==='records',print=key==='print'
 if(key==='trading'){
  facade(x,5)
  return
 }
 if(server||records||print){
  b.box(server?0x263940:records?0x71604b:0xb7b9aa,x,1.87,-4.202,span,3.78,.24)
  for(let i=0;i<8;i++){
   let u=x+(i-3.5)*.994
   if(records){
    for(let j=0;j<5;j++){
     const v=.17+.492*j
     b.box(0x503627,u,v,-3.777,.995,.057,.529)
     for(let k=0;k<7;k++){
      let c=choose([0x5e8079,0xb29368,0x445565,0x7a3d2f,0x9b9169])
      b.box(c,u-.402+k*.134,v+.231,-3.751,.122,.391,.346)
      b.box(0xbfbca3,u-.402+k*.134,v+.321,-3.568,.088,.098,.014)
     }
    }
    b.box(0x363735,u-.474,1.35,-3.805,.054,2.716,.514)
   }else if(server){
    b.box(0x172325,u,1.214,-3.784,.923,2.416,.569)
    for(let j=0;j<14;j++){
     b.box(j%3?0x36454c:0x2b353c,u,.185+j*.154,-3.469,.822,.127,.058)
     for(let k=0;k<4;k++)l.box(rand()<.22?0xffc754:0x68c6a6,u-.339+k*.058,.191+j*.154,-3.43,.031,.029,.021)
    }
    for(let k=0;k<3;k++)b.box(0x527276,u-.264+k*.218,2.868,-3.862,.081,.867,.087)
   }else{
    b.box(0x2f4141,u,1.476,-4.018,.987,2.939,.133)
    for(let j=0;j<4;j++)for(let k=0;k<2;k++){
     const v=.41+.602*j,w=u-.24+k*.479
     b.box(0xc8c6b5,w,v,-3.939,.464,.593,.067)
     b.box(sill,w+.161,v-.033,-3.894,.027,.141,.033)
     b.box(0x536468,w-.067,v+.186,-3.892,.139,.052,.027)
    }
   }
  }
  b.box(sill,x,2.661,-3.366,span,.079,.154)
  l.box(server?0x9adeff:0xe5e2cb,x,2.597,-3.311,span-.22,.054,.063)
  b.mesh(world,solid,false);l.mesh(world,glow,false)
 }else{
  facade(x,key==='reception'?0:key==='dining'?2:1)
  if(key==='garden'){
   b.box(sill,x,.225,-3.368,span,.443,.771)
   for(let k=0;k<13;k++)plant(b,x-3.723+k*.615,.279,-3.421,rand(1.011,2.421),0x736854)
   b.mesh(world,solid,false)
  }else if(key==='reception'){
   pier(b,x,-3.793,4.415)
   b.box(0x30363a,x,1.478,-3.64,3.411,1.523,.103)
   for(let k=-1;k<=1;k++){
    let u=x+k*1.047
    b.cyl(0xdee0d4,u,1.541,-3.563,.034,.035)
    b.add(new T.CylinderGeometry(.357,.357,.069,24),0xd7d4be,u,1.541,-3.544,1,1,1,rotation(1.571,0,0))
    for(let j=0;j<12;j++)b.box(sill,u+.297*Math.sin(j*.524),1.541+.297*Math.cos(j*.524),-3.502,.019,.043,.024,0,0,-j*.524)
    for(let a of [k*1.157-.483,2.589])b.bar(0x2e3534,V(u,1.541,-3.483),V(u+Math.sin(a)*(a===2.589?.275:.179),1.541+Math.cos(a)*(a===2.589?.275:.179),-3.483),.026)
   }
   b.mesh(world,solid,false)
  }
 }
}
// The upright camera can see above the window transoms and past the
// foreground edge of the usual play area. Extend the same building.
function surround(x,key,base){
 const stair=key==='stairs',lift=key==='lift'
 let trim=new Build(),light=new Build()
 const parent=lift?car:world
 if(lift)x=0
 const top=lift?2.993:3.591,back=lift?-2.164:-4.102
 trim.box(0x28363f,x,top+1.711,back-.054,span,3.46,.269)
 for(let j=0;j<7;j++)trim.box(j%2?0x434e53:0x53636b,x,top+.123+j*.378,back+.113,span,.319,.069)
 trim.box(0x1c262b,x,top,back+.096,span,.119,.271)
 for(let i=-2;i<=2;i++){
  trim.box(0x202930,x+1.612*i,top+.373,back+.184,.074,.835,.14)
  light.box(lift?0xf1c98e:0xe1e8db,x+1.612*i,top+.13,back+.197,1.402,.033,.061)
 }
 trim.mesh(parent,solid,false);light.mesh(parent,glow,false)
 let border=new Build()
 if(stair){
  border.box(0x323b40,x,-drop-3.11,1.706,span,4.073,1.163)
  border.box(0x384249,x,-drop-.29,5.97,span,.601,7.34)
 }else{
  const fin=base||0x374747
  const start=lift?4.399:4.712
  for(let j=0;j<9;j++)for(let k=0;k<10;k++){
   const tint=new T.Color(fin).multiplyScalar(.944+.055*Math.sin(j+4.77*k))
   border.box(tint,x+(k-4.5)*.81,-.058,start+j*.778+.389,.809,.097,.777)
  }
  border.box(0x272c2d,x,-.109,7.25,span,.119,6.54)
  for(let i=0;i<3;i++)border.box(i===0?0x242d32:fin,x,-.008,start+.068*i,span,.012,.041)
 }
 border.mesh(parent,rug,false)
}
export function architecture(){
 seed(267)
 skyline()
 const floorColors={records:0x746f63,server:0x515c60,design:0x7d7f7b,trading:0x46505a,print:0x878779,garden:0x757667,reception:0x888a84,dining:0x6c574d}
 for(let j=-1;j<=route.length;j++){
  const key=route[j]||(j<0?'floor':'directors'),x=j*span
  const start=world.children.length
  if(key==='lift'){cabin(x);surround(x,key,0x605f62);continue}
  if(key==='stairs')staircase(x,j>5)
  else{
   const kind=['floor','board','coffee','design','directors'].indexOf(key)
   if(kind>=0)facade(x,kind)
   else backdrop(x,key)
   flooring(x,kind>=0?kind:key==='trading'?1:key==='dining'?4:2,floorColors[key])
  }
  surround(x,key,floorColors[key]||({floor:0x686b69,board:0x50524e,coffee:0x97917f,design:0x7d7f7b,directors:0x4c4d4a})[key])
  for(const m of world.children.slice(start))m.position.y+=level(j)
 }
 positionLift()
}

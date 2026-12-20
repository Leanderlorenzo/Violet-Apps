import {T,Build,rotation,V} from './scene.js'
const ink=0x182733,drab=0x798986,bone=0xe9e5d6,gold=0xd4a154
export function emblem(b,make,x,y,z,r,back=false){
 const d=back?-1:1
 if(make==='apple'){
  for(let i of [-1,1]){
   let cx=x+i*r*.157*d
   b.oval(ink,cx,y-.009*r,z,.586*r,.746*r,.131*r)
  }
  b.oval(ink,x+r*.113*d,y+.475*r,z,.183*r,.31*r,.102*r,0,0,-d*.78)
  b.oval(0xbfc4c7,x+r*.469*d,y+.107*r,z+d*.04*r,r*.357,r*.352,r*.141)
 }else if(make==='hp'){
  b.add(new T.CylinderGeometry(.5,.5,.09,20),0x166d99,x,y,z,r,r,r,rotation(1.571,0,0))
  for(let i=0;i<4;i++)b.box(0xe8f1fa,x+(i-1.5)*r*.173,y+(i===0?.112:i===3?-.112:0)*r,z+d*.054*r,r*.092,r*(i===0||i===3?.639:.51),r*.027,0,0,-.36)
 }else{
  for(let i of [-1,1])for(let j of [-1,1])b.box(0xc0ecff,x+i*.245*r,y+j*.245*r,z,.445*r,.445*r,.008)
 }
}
// Hand-assembled displays and raised bezels. Keep every moving part
// in the same local frame as its physical display or laptop.
export function workstation(make,variation,laptop){
 const b=new Build(),silver=0xbfc4c7,apple=make==='apple',hp=make==='hp'
 if(laptop){
  const casing=silver
  b.box(casing,0,0,0,.569,.376,.041)
  b.box(0x14171c,0,.013,.022,.559,.342,.015)
  b.oval(0x466372,0,.177,.032,.013,.011,.009)
  b.box(silver,0,-.167,.025,.567,.056,.016)
  emblem(b,make,0,-.166,.037,.042)
  emblem(b,make,0,.017,-.027,.133,true)
  b.split=[b.p.length/3]
  b.box(casing,0,-.185,.138,.565,.028,.309)
  for(let j=0;j<4;j++)for(let i=0;i<12;i++)b.box(ink,-.241+i*.044,-.165,.043+j*.036,.04,.012,.031)
  b.box(drab,0,-.169,.234,.167,.008,.078)
  b.split.push(b.p.length/3)
 }else{
  // Stepped rear shell and a bevelled cream surround. Each section
  // shrinks towards the tube neck. Four clipped corners on every ring.
  const shell=apple?0xd6d0ad:hp?0xb1ad9e:0xc5bd9d
  const g=new T.BufferGeometry(),verts=[],ix=[]
  const ring=(z,w,h,r)=>{
   const start=verts.length/3
   for(const [x,y] of [[w-r,h],[-w+r,h],[-w,h-r],[-w,-h+r],[-w+r,-h],[w-r,-h],[w,-h+r],[w,h-r]]){
    verts.push(x,y,z)
   }
   if(start)for(let j=0;j<8;j++){
    const a=start+j,c=start+(j+1)%8
    ix.push(a-8,c-8,a,c-8,c,a)
   }
  }
  ring(-.185,.17,.131,.02);ring(-.161,.191,.151,.021)
  ring(.016,.244,.191,.024);ring(.029,.257,.199,.023)
  ring(.146,.257,.199,.023);ring(.177,.236,.181,.016)
  for(let i=1;i<7;i++)ix.push(0,i+1,i,40,40+i,41+i)
  g.setAttribute('position',new T.Float32BufferAttribute(verts,3))
  g.setIndex(ix);g.computeVertexNormals()
  b.add(g,shell,0,0,0)
  b.box(0x777669,0,.016,.179,.432,.307,.008)
  b.box(0x323336,0,.016,.185,.416,.292,.008)
  for(let k=0;k<9;k++){
   const z=-.115+.017*k
   b.box(0x66625b,0,.163+.00385*k,z,.283,.006,.006,0,-.219)
   for(const i of [-1,1])b.box(0x777469,i*(.206+.00495*k),.055,z,.007,.125,.007,i*.291)
  }
  for(let j=0;j<4;j++)b.box(0x858679,.069+j*.022,-.155,.183,.013,.01,.009)
  b.box(0x7c796e,.186,-.154,.179,.048,.024,.012)
  b.box(0xa8c493,.173,-.154,.187,.009,.009,.008)
  b.box(0xa7a68e,0,.023,-.188,.278,.162,.014)
  for(let j=0;j<7;j++)b.box(0x64625b,-.078,-.035+.019*j,-.198,.087,.007,.008)
  emblem(b,make,.05,.027,-.204,.065,true)
  emblem(b,make,-.178,-.154,.185,.032)
  b.split=[b.p.length/3]
 }
 // Office screens share content. Desk tubes have curved 4:3 glass.
 const first=b.p.length
 b.box(variation===1?0xe5e2d9:variation===3?0x324961:0xe2e0d2,0,.016,.032,.519,.292,.008)
 if(variation===3){
  for(let i=0;i<12;i++)b.box(new T.Color(0x4b6176).multiplyScalar(.59+i*.092),-.235+.0425*i,.015,.038,.043,.282,.005)
  emblem(b,'windows',.045,.033,.046,.15)
  for(let i=0;i<4;i++)b.box(bone,-.228,.115-.051*i,.043,.027,.023,.009)
  b.box(ink,0,-.116,.045,.514,.023,.007)
 }else if(variation===1){
  b.box(0x415b56,0,.138,.04,.513,.041,.006)
  for(let r=0;r<7;r++){
   b.box(0x8aa498,0,.091-r*.032,.041,.503,.005,.008)
   for(let c=0;c<5;c++){
    const width=.024+((r+c*3)%5)*.01
    b.box(r===6?0x27725b:c===3&&r%3===1?0xab382f:0x52605c,-.194+.097*c-width*.24,.106-.032*r,.042,width,.012,.009)
   }
  }
 }else{
  b.box(0x747576,0,.148,.038,.518,.022,.004)
  for(let i=0;i<4;i++)b.box(i===2?0x373f48:0x91938e,-.213,.099-.059*i,.04,.052,.044,.006)
  b.box(0x44474b,-.06,.003,.04,.201,.213,.008)
  for(let row=0;row<8;row++){
   const y=.085-.021*row
   b.box(0x8d8d89,.143,y,.04,.158-.023*(row%3),.008,.005)
  }
  b.box(0xb7ad91,.139,-.097,.04,.149,.046,.007)
 }
 if(!laptop)for(let i=first;i<b.p.length;i+=3){
  // Brighter glass faces are confined to each tube, including
  // separated fragments. Keep the grille and plastic subdued.
  for(let c=0;c<3;c++)b.c[i+c]*=1.48
  const x=b.p[i]*=.769
  const y=b.p[i+1]=.015+(b.p[i+1]-.016)*.936
  b.p[i+2]+=.172-.207*x*x-.335*y*y
 }
 return b
}
// Thirteen separately folded ribs give the fabric an actual edge, with
// the canton following the same curvature as the stripes.
export function flag(height=2.18){
 const b=new Build(),scale=height/2.18,width=.986*scale,h=.568*scale
 const origin=-height*.5,top=height*.5
 b.cyl(0x443b31,0,origin+.042*scale,0,.323*scale,.084*scale,.323*scale,.87,16)
 b.cyl(gold,0,origin+.1*scale,0,.186*scale,.067*scale,.186*scale,.67)
 b.cyl(gold,0,0,0,.029*scale,height)
 b.oval(gold,0,top+.021*scale,0,.09*scale,.119*scale,.091*scale)
 const at=(u,v)=>V(width*u,top-h*(v+.119+.199*u+.068*Math.sin(u*5.5)),scale*(.091*Math.sin(u*8)+.027*u*v))
 for(let r=0;r<13;r++)for(let j=0;j<20;j++){
  const a=at(j/20,(r+.5)/13),z=at((j+1)/20,(r+.5)/13)
  const p=a.clone().lerp(z,.5),dir=z.clone().sub(a)
  b.box(j<8&&r<7?0x1a3357:r%2?0xf7efdc:0xb22e34,p.x,p.y,p.z,dir.length()+.003*scale,h/12.49,.011*scale,-Math.atan2(dir.z,dir.x),0,Math.atan2(dir.y,Math.hypot(dir.x,dir.z)))
 }
 for(let j=0;j<9;j++)for(let i=0;i<(j%2?5:6);i++){
  const p=at(.042+(i+.5*(j%2))*.063,.033+j*.059)
  b.box(bone,p.x,p.y,p.z+.008*scale,.016*scale,.016*scale,.006*scale,0,0,.785)
 }
 return b
}

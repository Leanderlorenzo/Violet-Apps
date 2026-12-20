import {emblem,workstation,flag} from './details.js'
import {level,route,drop,steps,run,endX} from './route.js'
import {T,Build,world,clamp,rand,seed,V,rotation,rug,solid} from './scene.js'
import {architecture,plant,span,detachableFixtures} from './architecture.js'
export {span}
import {anchor,part,addSurface,anchors} from './physics.js'
let elevation=0
const paper=0xe7e7d3,frame=0x777b7a,teal=0x354351,side=0x31414c,steel=0x30383b,black=0x151518,board=0xa39c88,cream=0xbdb9a1

const piece=(a,b,x,y,z,w,h,d,mass=2,ry=0,rx=0,rz=0,tag='')=>{
 let node=b.mesh()
 node.position.set(x,y+elevation,z);node.quaternion.copy(rotation(rx,ry,rz))
 if(a)part(a,node,w,h,d,mass,tag)
 return node
}
const cube=(a,col,x,y,z,w,h,d,mass,ry=0,rx=0,rz=0,tag)=>piece(a,new Build().box(col,0,0,0,w,h,d),x,y,z,w,h,d,mass,ry,rx,rz,tag)
function note(a,x,y,z,wide,sgn,index){
 let w=index%5?.137:.205,h=index%5?.135:.282
 let b=new Build()
 const shade=[0xb8b9ab,0xc5b075,0x8f9580,0xc29b6c,0xd4dac8][index%5]
 b.box(shade,0,0,0,w,h,.007)
 if(index%5===0||index%5===4){
  b.box(steel,-w*.12,h*.233,.005,w*.55,h*.27,.004)
  for(let j=0;j<5;j++)b.box(steel,0,h*(.05-j*.105),.005,w*(j===4?.47:.854),.01,.003)
 }
 piece(a,b,x,y,z,w,h,.009,.04,wide?0:sgn*1.571,0,rand(-.21,.21),'paper')
}
function panel(x,z,d,notes=0,sgn=-1,wide=false,yaw=0,low=false){
 let h=low?1.22:1.818
 let w=wide?d:.093, b=wide?.093:d
 let a=anchor('panel',x,z,w,b,low?1.1:1.64)
 let m=new Build().box(wide?teal:side,0,0,0,w,h-.077,b)
 m.box(0x596063,0,h*.247,0,w+.004,h*.474,b+.004)
 m.box(0x252d32,0,-.016,0,w+.023,.039,b+.023)
 for(let i of [-1,1]){
  m.box(frame,i*(wide?d*.5:0),0,i*(wide?0:d*.5),wide?.077:.108,h+.018,wide?.101:.068)
  m.box(frame,0,i*(h-.061)*.5,0,w+.009,.063,b+.01)
 }
 piece(a,m,x,h*.5,z,w,h,b,11,yaw,0,0,'joint')
 // The fabric panels unzip from the two rails. Only the fully assembled
 // collider is enabled before the first structural break.
 for(let j=0;j<4;j++){
  const ds=d-.077,dh=h-.101
  let u=(j%2?1:-1)*ds*.25
  const wx=wide?ds*.5:.088,wz=wide?.088:ds*.5
  const pieceColor=j>=2?0x626562:wide?teal:side
  const section=new Build().box(pieceColor,0,0,0,wx,dh*.5,wz)
  for(let edge of [-1,1])section.box(0x807660,0,edge*dh*.246,0,wx*.946,.016,wz*.946)
  piece(a,section,x+(wide?u:0),h*.5+(j>1?1:-1)*dh*.25,z+(wide?0:u),wx,dh*.5,wz,1.73,yaw,0,0,'fabric')
 }
 for(let i of [-1,1]){
  cube(a,frame,x+(wide?d*.5*i:0),h*.5,z+(wide?0:d*.5*i),.075,h,.07,1.27,0,0,0,'rail')
  cube(a,frame,x,h*.5+i*(h-.061)*.5,z,w,.048,b,.84,0,0,0,'rail')
 }
 for(let j=0;j<notes;j++){
  let t=notes<3?(wide?-.46+.247*j:.518+.251*j):rand(-d*.436,d*.448)
  let y=notes<3?(wide?1.341-j*.051:1.628-j*.059):rand(.91,1.65)
  note(a,wide?x+t:x+sgn*.069,y,wide?z+.059:z+t,wide,sgn,notes<3?(wide?1:0):j)
 }
 return a
}
function drawers(x,z,tall=false){
 let h=tall?1.66:.69
 let b=new Build().box(tall?0x504f46:0x262625,0,0,0,.556,h,.59)
 for(let j=0;j<(tall?5:2);j++){
  let y=h*.5-.164-j*.318
  b.box(tall?0x76705f:0x292929,0,y,.299,.524,.307,.022)
  b.box(black,0,y+.063,.314,.171,.029,.023)
  if(tall)b.box(cream,0,y,.317,.129,.05,.012)
 }
 let a=anchor('cabinet',x,z,.549,.592,tall?2.32:1.5)
 const yaw=tall?.138:.1
 piece(a,b,x,h*.5,z,.55,h,.596,19,yaw,0,0,'joint')
 for(let k=0;k<(tall?5:2);k++){
  const tray=new Build().box(0x646359,0,-.123,0,.462,.029,.499)
  tray.box(tall?0x76705f:0x292929,0,0,.266,.514,.289,.034).box(black,0,.052,.292,.184,.037,.023)
  for(let j=0;j<5;j++)tray.box([0xc88e41,0xb2a684,0x597c7c][j%3],0,-.017,-.172+j*.089,.361,.213,.082)
  piece(a,tray,x,h-.163-.318*k,z,.508,.274,.551,2.26,yaw,0,0,'section')
 }
 for(let i of [-1,1])cube(a,steel,x+.265*i,h*.5,z,.026,h,.568,2.1,yaw,0,0,'section')
 cube(a,steel,x,h-.007,z,.54,.031,.56,1.1,yaw,0,0,'section')
 return a
}
function lamp(a,x,y,z){
 const b=new Build().cyl(0x957447,0,-.172,0,.214,.054,.202,.72,16)
 b.cyl(0xc1a35f,0,-.039,0,.03,.277).cyl(0xa38b4b,0,.064,0,.108,.03)
 for(let i of [-1,1])b.bar(0xb58b41,V(0,.047,0),V(i*.166,.156,0),.018,.018,true)
 b.oval(0x1a6551,0,.158,0,.363,.186,.188).box(0xf8d68f,0,.112,.046,.298,.071,.136)
 b.box(0xede2a1,.109,.022,.049,.009,.155,.009)
 piece(a,b,x,y+.201,z,.309,.408,.173,1.07,.264,0,0,'lamp')
}
function addingMachine(a,x,y,z){
 const b=new Build().box(0xddd6b6,0,0,0,.246,.053,.28)
 b.box(steel,0,.043,-.079,.226,.111,.108)
 b.box(0x82c5a7,0,.047,-.021,.187,.035,.013)
 for(let i=0;i<5;i++)for(let k=0;k<4;k++)b.box(i===4?0xb94125:k===3?0x67828c:0x383c43,-.086+.042*i,.031,.006+k*.038,.031,.018,.025)
 b.add(new T.CylinderGeometry(.044,.044,.151,10),paper,0,.127,-.095,1,1,1,rotation(0,0,1.571))
 for(let i=0;i<5;i++){
  let z=-.075-.009*i*i
  b.box(paper,0,.153+i*.036,z,.134,.059,.009,0,-.29*i)
  b.box(0x777563,0,.153+i*.036,z+.006,.092,.009,.008,0,-.29*i)
 }
 piece(a,b,x,y+.032,z,.246,.133,.28,.63,-.24,0,0,'calculator')
}
function banner(x,y,z,h=2.177){
 const a=anchor('flag',x,z,.302,.291,.61)
 piece(a,flag(h),x,y+h*.5,z,.218,h,.186,1.64,.38,0,0,'flag')
}
function pc(a,x,y,z){
 const b=new Build().box(0xbcb6a2,0,0,0,.223,.482,.389)
 b.box(0xcac4a8,0,0,.201,.211,.466,.017)
 b.box(0x162327,0,.172,.216,.188,.046,.018)
 b.box(0x69ccbb,.063,.116,.216,.026,.016,.012)
 for(let i=0;i<6;i++)b.box(0x706e66,0,-.17+.022*i,.215,.162,.012,.012)
 emblem(b,'hp',0,.039,.216,.119)
 piece(a,b,x,y+.248,z,.226,.478,.392,3.1,.161,0,0,'tower')
}
// Store the actual submeshes of a closed assembly. A single collider
// supports the intact prop. Its components inherit the held transform.
function separable(anchor,mesh,source){
 if(!source.split)return
 const base=anchor.parts.at(-1)
 const [first,last=source.p.length/3]=source.split
 base.breakaway=[]
 for(let segment=0;segment<2;segment++){
  const g=new Build(),indices=new Map()
  for(let id of source.i){
   if(+(id>=first&&id<last)!==segment)continue
   if(!indices.has(id)){
    indices.set(id,g.p.length/3)
    for(let j=0;j<4;j++)g.panels.push(source.panels[id*4+j]||0)
    for(const attrib of ['p','n','c']){
     const v=source[attrib]
     g[attrib].push(v[3*id],v[3*id+1],v[3*id+2])
    }
   }
   g.i.push(indices.get(id))
  }
  let partMesh=g.mesh(),geo=partMesh.geometry
  geo.scale(mesh.scale.x,mesh.scale.y,mesh.scale.z)
  geo.computeBoundingBox()
  const center=geo.boundingBox.getCenter(V()),size=geo.boundingBox.getSize(V())
  geo.translate(-center.x,-center.y,-center.z)
  partMesh.position.copy(mesh.position)
  part(anchor,partMesh,size.x,Math.max(.022,size.y),Math.max(.022,size.z),base.mass*(segment?.321:.679),'fragment')
  base.breakaway.push({o:anchor.parts.at(-1),center})
 }
}

function monitor(a,x,y,z,angle=0,laptop=false,variation=0){
 const dept=Math.floor((x+4)/span/4),apple=dept===3||Math.abs(x-2.711)<.01||x<0&&variation!==1||laptop
 const brand=apple?'apple':variation===1||dept===1?'hp':'windows'
 const screenType=laptop&&dept===0?1:dept===1?(variation===2?3:1):variation===1?3:0
 const m=workstation(brand,screenType,laptop)
 const s=apple?0xbcb79d:0x9c9986
 if(!laptop){
  const stand=new Build().cyl(s,0,.014,0,.279,.071,.258,.763,12).box(s,0,-.035,0,.332,.035,.226)
  piece(a,stand,x,y+.052,z,.331,.104,.253,.59,angle,0,0,'stand')
 }
 const screen=piece(a,m,x,y+(laptop?.198:.296),z,laptop?.583:.519,laptop?.38:.398,laptop?.265:.416,laptop?1.38:2.83,angle,laptop?0:-.019,0,laptop?'laptop':'monitor')
 separable(a,screen,m)
}
function keys(a,x,y,z,yaw=0,lap=false){
 let b=new Build().box(0xa5a390,0,0,0,.481,.033,.179)
 for(let j=0;j<5;j++)for(let k=0;k<14;k++)b.box(k%7?0xe2ddc2:0xaaa799,-.21+.032*k,.022,.06-j*.03,.024,.012,.023)
 b.box(cream,-.024,.021,.065,.167,.013,.024)
 piece(a,b,x,y+.023,z,.47,.041,.163,.4,yaw,0,0,'keys')
}
function phone(a,x,y,z,yaw=0){
 let b=new Build().box(black,0,0,0,.253,.067,.231,0,.22)
 b.box(0x3b4233,.011,.039,-.044,.111,.016,.046,0,.22)
 b.split=[b.p.length/3]
 b.box(0x111111,-.102,.075,0,.062,.055,.268,0,.22)
 for(let j of [-1,1])b.box(0x181615,-.104,.059-j*.022,j*.107,.074,.079,.067)
 b.split.push(b.p.length/3)
 for(let j=0;j<4;j++)for(let k=0;k<3;k++)b.box(0x5c574c,.003+k*.034,.04-j*.005,.007+j*.022,.018,.013,.016)
 const set=piece(a,b,x,y+.058,z,.263,.12,.228,.61,yaw,0,0,'phone')
 separable(a,set,b)
}
function pot(a,x,y,z,flowers=false){
 let b=new Build()
 if(flowers)b.lathe(x<4?0xc3d8c8:x>90?0x36817e:0x395582,[[-.107,.079,.079],[-.076,.124,.124],[.034,.103,.103],[.119,.042,.042],[.271,.039,.039]])
 else b.cyl(0xa6a693,0,-.017,0,.145,.185,.145,1.25).cyl(cream,0,.064,0,.196,.046)
 b.cyl(0x392d19,0,flowers?.27:.084,0,flowers?.063:.169,.012)
 for(let j=0;j<8;j++){
  let a=j*2.4,x=Math.sin(a)*rand(.065,.192),z=Math.cos(a)*rand(.09,.188),v=flowers?.64:rand(.163,.462)
  b.bar(0x41461d,V(0,.08,0),V(x,v,z),.014,.013,true)
  b.oval(j%2?0x405b1d:0x293613,x*.76,v*.9,z*.76,.092,.163,.047,a,.81,1.11)
  if(flowers){
   v+=.099*Math.sin(j*3.7)
   b.bar(0x3e5329,V(0,.21,0),V(x,v,z),.016,.017,true)
   for(let k=0;k<5;k++){
    let t=k*1.256
    b.oval([0xbc2a36,0xf3beae,0xbc2239,0xe25438][j%4],x+.044*Math.cos(t),v+.024*Math.sin(t),z+.041*Math.sin(t),.076,.088,.062,t,.46)
   }
   b.oval(0xfad16e,x,v+.045,z,.054,.036,.054)
  }else if(rand()<.34)b.oval(0xb73714,x,v,z,.081,.086,.076)
 }
 if(flowers)for(const t of [-.03,.097,.245])b.cyl(0xc29551,0,t,0,t<0?.235:t<.15?.119:.088,.018)
 piece(a,b,x,y+.11,z,.201,.237,.207,.78,0,0,0,flowers?'vase':'pot')
}
function pad(a,x,y,z){
 const b=new Build().box(0x122630,0,0,0,.354,.012,.291).oval(black,.036,.032,.012,.092,.067,.139)
 piece(a,b,x,y+.006,z,.31,.024,.28,.22,.062,0,0,'mouse')
}
function documents(a,x,y,z,n=4){
 for(let j=0;j<n;j++){
  let b=new Build().box(paper,0,0,0,.214,.006,.281)
  for(let k=0;k<8;k++)b.box(k?0x777565:0x934638,0,.004,k*.028-.105,k===7?.11:.159,k?.001:.003,k?.007:.019)
  piece(a,b,x+rand(-.032,.032),y+.004+.006*j,z,.21,.007,.28,.028,rand(-.38,.38),0,0,'paper')
 }
}
function chair(x,z,ry=0,brown=false){
 const style=x>93?3:x>60?2:x>27?1:0
 let a=anchor('chair',x,z,.535,.524,.4)
 let b=new Build(),c=brown?0x634537:[0x24282a,0x343d39,0x1e2a39,0x543f35][style]
 b.box(c,0,-.017,0,.497,.104,.469)
 for(let i of [-1,1])b.box(0x252a2a,i*.218,.263,-.226,.043,.595,.057,0,-.145)
 if(style===3||x>5&&x<11){
  b.box(c,0,.353,-.243,.526,.692,.128,0,-.147)
  for(let j=0;j<4;j++)b.box(style===3?0x725142:0x583f32,0,.112+j*.155,-.217-.026*j,.487,.134,.143,0,-.125)
  for(let i of [-1,1])b.box(c,i*.25,.186,.014,.081,.072,.393)
 }else if(style===1){
  b.box(c,0,.327,-.243,.471,.336,.091,0,-.106)
  b.box(0x525954,0,.047,-.226,.074,.227,.058)
 }else for(let j=0;j<14;j++)b.box(j%2?c:0x394043,0,.035+j*.038,-.191-j*.006,.432,.035,.047)
 b.box(black,0,.158,-.247,.062,.395,.061,0,-.145)
 b.cyl(steel,0,-.234,0,.067,.377)
 for(let j=0;j<5;j++){
  let d=j*1.25664,rx=Math.sin(d)*.31,rz=Math.cos(d)*.31
  b.bar(0x545750,V(0,-.344,0),V(rx,-.402,rz),.048,.054).oval(black,rx,-.431,rz,.079,.086,.077)
 }
 for(let i of [-1,1])b.box(steel,i*.257,.071,0,.03,.184,.045).box(steel,i*.257,.163,0,.046,.032,.32)
 piece(a,b,x,.478,z,.538,.803,.48,3.7,ry,0,0,'joint')
 const base=new Build().cyl(steel,0,.085,0,.067,.338)
 for(let i=0;i<5;i++){
  const u=.302*Math.cos(i*1.25664),v=.302*Math.sin(i*1.25664)
  base.bar(frame,V(0,0,0),V(u,-.045,v),.049,.058).oval(black,u,-.072,v,.081,.09,.078)
 }
 piece(a,base,x,.124,z,.46,.205,.46,1.62,ry,0,0,'section')
 cube(a,c,x,.46,z,.483,.113,.475,1.291,ry,0,0,'section')
 const rest=new Build()
 for(let i=-1;i<2;i+=2)rest.box(steel,.211*i,0,0,.031,.574,.047)
 for(let i=0;i<9;i++)rest.box(i%2?c:0x394043,0,.241-i*.057,0,.424,.054,.036)
 piece(a,rest,x-Math.sin(ry)*.25,.809,z-Math.cos(ry)*.25,.454,.545,.05,.93,ry,-.131,0,'section')
 return a
}
function desk(x,z,w,d,back=false,color=board){
 let a=anchor('desk',x,z,w,d,1.11)
 cube(a,color,x,.745,z,w,.061,d,10,0,0,0,'joint')
 // Split the top into separate thick boards with notched core edges.
 const count=Math.max(3,Math.round(w/.529)),width=w/count
 for(let j=0;j<count;j++){
  const board=new Build().box(color,0,.022,0,width-.003,.016,d)
  board.box(0x88603f,0,-.009,0,width-.014,.046,d-.009)
  for(let side of [-1,1]){
   const outer=j===0&&side===-1||j===count-1&&side===1
   if(!outer){
    for(let k=0;k<8;k++){
     let len=.024+.031*Math.sin(k*2.445+j)**2
     board.box(k%2?0xc39461:0x956943,side*(width*.5+.15*len),-.008,((k+.5)/8-.5)*d,len,.035,d*.103)
    }
   }else board.box(color,side*(width*.5-.004),-.01,0,.01,.042,d)
  }
  piece(a,board,x+width*(j+.5-count*.5),.745,z,width-.004,.061,d,10/count,0,0,0,'splinter')
 }
 if(back)cube(a,0x292926,x,.347,z+.166,w-.093,.665,.048,4)
 for(let u of [-1,1])for(let v of [-1,1]){
  let xx=x+u*(w*.5-.087),zz=z+v*(d*.5-.088)
  cube(a,steel,xx,.357,zz,.04,.71,.042,1.23)
 }
 return a
}
function mug(a,x,y,z){
 let glaze=[0xb94927,0xece7d6,0x30778a,0xf4dfbb,0xf2e1ce][Math.abs(Math.round(x*11))%5]
 let b=new Build().lathe(glaze,[[-.071,.046,.046],[-.064,.058,.058],[.058,.064,.064],[.073,.066,.066],[.074,.055,.055],[.055,.054,.054]],14)
 b.cyl(0x3e2110,0,.061,0,.114,.006).oval(0xac7f45,-.025,.065,.014,.045,.004,.017)
 b.box(glaze,.095,0,0,.018,.083,.024)
 for(let i of [-1,1])b.box(glaze,.076,.039*i,0,.051,.019,.023)
 b.cyl(0xdad2b0,0,.037,0,.13,.011,.13,1,14)
 const cup=piece(a,b,x,y+.083,z,.215,.166,.155,.26,.26,0,0,'mug')
 cup.scale.setScalar(1.17)
}

// Solid triangular prisms make up each breakable interior pane. Each prism
// receives a convex collider when the load-bearing glass fails.
const pane=new T.MeshPhongMaterial({color:0x9ee9ef,transparent:true,opacity:.22,depthWrite:false,specular:0x80bacc,shininess:44})
const shardMat=new T.MeshPhongMaterial({color:0xc8ffff,transparent:true,opacity:.69,depthWrite:false})
function glass(x,z,d=1.5,h=2.16){
 const a=anchor('glass',x,z,.053,d,1.185)
 let mesh=new T.Mesh(new T.BoxGeometry(.04,h,d),pane)
 mesh.position.set(x,h/2+elevation,z);world.add(mesh);a.pane=mesh
 const rim=new Build()
 for(let sign of [-1,1]){
  rim.box(0x23393e,0,0,sign*(d*.5-.006),.062,h,.043)
  rim.box(0x354146,0,sign*(h*.5-.016),0,.072,.043,d)
 }
 rim.box(0xabc5c0,.042,.013,d*.341,.042,.42,.049)
 for(let j=0;j<2;j++)rim.box(0x92b0ac,.023,.248+j*.047,0,.009,.022,d)
 piece(a,rim,x,h/2,z,.048,h,d,4.2,0,0,0,'glazing')
 let pts=[],rows=4,cols=3
 for(let j=0;j<=rows;j++){
  pts[j]=[]
  for(let i=0;i<=cols;i++)pts[j].push(V(x,(j+(j&&j<rows?rand(-.33,.33):0))*h/rows,z-d*.5+(i+(i&&i<cols?rand(-.29,.29):0))*d/cols))
 }
 for(let j=0;j<rows;j++)for(let i=0;i<cols;i++){
  let p=pts[j][i],q=pts[j+1][i],r=pts[j+1][i+1],s=pts[j][i+1]
  for(let tri of (rand()>.5?[[p,q,r],[r,s,p]]:[[q,r,s],[s,p,q]])){
   let mid=V().add(tri[0]).add(tri[1]).add(tri[2]).multiplyScalar(1/3),positions=[]
   for(let t of [-1,1])for(let v of tri)positions.push(.012*t,.976*(v.y-mid.y),.976*(v.z-mid.z))
   let g=new T.BufferGeometry()
   g.setAttribute('position',new T.Float32BufferAttribute(positions,3))
   g.setIndex([0,2,1,3,4,5,0,1,4,0,4,3,1,2,5,1,5,4,2,0,3,2,3,5])
   g.computeVertexNormals()
   let m=new T.Mesh(g,shardMat)
   world.add(m)
   m.position.copy(mid);m.position.y+=elevation;m.visible=false
   part(a,m,.024,.152,.149,.26,'shard')
  }
 }
}
function ficus(x,z,h){
 let b=new Build()
 plant(b,0,-.16,0,h,0xbfb7a2)
 let a=anchor('pot',x,z,.428,.449,.66)
 piece(a,b,x,.158,z,.39,.34,.398,3.24,0,0,0,'joint')
 for(let k=0;k<4;k++){
  let u=k%2?1:-1,v=k<2?1:-1
  const clump=new Build().box(0x969380,0,-.061,0,.173,.217,.177).box(0x543927,0,.042,0,.154,.048,.172)
  for(let i=0;i<3;i++){
   let stem=V(rand(-.203,.207),h*rand(.355,.751),rand(-.138,.187))
   clump.bar(0x364320,V(0,.049,0),stem,.017)
   clump.oval(i%2?0x305539:0x668e42,stem.x,stem.y,stem.z,.141,.353,.057,i*2.23,i*.736)
  }
  piece(a,clump,x+u*.103,.191,z+v*.103,.171,.273,.173,.88,0,0,0,'section')
 }
}
function station(x,z,angle=0){
 let a=desk(x,z,1.739,.791,false,x>26?0x8b806f:board)
 if(x===2.851){
  monitor(a,x-.14,.777,z-.011,2.442)
  pc(a,x+.613,.78,z-.135)
 }else if(x===-.29){
  monitor(a,x-.338,.777,z-.134,.211,true)
  phone(a,x+.331,.777,z-.051,-.398)
  pot(a,x+.657,.777,z-.158,true)
 }else{
  monitor(a,x-.304,.777,z-.168,.223,false,x<-2?2:1)
  monitor(a,x+.376,.777,z-.126,-.295,false,x<-2?0:2)
 }
 if(x!==-.29)keys(a,x-.079,.78,z+.204)
 if(x<26)pad(a,x+.445,.778,z+.192)
 mug(a,x+.734,.778,z+.174)
 documents(a,x-.646,.778,z+.152,3)
 if(x>26)addingMachine(a,x+.367,.784,z+.179)
 if(x===-1.683)pot(a,-2.42,.778,-1.153)
 chair(x+(x===2.851?.969:x===-1.683?.356:.017),z+(x===2.851?.231:.815),x===2.851?-1.365:3.004+angle)
}
function copier(x,z){
 const a=anchor('copier',x,z,.814,.748,1.226)
 let b=new Build().box(0xb8bdb4,0,0,0,.772,.959,.678)
 for(let i of [-1,1])for(let j of [-1,1])b.oval(black,.308*i,-.501,.242*j,.103,.108,.087)
 for(let k=0;k<3;k++)b.box(0x858b87,0,-.347+k*.186,.34,.729,.166,.022).box(steel,0,-.311+k*.186,.355,.304,.04,.014)
 b.box(0x252d33,0,.264,.297,.624,.24,.112).box(0x111b20,.216,.436,.364,.244,.145,.026,0,-.481)
 b.box(0x79c6d0,.216,.443,.381,.185,.09,.024,0,-.481)
 piece(a,b,x,.566,z,.763,1,.678,12,0,0,0,'joint')
 for(let j=0;j<3;j++){
  const drawer=new Build().box(0xc6cbc4,0,0,0,.716,.161,.617).box(steel,0,.016,.313,.31,.04,.021)
  piece(a,drawer,x,.199+.182*j,z,.718,.164,.626,1.86,0,0,0,'section')
 }
 cube(a,0x40464a,x,.844,z,.73,.337,.628,5.2,0,0,0,'section')
 cube(a,0x697579,x+.204,.944,z+.365,.251,.142,.055,.63,0,-.42,0,'section')
 cube(a,0x353d42,x,1.085,z,.82,.093,.72,2.26)
 cube(a,0xd6d8cc,x,1.199,z,.692,.14,.53,1.91,0,0,.044,'lid')
 documents(a,x-.042,1.28,z+.03,6)
}
function couch(x,z,w,color){
 let a=anchor('sofa',x,z,w,.862,1.91)
 let b=new Build().box(color,0,-.169,0,w,.257,.783).box(color,0,.172,-.346,w,.602,.19,0,-.083)
 for(let i of [-1,1]){
  b.box(color,i*(w*.5-.094),.027,0,.193,.569,.811)
  for(let v of [-1,1])b.box(steel,i*(w*.5-.151),-.341,v*.315,.062,.199,.053)
 }
 piece(a,b,x,.445,z,w,.774,.777,19)
 let n=Math.ceil(w/1.21),d=(w-.424)/n
 for(let j=0;j<n;j++){
  cube(a,color,x+(j-(n-1)*.5)*d,.465,z+.071,d-.015,.157,.636,1.45,0,0,0,'cushion')
  cube(a,color,x+(j-(n-1)*.5)*d,.735,z-.211,d-.014,.434,.157,1.95,0,-.21,0,'cushion')
 }
}
function meeting(x){
 let a=desk(x-.41,-2.29,4.12,1.285,false,0x928784)
 for(const side of [-1,1]){
  let base=new Build().box(0x393837,0,0,0,.136,.71,1.022)
  base.box(0x262624,0,-.311,0,.633,.085,1.079)
  piece(a,base,x-.41+side*1.469,.358,-2.29,.179,.71,1.055,6)
 }
 for(let i=-1;i<=1;i++){
  const u=x-.412+i*1.179
  chair(u,-3.214,-.091)
  chair(u+.13,-1.287,3.24)
  if(i===0)monitor(a,u,.778,-2.453,2.815,true)
  else{
   // Two folders at each place, with a tent-fold name card.
   for(const sign of [-1,1]){
    cube(a,sign===1?0x666a68:0x434948,u,.794,-2.29+.396*sign,.391,.032,.268,.231,0,0,0,'binder')
    cube(a,0xd3d4c6,u,.815,-2.29+.396*sign,.318,.011,.226,.048,0,0,0,'paper')
    const card=new Build()
    for(const side of [-1,1])card.box(0xc3c6bf,0,0,side*.026,.201,.126,.006,0,side*.461)
    for(let j=-1;j<=1;j++)card.box(0x525353,.033*j,0,.033,.016,.043,.009,0,.461)
    piece(a,card,u,.835,-2.29+.156*sign,.201,.114,.101,.072,0,0,0,'paper')
   }
  }
  mug(a,u-.425,.778,-2.184)
 }
 documents(a,x+.125,.78,-2.581)
 glass(x+2.317,-1.181,2.091)
 glass(x+2.317,-3.021,1.54)
 ficus(x-3.198,-2.263,1.822)
}
function counter(x){
 let a=desk(x-.292,-1.66,3.611,.964,false,0xb4ab94)
 let front=new Build().box(0x784829,0,0,0,3.328,.698,.627)
 for(let i=0;i<38;i++)front.box(0x95603e,-1.617+i*.087,.004,.325,.065,.683,.035)
 piece(a,front,x-.292,.356,-1.689,3.301,.687,.64,17)
 for(let i=-1;i<=1;i++){
  let u=x+i*1.146-.285
  let b=new Build().cyl(0x313433,0,-.025,0,.047,.569).cyl(0x202326,0,-.287,0,.379,.049).cyl(0xb36137,0,.253,0,.425,.112,.425,1,14)
  piece(anchor('chair',u,-.692,.422,.424,.445),b,u,.312,-.692,.361,.59,.36,3,0,0,0,'stool')
  mug(a,u-.267,.777,-1.498)
 }
 pot(a,x-.239,.778,-1.861)
 let tray=new Build().cyl(0x536a65,0,0,0,.279,.093,.279,1.6,16)
 for(let i=0;i<7;i++){
  const angle=i*2.399,radius=i===6?.014:.158
  const fruit=new Build().oval(i%3?0xe08417:0xb53021,0,0,0,.123,.133,.122)
  fruit.box(0x49492d,0,.067,0,.016,.038,.017)
  piece(a,fruit,x+1.139+Math.sin(angle)*radius,.965+(i===6?.07:(i%2)*.026),-1.67+Math.cos(angle)*radius,.112,.128,.112,.183,0,0,0,'fruit')
 }
 piece(a,tray,x+1.139,.848,-1.67,.388,.174,.388,.99,0,0,0,'plate')
 ficus(x+2.85,-.454,1.657)
}
function suite(x){
 let a=desk(x+.193,-2.171,2.719,1.027,true,0x5d4640)
 chair(x+.363,-3.171,.07,true)
 monitor(a,x+.695,.778,-2.071,-2.729)
 keys(a,x+.555,.778,-2.466)
 phone(a,x-.782,.778,-1.951,.154)
 mug(a,x-.264,.778,-2.479)
 lamp(a,x+1.243,.778,-1.905);banner(x-2.11,0,-2.981,2.189)
 pot(a,x+.092,.778,-1.931,true)
 documents(a,x-.364,.778,-1.981)
 couch(x-2.88,-1.903,1.819,0x263b50)
 ficus(x+2.231,-2.066,1.846)
 glass(x+2.793,-.106,1.47)
}
export function office(){
 architecture()
 const fixtureList=[]
 detachableFixtures((...args)=>fixtureList.push(args))
 seed(988)
 const left=-2.68
 panel(left,-.364,1.674,6,1)
 panel(left-1.08,-1.209,2.08,3,1,true)
 station(left-1.11,-.691)
 drawers(left-1.715,-.538)
 station(-1.683,-.984,.256)

 drawers(-2.273,-.756)
 panel(left,-2.011,1.526,0)
 panel(1.824,-.126,1.474,9,1)
 glass(1.824,-1.689,1.605)
 station(2.851,-.132,.197)
 banner(.751,0,-3.271,2.084)
 station(-.29,-3.101)
 ficus(-1.734,-2.411,1.617)
 chair(-4.878,1.32,1.43)
 station(-6.43,-1.045)
 copier(4.274,-.625)
 for(let j=-1;j<=route.length;j++){
  const key=route[j],x=span*j
  elevation=level(j)
  if(j>0&&j<route.length){
   const q=anchors.length
   laneFurniture(j,x)
   for(let k=q;k<anchors.length;k++)anchors[k].lane=j
  }
  if(key==='stairs'){
   for(let i=0;i<=steps;i++){
    const l=i?x-run/2+(i-.5)*run/steps:x-span/2
    const r=i===steps?x+span/2:x-run/2+(i+.5)*run/steps
    addSurface((l+r)/2,elevation-drop*i/steps-.16,0,r-l,.32,8.99)
   }
   continue
  }
  if(key==='lift')continue
  addSurface(x,elevation-.121,0,span,.24,9.1)
  if(key==='board'){
   waterCooler(x+3.203,-2.881);meeting(x);copier(x+3.731,-1.72);glass(x+3.116,.018,1.081,1.817)
   trolley(x-2.341,.03,true)
  }else if(key==='coffee'){
   counter(x);couch(x-3.146,-1.569,1.716,0x276057)
   glass(x+3.446,-.241,1.71);trolley(x+2.19,-1.406,true)
  }else if(key==='records'){
   const audit=desk(x-.485,-1.403,1.814,.746,false,0x715139)
   lamp(audit,x-1.091,.776,-1.526);addingMachine(audit,x-.571,.78,-1.353)
   documents(audit,x-.073,.779,-1.39,8);mug(audit,x+.219,.779,-1.252)
   for(let i=0;i<3;i++)drawers(x-3.13+i*.598,-2.856,true)
   shelf(x+1.806,-2.675,false);shelf(x+.418,-2.675,false)
   waterCooler(x-3.158,-.892);trolley(x-1.761,-.332);copier(x+2.977,-.133)
   glass(x+3.59,-1.223,2.676)
  }else if(key==='server'){
   for(let j=0;j<3;j++)shelf(x-2.831+j*1.419,-2.443,true)
   consoleDesk(x+1.997,-1.432)
   trolley(x-.88,-.609,false,true)
   panel(x-2.508,-.323,1.51,4,-1,false,0,true)
   glass(x+3.514,-.235,1.717)
  }else if(key==='design'){
   waterCooler(x-3.661,-2.486);station(x-2.275,-1.359);station(x+.023,-2.195)
   banner(x+2.68,0,-3.229)
   panel(x+1.706,-1.474,1.965,6,1)
   copier(x+2.439,-.937);ficus(x+2.28,-2.088,1.523)
   glass(x+3.434,-.129,1.828)
   trolley(x+.054,-.678)
  }else if(key==='reception'){
   ficus(x-3.289,-1.763,2.421);ficus(x+2.161,-2.561,2.179)
   let a=desk(x-.281,-1.697,3.679,.967,true,0xc99567)
   monitor(a,x-.947,.781,-1.773,2.894);phone(a,x+.836,.781,-1.411)
   mug(a,x+.121,.78,-1.339);documents(a,x-1.569,.782,-1.616)
   pot(a,x+1.278,.781,-1.623,true)
   const stand=desk(x-.465,-.682,.464,.391,false,0x8c603f)
   pot(stand,x-.465,.779,-.674,true)
   banner(x-2.521,0,-2.19,2.276);pc(a,x-1.799,.78,-1.928)
   chair(x-.786,-2.734);chair(x+.576,-2.677)
   couch(x+2.877,-.981,1.746,0xb2633e)
   trolley(x-2.388,-.116,true)
  }else if(key==='trading'){
   consoleDesk(x-1.687,-1.415);consoleDesk(x+1.448,-2.028)
   panel(x+.011,-1.509,2.426,5,1)
   chair(x+1.525,.806,2.28);glass(x-3.35,-.507,2.287)
   drawers(x+3.391,-.912,true)
  }else if(key==='print'){
   for(let i=0;i<3;i++)copier(x-1.142+i*1.034,-2.616)
   shelf(x+2.324,-2.214,false)
   waterCooler(x+3.11,-1.129);trolley(x-2.151,-.309);copier(x+1.781,-.18)
   panel(x-3.11,-1.729,2.539,7,1)
  }else if(key==='garden'){
   couch(x-.673,-1.996,2.925,0x4c6053)
   ficus(x-2.722,-1.262,2.183);ficus(x+1.345,-1.225,1.972)
   trolley(x-.861,-.697,true);banner(x+2.546,0,-2.051);glass(x+2.013,-.559,2.713)
   couch(x+3.082,-1.339,1.813,0xd79c47)
  }else if(key==='dining'){
   for(let u of [x-2.052,x+.343,x+2.599]){
    let a=desk(u,-1.651,1.372,.91,false,0xae734f)
    mug(a,u+.307,.78,-1.397);mug(a,u-.332,.781,-1.808)
    pot(a,u+.181,.78,-1.764,true)
    gadgets(a,u-.302,.78,-1.398,'tablet')
    chair(u,-2.631,.183,true);chair(u+.207,-.651,3.333,true)
   }
   glass(x+3.717,-.13,1.991)
  }else if(j>=route.length-1){
   suite(x);trolley(x-1.569,-.342,true);drawers(x+1.981,-.834)
  }
 }
 for(let [key,b,x,y,z,w,h,d] of fixtureList){
  elevation=level(Math.round(x/span))
  const a=anchor(key,x,z,w,d,key==='fridge'?2:1.183)
  for(let i=0;i<b.p.length;i+=3){b.p[i]-=x;b.p[i+1]-=y;b.p[i+2]-=z}
  piece(a,b,x,y,z,w,h,d,key==='fridge'?22:5,0,0,0,key==='fridge'?'joint':key)
  if(key==='fridge'){
   cube(a,0x222b30,x,y,z-.309,w,h,.137,5,0,0,0,'section')
   for(let i of [-1,1])cube(a,0x98a2a2,x+.262*i,y,z+.422,.49,h,.092,3,0,0,0,'section')
   for(let i=0;i<4;i++)cube(a,0xc1caba,x,.16+i*.609,z,w,.049,.618,1.89,0,0,0,'section')
  }
 }
 elevation=0
 for(let z of [-4.218,2.732])addSurface(endX/2,-3.24,z,endX+25,15,.234)
 for(let x of [-8.49,endX-.31])addSurface(x,-3.24,0,.234,15,8)
}
function gadgets(a,x,y,z,tag){
 const b=new Build()
 if(tag==='binder'){
  b.box(0xb2b1a3,0,0,0,.258,.061,.313)
  b.box(0x234b64,-.132,0,0,.031,.082,.338)
  for(let i of [-1,1])b.box(0x37627f,0,i*.034,0,.287,.009,.338)
  b.box(0xd8dbc9,.017,.041,-.062,.171,.005,.063)
  b.box(steel,.001,.045,-.061,.084,.004,.018)
 }else if(tag==='radio'){
  b.box(0x222826,0,0,0,.247,.156,.097).box(0x87a69b,.059,.021,.051,.097,.042,.008)
  for(let i=0;i<5;i++)b.box(0x4f534e,-.092+.018*i,0,.051,.008,.122,.016)
  for(let u of [.019,.084])b.oval(0xb98d51,u,-.038,.052,.032,.032,.024)
  b.bar(0xbab7aa,V(-.036,.079,0),V(.089,.206,0),.008)
  return piece(a,b,x,y+.079,z,.245,.156,.096,.56,.29,0,0,tag)
 }else{
  b.box(0x181b22,0,0,0,.217,.017,.307).box(0x468689,0,.011,0,.193,.005,.269)
  for(let i=0;i<3;i++)b.box(i?0xb9cbc5:0xe58434,.021,.015,-.091+.054*i,.108,.003,.023)
 }
 return piece(a,b,x,y+(tag==='binder'?.04:.012),z,.248,tag==='binder'?.076:.025,.316,.46,-.217,0,0,tag)
}
function trolley(x,z,tea=false,tech=false){
 const a=anchor('cart',x,z,.924,.506,.73)
 for(let d of [-1,1]){
  const strut=new Build()
  for(let i of [-1,1])strut.cyl(frame,0,0,.185*i,.027,.657).oval(black,0,-.339,i*.185,.072,.084,.086)
  strut.box(steel,0,.316,0,.056,.044,.396)
  piece(a,strut,x+d*.412,.386,z,.041,.69,.412,.72)
 }
 for(let y of [.141,.686])cube(a,tea?0xa5734d:frame,x,y,z,.927,.047,.491,1.26)
 if(tea&&x<9){
  monitor(a,x-.114,.709,z-.136,.236,true)
  mug(a,x+.306,.709,z+.062)
 }else if(tea){mug(a,x-.297,.709,z+.034);mug(a,x+.275,.709,z+.074);gadgets(a,x,.712,z-.051,'tablet')}
 else{
  gadgets(a,x-.247,.712,z,tech?'radio':'binder')
  if(tech)keys(a,x+.187,.713,z+.075)
  else documents(a,x+.181,.714,z,3)
 }
 for(let d of [-1,1])cube(a,d<0?0x727968:0xc9b78e,x+d*.209,.303,z,.373,.261,.342,.93,0,0,0,'carton')
}
function shelf(x,z,tech){
 const a=anchor(tech?'rack':'cabinet',x,z,1.283,.693,1.671)
 const c=tech?0x25323b:0x716551
 for(let i of [-1,1])cube(a,c,x+i*.604,1.063,z,.053,2.128,.676,3.618)
 for(let j=0;j<5;j++){
  const y=.103+j*.494
  cube(a,c,x,y,z,1.169,.042,.654,1.956)
  if(j===4)continue
  for(let i of [-1,1]){
   let b=new Build()
   if(tech){
    for(let k=-1;k<=1;k++){
     b.box(0x17212c,0,k*.133,0,.533,.128,.591).box(0x404d53,0,k*.133,.301,.493,.107,.017)
     for(let h=0;h<7;h++)b.box(h<5?0x112125:h%2?0x66c5bc:0xe59937,-.191+h*.062,k*.133,.313,.032,h<5?.078:.023,.012)
    }
   }else{
    b.box(j%2?0x948161:0x9d946e,0,0,0,.534,.395,.569)
    b.box(0xc5b796,0,.186,0,.557,.052,.59)
    b.box(black,0,.092,.291,.137,.038,.011)
    b.box(paper,0,-.041,.291,.212,.124,.016)
    for(let h=0;h<3;h++)b.box(steel,0,-.071+.033*h,.303,h?.161:.112,.012,.009)
   }
   piece(a,b,x+i*.283,y+.233,z,.546,.412,.592,2.451,0,0,0,tech?'server':'carton')
  }
 }
}
function consoleDesk(x,z){
 let a=desk(x,z,2.464,.958,false,x>60?0x475663:0x87837a)
 for(let i=-1;i<=1;i++)monitor(a,x+i*.719,.777,z-.159,-i*.296,false,i?2:1)
 if(x>60)pc(a,x+1.005,.012,z-.191)
 keys(a,x-.19,.779,z+.201,.145);phone(a,x+.588,.779,z+.224,-.259)
 gadgets(a,x-.869,.78,z+.15,'radio');mug(a,x+.927,.777,z+.235)
 if(x<60)chair(x-1.289,1.236,2.521)
 else chair(x+.036,z+.99,3.337)
}

function waterCooler(x,z){
 const a=anchor('cooler',x,z,.479,.484,.87)
 const shell=new Build().box(0xbac4c4,0,0,0,.442,.981,.421)
 shell.box(0x1d2e39,0,.182,.216,.329,.327,.019)
 for(let i of [-1,1])shell.box(i>0?0x23659b:0xb13a1f,i*.079,.26,.221,.055,.088,.129)
 for(let j=0;j<4;j++)shell.box(0x728184,0,-.329+j*.041,.214,.283,.022,.016)
 piece(a,shell,x,.496,z,.441,.978,.433,6.127)
 cube(a,0x879293,x,1.01,z,.456,.063,.463,.73)
 const jug=new Build().lathe(0x437fa2,[[-.224,.054,.054],[-.176,.072,.072],[-.128,.152,.152],[-.071,.163,.163],[.152,.161,.161],[.206,.124,.124]],14)
 for(let j=0;j<3;j++)jug.cyl(0x78acb9,0,-.065+.096*j,0,.343,.031,.343,1,14)
 piece(a,jug,x,1.269,z,.326,.44,.326,2.2,0,0,0,'bottle')
}

// Freestanding furniture sits across the approach to each room.
// Holes between the clusters and the front aisle leave two escape routes.
function laneFurniture(index,x){
 const fileBox=(a,u,y,z,c)=>{
  const b=new Build().box(c,0,0,0,.396,.239,.321)
  b.box(0xd2b482,0,.119,0,.418,.053,.34)
  b.box(0x443d35,0,.047,.162,.119,.027,.009)
  b.box(0xe9dfc2,0,-.038,.164,.202,.064,.008)
  b.box(0x774b38,-.073,-.038,.17,.017,.059,.003)
  piece(a,b,u,y+.124,z,.408,.273,.335,.912,.043,0,0,'carton')
 }
 const table=(dx,z,w,d,colour)=>desk(x+dx,z,w,d,false,colour)
 function lowTable(dx,z,oak){
  const a=anchor('desk',x+dx,z,1.282,.627,.92)
  const leg=oak?0x513326:0x283538
  for(const sign of [-1,1]){
   const b=new Build()
   for(const side of [-1,1])b.box(leg,0,0,.237*side,.061,.449,.053)
   b.box(leg,0,-.214,0,.061,.047,.521)
   b.box(leg,0,.21,0,.061,.028,.528)
   piece(a,b,a.x+sign*.503,.233,z,.061,.458,.532,1.47)
  }
  for(const side of [-1,1]){
   const b=new Build().box(oak?0x945932:0x947657,0,0,0,1.276,.049,.301)
   b.box(oak?0xc3864a:0xdbc39e,0,.025,0,1.278,.012,.302)
   b.box(oak?0xb17f50:0x836847,0,0,side*.145,1.278,.029,.017)
   piece(a,b,a.x,.484,z+side*.157,1.276,.06,.306,2.54,0,0,0,'wood')
  }
  return a
 }
 const serving=(a,u,y,z)=>{
  const bowl=new Build().lathe(0xd4d9d3,[[-.054,.135,.135],[-.026,.171,.171],[.053,.216,.216],[.057,.194,.194],[.006,.123,.123]],14)
  piece(a,bowl,u,y+.055,z,.375,.08,.376,.517,0,0,0,'plate')
  for(let i=0;i<5;i++){
   const fruit=new Build().oval([0xdc8030,0x98a438,0xbe3a22,0xd44621,0xec9d2c][i],0,0,0,.129,.126,.129)
   fruit.box(0x554123,0,.066,0,.01,.027,.011)
   fruit.oval(0x57733a,.024,.067,0,.056,.017,.026,0,0,.45)
   piece(a,fruit,u+(i===4?0:.115*Math.sin(i*1.571)),y+(i===4?.228:.144),z+(i===4?0:.115*Math.cos(i*1.571)),.12,.12,.12,.177,0,0,0,'fruit')
  }
 }
 let a
 switch(index){
  case 1:
   a=table(2.231,.469,1.348,.714,0x93887d)
   monitor(a,a.x-.231,.779,.299,.341,true)
   gadgets(a,a.x+.311,.78,.585,'binder')
   mug(a,a.x+.441,.778,.273)
   documents(a,a.x-.481,.778,.633,5)
   chair(x+3.301,1.067,-1.973)
   break
  case 2:
   a=table(-1.967,.431,1.564,.81,0xc3874d)
   serving(a,a.x-.207,.779,.317)
   mug(a,a.x+.397,.778,.546)
   gadgets(a,a.x+.471,.78,.211,'tablet')
   mug(a,a.x-.537,.78,.673)
   chair(x-3.097,.654,1.836,true)
   a=lowTable(2.127,.238,false)
   pot(a,a.x+.317,.52,.161,true)
   mug(a,a.x-.415,.519,.31)
   gadgets(a,a.x-.072,.52,.331,'tablet')
   break
  case 3: case 11:
   // Flat landing, clear of the first step.
   trolley(x-3.554,index===3?.538:-.361,index===11)
   break
  case 4:
   a=table(1.794,.165,1.321,.81,0x896139)
   fileBox(a,a.x+.38,.78,.023,0xa88859)
   documents(a,a.x-.384,.78,.349,8)
   gadgets(a,a.x-.381,.78,-.045,'binder')
   addingMachine(a,a.x+.032,.78,.235)
   chair(x-1.828,.618,2.727)
   drawers(x-2.778,.319)
   break
  case 5:
   a=table(2.317,.022,1.497,.779,0x687684)
   pc(a,a.x+.511,.78,-.108)
   monitor(a,a.x-.218,.778,-.175,-.247,false,2)
   keys(a,a.x-.163,.78,.221,.157)
   gadgets(a,a.x-.553,.78,.137,'radio')
   chair(x-1.552,.471,2.571)
   break
  case 6:
   a=table(-1.826,.377,1.538,.719,0xc1a683)
   monitor(a,a.x-.327,.78,.263,.214,true)
   mug(a,a.x-.577,.78,.568)
   gadgets(a,a.x+.187,.78,.513,'binder')
   documents(a,a.x+.467,.78,.278,6)
   panel(x+1.706,.017,1.016,0,1,false,0,true)
   chair(x+2.343,.303,-1.439)
   break
  case 8:
   a=lowTable(2.443,.217,false)
   gadgets(a,a.x-.371,.52,.151,'tablet')
   documents(a,a.x+.081,.52,.286,4)
   mug(a,a.x+.451,.519,.122)
   chair(x-1.556,.727,2.661)
   break
  case 9:
   a=table(2.581,.079,1.788,.693,0x455867)
   for(let sign of [-1,1])monitor(a,a.x+.373*sign,.78,-.081,-sign*.313)
   keys(a,a.x-.114,.78,.246)
   phone(a,a.x+.544,.78,.241,-.234)
   mug(a,a.x-.644,.78,.26)
   panel(x-2.633,.038,1.531,0,-1,false,0,true)
   break
  case 10:
   a=table(-1.524,.572,1.571,.696,0xb8b3a1)
   fileBox(a,a.x-.47,.78,.621,0xbb9a66)
   documents(a,a.x-.017,.779,.568,9)
   documents(a,a.x+.457,.779,.394,6)
   gadgets(a,a.x+.467,.78,.753,'binder')
   trolley(x+3.103,.334,false,true)
   break
  case 12:
   a=lowTable(-2.083,.298,true)
   pot(a,a.x-.277,.519,.231,true)
   gadgets(a,a.x+.307,.52,.228,'tablet')
   mug(a,a.x-.014,.52,.469)
   chair(x-3.132,.535,1.115,true)
   chair(x+2.952,.135,2.972,true)
   break
  case 13:
   a=table(-1.96,.471,1.379,.812,0x814229)
   serving(a,a.x+.227,.778,.496)
   mug(a,a.x-.461,.78,.242)
   mug(a,a.x+.467,.78,.184)
   gadgets(a,a.x-.389,.78,.673,'tablet')
   chair(x-3.048,.67,1.882,true)
   a=lowTable(2.056,.036,true)
   pot(a,a.x+.346,.52,.106,true)
   mug(a,a.x-.254,.52,.102)
   break
  case 14:
   a=table(1.782,-.049,1.499,.766,0x623428)
   lamp(a,a.x+.48,.78,-.127)
   phone(a,a.x-.462,.78,-.14,.244)
   documents(a,a.x+.093,.78,.059,8)
   gadgets(a,a.x-.478,.78,.171,'tablet')
   chair(x-1.381,.507,2.402,true)
   a=lowTable(-2.589,.458,true)
   mug(a,a.x+.409,.52,.401)
   pot(a,a.x-.374,.52,.513,true)
   break
 }
}

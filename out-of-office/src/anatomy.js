import * as grip from './mesh/hands.js'
import {T,V,Build,rings,person,clamp,smooth,mix} from './scene.js'

// Bust cross-sections measured up from the hip sockets. The neck sits
// forward of the spine. A single continuous surface carries both scapulae,
// sternum and armpit, with enough room for the free edge of the jacket.
const jacket=[
 [-.127,.228,.177,0],[-.101,.233,.175,0],[.006,.205,.152,0],[.059,.192,.144,0],
 [.141,.187,.137,-.002],[.192,.191,.133,-.003],[.261,.205,.139,-.004],
 [.317,.232,.148,-.004],[.345,.244,.162,-.002],[.372,.249,.17,.001],
 [.421,.256,.171,.002],[.468,.266,.164,.002],[.492,.26,.153,.002],
 [.522,.251,.137,.001],[.542,.218,.124,.001],[.561,.174,.112,0],
 [.589,.112,.088,0],[.596,.074,.065,0]
]
const heavy=[
 [-.045,.225,.172,.027],[.006,.242,.191,.032],[.05,.258,.206,.039],
 [.128,.268,.222,.049],[.205,.264,.218,.042],[.304,.254,.194,.029],
 [.349,.248,.18,.022],[.378,.242,.178,.017],[.435,.241,.162,.011],
 [.486,.244,.145,.007],[.527,.224,.129,.002],[.55,.187,.117,.002],
 [.573,.128,.099,0],[.589,.085,.077,0]
]
const slim=[
 [-.027,.207,.154,0],[-.016,.21,.155,0],[.019,.205,.152,0],[.038,.207,.15,0],
 [.074,.176,.121,0],[.129,.169,.119,-.001],[.182,.164,.117,-.003],
 [.258,.18,.125,0],[.32,.198,.136,.003],[.351,.209,.144,.004],
 [.401,.222,.15,.002],[.453,.228,.143,0],[.492,.237,.131,-.001],
 [.525,.219,.122,0],[.552,.17,.103,0],[.578,.101,.084,0],[.583,.079,.07,0]
]
// A longer vented jacket hangs over the seat. The bottom four
// stations are carried by the pelvis, independently of the shoulders.
const lounge=[[-.126,.213,.162,-.009],[-.099,.218,.161,-.008],[-.021,.207,.154,0],...slim.slice(2)]
const loungeFull=[[-.137,.244,.186,.016],[-.119,.251,.194,.019],[-.054,.253,.197,.031],...heavy.slice(1)]
const profile=(hero,full,suit)=>hero?jacket:full?(suit?loungeFull:heavy):suit?lounge:slim
const bell=(a,b,w)=>Math.exp(-(((a-b)/w)**2))
const near=(a,b,w)=>clamp(1-Math.abs(a-b)/w)
const shade=(base,k)=>new T.Color(base).multiplyScalar(k)
function bust(s,c,y,rx,rz,offset,hero,fem){
 const ax=Math.abs(s),front=Math.max(0,c),back=Math.max(0,-c)
 const waist=bell(y,.109,.104),pec=bell(y,fem?.349:.412,fem?.073:.087)
 const chest=bell(ax,.47,.34)*pec
 const ridge=bell(ax,.55,.236)*bell(y,.445,.1)
 const delta=(hero?.021:fem?.022:.016)*chest-.009*pec*bell(ax,0,.13)
 const cloth=hero?.69:.85
 const wrinkle=(rx>.245?.58:1)*cloth*(waist*.005*Math.sin(77*y+6*s+2*c)+.004*Math.sin(27*s+3*c)*bell(y,.24,.17))
 const tension=cloth*.006*bell(y+.083*ax,.373,.021)*bell(ax,.757,.389)
 // Compression lines fan from the underarm and bunch at the belt.
 const drape=cloth*(bell(y+.095*ax,.464,.012)-.79*bell(y+.091*ax,.447,.013))*ax*ax*.011
 const creases=cloth*(bell(y-.067*s,.102,.015)-.7*bell(y-.067*s,.12,.013))*waist*.008
 const depth=rz+wrinkle+delta*front+drape+creases+(.019*ridge-.012*bell(ax,0,.164)*bell(y,.33,.223))*back-tension
 const lateral=rx+wrinkle+drape+.002*bell(y,.47,.081)*ax*ax+(fem?.008:hero?.013:.023-.019*smooth((rx-.203)/.049))*bell(y,.147,.136)
 const level=y+cloth*.006*waist*Math.sin(6*s+y*45)
 const value=1+.118*chest+16*creases+19*drape-.14*near(y,.322,.055)*front-.39*near(y,.412,.126)*ax**4-.173*bell(y,.52,.109)*bell(ax,0,.516)-.13*back*bell(ax,0,.134)+wrinkle*13+.06*chest
 return [s*lateral,level,c*depth+offset,value]
}
export function torso(b,shirt,hero,full,fem,suit){
 const shape=profile(hero,full,suit)
 // The profile stations are the break lines of the garment. Keep
 // longer, uninterrupted polygons between the lapel and waistband.
 const rows=shape,width=suit?20:12
 const geo=rings(rows,width)
 const points=geo.attributes.position,values=[]
 for(let k=0;k<points.count;k++){
  let [y,rx,rz,offset]=rows[Math.floor(k/width)]
  const t=((k%width)+.5)/width*Math.PI*2
  if(fem&&!full)rz+=.018*bell(y,.351,.093)
  if(!hero&&!full&&suit)rx+=.011
  const [x,v,z,value]=bust(Math.sin(t),Math.cos(t),y,rx,rz,offset,hero,fem)
  points.setXYZ(k,x,v,z)
  const tuck=suit?.13*bell(y,.147-.23*Math.abs(x),.026):0
  values.push(value*(1-tuck)*(1-.39*bell(y,.555,.089)*bell(x,0,.111)))
 }
 geo.computeVertexNormals()
 const first=b.c.length
 b.add(geo,shirt,0,0,0)
 for(let j=0;j<values.length;j++)for(let c=0;c<3;c++)b.c[first+j*3+c]*=values[j]
 // Trapezius transitions into sternomastoid and the moving jaw.
 b.lathe(shade(shirt,.95),[[.521,.205,.102],[.557,.168,.096],[.598,.097,.077]],10)
 if(!hero&&!suit){
  for(const sign of [-1,1]){
   b.bar(shade(shirt,.84),V(.075*sign,.553,.072),V(.189*sign,.516,.078),.008,.006)
   b.bar(shade(shirt,1.13),V(.075*sign,.558,.072),V(.185*sign,.523,.078),.007,.006)
  }
 }
}
// Map a seam described in chest coordinates over the wearer. Each
// panel follows the changing slope of the sternum and clavicle.
export function tailoring(b,hero,full,fem,suit){
 const rows=profile(hero,full,suit)
 function at(x,y,r=.009){
  let i=rows.findIndex(v=>v[0]>=y)
  if(i<0)i=rows.length-1
  if(!i)i=1
  const a=rows[i-1],d=rows[i],k=clamp((y-a[0])/(d[0]-a[0]))
  const w=mix(a[1],d[1],k)+(!hero&&!full&&suit?.011:0)
  const depth=mix(a[2],d[2],k)+(fem&&!full?.018*bell(y,.351,.093):0)
  const s=clamp(x/w,-.989,.989),c=Math.sqrt(1-s*s)
  return bust(s,c,y,w,depth,mix(a[3],d[3],k),hero,fem)[2]+r
 }
 function panel(col,stations,side=1){
  const g=new T.BufferGeometry(),p=[],ix=[],cols=4
  for(const [i,[y,x1,x2,raise=.013]] of stations.entries()){
   for(let j=0;j<=cols;j++){
    const t=j/cols,x=mix(x1,x2,t)*side
    const roll=Math.sin(t*Math.PI)
    p.push(x,y,at(x,y,raise+.009*roll))
    if(!i||j===cols)continue
    const k=i*(cols+1)+j,a=k-cols-1
    ix.push(...(side===1?[a,a+1,k,k,a+1,k+1]:[a,k,a+1,k,k+1,a+1]))
   }
  }
  g.setAttribute('position',new T.Float32BufferAttribute(p,3));g.setIndex(ix);g.computeVertexNormals()
  b.add(g,col,0,0,0)
 }
 return {at,panel}
}
export function pelvis(parent,pants,skirt,full){
 const seat=new Build(),dark=shade(pants,.61),light=shade(pants,1.14)
 const rows=skirt?[[-.279,.243,.199,.016],[-.266,.246,.201,.015],[-.219,.248,.19,.015],[-.169,.245,.182,.012],[-.147,.248,.179,.009],[-.131,.243,.176,.009],[-.073,.231,.168],[.035,.194,.144]]:[
  [-.109,.011,.024,-.036],[-.096,.042,.079,-.014],[-.069,.129,.12,-.015],[-.057,.172,.136,-.012],[-.035,.202,.143,-.016],
  [.012,.198,.137,-.012],[.066,.181,.119,-.008]]
 const geo=rings(rows,12),p=geo.attributes.position
 for(let i=0;i<p.count;i++){
  const x=p.getX(i),y=p.getY(i),z=p.getZ(i)
  const seam=bell(x,0,.031)
  if(!skirt)p.setZ(i,z*(1-.088*seam))
  else {
   p.setY(i,y+.014*bell(x,.141,.088)*clamp(-y*6))
   p.setZ(i,z+.009*Math.cos(46*x+19*y)*clamp(-y*7))
  }
 }
 geo.computeVertexNormals();seat.add(geo,pants,0,0,0)
 if(skirt){
  for(let i=0;i<p.count;i++){
   const tint=.881+.158*Math.sin(42*p.getX(i)+17*p.getY(i))-.24*near(p.getY(i),-.266,.006)
   for(let j=0;j<3;j++)seat.c[i*3+j]*=tint
  }
 }else{
  for(let i=0;i<p.count;i++){
   const k=i*3,lum=.36+.61*smooth((p.getY(i)+.123)/.106)
   for(let j=0;j<3;j++)seat.c[k+j]*=lum
  }
  for(const i of [-1,1]){
   seat.bar(dark,V(i*.154,.018,.061),V(i*.187,-.068,.026),.014,.015)
   seat.bar(light,V(i*.142,.01,.076),V(i*.183,-.058,.036),.007,.007)
  }
 }
 if(skirt)seat.lathe(shade(pants,.76),[[-.027,.229,.179],[-.022,.231,.18],[.019,.211,.167],[.038,.198,.157]],12)
 else seat.lathe(dark,[[.012,.203,.142,-.009],[.052,.194,.132,-.007]],10)
 const hip=seat.mesh(parent,person)
 if(skirt){
  // Drape the two halves around the posed thighs in pelvis space. The
  // hem follows the lifted knee. The waistband stays attached to the hip.
  const inv=new T.Quaternion(),left=V(),right=V(),a=V()
  const pos=hip.geometry.attributes.position,rest=pos.array.slice()
  pos.setUsage(T.DynamicDrawUsage)
  hip.drape=limbs=>{
   inv.copy(hip.quaternion).invert()
   left.copy(limbs[0].leg.joint).applyQuaternion(inv)
   right.copy(limbs[1].leg.joint).applyQuaternion(inv)
   for(let k=0;k<p.count;k++){
    a.fromArray(rest,k*3)
    const t=smooth((-.026-a.y)/.283)
    const u=smooth((a.x+.18)/.36)
    a.z+=t*mix(left.z,right.z,u)*.67
    a.x+=t*(mix(left.x,right.x,u)-(.196*u-.098))*.651
    a.y+=t*clamp(mix(left.y,right.y,u)+.374,0,.512)*.485
    a.toArray(pos.array,k*3)
   }
   pos.needsUpdate=true
  }
 }
 if(full)hip.scale.set(1.328,1.074,1.401)
 return hip
}
// Skin all geometry below the ribs to a lumbar pivot and pelvis. Includes
// the embroidered hem and waistcoat, so they cannot separate from the cloth.
export function bindWaist(mesh,body,hip){
 const g=mesh.geometry,p=g.attributes.position,n=g.attributes.normal
 const source=p.array.slice(),normal=n.array.slice()
 const weights=new Float32Array(p.count),points=[]
 for(let k=0;k<p.count;k++){
  const y=p.getY(k)
  if(y>.332)continue
  weights[k]=smooth((.332-y)/.348)
  points.push(k)
 }
 p.setUsage(T.DynamicDrawUsage);n.setUsage(T.DynamicDrawUsage)
 const inverse=new T.Quaternion(),rot=new T.Quaternion(),a=V(),b=V()
 return (lift,fold,side,offset)=>{
  inverse.copy(body.quaternion).invert()
  rot.copy(inverse).multiply(hip.quaternion)
  const scale=body.scale
  for(let j=0;j<points.length;j++){
   const k=points[j],l=k*3,w=weights[k]
   a.fromArray(source,l)
   const front=clamp(a.z*7)
   const fly=clamp(.5+side*a.x*3)
   const hem=clamp((.086-a.y)/.141)
   b.copy(a).multiply(scale).applyQuaternion(rot).addScaledVector(offset,-1).divide(scale)
   a.lerp(b,w)
   a.y+=hem*lift*fly
   a.z+=hem*lift*.63*front*fly-front*w*(1-w)*fold*.088
   a.toArray(p.array,l)
   a.fromArray(normal,l);b.copy(a).applyQuaternion(rot)
   a.lerp(b,w).normalize().toArray(n.array,l)
  }
  p.needsUpdate=n.needsUpdate=true
 }
}

// Lasts use a narrow heel, instep and wider ball of the foot. Cut the sole
// flat at the same plane used by the planted-ankle solver.
export function footwear(model,shoe,side,hero){
 const b=new Build(),sole=0x130e15,cap=shade(shoe,1.24)
 const shape=[[-.091,.054,.042,.016],[-.072,.063,.071,.024],[-.048,.064,.088,.031],[.014,.056,.093,.036],[.052,.042,.066,.038]]
 if(hero)b.lathe(shoe,[[-.068,.048,.073,.009],[-.027,.05,.067,.004],[.008,.041,.055,0],[.047,.036,.048,0]],8)
 else b.lathe(shoe,shape,8)
 function last(col,rows){
  const geo=rings(rows,8),pos=geo.attributes.position
  for(let k=0;k<pos.count;k++){
   const x=pos.getX(k),z=pos.getZ(k)
   const q=clamp((z-.13)*9)
   pos.setXYZ(k,x*(1+.087*q-.26*clamp((z-.18)*16))-.012*side*q,pos.getY(k),z)
  }
  geo.computeVertexNormals();b.add(geo,col,0,0,0)
 }
 if(hero){
  // Low vamp, tapered almond toe and a separate stacked heel. The welt
  // meets the same floor point as the heavier office shoes.
  last(0x100e10,[[-.092,.051,.16,.078],[-.082,.056,.161,.078],[-.08,.056,.16,.079]])
  last(0x221917,[[-.092,.05,.053,-.031],[-.069,.055,.055,-.03]])
  last(shoe,[[-.082,.055,.158,.078],[-.064,.055,.156,.076],[-.054,.054,.147,.074],[-.04,.052,.125,.054],[-.017,.051,.082,.018],[.016,.045,.064,.002]])
  last(0x302925,[[-.057,.05,.053,.172],[-.049,.046,.049,.172],[-.046,.033,.034,.166]])
  b.box(0x281e19,0,-.024,.105,.094,.014,.027,0,.35)
  b.box(0xc09b58,0,-.014,.107,.066,.006,.009)
  for(const i of [-1,1])b.oval(0xc99751,.031*i,-.014,.108,.015,.009,.016)
  return b.mesh(model,person)
 }
 last(sole,[[-.092,.06,.152,.069],[-.078,.069,.159,.074],[-.071,.068,.157,.074]])
 last(shoe,[[-.074,.067,.157,.075],[-.048,.065,.154,.073],[-.033,.062,.146,.07],[-.013,.058,.11,.034],[.021,.046,.072,.007]])
 last(cap,[[-.042,.06,.047,.179],[-.028,.057,.045,.175],[-.024,.041,.033,.17]])
 for(let k=0;k<3;k++)b.box(0x423a39,0,-.005-k*.01,.088+k*.02,.074,.008,.009,0,.32,k%2?.13:-.13)
 const boot=b.mesh(model,person)
 boot.scale.set(.91,1,.925)
 return boot
}
export function hand(model,skin,side,rolled,hero){
 const b=new Build(),g=new T.BufferGeometry()
 const points=new Float32Array(grip.points.length),ix=Array.from(grip.indices)
 // The pose follows the wrist's local frame. Mirror both the thumb and
 // triangle winding across the sagittal plane for the opposite hand.
 for(let k=0;k<points.length;k+=3){
  points[k]=side*grip.points[k]/30000
  points[k+1]=grip.points[k+1]/30000
  points[k+2]=grip.points[k+2]/30000
 }
 if(side<0)for(let k=0;k<ix.length;k+=3){const swap=ix[k];ix[k]=ix[k+1];ix[k+1]=swap}
 g.setAttribute('position',new T.BufferAttribute(points,3))
 g.setIndex(ix);g.computeVertexNormals()
 b.add(g,skin,0,0,0)
 for(let k=0;k<points.length;k+=3){
  const ao=.27+.73*grip.shade[k/3]/255
  const ridge=bell(points[k+1],.084,.02)*.15
  b.c[k]*=ao*(1+.37*ridge);b.c[k+1]*=ao*(1-ridge);b.c[k+2]*=ao*(1-ridge)
 }
 if(side<0&&(hero||rolled)){
  b.cyl(hero?0xa67228:0x312929,0,-.021,0,.085,.019,.079,1,16)
  b.cyl(hero?0xdcb461:0x9b998c,0,-.021,-.039,.038,.009,.035,1,14)
 }
 return b.mesh(model,person)
}

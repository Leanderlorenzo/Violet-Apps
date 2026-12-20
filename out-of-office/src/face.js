import {T,clamp,smooth,complexion} from './scene.js'
import {hairline} from './portrait.js'
import {base,maleB,woman,womanB,square,age,weight,jaw,blink,brows,triangles,occlusion} from './mesh/heads.js'

const bell=(x,k,w)=>Math.exp(-(((x-k)/w)**2))
const band=(x,l,h)=>smooth((x-l)/(h-l))
// Use the common eye line as the registration point. Each performer
// owns their facial proportions, while all share the same topology.
const cast={
 violet:[.06,.84,.12],orange:[.48,.4,.85],blue:[.18,.13,.83],
 burgundy:[.82,.37,.19],boss:[.23,.71,.94],graphite:[.92,.23,.62],
 mint:[.7,.12,.17],green:[.26,.03,.62],coral:[.74,.11,.04],
 cyan:[.84,.12,.23],tech:[.64,.23,.14],cobalt:[.89,.18,.19],
 silver:[.26,.39,1],black:[.15,.31,.42],denim:[.53,.35,.12]
}
export function sculpt(head,face,skin,hair,fem,full,hero,name){
 const g=new T.BufferGeometry(),shade=new T.Color(skin)
 const [mix,angle,years]=cast[name]||[(name.charCodeAt(1)%9)/10,fem?.07:.24,.17]
 const beard=['burgundy','denim','tech','graphite','moss'].includes(name)
 const stubble=beard?.94:hero?.64:fem?0:.21
 const strong=hero?.24:name==='boss'?.33:fem?-.07:.045
 const rgb=[],moving=[],rest=new Float32Array(base.length),pos=new T.BufferAttribute(rest,3)
 // Store crease colours on the surface. They stay attached when the
 // jaw opens and when an impact compresses the eye socket.
 const damage=[],cuts=[]
 const width=fem?.979:full?1.06:hero?1.046:.998
 const lipLine=fem?-.059:-.073
 for(let k=0;k<base.length;k+=3){
  for(let j=k;j<k+3;j++){
   const sex=fem?woman[j]*(1-mix)+womanB[j]*mix:maleB[j]*mix
   rest[j]=(base[j]+sex+square[j]*angle+age[j]*years+weight[j]*(full?.54:hero?-.13:0)+brows[j]*strong)/30000
  }
  const ax=Math.abs(rest[k]),y=rest[k+1],z=rest[k+2]
  const low=band(-y,.063,.141)*band(-z,-.06,.006)
  rest[k]*=width*(1-.49*low)*(1+(fem?-.08:hero?.046:.012)*band(-y,.043,.097))
  rest[k+2]+=(-.018-z)*.64*low
  const front=band(z,.027,.073),lips=bell(y,lipLine,.0085)*bell(ax,0,.024)*front
  const crease=bell(y,lipLine+.001,.0023)*bell(ax,0,.026)*front
  const cheek=bell(ax,.046,.022)*bell(y,-.031,.022)*front
  const orbit=bell(ax,.031,.024)*bell(y,.0008,.012)*front
  const browsShade=bell(y,.014,.008)*bell(ax,.031,.023)*front
  const nostril=bell(ax,.011,.007)*bell(y,fem?-.04:-.051,.0038)*front
  const ao=occlusion[k/3]/255
  const level=(.16+.84*ao)*(1-.49*orbit-.391*browsShade-.69*nostril-.65*crease-.27*band(-y,.074,.13)*band(-z,-.069,.017))
  const dust=.926+.074*Math.cos(k*541.9)
  const line=lipLine-.013+(beard?.076:.06)*band(ax,.013,.072)
  const beardMask=band(-y,-line-.003,-line+.021)*band(z,-.013,.026)
  const moustache=bell(y,lipLine+.012-.007*band(ax,.013,.029),.0056)*bell(ax,0,.031)*front
  const whiskers=['blue','silver','moss'].includes(name)
  const tint=Math.min(1,Math.max(stubble*beardMask*(1-lips),(whiskers?1:stubble)*Math.min(1,moustache*(whiskers?4.6:1))))*dust
  const eyeBag=bell(y,-.012-.004*bell(ax,.032,.015),.0028)*bell(ax,.034,.022)
  const furrow=(bell(y,.032+.001*Math.cos(ax*150),.0017)+bell(y,.042,.0018))*bell(ax,0,.047)
  const fold=bell(ax,.014-.32*(y+.044),.003)*bell(y,lipLine+.009,.018)
  const wear=1-front*(.21+.5*years)*(.72*eyeBag+.61*furrow+.83*fold)
  const c=shade.clone().multiplyScalar(level)
  c.r*=1+.044*cheek+(fem?.172:.016)*lips
  c.g*=1-.09*cheek-(fem?.739:.428)*lips
  c.b*=1-.05*cheek-(fem?.367:.178)*lips
  c.lerp(new T.Color(hair||0x39271d).multiplyScalar(level*.54),tint)
  c.multiplyScalar(wear)
  if(hair&&y>-.09){
   const x=rest[k],vz=z+(fem?.006:.016),mag=Math.hypot(x/.078,vz/.106)||1
   const q=hairline(name,fem,x/.078/mag,vz/.106/mag)
   const ear=bell(ax,.085,.013)*bell(y,-.026,.02)*bell(z,-.011,.024)
   const fade=band(y,q-.008,q+.003)*(1-ear)
   c.lerp(new T.Color(hair).multiplyScalar(.84*level),fade)
  }
  rgb.push(c.r,c.g,c.b)
  if(jaw[k]||jaw[k+1]||jaw[k+2]||blink[k]||blink[k+1]||blink[k+2])moving.push(k)
  if(front>0&&ax<.073){
   const under=bell(ax,.042,.018)*bell(y,-.021,.012)
   const bruise=bell(ax,.05,.013)*bell(y,-.035+ax*.17,.004)
   const split=bell(ax,.022,.006)*bell(y,lipLine,.009)
   const cut=bell(ax,.04,.011)*bell(y,.014-ax*.09,.004)
   if(under+bruise+split+cut>.025){
    damage.push(k)
    cuts.push([.32*under+.5*bruise, .72*under+.34*split,.79*under+.83*split+.85*cut])
   }
  }
 }
 g.setIndex(new T.BufferAttribute(triangles,1))
 g.setAttribute('position',pos)
 g.setAttribute('bindPoint',new T.BufferAttribute(rest.slice(),3))
 const colors=new T.Float32BufferAttribute(rgb,3)
 g.setAttribute('color',colors);g.computeVertexNormals()
 const basePos=g.attributes.bindPoint.array
 const skull=new T.Mesh(g,complexion)
 skull.castShadow=skull.receiveShadow=true
 face.add(skull)
 const brow=new T.Color(hair||0x56382a).lerp(new T.Color(0x36231d),.64).multiplyScalar(.57)
 for(const i of [-1,1]){
  const x=i*(fem?.0296:.0306)
  head.oval(0x77726e,x,-.001,.062,.036,.034,.033)
  head.oval(fem?0x293233:0x382819,x,-.001,.0776,.0149,.0149,.0041)
  head.oval(0x16121a,x,-.001,.079,.0086,.0086,.0029)
  head.oval(0xe4d9bf,x-.002,.001,.0802,.0019,.0019,.0012)
  const arc=fem?.0022:.0006
  head.cord(brow,[[i*.009,.011,.087,.0001],[i*.016,.012,.087,.0028],
   [i*.025,.014,.087,.0036],[i*.037,.015+arc,.084,.0033],[i*.048,.016+arc,.079,.0029],
   [i*.057,.014+arc,.071,.0017],[i*.062,.012,.065,.0002]],.56,4)
 }
 // The inner mouth remains dark over the full expression range.
 head.oval(0x311818,0,lipLine-.006,.065,.054,.032,.028)
 head.oval(0x88685e,0,lipLine-.005,.071,.032,.005,.006)
 let priorMouth=-1,priorEyes=-1,priorWear=0
 return function expression(f){
  const dt=f.life-(f.impactAt??-500),elapsed=f.life-(f.effortAt??-500)
  const jolt=1-smooth(dt/17)
  const blinkTime=(f.life+Math.floor(31*f.seed))%203
  const down=f.action==='floor'&&f.hp<=0
  const eyes=down?1:Math.max(blinkTime<4?1-Math.abs(2-blinkTime)/2:0,clamp(jolt*1.37))
  const side=f.bendSide||1,zone=f.impactZone
  const turn=zone==='cheek',lift=zone==='chin',gut=zone==='gut'
  const snap=(1-smooth(dt/8))*(f.hardHit?1:.83)
  const breath=smooth(dt/3)*(1-smooth((dt-6)/(gut?22:9)))
  const mouth=down?.23:Math.max(clamp(1-elapsed/11)*.32,snap*.42,breath*(gut?.57:.4))
  if(mouth!==priorMouth||eyes!==priorEyes){
   for(const k of moving)for(let j=k;j<k+3;j++)rest[j]=basePos[j]+(jaw[j]*mouth+blink[j]*eyes)/30000
   pos.needsUpdate=true;g.computeVertexNormals();priorMouth=mouth;priorEyes=eyes
  }
  const wear=f.wear||0
  if(wear!==priorWear){
   for(let i=0;i<damage.length;i++){
    const k=damage[i],q=wear?clamp(cuts[i][wear-1]):0
    colors.setXYZ(k/3,rgb[k]*(1-.62*q)+.057*q,rgb[k+1]*(1-.94*q),rgb[k+2]*(1-.69*q))
   }
   priorWear=wear;colors.needsUpdate=true
  }
  face.rotation.x+=snap*(lift?-.33:turn?-.122:f.faceHit?-.281:gut?-.143:.105)+breath*(gut?.156:.051)
  face.rotation.y+=side*(snap*(turn?.526:f.faceHit?.141:.092)+jolt*(turn?.319:.067))
  face.rotation.z+=side*(snap*(turn?.272:zone==='ribs'?.208:.087)+breath*.04)
 }
}

import {T,TAU,smooth,clamp,rings} from './scene.js'

const bell=(v,c,w)=>Math.exp(-(((v-c)/w)**2))
// The hairline follows the skull in face space. It also supplies the
// transition to short hair at the sideburns and behind the ears.
export function hairline(name,fem,s,c){
 const clipped=['silver','blue','graphite','boss','burgundy','cobalt'].includes(name)
 const top=name==='orange'?.041:clipped?.083:fem?.058:.066
 const temple=bell(s,-.582,.18)*.014+bell(s,.56,.22)*.008
 const peak=name==='violet'?.013:name==='green'?.009:.003
 return (top+temple-peak*bell(s,.032,.264))*smooth((c-.19)/.622)
  +.013*bell(c,.11,.176)-.015*bell(c,.356,.108)-.067*Math.max(0,-c)
  +.0017*Math.sin(s*31+3*c)
}
export function hairStyle(h,hair,name,fem,hero,outfit,full){
 if(!hair)return
 const tied=outfit?.has('bun')||['white','ochre','rose'].includes(name)
 const cropped=['silver','blue','graphite','boss','burgundy','cobalt'].includes(name)
 const curl=['plum','tech','cyan','mint'].includes(name)
 const long=fem&&!tied,loose=name==='denim'
 const length=long?name==='coral'?.184:.127:0
 const n=14,count=7
 const g=rings(Array.from({length:count},(_,i)=>[i,1,1]),n,false),p=g.attributes.position
 const tone=[]
 const crown=hero?.009:cropped?.002:curl?.032:loose?.012:.008
 const shade=(factor)=>new T.Color(hair).multiplyScalar(factor)
 for(let k=0;k<p.count;k++){
  const a=TAU*(k%n+.5)/n,t=Math.floor(k/n)/(count-1)
  const s=Math.sin(a),c=Math.cos(a),f=Math.max(0,c)
  const root=hairline(name,fem,s,c)-length*smooth((.655-c)/.52)
  const y0=root+(.117+crown-root)*Math.sin(1.571*t)
  const phase=a*(curl?9:6)+t*(hero?3:1.7)+1.4*Math.sin(6*a+t*5)
  const locks=Math.cos(phase)+.36*Math.cos(phase*1.7)
  const fade=smooth(t*6)*(1-smooth((t-.67)*3.04))
  const push=(curl?.007*Math.sin(phase+t*28):.002*locks)*fade
  const sweep=hero?(.017-.009*s)*f*bell(t,.363,.31):0
  const y=y0+push+(.005*locks*fade+sweep*.414)*f
  // The occiput curves back in at the neckline, independently of
  // the forehead. Leave the crown rounded even above a high hairline.
  const z0=fem?-.006:-.016
  const angle=clamp((y0-.031)/(.087+crown))
  const w=Math.sqrt(1-angle*angle)
  const nape=smooth(-y0/.083)*(long?0:1)
  const spread=push+.004+.007*fade+sweep*.34
  const fit=1-(cropped?.062:.033)*(1-smooth(t*8))
  const dx=s*((.078*w+spread)*(1-.17*nape)+length*.094*(1-t)*smooth((.82-c)/.49))*fit
  const dz=z0+c*(((fem?.102:.108)*w+spread)*(1-.215*nape)+length*.11*(1-t)*smooth((.82-c)/.5))*fit
  p.setXYZ(k,dx-sweep*.65,y,dz)
  tone.push(.65+.23*Math.cos(a*4.2+t*1.24)+.17*locks+.46*t+.49*bell(t,.47,.129))
 }
 g.computeVertexNormals()
 const offset=h.c.length
 h.add(g,hair,0,0,0)
 for(let k=0;k<tone.length;k++)for(let ch=0;ch<3;ch++)h.c[offset+k*3+ch]*=tone[k]
 // A few broad, folded locks define the parting and the silhouette.
 // The front ridge, sides and tips share a tapered polygonal section.
 if(hero||loose||name==='jade'){
  for(let j=0;j<5;j++){
   const a=(j-2)/2,x=.052*a,z=.092-.039*a*a
   const y=hero?.059:loose?.042:.062
   const roll=hero?-.025:loose?.015:.013
   const tip=(hero?.129:loose?.122:.119)-.036*a*a
   h.cord(shade(.93+.26*Math.cos(7*j)),[
    [x,y-.002,z-.011,.003],[x+roll*.22,y+.026,z+.003,.019],
    [x*.93+roll*.6,tip-.013,.058-.019*a*a,.022],
    [x*.78+roll,tip-.008,.012,.023],
    [x*.61+roll*.87,tip-.021,-.042,.018],
    [x*.32+roll*.6,.049,-.101,.002]],.86,4)
  }
 }
 if(loose){
  for(let i=0;i<3;i++){
   const x=i*.024-.032
   h.cord(shade(.83+.22*i),[[x-.017,.098,.035,.011],[x-.009,.078,.072,.018],
    [x+.009,.048,.089-x*x*4,.012],[x+.018,.011+.008*i,.093-x*x*2,.0004]],.65,4)
  }
 }
 if(fem){
  for(const side of [-1,1]){
   const tip=long?-.116:tied?-.053:-.027
   const part=name==='coral'||name==='wine'?-.016:.013
   const x=side*.067
   h.cord(shade(1.17),[[part,.119,.032,.012],[part*.55+.034*side,.095,.063,.021],
    [x*.9,.057,.059,.018],[x*1.04,.011,.043,.009],[x*.956,tip,.065,.0004]],.69,4)
   if(long)h.cord(shade(.84),[[x*.4,.102,-.031,.017],[x,.051,-.013,.029],
    [x*1.32,-.038,.004,.022],[x*1.14,-.131,.011,.017],[x*.92,tip-.062,.031,.002]],.76,4)
  }
 }
 if(tied){
  h.lathe(shade(.77),[[.029,.021,.02,-.092],[.04,.039,.037,-.101],[.067,.044,.041,-.098],[.09,.038,.032,-.093],[.103,.02,.021,-.092],[.108,.004,.004,-.092]],8)
  for(let i=0;i<9;i++){
   const angle=i*TAU/9,x=Math.cos(angle),z=Math.sin(angle)
   h.cord(shade(.94+.22*z),[[.019*x,.025,-.094+.022*z,.004],[.042*x,.06,-.101+.039*z,.008],[.033*x,.09,-.091+.032*z,.009],[0,.102,-.093,.005]])
  }
 }
}

import {T,V,person,worsted,clamp,TAU,smooth} from './scene.js'

// Each station is a distance along the two bones, a transverse half-width,
// the extensor and flexor depths, and a local cloth value. A hinge lies at 1.
// Profiles are deliberately asymmetric. The quadriceps taper above the knee,
// while the back of the calf peaks much higher than the front of the shin.
const trousers=[
 [-.115,79,93,84,.74],[.006,109,114,129,.78],[.111,115,119,131,.89],
 [.284,111,119,121,1],[.442,105,113,107,1],[.61,91,105,94,1],
 [.745,82,94,86,.97],[.811,83,90,89,1.05],[.862,76,88,79,.78],
 [.916,78,87,73,.98],[.967,74,83,69,1],[1,74,85,67,1.05],
 [1.04,70,80,66,.99],[1.096,67,69,74,.72],[1.15,70,66,84,1.05],
 [1.21,72,65,91,.9],[1.32,78,62,103,1],[1.46,76,61,99,1],
 [1.63,65,59,83,.97],[1.76,60,58,69,.95],[1.808,63,63,71,1.09],
 [1.85,59,59,65,.81],[1.908,68,71,75,1.08],[1.935,66,68,74,.91],
 [1.99,68,69,73,.98],[2,68,71,73,.73],[2.004,52,53,56,.53]
]
const sleeve=[
 [-.254,39,52,48,.76],[-.209,69,77,73,.94],[-.124,88,94,91,1.06],
 [0,95,101,97,1.03],[.067,98,104,97,1.08],[.169,94,102,95,.98],[.273,84,96,84,.89],
 [.372,76,93,79,.84],[.47,79,91,92,1],[.583,76,86,94,1.04],
 [.693,68,75,84,1],[.749,68,72,73,.87],[.81,70,71,66,1.04],
 [.87,63,66,59,.79],[.934,62,67,57,1],[.978,60,66,56,.96],
 [1,59,67,55,.94],[1.037,59,65,57,.85],[1.094,61,64,62,1.05],
 [1.177,66,65,70,1],[1.29,68,63,74,1.04],[1.408,62,60,71,1],
 [1.57,55,56,62,.94],[1.68,53,54,56,1.03],[1.726,50,50,52,.87],
 [1.78,55,58,56,1],[1.824,55,56,56,.93],[1.89,55,56,56,1],
 [1.899,55,56,56,.56],[1.91,46,49,49,.81],[1.97,46,48,48,1.08],
 [1.982,45,47,47,.95],[2,36,36,37,.79]
]
const ivory=new T.Color(0xc3c4bf),ink=new T.Color(0x1d2229)
export function limbSurface(parent,{arm,color,skin,suit,body,hip,full,short,slim,rolled,thick,side,hero,striped}){
 // Keep only the stations that describe the contour, the hinge and
 // the cuff. The sleeve pattern is evaluated in the unbent arm frame.
 const rows=arm?[0,2,4,7,9,10,11,13,15,16,17,18,20,22,24,25,28,29,30,32].map(k=>sleeve[k])
  :[0,2,4,5,7,8,10,11,12,13,16,19,21,22,24,26].map(k=>trousers[k])
 const N=10,L=rows.length
 const size=N*L
 const pos=new Float32Array(3*size),norm=new Float32Array(3*size)
 const rgb=[],bind=[],index=[],coords=new Float32Array(size*5)
 const material=new T.Color(color),flesh=new T.Color(skin)
 // The hidden part of a skirt follows the hip fabric until the knee.
 const bareAt=arm?(short?.73:rolled?1.08:3):slim?.47:3
 const weight=thick*(arm?(slim?.708:hero?.915:.81):slim?.801:.906)
 for(let i=0;i<L;i++){
  const [t,rx,front,back,lum]=rows[i]
  const skinSide=t>=bareAt
  const cuff=arm&&((short&&t>.58&&t<.73)||(rolled&&!short&&t>=.86&&t<1.08))
  const softness=arm?clamp((1.1-t)*2):clamp((.66-t)*3)
  const taper=arm?clamp((t-1.1)*1.1):clamp((t-.4)*.68)
  const hipEase=arm?1:1-.135*smooth((.29-t)/.28)
  const width=hipEase*(weight+(1-weight)*taper*.64)*(skinSide?arm?.877:1-.32*clamp(t-.83):cuff?1.087:1)*(arm?1-.082*clamp(t-1):1)
  for(let j=0;j<N;j++){
   const a=TAU*j/N,s=Math.sin(a),c=Math.cos(a),out=Math.max(0,-s),inside=Math.max(0,s)
   const k=i*N+j,l=i*N+(j+1)%N
   if(i+1<L)index.push(k,l,l+N,k,l+N,k+N)
   let col=skinSide?flesh:cuff&&rolled&&t>.95||suit&&arm&&t>=1.91?(hero?ink:ivory):material
   const fleshLeg=!arm&&skinSide
   let depth=s<0?front:back,lateral=rx
   if(fleshLeg&&t>1.62){
    const u=clamp((t-1.62)/.3)
    lateral+=(51-lateral)*u;depth+=(54-depth)*u
   }
   const edge=arm?0:Math.pow(out,20)
   const tuck=skinSide?0:arm?Math.max(clamp(1-Math.abs(1-t)*2.51),clamp(1-Math.abs(1.65-t)*6)*.74):Math.max(clamp(1-Math.abs(1-t)*3.7),clamp(1-Math.abs(1.89-t)*7))
   const seam=(arm?0:1)*(!skinSide)*edge
   const bias=arm?-side:side
   const fold=(5.8*Math.sin(3*a+1.89*i)+3.7*Math.cos(2*a-i))*(.41+.59*inside)*tuck
   // Lateral deltoid, medial knee, forearm ridge and offset calf bellies.
   const asym=bias*c*(arm?(t<.42?5.4:3*Math.sin(4*t)):5*Math.cos(t*8))
   const bulge=arm?inside*Math.max(0,1-Math.abs(t-.54)*4.2):out*Math.max(0,1-Math.abs(t-.57)*2.4)
   const furrow=Math.max(0,1-Math.abs(t-.567)*3.65)*Math.pow(Math.abs(c),7)
   // Pressed trousers hang clear of the calf. Sloped pulls under the
   // seat, at the patella and above the shoe break up a straight tube.
   const cloth=!skinSide&&!arm
   const ease=cloth?8+8*clamp((t-1.03)*1.5)-(hero?14*smooth((t-1.29)/.55):0):0
   const pinch=cloth?clamp(1-Math.abs(t-.338)*2.7)*Math.sin(19*t+3*a)*4.8:0
   const crease=cloth?Math.pow(out,32)*7.1:0
   const delta=ease+pinch+crease+asym+fold+seam*4.6+bulge*5.5-4.7*furrow
   const ax=width*(lateral+delta)*c*.001,rad=width*(depth+delta)*s*.001
   const df=arm?.012:.013
   const wave=(skinSide?0:tuck*df*(.96*Math.cos(a+i*.92)+.66*c))+.023*softness*c*bias
   bind.push(ax,t*(arm?.34:.45),rad)
   const a0=5*k
   coords[a0]=ax;coords[a0+1]=rad;coords[a0+2]=wave;coords[a0+3]=inside
   coords[a0+4]=bulge*(arm?.17:.048)
   let value=(skinSide?.96:lum)*Math.max(.41,1+.27*seam+.104*bulge+.033*fold-.182*furrow+.039*pinch)
   if(arm&&!skinSide){
    const shoulder=clamp(1-Math.abs(t-.21+.14*s)/.2)
    value*=1-.187*shoulder*inside-.076*shoulder
    if(t>.73&&t<1.12)value*=1+.11*Math.cos(5*a+i*2.7)
    if(t>1.76&&t<1.91)value*=t>1.88?.612:1.074
   }
   if(!arm&&t<.622)value*=1-.52*clamp(1-t*2.48)
   if(!arm)value*=1-.255*inside
   if(arm&&t>.38&&t<1.32)value*=1-.14*inside
   rgb.push(col.r*value,col.g*value,col.b*value)
  }
 }
 for(let j=1;j<N-1;j++){
  const tail=(L-1)*N
  index.push(0,j+1,j,tail,tail+j,tail+j+1)
 }
 const g=new T.BufferGeometry()
 g.setIndex(index)
 g.setAttribute('position',new T.BufferAttribute(pos,3).setUsage(T.DynamicDrawUsage))
 g.setAttribute('normal',new T.BufferAttribute(norm,3).setUsage(T.DynamicDrawUsage))
 g.setAttribute('bindPoint',new T.Float32BufferAttribute(bind,3))
 g.setAttribute('color',new T.Float32BufferAttribute(rgb,3))
 const m=new T.Mesh(g,striped?worsted:person)
 m.castShadow=m.receiveShadow=true;m.frustumCulled=false;parent.add(m)
 const d0=V(),d1=V(),d=V(),p=V(),cap=V(),pin=V(),q=new T.Quaternion()
 return (origin,mid,u,v,axis,upper,lower)=>{
  if(!arm)q.copy(hip.quaternion).invert()
  if(arm){
   // Pin the sleeve head beneath the collar on the turning torso.
   // The seam runs from the clavicle to the free deltoid. Only the
   // distal sleeve can follow the upper arm through a full rotation.
   pin.set(side*(hero?.152:.136),.475,.003).multiply(body.scale).applyQuaternion(body.quaternion).add(body.position)
   q.copy(body.quaternion).invert()
  }
  const dot=clamp(u.dot(v),-.884,1)
  const half=Math.sqrt((1-dot)/(1+dot))
  const flex=(1-dot)*.5
  d0.crossVectors(u,axis);d1.crossVectors(v,axis)
  // The outside of the joint wraps around the bone end. The two inside
  // surfaces terminate at one mitred crease, even in a closed guard.
  const trim=Math.min(arm?.176:.201,half*(arm?.056:.067)*weight)
  for(let i=0;i<L;i++){
   const t=rows[i][0],first=t<=1,bone=first?u:v,length=first?upper:lower
   const root=arm?1-smooth((t+.254)/.524):0
   const amt=first?Math.max(0,t):Math.max(0,2-t)
   const wrap=clamp((t-.894)/.212)
   d.copy(d0).lerp(d1,wrap).normalize()
   const r=first?d0:d1
   p.copy(mid).addScaledVector(bone,(t-1)*length)
   for(let j=0;j<N;j++){
    const k=i*N+j,idx=k*5
    const x=coords[idx],y=coords[idx+1]*(1+flex*coords[idx+4])
    const tangent=coords[idx+2]*length+(first?-1:1)*trim*coords[idx+3]*amt*amt
    const vec=y>0?r:d
    const z=k*3
    pos[z]=p.x+x*axis.x+vec.x*y+bone.x*tangent
    pos[z+1]=p.y+x*axis.y+vec.y*y+bone.y*tangent
    pos[z+2]=p.z+x*axis.z+vec.z*y+bone.z*tangent
    if(root>0){
     cap.fromArray(pos,z).sub(origin).applyQuaternion(q)
     // Flatten the sleeve crown. The inner part rounds into the
     // armpit while the outer part rolls over the shoulder seam.
     const outer=clamp(.5+side*cap.x*5.8)
     cap.x*=1+root*(.19+.26*outer)
     cap.y=cap.y*(1-root*.35)+root*.043*outer
     cap.z*=1+root*.18
     cap.applyQuaternion(body.quaternion).addScaledVector(origin,1-root).addScaledVector(pin,root)
     cap.toArray(pos,z)
    }else if(!arm&&t<.51){
     // In a planted stance tuck the top of each trouser leg into
     // the seat. Release the hem as the leading knee comes up.
     cap.fromArray(pos,z).applyQuaternion(q)
     const depth=hero?.093:full?.045:.033
     const drape=smooth((cap.y+depth+.063)/.063)*smooth((.51-t)/.18)*smooth((-u.y-.17)/.48)
     if(drape>0){
      const w=hero?.233:full?.258:slim?.182:.19
      const d=hero?.164:full?.185:.127
      const radius=Math.hypot(cap.x/w,cap.z/d)
      if(radius>1){
       const pull=1+(1/radius-1)*drape
       cap.x*=pull;cap.z*=pull
       cap.applyQuaternion(hip.quaternion).toArray(pos,z)
      }
     }
    }
   }
  }
  // Derive actual normals from both tangents, including the rolled hem,
  // trouser crease and elbow instead of shading the limb like a pipe.
  for(let i=0;i<L;i++)for(let j=0;j<N;j++){
   const k=(i*N+j)*3,step=N*3
   const a=j?k-3:k+step-3,b=j===N-1?k-step+3:k+3
   const lo=i?k-step:k,hi=i+1<L?k+step:k
   const x=pos[b]-pos[a],y=pos[b+1]-pos[a+1],z=pos[b+2]-pos[a+2]
   const X=pos[hi]-pos[lo],Y=pos[hi+1]-pos[lo+1],Z=pos[hi+2]-pos[lo+2]
   const nx=y*Z-z*Y,ny=z*X-x*Z,nz=x*Y-y*X
   const f=1/(Math.sqrt(nx*nx+ny*ny+nz*nz)||1)
   norm[k]=nx*f;norm[k+1]=ny*f;norm[k+2]=nz*f
  }
  g.attributes.position.needsUpdate=g.attributes.normal.needsUpdate=true
 }
}

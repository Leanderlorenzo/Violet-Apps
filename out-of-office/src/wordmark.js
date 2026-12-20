import * as T from 'three'

// Dimensions of the cast letters in the title. Oversized bevels and wide
// counters keep the silhouette intact on the small glass in More Apps.
const cuts={
 H:[[0,0,23,0,23,40,45,40,45,0,68,0,68,100,45,100,45,60,23,60,23,100,0,100]],
 M:[[0,0,22,0,22,57,37,20,50,20,65,57,65,0,87,0,87,100,62,100,43,54,25,100,0,100]],
 B:[[0,0,57,0,69,12,69,42,60,51,67,58,67,88,55,100,0,100],
    [23,60,23,81,41,81,44,78,44,63,41,60],[23,19,23,41,43,41,46,38,46,22,43,19]],
 '-':[[0,0,88,0,100,20,0,20]],
 1:[[0,0,68,0,68,19,49,19,49,100,26,100,1,83,1,63,26,76,26,19,0,19]],
 2:[[0,0,68,0,68,20,23,20,23,28,68,56,68,88,56,100,12,100,0,88,0,67,23,67,23,78,26,81,42,81,45,78,45,66,0,38]],
 3:[[0,12,12,0,56,0,68,12,68,42,59,51,68,60,68,88,56,100,12,100,0,88,0,69,23,69,23,78,26,81,42,81,45,78,45,63,42,60,20,60,20,41,42,41,45,38,45,22,42,19,26,19,23,22,23,31,0,31]],
 4:[[39,0,62,0,62,18,72,18,72,38,62,38,62,100,33,100,0,43,0,18,39,18],
    [19,38,39,76,39,38]],
 5:[[0,12,12,0,56,0,68,12,68,50,56,62,23,62,23,80,67,80,67,100,0,100,0,42,42,42,45,39,45,22,42,19,26,19,23,22,23,32,0,32]],
 6:[[0,12,12,0,56,0,68,12,68,49,56,61,23,61,23,78,26,81,42,81,45,78,45,70,68,70,68,88,56,100,12,100,0,88],
    [23,22,26,19,42,19,45,22,45,39,42,42,23,42]],
 7:[[7,0,33,0,69,81,69,100,0,100,0,64,22,64,22,80,45,80]],
 8:[[0,12,12,0,56,0,68,12,68,42,59,51,68,60,68,88,56,100,12,100,0,88,0,60,9,51,0,42],
    [23,22,26,19,42,19,45,22,45,38,42,41,26,41,23,38],
    [23,63,26,60,42,60,45,63,45,78,42,81,26,81,23,78]],
 9:[[0,12,12,0,56,0,68,12,68,88,56,100,12,100,0,88,0,51,12,39,45,39,45,22,42,19,26,19,23,22,23,30,0,30],
    [23,61,26,58,45,58,45,78,42,81,26,81,23,78]],
 O:[[0,12,12,0,56,0,68,12,68,88,56,100,12,100,0,88],
    [23,22,26,19,42,19,45,22,45,78,42,81,26,81,23,78]],
 U:[[0,100,23,100,23,22,26,19,42,19,45,22,45,100,68,100,68,12,56,0,12,0,0,12]],
 T:[[0,100,65,100,65,80,44,80,44,0,21,0,21,80,0,80]],
 F:[[0,0,23,0,23,39,49,39,49,58,23,58,23,80,54,80,54,100,0,100]],
 I:[[0,0,23,0,23,100,0,100]],
 C:[[0,12,12,0,55,0,67,12,67,38,44,38,44,22,41,19,26,19,23,22,23,78,26,81,41,81,44,78,44,63,67,63,67,88,55,100,12,100,0,88]],
 E:[[0,0,56,0,56,20,23,20,23,41,49,41,49,60,23,60,23,80,55,80,55,100,0,100]]
}
function letter(name){
 const [face,...counters]=cuts[name==='0'?'O':name].map(path=>{
  const points=[]
  for(let i=0;i<path.length;i+=2)points.push(new T.Vector2(path[i],path[i+1]))
  return points
 })
 const shape=new T.Shape(face)
 for(const points of counters)shape.holes.push(new T.Path(points))
 return {shape,width:Math.max(...face.map(p=>p.x))}
}
// Extrude title letters and combo numerals from the same cuts. Rows are
// positioned in cap-height units of 100, before the common italic shear.
export function castType(rows){
 const positions=[],finish=[]
 for(const {text,x:left,y,width,size=1,smallAt=-1} of rows){
  const pieces=[...text].map((name,i)=>({...letter(name),k:smallAt>=0&&i>=smallAt?.708:1,gap:i===0?0:i===smallAt?15:8}))
  const scale=width/pieces.reduce((sum,p)=>sum+p.width*p.k+p.gap,0)
  let x=left
  for(const p of pieces){
   x+=p.gap*scale
   // A dark perimeter, oxblood sides and a pale milled face.
   for(let layer=0;layer<2;layer++){
    const depth=layer?10:5
    const geo=new T.ExtrudeGeometry(p.shape,{depth,bevelSegments:1,bevelEnabled:true,
      bevelThickness:layer?1.9:1,bevelSize:layer?1.4:5.1,curveSegments:1})
    const {position:pos,normal}=geo.attributes
    for(let i=0;i<pos.count;i++){
     const height=y+pos.getY(i)*p.k*size
     const z=(pos.getZ(i)+(layer?0:-7))*size
     const advance=x+pos.getX(i)*p.k*scale
     positions.push(advance+height*.155+z*.32,height+z*.52,z)
     const lit=normal.getY(i)*.79-normal.getX(i)*.41
     finish.push(layer===0?0:normal.getZ(i)>.96?3:normal.getZ(i)>.1?2:1,lit,pos.getY(i)/100)
    }
    geo.dispose()
   }
   x+=p.width*scale*p.k
  }
 }
 const geo=new T.BufferGeometry()
 geo.setAttribute('position',new T.Float32BufferAttribute(positions,3))
 geo.setAttribute('finish',new T.Float32BufferAttribute(finish,3))
 return geo
}
export function enamel(gold=false){
 return new T.ShaderMaterial({
  defines:gold?{GOLD:1}:{},
  uniforms:{sweep:{value:-2}},
  vertexShader:`
   attribute vec3 finish;
   varying vec3 metal;
   varying vec2 pt;
   void main(){
    metal=finish;
    pt=position.xy;
    gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
   }`,
  fragmentShader:`
   varying vec3 metal;
   varying vec2 pt;
   uniform float sweep;
   void main(){
    float light=metal.y;
    float h=metal.z;
    vec3 col=vec3(.006,.007,.012);
    if(metal.x>2.5){
     #ifdef GOLD
      col=mix(vec3(.93,.069,.005),vec3(1.,.61,.04),smoothstep(.05,.67,h));
      col=mix(col,vec3(1.,.985,.62),smoothstep(.68,1.,h));
     #else
      float t=h*.68+.24+.078*sin(pt.x*.023+h*3.);
      col=mix(vec3(.46,.42,.359),vec3(1.,.967,.849),t);
     #endif
     float band=1.-smoothstep(0.,.18,abs(pt.x/200.+pt.y*.0028-sweep));
     col+=vec3(.23,.245,.27)*band;
    }else if(metal.x>1.5){
     col=mix(vec3(.106,.074,.051),vec3(1.,.98,.919),smoothstep(-.45,.54,light));
    }else if(metal.x>.5){
     col=vec3(.29,.027,.033)*(.94+.61*light);
    }
    gl_FragColor=vec4(col,1.);
   }`
 })
}
const camera=new T.OrthographicCamera(-1,1,1,-1,.1,2500),stage=new T.Scene()
camera.position.z=1000
let type
export function drawWordmark(renderer,aspect,tick){
 if(!type){
  type=new T.Mesh(castType([
   {text:'OUTOF',x:-181,y:10,width:362,smallAt:3},
   {text:'OFFICE',x:-181,y:-105,width:362}
  ]),enamel())
  stage.add(type)
 }
 const tall=aspect<1.32
 const size=tall?Math.min(.842*aspect,.526):Math.min(.39*aspect,.584)
 type.scale.setScalar(size/400)
 type.position.set(tall?0:-aspect*.439+size*.5,tall?.264:.257,0)
 type.material.uniforms.sweep.value=Math.min(2,(tick%469-78)/28)
 if(camera.right!==aspect*.5){
  Object.assign(camera,{left:-aspect*.5,right:aspect*.5,bottom:-.5,top:.5})
  camera.updateProjectionMatrix()
 }
 renderer.autoClear=false
 renderer.clearDepth()
 renderer.render(stage,camera)
 renderer.autoClear=true
}

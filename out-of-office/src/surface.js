import {MeshLambertMaterial} from 'three'

// Pigment is sampled on a coarse lattice in the solid, before any
// skeletal movement. Use the same coordinates on both sides of a seam.
const pigment=`
varying vec3 local;
float fleck(vec3 p){
 p=fract(p*vec3(.1031,.103,.0973));
 p+=dot(p,p.yzx+33.33);
 return fract((p.x+p.y)*p.z)-.5;
}
float paint(vec3 p){
 vec3 a=floor(p),w=fract(p);
 w=w*w*(3.-2.*w);
 vec3 d=vec3(1.,0.,0.);
 return mix(mix(mix(fleck(a),fleck(a+d),w.x),
                mix(fleck(a+d.yxz),fleck(a+d.xxy),w.x),w.y),
            mix(mix(fleck(a+d.yyx),fleck(a+d.xyx),w.x),
                mix(fleck(a+d.yxx),fleck(a+1.),w.x),w.y),w.z);
}
`

// Warp runs in the unposed cloth, down to the break of the trousers.
// Fade the chalk threads as their spacing approaches a screen pixel.
const pinstripe=`
 float arc=(local.x+.32*local.x*(.11-abs(local.z))/.16+.0015*fold)*41.;
 float freq=fwidth(arc);
 float thread=(1.-smoothstep(.023,.05+min(.25,freq*.39),abs(fract(arc+.5)-.5)))
  *(1.-smoothstep(.51,1.18,freq));
 // Fine shadow stripes on pearl wool, chalk stripes on navy.
 base*=1.-.27*thread*smoothstep(.145,.33,base.g);
 base+=vec3(.047,.056,.065)*thread*(1.-smoothstep(.07,.139,max(base.r,base.g)));
`
const cloth=`
 vec3 cell=floor(local*122.+.5)/122.;
 float fold=paint(cell*vec3(8.,27.,9.)+cell.zxy*9.);
 float dye=paint(cell*vec3(29.,66.,28.));
 float pilling=fleck(cell*122.);
 float tooth=1.-smoothstep(.008,.022,length(fwidth(local)));
 base*=1.+fold*.623+dye*.35+tooth*pilling*.151;
 base*=mix(vec3(.88,.97,1.055),vec3(1.02,.985,.974),smoothstep(-.58,.42,fold));
`
const skin=`
 vec3 cell=floor(local*305.+.5)/305.;
 float tone=paint(cell*48.);
 base*=vec3(.904,1.,1.131)*(1.+.18*tone+.058*fleck(cell*305.));
 // Warmer under the cheekbone, desaturated across the temples.
 float blush=1.-smoothstep(.006,.029,length(vec2(abs(cell.x)-.044,cell.y+.034)));
 base.gb*=1.-blush*.075*smoothstep(.013,.064,cell.z);
 // Small planes around the orbit, the lower lip and the fold of
 // the cheek. Shade them in head space even during a recoil.
 vec2 uv=vec2(abs(local.x),local.y);
 float front=smoothstep(.036,.071,local.z);
 float pouch=1.-smoothstep(.001,.005,abs(length((uv-vec2(.031,.002))*vec2(.61,1.))-.016));
 float under=pouch*(1.-smoothstep(-.011,-.004,uv.y));
 float cheek=1.-smoothstep(.0007,.0041,abs(uv.x-.019+.39*(uv.y+.048)));
 float tuck=cheek*smoothstep(-.087,-.068,uv.y)*(1.-smoothstep(-.057,-.043,uv.y));
 float shade=1.-smoothstep(.004,.018,length((uv-vec2(.029,.006))*vec2(.554,1.)));
 base*=1.-front*(.188*under+.184*tuck+.265*shade);
`
const millwork=`
 // Longitudinal grain for warm wood, rougher enamel on the steel and
 // cool blue fabric panels. The long grain follows the panel axis.
 vec3 cell=floor(local*54.+.5)/54.;
 float wood=smoothstep(.019,.117,base.r-base.b)*smoothstep(.014,.084,base.g-base.b);
 vec2 axis=vPanel.z>vPanel.w?vPanel.xy:vPanel.yx;
 vec2 board=floor(axis*64.)/64.;
 float cloud=paint(cell*5.);
 float fiber=paint(vec3(board*vec2(4.,59.),cloud*1.3));
 float chips=fleck(cell*54.);
 vec2 rim=vPanel.zw-abs(vPanel.xy);
 float edge=(1.-smoothstep(.003,.018,min(rim.x,rim.y)))*smoothstep(.024,.092,min(vPanel.z,vPanel.w));
 float worn=clamp(edge*(.75+.78*chips+.47*cloud),0.,1.);
 float height=axis.x/max(.001,max(vPanel.z,vPanel.w));
 float vertical=step(vPanel.z,vPanel.w)*smoothstep(.24,.78,vPanel.w);
 base*=1.+.367*cloud+.146*chips+.43*fiber*wood+vertical*(.195*height-.077);
 base*=mix(vec3(1.),vec3(.907,.785,.69),wood);
 base=mix(base,base*1.35+vec3(.021,.016,.012),worn);
`
const wool=`
 vec3 cell=floor(local*51.+.5)/51.;
 float speck=fleck(cell*51.);
 float vein=paint(cell*vec3(1.8,7.,15.));
 float mineral=paint(cell*4.+vein*.51);
 float pore=paint(cell*vec3(5.,6.,31.));
 base*=1.+speck*.154+vein*.27+mineral*.41+pore*.155;
 base+=vec3(.021,.019,.017)*smoothstep(.473,.501,speck)*smoothstep(.15,.41,mineral);
`

export function material(mode){
 const m=new MeshLambertMaterial({vertexColors:true})
 const face=mode==='face',stripe=mode==='worsted',actor=face||stripe||mode==='people'
 const rug=mode==='rug',board=mode==='office'
 const channels=board?'varying vec4 vPanel;':''
 m.customProgramCacheKey=()=>mode
 m.onBeforeCompile=sh=>{
  const attrs=(actor?'attribute vec3 bindPoint;':'')+(board?'attribute vec4 panel;':'')
  const assign=(actor?'local=bindPoint;':'local=position;')+(board?'vPanel=panel;':'')
  sh.vertexShader=attrs+channels+'varying vec3 local;\n'+sh.vertexShader.replace('#include <begin_vertex>','#include <begin_vertex>\n'+assign)
  sh.fragmentShader=channels+pigment+sh.fragmentShader.replace('#include <shadowmap_pars_fragment>','#include <shadowmap_pars_fragment>\n#include <shadowmask_pars_fragment>')
  .replace('vec3 outgoingLight = reflectedLight.directDiffuse + reflectedLight.indirectDiffuse + totalEmissiveRadiance;',`
   vec3 base=diffuseColor.rgb;
   ${face?skin:actor?cloth:rug?wool:millwork}
   ${stripe?pinstripe:''}
   vec3 N=inverseTransformDirection(normal,viewMatrix);
   ${actor?`
   vec3 plane=inverseTransformDirection(normalize(cross(dFdx(vViewPosition),dFdy(vViewPosition))),viewMatrix);
   N=normalize(mix(N,plane,${face?'.325':'.52'}));`:''}
   float key=dot(N,normalize(vec3(.45,.87,.66)));
   float visibility=getShadowMask();
   float light=${actor?'.306+.817*max(-.218,key)':rug?'.86':'.231+.527*max(-.31,key)'};
   light*=mix(${rug?'.497':actor?'.86':'.551'},1.,visibility);
   vec3 tints=mix(vec3(.851,.931,1.),vec3(1.017,1.,.971),smoothstep(.32,.96,light));
   vec3 outgoingLight=base*light*tints;
   ${actor?`
    // Broad silvery rolls on dark wool, particularly over the shoulders.
    float gloss=pow(max(0.,dot(N,normalize(vec3(.25,.83,.68)))),7.);
    float cool=pow(max(0.,dot(N,normalize(vec3(-.79,.51,-.2)))),5.);
    ${face?`outgoingLight+=vec3(.082,.069,.052)*gloss*(1.+tone);`:`
    float suit=smoothstep(.002,.028,base.g)*(1.-smoothstep(.088,.186,base.r));
    outgoingLight+=vec3(.061,.069,.074)*(.23+.77*suit)
     *(.411+.589*visibility)*(gloss+.65*cool)*max(.07,.94+1.51*fold+.54*dye);
    `}
   `:rug?'outgoingLight*=mix(vec3(.69,.76,.856),vec3(.965,.99,1.),visibility);':''}
  `)
 }
 return m
}

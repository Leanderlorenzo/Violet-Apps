import * as T from 'three'
export { T }
export const { sin, cos, atan2, hypot, abs, min, max, floor, PI, sqrt, exp, round } = Math,
  TAU = PI * 2
export const clamp = (v, a = 0, b = 1) => min(b, max(a, v)),
  mix = (a, b, t) => a + (b - a) * t,
  damp = (a, b, s, dt) => mix(a, b, 1 - exp(-s * dt)),
  wrap = (a) => atan2(sin(a), cos(a))
export function rng(s) {
  return () => ((s = (Math.imul(1664525, s) + 1013904223) | 0) >>> 0) / 4294967296
}
export const tone = (c, t) =>
  (min(255, (c >> 16) * t) << 16) + (min(255, ((c >> 8) & 255) * t) << 8) + (min(255, (c & 255) * t) | 0)
export const pick = (r, list) => list[floor(r() * list.length)]
export function group(p) {
  let g = new T.Group()
  if (p) p.add(g)
  return g
}
export const feedbackScene = CROSSFIRE ? new T.Scene() : null
export const scene = new T.Scene(),
  camera = new T.PerspectiveCamera(22.4, 1, 0.5, 180)
const random = rng(986),
  size = 64,
  data = Uint8Array.from({ length: size ** 3 }, () => random() * 256)
const noise = new T.Data3DTexture(data, size, size, size)
noise.wrapS = noise.wrapT = noise.wrapR = T.RepeatWrapping
noise.format = T.RedFormat
noise.magFilter = noise.minFilter = T.LinearFilter
noise.needsUpdate = true
const vsh = `
attribute vec3 tint;
attribute float kind;
varying vec3 pos,base,obj;
varying vec2 st;
varying float mode;
void main(){
 vec4 p=modelMatrix*vec4(position,1.);
 pos=p.xyz;obj=position;base=tint;mode=kind;st=uv;
 gl_Position=projectionMatrix*viewMatrix*p;
}`
const fsh = `
precision highp sampler3D;
varying vec3 pos,base,obj;
varying vec2 st;
varying float mode;
uniform sampler3D salt;
uniform highp sampler2DShadow depth;
uniform mat4 lightVP;
uniform float time,brake;
${CROSSFIRE ? '#define ACTION_LIGHTS' : ''}
#ifdef ACTION_LIGHTS
uniform vec4 flare,strike,blast,reply,pool[1];
uniform vec3 overhead[1];
#endif
#ifdef CUTAWAY
uniform sampler2D streetView;
uniform float cover;
#endif
uniform vec4 cars[14],vehicleLight[14],sources[24];
uniform vec3 glow[24];
uniform int activeLamps,vehicles;
uniform vec4 feet[18];
uniform vec3 patrol[4];
#ifdef ACTION_LIGHTS
vec2 beacon(float p){
  float rhythm=sin(p*1.72);
  float second=sin(4.95*p-.37);
  vec2 main=smoothstep(vec2(.027),vec2(.78),vec2(rhythm,-rhythm));
  return .066+main*(.5+.54*smoothstep(-.63,.59,second));
}
#endif
float n(vec3 p){return texture(salt,p/64.).r-.5;}
float sq(float a){return a*a;}
float occlusion(vec3 p,vec3 normal){
 vec4 q=lightVP*vec4(p+normal*.024,1.);
 vec3 v=q.xyz/q.w*.5+.5;
 if(q.w<.01||max(abs(v.x-.5),abs(v.y-.5))>.492)return 1.;
 float a=0.;
 for(int i=0;i<9;i++){
   vec2 d=vec2(i%3-1,i/3-1);
   a+=texture(depth,vec3(v.xy+d*.00132,v.z-.000288))*(i==4?2.:1.);
 }
 return a*.1;
}
void main(){
 int k=int(mode+.5);
 vec3 normal=normalize(cross(dFdx(pos),dFdy(pos)));
 vec3 eye=normalize(cameraPosition-pos);

 float up=max(0.,normal.y);
 vec3 c=base;
 float ao=1.;

 vec3 refl=reflect(-eye,normal);
 float sky=smoothstep(.05,.8,refl.y+.09*refl.x);
 float fres=pow(max(0.,1.-abs(dot(normal,eye))),3.);
 float cloud=n(pos*.65)*.105+n(pos*2.)*.06+n(pos*5.2)*.048;
 float grit=n(pos*25.)*.055;
 if(k==1 || k==2 || k==9){
  float dirt=n(pos*.32)*.082+n(pos*1.2)*.052+n(pos*4.1)*.038+n(pos*10.)*.029+grit*.53;
  c+=dirt*1.58+vec3(.035,.018,.012)*n(pos*.42+1.3);
  if(k==2){
   vec2 a=st/vec2(1.42,1.42);
   vec2 b=abs(fract(a+.5)-.5);
   vec2 s=smoothstep(vec2(.002),vec2(.009)+fwidth(a)*.45,b);
   float tile=n(vec3(floor(a)*4.,0.));
   c*=.62+.38*s.x*s.y+tile*.168;
   vec2 bevel=fract(a);
   float joint=min(bevel.x,bevel.y);
   c+=.042*smoothstep(.004,.014,joint)*(1.-smoothstep(.015,.042,joint));
   c+=vec3(.013,.016,-.016)*n(pos*.62)+.027*n(pos*7.31);
   c*=.957+.043*smoothstep(.0,.025,min(b.x,b.y));
   c*=.82+.18*smoothstep(0.,.29,st.y);
   c*=1.-.34*smoothstep(3.2,4.85,st.y);
  }else if(k==1){
   vec2 a=abs(fract(st/vec2(3.3,5.8)+.5)-.5);
   float track=abs(a.x-.24);
   float tar=n(pos*vec3(4.,1.,4.));
   float slab=n(vec3(floor(st/vec2(3.3,5.8)),2.));
   float seam=smoothstep(.001,.009+fwidth(st.x)*.082,min(a.x,a.y)+tar*.005);
   float rut=1.-smoothstep(.013,.11,track+tar*.03);
   c*=.998-.069*rut+.124*slab;
   c*=.867+.133*seam;
   c+=vec3(.056,.026,-.007)*slab+.038*n(pos*13.)+.026*tar;

  }else {
   float wear=n(pos*7.3)+n(pos*18.)*.73;
   c=mix(c,vec3(.42,.40,.38),.05+smoothstep(.18,.5,wear)*.55);
  }
 }else if(k==3 || k==4 || k==8){
  // Paint, glass and chrome pick up a changing band of sky and the dark roof line.
  vec3 envPt=pos*.21+refl*vec3(6.4,2.7,6.4);
  float blocks=n(vec3(envPt.x,1.,envPt.z));
  float cloudline=smoothstep(.08,.36,refl.y+blocks*.5);
  vec3 env=mix(vec3(.083,.077,.082),vec3(.673,.735,.796),cloudline);
  env+=n(envPt*.72)*.126+.082*smoothstep(.65,1.,refl.y);

  float sweep=pow(max(0.,1.-abs(refl.y-.63+blocks*.31)),9.);
  if(k==3){
    c=mix(c,env,.038+fres*.295+sky*.037);
    c+=n(obj*4.3)*.025+(.012+.062*sweep)*up;
    c+=vec3(.127,.114,.108)*smoothstep(.73,.82,abs(obj.x))*(1.-smoothstep(.84,.97,abs(obj.x)))*smoothstep(.6,1.,up);
    c*=.71+.265*smoothstep(.23,.91,obj.y);
    c+=vec3(.053,.044,.038)*smoothstep(.4,.96,abs(obj.x))*smoothstep(.69,.88,obj.y);
    c-=.098*(1.-smoothstep(.36,.72,obj.y))*(1.-up);
  }
  if(k==4){
    c=mix(c,env,.15+.122*sky+fres*.211)+.073*sweep;
    c+=vec3(.034,.052,.07)*(.88+blocks);
  }
  if(k==8){c=mix(c,env,.64)+.15*sweep;}
 }else if(k==21){
   float street=n(vec3(obj.x*.91,0.,refl.x*2.33))+n(refl*3.53)*.771;
   c+=vec3(.071,.069,.074)+.103*street+.022*n(obj*vec3(41.,1.,1.));
   c+=vec3(.046,.038,.022)*smoothstep(.31,.92,obj.y)*(1.-smoothstep(1.3,1.8,obj.y));
   c+=.081*smoothstep(-.36,.81,refl.y);
   c+=vec3(.049,.056,.065)*smoothstep(.23,.6,n(vec3(obj.x*1.36,refl.y,obj.y*.4))+.26);
   c+=vec3(.123,.092,.046)*smoothstep(.24,.39,street)*smoothstep(1.7,2.6,obj.y);
   c*=.697+.336*smoothstep(.36,1.47,obj.y);
 }else if(k==5){
  float stains=n(pos*vec3(3.4,.248,3.4));
  c+=cloud*1.37+grit*.89+vec3(.079,.068,.051)*stains;
  c*=.652+.348*smoothstep(.12,1.68,pos.y+stains*.53);
  c+=vec3(.038,.012,-.022)*n(pos*.89);
 }else if(k==6){
  c+=n(obj*3.)*.16+n(obj*11.)*.245+n(obj*33.)*.151;
  c+=vec3(.065,.061,.022)*up;
 }else if(k==22){
   float groove=fract(obj.y*7.45+n(obj*5.)*.231);
   c*=.72+.311*smoothstep(.0,.24,groove)+.108*smoothstep(.83,.97,groove);
   c+=n(obj*vec3(23.,2.4,21.))*.135;
   c*=.64+.36*smoothstep(.13,.88,obj.y);
 }else if(k==23){
   float rib=fract(st.x*.8333);
   c+=cloud+grit+vec3(.043,.021,-.005)*n(pos*.924);
   c*=.91+.09*smoothstep(.003,.025,rib);
 }else if(k==26){
   float tar=fract((obj.z+.023)*.912);
   c+=cloud*1.255+grit*.721+n(vec3(floor(obj.z*.912),.0,.0))*.073;
   c*=.835+.165*smoothstep(.0,.034,min(tar,1.-tar));
   c*=.69+.31*smoothstep(.1,.83,min(-obj.z,8.+obj.z));
 }else if(k==14){c+=n(pos*vec3(1.,2.,5.)+time*.8)*.08+sky*.075;}
 else if((k>=17 && k<=20)||k==24||k==25){
  // Material details follow the joint in local space, including on the moving sleeves.
  vec3 P=floor(obj*84.+.5)/84.;
  float clothNoise=n(P*vec3(24.,18.,23.))*.149+n(P*52.)*.089+n(P*91.)*.053;
  float shoulder=pow(max(0.,dot(normal,normalize(vec3(.81,.68,-.46)))),4.);
  float rim=pow(max(0.,1.-abs(dot(normal,eye))),2.);
  if(k==17||k==24||k==25){
   float fold=n(P*vec3(34.,8.,36.));
   float weave=n(P*vec3(9.,52.,11.)+fold*.59);
   c=c*(1.01+.408*clothNoise+fold*.217+weave*.205)+clothNoise*.321;
   c+=vec3(.044,.052,.062)*(up+.77*shoulder)+vec3(.058,.063,.072)*rim;
   c*=1.02;
   if(k==24){
     // The weave follows the animated chest and both pieces of each sleeve.
     vec2 warp=vec2(obj.x+obj.z*.855,obj.y)*12.5+vec2(fold*.036,weave*.028);
     vec2 f=abs(fract(warp)-.5);
     vec2 band=1.-smoothstep(vec2(.06),vec2(.164),f);
     float fade=1.-smoothstep(.27,.8,max(fwidth(warp.x),fwidth(warp.y)));
     c*=1.-.308*(band.x+band.y)*fade;
     c+=vec3(.138,.094,.056)*fade*(smoothstep(.421,.469,f.x)+smoothstep(.4,.464,f.y));
   }
   if(k==25) {
     c+=vec3(.087,.091,.102)*fres;
     c+=vec3(.023,.029,.036)*sky;
   }
  }else if(k==18){
    c+=clothNoise*.224+vec3(.081,.028,.004)*(.49-up);
    c+=vec3(.057,.045,.027)*max(shoulder,.6*up);
  }else if(k==19){
    float lock=n(P*vec3(75.,9.,62.))+n(P*vec3(47.,7.,49.))*.66;
    c=c*(.927+.38*lock)+clothNoise*.157;
    c+=vec3(.128,.108,.092)*(.63*up+shoulder*.46+rim*.57)*(.84+.65*lock);
  }else c+=clothNoise*.218+.081*sky+.066*shoulder;
 }
 else c+=n(obj*9.)*.02;
 // Distant city spill supplies the faint fill. All direct lighting comes
 // from fixtures, shopfronts, vehicles and the two rotating bars.
 bool street=k==1||k==2||k==9||k==23;
 bool actor=(k>=17&&k<=20)||k==24||k==25;
 bool enamel=k==3||k==4||k==8||k==27;
 vec3 ambient=vec3(.071,.088,.143)+vec3(.051,.059,.089)*up;
 vec3 flood=vec3(0.), highlight=vec3(0.);
 vec2 shadowOffset=vec2(0.);
 float strength=0.;
 float gloss=k==4?.68:k==8?.77:k==3||k==27?.37:k==21||k==35?.38:k==1?.212:street?.056:actor?.034:.018;
 float rough=k==1||k==9?clamp(.73+cloud*3.7+grit*4.,.21,1.19):1.;
 for(int i=0;i<24;i++){
   if(i>=activeLamps)break;
   vec3 delta=sources[i].xyz-pos;
   float d2=dot(delta,delta);
   float radius=sources[i].w;
   if(d2>=radius*radius) continue;
   vec3 L=delta*inversesqrt(d2+.00001);
   bool high=radius>9.;
   float incident=dot(L,normal);
   float cone=high?smoothstep(.035,.652,L.y):.43+.57*smoothstep(-.85,.58,L.y);
   if(k==6||k==22)cone=max(.241,cone);
   float lamp=cone*sq(1.-d2/sq(radius))*(1.-d2/sq(radius))*(high?1.503/(.476+.034*d2):1.23/(.94+.083*d2));
   vec3 power=glow[i]*lamp;
   float alignment=max(0.,dot(refl,L));
   float glint=enamel?pow(alignment,22.):pow(alignment,9.);
   float diffuse=actor?.27+.73*max(incident,0.):.11+.89*max(incident,0.);
   if(street||pos.y<.32){
     vec2 projection=delta.xz*min(.69,1./max(.25,delta.y));
     shadowOffset+=projection*power.g;
     strength+=power.g;
   }
   flood+=power*diffuse;
   highlight+=power*(glint+.035*fres)*gloss*rough;
 }
 shadowOffset=shadowOffset/max(.15,strength);
 shadowOffset*=min(1.,1.2/max(.01,length(shadowOffset)));
 float carShadow=1.;
 // Paired low beams. The player pair tests the depth of the street ahead.
 for(int i=0;i<14;i++){
   if(i>=vehicles) break;
   vec2 v=pos.xz-cars[i].xy;
   if(dot(v,v)>400.)continue;
   vec2 e=cars[i].zw;
   vec2 ax=vec2(e.y,-e.x);
   vec2 b=vec2(dot(v,e),dot(v,ax));
   vec4 spec=vehicleLight[i];
   if(pos.y<.33) {
     vec2 dist=abs(b)-vec2(.815,spec.x-.397);
     float d=length(max(vec2(0.),dist));
     ao*=.203+.797*smoothstep(.002,.558,d);
     vec2 offset=vec2(dot(shadowOffset,e),dot(shadowOffset,ax))*.86;
     float shade=length(max(vec2(0.),abs(b+offset)-vec2(.83,spec.x-.28)));
     carShadow*=.37+.63*smoothstep(0.,.761,shade);
   }
   if(spec.y<=.01||pos.y>4.3)continue;
   float along=b.y-spec.x;
   float height=pos.y-spec.z;
   float flank=abs(b.x);
   if(along>.056 && along<16.82 && flank<1.575+.556*along) {
     float side=flank-(.612+along*.042);
     float wide=side/(.316+.250*along);
     float splay=side/(.621+.351*along);
     float cutoff=height-.664+(.082-spec.w)*along;
     float low=1.-smoothstep(.057,.237+.098*along,cutoff);
     float hot=exp2(-sq(wide)*2.27);
     float soft=exp2(-sq(splay)*1.83);
     float throwLight=(.581*hot+.49*soft)*low;
     throwLight*=smoothstep(.07,1.544,along+.032)*(1.-smoothstep(7.66,16.82,along))/(.88+.011*along*along);
     vec3 toward=normalize(vec3(-ax.x*along-e.x*side*sign(b.x),.63-height,-ax.y*along-e.y*side*sign(b.x)));
     float facing=.175+.825*max(0.,dot(normal,toward));
     float surface=street?(.705+.295*up):facing;
     if(i==0 && throwLight>.002)throwLight*=.076+.924*occlusion(pos,normal);
     vec3 color=i==0?vec3(1.,.94,.847):vec3(.824,.896,1.);
     float power=(i==0?.815:.661)*spec.y*throwLight;
     flood+=color*power*surface;
     highlight+=color*power*(.047+gloss*pow(max(0.,dot(refl,toward)),8.)*.859)*rough;
     if(street) {
       float close=exp2(-sq(side/(.157+.15*along))*2.12-along*.62);
       highlight+=color*spec.y*close*.385*rough;
     }
   }else if(b.y< -spec.x && flank<3.74){
     float trail=-b.y-spec.x;
     // Weight over the front axle signals a braking cruiser.
     float stop=smoothstep(.008,.022,-spec.w);
     vec3 tail=vec3(1.,.028,.007)*(i==0?1.134+brake*1.023:.691+stop*.84)*spec.y;
     float pool=exp2(-sq((flank-.641)/(.46+trail*.408))-trail*.992-abs(height-.21)*1.41);
     flood+=tail*pool;
     highlight+=tail*pool*rough*.389;
   }
 }
 if(street){
   float d=10.,s=10.;
   vec2 point=pos.xz+shadowOffset*.54;
   for(int i=0;i<18;i++){
     vec4 a=pos.xzxz-feet[i];
     vec4 o=point.xyxy-feet[i];
     d=min(d,min(dot(a.xy,a.xy),dot(a.zw,a.zw)));
     s=min(s,min(dot(o.xy,o.xy),dot(o.zw,o.zw)));
   }
   ao*=.309+.384*smoothstep(0.,.031,d)+.307*smoothstep(.0,.179,d);
   carShadow*=.42+.58*smoothstep(.012,.32,s);
 }
 flood*=carShadow;
 for(int i=0;i<4;i++){
   vec3 v=pos-patrol[i];
   float m=dot(v,v);
   if(m>116.) continue;
   float phase=time*6.21+float(i)*1.32;
   vec2 axis=vec2(cos(phase),sin(phase));
   float sweep=dot(axis,v.xz)*inversesqrt(dot(v.xz,v.xz)+.081);
   float flash=.19+.81*smoothstep(-.77,.83,sin(phase*2.));
   vec3 red=vec3(1.,.017,.024)*(.297+.703*flash);
   vec3 blue=vec3(.032,.155,1.)*(1.-.673*flash);
   vec3 col=red*(.37+1.47*pow(max(0.,sweep),8.))+blue*(.415+1.59*pow(max(0.,-sweep),8.));
   float pulse=sq(1.-m/116.)*6.23/(m+4.2);
   vec3 L=-v*inversesqrt(m+.00001);
   float cone=.27+.73*max(0.,dot(L,normal));
   #ifdef ACTION_LIGHTS
   vec2 lamps=beacon(phase);
   vec3 ruby=vec3(1.,.023,.075)*lamps.x;
   vec3 marine=vec3(.044,.254,1.19)*lamps.y;
   float glint=pow(abs(sweep),12.);
   col=(ruby+marine)*(.79+glint*2.42);
   pulse*=1.24;
   if(street){
     float rail=pow(max(0.,dot(L,refl)),6.);
     highlight+=(ruby+marine)*pulse*(.056+rail*.69)*(.86+grit);
   }
   #endif
   flood+=col*pulse*cone;
   highlight+=col*pulse*(.235+.84*gloss*pow(max(0.,dot(L,refl)),8.))*rough;
 }
 if(k==27)c=base+vec3(.021,.018,.019);
 if(actor){
   ambient+=vec3(.081,.077,.085);
   highlight+=vec3(.038,.047,.071)*fres;
   if(distance(pos.xz,cars[0].xy)<1.082)ambient+=vec3(.365,.239,.156);
 }
 if(enamel){
   ambient+=vec3(.056,.058,.083);
   float player=1.-smoothstep(2.77,2.856,distance(pos.xz,cars[0].xy));
   ambient+=vec3(.269,.121,.097)*player;
   highlight+=vec3(.05,.064,.122)*(.287+fres)*sky;
 }
 if(k==9)ambient+=.09;
 if(k==6)ambient+=vec3(.046,.077,.076);
 #ifdef ACTION_LIGHTS
 if(pool[0].w>.001){
    for(int a=0;a<1;a++){
      vec4 foot=pool[a];
      if(foot.w<.01)break;
      vec3 src=overhead[a];
      if(pos.y>foot.z-0.025)continue;
      float spread=clamp(1.-pos.y/foot.z,0.,1.);
      vec2 path=mix(src.xz,foot.xy,spread);
      vec2 delta=pos.xz-path;
      float r2=dot(delta,delta)/sq(.159+spread*3.56);
      if(r2>1.11)continue;
      vec3 skyBeam=normalize(src-pos);
      float spot=(1.-smoothstep(.55,1.11,r2))*(.7+.42*(1.-r2))*foot.w;
      float top=.18+.82*max(0.,dot(normal,skyBeam));
      flood+=vec3(.86,.972,1.08)*spot*top;
      highlight+=vec3(.09,.1,.126)*spot*(top+2.4*gloss*pow(max(0.,dot(skyBeam,refl)),9.));
    }
 }
 if(pos.y>6.9 && k==3)ambient+=vec3(.25,.278,.318);
 if(blast.w>.002){
    vec3 r=blast.xyz-pos;
    float rad=dot(r,r);
    vec3 flame=vec3(4.2,1.74,.446)*blast.w*(.38+.62*max(0.,dot(normal,r)*inversesqrt(.1+rad)))*max(0.,1.-rad*.012)/(1.+rad*.148);
    flood+=flame;highlight+=flame*(.084+.168*gloss);
 }
 if(reply.w>.001){
   vec3 r=reply.xyz-pos;float d2=dot(r,r);
   flood+=vec3(2.61,1.81,.931)*reply.w*max(0.,1.-d2*.054)/(1.+d2*.69);
 }
 if(flare.w+strike.w>.001){
   vec3 path=flare.xyz-pos, metal=strike.xyz-pos;
   float d2=dot(path,path),a2=dot(metal,metal);
   float warm=flare.w*max(0.,1.-d2*.039)*(.38+.74*max(0.,dot(normal,path)*inversesqrt(.03+d2)))/(.617+d2*.49);
   float hot=strike.w*max(0.,1.-a2*.23)/(.24+a2*2.6);
   flood+=vec3(2.45,1.41,.627)*warm+vec3(1.6,1.37,.84)*hot;
   highlight+=vec3(1.,.63,.28)*warm*(.049+.21*gloss)+vec3(.53,.32,.18)*hot;
 }
 #endif
 vec3 pigment=c;
 if(street)flood*=k==2?.861:.771;
 c=(max(vec3(.009),pigment)*(ambient+flood)+highlight)*ao;
 float peak=max(c.r,max(c.g,c.b));
 if(peak>.557)c*=(.557+.362*(1.-exp(-2.73*(peak-.557))))/peak;
 float emissive=0.;
 #ifdef ACTION_LIGHTS
 if(k==40||k==41||k==42){
    c=base*(k==41?1.04:1.31);
    emissive=k==42?.13:(k==40?.96:.58);
 }
 #endif
 if(k==7||k==30){c=base*1.31;emissive=.85;}
 if(k==31||k==39){
    float lit=smoothstep(5.63,6.112,pos.y);
    c=mix(c,vec3(1.3,1.036,.555),lit);if(k==39)c=mix(c,vec3(.68,.856,1.14),lit);emissive=lit;
 }
 if(k==10||k==11){
   // Each bar is in phase with its own reflection on walls and asphalt.
   float phase=time*6.21;
   for(int i=0;i<4;i++){
     vec2 d=pos.xz-patrol[i].xz;
     if(dot(d,d)<1.39){ phase+=float(i)*1.32; break; }
   }
   float flash=.5+.5*sin(phase*2.);
   float on=mix(.086,1.,smoothstep(.075,.84,k==10?flash:1.-flash));
   c=base*(.183+on*1.02)+vec3(.258,.225,.261)*on;
   emissive=on;
   #ifdef ACTION_LIGHTS
    vec2 bars=beacon(phase);
    float v=k==10?bars.x:bars.y;
    vec3 glass=k==10?vec3(1.,.023,.066):vec3(.041,.315,1.);
    float specular=1.-smoothstep(.016,.117,abs(obj.z));
    c=glass*(.28+v*1.29)+vec3(.46,.54,.59)*v*v*(.69+.82*specular);
    emissive=v;
   #endif
 }
 if(k==12||k==29){
    float stop=k==12?brake:0.;
    c=vec3(.986,.041,.016)+stop*vec3(.55,.267,.105);
    emissive=.99;
 }
 if(k==28){c=vec3(1.379,1.152,.876);emissive=1.;}
 if(k==16){
   float on=step(.5,fract(time*.086+st.x));
   c=base*(.115+1.862*on);emissive=on;
 }
 if(k==32||k==33||k==34){
   float blind=fract(obj.y*7.9);
   float across=abs(normal.x)>.65?obj.z:obj.x;
   float shade=.62+.264*smoothstep(.07,.271,blind)+.143*n(vec3(across*8.,0.,.342));
   float top=fract((obj.y-4.351)/2.956);
   float interior=(.58+.425*smoothstep(.16,.76,top))*(.85+.247*n(obj*vec3(1.42,.61,1.45)));
   vec3 spill=k==32?vec3(1.15,.752,.414):vec3(.455,.678,.906);
   c+=k==34?vec3(.016,.021,.049):spill*shade*interior;
   emissive=k==34?0.:.118;
 }
 if(k==21||k==35){
    float blind=fract(obj.y*8.7);
    float shop=(.39+.37*smoothstep(.64,2.67,obj.y)+.104*smoothstep(.05,.15,blind)+.23*n(obj*vec3(3.1,.875,3.1)));
    vec3 tint=k==21?vec3(1.,.641,.341):vec3(.338,.622,.809);
    c+=shop*tint*.635;
    c+=tint*.42*smoothstep(2.54,2.653,obj.y);
    emissive=.079;
 }
 if(k==36||k==37){c=vec3(k==37?1.42:1.);emissive=k==37?.687:.242;}
 if(k==38){c=base*.812+vec3(.043,.017,.009);emissive=.072;}
 c=max(vec3(.009,.012,.024),c);
 #ifdef CUTAWAY
 vec4 ground=texelFetch(streetView,ivec2(gl_FragCoord.xy),0);
 c=mix(ground.rgb,c,cover);
 emissive=mix(ground.a,emissive,cover);
 #endif
 gl_FragColor=vec4(c,emissive);
}`
export const uni = {
  blast: { value: new T.Vector4(0, 0, 0, 0) },
  reply: { value: new T.Vector4(0, 0, 0, 0) },
  pool: { value: [new T.Vector4(0, 0, 0, 0)] },
  overhead: { value: [new T.Vector3()] },
  flare: { value: new T.Vector4(0, 0, 0, 0) },
  strike: { value: new T.Vector4(0, 0, 0, 0) },
  salt: { value: noise },
  sources: { value: Array.from({ length: 24 }, () => new T.Vector4()) },
  glow: { value: Array.from({ length: 24 }, () => new T.Vector3()) },
  activeLamps: { value: 0 },
  vehicleLight: { value: Array.from({ length: 14 }, () => new T.Vector4()) },
  vehicles: { value: 0 },
  depth: { value: null },
  time: { value: 0 },
  lightVP: { value: new T.Matrix4() },
  brake: { value: 0 },
  cars: { value: Array.from({ length: 14 }, () => new T.Vector4(1e6, 0, 1, 0)) },
  feet: { value: Array.from({ length: 18 }, () => new T.Vector4(1e6, 0, 1e6, 0)) },
  patrol: { value: Array.from({ length: 4 }, () => new T.Vector3(1e6, 0, 0)) },
}
const mat = new T.ShaderMaterial({
  uniforms: uni,
  vertexShader: vsh,
  fragmentShader: fsh,
  side: T.DoubleSide,
})
// Keep the depth buffer active during the reveal. The front surface blends against
// the original street once, so windows, walls and furniture never accumulate opacity.
const coverMaterials = [],
  streetView = { value: null }
let reveals = 0
export function beginCover() {
  reveals = 0
}
export function coverage(object, opacity) {
  let level = round(clamp(opacity) * 100)
  if (level > 0 && level < 100) reveals++
  if (object.userData.cover === level) return
  object.userData.cover = level
  let layer = level === 100 ? 0 : level === 0 ? 2 : 1
  const material =
    layer !== 1
      ? mat
      : (coverMaterials[level] ??= new T.ShaderMaterial({
          uniforms: { ...uni, streetView, cover: { value: level / 100 } },
          defines: { CUTAWAY: 1 },
          vertexShader: vsh,
          fragmentShader: fsh,
          side: T.DoubleSide,
        }))
  object.traverse((m) => {
    if (m.isMesh) {
      m.layers.set(layer)
      m.material = material
    }
  })
}
export function mesh(geo, parent, material = mat) {
  let o = new T.Mesh(geo, material)
  if (parent) parent.add(o)
  return o
}
export class Build {
  constructor() {
    this.a = []
    this.ii = []
    this.origin()
  }
  origin(x = 0, y = 0, z = 0, c = 1, s = 0) {
    this.x = x
    this.y = y
    this.z = z
    this.c = c
    this.s = s
    return this
  }
  pt(p, color, k = 0, u = p[0], v = p[2], f = 1) {
    let [x, y, z] = p
    this.a.push(
      this.x + this.c * x - this.s * z,
      this.y + y,
      this.z + this.s * x + this.c * z,
      ((color >> 16) * f) / 255,
      (((color >> 8) & 255) * f) / 255,
      ((color & 255) * f) / 255,
      k,
      u,
      v,
    )
  }
  q(a, b, c, d, C, k = 0, f = 1, g = 1) {
    let i = this.a.length / 9
    this.pt(a, C, k, a[3], a[4], f)
    this.pt(b, C, k, b[3], b[4], f)
    this.pt(c, C, k, c[3], c[4], g)
    this.pt(d, C, k, d[3], d[4], g)
    this.ii.push(i, i + 1, i + 2, i, i + 2, i + 3)
    return this
  }
  tri(a, b, c, C, k = 0) {
    let i = this.a.length / 9
    this.pt(a, C, k)
    this.pt(b, C, k)
    this.pt(c, C, k)
    this.ii.push(i, i + 1, i + 2)
    return this
  }
  box(x, y, z, w, h, l, C, k = 0) {
    let a = x - w / 2,
      b = x + w / 2,
      d = y - h / 2,
      e = y + h / 2,
      f = z - l / 2,
      g = z + l / 2,
      i = this.a.length / 9
    for (let Y of [d, e])
      for (let Z of [f, g]) for (let X of [a, b]) this.pt([X, Y, Z], C, k, X, Z, Y == d ? 0.91 : 1)
    this.ii.push(
      i,
      i + 1,
      i + 5,
      i,
      i + 5,
      i + 4,
      i + 2,
      i + 3,
      i + 7,
      i + 2,
      i + 7,
      i + 6,
      i,
      i + 2,
      i + 6,
      i,
      i + 6,
      i + 4,
      i + 1,
      i + 3,
      i + 7,
      i + 1,
      i + 7,
      i + 5,
      i + 4,
      i + 5,
      i + 7,
      i + 4,
      i + 7,
      i + 6,
      i,
      i + 1,
      i + 3,
      i,
      i + 3,
      i + 2,
    )
    return this
  }
  tube(a, b, r, R, C, k = 0, N = 7, aspect = 1) {
    let x = b[0] - a[0],
      y = b[1] - a[1],
      z = b[2] - a[2],
      len = hypot(x, y, z) || 1
    x /= len
    y /= len
    z /= len
    let m = hypot(x, z),
      u = m > 1e-6 ? z / m : 1,
      w = m > 1e-6 ? -x / m : 0
    let i = this.a.length / 9
    for (let j = 0; j < N; j++) {
      let o = (TAU * (j + 0.5)) / N,
        U = cos(o),
        V = sin(o) * aspect,
        dx = u * U + y * w * V,
        dy = (z * u - x * w) * V,
        dz = w * U - y * u * V
      this.pt([a[0] + dx * r, a[1] + dy * r, a[2] + dz * r], C, k, 0, 0, 0.92)
      this.pt([b[0] + dx * R, b[1] + dy * R, b[2] + dz * R], C, k)
      let p = i + 2 * j,
        q = i + 2 * ((j + 1) % N)
      this.ii.push(p, p + 1, q, p + 1, q, q + 1)
      if (j > 0 && j < N - 1) this.ii.push(i, p, q, i + 1, p + 1, q + 1)
    }
    return this
  }
  geo() {
    let g = new T.BufferGeometry(),
      v = new T.InterleavedBuffer(new Float32Array(this.a), 9)
    for (let [name, n, start] of [
      ['position', 3, 0],
      ['tint', 3, 3],
      ['kind', 1, 6],
      ['uv', 2, 7],
    ])
      g.setAttribute(name, new T.InterleavedBufferAttribute(v, n, start))
    g.setIndex(this.ii)
    g.computeBoundingSphere()
    return g
  }
  done(parent) {
    return mesh(this.geo(), parent)
  }
}
export const mobile =
  matchMedia('(pointer:coarse)').matches ||
  (navigator.maxTouchPoints > 0 && Math.min(screen.width, screen.height) < 1024)
export function setup(canvas) {
  document.documentElement.classList.toggle('upright', !mobile)
  const renderer = new T.WebGLRenderer({
    canvas,
    powerPreference: 'high-performance',
    alpha: false,
    antialias: false,
    preserveDrawingBuffer: DEBUG && location.hash === '#capture',
  })
  renderer.autoClear = true
  renderer.setClearColor(0x050811, 0)
  const sw = mobile ? 560 : 896,
    sh = mobile ? 320 : 512
  const shadow = new T.WebGLRenderTarget(sw, sh),
    beam = new T.PerspectiveCamera(64, 896 / 512, 0.163, 20)
  beam.layers.enable(1)
  beam.layers.enable(2)
  camera.layers.enable(3)
  shadow.depthTexture = new T.DepthTexture(sw, sh)
  shadow.depthTexture.compareFunction = T.LessEqualCompare
  shadow.depthTexture.magFilter = shadow.depthTexture.minFilter = T.LinearFilter
  uni.depth.value = shadow.depthTexture
  const flat = new T.MeshBasicMaterial({ side: T.DoubleSide, colorWrite: false })
  const frame = new T.WebGLRenderTarget(2, 2, { depthTexture: new T.DepthTexture(2, 2) })
  const postScene = new T.Scene(),
    postCam = new T.OrthographicCamera(-1, 1, 1, -1, 0, 2)
  const post = new T.ShaderMaterial({
    defines: { SAMPLES: mobile ? 4 : 6 },
    uniforms: {
      pic: { value: frame.texture },
      tight: { value: null },
      broad: { value: null },
      zbuf: { value: frame.depthTexture },
      px: { value: new T.Vector2() },
      time: uni.time,
      impact: { value: 0 },
    },
    vertexShader: `
 varying vec2 v;void main(){v=uv;gl_Position=vec4(position.xy,0.,1.);}`,
    fragmentShader: `
 varying vec2 v;
 uniform sampler2D pic,zbuf,tight,broad;
 uniform vec2 px;
 uniform float time,impact;
 float z(vec2 t){return 90./(180.-texture2D(zbuf,t).r*179.5);}
 void main(){
 float d=z(v);
 vec3 c=texture2D(pic,v).rgb;
 float ao=0.;vec3 edge=vec3(0.);
 float phase=fract(52.982*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))));
 for(int i=0;i<SAMPLES;i++){
  float a=3.14159*(float(i)+phase)/float(SAMPLES);
  vec2 t=vec2(cos(a),sin(a))*px*(2.+float(i)*1.78);
  float l=d-z(v+t),r=d-z(v-t);
  ao+=smoothstep(.025,.18,min(l+r,1.8))*(1.-smoothstep(.12,1.85,max(abs(l),abs(r))));
  edge+=texture2D(pic,v+t*.167).rgb+texture2D(pic,v-t*.167).rgb;
 }
 c=mix(c,edge/(2.*float(SAMPLES)),.729);
 c*=1.-ao*.312/float(SAMPLES);
 c=1.058*c-.017;
 vec3 halo=texture2D(tight,v).rgb*.786+texture2D(broad,v).rgb*.965;
 c+=halo*(1.-min(vec3(.86),c));
 ${
   CROSSFIRE
     ? `// Directional halation from just the saturated beacon colors.
 vec3 band=vec3(0.);
 for(int i=1;i<=4;i++){
   vec2 offset=vec2((float(i)*float(i)*1.91+3.)*px.x,0.);
   vec3 colored=texture2D(tight,v+offset).rgb+texture2D(tight,v-offset).rgb;
   band+=max(colored-vec3(colored.g*1.36+.097),0.)/(float(i)+.75);
 }
 c+=band*vec3(.243,.037,.325)*(1.-min(c,vec3(.85)));`
     : ''
 }

 c=mix(c,vec3(dot(c,vec3(.29,.56,.15))),.078);
 c*=vec3(.994,.993,1.003);
 c*=1.012-.37*dot(v-.5,v-.5);
 c+=vec3(.006,.007,.012)+(phase-.5)*.013;
 c+=vec3(.165,.025,0.)*impact*dot(v-.5,v-.5);
 gl_FragColor=vec4(c,1.);
 }`,
  })
  mesh(new T.PlaneGeometry(2, 2), postScene, post)
  // Filter the visible luminous parts of the rendered geometry at two spatial scales.
  // Using the resolved frame keeps glows behind walls or fading with a reveal.
  const luminous = new T.Scene()
  const targets = Array.from({ length: 4 }, () => new T.WebGLRenderTarget(2, 2, { depthBuffer: false }))
  const blur = new T.ShaderMaterial({
    depthWrite: false,
    depthTest: false,
    vertexShader: post.vertexShader,
    uniforms: {
      img: { value: frame.texture },
      stepUV: { value: new T.Vector2() },
      extract: { value: true },
    },
    fragmentShader: `
      varying vec2 v;
      uniform sampler2D img;
      uniform vec2 stepUV;
      uniform bool extract;
      vec3 threshold(vec2 uv){
        vec4 x=texture2D(img,uv);
        float light=max(x.r,max(x.g,x.b));
        return x.rgb*(x.a*1.44+.029*smoothstep(.6,.95,light));
      }
      void main(){
        vec2 u=stepUV;
        vec3 g;
        if(extract){
          g=.25*(threshold(v-u)+threshold(v+u)+threshold(v+vec2(-u.x,u.y))+threshold(v+vec2(u.x,-u.y)));
        }else{
          g=texture2D(img,v).rgb*.19648;
          g+=(texture2D(img,v+u*1.412).rgb+texture2D(img,v-u*1.412).rgb)*.29691;
          g+=(texture2D(img,v+u*3.294).rgb+texture2D(img,v-u*3.294).rgb)*.09447;
          g+=(texture2D(img,v+u*5.176).rgb+texture2D(img,v-u*5.176).rgb)*.01038;
        }
        gl_FragColor=vec4(g,1.);
      }`,
  })
  mesh(new T.PlaneGeometry(2, 2), luminous, blur)
  function radiance(source, dest, dx, dy, first = false) {
    blur.uniforms.extract.value = first
    blur.uniforms.img.value = source.texture
    blur.uniforms.stepUV.value.set(dx / source.width, dy / source.height)
    renderer.setRenderTarget(dest)
    renderer.render(luminous, postCam)
  }
  post.uniforms.tight.value = targets[0].texture
  post.uniforms.broad.value = targets[3].texture

  // Cap the GPU render area independently of the DOM. Text stays at screen resolution.
  let quality = 1,
    debt = 0,
    recovery = 0,
    cooldown = 0
  let lastW = 0,
    lastH = 0
  function resize() {
    let w = max(1, canvas.clientWidth),
      h = max(1, canvas.clientHeight)
    const scale =
      min(
        devicePixelRatio,
        (mobile ? 1152 : 1560) / max(w, h),
        sqrt((mobile ? 615000 : 1460000) / (w * h)),
      ) * quality
    camera.aspect = w / h
    camera.updateProjectionMatrix()
    w = max(1, round(w * scale))
    h = max(1, round(h * scale))
    if (w === lastW && h === lastH) return
    lastW = w
    lastH = h
    renderer.setSize(w, h, false)
    frame.setSize(w, h)
    for (let i = 0; i < 4; i++) {
      const factor = i < 2 ? 3 : 9
      targets[i].setSize(max(1, round(w / factor)), max(1, round(h / factor)))
    }
    streetView.value?.dispose()
    streetView.value = new T.FramebufferTexture(w, h)
    post.uniforms.px.value.set(1 / w, 1 / h)
  }
  function adapt(ms) {
    // Ignore startup, hidden-tab gaps and the deliberately throttled title.
    if (ms <= 0 || ms > 155 || (DEBUG && window.manual)) return
    if (cooldown > 0) {
      cooldown -= ms
      return
    }
    debt = max(0, debt + (ms > 26 ? min(ms, 58) : -ms * 1.65))
    recovery = ms < 20 ? recovery + ms : max(0, recovery - ms * 6)
    if (debt > 650 && quality > 0.65) quality = max(0.64, quality * 0.83)
    else if (recovery > 5400 && quality < 1) quality = min(1, quality * 1.125)
    else return
    cooldown = 1800
    recovery = debt = 0
    resize()
  }
  resize()
  addEventListener('resize', resize)
  function draw(x, z, t, hit) {
    uni.time.value = t
    post.uniforms.impact.value = hit
    // The shadow frustum sits just in front of the grille, following wheel slip.
    const car = uni.cars.value[0],
      trim = uni.vehicleLight.value[0]
    const nose = trim.x + 0.104
    beam.position.set(car.x + car.w * nose, 0.684 + trim.z + trim.w * nose, car.y - car.z * nose)
    beam.lookAt(
      car.x + car.w * (nose + 10),
      0.194 + trim.z + trim.w * (nose + 10),
      car.y - car.z * (nose + 10),
    )
    beam.updateMatrixWorld()
    uni.lightVP.value.multiplyMatrices(beam.projectionMatrix, beam.matrixWorldInverse)
    renderer.setRenderTarget(shadow)
    scene.overrideMaterial = flat
    renderer.render(scene, beam)
    scene.overrideMaterial = null
    renderer.setRenderTarget(frame)
    renderer.render(scene, camera)
    if (reveals) {
      renderer.copyFramebufferToTexture(streetView.value)
      renderer.autoClear = false
      camera.layers.set(1)
      renderer.render(scene, camera)
      camera.layers.set(0)
      camera.layers.enable(3)
      renderer.autoClear = true
    }
    radiance(frame, targets[0], 0.815, 0.815, true)
    radiance(targets[0], targets[1], 1, 0)
    radiance(targets[1], targets[0], 0, 1)
    radiance(targets[0], targets[2], 3.45, 0)
    radiance(targets[2], targets[3], 0, 1.22)
    renderer.setRenderTarget(null)
    renderer.render(postScene, postCam)
    // Keep confirmation colors independent of headlight and explosion bloom.
    if (CROSSFIRE && feedbackScene.children.some((c) => c.visible)) {
      renderer.autoClear = false
      renderer.render(feedbackScene, camera)
      renderer.autoClear = true
    }
  }
  draw.adapt = adapt
  return draw
}

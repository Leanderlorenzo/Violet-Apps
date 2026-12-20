// Sunlit line-and-wash renderer. The fields are evaluated on the actual
// surfaces. A final depth pass inks silhouettes including moving shadows.
import { extinction } from './haboob.js'
const collapse = `
uniform vec4 basin,breach;
vec2 oval(vec2 point) {
  vec2 off=point-basin.xy;
  return vec2(dot(off,basin.zw),dot(off,vec2(-basin.w,basin.z)))/vec2(6.8,11.6);
}
float breakFront(vec2 q){
  vec2 delta=q-breach.xy;
  return breach.z*2.64-length(delta)+.22*dot(delta,vec2(sin(breach.w),-cos(breach.w)));
}
`
export const vertex = `
${collapse}
attribute vec3 tint;
uniform vec3 centre;
uniform float ochre,parade;
varying float windward;
attribute float kind;
varying vec3 pos,base,obj;
varying vec2 st;
varying float mode;
varying float sandKey;
float ridge(vec2 q){
 float a = .034*q.x - .041*q.y + .65*sin(.026*q.x+.015*q.y);
 float b = .025*q.x + .031*q.y + .75*cos(.019*q.x-.018*q.y);
 return smoothstep(28.,87.,length(q))*(5.55*sin(a-1.72)+1.07*sin(2.*a-2.11)+3.8*cos(b-.3)+1.31*sin(.049*q.x+.014*q.y));
}
float dune(vec2 q){
 float r=length(q-centre.xz);
 float u=.046*q.y+.013*q.x+1.24*sin(.033*q.x-.007*q.y);
 float v=.024*q.x-.036*q.y+.78*sin(.043*q.y);
 float dunes=smoothstep(112.,204.,r)*(6.4+8.37*(sin(u)+.28*sin(2.*u+.7))+6.17*(sin(v)-.31*abs(sin(v+.45)))+2.7*cos(q.x*.066+q.y*.015))+smoothstep(112.,362.,r)*(13.+11.*cos(.021*q.x+.019*q.y));
 float mask=mix(1.,smoothstep(67.,96.,r),parade);
 float local=ridge(q);
 if(ochre<=0.)return local+dunes*mask;
 // Tighter folded slip faces beyond the lineup. Tyres and chassis remain
 // seated on the same ground, and the extra ridges end behind the vehicles.
 float curl=.164*q.y+.069*q.x+.94*sin(.092*q.x-.072*q.y);
 float fold=sin(curl)+.38*sin(.18*q.x-.061*q.y);
 float waves=ochre*smoothstep(99.,168.,r)*(2.7-3.05*abs(fold)+.82*cos(curl*1.82+.39));
 return local+(waves+(1.-.66*ochre)*dunes)*mask;
}
uniform float time;
void main(){
 vec4 p=modelMatrix*vec4(position,1.);
 #ifdef USE_INSTANCING
 p=modelMatrix*instanceMatrix*vec4(position,1.);
 #endif
 if(kind==79.){
   vec2 along=normalize(cameraPosition.xz-centre.xz);
   float behind=dot(p.xz-centre.xz,along);
   float crossline=abs(dot(p.xz-centre.xz,vec2(along.y,-along.x)));
   float cut=smoothstep(1.,9.,behind)*(1.-smoothstep(4.,12.,crossline));
   p.y-=cut*max(0.,p.y-centre.y-1.35);
 }
 if(kind==72.||kind==73.||kind==74.){
   float u=uv.x;float tick=floor(time*16.)*.0625;
   float w=tick*10.3+modelMatrix[3].x*.01;
   p.xz+=u*(.14*sin(w-u*9.+uv.y*.93)+.047*sin(w*1.49-u*16.3))*vec2(.86,.6);
   p.y+=u*(.123*sin(w*.817-u*5.82)+.047*cos(w+uv.y*2.-u*13.));
 }
 if(kind==75.){
   float a=fract(uv.x+floor(time*13.)/13.*.142+floor(uv.y*.01)*.16);
   float r=(.707+3.683*a)*(1.-smoothstep(.73,1.,a));
   float altitude=mod(floor(uv.y*.1),10.)*.62831853;
   float az=mod(uv.y,10.)*.78539816;
   vec3 ball=vec3(sin(altitude)*cos(az),cos(altitude),sin(altitude)*sin(az));
   p.xyz+=vec3(a*a*12.01+a*5.56+.413*sin(uv.x*20.4),a*13.6,a*1.17);
   p.xyz+=vec3(.34*sin(uv.x*45.72),.31*cos(uv.x*35.7),.37*cos(uv.x*21.4))*r;
   p.xyz+=ball*(r-.775);
   st=vec2(a,r);
 }
 if(kind==63.||kind==76.||kind==82.||kind==83.){
   float r=length(p.xz-centre.xz);
   if((kind==63.||kind==76.) && breach.z>.0 && breach.z<1. && dot(basin.zw,basin.zw)>.5){
      vec2 q=oval(p.xz);
      float wave=breakFront(q);
      float edge=(1.-smoothstep(.76,1.,length(q)))*smoothstep(-.31,.23,wave);
      p.y-=edge*.84;
   }
   if(kind==82.||kind==83.){
      vec2 q=oval(p.xz);
      float wave=breakFront(q);
      float give=breach.z>.0?smoothstep(-.06,.52,wave):0.;
      if(kind==82.)p.y-=(1.-give)*.81;
      else {
         float tip=smoothstep(-8.5,.27,p.y);
         float lean=give*tip*(1.13+1.18*exp(-2.9*max(0.,wave)));
         vec2 run=sin(breach.w)*basin.zw-cos(breach.w)*vec2(-basin.w,basin.z);
         p.xz+=lean*run;
         p.y-=give*tip*(2.6+.71*sin(17.*q.x+9.*q.y));
      }
   }
   sandKey=(dune(p.xz+vec2(1.68,.44))-dune(p.xz-vec2(1.68,.44)))*.25;
   vec2 q=p.xz;
   windward=0.;
   if(ochre>.0){
      vec2 wind=vec2(-1.03,.65);
      float slope=.46*(dune(q-wind)-dune(q+wind));
      slope+=.073*cos(.106*q.x+.087*q.y)+.102*sin(.146*q.y-.049*q.x)+.082*cos(.209*q.x-.135*q.y);
      windward=slope;
   }
   float tide=.52*sin(.106*q.x+.087*q.y)+.39*cos(.146*q.y-.049*q.x)+.18*sin(.209*q.x-.135*q.y);
   if(kind!=76.)p.y+=tide;
   else p.y=modelMatrix[3].y+position.y+tide+.018;
   p.y+=dune(q);
 }
 pos=p.xyz;obj=position;base=tint;mode=kind;if(kind!=75.)st=uv;
 gl_Position=projectionMatrix*viewMatrix*p;
}`

export const wash = `
precision highp sampler3D;
uniform sampler3D salt;
uniform highp sampler2DShadow depth;
uniform mat4 lightVP;
uniform vec3 centre,sun;
uniform vec4 nitroLight;
${collapse}
varying float sandKey;
uniform float time,brake,evening,twilight,gale,ochre,parade,gust;
varying float windward;
uniform vec4 thermal;
uniform vec4 flare,strike,blast,reply,stageFire,afterglow;
uniform vec3 twinJet;
uniform vec4 vehicleLight[14];
uniform int vehicles;
varying vec3 pos,base,obj;
varying vec2 st;
varying float mode;

float inkNoise(vec3 p){return texture(salt,p/64.).r-.5;}
vec2 hash(vec2 p){
 vec3 p3=fract(vec3(p.xyx)*vec3(.1031,.103,.0973));
 p3+=dot(p3,p3.yzx+33.33);
 return fract((p3.xx+p3.yz)*p3.zy);
}
vec3 day(vec3 a,vec3 b,vec3 c){return mix(mix(a,b,evening),c,twilight);}
float occlusion(vec3 p){
 vec4 q=lightVP*vec4(p,1.);
 vec3 v=q.xyz*.5+.5;
 if(any(greaterThan(abs(v.xy-.5),vec2(.499))))return 1.;
 return texture(depth,vec3(v.xy,v.z-.00043));
}
// The wall has a scalloped leading edge, a low hot seam and a denser
// second bank that overtakes the first. All coordinates follow the world.
uniform vec3 squallLight;
vec3 storm(vec3 ray,vec3 clear){
 float t=floor(time*18.)/18.;
 float y=ray.y;
 float drift=t*.038;
 vec3 a=vec3(ray.x,0.,ray.z);
 float mass=smoothstep(.22,.96,gale);
 float arc=atan(ray.x,-ray.z);
 float phi=arc*6.+drift;
 float swell=sin(phi)+.54*sin(phi*2.-.68)+.33*sin(arc*17.-drift);
 float head=-.005+.51*gale*gale+.043*swell;
 float scale=1.-.51*gale;
 vec3 q=(a+vec3(.024*t,y-.038*t,.009*t))*vec3(14.,19.,14.)*scale;
 float fold=inkNoise(q)+.48*inkNoise(q*2.01+.21*t);
 q+=fold*vec3(.46,.81,.29);
 float lobe=inkNoise(q*1.48)+.48*inkNoise(q*3.3)+.25*inkNoise(q*6.68)+.096*inkNoise(q*16.);
 float billow=lobe*.69+fold*.51;
 float edge=y-head-.105*billow;
 float contour=1.-smoothstep(-.006,.008,edge);
 float soot=smoothstep(.008,.225,y+billow*.147+.033*swell);
 float coals=smoothstep(-.32,.58,billow);
 vec3 rust=mix(vec3(.46,.096,.043),vec3(.98,.387,.109),coals);
 vec3 coal=mix(vec3(.106,.059,.085),vec3(.442,.133,.082),coals);
 vec3 bank=mix(rust,coal,soot);
 float rim=exp(-abs(edge)*48.);
 bank+=vec3(.38,.162,.048)*rim;
 // A second, faster curl rolls along the sand.
 float foot=.061+.032*sin(phi*2.+.35*t)+.044*lobe+.018*inkNoise(q*4.-t*.63);
 float seam=1.-smoothstep(.0,.068,abs(y-foot));
 bank+=vec3(.39,.207,.086)*seam*(.39+.61*coals);
 bank+=vec3(.061,.039,.021)*floor(6.*billow)*.24;
 float bend=.48*y+.026*sin(y*24.+t*1.5);
 float lane=sin(arc*4.+bend*3.2+.19*t+.8);
 float roll=inkNoise(vec3(lane*4.-t*1.2,y*58.-t*1.78,t*.27));
 float wall=abs(lane+.21*lobe+.058*roll)-(.078+.67*smoothstep(.022,.24,y));
 float fringe=(1.-smoothstep(-.12,.104,wall))*smoothstep(-.03,.046,y);
 bank=mix(bank,vec3(.139,.059,.051)+vec3(.195,.08,.038)*(roll+.36+fold),fringe*mass);
 bank+=vec3(.52,.18,.033)*mass*exp(-abs(wall)*14.)*(.48+.8*roll);
 if(squallLight.z>.001){
   float x=dot(a.xz,squallLight.xy);
   float jitter=.032*inkNoise(vec3(y*54.,12.,7.))+.009*inkNoise(vec3(y*220.,3.,1.));
   float fork=x+.048*sin(26.*y)+jitter;
   float streak=min(abs(fork),abs(fork+.24*(y-.13)+jitter)*1.8+.05*smoothstep(.127,.17,y));
   bank+=squallLight.z*(vec3(.93,.62,.45)*exp(-abs(x)*5.)*(.79+billow)+vec3(1.,.91,.72)*exp(-streak*382.)*smoothstep(.022,.066,y));
 }
 clear=mix(clear,vec3(.48,.126,.064),gale*.37);
 return mix(clear,bank,smoothstep(.0,.26,gale)*max(contour,.55*exp(-max(edge,0.)*15.)));
}
vec3 sky(vec3 dir){
 float u=clamp(dir.y,0.,1.);
 vec3 lo=day(vec3(1.,.853,.574),vec3(1.,.675,.319),vec3(.057,.286,.512));
 vec3 hi=day(vec3(.206,.701,.788),vec3(.894,.265,.13),vec3(.006,.036,.123));
 vec3 c=mix(lo,hi,smoothstep(-.035,.225,u)*.86+.14);
 float wash=inkNoise(dir*vec3(7.,39.,10.))+.43*inkNoise(dir*vec3(16.,112.,17.));
 c+=vec3(.039,.032,.022)*wash;
 float squall=inkNoise(dir*vec3(8.,71.,8.)+vec3(.047*time,0.,0.))*.329+.15*inkNoise(dir*vec3(14.,103.,14.));
 c=mix(c,day(vec3(.978,.595,.323),vec3(.984,.495,.184),vec3(.036,.145,.253)),smoothstep(.25,.42,squall+.083)*(1.-smoothstep(.062,.265,u))*.66);
 float d=length(dir-sun);
 float r=.041+.001*twilight;
 vec3 face=day(vec3(1.,.982,.86),vec3(1.,.913,.78),vec3(.678,.808,.968));
 c+=vec3(.21,.136,.057)*exp(-d*9.)*(1.-twilight*.9);
 c=mix(c,vec3(.28,.17,.23),twilight*(1.-smoothstep(r,r+.0027,d)));
 c=mix(c,face,1.-smoothstep(r-.001,r+.001,d));
 vec3 along=normalize(vec3(.86,.47,.25));
 float flare=0.;
 for(int i=0;i<4;i++){
   float f=float(i);
   float g=length(dir-normalize(sun+along*(f<1.?-.051:.044+f*.023)));
   flare+=exp(-g*g*(f==2.?30618.:4829.))*.159;
 }
 c+=vec3(.88,.786,.55)*flare*evening;

 if(ochre>.0){
    vec3 bone=mix(vec3(.933,.877,.788),vec3(.94,.933,.914),smoothstep(.0,.23,u));
    bone+=.027*wash+.018*squall+vec3(.082,.078,.073)*exp(-d*3.77);
    c=mix(c,bone,ochre);
 }
 if(gale>.001)c=storm(dir,c);
 if(gust>.01)c=mix(c,mix(vec3(.941,.818,.649),vec3(.096,.259,.396),twilight),gust*(1.-smoothstep(.04,.31,u+.08*wash))*.63);
 // Fine floating points and occasional white-edged motes in the distance.
 vec2 a=vec2(atan(dir.x,dir.z),dir.y)*32.+vec2(1.,-.151)*gale*sin(time*.23)*3.;
 vec2 rnd=hash(floor(a));
 float k=length(fract(a)-.73*rnd-.135);
 float dotR=.022+.041*pow(rnd.y,4.);
 float aa=min(.045,length(fwidth(a))*.42);
 if(rnd.x<.164) c=mix(c,mix(vec3(.19,.18,.22),vec3(1.),1.-smoothstep(.0,dotR*.63,k)),(1.-smoothstep(dotR-aa,dotR+aa,k))*.77);
 return c;
}
float scuff(vec2 p,float width){
 vec2 q=vec2(p.x*1.7,p.y*.82);
 vec2 h=hash(floor(q));
 vec2 xy=fract(q)-(.57*h+.215);
 xy.x+=xy.y*.57;
 float edge=abs(xy.x)+abs(xy.y)*.12;
 return (1.-smoothstep(.004,.034+width,edge))*(1.-smoothstep(.04,.21*h.y+.05,abs(xy.y)))*step(.73,h.x);
}
void main(){
 int k=int(mode+.5);
 vec3 toEye=cameraPosition-pos;
 float d=length(toEye);
 vec3 eye=toEye/d;
 vec3 n=normalize(cross(dFdx(pos),dFdy(pos)));
 if(dot(n,eye)<0.)n=-n;
 if(k==85){gl_FragColor=vec4(base,.91);return;}
 if(k==78){
    float light=.5+.5*dot(n,normalize(vec3(-.66,.92,-.57)));
    vec3 ivory=mix(vec3(.732,.722,.708),vec3(.953,.944,.926),light);
    gl_FragColor=vec4(ivory*(1.-.14*twilight-.085*gale),.91);
    return;
 }
 if(k==69){gl_FragColor=vec4(sky(-eye),.99);return;}
 float bright=dot(n,normalize(vec3(-.66,.92,-.57)));
 float lit=smoothstep(-.09,.14,bright);
 float shade=occlusion(pos+n*.036);
 float h=length(centre.xz-pos.xz);
 float faraway=smoothstep(28.,125.,d);
 vec3 sandPos=pos;
 if(k==63)sandPos.z-=parade*time*18.2;
 float grain=inkNoise(sandPos*1.7)*.5+inkNoise(sandPos*.43)*.53;
 float gentle=inkNoise(sandPos*.063)*.84+inkNoise(sandPos*.16)*.33;
 vec3 c=base;
 float tag=.54;
 vec3 sunSand=day(vec3(.957,.647,.297),vec3(.978,.579,.288),vec3(.058,.171,.301));
 vec3 coldSand=day(vec3(.639,.342,.237),vec3(.582,.281,.239),vec3(.008,.037,.083));
 if(k==63||k==76){
    if(breach.z>0. && dot(basin.zw,basin.zw)>.5){
      vec2 q=oval(pos.xz);
      if(dot(q,q)<1. && breakFront(q)>.052+.094*grain)discard;
    }
    tag=.11;
    vec2 p=sandPos.xz;
    float stain=gentle*.097+grain*.037+.016*inkNoise(sandPos*9.)*(1.-smoothstep(9.,28.,d));
    // Wind-carved alternating streaks give the open slipface a speed cue.
    float drift=inkNoise(vec3(p.x*.071,.32*p.y+.134*p.x,1.62*gentle));
    stain+=.052*drift+.037*smoothstep(.08,.32,drift)*smoothstep(-.21,.18,gentle);
    stain+=.035*sin(3.7*gentle+p.y*.24+p.x*.17)*(1.-smoothstep(41.,110.,d));
    vec3 warm=sunSand;
    float end=smoothstep(22.,93.,d);
    float side=.428+sandKey;
    warm=mix(coldSand,warm,.21+.79*smoothstep(.155,.37,side+.021*gentle));
    warm+=vec3(.053,.064,.049)*smoothstep(.53,.83,side)*(1.-.66*twilight);
    float ripple=dot(p,vec2(3.24,16.7))+1.64*sin(p.x*1.62+.61*p.y)+gentle*1.9;
    float run=1.-smoothstep(1.4,6.,fwidth(ripple));
    stain+=(.029*cos(ripple)-.018*cos(2.*ripple))*run*smoothstep(-.27,.24,gentle);
    stain*=1.-.59*twilight;
    if(k==76){warm*=base.r+.209;tag=.14;}
    if(gale>.001){
     float vein=inkNoise(vec3(.108*p.x-time*.79,.733*p.y-.092*p.x+.15*grain,.064*time));
     warm=mix(warm,vec3(.964,.525,.183),.479*gale);
     
     stain+=gale*(.105*smoothstep(.17,.432,vein)-.021);
    }
    c=mix(coldSand,warm,smoothstep(.2,.67,shade))+stain;
    if(ochre>.001){
       float face=.14+windward;
       float bank=smoothstep(-.112,.337,face+.043*gentle);
       vec3 tanSand=mix(vec3(.548,.41,.274),vec3(.809,.711,.568),bank);
       tanSand+=smoothstep(.29,.83,face)*vec3(.081,.09,.097);
       tanSand+=stain*vec3(.83,.79,.74)+.031*inkNoise(vec3(p.x*.54,p.y*2.16,grain));
       tanSand=mix(tanSand,vec3(.349,.261,.198)+.36*stain,1.-smoothstep(.22,.714,shade));
       if(k==76)tanSand*=base.r+.21;
       c=mix(c,tanSand,ochre);
    }
    if(twilight>.01&&h<60.){
      float light=0.;
      for(int i=0;i<14;i++){
        if(i>=vehicles)break;
        vec4 v=vehicleLight[i];
        vec2 offset=p-v.xy;
        float z=dot(offset,v.zw);
        float r=abs(dot(offset,vec2(v.w,-v.z)));
        if(i==0){
          // The camera looks over a tall cab. Carry the twin beams beyond
          // the part of the ground hidden under the silhouette.
          float outer=1.-smoothstep(.18,1.,abs(r-1.03)/max(.3,.94+.161*z));
          float knee=smoothstep(-1.,2.,z)*(1.-smoothstep(10.,39.,z));
          light+=knee*(outer*.63+.155*(1.-smoothstep(.8,1.,r/max(.1,1.85+.206*z))));
          continue;
        }
        float w=1.14+z*.272;
        light+=smoothstep(-.9,.7,z)*(1.-smoothstep(.1,1.,r/max(w,.01)))*(1.-smoothstep(.2,20.6,z));
      }
      c+=vec3(.69,.722,.656)*twilight*min(light,1.)*(.72+.13*grain);
    }
    if(afterglow.w>.02){
      float dist=length(pos.xz-afterglow.xz);
      float penumbra=1.-smoothstep(.21,2.32,dist/afterglow.w);
      c*=1.-.46*penumbra;
    }
    if(blast.w>.02){
      float run=length((pos-blast.xyz)*vec3(.64,.44,.64));
      c+=vec3(1.,.482,.121)*blast.w*exp(-run*.439)*(.473+.35*twilight);
    }
    if(nitroLight.w>.0 && h<29.){
      vec2 trail=p-nitroLight.xy, axis=vec2(cos(nitroLight.z),sin(nitroLight.z));
      float off=abs(dot(trail,axis))-1.1, back=dot(trail,vec2(-axis.y,axis.x));
      float halo=exp(-.52*off*off-.23*back*back);
      c+=vec3(.86,.346,.061)*halo*nitroLight.w*(.36+.37*twilight+.12*grain);
    }
    // Warm bounce on the actual sand surface under the flash.
    if(flare.w>.01){
      vec3 away=pos-flare.xyz;
      c+=vec3(.95,.483,.128)*flare.w*(.13+.32*twilight)*exp(-.76*length(away*vec3(1.,.39,1.)));
    }
    if(d<65.){
      // Seed the sand with fine graphite flecks and scratchy, short strokes.
      vec2 g=p*2.37;
      vec2 m=hash(floor(g));
      vec2 f=fract(g)-(.71*m+.145);
      f.y+=f.x*.28;
      float L=length(f*vec2(.67,1.3));
      float width=clamp(length(fwidth(g))*.37,.009,.078);
      float R=.026+.079*m.y*m.y;
      float dotty=1.-smoothstep(R-width,R+width,L);
      float clusters=smoothstep(.08,.45,inkNoise(sandPos*.57)+.08);
      float alpha=dotty*step(m.x,.079+clusters*.33);
      c=mix(c,vec3(.219,.14,.137),alpha*(1.-smoothstep(35.,76.,d))*.98);
      c-=scuff(p*1.36,width)*clusters*.36*(1.-smoothstep(26.,46.,d));
    }
 }else if(k==82||k==83){
    float below=clamp(-obj.y*.14,0.,1.);
    float hatch=step(.81,fract(dot(obj.xz,vec2(2.5,.64))+obj.y*1.3+grain*.86));
    c=base*(.63+.34*lit+.16*bright)*(1.-.31*below)+.043*grain;
    if(k==82){
      c*=1.-.16*hatch*step(.1,grain+.21*below);
    }else c+=vec3(.18,.125,.07)*max(0.,bright)*base;
    c=mix(c,c*vec3(.154,.37,.59)+vec3(.018,.057,.093)*(1.-below),twilight*.88);
    // Windblown sand settles on the upper terraces and pales the points.
    // Follow the same slipface and time of day as the surrounding dune.
    vec3 dust=mix(coldSand,sunSand,.21+.79*smoothstep(.155,.37,.428+sandKey+.021*gentle));
    dust=mix(dust,mix(vec3(.548,.41,.274),vec3(.809,.711,.568),smoothstep(-.112,.337,.14+windward+.043*gentle)),ochre);
    dust=mix(dust,vec3(.964,.525,.183),.479*gale)+(.083*gentle+.038*grain)*(1.-.59*twilight);
    float sand=k==82 ? .12+.28*smoothstep(-5.,-.3,obj.y)+.41*smoothstep(-.78,.14,obj.y) : .21;
    c=mix(c,dust*(1.-.52*below),sand);
    tag=k==82?mix(.38,.15,smoothstep(-.81,.12,obj.y)):.54;
 }else if(k==86){
   c=mix(coldSand,sunSand,.21+.75*lit)*(.48+.52*base.r)+.065*grain;
   tag=.27;
 }else if(k==65||k==66){
   // The dust volumes meet along a soft internal line, with a crisp outer edge.
   tag=k==65?.803:.785;
   float puff=inkNoise(pos*4.38)+.39*inkNoise(pos*10.82);
   float roll=bright+.68*puff;
   c=base*(.78+.23*smoothstep(-.56,.43,roll))+.091*puff;
   c+=vec3(.12,.105,.093)*(1.-smoothstep(.02,.35,dot(eye,n)))*smoothstep(-.14,.36,roll);
   c=mix(c,c*vec3(.084,.19,.327)+.01,twilight);
 }else if(k==75){
   c=mix(base*(.83+.21*lit)+.056*grain,vec3(.93,.486,.316),smoothstep(.19,1.,st.x)*.78);
   tag=.37;
 }else if(k==67){
   c=base;tag=.23;
 }else{
   float key=lit*.38+.54+.11*max(0.,n.y);
   key*=.81+.19*smoothstep(.1,.69,shade);
   c=base*key+vec3(.022,.014,.018)+.014*inkNoise(obj*2.7);
   c+=vec3(.064,.038,.026)*max(0.,n.y)*lit;
   if(k==4||k==21||k==35)c=mix(vec3(.074,.105,.128),vec3(.431,.59,.59),smoothstep(.34,.4,n.y)*.68);
   if(k==3){
      vec2 p=n.y>.63?obj.xz:vec2(obj.x+obj.z,obj.y);
      vec2 uv=p*9.;float h=inkNoise(obj*14.);
      float f=abs(fract(dot(p,vec2(21.,32.))+.1*h)-.5);
      float stroke=(1.-smoothstep(.01,.12,f))*smoothstep(.22,.44,h*.46+inkNoise(obj*6.))*clamp(1.-d/20.,0.,1.);
      c-=.27*stroke;
      c+=vec3(.037,.026,.005)*inkNoise(obj*13.);
   }
   if(k==3||k==8){
     float dent=inkNoise(obj*5.31)+.53*inkNoise(obj*14.)+.27*inkNoise(obj*48.);
     float edge=smoothstep(.31,.439,dent+.124-.155*clamp(obj.y-.22,0.,1.));
     c=mix(c,vec3(.403,.174,.099)*key+vec3(.071,.04,.018),edge*.8);
     c+=vec3(.151,.104,.043)*smoothstep(.24,.45,-dent);
     // Abrasion on exposed folds, oxide in the seam and sand on upper faces.
     float nick=inkNoise(obj*26.+vec3(2.,0.,0.));
     float rim=pow(1.-max(0.,dot(n,eye)),3.);
     float grit=smoothstep(.11,.46,dent*.64+nick*.62);
     c=mix(c,vec3(.24,.113,.065)*key,grit*.54);
     c+=vec3(.45,.36,.24)*rim*smoothstep(-.16,.32,nick);
     c=mix(c,vec3(.64,.476,.317)*key,.23*max(n.y,0.)*smoothstep(-.33,.24,nick));
     c*=.76+.24*smoothstep(.21,1.52,obj.y);
   }
   if(k==72||k==73||k==74)c=base*(.81+.29*lit)+.03;
   if(k==8)c=mix(c,vec3(.786,.742,.622),(.31+.21*inkNoise(obj*8.))*smoothstep(.37,.50,n.y));
   if(k==12||k==29)c=vec3(.76+brake*.22,.125,.108);
   if(k==10||k==11){
      float beam=sin(time*24.)*(k==10?1.:-1.);
      c=(k==10?vec3(1.,.082,.039):vec3(.051,.518,1.))*mix(.47,1.28,step(.14,beam));
   }
   if(k==31||k==28||k==39)c=vec3(1.,.951,.792);
   if(k>=36&&k<=42)c=base*1.1;
   if(k==40||k==41||k==42){ c=base*1.18;tag=.89; }
   if(k==79){
    float y=pos.y+.26*gentle+.38*sin(.091*pos.x+.139*pos.z);
    float rib=fract(.32*y-.038*gentle);
    float face=smoothstep(-.17,.08,bright);
    float layer=inkNoise(vec3(.093*pos.x,y*1.3,.062*pos.z));
    vec3 wall=mix(base*vec3(.487,.437,.54)+vec3(.09,.032,.046),base*vec3(1.04,.99,.91),face*(.67+.33*shade));
    wall+=vec3(.145,.102,.076)*layer+grain*.053;
    wall+=.047*smoothstep(.8,.96,rib);
    wall-=vec3(.16,.107,.08)*(1.-smoothstep(.01,.078,rib))*smoothstep(-.18,.26,gentle);
    float scratches=fract((pos.x+pos.z)*2.1+pos.y*.74+.11*grain);
    wall-=.162*smoothstep(.94,.98,scratches)*smoothstep(.09,.36,gentle)*smoothstep(.0,.5,-bright);
    c=mix(wall,vec3(.973,.664,.405),.32*(1.-smoothstep(-.2,4.,pos.y)));
    tag=.39;
   }
   if(k==81){
      float rim=pow(1.-max(0.,dot(n,eye)),2.);
      c=base*(.57+.43*lit)+vec3(.18,.21,.24)*rim;
      tag=.83;
   }
   if(k==77){tag=.721;c=base*(.91+.29*lit)+.035*grain+vec3(.028,.019,.018);}
   if(k==70)c=base*(.72+.33*lit)+grain*.031;
   if(ochre>.001&&k<40&&k!=28&&k!=31){
     float rim=pow(1.-abs(dot(n,eye)),2.)*smoothstep(-.13,.59,dot(n,sun));
     vec3 bounced=c*vec3(1.05,1.015,.981)+vec3(.019,.014,.012);
     bounced+=vec3(.66,.55,.41)*(rim+.204*max(0.,dot(n,sun)));
     c=mix(c,bounced,ochre);
   }
   if(k==43){
      float foot=.42+.53*max(0.,-n.y)+.1*sin(16.75*time);
      vec3 stage=base*(vec3(.165,.339,.625)+foot*vec3(.87,.433,.156))+.014;
      vec3 bounce=base*vec3(.855,.771,.715)+.014;
      c=mix(max(c*1.085,bounce),stage,twilight);
   }
   if(twilight>0.&&((k!=28&&k!=29&&k!=12&&k!=31&&k<36)||(k>=70&&k!=81))){
     vec3 moon=c*vec3(.182,.382,.613)+vec3(.002,.012,.038);
     float rim=pow(1.-max(.0,dot(n,eye)),2.)*smoothstep(.05,.63,bright);
     moon+=vec3(.035,.147,.247)*rim;
     vec4 lamps=vehicleLight[0];
     vec2 toLamp=pos.xz-lamps.xy;
     float fwd=dot(toLamp,lamps.zw);
     float across=abs(dot(toLamp,vec2(lamps.w,-lamps.z)));
     float cone=smoothstep(0.,2.,fwd)*(1.-smoothstep(12.,36.,fwd))*(1.-smoothstep(1.5,2.6+.21*max(0.,fwd),across));
     moon+=(base*vec3(.87,.85,.69)+vec3(.062,.058,.045))*cone*(.29+.71*abs(dot(n.xz,lamps.zw)));
     c=mix(c,moon,twilight);
   }
   c+=vec3(1.,.51,.115)*(.84*flare.w*exp(-1.51*length(pos-flare.xyz))+.4*blast.w*exp(-.95*length(pos-blast.xyz)));
 }
 c+=vec3(1.,.373,.086)*(.62*blast.w*exp(-.686*distance(pos,blast.xyz))+.75*reply.w*exp(-.62*distance(pos,reply.xyz))+.76*strike.w*exp(-1.18*distance(pos,strike.xyz)));
 if(k==84){
   // Short stepped glances on the raised seams and stamped X. The light
   // belongs to the painted metal, including when the can turns away.
   float stroke=dot(obj,vec3(.85,.54,.55))+.022*grain;
   float phase=fract(floor(time*16.)/23.);
   float glint=1.-smoothstep(.02,.116,abs(stroke+1.04-phase*2.61));
   float rim=pow(1.-max(0.,dot(n,eye)),2.);
   c=max(c,base*vec3(.78,.63,.51));
   c+=vec3(1.,.86,.55)*(.42*rim+.37*glint+.12*(.5+.5*sin(time*5.3)));
   tag=.61;
 }
 if(stageFire.w>.02){
   vec3 offset=pos-stageFire.xyz;
   float dist=min(length(offset-twinJet),length(offset+twinJet));
   float metal=(k==63||k==76)?.32:.69;
   c+=vec3(1.,.347,.052)*stageFire.w*exp(-.819*dist)*(metal+.69*twilight);
 }
 // Distance washes out the pencil before the next section of desert arrives.
 vec3 haze=day(vec3(1.,.792,.559),vec3(1.,.674,.461),vec3(.019,.193,.36));
 haze=mix(haze,vec3(.929,.864,.768),ochre);
 float air=(k==63||k==64)?.05+.69*smoothstep(70.,421.,d):.36*faraway;
 air+=ochre*(.19*smoothstep(13.,42.,d)+.32*smoothstep(47.,138.,d));
 c=mix(c,haze,min(.93,air));
 if(gust>.01){
   vec3 sp=pos*vec3(.041,.52,.185)+vec3(-.72*time,.054*time,.13*time);
   float wind=.66+.54*inkNoise(sp)+.24*inkNoise(sp*2.45);
   vec3 cloud=mix(mix(vec3(.987,.789,.49),vec3(.956,.88,.78),ochre),vec3(.099,.243,.385),twilight);
   float layer=1.-smoothstep(.0,6.,pos.y-centre.y);
   float sweep=inkNoise(vec3(.21*pos.x-2.6*time,.86*pos.y+.104*pos.x,.68*pos.z+.38*time));
   float scud=layer*smoothstep(.02,.41,sweep+.33*(wind-.5))*smoothstep(6.,19.,d);
   c=mix(c,cloud,gust*(wind*(.59*smoothstep(9.,55.,d)+.39*layer*smoothstep(4.,28.,d))+.29*scud*(1.-parade)));
 }
 if(gale>.001){
    float inside=smoothstep(.49,.94,gale);
    float forwardDist=length(pos.xz-centre.xz);
    float distanceWash=smoothstep(mix(89.,12.,inside),mix(260.,67.,inside),forwardDist);
    if(k==79)distanceWash*=1.-.34*smoothstep(4.,28.,pos.y);
    float front=inside*(.67+.33*smoothstep(.0,27.,forwardDist));
    vec3 windPos=pos*vec3(.056,.47,.19)+vec3(-1.44,.076,.39)*time;
    float roll=inkNoise(windPos)+.53*inkNoise(windPos*2.37);
    float ridge=smoothstep(31.,145.,forwardDist);
    vec3 veil=mix(vec3(.66,.239,.098),vec3(.72,.271,.102),ridge)+vec3(.212,.117,.048)*roll;
    if(ridge>.01){
     float updraft=inkNoise(pos*.068+vec3(-time*.81,-time*.67,.0));
     veil+=vec3(.23,.116,.058)*ridge*(updraft+.46*inkNoise(pos*.31+time*.78));
    }
    vec3 shadeColor=(k==63||k==76)?vec3(.56,.295,.228):vec3(.97,.716,.585);
    c=mix(c,c*shadeColor+vec3(.077,.013,.009),front);
    float streak=inkNoise(vec3(pos.x*.153-time*4.7,pos.y*1.41,pos.z*.74+time*.6+.057*pos.x));
    float sandJet=front*smoothstep(.12,.57,streak+.3*roll)*(1.-smoothstep(0.,3.,pos.y-centre.y));
    c+=vec3(.344,.164,.066)*sandJet;
    c=mix(c,veil,clamp(gale*distanceWash*.96+front*(.079+.15*roll),0.,1.));
    float curtain=smoothstep(19.,94.,forwardDist)*inside;
    if(curtain>.002){
      vec3 flow=pos*vec3(.058,.24,.11)+vec3(-.93,.136,.42)*time;
      float drift=inkNoise(flow)+.51*inkNoise(flow*2.33)+.28*inkNoise(flow*5.1);
      vec3 bank=mix(vec3(.34,.108,.057),vec3(.98,.426,.127),.64+.51*drift);
      c=mix(c,bank,curtain*(.74+.22*roll)*(k==79?1.-.58*smoothstep(1.,23.,pos.y):1.));
    }
    c+=squallLight.z*(.28+.23*bright)*vec3(.8,.66,.56)*(.57+.43*shade);
 }
 if(thermal.w>.001){
   float burn=thermal.w*exp(-length(pos.xz-thermal.xz)*.135);
   c+=vec3(1.,.423,.059)*burn*(1.14+.22*sin(19.*time)+.38*grain);
 }
 gl_FragColor=vec4(clamp(c,0.,1.),tag);
}`

export const outline = `
${extinction}
uniform vec2 reveal;
uniform vec4 beacon;
uniform highp sampler2D pic,zbuf;
uniform vec2 px;
uniform float impact;
// Project the lamp into the lens after the dust pass so only a pin of
// light survives in a whiteout. Keep the white-hot core on bright sand.
vec3 guide(vec3 c,vec2 uv){
 if(beacon.z<=.0)return c;
 vec2 p=(uv-beacon.xy)*vec2(px.y/px.x,1.)*1.36;
 float glow=beacon.z*(1.-.71*density);
 float r=length(p);
 if(r>.21)return c;
 float breath=.84+.19*beacon.z;
 float core=1.-smoothstep(.002,.0065*breath,r);
 float streak=exp(-abs(p.x)*630.-abs(p.y)*14./breath)*(1.-smoothstep(.072,.161,abs(p.y)));
 float flare=exp(-abs(p.y)*890.-abs(p.x)*52.);
 float ring=exp(-abs(r-.008)*460.);
 vec3 dusk=vec3(.57,.22,.05);
 c=mix(c,dusk,.64*exp(-r*53.)*glow);
 c+=vec3(1.,.58,.18)*glow*(.58*exp(-r*51./breath)+.09*ring);
 return mix(c,vec3(1.,.993,.905),clamp((.93*core+.76*flare+.87*streak)*glow+.64*beacon.w*core,0.,1.));
}
float eyeDepth(vec2 u){
 float z=texture2D(zbuf,u).r;
 return .25*690./(690.-z*689.75);
}
float difference(vec3 a,vec3 b){
 vec3 d=abs(a-b);
 return max(d.x,max(d.y,d.z));
}
void main(){
 // Alpha identifies the material. Read it from the exact centre pixel,
 // never a blend of sky and sand that falls in the vehicle ink range.
 vec2 p=gl_FragCoord.xy*px;
 vec4 mid=texelFetch(pic,ivec2(gl_FragCoord.xy),0);
 float field=mid.a;
 if(field>.901&&field<.92){gl_FragColor=vec4(guide(throughStorm(mid.rgb,p,eyeDepth(p)),p),1.);return;}
 bool desert=field>.96||field<.17;
 float w=desert?1.:clamp(.00125/px.y,.79,1.85);
 vec2 a=vec2(px.x,0.)*w;
 vec2 b=vec2(0.,px.y)*w;
 vec4 l=texture2D(pic,p-a),r=texture2D(pic,p+a),u=texture2D(pic,p+b),d=texture2D(pic,p-b);
 float z=eyeDepth(p);
 // Resolve just the far silhouette with a small tent filter. Reject
 // foreground ink (crew, flags, skull) even when it crosses the skyline.
 if(desert&&z>42.){
  vec4 tags=vec4(l.a,r.a,u.a,d.a);
  bool crestPixel=field>.96?any(lessThan(tags,vec4(.17))):any(greaterThan(tags,vec4(.96)));
  vec3 hue=mid.rgb;
  if(crestPixel){
   vec4 weights=step(vec4(.96),tags)+step(tags,vec4(.17));
   vec3 sum=mid.rgb*8.+2.*(l.rgb*weights.x+r.rgb*weights.y+u.rgb*weights.z+d.rgb*weights.w);
   float total=8.+2.*dot(weights,vec4(1.));
   for(int i=0;i<4;i++){
    vec4 next=texture2D(pic,p+(i<2?a:-a)+(i%2==0?b:-b));
    if(next.a<.17||next.a>.96){sum+=next.rgb;total+=1.;}
   }
   hue=sum/total;
  }
  gl_FragColor=vec4(guide(throughStorm(hue+impact*.033*vec3(1.,.31,.089),p,z),p),1.);
  return;
 }
 vec4 adj=vec4(eyeDepth(p-a),eyeDepth(p+a),eyeDepth(p+b),eyeDepth(p-b));
 vec4 side=adj-z;
 float delta=max(max(side.x,side.y),max(side.z,side.w))/z;
 float crest=max(abs(side.x+side.y),abs(side.z+side.w))/z;
 float c=max(max(difference(mid.rgb,l.rgb),difference(mid.rgb,r.rgb)),max(difference(mid.rgb,u.rgb),difference(mid.rgb,d.rgb)));
 float outline=smoothstep(.006,.046,delta)*smoothstep(.002,.018,crest);
 float seam=smoothstep(.0036,.016,crest)*smoothstep(.027,.16,c);
 float line=0.;
 if(z>62.) outline*=smoothstep(.068,.217,delta);
 if(field>.96){
  outline=0.;
 }else if(field>.82){
  outline*=.26;
  line=.43*smoothstep(.24,.68,c);
 }else if(field>.68){
  outline=smoothstep(.008,.027,delta)*smoothstep(.005,.021,crest);
  line=.35*smoothstep(.07,.16,c);
 }else if(field>.47){
  line=max(.86*seam,smoothstep(.153,.38,c)*.79);
 }else if(field>.28){
  line=max(.68*seam,smoothstep(.12,.36,c)*.49);
  outline*=mix(1.,.68,smoothstep(80.,360.,z));
 }else if(field>.17){
  line=seam*.43;
 }else{
  line=.26*smoothstep(.20,.35,c)*step(0.,side.y+side.x)*(1.-smoothstep(26.,42.,z));
  outline=0.;
 }
 if(z>72.)line*=.55;
 float edge=max(outline,line);
 if(abs(field-.39)<.004)edge*=reveal.x*(1.-smoothstep(55.,151.,z));
 if(abs(field-.854)<.004)edge*=reveal.y*(1.-smoothstep(46.,135.,z));
 vec3 brush=vec3(.095,.089,.118)+.062*mid.rgb;
 vec3 col=mid.rgb;
 col=mix(col,(u.rgb+d.rgb+l.rgb+r.rgb)*.25,.085);
 col=mix(col,min(col*.59,brush),clamp(edge,0.,1.));
 col+=impact*.033*vec3(1.,.31,.089);
 gl_FragColor=vec4(guide(throughStorm(clamp(col,0.,1.),p,z),p),1.);
}`

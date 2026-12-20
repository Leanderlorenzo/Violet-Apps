#include "parts.h"
// Two-influence skinning in local joint space. Rasterize the visible surface at
// native resolution to keep small, high-contrast details through movement.
typedef struct {int16_t x,y,z;int8_t nx,ny,nz;} Weighted;
typedef struct {Weighted a,b;uint8_t i,j,t,material,occlusion;} Bind;
#include "cast.h"
#include "strides.h"
typedef struct{Vec p,x,y,z;} Joint;
static Joint bones[13];
static U pigment[10];
static int sampleW,sampleH,occluded,who;
// pairBlend resets the high byte of every albedo sample each frame.
// Reuse it after lighting for the frontmost actor at each pixel.
static U albedo[LIM];
static uint8_t material[LIM],partID;
static int selected,selL,selR,selT,selB;
static float selectionStrength;
static Vec off(Vec a,Vec axis,float d){return va(a,vm(axis,d));}
static Vec transform(Joint b,Vec q){return va(va(vm(b.x,q.x),vm(b.y,q.y)),vm(b.z,q.z));}
static Vec map(Joint b,Vec q){return va(b.p,transform(b,q));}
static Joint orient(Vec p,Vec x,Vec y){
 if(vd(y,y)<.00001f)y=Q(0,1,0);
 y=norm(y);Vec z=cross(y,x);
 if(vd(z,z)<.00001f)z=cross(y,absf(y.z)<.8f?Q(0,0,1):Q(1,0,0));
 z=norm(z);
 return (Joint){p,cross(z,y),y,z};
}
// Parallel transport keeps sleeves from turning inside out near a bent elbow.
static Joint sleeve(Joint parent,Vec rootPos,Vec axis){
 Vec y=norm(axis);
 float cosine=vd(parent.y,y);
 Vec transverse=parent.x;
 if(cosine>-.975f)transverse=off(parent.x,va(parent.y,y),-vd(parent.x,y)/(1+cosine));
 return orient(rootPos,transverse,y);
}
static Vec polePoint(Vec a,Vec b,Vec bend,float l,float r){
 Vec v=vs(b,a),u=norm(v);
 float k=.5f*(1+(l*l-r*r)/max(.001f,vd(v,v)));
 return va(vmix(a,b,k),vm(norm(vs(bend,vm(u,vd(bend,u)))),root(max(.0001f,l*l-k*k*vd(v,v)))));
}
typedef struct{float x,y,z,r,g,b;} Vertex;
static Vec lampsAt[12],tipAt;
static const Vec eye={SQ*EV,EL,SQ*EV};
static Vec keyDir;
static float keyPower,flashRed,gloss,skinBounce,under;
// Per-frame incident light, evaluated on the surface of the suit and face.
// The projected cone and the 3D light share their origin, axis and range.
typedef struct {Vec from,axis;float gain,alarm,spread,range;} Beam;
static Beam lights[12],nearLights[12];
static int beams,nearCount;
static float lantern,sky;
static Vec bounceDir;
static void lightActor(Actor*g,int id,float land){
 V pos=g->p;
 float ceiling=level==0?.365f:level<3?.295f:.252f;
 float wall=0;
 for(int k=0;k<4;k++){
  V w=add(pos,mul(dir(k*PI*.5f),.76f));
  wall+=sat(surface(w.x,w.z)-.49f);
 }
 ceiling*=1-.11f*wall;
 sky=ceiling;lantern=0;bounceDir=Q(0,.14f,0);
 keyPower=0;keyDir=Q(0,1,0);nearCount=0;
 for(int j=1;j<total;j++){
  Beam b=lights[j];if(b.gain<=.001f)continue;
  if(id==j){lantern=b.gain;continue;}
  V delta=sub(pos,flat(b.from));
  float d=len(delta),a=dot(delta,flat(b.axis));
  if(d>b.range+1.22f||!clear(pos,people[j].p,.004f,1))continue;
  float lateral=absf(dot(delta,perp(flat(b.axis))));
  float cone=sm(1.03f-lateral+b.spread*a)*sm(a+.39f)*sat(b.range+.67f-a);
  float spill=b.gain*(.24f/(1+1.1f*d*d)+.22f*cone*sat(1.16f-.12f*d));
  sky+=spill;
  // A little grazing light on hair and folded cloth from the nearest pool.
  Vec pool=off(b.from,b.axis,min(2.15f,b.range*.52f));
  Vec fill=vs(pool,lift(pos,1.32f));
  bounceDir=off(bounceDir,fill,b.gain*.59f/(1.25f+vd(fill,fill)));
  if(cone*b.gain>keyPower){keyDir=norm(lift(mul(delta,-1),.29f));keyPower=cone*b.gain;}
  if(d<1.32f||cone>.001f)nearLights[nearCount++]=b;
 }
 if(mark&&pos.x<9&&pos.z<6.75f)sky+=.49f*sat(1-dist(pos,P(4.91f,4.47f))*.229f);
 if(mode==UP)sky+=.18f*drop;
 // Keep the agent's key light directional even in the deepest rooms.
 // Local spill and direct beams still contribute on top of the soft fill.
 float fill=!id?.69f:id==selected?.28f*selectionStrength:0;
 // Carry the selection's soft edge light into the paired performance.
 // Only the moving character picks it up. Let it go as they settle.
 if(id&&id==victim){
  float lit=ease(action,.005f,.145f)*(1-ease(action,beat.letGo,beat.end));
  fill=max(fill,.32f*lit);
  bounceDir=off(bounceDir,Q(-.56f,.76f,.28f),.65f*lit);
 }
 under=(sky+fill)*(1-.42f*land);
}
static inline Vertex vertex(Vec p,Vec n,U albedo){
 Screen pt=project(p);
 Vertex q={pt.x,pt.y,(p.y+4)*2048,R(albedo),G(albedo),B(albedo)};
 if(albedo&LIT)return q;
 float facing=vd(n,eye);
 float a=sat(.20f+n.y*.66f-n.x*.32f+n.z*.16f);
 float sculpt=sat(-.69f*n.x+.73f*n.y-.21f*n.z);
 float glint=under*gloss*sq(sq(sculpt))*sat(.13f+n.y);
 float l=under*(.158f+.45f*a+.23f*sculpt)*(.568f+.432f*sat(p.y));
 l+=under*skinBounce*sat(.17f+.72f*facing+.11f*n.y);
 if(!who){
  float height=sat(p.y*.73f);
  l+=(.071f+.1f*sat(facing))*(.78f+.22f*height);
  float edge=sq(1-sat(facing))*sat(.51f+.57f*n.y-.41f*n.x);
  glint+=(21+29*height)*edge;
 }
 float rim=sat(vd(n,bounceDir))*sq(1-sat(facing))*sat((p.y-1.05f)*2.85f);
 glint+=rim*(37+gloss*2.7f);
 float reflected=0,warning=0;
 if(lantern>0){
  Vec delta=vs(lampsAt[who],p);
  float range=vd(delta,delta);
  reflected=lantern*(.036f+.236f*sat(vd(n,delta)/root(.036f+range)))/(1+range*1.9f);
 }
 for(int i=0;i<nearCount;i++){
  Beam b=nearLights[i];Vec to=vs(p,b.from);
  float z=vd(to,b.axis),d2=vd(to,to);
  float radius=.18f+max(0,z)*b.spread;
  float shell=sat(1-(d2-z*z)/(radius*radius));
  float diff=sat(-vd(n,to)/root(.04f+d2));
  float cone=sm(shell*2.48f)*sat(.48f+z*2.7f)*ease(z,b.range+.28f,b.range-.64f);
  float power=b.gain*cone*(1.29f-.091f*z);
  float grazing=sq(1-sat(facing));
  reflected+=power*(.105f+.825f*diff+.207f*grazing)+b.gain*.138f*diff/(.66f+d2);
  glint+=power*gloss*(.49f*sq(diff)+.72f*grazing);
  warning=max(warning,cone*b.alarm);
 }
 // Cool reflected shadows and a narrow warm key form separate ink shapes.
 float red=flashRed*(54+82*a);
 reflected/=1+.156f*reflected;
 float tilt=sat(.38f+.48f*n.y-.345f*n.x+.21f*n.z);
 float lit=band(tilt,.441f,.486f);
 float rimlight=band(tilt,.729f,.779f);
 float hard=.182f+.351f*lit+.342f*rimlight+.17f*band(tilt,.931f,.96f);
 float fill=who?.612f+.451f*under:.675f+.281f*under;
 float bevel=sat((.44f-facing)*3.5f)*sat(.62f+n.y*.36f-.41f*n.x);
 float exposure=.135f*l+hard*fill+.155f*under;
 exposure*=.76f+.24f*sat(p.y);
 glint=glint*.611f+bevel*(who?59:41);
 float warm=reflected+.22f*keyPower*lit+.155f*lantern*lit;
 float shade=(1-lit)*sat(under+.45f);
 q.r=q.r*(exposure*(1.018f-.267f*shade)+warm*1.154f)+glint+red+shade*3;
 q.g=q.g*(exposure*(1.004f-.169f*shade)+warm*(.963f-.693f*warning))+glint*.952f+red*.171f+shade*6;
 q.b=q.b*(exposure*1.084f+warm*(.681f-.375f*warning))+glint*.932f+red*.113f+shade*19+6;
 return q;
}
static void tri(Vertex a,Vertex b,Vertex c){
 float u=b.x-a.x,v=b.y-a.y,s=c.x-a.x,t=c.y-a.y,d=u*t-v*s;
 if(absf(d)<.015f)return;
 int l=max(0,min(a.x,min(b.x,c.x))),r=min(sampleW,max(a.x,max(b.x,c.x))+1);
 int top=max(0,min(a.y,min(b.y,c.y))),bot=min(sampleH,max(a.y,max(b.y,c.y))+1);
 float ax=t/d,ay=-s/d,bx=-v/d,by=u/d;
 for(int y=top;y<bot;y++){
  float p=(l+.5f-a.x)*ax+(y+.5f-a.y)*ay,q=(l+.5f-a.x)*bx+(y+.5f-a.y)*by;
  int k=y*sampleW+l;
  for(int x=l;x<r;x++,k++,p+=ax,q+=bx){
   if(p<-.0001f||q<-.0001f||p+q>1.0001f)continue;
   float f=1-p-q,h=a.z*f+b.z*p+c.z*q;
   // A wall can cut away for the player. Keep testing depth within the
   // silhouette so the nearest cuff or sleeve wins over the back of the suit.
   int wall=occluded&&dep[k]>8660&&dep[k]==surfaceDepth[k];
   if(h>dep[k]||(!who&&wall)){
    dep[k]=(int)h;
    albedo[k]=(U)(who+1)<<24;
    material[k]=partID;
    if(selected){
     if(who==selected){
      if(x<selL)selL=x;
      if(x>selR)selR=x;
      if(y<selT)selT=y;
      if(y>selB)selB=y;
     }
    }
    U skin=rgb(a.r*f+b.r*p+c.r*q,a.g*f+b.g*p+c.g*q,a.b*f+b.b*p+c.b*q);
    // Shade the cloth planes in contiguous steps. Keep the skin soft.
    if(partID&&partID!=2){
     float g=G(skin);
     float bandL=(float)(((int)(g+13)/29)*29);
     float gain=.53f*(bandL-g);
     skin=plus(skin,gain,gain,gain*.868f);
    }
    frame[k]=(!who&&occluded&&h<surfaceDepth[k])?blend(skin,0x393633,.18f):skin;
   }else if(who&&wall&&h>9080&&!(frame[k]&0x40000000)){
    U surface=rgb(a.r*f+b.r*p+c.r*q,a.g*f+b.g*p+c.g*q,a.b*f+b.b*p+c.b*q);
    U tint=blend(surface,0x403d39,.23f);
    frame[k]=0x40000000|blend(frame[k],tint,.29f);
   }
  }
 }
}
static Vec place(Weighted a,Joint b){
 return map(b,Q(a.x*.0001f,a.y*.0001f,a.z*.0001f));
}
static Vec direction(Weighted a,Joint b){
 return transform(b,Q(a.nx/126.f,a.ny/126.f,a.nz/126.f));
}
static Vertex meshBuffer[2400];
static void skin(const Bind* mesh,int count,const uint16_t* ix,int indexCount){
 for(int i=0;i<count;i++){
  Bind a=mesh[i];Joint j=bones[a.i],k=bones[a.j];
  float u=a.t/255.f;
  Vec p=place(a.a,j),n=direction(a.a,j);
  if(a.t<255){
   p=vmix(place(a.b,k),p,u);n=vmix(direction(a.b,k),n,u);
  }
  skinBounce=a.material==1?.36f:a.material==2?.034f:.031f;
  gloss=a.material==2?14:a.material==4?22:a.material==1?9:6;
  meshBuffer[i]=vertex(p,n,tone(pigment[a.material],a.occlusion/154.f));
 }
 skinBounce=0;
 for(int j=0;j<indexCount;j+=3){
  Vertex a=meshBuffer[ix[j]],b=meshBuffer[ix[j+1]],c=meshBuffer[ix[j+2]];
  partID=mesh[ix[j]].material+1;tri(a,b,c);
 }
 partID=0;
}
#define SKIN(m) skin(m##Points,sizeof(m##Points)/sizeof(Bind),m##Faces,sizeof(m##Faces)/sizeof(uint16_t))
typedef struct{Vec p;float w,h;U color;} Ring;
static float co[17],si[17];static int segments;
static void sides(int n){
 if(n==segments)return;
 for(int j=0;j<n;j++){co[j]=cs(TAU*j/n);si[j]=sn(TAU*j/n);}
 segments=n;
}
// Small equipment meshes. Radius gradients round the
// edges of the lamp housing and visor.
static void sweep(Ring *v,int count,Vec across,int n){
 sides(n);
 Vertex ring[2][16];
 for(int j=0;j<count;j++){
  Ring a=v[j],prev=v[j?j-1:0],next=v[j+1<count?j+1:j];
  Vec t=norm(vs(next.p,prev.p));
  if(absf(vd(t,across))>.97f)across=absf(t.z)<.81f?Q(0,0,1):Q(1,0,0);
  Vec z=norm(cross(t,across));across=cross(z,t);
  float ds=1/max(.012f,vd(t,vs(next.p,prev.p)));
  float dw=clamp((next.w-prev.w)*ds,-3,3),dh=clamp((next.h-prev.h)*ds,-3,3);
  Vertex *u=ring[j&1],*w=ring[1-(j&1)];
  for(int k=0;k<n;k++){
   Vec offset=va(vm(across,co[k]*a.w),vm(z,si[k]*a.h));
   Vec normal=norm(va(va(vm(across,co[k]*a.h),vm(z,si[k]*a.w)),vm(t,-(co[k]*co[k]*dw*a.h+si[k]*si[k]*dh*a.w))));
   u[k]=vertex(va(a.p,offset),normal,a.color);
  }
  if(j)for(int k=0;k<n;k++){
   int i=k?k-1:n-1;
   tri(w[i],w[k],u[k]);tri(w[i],u[k],u[i]);
  }
 }
}
#define LOFT(mesh,across,count) sweep(mesh,sizeof(mesh)/sizeof(Ring),across,count)
static void taper(Vec a,Vec b,float w,float h,U c){
 Ring l[]={{a,w,w,c},{b,h,h,c}};
 LOFT(l,AX,6);
}
static void oval(Vec a,Vec axis,Vec x,float w,float h,float d,U c){
 Ring l[]={{off(a,axis,-h),.001f,.001f,c},{off(a,axis,-h*.63f),.802f*w,.791f*d,c},
 {a,w,d,c},{off(a,axis,h*.63f),.8f*w,.79f*d,c},{off(a,axis,h),.001f,.001f,c}};
 LOFT(l,x,8);
}

static void castShadows(Actor*g);
#include "pose.h"
static void fragments(void){
 drawing=-1;red=0;fill=.87f;
 for(int i=0;i<CAP;i++){
  Fragment f=bits[i];if(!f.c||f.age<0)continue;
  if(f.type==STAIN){
   float t=ease(f.age,0,.67f);V axis=dir(f.turn);
   Vec a=lift(axis,0),b=lift(perp(axis),0);
   for(int j=-2;j<=2;j++){
    part(off(f.p,a,t*j*f.size.x*.182f),vm(a,.196f*f.size.x*t),Q(0,.009f,0),vm(b,t*f.size.z*root(1-.16f*j*j)),tone(f.c,.65f));
   }
  }else{
   Vec u=norm(f.v),x=norm(cross(u,Q(0,1,0))),y=cross(x,u);
   part(f.p,vm(x,f.size.x*.76f),vm(y,f.size.y*.78f),vm(u,f.size.z*1.18f),LIT|f.c);
  }
 }
}

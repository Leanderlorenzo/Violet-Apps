// Local orthonormal frames for articulated figures, tracked vehicles and architecture.
typedef struct {V p,x,y,z;float d;} Frame;
static Frame orient(V p,float yaw,float s){
 V z=dir(yaw);return (Frame){p,mul(side(z),s),mul(up,s),mul(z,s),zdist(p)};
}
static V at(Frame a,float x,float y,float z){return along(along(along(a.p,a.x,x),a.y,y),a.z,z);}
static void tilt(Frame *a,float pitch,float bank){
 V y=a->y,z=a->z;
 a->y=sub(mul(y,cs(pitch)),mul(z,sn(pitch)));a->z=add(mul(y,sn(pitch)),mul(z,cs(pitch)));
 y=a->y;V x=a->x;
 a->y=add(mul(y,cs(bank)),mul(x,sn(bank)));a->x=sub(mul(x,cs(bank)),mul(y,sn(bank)));
}
static U light(U c,float a,float d){return fog(blend(0x1a130e,blend(c,0xffddaa,sat(a-1)),a),d);}
static void block(Frame a,float x,float y,float z,float w,float h,float l,U c){
 V b[8];
 loop(i,8)b[i]=project(at(a,x+(i&1?w:-w),y+(i&2?h:-h),z+(i&4?l:-l)));
 int faces[6][4]={{4,0,2,6},{1,5,7,3},{0,4,5,1},{2,3,7,6},{0,1,3,2},{4,6,7,5}};

 V p=sub(at(a,x,y,z),cam);
 for(int i=0;i<6;i++){
  if((i&1?1:-1)*dot(i<2?a.x:i<4?a.y:a.z,p)>0)continue;
  V normal=mul(norm(i<2?a.x:i<4?a.y:a.z),(i&1)?1:-1);
  float sh=.53f+.25f*normal.y+.77f*dot(normal,sun);
  if(material==ALLOY)sh+=.114f*normal.y+.124f*max(0,dot(normal,sun));
  int *q=faces[i];quad(b[q[0]],b[q[1]],b[q[2]],b[q[3]],light(c,max(.25f,sh),a.d));
 }
}
static void lathe(Frame a,float x,float y,float z,float w,float h,float l,float tip,int N,U c){
 V p[18],q[18];
 loop(i,N+1){
  float k=TAU*i/N,dx=w*sn(k),dz=l*cs(k);
  p[i]=project(at(a,x+dx,y,z+dz));q[i]=project(at(a,x+dx*tip,y+h,z+dz*tip));
  if(i){
   float s=.55f+.57f*dot(norm(add(mul(a.x,sn(k)),mul(a.z,cs(k)))),sun)+.28f*(1-tip);
   quad(p[i-1],q[i-1],q[i],p[i],light(c,s,a.d));
   if(i>1)tri(q[0],q[i-1],q[i],light(c,1.13f,a.d));
  }
 }
}
static void limb(Frame a,V p,V b,float thick,float end,U c){
 p=at(a,p.x,p.y,p.z);b=at(a,b.x,b.y,b.z);
 float s=len(a.x);
 V n=norm(sub(b,p)),x=norm(cross(n,a.z));
 Frame f={p,mul(x,s),n,mul(cross(n,x),s),a.d};
 lathe(f,0,0,0,thick,len(sub(b,p)),thick,end,5,c);
}
// Elliptical penumbra reconstructed on the curved ground below each object.
static void shadow(V p,float w,float l,float a,float strength){
 V q=project(p);if(q.z<0||q.y>H*2)return;
 float r=F*q.z*max(w,l)*1.48f;
 float co=cs(a)/w,si=sn(a)/w,c=cs(a)/l,s=sn(a)/l;
 int x0=max(0,q.x-r-1),x1=min(W,q.x+r+2),y0=max(0,q.y-r),y1=min(H,q.y+r+1);
 V o=sub(cam,p);
 for(int y=y0;y<y1;y++)for(int x=x0;x<x1;x++){
  int i=y*W+x;float d=depth[i];if(d<.0023f)continue;
  float k=(x-CX)/F;
  float u=o.x+(fwd.x+right.x*k)/d,v=o.z+(fwd.z+right.z*k)/d;
  float f=sq(u*co-v*si)+sq(u*s+v*c);
  if(f<1)page[i]=blend(page[i],worldLight(0x351c11),strength*sq(1-f)*1.16f);
 }
}
#include "penumbra.h"
#include "pilgrims.h"
// Folded plate hulls. Project the octagonal waterlines of two successive
// decks and light each face in world space.
static void deck(Frame a,float x,float y,float z,float w,float h,float l,float ratio,float rake,U c){
 V A[8],B[8],pos[8];
 float X[]={-.71f,.71f,1,1,.71f,-.71f,-1,-1};
 float Z[]={-1,-1,-.78f,.68f,1,1,.68f,-.78f};
 loop(i,8){
  pos[i]=at(a,x+X[i]*w,y,z+Z[i]*l);A[i]=project(pos[i]);
  B[i]=project(at(a,x+X[i]*w*ratio,y+h,z+Z[i]*l*ratio+rake));
 }
 loop(i,8){
  int j=(i+1)&7;
  V hi=at(a,x+X[i]*w*ratio,y+h,z+Z[i]*l*ratio+rake);
  V normal=norm(cross(sub(hi,pos[i]),sub(pos[j],pos[i])));
  float lit=dot(normal,sun);
  float glint=sq(sq(sq(sat(dot(normal,norm(add(sun,norm(sub(cam,pos[i])))))))));
  float frontal=.499f+.886f*max(-.27f,lit)+.362f*normal.y+.40f*glint;
  U sideColor=light(c,frontal,a.d);
  if(c==0x1b1916||c==0x2d2720){
   float gleam=.045f+.35f*sq(sat(1-dot(normal,norm(sub(cam,hi)))))+.71f*glint;
   sideColor=blend(sideColor,0xc5cdd2,gleam);
  }
  quad(A[i],A[j],B[j],B[i],sideColor);
  if(!casting&&F*len(a.x)>a.d*12){
   fiber(B[i],B[j],unit*1.49f,unit*.96f,fog(blend(0x72533e,0xffe5a9,.61f+lit*.49f),a.d),.82f);
   fiber(A[i],A[j],unit*1.46f,unit*.82f,0x231412,.74f);
   if(F*len(a.x)>a.d*28&&h>.19f){
    V s0=between(B[i],B[j],.17f),s1=between(B[i],B[j],.83f);
    fiber(s0,s1,.62f*unit,unit*.82f,0xffebae,.68f);
    fiber(B[i],A[i],unit*.84f,unit*.89f,0x291d12,.78f);
   }
  }
  if(i>0&&i<7){tri(B[0],B[i],B[j],light(c,1.11f,a.d));tri(A[0],A[j],A[i],light(c,.24f,a.d));}
 }
}
// Drive sprockets sit proud of the tread, with a recessed hub and axle.
// Build a transverse lathe for each bogie.
static void bogie(Frame a,float x,float z,float r,float roll,int m){
 Frame f={at(a,x,.37f,z),a.z,mul(a.x,m),a.y,a.d};
 lathe(f,0,0,0,r,.056f,r,.89f,10,0x594838);
 lathe(f,0,.057f,0,r*.77f,.014f,r*.77f,1,10,0x2b251f);
 lathe(f,0,.072f,0,r*.38f,.036f,r*.38f,.87f,7,0x9a7f61);
 if(F*len(a.x)/max(.1f,a.d)>28)loop(i,5){
  float t=i*TAU/5+roll;
  block(f,.58f*r*sn(t),.079f,.58f*r*cs(t),.012f,.012f,.012f,0xb59b70);
 }
}
static void lightPoint(V p,float radius,U c,float weight){
 V q=project(p);if(q.z<=0||casting)return;
 float r=bounded(F*q.z*radius,1.26f,68);
 for(int y=max(0,q.y-r);y<min(H,q.y+r+1);y++)for(int x=max(0,q.x-r);x<min(W,q.x+r+1);x++){
  int k=y*W+x;if(depth[k]>q.z*1.023f)continue;
  float d=(sq(y-q.y)+sq(x-q.x))/sq(r);
  page[k]=blend(page[k],c,sat((1-d)/(1+12*d))*weight);
 }
}
static void machinery(Frame a,int m,float drive,int heavy,int large,U plate,U hull){
 float extent=large?2.71f:2.27f;
 for(int i=0;i<5;i++){
  float z=(i-2)*.71f-.45f;
  deck(a,m*1.48f,1.087f,z,.336f,.33f,.327f,.69f,-.041f,i%2?hull:plate);
  block(a,m*1.695f,1.26f,z,.117f,.048f,.26f,0x443325);
  block(a,m*1.794f,1.37f,z,.036f,.053f,.25f,0xb8976c);
  block(a,m*1.186f,1.742f,z,.15f,.075f,.219f,plate);
 }
 float forward=extent-.28f;
 for(int n=0;n<3;n++){
  float z=forward+.14f*n;
  block(a,m*.91f,1.16f,z,.18f-.036f*n,.105f-.019f*n,.079f,n==2?0x34291f:plate);
 }
 if(large){
  // Exhaust stacks, curved return pipes and a stepped bridge.
  lathe(a,m*.977f,1.64f,-1.88f,.153f,.72f,.18f,.92f,11,0x8b6749);
  lathe(a,m*.977f,2.34f,-1.88f,.118f,.05f,.148f,1,10,0x27221a);
  limb(a,v(m*1.32f,1.34f,-1.8f),v(m*1.42f,1.87f,-1.62f),.086f,1,0x5d4830);
  limb(a,v(m*1.42f,1.87f,-1.62f),v(m*1.42f,1.87f,.53f),.086f,1,0x705c46);
  limb(a,v(m*1.42f,1.87f,.53f),v(m*1.28f,1.46f,.79f),.084f,1,0xb3946e);
  loop(k,5){
   float z=-1.59f+k*.51f;
   block(a,m*1.42f,1.87f,z,.11f,.11f,.034f,0x493926);
  }
 }
 float br=large?1.66f:1.39f;
 block(a,m*.72f,large?1.581f:1.801f,br+.49f,.044f,.131f,.115f,hull);
 block(a,m*1.14f,1.15f,forward+.08f,.18f,.047f,.08f,0xffb66b);
}
// Two low, forward-facing work lights. Reconstruct the actual sand position
// from the depth buffer, then evaluate the beam in the vehicle's tilted frame.
static void spill(Frame a,int kind){
 if(atten<.046f||casting||a.d<.35f)return;
 float scale=len(a.x),end=kind==ROVER?2.34f:2.85f;
 if(a.d>70*scale)return;
 float x0=W,y0=H,x1=0,y1=0;
 for(int j=-1;j<=1;j+=2)for(int i=-1;i<=1;i+=2)loop(m,2){
  V vert=project(at(a,i*(m?5.55f:1.92f),1.1f+j*(m?4.75f:1.07f),end+(m?13.4f:.11f)));
  if(vert.z<=0){x0=y0=0;x1=W;y1=H;}
  else{x0=min(x0,vert.x);x1=max(x1,vert.x);y0=min(y0,vert.y);y1=max(y1,vert.y);}
 }
 if(x0>=x1||y0>=y1)return;
 V local=sub(cam,a.p);
 float gain=ramp(.045f,.91f,atten)*ramp(70,48,a.d/scale);
 V u=mul(a.x,1/sq(scale)),v0=mul(a.y,1/sq(scale)),w=mul(a.z,1/sq(scale));
 int left=max(0,x0),rightX=min(W,x1+1);
 for(int y=max(0,y0);y<min(H,y1+1);y++){
  V ray=along(fwd,up,(HZ-y)/F);
  for(int x=left;x<rightX;x++){
   int idx=y*W+x;
   if(depth[idx]<.0022f)continue;
   V p=along(local,along(ray,right,(x-CX)/F),1/depth[idx]);
   float ahead=dot(p,w)-end;
   if(ahead<.25f||ahead>13)continue;
   float rad=.31f+.33f*ahead;
   float side=absf(dot(p,u))-1.14f;
   if(absf(side)>rad)continue;
   float rise=dot(p,v0)-1.14f+.266f*ahead;
   float f=(sq(side)+sq(1.27f*rise))/sq(rad);
   float light=sq(sat(1-f))*(1/(1+.055f*sq(ahead-2.3f)));
   if(light<.004f)continue;
   light*=gain*ramp(13,6,ahead);
   V c=pigment(page[idx]);
   page[idx]=tone(along(c,v(134,81,31),light*(.68f+.0047f*c.y)));
  }
 }
}
static void lamps(Frame a,int k){
 if(casting)return;
 float f=k==ROVER?2.27f:2.71f;
 for(int m=-1;m<=1;m+=2){
  V p=at(a,m*1.146f,1.154f,f+.125f);
  lightPoint(p,len(a.x)*(.18f+.67f*atten),0xffcd86,.69f+atten*.45f);
  lightPoint(p,len(a.x)*.141f,0xfff9da,1.4f);
  lightPoint(at(a,m*1.02f,1.15f,-f-.31f),len(a.x)*.265f,0xff7229,.58f+atten*.66f);
  if(k>ROVER)lightPoint(at(a,m*.977f,2.402f,-1.89f),len(a.x)*.104f,0xffb743,.54f+.35f*sn(now*4));
 }
}
#include "fittings.h"
static void truck(Frame a,int k,float drive){
 int big=k>=HARVESTER,heavy=k==CARRIER;
 float scale=len(a.x),detail=F*scale/max(a.d,.5f);
 int close=detail>5.6f&&!casting;
 if(!casting){
  float inv=1/sq(max(scale,.001f));
  rigOrigin=a.p;rigX=mul(a.x,inv);rigY=mul(a.y,inv);rigZ=mul(a.z,inv);
  machineryDetail=ramp(4,27,detail);
 }
 U hull=heavy?0x716354:big?0xa88261:0x9d7956,plate=heavy?0x514536:0x876648,dark=0x332d26,vent=0x1b1916;
 float half=big?2.71f:2.27f;
 deck(a,0,.37f,0,1.29f,.49f,half,.94f,-.095f,dark);
 deck(a,0,.78f,-.16f,1.69f,.56f,half,.94f,-.08f,plate);
 deck(a,0,1.33f,-.23f,1.61f,.41f,half*.97f,.81f,-.21f,hull);
 deck(a,0,1.72f,-.28f,1.29f,.096f,half*.75f,.94f,-.1f,plate);
 if(!big){
  deck(a,0,1.65f,1.27f,1.09f,.25f,.78f,.88f,-.17f,vent);
  deck(a,0,1.90f,1.13f,1.02f,.12f,.74f,.89f,-.06f,hull);
 }else{
  deck(a,0,1.72f,-.49f,1.22f,.29f,1.64f,.88f,-.14f,hull);
  deck(a,0,2.01f,-.55f,.99f,.035f,1.41f,1,0,dark);
  deck(a,0,1.43f,1.76f,1.32f,.24f,.48f,.87f,-.11f,vent);
  deck(a,0,1.67f,1.65f,1.21f,.14f,.57f,.84f,-.07f,hull);
  deck(a,0,.14f,half+.07f,1.37f,.45f,.55f,.97f,-.16f,dark);
 }
 if(close){
  float end=half-.21f;
  block(a,0,1.04f,end,.816f,.19f,.042f,vent);
  loop(i,6)block(a,0,.888f+.062f*i,end+.063f,.791f,.014f,.026f,plate);
  for(int m=-1;m<=1;m+=2){
   block(a,m*.973f,1.031f,end+.032f,.10f,.205f,.062f,hull);
   block(a,m*.68f,1.016f,end+.102f,.029f,.184f,.031f,hull);
  }
 }
 int belts=big?(heavy?4:3):2;
 float extent=big?2.97f:2.37f,step=extent*2/belts;
 for(int m=-1;m<=1;m+=2){
  float x=m*(big?1.62f:1.39f);
  if(close)machinery(a,m,drive,heavy,big,plate,hull);
  loop(j,belts){
   float z=(j-(belts-1)*.5f)*step;
   float length=step*.46f;
   deck(a,x,-.08f,z,.36f,.25f,length*.79f,1.19f,0,vent);
   block(a,x,.38f,z,.422f,.241f,length,dark);
   deck(a,x,.62f,z,.43f,.22f,length,.82f,0,dark);
   deck(a,x,.76f,z,.427f,.21f,length,.88f,-.068f,hull);
   if(close){
    block(a,x+m*.428f,.37f,z,.019f,.152f,length*.83f,vent);
    loop(n,4){
     float shift=length*(n-1.5f)*.421f;
     bogie(a,x+m*.449f,z+shift,.173f,drive*4.8f/scale,m);
    }
    loop(n,11){
     float t=drive*3.95f/scale;
     float off=length*((n+t-fl(t))/5.5f-1);
     block(a,x+m*.43f,.15f,z+off,.04f,.057f,.031f,0x604e3e);
     block(a,x+m*.43f,.59f,z-off,.034f,.053f,.033f,0x5f4e3d);
    }
    loop(n,5){
     float t=drive*4/scale;
     block(a,x,.165f+.095f*(n+t-fl(t)),z+length+.012f,.427f,.024f,.023f,0x5a5043);
    }
    block(a,x,.98f,z,.34f,.025f,length*.057f,dark);
    block(a,x+m*.29f,.807f,z,.18f,.047f,.053f,plate);
   }
  }
  deck(a,1.42f*m,1.02f,-.54f,.335f,.33f,half*.82f,.84f,0,hull);
  if(big){
   deck(a,m*1.35f,.7f,2.24f,.51f,.31f,.83f,.82f,.08f,hull);
   block(a,m*.78f,.56f,3.13f,.752f,.122f,.16f,plate);
   block(a,m*.757f,.318f,3.28f,.72f,.21f,.142f,vent);
  }
  if(!casting){
   block(a,m*1.122f,1.138f,half-.126f,.17f,.045f,.054f,0xffd997);
   V lamp=project(at(a,m*1.16f,1.161f,half-.05f));
   if(lamp.z>0)fiber(lamp,add(lamp,v(max(1,.15f*detail),0,0)),max(1,detail*.056f),.44f,0xffedb5,1);
  }
  if(close){
   loop(i,9){
    float z=-half*.84f+i*.157f*half;
    block(a,m*1.622f,1.196f,z,.18f,.174f,.052f,plate);
    block(a,m*1.212f,1.751f,z,.127f,.041f,.074f,dark);
   }
   block(a,m*1.751f,1.24f,-.42f,.059f,.08f,half*.74f,dark);
   block(a,m*1.794f,1.31f,-.42f,.041f,.033f,half*.81f,hull);
   block(a,m*1.043f,1.582f,2.08f,.044f,.108f,.1f,plate);
   for(int j=0;j<4;j++)block(a,m*.66f,.962f+j*.092f,-half-.19f,.437f,.028f,.071f,vent);
   if(big){
    loop(i,11)block(a,m*(.091f+i*.133f),.327f,3.419f,.025f,.242f,.037f,dark);
    loop(i,7){
     float a0=drive*3/scale+i*TAU/7;
     block(a,m*.731f,.327f+.209f*cs(a0),3.318f+.167f*sn(a0),.705f,.039f,.038f,0x796047);
    }
   }
  }
 }
 if(close){
  deck(a,0,big?2.08f:1.911f,big?-1.02f:.26f,.722f,.241f,.528f,.88f,-.096f,hull);
  deck(a,0,big?2.306f:2.131f,big?-1.084f:.183f,.65f,.125f,.437f,.87f,-.064f,0x2d2720);
  deck(a,0,big?2.431f:2.256f,big?-1.135f:.133f,.637f,.084f,.456f,.81f,-.041f,hull);
  if(heavy)lathe(a,0,2.49f,-1.28f,.38f,.29f,.354f,.78f,14,plate);
 }
 fittings(a,big,heavy,detail,plate,hull);
 if(detail>4&&!casting){
  loop(i,big?10:6)block(a,0,big?2.06f:1.82f,(big?.65f:-.35f)-i*.265f,big?.813f:.93f,.039f,.062f,hull);
  for(int m=-1;m<=1;m+=2){
   block(a,.846f*m,1.817f,-1.33f,.183f,.132f,.407f,plate);
   if(big)lathe(a,m*.72f,1.82f,-1.53f,.264f,.345f,.344f,.91f,9,dark);
   if(heavy)deck(a,m*1.12f,1.49f,-1.01f,.25f,.72f,1.28f,.89f,-.18f,hull);
   V high=at(a,.87f*m,2.33f+.18f*m,-1.06f);
   line3(at(a,.87f*m,1.71f,-1.04f),high,1.28f*unit,0x39251a);
  }
 }
}
#include "shale.h"
static void cast(void){
 loop(i,CAP){
  Animal*b=folk+i;
  if(!b->active)continue;
  Animal extra;
  if(scene.type){
   V delta=sub(b->p,scene.center);
   float ds=len(delta);
   float screen=scene.type==EAT_RIG?ramp(.99f,.77f,scene.phase):1;
   if(ds<(b->type<3?1.54f:2.12f)*scene.R*screen||zdist(b->p)<2.5f*scene.R*screen)continue;
   extra=*b;b=&extra;
   if(b->type<3){
    float retreat=scene.t*1.26f*screen;
    b->a=angle(b->a+angle(arc(delta.x,delta.z)-b->a)*ramp(.02f,.53f,scene.t)*screen);
    b->p=ground(along(b->p,dir(b->a),retreat));
    b->walk+=retreat*3.75f;b->fear=1;
   }
  }
  float z=zdist(b->p);int k=b->type;
  float s=factor(k);
  // Avoid putting the camera into the cargo bed when the worm passes underneath.
  float offset=absf(dot(sub(b->p,cam),right));
  if(k>=ROVER&&eye!=1){
   float zhead=zdist(head);
   if(z<zhead-.51f*girth&&offset<2.85f*s+.48f*girth)continue;
   if(eye==2&&z<3.72f*s)continue;
  }
  if((eye!=1&&z<2.68f*s)||(eye==1&&k>=ROVER&&z<1.82f*s)||z<.28f||z>(k>=ROVER?745:315)||absf(dot(sub(b->p,cam),right))>z*CX/F+4*s)continue;
  if(k<3&&z<90)shadow(b->p,.46f,.66f,b->a,.48f);
  if(k>=3){
   if(z<164*s)treadShade(b->p,b->a,s,k>=HARVESTER,.96f);
   else shadow(b->p,2.24f*s,3.64f*s,b->a,.68f);
  }
  Frame a=orient(lift(b->p,1.06f*b->fall*s),b->a,s*max(.2f,1-b->fall*.45f));
  if(k<3){tilt(&a,b->fall*1.71f,b->fall*.7f);}
  else{
   V p=ground(along(b->p,a.z,1.78f)),q=ground(along(b->p,a.z,-1.78f));
   V l=ground(along(b->p,a.x,-1.18f)),r=ground(along(b->p,a.x,1.18f));
   if(k>=HARVESTER&&i==rigPulse.i&&rigPulse.audible){
    float stroke=max(rigPulse.shock,rigPulse.echo);
    float heave=stroke*sn(stroke*TAU);
    a.p.y+=.027f*s*heave;tilt(&a,.011f*heave,0);
   }
   tilt(&a,(p.y-q.y)/(s*3.56f)+b->fall*.93f,(l.y-r.y)/(2.36f*s)+.006f*sn(b->walk)+b->fall*.61f);
  }
  if(z<108*s){
   footPlane=b->p;
   planeN=v((b->p.y-sand(b->p.x+.77f,b->p.z))/.77f,1,(b->p.y-sand(b->p.x,b->p.z+.77f))/.77f);
   beginCast();
   if(k<3)footSoldier(a,b);else truck(a,k,b->walk);
   finishCast(z,s,k<3?1.08f:1);
  }
  if(k<3)footSoldier(a,b);
  else{
   spill(a,k);material=ALLOY;truck(a,k,b->walk);material=PLAIN;lamps(a,k);
  }
 }
}
// Bevelled cornices and fluted faces are continuous in azimuth. Major
// fractures persist through the stack. Individual sediment beds break up
// the silhouette within each fracture.
static void crag(V p,float w,float h,U seed){
 float d=zdist(p);if(d<.51f*w||d>2210||absf(dot(right,sub(p,cam)))>d*CX/F+1.74f*w)return;
 material=ROCK;
 int n=w>46?39:17;
 V prev[49],row[49],old[49],pos[49];
 float t=rand01(seed)*3,shape=rand01(seed+419);
 float layers[]={0,.24f,.37f,.41f,.44f,.6f,.76f,.81f,.91f,.93f,.98f,1,1};
 float ledge[]={1.18f,.97f,.82f,.81f,.73f,.71f,.68f,.64f,.624f,.654f,.582f,.51f,0};
 float haze=sat(.626f*fogginess(d)+.37f*ramp(890,1920,d));
 float f=.25f+.12f*sn(t*3);
 loop(j,13){
  float k=layers[j];
  loop(i,n+1){
   float a=TAU*(i%n)/n+t;
   U key=i%n+seed;
   float range=.89f+.17f*sn(a*3)+.18f*rand01(key)+.042f*rand01(key+911*j)+.066f*sn(9*a+.4f*k);
   float r=w*ledge[j]*range*(1+.27f*(shape-.4f)*k);
   float top=h*(.965f+.022f*sn(a*3)+.043f*rand01(key+22)+.04f*cs(a));
   V q=add(p,v(r*sn(a)+.11f*k*w,k*top+.012f*h*rand01(key+j*43),r*cs(a)*.79f));
   if(j==12)q=lift(p,h*1.02f);
   pos[i]=q;row[i]=project(q);
   if(j&&i){
    V normal=norm(cross(sub(pos[i-1],q),sub(old[i],q)));
    // Twisted rock faces can expose either triangle along a fold.
    // Depth-test both, including the seam at the rear meridian.
    float lit=dot(normal,sun);
    float b=rand01(i*42+seed);
    float l=.12f*sn(a*7)+.17f*b+.044f*rand01(j+seed)+.17f*k+.06f*sn(j*.75f+i*.53f);
    float sunlit=ramp(-.215f,.40f,lit+.245f*sn(a*5)+.118f*sn(k*3));
    U c=blend(0x25151a,0x8f4227,l+.27f*lit);
    c=blend(c,blend(0xaf4823,0xffb96c,.194f+.53f*lit+.4f*l),sunlit);
    c=blend(c,0xf3b273,.024f+.93f*haze);
    c=blend(c,0xe9b582,(1-haze)*ramp(.53f,0,k)*.71f);
    quad(prev[i-1],row[i-1],row[i],prev[i],c);
   }
  }
  loop(i,n+1){prev[i]=row[i];old[i]=pos[i];}
 }
 material=PLAIN;
}
static void outpost(V p,float s,float a){
 material=ROCK;
 Frame f=orient(p,a,s);
 U stone=0x815139;
 block(f,0,.1f,0,4.2f,.96f,1.64f,0x45291a);
 loop(i,7){
  float x=i*1.08f-3.24f,h=.6f+rand01(7+i)*1.11f;
  block(f,x,h*.45f,-1.3f,.6f,h*.63f,.9f,stone);
  if(i%2)lathe(f,x,h,-1.24f,.56f,.76f,.56f,.64f,7,stone);
 }
 lathe(f,.5f,.8f,0,2.36f,.83f,1.82f,.93f,13,stone);
 loop(i,6){
  float k=i/6.f;
  lathe(f,.5f,1.63f+1.52f*k,0,2.22f*root(1-k*k),.26f,1.71f*root(1-k*k),root((1-sq(k+1.f/6))/(1-k*k)),14,stone);
 }
 lathe(f,-1.7f,1,-.45f,.78f,2.69f,.88f,.28f,9,0x643820);
 lathe(f,2.68f,1,-.67f,.55f,3.73f,.54f,.12f,8,0x54321d);
 line3(at(f,2.67f,4.6f,-.65f),at(f,2.73f,5.12f,-.65f),unit*1.34f,0x3d2516);
 for(int i=-3;i<=3;i++)block(f,i*.71f,1,-2.18f,.033f,.055f,.028f,0xffcb7c);
 material=PLAIN;
}
static void wing(V p,float a,float s,float phase){
 Frame f=orient(p,a,s);tilt(&f,.13f,sn(now*.55f+phase)*.28f);
 limb(f,v(0,0,-2.38f),v(0,.1f,.7f),.047f,5,0x32261d);
 limb(f,v(0,.1f,.66f),v(0,.04f,1.61f),.28f,.31f,0xc18759);
 block(f,0,.185f,.63f,.197f,.138f,.39f,0x2f2116);
 for(int j=-1;j<=1;j+=2)loop(i,2){
  float t=now*23+phase+i*.92f,flap=.57f*sn(t),l=(i?2.96f:3.51f)*cs(flap);
  V r=at(f,.19f*j,.1f,.33f-.5f*i),end=at(f,l*j,.2f+sn(flap)*3,-i*1.03f);
  V mid=between(r,end,.59f);mid.y+=.28f*s;
  V chord=along(mid,f.z,-.455f);
  quad(project(r),project(mid),project(end),project(chord),fog(0x614127,f.d));
  line3(r,mid,1.4f*unit,fog(0xb28a5e,f.d));line3(mid,end,unit*1.28f,fog(0xb98754,f.d));
 }
}
static void horizon(int cover){
 loop(i,nMesas){
  Mesa m=mesas[i];float dist=len(sub(m.p,cam));
  if(dist>2110||zdist(m.p)<-m.r)continue;
  float h=m.h*.54f*ramp(1560,860,dist);
  if(h<.5f)continue;
  float base=min(-32,m.p.y-34);
  V p=v(m.p.x,base,m.p.z);
  crag(p,m.r*.72f,h+32,m.id);
  if((m.id%3==0||m.id==7911)&&dist<1360){
   V q=ground(along(m.p,dir(2.47f),m.r*.94f));float k=ramp(1360,960,dist);
   if(k>.04f&&zdist(q)>4)outpost(lift(q,-1.2f),min(6,m.r*.046f)*k,.14f);
  }
  loop(j,8){
   float a=j*TAU/8+rand01(m.id+33);
   V q=along(p,dir(a),m.r*(.36f+.24f*rand01(m.id+j+7)));
   float tall=h*(.24f+.69f*rand01(m.id+181*j));
   crag(q,m.r*(.165f+.17f*rand01(j+m.id)),tall+30,m.id+442*j);
  }
 }
 if(cover){
  loop(i,4){
   float t=(i*.89f+.7f-.48f*now);t-=fl(t/12.2f)*12.2f;
   Frame f=orient(land(-6.77f+t,cam.z+8.64f+t*.31f+.28f*cs(.31f*now)), -1.91f,.42f);
   shadow(along(f.p,v(.22f,0,-.09f),1),.105f,.45f,1.97f,.61f);
   person(f,0,now*5.26f+.7f*i,.19f,i);
  }
 }else{
  loop(i,CAP){
   Animal*b=folk+i;if(!b->active||b->type<HARVESTER||b->id%3==0)continue;
   float a=now*.192f+b->phase;V p=along(b->p,dir(a),117);
   p.y=max(p.y+28+8*cs(a*3),sand(p.x,p.z)+10);
   float z=zdist(p);if(z<16||z>535||absf(dot(sub(p,cam),right))>z*CX/F+7)continue;
   wing(p,angle(a+1.57f),min(1.49f,1.49f*ramp(535,384,z)),i);
  }
 }
}

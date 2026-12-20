// SUNSLIP. World distances in metres, +Z down course, +Y up.
#include "maths.h"
#ifdef PHONE
enum {MAXW=360,MAXH=764};
#else
enum {MAXW=1200,MAXH=2160};
#endif
static int W=360,H=764,wide,mobile,calm,studio;
static float cx,cy,unit,clockT;
static U page[MAXW*MAXH];
static float depth[MAXW*MAXH];
static int ri(float f){return fl(f+.5f);}
static float signedRand(U n){return 2*rand01(n)-1;}
static float inert(float k,float dt){return 1-1/(1+k*dt*(1+k*dt*.54f));}
static float noise(float x,float z){
 int i=fl(x),j=fl(z);U a=i*7919u+j*21587u;
 float u=ease(x-i),t=ease(z-j);
 return mix(mix(signedRand(a),signedRand(a+7919),u),mix(signedRand(a+21587),signedRand(a+29506),u),t);
}
static float downX,downY;
void size(int w,int h){
 int prevW=W,prevH=H;
 W=bounded(w,160,MAXW);H=bounded(h,160,MAXH);cx=W*.5f;cy=H*.5f;
 downX*=W/(float)prevW;downY*=H/(float)prevH;
 wide=0;unit=min(W/360.f,H/560.f);
}
enum {TITLE,COUNTDOWN,RUN,COAST,RESULT,PAUSED};
enum {LEFT=1,RIGHT=2,POWER=4,BRAKE=8,ESC=16,ENTER=32,SOUND=64};
enum {N=5,TRACE=100};
#define STEP (1.f/120)
typedef struct {V p;float yaw,pitch,bank;} Crumb;
typedef struct{
 V p;float vx,vy,speed,yaw,bank,pitch,dodge,charge,thrust,bump,boost,slow,energy;
 float steer,pace,done,respawn,shock,smoke;
 int passes,trail,broken,dead,scrape,closest;
 Crumb trace[TRACE];
} Racer;
static Racer team[N];
#define ship (team[0])
static struct{U tag;float record;int sound;} file;
static int mode,prior,keys,mute,frameNo,pointer,high,eventId,pressed,hot,peak,smashes;
static float stick,pull,dragX,dragY,stageTime,raceTime,elapsed,shake,kick,jet,checkT,hitT,slip,white;
static float velCam,panCam,bankCam,trackY,camSlope;
static V cam,look,axis;
static float focus,hz,twist,yawCam;
static const U pen=0x241b29;
// Curved, continuous rock shelves. Both rendered faces and physics
// sample these banks in world metres. No invisible correction to steering.
// Sections are keyed to world distance. Fade the relief at each shoulder
// so the physics and the distant skyline cross a border continuously.
enum {VAULT,BASIN,STEPS,RIFT,GORGE};
typedef struct {int kind;float strength,phase;} Reach;
static Reach reachAt(float z){
 if(z<1290)return (Reach){0};
 float u=(z-1290)*(1.f/2380.f);
 int i=fl(u);
 float f=u-i;
 // Alternate the approaches to the gorge on subsequent laps.
 // A retry always sees the same landmarks.
 int lap=i/5;
 int kind=(i+(lap?2*(hash(lap+7041u)%2):0))%5;
 return (Reach){kind,ramp(0,.17f,f)*ramp(1,.83f,f)*(.85f+.15f*rand01(i+53u)),rand01(i+141u)*TAU};
}
static float channel(float z){
 float intro=ramp(1040,1970,z);
 Reach a=reachAt(z);
 float bend=a.kind==RIFT?a.strength*15*sn(z*.0064f+a.phase):0;
 if(a.kind==GORGE)bend=13*a.strength*sn(z*.0052f+a.phase);
 return bend+intro*(57*sn(.00184f*z-.96f)+41*sn(.00325f*z-1.79f)
          +10*sn(.0068f*z+.14f)+21*sn(.00121f*z+1));
}
static float narrows(float z){
 float a=.57f+.42f*sn(.00162f*z-2.05f)+.24f*sn(.00325f*z-1.6f);
 return ramp(.27f,.88f,a);
}
static float margin(float z){
 if(z<0)return 109;
 float k=narrows(z),t=ramp(2500,18200,z);
 float span=mix(103+17*sn(z*.0054f),44+7*sn(z*.0078f)-10*t,k);
 span+=15*ramp(1950,850,z);
 Reach a=reachAt(z);
 if(a.kind==GORGE)return mix(span,58+9*sn(.0071f*z+a.phase),a.strength);
 if(a.kind==BASIN)return span+a.strength*(25+10*sn(.006f*z+a.phase));
 if(a.kind==RIFT)return mix(span,76+17*sn(z*.009f+a.phase),a.strength);
 if(a.kind==STEPS)return span+a.strength*(11+6*sn(.008f*z+a.phase));
 return mix(span,56+8*sn(.006f*z+a.phase),a.strength*.67f);
}
static float wall(float z,int sign){
 return channel(z)+sign*(margin(z)+4*sn(.015f*z+sign*2)+1.7f*sn(.027f*z+sign));
}
static float terrain(float x,float z){
 float lift=0;
 Reach a=reachAt(z);
 if(a.strength>0){
  float t=a.phase+z*.0067f;
  if(a.kind==BASIN){
   float bank=bounded(x-channel(z),-155,155);
   lift=13*sn(t)+.00082f*bank*bank+2*sn(t*2+.021f*bank);
  }else if(a.kind==STEPS){
   float hill=sn(t*.91f);
   lift=12*ramp(-.84f,.82f,hill)+5*ramp(-.45f,.37f,sn(1.7f*t+.004f*x));
  }else if(a.kind==GORGE){
   lift=-18+9*sn(.94f*t)+3*sn(t*1.4f+.009f*x);
  }else if(a.kind==RIFT){
   lift=8*sn(.8f*t)+4.5f*sn(1.6f*t+.009f*x);
  }else lift=5.8f*sn(t*.93f)-3.7f*sn(t*1.71f+.006f*x);
 }
 return a.strength*lift+3.0f*sn(z*.0064f)+2.61f*sn(.0106f*z+1)+1.7f*sn(.014f*z+.0053f*x)
      +.55f*sn(.034f*x+.023f*z)+.34f*noise(x*.049f,z*.042f)+.14f*noise(x*.12f,z*.071f);
}
static V ground(float x,float z){return v(x,terrain(x,z),z);}
typedef struct {float x,z,r,h,tilt;int id,fragile;} Spire;
static int smashed[128];
// Keep the first sightline open, build up to a full field inside the
// arches, then leave room to see the basin. IDs stay stable for debris.
static int hasSpire(int id){
 int row=id/3,slot=id%3;
 if(row<7){
  if(slot==0)return row!=2&&row!=5;
  if(slot==1)return row==2||row==5;
  return !(row&1);
 }
 if(row>=14&&row<21){
  if(slot==0)return row!=14&&row!=18;
  if(slot==1)return row%3!=0;
  return row%3!=1;
 }
 return 1;
}
static int shattered(int id){return smashed[(U)id%COUNT(smashed)]==id;}
static int presentSpire(int id){return hasSpire(id)&&!shattered(id);}
// Change what grows in an existing slot, never how many gaps remain.
// The opening rock and breakable shard stay familiar.
enum {CHALK,SHARD,SEEDPOD,GLASS,ROLLER,CROWN};
static int species(int i){
 int row=i/3;
 if(i%3==2){
  if(!row)return SHARD;
  return row%3==2?SEEDPOD:row%3==1?GLASS:SHARD;
 }
 if(row>=15&&row%5==0&&i%3==0)return ROLLER;
 if(row>=4&&((i%3==1&&row%3!=0)||(i%3==0&&row%6==4)))return CROWN;
 return CHALK;
}
static float rollOffset(int i,float time){
 return 9*sn(time*1.38f+rand01(i+192u)*TAU);
}
static Spire spikeAt(int i,float time){
 U w=hash((U)i+381);int b=i%3;
 int n=i/3;
 float z=516+n*187+(b==0?0:b==1?83:123)+signedRand(w+1)*32;
 float gap=margin(z),t=ramp(1750,14000,z);
 int edge=b==1;
 float side0=rand01(w+5)<.5f?-1:1;
 float x=(edge?side0*(.62f+rand01(w+7)*.31f):signedRand(w+11)*.65f)*gap;
 float r=edge?4+rand01(w+2)*8:4.4f+rand01(w+3)*4+1.4f*t;
 float h=(edge?52:32)+rand01(w+37)*50;
 int weak=b==2;
 if(weak){r=2.6f+rand01(w+76)*1.82f;h=r*(.95f+1.91f*rand01(w+22));}
 if(i==0){x=25;r=8;}
 if(i==2)x=-2;
 if(i==3){x=-22;r=9;}
 if(i==9){x=-29;r=8;}
 if(i==12){x=24;r=6;}
 if(i==18){x=12;r=6;}
 float tilt=(edge?-side0:(signedRand(w)>0?1:-1))*(.12f+.25f*rand01(w+17));
 switch(species(i)){
  case SEEDPOD:h=r*2.44f;tilt=0;break;
  case GLASS:h=3.4f*r;tilt=0;break;
  case CROWN:h=33+2.3f*r;tilt*=.31f;break;
  case ROLLER:
   r=min(r,6.6f);h=r*2;tilt=0;
   x=bounded(x,-gap+r+18,gap-r-18)+rollOffset(i,time);
   break;
 }
 return (Spire){channel(z)+x,z,r,h,tilt,i,weak};
}
static Spire spike(int i){return spikeAt(i,raceTime);
}
static void cue(int id);
#include "race.h"
#include "raster.h"
#include "planet.h"
#include "hangar.h"
#include "vapor.h"
#include "type.h"
#include "pilot.h"
#include "sound.h"

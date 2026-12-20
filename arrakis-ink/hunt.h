// Game state. The simulation runs at 120 Hz, independent of drawing and of audio.
enum{COVER,PLAY,PAUSE,CONFIRM,LOST};
enum{FREMEN,HARKONNEN,SARDAUKAR,ROVER,HARVESTER,CARRIER,RIVAL};
static const char*kind[]={"FREMEN","HARKONNEN","SARDAUKAR","SPICE TRUCK","HARVESTER","HEAVY HARVESTER","SANDWORM"};
static const float limit[]={0,0,0,0,68,116,195},food[]={.72f,.86f,1.02f,3.35f,6.8f,12.3f};
static float factor(int k){return k<3?1:k==ROVER?1.17f:k==HARVESTER?3.35f:5.43f;}
static float mouthSize(float size){return size*.045f;}
// Slow the increase in girth as length grows. Each doubling still
// changes the geometry, camera, turning circle and swallowing radius.
static float radiusOf(float size){
 if(size>3.40282e38f)size=3.40282e38f;
 if(size<=550)return mouthSize(min(154,size))+max(0,size-154)*.009f;
 float x=1+(size-550)/500,r=mouthSize(154)+396*.009f;
 while(x>=2){x*=.5f;r+=3.11916f;}
 float a=(x-1)/(x+1),b=a*a;
 return r+9*a*(1+b*(1.f/3+b*(.2f+b*(1.f/7+b/9))));
}
static float spacingFor(float size){
 return .36f+.024f*min(size,550)+max(0,radiusOf(size)-radiusOf(550))*.8f;
}
static double milestone(double m){
 double next=250;
 while(next<=m)next*=2;
 return next;
}
typedef struct{V p;float a,walk,speed,fear,phase,fall;int type,active;U id;V home;float route;int cx,cz;float landing;
 // One stagger per pass. Negative means recovered but still inside the wake.
 float stagger;
} Animal;
enum{CAP=648};
static Animal folk[CAP];
typedef struct {Animal actor;float age,span;} Catch;
static Catch catch[18];static int gulp;
static int mode,mute,eye,reduced,level,eaten[7],touch,keys;
static double mass,shownSize,distRun;
static float girth,speed,heading,turn,elapsed;
static float dive,charge,burst,leap,shake,chew,freeze,combo,till;
static float intro,headHeight,huntYaw,camY,swell,lastMass,banner,warning,stopTime,streakTime;
static int diving,fly,chain,target=-1,recent,nextStage,tut,learned,largest;
static V head;
static float lastX,lastY,finger,grip,padX,padY;
static float padRadius(void){return min(W,H)*(wide?.133f:.154f);}
static int pressed,held;
// The same three bearings are used for the demonstration and live input.
// Tutorial state is presentation-only. It never writes to the pilot axes.
typedef struct {
 float clock,rest,x,y,press,ring,release,originX,originY;
 int user,turned,pulled;
} ThumbGuide;
static ThumbGuide gesture;
static void resetGesture(void){gesture=(ThumbGuide){0};}
static void updateGesture(float dt){
 if(!touch)return;
 float t=gesture.clock,oldTime=t;
 int wasDemo=!gesture.user&&!pressed;
 int moving=pressed&&(absf(padX)>.005f||absf(padY)>.14f);
 if(pressed)gesture.release=0;
 if(moving){
  gesture.user=1;
  gesture.turned|=absf(padX)>.005f;
  gesture.pulled|=held;
  gesture.rest=0;
 }else if(!pressed)gesture.rest+=dt;
 // A pilot who steers immediately can still see the dive once at rest.
 if(gesture.user&&!pressed&&gesture.turned&&!gesture.pulled&&t<3.70f&&gesture.rest>.68f&&elapsed<9){
  gesture.user=0;t=2.84f;
 }
 if(gesture.user&&gesture.pulled)t=6;
 if(!gesture.user&&!pressed)t+=dt;
 gesture.clock=t;
 float x=0,y=0,pressure=0,filling=0;
 if(pressed||gesture.user){
  x=bounded(padX,-1,1);y=padY>0?sat(padY/.79f):max(-.56f,padY*.50f);
  if(held)y=max(.83f,y);
  pressure=pressed;filling=held?charge:0;
 }else if(t<5.5f){
  float left=ramp(.46f,1.06f,t)*ramp(1.70f,1.22f,t);
  float right=ramp(1.70f,2.18f,t)*ramp(2.85f,2.34f,t);
  x=right-left;
  y=ramp(3.05f,3.59f,t)*ramp(4.77f,4.45f,t);
  pressure=ramp(.14f,.42f,t)*ramp(4.60f,4.44f,t);
  filling=ramp(3.49f,4.41f,t)*ramp(4.6f,4.45f,t);
 }
 gesture.release=max(0,gesture.release-dt);
 int lift=wasDemo?(oldTime<4.45f&&t>=4.45f):
                   (gesture.ring>.14f&&filling==0&&!pressed);
 if(lift&&!reduced){
  gesture.release=.43f;gesture.originX=gesture.x;gesture.originY=gesture.y;
 }
 float response=reduced?1:min(1,dt*(pressed?54:23));
 gesture.x=mix(gesture.x,x,response);gesture.y=mix(gesture.y,y,response);
 gesture.press=mix(gesture.press,pressure,min(1,dt*18));gesture.ring=filling;
}

static void grit(V p,V speed,float r,float life,U color,int type);
static void spray(V p,float power,int n,int debris);
static void note(int id,float power);
static void clearParticles(void);
static const float step=1.f/120;
typedef struct{V p;double along;float yaw,raise;} Bend;
static Bend path[1152];
static int cur;
static Bend trail(float d){
 double f=distRun-d;
 int a=0,b=COUNT(path)-1;
 while(b-a>1){int i=(a+b)/2;if(path[(cur-i+COUNT(path))%COUNT(path)].along>f)a=i;else b=i;}
 Bend x=path[(cur-a+COUNT(path))%COUNT(path)],y=path[(cur-b+COUNT(path))%COUNT(path)];
 float k=sat((f-x.along)/(y.along-x.along-.00001f));
 return (Bend){between(x.p,y.p,k),f,x.yaw+k*angle(y.yaw-x.yaw),mix(x.raise,y.raise,k)};
}
static void resetPath(void){
 cur=distRun=0;
 loop(i,COUNT(path)){
  float d=i*.26f;
  path[(COUNT(path)-i)%COUNT(path)]=(Bend){ground(along(head,dir(heading),-d)),-d,heading,.22f};
 }
}
enum{REGION=334,REACH=3};
typedef struct{
 V p,track[52];float a,size,pace,cycle,grace,lock,swallowed,alert,run;int idx;
} Rival;
static Rival worms[10];
static int threat,quarry,slayer;
static float dying,pulse,alertDist,roar,chargeTime,momentum;
static float groundStep;
static int sectorX,sectorZ,placedX,placedZ;
static U taken[312],countTaken;
static void removed(U id){taken[countTaken%COUNT(taken)]=id;countTaken++;}
static int missing(U id){loop(i,COUNT(taken))if(taken[i]==id)return 1;return 0;}
// One spice bed per streamed sector. Its seed and position outlive the
// harvester, even on a return visit after that machine has been eaten.
enum {SPAN=2*REACH+1};
typedef struct {float x,z;U seed;int heavy;} Bed;
static Bed beds[SPAN*SPAN];
static int bedSlot(int x,int z){
 return (x%SPAN+SPAN)%SPAN+SPAN*((z%SPAN+SPAN)%SPAN);
}
static void addBeast(int type,float x,float z,float a,U id){
 if(type==HARVESTER||type==CARRIER)
  beds[bedSlot(placedX,placedZ)]=(Bed){x,z,hash(id+world)|1u,type==CARRIER};
 if(id&&missing(id))return;
 loop(i,CAP)if(!folk[i].active){
  Animal *b=folk+i;V p=land(x,z);
  *b=(Animal){p,a,rnd()*6,type<3?1.64f:.8f,0,rnd()*6,0,type,1,id,p,a,placedX,placedZ};
  if(id==1||id==3||id==6)b->phase=0;
  return;
 }
}
static void camp(int x,int z){
 placedX=x;placedZ=z;beds[bedSlot(x,z)].seed=0;
 if(x==0&&z==0){
  // A small escort leads to a slow loaded truck, then the first thumper.
  addBeast(HARKONNEN,.12f,21,0,1);
  addBeast(HARKONNEN,-3.6f,26,2.51f,2);
  addBeast(HARKONNEN,-.33f,29,0,3);
  addBeast(HARKONNEN,7.9f,44,-2.59f,4);
  addBeast(HARKONNEN,-7.4f,47.5f,2.96f,5);
  addBeast(ROVER,.18f,54,0,6);
  addBeast(HARVESTER,-22,76,2.21f,8);
  addBeast(HARKONNEN,-11.3f,65.7f,2.56f,9);
  addBeast(HARKONNEN,-4.1f,73.5f,2.25f,10);
  return;
 }
 U a=hash(x*2017u+z*9209u+world);
 if(a%10<2&&!(x==0&&z==1))return;
 float X=(x-.31f+.62f*rand01(a+1))*REGION,Z=(z-.31f+.62f*rand01(a+11))*REGION;
 if(x==0&&z==1){X=64;Z=317;}
 if(blocked(land(X,Z),45)>=0)return;
 int k=(a>>18)%3;
 int n=4+((a>>5)%3);
 float dir0=rand01(a+2)*TAU;
 if(x==0&&z==1){dir0=-.85f;k=HARKONNEN;}
 U base=(a|0x40000000u)^0x2291;
 int t=(x==0&&z==1)?12:(a>>10)%14;
 // Broad work sites have two shifts. Sparse patrol spacing stays unchanged.
 int gathering=(t>=8&&rand01(a+114)<.39f)||(x==0&&z==1);
 if(t>3||x==0&&z==1){
  addBeast(t<8?ROVER:t<12?HARVESTER:CARRIER,X,Z,dir0,base);
  if(t>8)addBeast(ROVER,X+13,Z+4,dir0,base+1);
 }
 if(gathering){
  int extra=8-n;
  loop(j,extra){
   float l=-(j+3)*4.8f,w=(j%2?1:-1)*(7.6f+rand01(a+j)*7.4f);
   addBeast(k,X+cs(dir0)*w+sn(dir0)*l,Z-sn(dir0)*w+cs(dir0)*l,dir0+.13f*sn(j),base+15+j);
  }
 }
 loop(j,n){
  float s=(j%3-1)*5.76f+rand01(a+j)*2.84f,t=j*3.83f+13;
  addBeast(k,X+cs(dir0)*s+sn(dir0)*t,Z-sn(dir0)*s+cs(dir0)*t,dir0+.09f*rand01(a+j),base+3+j);
 }
}
static void stream(int first){
 int x=fl(head.x/REGION+.5f),z=fl(head.z/REGION+.5f);
 formations(first,head);
 if(!first&&x==sectorX&&z==sectorZ)return;
 if(!first)loop(i,CAP)if(folk[i].active){
  if(absf(folk[i].cx-x)>REACH||absf(folk[i].cz-z)>REACH)folk[i].active=0;
 }
 for(int dz=-REACH;dz<=REACH;dz++)for(int dx=-REACH;dx<=REACH;dx++)
  if(first||absf(x+dx-sectorX)>REACH||absf(z+dz-sectorZ)>REACH)camp(x+dx,z+dz);
 sectorX=x;sectorZ=z;
}
static void placeRival(int i,V p,float a,float size){
 Rival*r=worms+i;
 r->p=ground(p);r->a=a;r->size=size;r->pace=10;r->alert=r->run=r->lock=r->swallowed=0;
 r->grace=2.7f;r->cycle=rnd()*TAU;r->idx=0;
 loop(j,COUNT(r->track))r->track[(COUNT(r->track)-j)%COUNT(r->track)]=ground(along(p,dir(a),-j*spacingFor(size)));
}
static void scatterRival(int i,int first){
 if(first&&i==0){placeRival(i,v(87,0,244),-1.02f,14);return;}
 // Leave room for the opening rider before the persistent hunter closes.
 if(first&&i==1){placeRival(i,v(-494,0,490),1.32f,58);return;}
 // A smaller worm crosses the valley without forcing an early chase.
 if(first&&i==8){placeRival(i,v(48,0,146),-1.68f,13);return;}
 float scale=(i%2==0||i==9)?.53f+.39f*rnd():1.27f+.95f*rnd();
 V p;float a=0;
 loop(j,14){
  a=angle(heading+(first?(i+1)*TAU/COUNT(worms):rnd()*TAU));
  p=along(head,dir(a),(first?438:509)+rnd()*357);
  if(blocked(p,70)<0)break;
 }
 placeRival(i,p,angle(a+PI+(rnd()-.5f)*1.87f),max(10,min(3.40282e38f,mass*scale)));
}

// A cinematic owns the encounter from the first collapse to the settling
// wave. The struck actor leaves the simulation once. The rest of the hunt
// waits, while the local sand, score, camera and audio continue.
enum{NORMAL,EAT_WORM,EAT_RIG,EATEN};
typedef struct{
 int type,victim;
 Animal rig;
 V center;
 float t,span,R,small,bearing,phase;
} Sequence;
static Sequence scene;
static float afterglow,returning;
static const float returnSpan=.94f;
static void startShot(int type,Animal *b,int victim){
 returning=0;
 float big=type==EATEN?radiusOf(worms[victim].size):girth;
 float small=type==EATEN?girth:type==EAT_RIG?factor(b->type):radiusOf(worms[victim].size);
 if(type==EAT_RIG)big=max(big*1.17f,small*3.43f);
 else big=max(big*1.14f,small*1.32f);
 V p=type==EAT_RIG?ground(b->p):ground(between(head,worms[victim].p,.46f));
 float a=type==EAT_RIG?b->a+1.96f:type==EATEN?worms[victim].a+PI:heading+PI;
 // Shoot from the nearer flank so the follow camera never whips around
 // the far side of a truck, even if the vehicle was facing the worm.
 if(type==EAT_RIG){
  if(absf(angle(a-huntYaw))>2.25f)a+=PI;
  a=huntYaw+bounded(angle(a-huntYaw),-.99f,.99f)-.18f;
 }
 scene=(Sequence){type,victim,{0},p,0,type==EAT_RIG?3.24f:type==EATEN?2.79f:2.03f,big,small,angle(a),0};
 if(b)scene.rig=*b;
 freeze=0;shake=.48f;
 note(7,.9f);wavefront(p,big*.62f,.63f,1.08f);
}
static void moment(float dt){
 float was=scene.phase;
 scene.t+=dt;scene.phase=sat(scene.t/scene.span);
 now+=dt;pressure(dt);
 float t=scene.phase,R=scene.R;V p=scene.center;
 if(scene.type==EATEN)dying+=dt;
 if(scene.type==EAT_RIG&&t>.6f){
  // Settle the chase lens before it starts contributing to the orbit.
  leap=burst=dive=charge=momentum=pulse=0;
  shake=mix(.48f,.13f,ramp(.60f,.83f,t));
 }
 if(was<.21f&&t>=.21f){
  note(2,1.12f);wavefront(p,R,.84f,1.47f);
  spray(p,R*1.87f,96,0);
 }
 if(was<.602f&&t>=.602f){
  note(scene.type==EAT_RIG?3:1,1.34f);
  wavefront(p,R,.72f,1.05f);
  spray(lift(p,R*1.18f),R*.96f,85,scene.type==EAT_RIG);
 }
 if(was<.77f&&t>=.77f){note(scene.type==EATEN?9:8,1.07f);spray(lift(p,.76f*R),R*1.37f,96,0);}
 if(t<1)return;
 if(scene.type==EATEN){mode=LOST;pressed=keys=held=0;return;}
 if(scene.type==EAT_WORM)scatterRival(scene.victim,0);
 int rig=scene.type==EAT_RIG;
 afterglow=.57f;scene.type=NORMAL;
 shake=.4f;freeze=0;chew=swell=1;leap=burst=dive=charge=0;diving=0;
 headHeight=.14f;
 if(rig){
  // The throat has sunk below the crater. The old exposed spine must
  // follow it down, including the bends retained before the catch.
  returning=returnSpan;headHeight=-1.89f;
  loop(i,COUNT(path))path[i].raise=-1.89f;
  shake=.13f;momentum=pulse=0;
 }
 loop(j,COUNT(catch))catch[j].span=0;
 loop(j,COUNT(worms))if(len(sub(worms[j].p,head))<32)worms[j].grace=max(worms[j].grace,1.04f);
 wavefront(head,girth,1.04f,.88f);note(1,.63f);
 if(banner>3)note(4,1);
}

#include "senses.h"
#include "descent.h"
#include "encounter.h"
static void resetGame(void){
 quietSand();clearSky();
 scene=(Sequence){0};afterglow=returning=0;
 solarTime=skyTurn=groundStep=0;
 loop(i,COUNT(rut)){rut[i].h=0;lightMap[i].visibility=0;}
 seed=world*733;heading=huntYaw=turn=0;head=land(0,0);
 mass=shownSize=20;girth=mouthSize(mass);speed=8;
 dive=charge=burst=leap=shake=chew=freeze=combo=till=0;
 resetGesture();elapsed=intro=swell=lastMass=banner=warning=streakTime=0;chain=largest=learned=0;level=1;
 eye=fly=pressed=keys=held=diving=0;padX=padY=finger=grip=0;target=-1;
 dying=pulse=roar=momentum=chargeTime=0;threat=quarry=slayer=-1;
 headHeight=.26f;ringBuf=0;loop(i,COUNT(fronts))fronts[i].life=0;
 countTaken=0;loop(i,COUNT(taken))taken[i]=0;
 loop(i,CAP)folk[i].active=0;
 loop(i,7)eaten[i]=0;
 clearParticles();resetPath();loop(j,COUNT(catch))catch[j].span=0;
 stream(1);loop(i,COUNT(worms))scatterRival(i,1);
 camY=head.y+5;stopTime=0;ride=(Ride){.wait=17};
}
static int stage(float m){return m<68?1:m<116?2:m<195?3:4;}
static int total(void){int n=0;loop(i,7)n+=eaten[i];return n;}
static void feed(int k,float amount,V p){
 eaten[k]++;recent=k;combo=2.33f;chain++;streakTime=1.1f;
 largest=max(largest,chain);
 float gain=amount*(1+.038f*min(chain-1,8))*(1+.36f*leap);
 double prev=mass;
 // Food never rounds down to a zero-length reward. Keep precise
 // increments as the absolute length grows, including small catches.
 double added=gain/(1+min(421,max(0,mass-129))*.018f);
 mass+=added<.1?.1:added;
 if(mass<550)mass=(float)mass;
 int lv=stage(mass);
 if(lv>level||(level>=4&&mass>=milestone(prev))){
  level=lv;banner=3.12f;note(4,1);
  wavefront(head,girth*1.45f,1.47f,1.58f);
 }
 till=1.46f;lastMass=mass-prev;
 float power=k<3?.54f:k==ROVER?.77f:k==HARVESTER?.98f:1.21f;
 shake=max(shake,power);chew=1;swell=1;
 freeze=max(freeze,k<3?.045f:.095f);
 spray(p,power*(1+girth*.64f),k<3?49:122,k>=3&&k<RIVAL);
 note(k<3?1:3,power);
}
// The catch ledger is part of the hunt save shared by both editions.
// Decide before feed increments it so a resumed hunt never repeats a shot.
static int filmRig(int k){
 return k==HARVESTER||k==CARRIER||(k==ROVER&&eaten[ROVER]<2);
}
static void swallow(Animal*b){
 int k=b->type;
 if(filmRig(k)){
  b->active=0;removed(b->id);feed(k,food[k],b->p);
  startShot(EAT_RIG,b,-1);return;
 }
 catch[gulp]=(Catch){*b,0,k<3?.36f:k==ROVER?.47f:.62f};
 gulp=(gulp+1)%COUNT(catch);
 b->active=0;removed(b->id);feed(k,food[k],b->p);
}

// The front rings surface first. The crest travels down the spine, slows
// towards the tail and blends back into the regular swimming stroke.
static float crestRun(float cycle,float t){
 float phase=cycle*.62f-.39f*t-.013f*t*t;
 return ramp(.48f,.996f,sn(phase))*ramp(7.2f,1.1f,t);
}
static void rivals(float dt){
 int prior=threat;threat=quarry=-1;alertDist=1e4f;
 float huntCost=600;
 roar=max(0,roar-dt);
 loop(i,COUNT(worms)){
  Rival*r=worms+i;
  V rel=sub(head,r->p);rel.y=0;
  float d=len(rel),w=radiusOf(r->size);
  if(r->swallowed>0){
   r->swallowed+=dt;
   r->p=between(r->p,head,sat(dt*10));
   if(r->swallowed>.81f)scatterRival(i,0);
   continue;
  }
  if(d>1070){scatterRival(i,0);continue;}
  r->grace=max(0,r->grace-dt);r->lock=max(0,r->lock-dt);
  int big=r->size>mass,awake=d<max(146,62+w*15)&&r->grace<=0&&elapsed>6;
  if(big&&awake&&dive<.63f){r->lock=.93f;}
  int pursuing=big&&r->lock>0;
  if(pursuing&&d<alertDist){threat=i;alertDist=d;}
  float bearing=arc(rel.x,rel.z);
  float cost=d*(1+.76f*absf(angle(bearing+PI-heading)));
  if(!big&&r->size<mass&&cost<huntCost){quarry=i;huntCost=cost;}
  if(big&&dive>.65f&&d<20+w*2){r->grace=4.9f;r->lock=0;}
  float want=r->a+.37f*sn(r->cycle*.43f+i*1.41f)+.12f*cs(r->cycle*1.61f);
  if(i==1&&big&&elapsed<56&&elapsed>7&&r->grace<=0&&dive<.58f)want=bearing;
  if(pursuing&&dive<.63f){
   V aim=along(rel,dir(heading),min(d*.51f,speed*.73f));
   want=arc(aim.x,aim.z);
  }else if(!big&&d<39+w*3&&dive<.55f)want=angle(bearing+PI+.42f*sn(r->cycle));
  float agility=(pursuing?1.28f:.81f)/(1+w*.16f);
  float goal=skirt(want,r->p,51,PI);
  r->a=angle(r->a+bounded(angle(goal-r->a),-agility*dt,agility*dt));
  float move=big?(pursuing?16.6f+w*1.57f:10+w*.79f):d<40?8.45f+w*.64f:7.2f+.72f*w;
  r->pace=mix(r->pace,move,dt*2);
  r->p=ground(along(r->p,dir(r->a),dt*r->pace));
  float lastCycle=r->cycle;
  r->cycle+=dt*(1.53f+r->pace*.033f)/(1+.11f*w);
  if(d<88&&crestRun(lastCycle,0)>.18f&&crestRun(r->cycle,0)<=.18f){
   wavefront(r->p,w*.76f,.37f,.78f);
   spray(r->p,w*.68f,18,0);
  }
  r->run+=dt*r->pace;
  float spacing=spacingFor(r->size);
  if(r->run>=spacing){
   r->idx=(r->idx+1)%COUNT(r->track);r->track[r->idx]=r->p;r->run-=spacing;
  }
  r->alert=mix(r->alert,pursuing?ramp(73,17,d):0,dt*3.4f);
  if(dive>.61f||r->grace>0||!awake||cinematicRide()||(ride.mode==ASTRIDE&&ride.effort>.36f))continue;
  if(!big&&mass>r->size&&d<girth*(1.31f+leap*.91f)+w+1.06f){
   r->swallowed=.01f;feed(RIVAL,1.65f+.066f*r->size,r->p);
   if(quarry==i)quarry=-1;startShot(EAT_WORM,0,i);return;
  }else if(big&&d<w*1.31f+girth+.82f&&elapsed>6&&dot(norm(rel),dir(r->a))>.06f){
   dying=.01f;slayer=i;startShot(EATEN,0,i);return;
  }
 }
 if(prior!=threat&&threat>=0&&roar<=0){roar=4.3f;note(6,1);}
}
static float brace(const Animal*b){
 return ramp(.68f,.54f,b->stagger)*ramp(.12f,.51f,b->stagger);
}
static void simulate(float dt){
 if(mode!=PLAY)return;
 solarTime=clockPhase(solarTime+dt);if(vessel.active&&!amberNight())checkSky();
 if(scene.type){moment(dt);return;}
 afterglow=max(0,afterglow-dt);returning=max(0,returning-dt);
 if(freeze>0){freeze-=dt;dt*=.21f;}
 loop(j,COUNT(catch))if(catch[j].age<catch[j].span)catch[j].age+=dt;
 now+=dt;elapsed+=dt;intro=sat(intro+dt*1.16f);pressure(dt);updateGesture(dt);
 float aim=bounded(((keys&2)?1:0)-((keys&1)?1:0)+finger,-1,1);
 float rate=2.05f/(1+.092f*girth);
 float gas=(keys&4)?1:(keys&8)?-1:grip;
 turn=mix(turn,aim*(cinematicRide()?.12f:ride.mode==ASTRIDE?.49f:1)*rate*(1-.24f*leap),dt*(touch?(aim==0||aim*turn<0?32:15):aim==0?15:10));
 heading=skirt(angle(heading+dt*turn),head,34+6*girth,dt*3.85f);
 huntYaw=angle(huntYaw+angle(heading-huntYaw)*dt*(touch?10.6f:7.8f));
 shownSize+=dt*(mass-shownSize)*4.8f;
 girth=radiusOf(shownSize);
 combo-=dt;if(combo<=0)chain=0;
 shake=max(0,shake-dt*2.96f);chew=max(0,chew-dt*2.46f);swell=max(0,swell-dt*.69f);
 banner=max(0,banner-dt);till=max(0,till-dt);warning=max(0,warning-dt);streakTime-=dt;
 int down=held||(keys&16);
 rideStep(dt,touch&&pressed?padX:aim,down);
 int resisting=onBack()||(ride.mode==FLUNG&&ride.phase<.55f);
 if(resisting){down=0;diving=0;charge=burst=0;}
 if(down&&burst<=0){
  if(!diving){
   note(0,.73f);wavefront(head,girth,1.36f,.92f);spray(head,.91f+.56f*girth,60,0);
   pulse=-1;chargeTime=0;
  }
  diving=1;charge=sat(charge+dt*1.10f);chargeTime+=dt;
 }else if(!down&&diving){
  diving=0;burst=1;learned=1;scar=head;pulse=1;
  wavefront(head,girth,1.15f+.81f*charge,1.16f);
  shake=.27f+.38f*charge;note(2,.62f+.51f*charge);
  spray(head,1+charge+girth*.49f,100,0);
 }
 pulse=approach(pulse,0,dt*1.72f);
 momentum=mix(momentum,pulse,dt*8);
 float plunge=diving?1:ride.mode==ASTRIDE?ride.effort*(.155f+.081f*cs(ride.gait*2)):0;
 dive=mix(dive,plunge,dt*(diving?5.1f:13.f));
 burst=max(0,burst-dt*(1.12f-.19f*charge));
 leap=4*burst*(1-burst)*(.43f+.57f*charge);
 if(!diving&&burst==0)charge=0;
 float cruise=9.36f+girth*1.44f;
 float pace=cruise*mix(1+gas*(gas<0?.68f:.61f)+.59f*leap,2.43f+.45f*max(0,gas)+.88f*min(0,gas),dive);
 pace*=ridePace();
 speed+=(pace-speed)*dt*(cinematicRide()?9.6f:diving?4.3f:3.28f);
 V d=dir(heading);
 float stride=speed*dt;
 head=ground(along(head,d,stride));distRun+=stride;
 headHeight=.25f+.139f*sn(distRun/(2.65f+.66f*girth))+.18f*chew-1.93f*dive+leap*2.04f;
 if(returning>0)headHeight=mix(headHeight,-1.89f,ramp(.06f,.87f,returning/returnSpan));
 if(distRun-path[cur].along>=.145f){
  cur=(cur+1)%COUNT(path);path[cur]=(Bend){head,distRun,heading,headHeight};
 }
 stream(0);advanceDrop(dt);rivals(dt);if(scene.type)return;
 groundStep-=dt;int print=groundStep<=0;
 if(print){
  groundStep=.057f;
  trench(head,girth*1.32f,.27f*girth*(1-.39f*dive));
  loop(j,COUNT(worms)){
   Rival*r=&worms[j];
   if(len(sub(head,r->p))<66)trench(r->p,radiusOf(r->size)*1.31f,.25f*radiusOf(r->size));
  }
 }
 float best=1e6f;int lastTarget=target;target=-1;
 loop(i,CAP){
  Animal*b=folk+i;if(!b->active)continue;
  int k=b->type;V r=sub(b->p,head);r.y=0;
  float dist=len(r);if(dist>1080)continue;
  float f=dot(r,d),x=dot(r,side(d));
  float sz=k<3?.33f:k==ROVER?1.87f:k==HARVESTER?4.84f:7.32f;
  int ok=mass>=limit[k];
  if(ok){
   float score=dist*(1+1.29f*(1-f/(dist+.001f)))*(k>=3?.61f:1)*(i==lastTarget?.90f:1);
   if(f<0&&dist<10)score+=110;
   if(score<best){best=score;target=i;}
  }
  if(dist>650)continue;
  if(b->landing>0){
   b->landing=max(0,b->landing-dt);
   if(b->landing>.32f&&dist>girth*1.31f+1.2f)continue;
  }
  // Sand masks the approach from afar, but shakes under nearby boots.
  float panic=ramp(47+girth*4,16+girth*2.7f,dist)*(1-dive);
  if(k<ROVER){
   float near=8.8f+min(girth*1.37f,7)+2*dive;
   panic=max(panic,ramp(near+6,near-2,dist));
   if(dist>near+5)b->stagger=0;
   if(dist<near&&b->stagger==0){
    b->stagger=.68f;
    stepAt(b->p,.61f+.18f*dive,6);
   }
   if(b->stagger>0){
    float old=b->stagger;
    b->stagger-=dt;
    if(old>=.53f&&b->stagger<.53f){
     // Heels plough the sand on the catch step. Scuff and grains persist
     // in world space as the patrol regains its footing.
     V heel=along(b->p,dir(b->a),-.17f);
     trench(heel,.59f,.072f);
     loop(j,12){
      float a=j*2.4f+b->phase;
      V vel=along(mul(dir(a),.8f+.9f*rand01(b->id+j)),dir(b->a),-.74f);
      vel.y=1.1f+rand01(b->id+31+j)*1.8f;
      grit(lift(heel,.065f),vel,j%4?.026f:.156f,.38f,0xf7d193,j%4?0:1);
     }
    }
    if(b->stagger<=0)b->stagger=-1;
   }
  }
  V away=r;
  loop(j,COUNT(worms)){
   Rival *w=worms+j;
   if(w->swallowed>0)continue;
   V off=sub(b->p,w->p);
   if(dot(off,off)<sq(52)){
    float fear=ramp(52,20,len(off));
    if(fear>panic){panic=fear;away=off;}
   }
  }
  b->fear=mix(b->fear,panic,dt*(panic>b->fear?4.8f:.88f));
  V home=sub(b->home,b->p);
  float route=b->route+.33f*sn(now*.39f+b->phase);
  float turnBack=ramp(45,79,len(home));
  route+=angle(arc(home.x,home.z)-route)*turnBack;
  if(b->fear>.06f){
   float escape=arc(away.x,away.z)+sn(b->phase)*.39f;
   route+=angle(escape-route)*ramp(.06f,.4f,b->fear);
  }
  // Spread the runners into separate lanes as they scatter.
  if(k<ROVER&&b->id!=1&&b->id!=3&&b->fear>.03f){
   float space=sn(b->phase*2.17f+(b->id%73)*.14f);
   route+=space*.37f*ramp(.03f,.6f,b->fear)+.16f*sn(b->phase+now*2.2f);
  }
  float spin=dt*(k<3?5.1f:k==ROVER?.75f:.21f);
  route=skirt(route,b->p,21,PI);
  b->a=angle(b->a+bounded(angle(route-b->a),-spin,spin));
  float walk=k<3?1.55f+.20f*sn(b->phase)+(b->id==1?3.95f:3.78f+.34f*sn(b->phase*3.1f))*b->fear:k==ROVER?3.7f+3.16f*b->fear:1.23f;
  if(b->id==6&&b->p.z<82){b->a=0;walk=1.55f;}
  if(b->stagger>0)walk*=1-.72f*brace(b);
  b->speed=mix(b->speed,walk,dt*(b->stagger>0?15:5));
  b->walk+=dt*(k<3?(6.45f+.32f*cs(b->phase)+6.86f*b->fear):b->speed);
  b->p=ground(along(b->p,dir(b->a),dt*b->speed));
  if(print&&dist<70){
   if(k>=ROVER){
    float scale=factor(k);
    for(int m=-1;m<=1;m+=2){
     V p=along(along(b->p,dir(b->a),-scale*2.32f),side(dir(b->a)),m*scale*1.51f);
     trench(p,.54f*scale,.092f*scale*(.9f+.1f*sn(b->walk*18)));
    }
   }else if(b->fear>.19f&&absf(cs(b->walk+b->phase))<.39f){
    V u=mul(dir(b->a),-.83f);u.y=.98f;
    grit(lift(b->p,.11f),u,.28f,.48f,0xf9c383,1);
   }
  }
  float mouth=girth*(1.21f+leap*1.27f)+sz+.93f+.73f*leap;
  // Ease glancing mobile passes into the mouth without rotating the
  // camera or pulling a target in from behind or while submerged.
  if(touch&&k<ROVER&&f>0&&dive<.55f){
   float near=ramp(mouth+4,mouth,dist);
   mouth+=near*.58f;
  }
  float range=dist-mouth;
  if(!filmRig(k)&&ok&&dive<.55f&&range<2.65f+girth&&f>0&&absf(x)<mouth*1.46f){
   float pull=ramp(2.65f+girth,0,range);
   b->fall=sat(b->fall+dt*pull*(k<3?4.1f:5.7f));
   b->p=ground(along(b->p,norm(r),-pull*dt*(speed*1.16f)));
  }
  else b->fall=max(0,b->fall-dt*6);
  if(dist<mouth&&dive<.6f&&!(rideScene()&&k>=HARVESTER)){
   if(ok){swallow(b);if(scene.type){target=-1;return;}if(target==i){target=-1;best=1e6f;}continue;}
   if(f>0&&warning==0){warning=1.7f;nextStage=k;note(5,.2f);}
  }
 }
 readSand(dt);nearbySteps(dt);
}

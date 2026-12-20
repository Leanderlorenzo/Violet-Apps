// One physical transport in the streamed world. Its crew stay in the hold
// until released. Only boots actually touching sand become hunting targets.
enum{DETAIL=5};
typedef struct {
 V start,feet,spot;
 float t,travel,delay,yaw,seed,brake;
 U id;int state;
} Drop;
typedef struct {
 V station,p;
 float age,bearing,bank,pitch,door,yaw,wait,frame,wind;
 U serial;
 int active,landed,aboard;
 Drop crew[DETAIL];
} Flight;
static Flight vessel;
static void resetSpatial(void);
static void nearbySteps(float dt);
static void bootStrike(V p,float k);
static void stopEngines(void);
static void checkSky(void){
 if(amberNight())return;
 if(vessel.active){
  // Soldiers who have touched sand are already real actors. Cancel
  // only in-flight activity when the player jumps across dawn.
  stopEngines();
  vessel=(Flight){.serial=vessel.serial,.wait=1.6f};
 }else if(vessel.wait>1.6f)vessel.wait=1.6f;
}
static int spaceForDrop(V p){
 if(blocked(p,49)>=0)return 0;
 int close=0,near=0;
 loop(i,CAP){
  Animal *b=folk+i;if(!b->active)continue;
  float r=sq(b->p.x-p.x)+sq(b->p.z-p.z);
  if(b->type>=ROVER){if(r<sq(b->type==CARRIER?36:b->type==HARVESTER?26:16))return 0;continue;}
  if(r<sq(22))return 0;
  close+=r<sq(54);near+=r<sq(93);
 }
 return max(0,min(DETAIL,min(7-close,12-near)));
}
static void launch(V sandbar,float bearing,int early,int group){
 U seq=vessel.serial+1;
 vessel=(Flight){.station=sandbar,.aboard=group,.bearing=bearing,.active=1,.serial=seq,.age=early?1.81f:0};
 Flight *f=&vessel;
 V front=dir(bearing),across=side(front);
 // Uneven paired files drift away from one another, clearing the lift.
 float kick[]={-7.74f,7.33f,-.85f,-4.37f,3.97f};
 loop(i,f->aboard){
  Drop *b=f->crew+i;
  float r=rand01(world+seq*173+i*37);
  b->seed=r*TAU;
  b->delay=3.27f+.63f*i+.103f*r;
  b->travel=2.28f+.39f*r+.135f*(i%3);
  float x=kick[i],z=(i%2?-1:1)*(2.61f+i*.74f)+r*1.88f;
  b->spot=ground(along(along(sandbar,front,z),across,x));
  b->yaw=angle(bearing+PI+(.49f-r)*.56f-.048f*x);
  b->id=0xe3000000u|(hash(world+seq*721+i*52322+(U)fl(distRun))&0x00ffffffu);
 }
}
static void clearSky(void){
 vessel=(Flight){0};resetSpatial();
}
static void sortie(void){
 // Materialise over open dunes. A busy mining site remains undisturbed.
 V front=dir(heading),right0=side(front);
 int early=distRun<17&&!vessel.serial;
 float dist=early?116:148+26*rand01(world+vessel.serial*317);
 float offset[]={4.2f,-27.f,26.f,11.f,-16.f};
 loop(j,COUNT(offset)){
  V p=ground(along(along(head,front,dist+13*j),right0,offset[j]));
  int room=spaceForDrop(p);
  if(room<3)continue;
  V d=sub(p,head);
  launch(p,early?heading-.035f:arc(d.x,d.z),early,room);
  return;
 }
 vessel.wait=4.2f;
}
static void landBoots(Drop *b){
 b->state=2;
 if(missing(b->id))return;
 loop(i,CAP)if(!folk[i].active){
  Animal *a=folk+i;
  float x=b->spot.x,z=b->spot.z;
  *a=(Animal){b->spot,b->yaw,0,.1f,0,b->seed,0,HARKONNEN,1,b->id,b->spot,b->yaw,
     fl(x/REGION+.5f),fl(z/REGION+.5f),.57f};
  vessel.landed++;
  bootStrike(a->p,1);
  loop(j,18){
   float v0=rand01(b->id+j*97),u=rand01(b->id+j*313);
   V drift=mul(dir(TAU*u),1.25f+v0*2.7f);drift.y=.32f+1.66f*u;
   grit(lift(a->p,.11f),drift,j%3?.031f:.42f,.24f+.34f*v0,0xe7af70,j%3?0:1);
  }
  break;
 }
}
static void advanceDrop(float dt){
 if(!amberNight()){checkSky();return;}
 Flight *f=&vessel;
 if(!f->active){
  // Leave room for the full flight before morning.
  if(solarTime>146.8f)return;
  f->wait-=dt;if(f->wait>0)return;sortie();if(!f->active)return;
 }
 float t=f->age+=dt;
 float approach=1-ramp(0,3.3f,t),liftOff=ramp(6.85f,12.73f,t);
 float arc0=sq(1-ramp(0,3.61f,t)),escape=sq(liftOff);
 float hover=sn(t*2.24f);
 V d=dir(f->bearing),x=side(d);
 f->p=along(along(f->station,x,106*arc0-410*escape+.42f*hover),d,93*arc0+202*escape);
 f->p.y+=31.45f+32*arc0+149*liftOff+.58f*cs(t*2.24f)+.41f*sn(t*3.73f);
 f->yaw=f->bearing+.064f*cs(.91f*t)+.56f*approach-.99f*liftOff;
 f->bank=.155f*approach-.24f*liftOff+.021f*hover;
 f->pitch=.08f*cs(t*1.38f)*approach+.018f*sn(1.35f*t)+liftOff*.14f;
 f->door=ramp(2.53f,3.45f,t)*ramp(7.28f,6.56f,t);
 f->wind=ramp(1.8f,3.4f,t)*ramp(9,7,t);
 loop(i,f->aboard){
  Drop *b=f->crew+i;
  if(t<b->delay||b->state==2)continue;
  if(!b->state){
   b->state=1;
   b->start=lift(along(f->p,x,(i&1?.52f:-.52f)),-8.86f);
  }
  float q=b->t=sat((t-b->delay)/b->travel);
  // Release, build speed, then flare gently on suspensors.
  float y=.29f*q+.71f*ease(q)+.129f*sq(sn(q*PI))*ramp(.17f,.66f,q);
  b->feet=between(b->start,b->spot,ramp(.02f,1.02f,q));
  b->feet.y=mix(b->start.y,b->spot.y,y);
  b->feet=along(b->feet,x,sn(PI*q)*.55f*sn(b->seed+q*5));
  b->brake=ramp(.52f,.87f,q)*ramp(1.19f,.82f,q);
  if(q>=1)landBoots(b);
 }
 if(t>=12.71f){f->active=0;f->wait=39+rand01(f->serial*713+world)*15;}
}

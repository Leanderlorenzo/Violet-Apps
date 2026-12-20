typedef struct {V p,vel,fwd;float stride,moving,pace,noise,roll,ride;} Walker;
static Walker hero;
static V target;
static float distance,phase,chapter,deadTime;
static int safe;
typedef struct {V p,tgt,dir; float age,alpha; int state;} Worm;
static Worm beast;
static V lure;
static float life,charge;
typedef struct {V p;float phase,speed,side,kick;} Mark;
static Mark prints[96];
static int nprint;
enum {REST,SEEK,LOCK,BREACH,RIDE=5,SINK};
enum {STEP,THUD,BURST,CHIME,DIVE,WHIRL,TAKE,HOOK,LATCH,LAND,SNAP,CLICK,LINE_READY,LINE_TICK,VOICES};
static void sound(int kind,float amp);
static int action,thumped,attempts,held,side,rideCount,steps,hardStep,quiet;
static float ix,iz,downX,downY,stickX,stickY,pressure;
static float lockSpan,hitRadius,refractory,beat,checkpoint,notice,boarding,rideYaw,bootTime;
static float danger,arrival,flash,release;
static V launch,impact,flyFrom;
static int hasInput;
static float ridePhase,footLift;
// Feet summon a threat. Only a planted device prepares a catch.
static int thrown,throws,buckSide,castMiss,castChime,castQueued,castLead,rangeChime;
static float equipment,castFlare,warningSpan;
static int shownStrike,autoRide,rollIndex;
static float catchBeat,rollPeriod,rideSpeed,rideLimit;
enum {LATE=-1,WRONG=-3};
static float gripLeft,buck,buckClock,turnVelocity,bank,rein,loadTime;
static float flightTime,blownX,blownZ;
static V landingSite;
#define CATCH_NEAR 7.f
#define CATCH_FAR 20.f
// The same tick drives the mounted transition, the prompt and the sound.
#define CAST_LEAD 1.32f
#define CAST_BUFFER .225f
static float catchSpan(void){return .82f-.03f*region;}
static int inReach(void);
static int locationKnown(void){return beast.state==LOCK&&beast.age>=lockSpan-warningSpan;}
static void enterRide(void);
static float toCatch(void){
 if(beast.state==BREACH)return catchBeat-beast.age;
 if(locationKnown())return lockSpan-beast.age+catchBeat;
 return 10;
}
static int castOver(void){
 return beast.state==BREACH&&beast.age>=catchBeat+catchSpan();
}
static int aimPrompt(void){
 return thumped&&!castMiss&&equipment>.93f&&inReach()&&
        toCatch()<=CAST_LEAD&&!castOver();
}
static int tapCast(float x,float y){
 int recent=thumped&&castChime&&!castMiss&&beast.state==BREACH&&
            castOver()&&toCatch()>-catchSpan()-.42f;
 return (aimPrompt()||recent)&&absf(y-promptY())<=36*units()&&absf(x-W*.5f)<=94*units();
}
// All the action clocks run on the 90 Hz game tick. Sand contact and the
// animation share the same event, even at low or variable display rates.
#define PLANT_TOUCH .53f
#define PLANT_END .98f
static float plantTime,storm,drift,gust,stagger,stumble,shockDelay,shockPower;
static float riseProgress,fallAge,fallTurn,fallZoom,load,leanPitch,runCycle,armSwing,headTurn,bodyTurn;
static int knocked,standKey,handSide,shockCount,falls,beatCount;
static V planting,impactDir;
// A storm delays the visible strike warning until the end of pursuit.
static int inStorm(void){return storm>=.012f;}
static float plantingPose(void){return ss(.03f,.51f,plantTime)*ss(.98f,.62f,plantTime);}
static float sandFront(float pos,float edge,float peak,float tail){
 return ss(edge,peak,pos)*ss(tail,tail-(peak-edge),pos);
}
static void weather(float dt){
 // Spatial fronts cross the route while pressure pulses within each one.
 // A long wait breaks a squall into lulls, so the player can reorient.
 float z=hero.p.z;
 float haze=maxf(sandFront(z,82,103,154),sandFront(z,209,226,271)*.94f);
 haze=maxf(haze,sandFront(z,365,407,505));
 haze=maxf(haze,sandFront(z,546,574,656)*.93f);
 haze=maxf(haze,sandFront(z,766,804,957));
 float fronts=.5f+.5f*sine(phase*.336f+region*1.67f);
 float band=haze*(.68f+.32f*ss(0,.64f,fronts));
 float desired=band*(1-.63f*ss(.86f,1,fronts));
 storm=mix(storm,desired,sat(dt*1.65f));
 gust=sat(.6f+.26f*sine(time*2.61f)+.14f*sine(time*5.9f-.51f));
 drift+=dt*(1.7f+storm*(6+gust*5));
}
static void motionRig(float dt);
static V landing(int s);
static float swell(float x,float z);
static V spine[96],strikeDir,jumpHead;
static float focusDist,localWind;
static int retreat;
static V breachAxis(void);
static V seat(int i){
 V p=spine[i];
 float y=field(p.x,p.z)*.46f;
 for(int k=-1;k<=1;k+=2){
  float x=p.x+k*beast.dir.x*3,z=p.z+k*beast.dir.z*3;
  y+=field(x,z)*.27f;
 }
 p.y=y+1.04f+.57f*sine(beast.age*3.14f-i*.057f)+.91f*ss(9,0,i);
 p.y+=buck*.69f*ss(23,3,i);
 return p;
}

static void unset(void){held=ix=iz=pressure=action=hasInput=0;}
typedef struct {V a,vel;float t,ttl,size;int c;} Grain;
static Grain grit[1512];static int ngi;
static void scatter(V p,float rad,float h,int count,int type){
 for(int j=0;j<count;j++){
  float ang=r()*TAU,w=.2f+.8f*r(),s=w*rad;
  V u=v(s*cs(ang),0,s*sine(ang));
  V a=add(p,mul(u,.83f));
  if(type==1)a.y=field(a.x,a.z)+.13f;
  V vel=add(mul(u,.55f+r()),v(-r()*.31f,(.21f+.81f*r())*h,0));
  float ttl=.23f+.64f*r()+.046f*h;
  grit[(ngi++)%N(grit)]=(Grain){a,vel,ttl,ttl,(.02f+.07f*r())*(type?2:.34f),type};
 }
}
static void start(int stage){
 region=stage;orbit=orbitSide=0;
 castQueued=castLead=rangeChime=castMiss=castChime=shownStrike=rollIndex=thrown=autoRide=0;
 equipment=castFlare=rein=loadTime=warningSpan=0;
 gripLeft=1;buck=bank=turnVelocity=buckClock=flightTime=0;
 hero=(Walker){.p=land(reefs[stage].x,reefs[stage].z),.fwd={0,0,1}};
 target=reef(stage+1);distance=dist(target,hero.p);
 chapter=0;safe=1;arrival=0;mode=WALK;retreat=0;focusDist=0;footLift=plantTime=flash=ridePhase=0;
 storm=drift=stagger=stumble=shockDelay=shockPower=riseProgress=fallAge=0;
 fallTurn=fallZoom=load=leanPitch=runCycle=armSwing=headTurn=bodyTurn=0;knocked=standKey=0;handSide=1;
 unset();
 beast=(Worm){0};nprint=life=charge=shake=deadTime=boarding=refractory=0;
 checkpoint=notice=beat=thumped=danger=release=phase=0;
 bootTime=time;
 for(int j=0;j<N(grit);j++)grit[j].t=0;
}
static void runAgain(void){
 attempts=steps=rideCount=0;setSun(0);
 bake((routeSeed+811)%997);start(0);
}
static void button(void){
 if(mode==TITLE) {if(region)start(region);mode=WALK;bootTime=time;sound(CHIME,.6f);return;}
 if(mode==PAUSE){mode=WALK;return;}
 if(mode==WIN&&chapter>1){runAgain();return;}
 if(mode==DEAD&&deadTime>1.65f){start(region);arrival=.62f;return;}
 // The action ends at the catch. Never queue a new plant while riding or landing.
 if(beast.state==RIDE||release>0)return;
 if(mode==WALK&&action<2)action++;
}
void pauseGame(void){if(mode==WALK){mode=PAUSE;unset();}}
static void restart(void){start(region);arrival=.48f;}
void key(int k){
 if(k==1)button();
 if(k==2){if(mode==PAUSE)mode=WALK;else pauseGame();}
 if(k==3)muted=!muted;
 if(k==4&&mode==PAUSE)restart();
 if(k==5&&mode==PAUSE)runAgain();
 if(k==6)hidden=!hidden;
}
void move(float x,float z,float m){if(mode==WALK&&!held){ix=x;iz=z;pressure=m;hasInput=m>0;}}
static int actionZone(float x,float y){
 return (x>W-padR-82*units()&&y>H-padB-78*units())||tapCast(x,y);
}
void contact(int type,float x,float y){
 if((type==1||type==4)&&embedded&&mode!=WALK&&x>W-padR-52*units()&&y<padT+39*units()){
  exitRequested=1;return;
 }
 if((type==1||type==4)&&mode==WALK&&x>W-padR-43*units()&&y<padT+43*units()){pauseGame();return;}
 if(mode==WALK&&(beast.state==RIDE||release>0))return;
 if(type==4){
  if(mode==WALK&&(actionZone(x,y)||(x>W-padR-90*units()&&y>H-padB-86*units())))button();
  return;
 }
 if(type==3){if(held){held=ix=iz=pressure=hasInput=0;}return;}
 if(type==1){
  if(mode==PAUSE){
   float l=(y-H*.5f)/H;
   if(l>.25f&&absf(x-W*.5f)<H*.31f)runAgain();
   else if(l>.127f&&l<.25f){if(x<W*.5f)restart();else muted=!muted;}
   else if(l>.012f||y<H*.15f)mode=WALK;
   return;
  }
  if(mode!=WALK){button();return;}

  if(actionZone(x,y)){
   button();return;
  }
  held=1;downX=x;downY=y;
 }
 if(held){
  float dx=x-downX,dz=downY-y;
  float d=len(dx,dz),r=stickRadius();
  if(d>r){downX=x-dx*r/d;downY=y+dz*r/d;}
  stickX=x;stickY=y;
  ix=dx/maxf(.01f,d);iz=dz/maxf(.01f,d);
  pressure=d<r*.1f?0:sat(d/r);hasInput=pressure>0;
 }
}
static void summon(int trap){
 retreat=0;thumped=trap;side=1-side;
 V p=trap?lure:hero.p;V u=add(p,v((side?1:-1)*(25+6*r()),0,12+7*r()));
 beast=(Worm){.p=u,.dir=unit(sub(p,u)),.state=SEEK,.tgt=p};
 beast.dir.y=0;
 shake=.2f;sound(DIVE,.57f);
}
static int preparing(void){
 return thumped&&(beast.state==SEEK||beast.state==LOCK||beast.state==BREACH);
}
static float lineDistance(void){return dist(hero.p,beast.state==BREACH?impact:lure);}
static int inReach(void){
 float range=lineDistance();
 return !knocked&&!safe&&range>=CATCH_NEAR&&range<=CATCH_FAR;
}
static int canRide(void){
 return mode==WALK&&thumped&&beast.state==BREACH&&!castMiss&&inReach()
  &&equipment>.93f&&beast.age>=catchBeat&&!castOver();
}
static void missLine(int why){
 castQueued=0;castMiss=why;castFlare=1.14f;sound(SNAP,.48f);
}
static void rigLines(float dt){
 int out=preparing()&&!castMiss&&!knocked&&!plantTime&&
   !castOver();
 float old=equipment;
 equipment=sat(equipment+(out?2.1f:-3.5f)*dt);
 if(old<.51f&&equipment>=.51f)sound(LATCH,.54f);
 if(out&&inReach()&&equipment>.93f){
  if(!rangeChime){sound(LINE_READY,.71f);rangeChime=1;}
  if(aimPrompt()&&toCatch()<=.40f&&toCatch()>.11f&&!castLead){
   sound(LINE_TICK,.64f);castLead=1;
  }
 }
 if(castQueued){
  if(!thumped||beast.state!=BREACH||mode!=WALK)castQueued=0;
  else if(!inReach())missLine(WRONG);
  else if(canRide()){enterRide();return;}
 }
 if(canRide()&&!castChime){sound(CLICK,1);castChime=1;}
 castFlare=maxf(0,castFlare-dt);
}
static void trip(void){
 mode=DEAD;deadTime=0;shake=1.2f;attempts++;unset();sound(TAKE,1);
}
static void enterRide(void){
 // Choose controls once per catch. Pausing or rotating a phone must not
 // change the steering model, nor should a held walking thumb steer.
 autoRide=touchUI;unset();
 castQueued=0;castFlare=0;
 flyFrom=hero.p;
 ridePhase=beast.age;
 beast.state=RIDE;beast.age=0;boarding=1;rideCount++;
 thrown=rollIndex=0;gripLeft=1;
 loadTime=rein=buck=bank=turnVelocity=0;buckClock=-2.84f;
 rollPeriod=2.60f-.04f*region;equipment=0;
 buckSide=side?1:-1;
 life=charge=hero.noise=stagger=stumble=shockDelay=0;shake=.48f;
 // Meet the rider on the rising shoulder, only within line reach.
 V contact=lerp(impact,hero.p,.13f+.61f*ss(9,31,dist(hero.p,impact)));
 contact.y=0;
 jumpHead=add(contact,mul(strikeDir,2.6f));
 V to=unit(v(clamp((target.x-jumpHead.x)/maxf(26,target.z-jumpHead.z),-.58f,.58f),0,1));
 beast.dir=to;rideYaw=to.x;beast.p=add(jumpHead,mul(to,3));beast.p.y=0;
 for(int i=0;i<96;i++)spine[i]=sub(beast.p,mul(to,i*.52f));
 // Let the worm build speed on the short introductory crossings.
 // It reaches full stride on the longer expanses of sand.
 float journey=dist(jumpHead,target);
 rideSpeed=mix(10.3f,18.f,ss(48,127,journey));
 // Give a clean line enough time even across the last, 340 m basin.
 rideLimit=maxf(16.f,journey/rideSpeed+5.2f);
 hero.ride=.06f;
 sound(HOOK,1);
}
static void act(void){
 if(knocked){standKey=1;return;}
 if(canRide()){enterRide();return;}
 if(beast.state==BREACH){
  if(thumped&&!castMiss){
   // Only a near-beat press can be buffered. Check reach again on
   // contact. A tentative tap during WAIT does not spoil the flash.
   if(inReach()&&equipment>.93f&&toCatch()>0&&toCatch()<=CAST_BUFFER){
    castQueued=1;return;
   }
   if(beast.age<catchBeat)return;
   missLine(!inReach()?WRONG:LATE);
  }
  return;
 }
 // Nothing pressed before the breach can reserve a ride.
 if(plantTime||preparing()||beast.state==RIDE||release>0)return;
 if(charge>0||life>0){notice=1.45f;return;}
 if(safe){notice=2;return;}
 if(beast.state==LOCK){notice=1;return;}
 // Reach on the camera-facing side. The hand and the eventual pin share
 // a world-space target, including on dunes that fall away to one side.
 handSide=hero.fwd.x<.06f?-1:1;
 V hand=add(hero.p,add(mul(right(hero.fwd),.558f*handSide),mul(hero.fwd,.26f)));
 planting=land(hand.x,hand.z);
 if(boulder(planting.x,planting.z)<-.24f){
  hand=add(hero.p,sub(mul(hero.fwd,.13f),mul(right(hero.fwd),.47f*handSide)));
  handSide=-handSide;planting=land(hand.x,hand.z);
 }
 castQueued=castLead=rangeChime=castMiss=castChime=0;castFlare=0;hero.vel=v(0,0,0);plantTime=.001f;notice=0;
 sound(LATCH,.57f);
}
static void lowerThumper(float dt){
 if(!plantTime)return;
 float old=plantTime;plantTime+=dt;
 if(old<PLANT_TOUCH&&plantTime>=PLANT_TOUCH){
  lure=planting;life=10;charge=15.5f;beat=0;shake=.18f;
  hero.noise*=.22f;summon(1);sound(LATCH,1);scatter(lure,.13f,1.8f,23,0);
 }
 if(plantTime>=PLANT_END)plantTime=0;
}
static void hitWave(float dt){
 stagger=maxf(0,stagger-dt*.62f);stumble=maxf(0,stumble-dt*1.43f);
 if(shockDelay>0){
  shockDelay-=dt;
  if(shockDelay<=0&&!safe&&beast.state==BREACH&&shockPower>.01f){
   shockCount++;stagger=shockPower;stumble=shockPower;
   hero.vel=mul(hero.vel,1-shockPower*.84f);
   shake=1.6f*shockPower+.22f;sound(LAND,shockPower);
   // A rider already braced in the gold band still feels the wave.
   // A footstep breach or a wanderer too close can still be knocked down.
   if(shockPower>.88f&&!(preparing()&&equipment>.93f&&inReach())){
    knocked=1;riseProgress=fallAge=0;
    float left=absf(hero.fwd.x)>.18f?hero.fwd.x:impactDir.x;
    fallTurn=left>0?1:-1;standKey=0;falls++;hero.vel=v(0,0,0);
   }
  }
 }
 fallZoom=mix(fallZoom,knocked?1:0,dt*(knocked?6.8f:1.68f));
 if(knocked){
  fallAge+=dt;
  if(fallAge>=.25f&&fallAge<.25f+dt){
   scatter(hero.p,.53f,2.35f,72,0);sound(LAND,.86f);shake=.63f;
  }
  if(fallAge>.62f&&(hasInput||standKey))riseProgress+=dt*1.17f;
  if(riseProgress>=1){knocked=0;stagger=.24f;hero.noise=minf(.65f,hero.noise);standKey=0;}
  if(knocked&&fallAge>2.5f)hero.noise=1.05f;
 }
}
static void leaveBack(int lost){
 // A successful landing takes a short step onto the shelf. A bad
 // landing carries horizontal momentum and leaves a recovery window.
 thrown=lost;retreat=2;flyFrom=hero.p;
 beast.state=SINK;beast.age=0;release=1;boarding=0;
 flightTime=lost?.94f:.78f;
 landingSite=land(target.x,target.z-2);
 if(lost){
  throws++;
  float side=bank>0?1:-1;
  float x=hero.p.x+beast.dir.x*7.6f+side*5.8f;
  float z=hero.p.z+beast.dir.z*8.2f;
  landingSite=land(clamp(x,-79,79),minf(z,target.z-2));
  sound(SNAP,.9f);
 }
 shake=lost?.96f:.4f;sound(DIVE,.83f);hero.noise=0;
}
// The shoulder heaves independently of the reins. Control changes the
// direction of travel continuously, never by scoring a button press.
static void rideForces(Worm *b,float dt){
 float t=b->age,engage=ss(.46f,1.14f,t),difficulty=region*.2f;
 buckClock+=dt;
 if(buckClock>rollPeriod-.64f){
  buckClock-=rollPeriod;buckSide=-buckSide;rollIndex++;
  rollPeriod=2.28f-.25f*difficulty+.40f*randf(rollIndex*91+routeSeed+37*region);
 }
 float heave=ss(-.28f,.33f,buckClock)*ss(1.13f,.41f,buckClock);
 float wave=heave*buckSide*(.81f+.19f*sine(13*t));
 buck=mix(buck,wave,dt*10);
 float sway=(.076f+.063f*difficulty)*sine(1.31f*t+.67f*rideCount)+.047f*sine(.79f*t+.3f);
 float drift=wave*(.25f+.13f*difficulty)+sway+.075f*storm*wind;
 float control=hasInput?clamp(ix,-1,1):0;
 if(autoRide){
  // Aim the head down the line to the shelf. Account for current turn
  // momentum so the hands ease off before the rider overshoots it.
  float dx=target.x-b->p.x,dz=maxf(6,target.z-b->p.z);
  float heading=clamp(dx/len(dx,dz),-.73f,.73f);
  control=clamp(3.25f*(heading-rideYaw)-.81f*turnVelocity-.65f*drift,-1,1);
 }
 // Seat and shoulders move before the spine. Reversing tension checks
 // the previous turn sooner than just releasing both reins.
 float intent=engage*control;
 float rate=rein*intent<0?15:10;
 rein=mix(rein,intent,dt*rate);
 float edge=ss(62,79,absf(b->p.x));
 float rateGoal=.59f*(rein+engage*drift)-edge*(b->p.x>0?1:-1)*.94f;
 float response=rateGoal*turnVelocity<0?5.4f:3.6f;
 turnVelocity=mix(turnVelocity,clamp(rateGoal,-.59f,.59f),dt*response);
 rideYaw=clamp(rideYaw+dt*turnVelocity,-.78f,.78f);
 if(rideYaw*turnVelocity>0&&absf(rideYaw)>.779f)turnVelocity*=.71f;
 b->dir=v(rideYaw,0,root(1-rideYaw*rideYaw));
 bank=mix(bank,clamp(.74f*turnVelocity+.46f*wave+.34f*rein,-1,1),dt*6);
 hero.roll=mix(hero.roll,clamp(.77f*rein+.23f*turnVelocity+.29f*wave,-1,1),dt*8);
 shake=maxf(shake,.23f*heave+.06f*absf(turnVelocity));
 // Grip responds to sustained hard turns, never to missed beats.
 // Brief corrections are free. Easing the turn recovers the rider.
 float stress=ss(.63f,.96f,absf(rein))*ss(.38f,.74f,absf(rideYaw));
 loadTime=clamp(loadTime+dt*(stress-(1-stress)*1.57f),0,2);
 float strain=ss(.65f,1.67f,loadTime);
 float fatigue=ss(rideLimit-5,rideLimit-2,t);
 gripLeft=sat(gripLeft+dt*(.16f*(1-strain)*(1-fatigue)-.32f*strain-.31f*fatigue));
}
static void tickBeast(float dt){
 Worm*b=&beast;b->age+=dt;

 if(life>0){
  beat-=dt;life=maxf(0,life-dt);
  if(beat<=0){beatCount++;beat=.77f;sound(THUD,.91f);shake=maxf(shake,.16f);scatter(lure,.21f,1,13,0);}
 }
 float fear=hero.noise;
 switch(b->state){
 case REST:
  b->alpha=0;
  if(!plantTime&&refractory<=0&&!safe&&hero.noise>=.96f)summon(0);
  break;
 case SEEK:{
  if(plantTime>0&&plantTime<PLANT_TOUCH)break;
  b->alpha=ss(0,.54f,b->age);
  if(!thumped){
   float lead=clamp(1.23f+region*.071f,.9f,1.6f);
   b->tgt=add(hero.p,mul(hero.vel,lead));b->tgt.y=0;
   if(safe){retreat=1;b->state=SINK;b->age=0;break;}
  }
  b->tgt.y=b->p.y=0;
  b->dir=unit(sub(b->tgt,b->p));
  float d=dist(b->p,b->tgt);
  b->p=add(b->p,mul(b->dir,dt*(10.5f+region*.91f)));
  fear=1.07f;
  if(d<10.8f||b->age>3.6f){
   b->state=LOCK;b->age=0;launch=b->p;impact=b->tgt;orbitSide=0;
   lockSpan=(thumped?1.72f:1.85f-region*.093f)+storm*.18f;
   // A storm masks the last stretch of pursuit. Once visible the
   // strike cannot retarget a player who is already dodging.
   warningSpan=inStorm()?(1.12f-.14f*storm):lockSpan;shownStrike=0;
   catchBeat=.64f+.173f*randf(113*beatCount+region*37+routeSeed+side*73);
   hitRadius=thumped?4.6f:4.92f+region*.14f;
   sound(WHIRL,.81f);shake=.27f;
  }
  break;
 }
 case LOCK:{
  if(!thumped&&!locationKnown()){
   V prediction=add(hero.p,mul(hero.vel,1.46f+region*.062f));
   prediction.y=0;
   impact=lerp(impact,prediction,dt*8);
   b->tgt=impact;
   b->dir=unit(sub(impact,b->p));
  }
  if(!shownStrike&&locationKnown()){
   shownStrike=1;if(warningSpan<lockSpan)sound(LATCH,.98f);
  }
  float t=sat(b->age/lockSpan);
  b->p=lerp(launch,impact,t*t*.41f+t*.59f);fear=1.24f;
  if(t>=1){
   b->state=BREACH;b->age=0;life=0;
   strikeDir=breachAxis();
   V p=land(impact.x,impact.z);
   float gap=dist(p,hero.p)-hitRadius;shockPower=shockDelay=0;
   scatter(p,5.2f,13,564,1);shake=safe?.19f:.31f+1.24f*ss(16,0,gap);flash=.52f;
   if(!safe&&gap>=0&&gap<11.5f){
    impactDir=unit(v(hero.p.x-p.x,0,hero.p.z-p.z));
    shockPower=ss(11.5f,.3f,gap);
    shockDelay=.074f+gap/21.f;
   }
   sound(BURST,1);hero.noise=0;notice=0;
   if(!safe&&dist(p,hero.p)<hitRadius)trip();
  }break;
 }
 case BREACH:
  b->p=add(impact,mul(strikeDir,b->age*6.7f));
  if(b->age>1.87f){
   ridePhase=b->age;b->state=SINK;b->age=0;
  }
  break;
 case RIDE:{
  float k=ss(0,1.12f,b->age);boarding=1-k;
  rideForces(b,dt);
  float stride=ss(.4f,2.68f,b->age);
  float speed=rideSpeed*(.76f+.24f*stride)+1.94f*sine(b->age*2.3f)-1.57f*absf(buck);
  b->p=add(b->p,mul(b->dir,speed*dt*(.44f+.56f*k)));
  b->p.x=clamp(b->p.x,-80,80);
  spine[0]=b->p;
  // Fixed-length constraints make the rest of the animal follow the turns
  // without stepping through history samples as the speed changes.
  for(int j=1;j<96;j++){
   V delta=sub(spine[j],spine[j-1]);
   spine[j]=add(spine[j-1],mul(unit(delta),.566f));
  }
  V f=seat(6);
  float h=f.y+3.70f-.25f*bank*bank;
  f=add(f,mul(right(b->dir),1.02f*bank));
  hero.ride=k;
  V facing=unit(sub(spine[4],spine[8]));
  V look=unit(sub(v(f.x,flyFrom.y,f.z),flyFrom));
  hero.fwd=unit(lerp(look,facing,ss(.12f,.6f,k)));
  hero.p=lerp(flyFrom,v(f.x,h,f.z),k);// The hooked lines pull the walker clear of the turning shoulder.
  // Take up the slack before crossing it, then settle onto the sixth rib.
  float lift=clamp(6.1f+.42f*(field(impact.x,impact.z)-flyFrom.y),5.72f,8.3f);
  hero.p.y+=lift*sine(k*PI)+1.35f*ss(0,.24f,k)*ss(.61f,.28f,k);

  if(k>=1&&gripLeft<=0)leaveBack(1);
  else if(k>=1&&dist(f,target)<reefs[region+1].r+4)leaveBack(0);
  else if(k>=1&&b->age>rideLimit)leaveBack(1);
  else if(k>=1&&f.z>target.z-2){
   // Passing beside a shelf is a voluntary step down onto sand.
   // Only loss of grip or fatigue throws the rider to the ground.
   leaveBack(0);
   landingSite=land(f.x,target.z-2);
  }
  break;
 }
 case SINK:
  b->alpha=1-ss(.13f,1.4f,b->age);
  b->p=add(b->p,mul(b->dir,dt*11));
  if(b->age>1.45f){b->state=REST;b->alpha=0;refractory=1;thumped=0;buck=bank=0;}
  break;
 }
 if(b->state&&b->alpha>0&&b->state!=SINK){
  float d=dist(b->p,hero.p);
  shake=maxf(shake,.042f+.27f*ss(24,0,d));
  int count=dt*(b->state==RIDE?610:160);
  V p=land(b->p.x,b->p.z);p.y+=.64f;
  if(b->state==RIDE){
   V a=seat(6);V side=right(b->dir);
   for(int s=-1;s<=1;s+=2){
    V fan=add(a,mul(side,s*2.85f));fan.y-=.22f;
    scatter(fan,1.68f,9.25f,6,2);
   }
  }else if(b->state==BREACH){
   scatter(impact,3.8f,8.5f,7,1);
  }
  scatter(p,3.5f,b->state==RIDE?7:5,count,1);
 }
 danger=mix(danger,fear,sat(dt*5));
}
static void step(float dt){
 if(mode==PAUSE)return;
 time+=dt;localWind=ss(380,620,hero.p.z)*ss(903,760,hero.p.z);wind=.6f*sine(time*1.52f)+.31f*sine(time*3.5f)+.11f*cs(time*.7f);
 breeze+=dt*(.85f+.47f*wind);
 if(mode==TITLE){motionRig(dt);return;}
 if(mode==WIN){chapter+=dt;shake*=1-dt*4;return;}
 if(mode==DEAD){
  deadTime=minf(3,deadTime+dt);beast.age=minf(.67f,beast.age+dt*.46f);if(deadTime<.62f)hero.p.y-=dt*deadTime*9;shake*=1-dt*3;
 }else{
  phase+=dt;setSun(solarTick+1);
  shake*=1-dt*5.4f;flash=maxf(0,flash-dt*2);
  refractory=maxf(0,refractory-dt);charge=maxf(0,charge-dt);notice=maxf(0,notice-dt);
  checkpoint=maxf(0,checkpoint-dt);arrival=maxf(0,arrival-dt);
  weather(dt);hitWave(dt);
  while(action>0){action--;act();}
  lowerThumper(dt);
  if(beast.state==RIDE){hero.moving=0;safe=0;hero.vel=v(0,0,0);hero.pace=1;}
  else if(release>0){
   release=maxf(0,release-dt/flightTime);
   float t=1-release;hero.ride=release;
   hero.p=lerp(flyFrom,landingSite,t);
   hero.p.y+=4*t*(1-t)*(thrown?2.93f:1.63f);
   hero.roll=thrown?bank*sine(t*PI):hero.roll*(1-dt*4);
   if(!release){
    scatter(hero.p,.84f,thrown?5.1f:3.2f,thrown?104:65,0);
    safe=boulder(hero.p.x,hero.p.z)<-.25f;
    sound(thrown?LAND:STEP,.89f);shake=thrown?.77f:.23f;
    hero.roll=0;hero.pace=0;
    if(thrown&&!safe){
     knocked=1;fallAge=riseProgress=0;standKey=0;
     fallTurn=bank<0?-1:1;falls++;
    }
   }
  }else{
   hardStep=pressure>.82f;quiet=pressure<.43f;
   int planted=plantTime>0&&plantTime<.78f;
   float bracing=1-storm*(hardStep?.47f:quiet?.072f:.33f);
   float control=knocked||planted?0:(1-.72f*stagger)*bracing;
   float want=hasInput?(hardStep?7.36f:quiet?1.92f:3.93f):0;
   want*=control;
   float scale=1/maxf(.0001f,len(ix,iz));
   V wish=v(ix*scale,0,iz*scale);
   float dh=field(hero.p.x+wish.x,hero.p.z+wish.z)-hero.p.y;
   want*=clamp(1-.43f*dh,.69f,1.32f);
   float grip=hasInput?10:15;
   hero.vel=lerp(hero.vel,mul(wish,want),sat(dt*grip));
   float sp=len(hero.vel.x,hero.vel.z);
   if(hasInput&&control>0){
    float turn=hero.fwd.z*wish.x-hero.fwd.x*wish.z;
    if(dot(hero.fwd,wish)<-.93f)turn=1;
    hero.fwd=unit(add(hero.fwd,mul(right(hero.fwd),clamp(turn*dt*18,-dt*11,dt*11))));
    hero.roll=mix(hero.roll,turn,sat(dt*8));
   }else hero.roll*=1-7*dt;
   if(!safe&&stumble>0)hero.p=add(hero.p,mul(impactDir,dt*stumble*1.48f));
   V free=add(hero.p,mul(hero.vel,dt));
   V resolved=walkable(free);
   if(dist(free,resolved)>.001f){
    float ratio=sat(dist(hero.p,resolved)/(sp*dt+.0001f));
    if(ratio<.4f&&hero.p.z<target.z-2){
     float side=hero.p.x>reefs[region].x?-1:1;
     V slip=walkable(add(resolved,v(side*sp*dt*.87f,0,-dt*.35f)));
     if(dist(slip,resolved)<.23f)resolved=slip;
    }
    sp*=maxf(.04f,ratio);
   }
   hero.p=resolved;
   hero.p.x=clamp(hero.p.x,-82,82);
   hero.p.z=clamp(hero.p.z,reefs[region].z-8,reefs[region+1].z+2);
   hero.p.y=field(hero.p.x,hero.p.z);
   safe=boulder(hero.p.x,hero.p.z)<-.25f;

   // Slope and wind stretch the stride on leeward sand.
   if(!safe&&control>0&&hasInput)hero.vel.x+=dt*(localWind*5.5f*wind+storm*(quiet?.6f:hardStep?6.9f:3.4f)*gust);
   hero.moving=mix(hero.moving,sat(sp/1.86f),dt*16);
   hero.pace=mix(hero.pace,hardStep&&hasInput?sat(sp/4.6f):sat((sp-4.1f)/4.7f),sat(dt*9));
   float old=hero.stride;
   hero.stride+=dt*PI*sp/(1.23f+.55f*hero.pace-.25f*load+.043f*sine(.57f*steps));
   if((int)((old+PI*.5f)/PI)!=(int)((hero.stride+PI*.5f)/PI)){
    steps++;
    int s=(steps%2?1:-1);
    V p=landing(s);
    p.y=field(p.x,p.z)+.047f;
    if(!safe){
     prints[(nprint++)%N(prints)]=(Mark){p,time,hero.fwd.x,hero.fwd.z,sat(sp/6.5f)};
     scatter(p,.117f,1.1f+sp*.26f,6+sp*1.6f,0);
     if(beast.state<=SEEK){
      float gain=(quiet?.045f:hardStep?.193f:.092f)*(1+.109f*region)*(1-.21f*amberLight)*(1+storm*(hardStep?.5f:quiet?-.19f:.13f));
      hero.noise=minf(1.2f,hero.noise+gain);
     }
    }
    sound(STEP,(quiet?.18f:hardStep?.73f:.34f));
   }
   hero.noise=maxf(0,hero.noise-dt*(safe?.89f:sp<.6f?.35f:.044f));
   hero.ride=0;
  }
  tickBeast(dt);rigLines(dt);
  float wave=safe||beast.state==RIDE||release>0?0:swell(hero.p.x,hero.p.z);
  footLift=mix(footLift,wave,sat(dt*26));
  motionRig(dt);
  distance=dist(target,hero.p);
  if(!knocked&&distance<reefs[region+1].r-.48f&&release<=0&&beast.state!=RIDE&&mode==WALK){
   region++;safe=1;hero.noise=0;checkpoint=3.4f;phase=0;charge=0;life=0;
   if(beast.state==SEEK||beast.state==LOCK||beast.state==BREACH){
    retreat=beast.state==BREACH?0:1;
    if(!retreat)ridePhase=beast.age;
    beast.state=SINK;beast.age=0;
   }
   sound(CHIME,.91f);
   if(region>=LAST){mode=WIN;chapter=0;unset();}
   else{target=reef(region+1);distance=dist(target,hero.p);}
  }
 }
 for(int j=0;j<N(grit);j++)if(grit[j].t>0){
  Grain*g=&grit[j];g->t-=dt;g->a=add(g->a,mul(g->vel,dt));g->vel.y-=12.7f*dt;g->vel.x-=dt*.87f;
 }
}

// A thumper is a fixed sound source. The lure, the approaching runner,
// the rider on the plates and the ejected runner form a single encounter.
enum {QUIET_DUNES,THUMPING,VAULT,ASTRIDE,FLUNG};
typedef struct {
 int mode,ambush,side,lastSide;
 U serial;
 V point,runFrom,release,land,beatAt,velocity,contact;
 float launchSpeed,airTime,slipYaw,rollSpeed,exitPhase;
 float phase,beat,distance,wait,slip,roll,buck,effort,drive,hit;
 float gait,snap,lock,exitSide,throwRoll,catchTilt,impact,exitAngle;
} Ride;
static Ride ride;
static const float kickTime=.18f;
static const float jumpTime=1.64f,throwTime=1.41f,catchTime=1.96f;
static void stepAt(V p,float amp,int k);
static V saddle(void);
static int onBack(void){return ride.mode==VAULT||ride.mode==ASTRIDE;}
static int rideScene(void){return ride.mode>=VAULT;}
static int cinematicRide(void){
 return ride.mode==VAULT||ride.mode==FLUNG||(ride.mode==ASTRIDE&&ride.phase<.48f);
}
// Eligibility follows the actual length, not the rounded HUD or unlock tier.
// Harmless thumpers still make sound, but cannot catch a juvenile worm.
static int canCarryRider(void){return mass>=20.0;}
static float rollAtPlate(float t){
 return (ride.roll+.035f*ride.effort*sn(t*3-ride.gait))*ramp(0,.62f,t)*ramp(6.7f,1.2f,t);
}
static float launchKick(void){
 if(ride.mode!=FLUNG)return 0;
 return ramp(0,.18f,ride.phase)*ramp(.64f,.19f,ride.phase);
}
static void placeThumper(V p,U serial,int ambush){
 int side0=hash(serial+world*301)&1?1:-1;
 if(serial==1)side0=1;
 ride=(Ride){.mode=THUMPING,.point=ground(p),.ambush=ambush,.serial=serial,
  .side=side0,.beat=.87f,.distance=len(sub(head,p))};
}
static void openDesert(void){
 U id=ride.serial;
 ride=(Ride){.serial=id,.wait=425+315*rand01(world+id*819u)};
}
static void seekDune(void){
 U id=ride.serial+1,q=hash(world+id*5327u);
 V d=dir(heading);
 V p=along(along(head,d,107+51*rand01(q)+4*girth),side(d),42*(rand01(q+3)-.5f));
 if(blocked(p,37)>=0||len(sub(p,vessel.station))<45&&vessel.active){ride.wait=58;return;}
 loop(i,CAP)if(folk[i].active&&sq(folk[i].p.x-p.x)+sq(folk[i].p.z-p.z)<sq(24)){
  ride.wait=58;return;
 }
 placeThumper(p,id,(id%3)!=2);
}
static void startRide(void){
 Ride*r=&ride;
 r->mode=VAULT;r->phase=0;r->snap=0;
 // The Fremen starts in the lee of the little ridge beside the piston.
 V d=dir(heading);
 r->runFrom=ground(along(along(r->point,side(d),r->side*(3.25f+.49f*girth+1.24f*max(0,girth-1.15f))),d,-1.42f));
 r->beatAt=r->point;
 r->beat=.01f;
 stepAt(r->point,1.03f,4);spray(r->point,.67f,32,0);
 charge=burst=leap=0;diving=0;
}
static void fling(void){
 Ride*r=&ride;
 r->exitAngle=-r->side*(.43f+.51f*ramp(1.12f,0,r->phase)+.12f*sn(2.3f*r->phase));
 r->exitPhase=r->phase;r->launchSpeed=speed;
 r->mode=FLUNG;r->phase=0;r->impact=0;r->snap=0;
 r->throwRoll=r->roll;r->catchTilt=r->buck;
 // The side moving fastest when the last hand comes free sets the fall.
 float impulse=r->roll+.14f*r->rollSpeed;
 r->exitSide=absf(impulse)>.045f?(impulse>0?1:-1):r->side;
 r->release=saddle();
 stepAt(r->release,1.18f,5);
 note(8,.67f);shake=.46f;
}
static V slipOff(void){
 float t=ramp(0,kickTime,ride.phase);
 return along(saddle(),side(dir(heading)),ride.exitSide*.29f*t*min(girth,2));
}
static void letGo(void){
 Ride*r=&ride;
 r->release=slipOff();
 V d=dir(heading);
 // Inherit forward speed and the lateral impulse of the rolling plates.
 float lateral=3.3f+min(2.2f,.42f*absf(r->rollSpeed))+.62f*girth;
 r->velocity=along(mul(d,.87f*r->launchSpeed),side(d),r->exitSide*lateral);
 float rise=1.55f+.36f*min(2,girth);
 float gravity=9.81f;
 // Solve the flight against the sloping sand. A high ridge can shorten
 // the flight. Keep a short interval for boots to slide before handoff.
 float t=.95f;
 loop(i,5){
  V hit=ground(along(r->release,r->velocity,t));
  float h=r->release.y-hit.y;
  t=bounded((rise+root(max(0,rise*rise+2*gravity*h)))/gravity,.47f,1.04f);
 }
 r->airTime=t;
 r->contact=ground(along(r->release,r->velocity,t));
 r->land=ground(along(r->contact,r->velocity,.46f*(throwTime-kickTime-t)));
 r->slipYaw=arc(r->velocity.x,r->velocity.z);
 // Match the contact point exactly, including on steep faces and elders.
 r->velocity.y=rise;
}
static void dropRunner(void){
 // Hand the same person back to the normal running / feeding simulation.
 U id=0xc4000000u|(hash(world+ride.serial*2089)&0x00ffffff);
 V p=ride.land;
 int x=fl(p.x/REGION+.5f),z=fl(p.z/REGION+.5f);
 if(!missing(id))loop(i,CAP)if(!folk[i].active){
  float yaw=ride.slipYaw;
  folk[i]=(Animal){p,yaw,0,.9f,.88f,1.3f,0,FREMEN,1,id,p,yaw,x,z,.35f};
  break;
 }
 trench(p,.49f,.056f);
}
// A continuous dive is sufficient. Reversals load the opposite side of
// the bridle, so skilled steering shortens the struggle substantially.
static void rideStep(float dt,float aim,int down){
 Ride*r=&ride;
 r->phase+=dt;
 if(r->mode==QUIET_DUNES){
  // Serial zero is the opening grace period, saved in seconds of
  // active travel. Subsequent lures keep their distance-based spacing.
  if(!r->serial){
   r->wait-=dt;
   if(r->wait<=0){
    V p=along(head,dir(heading),6.7f+1.05f*girth+6.28f*speed);
    if(blocked(p,20)>=0){r->wait=1;return;}
    placeThumper(p,1,1);
   }
   return;
  }
  r->wait-=speed*dt;
  if(r->wait<=0)seekDune();
  return;
 }
 if(r->mode==THUMPING){
  V delta=sub(r->point,head);delta.y=0;
  r->distance=len(delta);float f=dot(delta,dir(heading));
  r->beat+=dt;
  if(r->beat>=1.29f){
   r->beat-=1.29f;
   if(r->distance<109)stepAt(r->point,1.13f,4);
  }
  float reach=6.7f+1.05f*girth;
  if(r->distance<reach&&f>0&&f>r->distance*.45f&&dive<.59f&&threat<0){
   if(r->ambush&&canCarryRider()){startRide();return;}
   spray(r->point,.74f,21,0);openDesert();return;
  }
  // Missing the lure or passing fully submerged evades the ambush.
  if((f<0&&r->distance<reach)||(f< -41&&r->distance>63)||r->distance>259+5*girth)openDesert();
  return;
 }
 float dt0=r->phase;
 r->hit=max(0,r->hit-3.46f*dt);r->lock=max(0,r->lock-dt);
 if(r->mode==VAULT){
  r->beat+=dt;
  float t=dt0/jumpTime;
  if(t>=.24f&&r->snap<1){
   r->snap=1;spray(ground(along(r->runFrom,side(dir(heading)),-r->side)),.61f,28,0);
   stepAt(r->runFrom,.75f,3);
  }
  if(t>=.48f&&r->snap<2){r->snap=2;stepAt(head,.98f,5);shake=max(shake,.16f);}
  if(t>=.63f&&r->snap<3){r->snap=3;stepAt(head,.77f,5);}
  r->roll=r->side*.19f*ramp(.41f,.94f,t);
  r->buck=.35f*ramp(.21f,.66f,t)*ramp(1,.71f,t);
  if(t>=1){
   r->mode=ASTRIDE;r->phase=0;r->hit=1;r->impact=1;
   note(3,.67f);stepAt(head,1,3);shake=.43f;
   wavefront(head,girth,.63f,.52f);spray(head,.7f+girth*.37f,45,0);
  }
  return;
 }
 if(r->mode==ASTRIDE){
  r->impact=max(0,r->impact-2.22f*dt);
  r->effort=mix(r->effort,down?1:0,dt*(down?8:5));
  float was=r->gait;
  r->gait+=dt*(2.88f+r->effort*(5.5f+3.64f*r->slip));
  r->drive=mix(r->drive,aim,dt*7);
  if(down){
   int side0=aim>.37f?1:aim<-.37f?-1:0;
   r->slip+=dt*(.209f+.038f*absf(aim));
   if(side0&&side0!=r->lastSide&&r->lock<=0){
    int reverse=r->lastSide!=0;
    r->lastSide=side0;r->lock=.22f;
    r->slip+=reverse?.116f:.039f;r->hit=1;
    stepAt(saddle(),reverse?1.1f:.7f,5);shake=max(shake,.28f);
   }
   if(fl(was/PI)<fl(r->gait/PI)){
    note(0,.27f+.2f*r->slip);shake=max(shake,.19f);
    V splash=ground(along(head,side(dir(heading)),girth*(cs(r->gait)>0?1:-1)));
    spray(splash,.55f+girth*.25f,19,0);
   }
  }else r->slip=max(0,r->slip-dt*.058f);
  float pulse=sn(r->gait);
  float want=pulse*(.058f+r->effort*(.47f+.31f*r->slip))+.37f*r->drive+r->side*.19f*r->impact;
  // More inertia on elder worms. Keep the rider above the rolling shoulder.
  float elder=ramp(2,12,girth);
  float oldRoll=r->roll;
  r->roll=mix(oldRoll,want*(1-.49f*elder),dt*(17-6*elder));
  r->rollSpeed=mix(r->rollSpeed,(r->roll-oldRoll)/dt,dt*18);
  r->buck=mix(r->buck,(1-.42f*elder)*r->effort*(.25f-.48f*cs(2*r->gait))-.23f*r->impact,dt*16);
  if(r->slip>=1){r->slip=1;fling();}
  return;
 }
 if(r->mode==FLUNG){
  float e=ramp(0,.52f,dt0);
  r->roll=mix(r->throwRoll,0,e)-r->exitSide*(.54f-.24f*ramp(2,12,girth))*launchKick();
  r->buck=r->catchTilt*(1-e)+.89f*launchKick();
  r->effort*=1-6*dt;
  if(dt0>=kickTime&&r->impact==0){
   r->impact=1;letGo();
   spray(head,1.22f+.41f*girth,73,0);
   wavefront(head,girth,1.19f,.7f);note(2,.67f);
  }
  if(r->impact==1&&dt0>=kickTime+r->airTime&&!r->snap){
   r->snap=1;
   stepAt(r->contact,.87f,3);
   spray(r->contact,.58f,23,0);
   loop(i,6)trench(between(r->contact,r->land,i*.2f),.34f,.061f);
  }
  if(dt0>=throwTime&&r->impact<2){dropRunner();r->impact=2;shake=max(shake,.14f);}
  if(dt0>=catchTime)openDesert();
 }
}
static float ridePace(void){
 if(ride.mode==VAULT)return .29f;
 if(ride.mode==ASTRIDE)return .73f-.26f*ride.effort;
 if(ride.mode==FLUNG)return .23f+.77f*ramp(1.02f,catchTime,ride.phase);
 return 1;
}

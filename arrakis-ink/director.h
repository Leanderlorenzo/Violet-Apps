#include "sequence.h"
static float sinGrow(void){return sq(sn(PI*ramp(3.12f,1.32f,banner)));}
static float G,accum,crest,camFloat,camForce,camSlide,predatorLift;
static float reachCam(void){
 float levelOut=sinGrow();
 return eye==1?-.33f:eye==2?-girth*4.0f:(6.24f+girth*4.58f)*(1+(reduced?0:.12f*dive+.11f*leap+.19f*levelOut));
}
static void steerCam(float dt){
 // Pull back before an attacking head can cross the chase camera.
 float danger=0;
 if(threat>=0&&eye==0){
  float w=radiusOf(worms[threat].size);
  V off=sub(worms[threat].p,head);
  float back=ramp(.74f,-.54f,dot(norm(off),dir(huntYaw)));
  danger=w*back*ramp(30+10*w,8+4*w,len(off))*(1-dive);
 }
 predatorLift=mix(predatorLift,danger,dt*(danger>predatorLift?9:2.8f));
 float reach=reachCam();
 V p=ground(along(head,dir(huntYaw),-reach));
 float y=eye==2?max(head.y+1.45f*girth,p.y+.81f*girth):eye?p.y+1.36f+.42f*girth:mix(head.y,p.y,.34f)+2.8f+2.57f*girth;
 float minimum=p.y+(eye?.93f:1.42f);
 // A zero-length tick seats the camera on the current dune before the
 // first visible frame, including Continue and the reverse view.
 camY=max(minimum,dt==0?y:mix(camY,y,min(1,dt*(eye?13:8.1f))));
 G=mix(G,head.y,dt*8.7f);
 float lift=0;
 for(int k=2;k<=6;k++){
  float top=spine(k,0).y-head.y;
  lift=max(lift,top-.88f*girth);
 }
 crest=dt==0?lift:mix(crest,lift,min(1,dt*(lift>crest?11:4)));
 float aim=.42f*leap+.56f*pulse-.26f*dive+.34f*sinGrow()-.118f*chew;
 camForce+=dt*((aim-camFloat)*102-12.8f*camForce);
 camFloat+=dt*camForce;
 camSlide=mix(camSlide,turn,dt*5.4f);
}
static void drawCatch(void){
 if(eye==1||dying>0)return;
 loop(i,COUNT(catch)){
  Catch c=catch[i];
  if(c.age>=c.span)continue;
  float f=c.age/c.span;
  Animal b=c.actor;
  float scale=factor(b.type),sz=scale*(1-.45f*b.fall)*sq(1-f*f);
  if(sz<.038f)continue;
  float a=ease(f);
  V towards=along(face.p,face.n,girth*(.24f-.49f*f));
  V p=between(lift(b.p,b.fall*scale),towards,a);
  p.y+=4*f*(1-f)*(.84f+girth*1.21f);
  Frame body=orient(p,b.a+1.56f*sq(f),sz);
  if(zdist(p)<2*sz)continue;
  tilt(&body,b.fall+f*1.63f,.83f*b.fall+f*2.53f);
  if(b.type<3)person(body,b.type,b.walk+f*4,1,b.phase);
  else{material=ALLOY;truck(body,b.type,b.walk+f);material=PLAIN;}
 }
}
static void compose(int cover){
 illumination(cover);brush=0;
 if(cover){frontispiece();return;}
 if(!cover&&scene.type&&scene.type!=EAT_RIG){sequenceFrame();return;}
 if(cover){
  camera(v(0,sand(3,-10.6f)+1.12f,-21),0,wide?min(1.043f*H,.72f*W):min(.69f*H,1.39f*W),H*(wide?.648f:.619f));
 }else{
  float room=eye==0?predatorLift:0;
  float reach=reachCam()+room*2.94f;
  float motion=reduced?0:1;
  float zoom=1+motion*(-.092f*leap-.056f*dive-.058f*chew-.07f*sinGrow()-.049f*momentum);
  if(eye==2)zoom=1.04f;
  V p=along(head,dir(huntYaw),-reach);
  p.y=camY+girth*((eye==2?1.12f:.46f)*leap-.14f*dive);
  if(eye==0){
   p.y+=room*2.48f+crest*.71f+motion*camFloat*(.84f+.55f*girth);
   p=along(p,side(dir(huntYaw)),motion*camSlide*.35f*girth);
  }
  p.y=max(p.y,sand(p.x,p.z)+.94f);
  if(eye==2)p=along(p,side(dir(huntYaw)),.62f*girth);
  float shakeX=shake*(sn(now*68)*.006f+.0035f*sn(now*113))*motion;
  float entering=motion*max(.175f*ramp(.77f,0,intro),returning>0?0:sq(afterglow/.57f));
  if(eye==0){p.y+=entering*.89f;zoom-=entering*.17f;}
  float focal=min(H*(eye?.99f:.918f),W*(eye==2?1.31f:wide?.873f:.847f))*zoom;
  float hz=H*.44f;
  if(eye==2)hz=.335f*H;
  else if(!eye){
   float aim=H*((wide?.723f:.578f)+.038f*dive-.016f*leap);
   hz=bounded(aim-(p.y-G)*focal/reach,H*.127f,H*.56f);
   hz+=H*(.023f*momentum+.019f*camFloat)*motion;
  }
  hz+=H*motion*(.0029f*sn(distRun*.66f)+.013f*shake*sn(now*77));
  if(rigPulse.audible&&motion){
   float thud=rigPulse.shock+.71f*rigPulse.echo;
   float tremble=rigPulse.power*thud*thud*sn(rigPulse.age*72);
   hz+=H*.0019f*tremble;
   shakeX+=.00165f*sn(rigPulse.yaw)*tremble;
  }
  // Ease the sightline up while the transport is ahead. Never rotate
  // steering or move the camera away from the hunt.
  if(!eye&&vessel.active){
   V offset=sub(vessel.station,head);
   float front=dot(dir(huntYaw),offset),across=absf(dot(side(dir(huntYaw)),offset));
   float see=ramp(22,68,front)*ramp(.79f,.13f,across/max(front,1));
   float follow=see*ramp(.8f,2.61f,vessel.age)*ramp(9.4f,6.96f,vessel.age);
   float bias=wide?.449f:.428f;
   hz=mix(hz,max(hz,H*bias),follow*(reduced?.32f:1));
   focal*=1-(wide?.275f:.06f)*follow*motion;
  }
  camera(p,(eye==2?angle(huntYaw+PI+.146f):eye?heading:huntYaw)+shakeX,focal,hz);
  if(rideScene())followRider();
  // The shot and the chase share this same live end pose and lens.
  if(scene.type==EAT_RIG){sequenceFrame();return;}
  if(returning>0)rigCamera(1,1,1,0);
 }
 bow=head;direction=dir(heading);radius=cover?0:girth;
 dig=max(dive,ramp(.08f,.86f,returning));churn=distRun/(girth+.6f);surge=burst;breakTime=1-burst;
 if(cover)formations(1,cam);landscape();horizon(cover);
 if(!cover){
  if((eye!=1||rideScene())&&!dying){
   // Independent shadows under the segments follow their different heights.
   loop(i,4){
    float u=i*1.364f;V pos=spine(u,0);
    float lift=(pos.y-sand(pos.x,pos.z))/girth;
    if(lift<-1.28f)continue;
    float yaw=trail(u*girth).yaw;
    float s=ramp(-1.28f,-.17f,lift);
    V base=ground(pos);
    shadow(base,girth*1.69f,girth*1.94f,yaw,.65f*s*ramp(1.8f,.05f,lift));
    float r=girth*(.92f+.53f*sat(lift));
    shadow(along(base,sun,-r),r*1.54f,girth*1.71f,yaw,.51f*s);
   }
  }
  brush=RUBBLE;stoneFields();brush=0;showTransport();cast();loop(i,COUNT(worms))rivalModel(i);
 }else{
  scatterStone(-3.04f,-15.35f,2370,.109f,24);
  scatterStone(2.94f,-14.73f,1347,.071f,16);
  V p=ground(spine(.65f,1));shadow(p,4.3f,4.81f,-.77f,.81f);
  shadow(ground(spine(2.16f,1)),4.28f,5.28f,-.84f,.72f);
  shadow(ground(along(spine(.1f,1),sun,-2.72f)),5.5f,4.71f,-.73f,.48f);
 }
 drawWorm(cover);if(!cover){drawCatch();drawEncounter();}dustDraw(cover);
}
typedef struct{
 U magic;
 float size,x,z,yaw,dist;
 int eaten[7],best,quiet,view,calm;
 // Preserve the exact 1476 byte Violet / Classic checkpoint layout.
 // The last eight history slots now hold a tagged encounter record.
 U landSeed,grave[312],tag,rideSerial;
 float lureX,lureZ,travelLeft,escape,lengthTail;
 U rideState,number;
 struct{float x,z,angle,size;} beasts[7];
 float time,sky;
} Save;
static Save gameSave;
static void remember(void){
 if(mode==COVER)return;
 if(dying>0||mode==LOST){gameSave.magic=0;return;}
 gameSave=(Save){0x53444e32u,mass,head.x,head.z,heading,distRun,{0},largest,mute,eye,reduced,world};
 // Retain the original seven save slots shared with Classic. Keep the
 // closest active worms and the persistent hunter. Respawn distant roamers.
 int picked[7]={0,1,2,3,4,5,6};
 for(int i=7;i<COUNT(worms);i++){
  int far=0;
  loop(j,7)if(j!=1&&len(sub(worms[picked[j]].p,head))>len(sub(worms[picked[far]].p,head)))far=j;
  if(len(sub(worms[i].p,head))<len(sub(worms[picked[far]].p,head)))picked[far]=i;
 }
 loop(i,7){
  gameSave.eaten[i]=eaten[i];Rival*r=&worms[picked[i]];
  gameSave.beasts[i].x=r->p.x;gameSave.beasts[i].z=r->p.z;
  gameSave.beasts[i].angle=r->a;gameSave.beasts[i].size=r->swallowed?0:r->size;
 }
 gameSave.time=solarTime;gameSave.sky=skyTurn;
 gameSave.tag=0x72696431u;gameSave.rideSerial=ride.serial;
 gameSave.lureX=ride.point.x;gameSave.lureZ=ride.point.z;
 gameSave.travelLeft=ride.mode==FLUNG?510:ride.wait;
 gameSave.escape=ride.slip;
 gameSave.rideState=(onBack()?ASTRIDE:ride.mode==THUMPING?THUMPING:QUIET_DUNES)|(ride.ambush<<4);
 gameSave.lengthTail=(float)(mass-(double)gameSave.size);
 gameSave.number=countTaken;loop(i,COUNT(taken))gameSave.grave[i]=taken[i];
}
void* storage(void){return &gameSave;}
int bytes(void){return sizeof(Save);}
static int realLength(float s){union{float v;U u;}bits={s};return (bits.u&0x7f800000u)!=0x7f800000u;}
static void resume(void){
 if(gameSave.magic!=0x53444e32u||!(gameSave.size>=18&&realLength(gameSave.size))||!(absf(gameSave.x)<1e6f&&absf(gameSave.z)<1e6f&&absf(gameSave.yaw)<4))return;
 if(!(gameSave.dist>=1&&gameSave.dist<1e8f)||gameSave.best<0||gameSave.best>1000000)return;
 loop(i,7)if(gameSave.eaten[i]<0||gameSave.eaten[i]>10000000)return;
 saveSize=1;mute=gameSave.quiet&1;eye=gameSave.view>=0&&gameSave.view<3?gameSave.view:0;reduced=gameSave.calm&1;
}
void restore(void){resume();}
static void resetMenu(void){panel=REST;menuFocus(NOTHING,0);}
static void begin(int fresh){
 resetMenu();
 if(fresh)world=hash(world+seed+725);
 else if(saveSize)world=gameSave.landSeed;
 now=0;resetGame();mode=PLAY;noHud=0;
 if(!fresh&&saveSize){
  mass=gameSave.size;
  if(gameSave.tag==0x72696431u&&absf(gameSave.lengthTail)<=mass*1.e-7)mass+=gameSave.lengthTail;
  shownSize=mass;girth=radiusOf(shownSize);
  head=land(gameSave.x,gameSave.z);heading=huntYaw=gameSave.yaw;
  level=stage(mass);eye=gameSave.view>=0&&gameSave.view<3?gameSave.view:0;largest=gameSave.best;loop(i,7)eaten[i]=gameSave.eaten[i];
  resetPath();distRun=gameSave.dist;loop(i,COUNT(path))path[i].along+=distRun;
  if(gameSave.time>=0&&gameSave.time<184&&absf(gameSave.sky)<4){solarTime=gameSave.time;skyTurn=gameSave.sky;}
  countTaken=gameSave.number;loop(i,COUNT(taken))taken[i]=gameSave.grave[i];
  loop(i,CAP)folk[i].active=0;
  stream(1);learned=1;
  if(gameSave.tag==0x72696431u){
   int state=gameSave.rideState&15;
   if(state==ASTRIDE&&!canCarryRider()){
    // Early builds allowed a rider on a juvenile. Keep the checkpoint
    // but let the player dive freely and wait for an ordinary new lure.
    ride.serial=gameSave.rideSerial;openDesert();
   }else if(state==ASTRIDE){
    ride=(Ride){.mode=ASTRIDE,.serial=gameSave.rideSerial,.side=1,.phase=.65f,.slip=sat(gameSave.escape)};
   }else if(state==THUMPING&&absf(gameSave.lureX-head.x)<700&&absf(gameSave.lureZ-head.z)<700){
    placeThumper(land(gameSave.lureX,gameSave.lureZ),gameSave.rideSerial,(gameSave.rideState>>4)&1);
   }else ride=(Ride){.serial=gameSave.rideSerial,.wait=bounded(gameSave.travelLeft,0,750)};
  }else if(distRun>78){ride=(Ride){.serial=2,.wait=14};}

  loop(i,COUNT(worms)){
   if(i>=COUNT(gameSave.beasts)){scatterRival(i,0);continue;}
   float x=gameSave.beasts[i].x,z=gameSave.beasts[i].z,a=gameSave.beasts[i].angle,s=gameSave.beasts[i].size;
   if(absf(x)<1e6f&&absf(z)<1e6f&&absf(a)<4&&s>=10&&realLength(s))placeRival(i,land(x,z),a,s);
   else scatterRival(i,0);
  }
 }
 predatorLift=camSlide=camFloat=camForce=0;
 crest=0;G=head.y;steerCam(0);
 saveSize=0;accum=0;note(0,.56f);remember();
}
void boot(int mobile,int calm){
 resetMenu();waves();erosion();typeTime=0;typeMode=-1;printFace();solarTime=skyTurn=0;mode=COVER;saveSize=0;world=313;now=0;clearParticles();touch=mobile;reduced=calm;
 camera(v(0,sand(3,-10.6f)+1.12f,-21),0,wide?min(1.043f*H,.72f*W):min(.69f*H,1.39f*W),H*(wide?.648f:.619f));
 loop(i,93)dustStep(step,1);
}
void pauseGame(void){
 if(mode==PLAY){resetMenu();mode=PAUSE;}
 keys=pressed=held=0;padX=padY=finger=grip=0;remember();
}
static void view(int number){
 eye=number;camY=G+(eye==2?1.45f*girth:eye?1.36f+.42f*girth:3.15f+2.41f*girth);
}
static void toggleView(void){view(eye==0?1:0);}
void menuAction(int id){
 if(!menuArea(id).w)return;
 menuFocus(NOTHING,0);
 switch(id){
  case PRIMARY:
   if(mode==COVER)begin(0);
   else {mode=PLAY;resetMenu();}
   break;
  case PAUSE_HUNT:pauseGame();return;
  case INSTRUCTIONS:panel=GUIDE;break;
  case OPTIONS:panel=PREFERENCES;break;
  case RETURN_MENU:panel=REST;break;
  case START_OVER:mode=CONFIRM;break;
  case KEEP_HUNT:mode=PAUSE;resetMenu();break;
  case REPLACE_HUNT:case REPLAY:begin(1);return;
  case AUDIO_SETTING:mute=!mute;if(mute)resetSpatial();break;
  case MOTION_SETTING:reduced=!reduced;break;
  case SKY_SETTING:nextSky(eye==2?angle(huntYaw+PI+.146f):eye?heading:huntYaw);break;
 }
 remember();
}
void key(int k,int down){
 if(!down){keys&=~k;return;}
 if(mode==LOST){if(k==16||k==512)begin(1);return;}
 if(mode==COVER){if(k==32){mute=!mute;return;}begin(0);if(k>=16)return;}
 if(k==2048){nextSky(eye==2?angle(huntYaw+PI+.146f):eye?heading:huntYaw);remember();return;}
 if(k==32){mute=!mute;if(mute)resetSpatial();}
 if(mode==PLAY&&k==64)toggleView();
 if(mode==PLAY&&k==1024)view(eye==2?0:2);
 if(k==128){
  if(mode==PLAY)pauseGame();
  else menuAction(mode==CONFIRM?KEEP_HUNT:panel==REST?PRIMARY:RETURN_MENU);
  return;
 }
 if(mode==PLAY&&k==256)noHud=!noHud;
 if(k==512){
  if(mode==CONFIRM)menuAction(REPLACE_HUNT);
  else {pauseGame();resetMenu();menuAction(START_OVER);}
  return;
 }
 if(mode==PAUSE&&k==16){menuAction(panel==REST?PRIMARY:RETURN_MENU);return;}
 if(mode==CONFIRM&&k==16){menuAction(REPLACE_HUNT);return;}
 if(mode==PLAY&&k<32)keys|=k;
}
void controlMode(int mobile){
 if(touch==mobile)return;
 touch=mobile;resetGesture();
 pressed=held=0;finger=grip=padX=padY=0;
}
void contact(int type,float x,float y){
 if(type==1){
  if(mode==LOST){if(y>H*.52f)begin(1);return;}
  if(mode==COVER){begin(0);}
  else if(mode>=PAUSE){menuAction(tapZone(x,y));return;}
  else if(tapZone(x,y)==PAUSE_HUNT){pauseGame();return;}
  lastX=stickX=x;lastY=stickY=y;pressed=1;
 }
 if(type==3){finger=grip=padX=padY=0;held=pressed=0;}
 if(mode!=PLAY||!pressed)return;
 if(touch){
  float r=padRadius(),span=.091f*min(W,H);
  float dx=(x-stickX)/span,dy=(y-stickY)/r;
  // Let each axis follow long drags independently. A long dive should
  // leave the same amount of lateral steering as a shallow one.
  dx=bounded(dx,-1,1);
  dy=bounded(dy,-1.18f,1.18f);
  stickX=x-dx*span;stickY=y-dy*r;
  float across=absf(dx);
  // Ignore a little side drift when the thumb is pulling straight down.
  float dead=.185f+.065f*ramp(.24f,.94f,absf(dy));
  float amount=sat((across-dead)/(1-dead));
  // A shallow centre for tracking runners, then a short throw to full lock.
  float steer=(dx>0?amount:-amount)*(.44f+.56f*amount);
  finger=.76f*steer;
  grip=sat((-dy-.16f)*1.48f);
  // Prefer turning on shallow diagonals. Keep a deliberate dive engaged
  // while correcting the heading, until the thumb returns or lifts.
  held=dy>(onBack()?(held?.16f:.46f):held?.27f:max(.525f,.61f*across));
  padX=steer;padY=dy;
  return;
 }
 float m=min(W,H);
 float xx=(x-lastX)/m,yy=(lastY-y)/m;
 finger=bounded((xx-bounded(xx,-.018f,.018f))*5.7f,-1,1);
 grip=sat((yy-.03f)*4.2f);
 held=yy<-(held?.085f:.139f);
 lastX=x-bounded(xx,-.21f,.21f)*m;
}
// Reconstruct the moving scene before lettering. Both axes sample at
// pixel centres. A short eased filter keeps narrow ink strokes distinct.
// Descending rows and two cached scanlines permit an in-place resolve.
static void resolve(int w,int h){
 static U row[2][MAXW];
 static int slot[MAXW],weight[MAXW];
 int seen[2]={-1,-1};
 if(W==w&&H==h)return;
 loop(x,w){
  float s=max(0,(x+.5f)*W/w-.5f);
  int a=min((int)s,W-2);
  slot[x]=a;weight[x]=256*ease(s-a);
 }
 for(int y=h-1;y>=0;y--){
  float t=max(0,(y+.5f)*H/h-.5f);
  int j=min((int)t,H-2),b=256*ease(t-j);
  for(int k=j;k<=j+1;k++){
   int p=k&1;
   if(seen[p]==k)continue;
   seen[p]=k;const U*in=page+k*W;U*out=row[p];
   loop(x,w){int a=slot[x];out[x]=over(in[a],in[a+1],weight[x]);}
  }
  U *out=page+y*w,*lo=row[j&1],*hi=row[1-(j&1)];
  loop(x,w)out[x]=over(lo[x],hi[x],b);
 }
 layout(w,h);
}
void advance(float dt){
 if(mode<PAUSE){
  accum+=min(.16f,max(0,dt));
  while(accum>=step-.0000002f){
   if(mode==PLAY){simulate(step);steerCam(step);}
   else if(mode==COVER)now+=step;
   dustStep(step,mode==COVER);accum=max(0,accum-step);
  }
  remember();
 }
 penFrame(dt);
 int w=W,h=H;
 if(touch&&!webTurns&&detail<1){
  layout(max(160,fl(w*detail+.5f)),max(160,fl(h*detail+.5f)));
 }
 renderW=W;renderH=H;mobilePass=touch&&!webTurns&&mode!=COVER;
 compose(mode==COVER);
 illustrate(mode==COVER);
 resolve(w,h);
 pen=bounded(min(W/562.f,H/536.f),.69f,3.5f);
 hud();violetText();
}
U* pixels(void){
#ifdef __wasm__
 loop(i,W*H){
  U c=page[i];page[i]=(c&0xff00ff00)|((c>>16)&255)|((c&255)<<16);
 }
#endif
 return page;
}
float status(int i){
 float stats[]={mode,mass,heading,total(),distRun,dive,leap,eye,mute,reduced,level,eaten[3],eaten[4],eaten[5],target,head.x,head.z,speed,chain,now,threat,quarry,eaten[RIVAL],dying,banner,solarTime,phaseOfDay,scene.type,scene.phase,touch,finger,grip,held,pulseId,rigPulse.audible,rigPulse.heavy,rigPulse.power,rigPulse.yaw,rigPulse.distance,rigPulse.scent,rigPulse.i,COUNT(worms),vessel.active,vessel.landed,vessel.age,ride.mode,ride.slip,ride.distance,ride.effort,ride.phase,girth,ride.serial,panel,saveSize,noHud,renderW,renderH};
 return (U)i<COUNT(stats)?stats[i]:0;
}

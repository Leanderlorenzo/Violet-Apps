#include <stdio.h>
#include <assert.h>
#include <math.h>
#include "engine.c"

static void ticks(int n){
 loop(i,n){simulate(step);steerCam(step);dustStep(step,0);}
}
static void opening(int phone){
 size(phone?360:640,phone?764:352);boot(phone,0);begin(0);
 assert(ride.mode==QUIET_DUNES&&!ride.serial&&ride.wait==17);
}
static void waitFor(int state,int n){
 while(n-->0&&ride.mode!=state)ticks(1);
 assert(ride.mode==state&&mode==PLAY);
}
static void reloadHunt(int phone){
 remember();assert(bytes()==1476);boot(phone,0);restore();assert(saveSize);key(16,1);key(16,0);
 assert(mode==PLAY);
}
static void readyAt(double length){
 mass=shownSize=length;level=stage(length);girth=radiusOf(length);
 head=land(0,79);resetPath();placeThumper(land(.74f,96),1,1);
 loop(i,CAP)folk[i].active=0;
}
static void threshold(void){
 // Look at the true length on contact, including scores which round up on the HUD.
 double values[]={18,19.9,19.999,20,20.01,36,68,70,116,550,4000};
 loop(i,COUNT(values)){
  opening(0);readyAt(values[i]);
  if(values[i]<20){
   waitFor(QUIET_DUNES,240);assert(!rideScene()&&ride.slip==0);
   key(16,1);ticks(93);assert(dive>.8f&&diving);
  }else{
   waitFor(VAULT,160);
   float scale=rideScale();
   assert(scale>.6f&&scale<=factor(FREMEN));
   if(values[i]<=25)assert(scale<.7f);
   if(values[i]>=70)assert(scale==factor(FREMEN));
   waitFor(ASTRIDE,216);assert(rideScale()==scale);
   key(16,1);waitFor(FLUNG,690);assert(rideScale()==scale);
   ticks(171);assert(rideScale()==factor(FREMEN)&&ride.impact==2);
  }
 }
 opening(0);readyAt(19.9);ticks(25);
 feed(FREMEN,food[FREMEN],head);assert(mass>20);waitFor(VAULT,170);
 opening(0);readyAt(19.99);ticks(23);assert(distRun>1);
 ride.mode=ASTRIDE;ride.slip=.27f;
 double size0=mass,travel=distRun;
 reloadHunt(0);
 assert(!rideScene()&&ride.mode==QUIET_DUNES&&ride.wait>0&&ride.slip==0);
 assert(fabs(mass-size0)<.00001&&fabs(distRun-travel)<.001);
 puts("Sub-20, exact threshold, crossing with food, large riders and legacy juvenile saves passed.");
}
static float struggle(int phone,int rock,int restart){
 opening(phone);readyAt(phone?20:70);waitFor(VAULT,180);assert(ride.distance<10.1f);
 waitFor(ASTRIDE,215);ticks(67);assert(ride.slip==0&&!diving);
 if(phone)contact(1,180,530);
 int t=0;
 while(ride.mode==ASTRIDE&&t<680){
  int left=(t/44)%2;
  if(phone)contact(2,rock?(left?145:215):180,572);
  else{key(16,1);key(rock&&left?1:2,rock);key(!rock||left?2:1,0);}
  ticks(1);t++;assert(dive<.4f);
  if(t==112){
   float a=ride.slip;assert(a>.16f&&a<.8f);
   pauseGame();advance(.05f);assert(ride.slip==a&&mode==PAUSE);
   if(restart)reloadHunt(phone);else key(128,1);
   assert(ride.mode==ASTRIDE&&absf(ride.slip-a)<.00001f);
   if(phone)contact(1,180,530);
  }
 }
 assert(ride.mode==FLUNG&&ride.slip==1);
 ticks(30);assert(ride.impact==1&&ride.airTime>.46f&&ride.airTime<1.05f);
 V from=runnerPos();
 loop(i,90){
  ticks(1);V p=runnerPos();assert(len(sub(p,from))<.34f);
  assert(p.y>=sand(p.x,p.z)-.001f);from=p;
 }
 assert(dive>.8f&&diving);
 ticks(58);int landed=0;
 loop(i,CAP)if(folk[i].active&&folk[i].type==FREMEN&&(folk[i].id>>24)==0xc4)landed++;
 assert(landed==1);waitFor(QUIET_DUNES,90);assert(ride.wait>=425);
 if(phone)contact(3,0,0);else key(16,0);
 ticks(37);assert(leap>.25f);
 printf("%s, %s, reload %d, %.2f sec. One rider landed.\n",phone?"thumb":"keys",rock?"alternating":"holding",restart,t*step);
 return t*step;
}
static void growth(void){
 opening(0);ticks(25);assert(distRun>1);
 double marks[]={249.97,499.97,550,999.97,1999.97,15999.97,250000.03,100000000.1};
 float last=0;
 loop(i,COUNT(marks)){
  level=4;mass=shownSize=marks[i];girth=radiusOf(mass);banner=0;chain=0;
  assert(girth>last);last=girth;
  double before=mass;
  feed(FREMEN,food[FREMEN],head);
  assert(mass>=before+.099&&milestone(mass)>mass);
  if(milestone(mass)!=milestone(before))assert(banner>0);
  double saved=mass;
  placeRival(1,land(220,320),1,mass*1.36);
  float size0=worms[1].size;
  reloadHunt(0);
  assert(fabs(mass-saved)<.000001&&worms[1].size==size0);
  advance(.025f);
  printf("Saved %.3f m. Radius %.2f m. Next %.0f m.\n",mass,girth,milestone(mass));
 }
 opening(0);ticks(120);remember();gameSave.tag=0;gameSave.size=550;restore();begin(0);
 assert(mass==550&&ride.mode==QUIET_DUNES);
}
int main(void){
 setbuf(stdout,NULL);
 // The first lure now follows the opening truck, about 15 seconds
 // later than the previous 11.6 second encounter.
 opening(1);ticks(1200);assert(ride.mode==QUIET_DUNES&&ride.wait>0);
 float delay=ride.wait;reloadHunt(1);assert(ride.wait==delay);
 opening(1);ticks(3120);assert(ride.mode==THUMPING&&ride.ambush);
 waitFor(VAULT,144);
 growth();threshold();
 loop(p,2){
  float a=struggle(p,0,1),b=struggle(p,1,0);
  assert(a>4&&a<5&&b>1.2&&b<3&&b<a*.67f);
 }
 opening(0);readyAt(70);key(16,1);waitFor(QUIET_DUNES,650);assert(dive>.9f&&ride.serial==1);
 opening(0);readyAt(70);placeThumper(land(.25f,101),2,0);waitFor(QUIET_DUNES,260);
 assert(ride.serial==2&&!rideScene());ride.wait=.12f;
 waitFor(THUMPING,150);assert(ride.serial==3&&ride.ambush);
 reloadHunt(0);assert(ride.serial==3&&ride.mode==THUMPING&&ride.ambush);
 puts("Legacy, extended and mounted saves, evasion, decoy and recurring lures passed.");
}

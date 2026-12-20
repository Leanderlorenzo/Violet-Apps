#define TEST_PHONE
#include "phone.c"
#include <stdio.h>
#include <assert.h>
static void touchSample(int t,int x,int y){
 event((Event){0,t,0,x,y,0});
}
static void ticks(int ticks){
 loop(i,ticks){
  loop(j,2){simulate(step);steerCam(step);dustStep(step,0);}
  releaseDrag(step*2);
 }
}
static void touchMenuItem(int id){
 Region a=menuArea(id);assert(a.w>0);
 touchSample(1,a.x,SAFE+a.y);touchSample(3,a.x,SAFE+a.y);
}
// The glyph moves, but no demonstration step can steer or dive the worm.
static void testGuide(void){
 begin(1);ticks(68);assert(gesture.x<-.88f&&!held&&finger==0);
 pauseGame();float ts=gesture.clock;advance(.08f);assert(gesture.clock==ts);
 menuAction(PRIMARY);loop(i,136)updateGesture(step);assert(gesture.x>.85f&&!held&&finger==0);
 loop(i,208)updateGesture(step);assert(gesture.y>.89f&&!diving&&grip==0&&finger==0);
 loop(i,85)updateGesture(step);assert(gesture.release>0&&!leap);
 loop(i,84)updateGesture(step);assert(absf(gesture.x)<.001f&&absf(gesture.y)<.001f);
 begin(1);ticks(66);
 touchSample(1,360,1230);touchSample(2,487,1310);ticks(6);
 assert(gesture.user&&gesture.x>.8f&&gesture.y>.82f&&held&&finger>.62f);
 touchSample(2,244,1310);ticks(7);assert(held&&finger<-.59f&&gesture.x<-.8f);
 touchSample(3,244,1310);ticks(24);assert(!held&&leap>0&&gesture.press<.01f);
 controlMode(0);ticks(12);assert(!gesture.clock);
 controlMode(1);assert(!gesture.user);
 puts("Wordless directions, release, simultaneous steering, interruption, pause and keyboard isolation passed.");
}
int main(void){
 size(LW,LH);boot(1,0);sceneScale(.686f);
 static U fb[SW*SH+1];
 advance(.016f);present(fb,SW);
 assert(fb[SAFE*SW-1]==0&&fb[SH*SW]==0);
 loop(i,LH)loop(j,LW){
  assert(fb[(SAFE+i)*SW+j]==page[i*LW+j]);
  assert((page[i*LW+j]>>24)==255);
 }
 touchSample(1,350,800);touchSample(3,350,800);ticks(61);
 assert(mode==PLAY&&dive==0);
 loop(i,6){
  touchSample(1,340+i,810+i*63);
  loop(j,4){touchSample(2,340+i,810+i*63+j*15);ticks(3);}
  touchSample(3,340+i,810+i*63+45);ticks(2);
 }
 assert(charge>.78f&&dive>.91f);
 printf("Joined six drag sections into one dive with %.2f charge.\n",charge);
 ticks(33);assert(leap>.79f&&dive<.07f);
 ticks(60);touchSample(1,348,1107);touchSample(2,510,1108);ticks(33);
 assert(heading>.42f&&heading<.8f);
 touchSample(3,510,1108);ticks(12);assert(!pressed&&finger==0);
 touchSample(1,660,112);assert(mode==PAUSE);
 touchMenuItem(OPTIONS);touchMenuItem(SKY_SETTING);assert(phaseOfDay==1);touchMenuItem(RETURN_MENU);touchMenuItem(PRIMARY);assert(mode==PLAY);
 testGuide();
 puts("Release, breach, steering and native pause passed.");
}

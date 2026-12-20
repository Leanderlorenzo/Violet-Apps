#include <assert.h>
#include <stdio.h>
#define TEST_PHONE
#include "phone.c"
static void tap(int id){
 Rect a=region(id);
 assert(a.w>0&&a.x>=a.w*.5f-.01f&&a.x+a.w*.5f<=W+.01f);
 event((Event){0,1,0,2*a.x,2*a.y+SAFE,0});
 event((Event){0,3,0,2*a.x,2*a.y+SAFE,0});
}
static void thumbCheck(void){
 startRace();mode=RUN;
 for(int j=1;j<N;j++)team[j].p.z=-430;
 ship.speed=180;
 contact(1,180,610);contact(2,183,610);assert(!stick&&!pull);
 contact(2,212,610);assert(stick>.28f&&stick<.38f&&!pull);
 loop(i,60)run(STEP);
 float release=ship.p.x;contact(3,212,610);
 loop(i,60)run(STEP);
 assert(ship.p.x>release&&ship.p.x-release<3.3f);
 contact(1,180,610);contact(2,232,638);assert(stick>0&&!pull);
 contact(2,184,553);assert(!stick&&pull==1);
 contact(2,184,579);assert(pull==1);
 contact(2,184,602);assert(!pull);
 contact(2,128,667);assert(stick<0&&pull==-1);
 contact(2,128,637);assert(pull==-1);
 contact(3,128,637);assert(!stick&&!pull);
 grid(1);mode=TITLE;
}
int main(void){
 size(LW,LH);boot(1,0);studioMode(1);thumbCheck();
 tap(START);assert(mode==COUNTDOWN);
 loop(i,27)advance(.10f);
 assert(mode==RUN);
 event((Event){0,1,0,360,1100,0});event((Event){0,2,0,425,992,0});
 loop(i,6)advance(.081f);
 assert(stick>.31f&&pull==1&&ship.bank<0&&ship.thrust>.9f);
 event((Event){0,3,0,425,992,0});
 assert(stick==0&&pull==0);
 tap(HALT);float time=raceTime,dist=ship.p.z;
 assert(mode==PAUSED);tap(MUTE);assert(mute==1);tap(MUTE);
 advance(.1f);assert(dist==ship.p.z&&time==raceTime);
 tap(CONTINUE);advance(.1f);assert(mode==RUN&&ship.p.z>dist);
 tap(HALT);tap(RETRY);assert(mode==COUNTDOWN&&ship.passes==0&&!ship.broken&&!ship.dead);
 tap(HALT);tap(MENU);assert(mode==TITLE);advance(.12f);
 static U fb[SW*SH+1];
 present(fb,SW);assert(!fb[SAFE*SW-1]&&!fb[SW*SH]&&fb[SAFE*SW]==page[0]);
 puts("Native portrait controls, throttle, bank, pause, resume, restart, sound and framebuffer passed.");
}

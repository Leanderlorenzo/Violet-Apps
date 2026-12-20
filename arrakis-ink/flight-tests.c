#include <stdio.h>
#include <assert.h>
#include <math.h>
#include "engine.c"
static int peak,sideMax;
static int16_t stereo[2400];
static void soundBlock(FILE *file){
 int16_t *sound=audio(1200,48000);
 float pan=.85f*sn(rigPulse.yaw);
 loop(i,1200){
  int s=pan*tremorBuffer[i]+directional[i];
  peak=max(peak,absf(sound[i])+absf(s));sideMax=max(sideMax,absf(directional[i]));

  stereo[i*2]=bounded(sound[i]-s,-32767,32767);
  stereo[i*2+1]=bounded(sound[i]+s,-32767,32767);
 }
 fwrite(stereo,2,2400,file);
}
static void tick3(void){loop(k,3){simulate(step);steerCam(step);dustStep(step,0);}}
int main(void){
 size(360,764);boot(1,0);begin(0);loop(k,3)key(2048,1);
 FILE*file=fopen("approach.pcm","wb");
 float gap[DETAIL];loop(i,DETAIL)gap[i]=50;
 // Count active flight frames independently of the truck cutaway.
 int pausedFrames=0;
 for(int n=0;n<530;){
  tick3();soundBlock(file);
  if(scene.type){
   assert(scene.type==EAT_RIG&&scene.rig.type==ROVER);
   pausedFrames++;assert(pausedFrames<140);continue;
  }
  if(n%17==0){
   compose(0);illustrate(0);hud();
   loop(k,W*H)assert((page[k]>>24)==255&&isfinite(depth[k])&&depth[k]>=0);
  }
  loop(j,DETAIL){
   Drop *b=vessel.crew+j;
   if(b->state==1){
    assert(b->feet.y<=gap[j]+6.f);
    assert(b->feet.y>=b->spot.y-.02f);
    gap[j]=b->feet.y;
    loop(q,CAP)assert(!folk[q].active||folk[q].id!=b->id);
   }
  }
  if(n==144){assert(vessel.door>.9f);pauseGame();float t=vessel.age;advance(.035f);assert(vessel.age==t);key(128,1);assert(mode==PLAY);}
  if(n==320){
   assert(vessel.landed==DETAIL);
   int count=0;
   loop(j,DETAIL)loop(i,CAP)if(folk[i].active&&folk[i].id==vessel.crew[j].id){
    assert(folk[i].type==HARKONNEN);count++;
   }
   assert(count==DETAIL);
  }
  n++;
 }
 assert(pausedFrames>120);
 assert(!vessel.active&&vessel.landed==DETAIL&&sideMax>0);
 assert(peak<=32767);printf("5 boots down, departure, pause. Stereo peak %d side %d.\n",peak,sideMax);
 fclose(file);file=fopen("patrols.pcm","wb");
 loop(k,3){
  boot(1,0);begin(0);vessel.active=0;vessel.wait=60;
  openDesert(); // Keep the thumper out of this isolated footstep test.
  loop(i,CAP)folk[i].active=0;
  // An isolated patrol beyond footstep range adds nothing to the
  // directional channel. Near the listener its boot impacts remain.
  addBeast(k,k==1?6:-7,32,PI,43);
  sideMax=0;
  loop(n,42){tick3();soundBlock(file);}
  assert(sideMax==0&&footprint==0);
  folk[0].p=land(head.x+6,head.z+4);
  loop(n,6){tick3();soundBlock(file);}
  assert(sideMax>0&&footprint!=0&&footfall[footprint].k==k);
  printf("Patrol %d distant silence, near steps %d\n",k,sideMax);
  key(32,1);assert(mute);loop(j,COUNT(footfall))assert(footfall[j].amp==0);key(32,1);
 }
 fclose(file);
 clearSky();solarTime=95;vessel.wait=.001f;advanceDrop(.1f);assert(vessel.active);
 printf("All factions, mute, and recurring flight passed.\n");
}

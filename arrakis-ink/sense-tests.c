#include <assert.h>
#include <stdio.h>
#include "engine.c"
static void isolateRig(int type,float x,float z){
 loop(i,CAP)folk[i].active=0;
 quietSand();threat=-1;heading=0;dive=0;
 addBeast(type,head.x+x,head.z+z,0,0);
}
static void listenFor(int n){loop(k,n)readSand(step);}
static void pressureTests(void){
 loop(j,2){
  float life=j?1.16f:.92f;
  float size=mouthSize(18),start=size*.55f;
  ringBuf=0;wavefront(head,size,1.36f,life);
  float last=start;
  while(fronts[0].age<life){
   pressure(step);
   float d=fronts[0].spread;
   assert(d>=last);
   if(last==start)assert((d-start)/step>16);
   last=d;
  }
  assert(last>(j?6.f:4.9f)&&last<(j?6.6f:5.4f));
  printf("%s final radius %.2f m. ",j?"Breach":"Dive",last);
 }
 loop(j,2){
  isolateRig(j?CARRIER:HARVESTER,0,42);
  listenFor(85);
  camera(head,0,400,300);
  U base=0xff998855;int changes=0;
  float reach=j?21.f:15.f;
  loop(q,190){
   readSand(step);
   prepareField(0);
   assert(activeField&&trackReach==reach);
   for(int dz=-36;dz<=30;dz++){
    U out=spiceSand(base,CX,300,1.f/(42+dz));
    if(absf(dz)>=reach)assert(out==base);
    if(out!=base)changes++;
   }
  }
  assert(changes>0);
 }
 printf("Both track ripples visible at the source and absent outside their footprint.\n");
}
int main(void){
 size(360,800);boot(1,0);begin(0);
 isolateRig(HARVESTER,-55,110);
 int base=pulseId;
 listenFor(76);
 assert(rigPulse.yaw<-.42f&&!rigPulse.heavy&&rigPulse.audible&&pulseId==base+1);
 assert(rigPulse.distance>122&&rigPulse.distance<124);
 audio(4096,48000);
 int energy=0;loop(k,4096)energy+=absf(tremorBuffer[k]);assert(energy>10000);
 heading=-1;listenFor(26);assert(rigPulse.yaw>.49f&&rigPulse.echo==0);
 heading=PI;listenFor(1);assert(rigPulse.yaw>2.52f);
 isolateRig(CARRIER,105,145);listenFor(78);
 assert(rigPulse.yaw>.54f&&rigPulse.heavy&&rigPulse.audible&&pulseId==base+2&&rigPulse.echo==0);
 listenFor(23);assert(rigPulse.echo>.43f&&pulseId==base+2);
 isolateRig(CARRIER,-540,0);listenFor(90);assert(!rigPulse.audible&&rigPulse.scent>.2f&&pulseId==base+2);
 dive=1;listenFor(82);assert(rigPulse.audible&&pulseId==base+3);
 folk[rigPulse.i].active=0;listenFor(1);assert(rigPulse.i<0&&!rigPulse.audible&&rigPulse.scent==0);
 isolateRig(HARVESTER,310,0);listenFor(94);assert(!rigPulse.audible&&rigPulse.scent>.2f);
 dive=1;listenFor(87);assert(rigPulse.audible&&rigPulse.yaw>1.50f);
 isolateRig(HARVESTER,110,0);threat=0;int before=pulseId;listenFor(91);assert(pulseId==before);
 pressureTests();
 printf("Passed signal range, side changes, rear bearings, stereo pulse stem, single and double beats, scent, dive, disappearance and predator priority.\n");
}

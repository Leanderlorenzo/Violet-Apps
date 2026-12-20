#include <stdio.h>
#include <assert.h>
#include "engine.c"
static U before[360*764];
static void walkFor(int n){loop(i,n){simulate(step);steerCam(step);dustStep(step,0);}}
static int visibleShip(void){
 compose(0);illustrate(0);
 loop(i,W*H)if(media[i]==COCKLE||media[i]==KEEL)return 1;
 return 0;
}
int main(void){
 size(360,764);boot(1,0);begin(0);
 // Open chase in Pale Sand. Only dune pixels may catch spice light.
 walkFor(197);
 assert(!vessel.active&&!visibleShip());
 loop(i,W*H)before[i]=page[i];
 spiceBeds();
 int count=0;
 loop(i,W*H)if(before[i]!=page[i]){
  assert(media[i]==SAND&&depth[i]>0);count++;
 }
 assert(count>22);
 U beforeSeed=beds[bedSlot(0,0)].seed;
 removed(8);loop(i,CAP)folk[i].active=0;
 stream(1);assert(beds[bedSlot(0,0)].seed==beforeSeed&&beforeSeed);
 loop(n,2){
  key(2048,1);walkFor(60);
  assert(!visibleShip()&&!vessel.active&&phaseOfDay==n+1);
 }
 key(2048,1);walkFor(415);
 // The opening truck takes over the camera while the transport waits.
 assert(scene.type==EAT_RIG&&scene.rig.type==ROVER);
 float flightAge=vessel.age;
 walkFor(120);assert(vessel.age==flightAge);
 walkFor(200);assert(!scene.type&&vessel.active&&visibleShip()&&amber==1);
 assert(prepareMix().jet>0);
 key(2048,1);assert(phaseOfDay==4&&visibleShip());
 key(2048,1);assert(!visibleShip()&&!vessel.active&&prepareMix().jet==0);
 assert(!carrierPitch&&!hullWind&&!hullBass);
 key(2048,1);walkFor(345);assert(!vessel.active&&!visibleShip());
 boot(1,0);begin(0);
 solarTime=83.8f;walkFor(12);assert(!vessel.active);walkFor(22);
 assert(vessel.active);walkFor(517);assert(vessel.landed>0&&vessel.landed<DETAIL);
 U id=vessel.crew[0].id;
 int landed=vessel.landed;
 key(2048,1);key(2048,1);assert(!vessel.active);
 int found=0;loop(i,CAP)if(folk[i].active&&folk[i].id==id)found++;
 assert(found==1&&landed>0);
 clearSky();solarTime=147;walkFor(1795);assert(!vessel.serial);
 loop(j,CAP)folk[j].active=0;
 V p=land(0,110);
 assert(spaceForDrop(p)==5);
 loop(j,4)addBeast(FREMEN,p.x+29,p.z+5*j,0,313+j);
 assert(spaceForDrop(p)==3);
 addBeast(HARKONNEN,p.x+1,p.z+1,0,317);assert(spaceForDrop(p)==0);
 boot(0,0);begin(0);
 int flights=0,blocks=0;
 // Directly exercise the scheduler over two full sky cycles.
 loop(i,3680){
  solarTime=clockPhase(i*.1f);illumination(0);
  int prev=vessel.active;advanceDrop(.1f);
  if(vessel.active){
   if(!prev)flights++;
   assert(amber==1&&(phaseOfDay==3||phaseOfDay==4));
   assert(vessel.aboard>=3&&vessel.aboard<=5);
  }else blocks++;
 }
 assert(flights>=2&&flights<=4);
 printf("%d lit dune pixels. Both eclipses, manual dawn, engine cutoff, surviving patrol, harvest persistence, density, dusk and %d flights over two days passed.\n",count,flights);
}

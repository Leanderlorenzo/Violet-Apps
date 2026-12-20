#include <stdio.h>
#include <assert.h>
#include <math.h>
#include "engine.c"
// Deterministic input demonstration. Pick a gap 0.3s ahead.
static float courseInput(float off,float preview,float gain,float damp){
 float z=ship.p.z+ship.speed*preview;
 float target=channel(z)+off*sn(z*.007f);
 for(int i=max(0,(fl((z-516)/187)-1)*3);i<(fl((z-516)/187)+2)*3;i++){
  if(!presentSpire(i))continue;
  Spire s=spike(i);float dx=target-s.x;
  float force=(s.r+12-absf(dx))*ramp(142,24,absf(s.z-z));
  if(!s.fragile&&force>0)target+=(dx<0?-force:force);
 }
 return bounded((target-ship.p.x-ship.vx*damp)*gain,-1,1);
}
static void ecologyChecks(void){
 int found=0;
 for(int i=0;i<360;i++){
  if(!hasSpire(i))continue;
  Spire s=spike(i);int k=species(i);
  if(k==ROLLER){
   assert(s.z>3000);
   for(int t=0;t<20;t++){
    Spire m=spikeAt(i,t*.25f);
    assert(m.x-m.r>wall(s.z,-1)+2.8f&&m.x+m.r<wall(s.z,1)-2.8f);
   }
  }
  if(found&(1<<k))continue;
  found|=1<<k;
  startRace();mode=RUN;raceTime=2.34f;
  s=spike(i);
  float x=s.x+2.5f*s.tilt;
  spawn(0,x,s.z,290);
  obstacles(0,along(ship.p,v(0,0,-1),2.4f));
  if(s.fragile){
   assert(!ship.dead&&shattered(i)&&smashes==1);
   assert(debris[0].type==(k==SEEDPOD?PETAL:k==GLASS?CRYSTAL:ROCK));
   if(k==SEEDPOD)assert(ship.speed==290);else assert(ship.speed<290);
   obstacles(0,ship.p);assert(smashes==1);
   stepParts(STEP);render();
  }else assert(ship.dead&&!shattered(i));
  startRace();assert(presentSpire(i));
 }
 assert(found==63);
 assert(absf(rollOffset(45,0)-rollOffset(45,2))>.1f);
 // Exercise the full flight renderer at speed, including the sparse
 // cliff gardens, illuminated caps and deep gorge.
 for(int z=510;z<15100;z+=279){
  mode=RUN;raceTime=z/270.f;elapsed=raceTime;float x=channel(z);
  spawn(0,x,z,270);trackY=ship.p.y;
  render();
  loop(i,W*H)assert(isfinite(depth[i])&&depth[i]>=0);
 }
 puts("Six obstacle types, moving clearance, breakage, debris and landscape frames passed.");
}
static void raceChecks(void){
 startRace();mode=RUN;
 assert(place==N);
 ship.p.z=25;standings();assert(place==3);
 team[3].dead=1;standings();assert(place==2);
 ship.p.z=48;standings();assert(place==1);
 ship.p.z=14;standings();assert(place==4);
 startRace();mode=RUN;
 strike(0,1,18,1);assert(!ship.dead&&!ship.broken&&!wingLost);
 ship.bump=0;strike(0,1,81,1);assert(ship.broken==1&&!ship.dead&&wingLost);
 ship.bump=0;strike(0,1,43,1);assert(!ship.dead&&!wingLost);
 ship.bump=0;strike(0,1,59,1);assert(ship.dead);
 // The rim can absorb a hit that the core cannot. Run several more
 // physics steps to catch accidental repeat contacts with the same lip.
 loop(i,2){
  startRace();mode=RUN;
  Spire s=spike(0);
  float x=s.x+2.5f*s.tilt+(i?0:.88f*s.r);
  spawn(0,x,s.z-5,231);
  loop(k,15)if(!ship.dead)stepRacer(0,STEP);
  if(i)assert(ship.dead);
  else assert(!ship.dead&&ship.broken==1&&ship.scrape==1);
 }
 // Seven rows in each phrase. The first gap teaches steering, the
 // arches bring the full field back, and the basin offers a rest.
 int density[3]={0};
 loop(i,63)density[i/21]+=hasSpire(i);
 assert(density[0]<density[2]&&density[2]<density[1]&&density[1]==21);
 startRace();mode=RUN;
 Spire absent=spike(6);assert(!presentSpire(6));
 spawn(0,absent.x,absent.z,250);obstacles(0,ship.p);
 assert(!ship.dead&&!ship.scrape);
 int kinds=0;
 for(int z=1200;z<65000;z+=9){
  Reach a=reachAt(z);
  if(a.strength>.5f)kinds|=1<<a.kind;
  float x=channel(z);
  assert(wall(z,1)>x+23&&wall(z,-1)<x-23);
  assert(absf(terrain(x,z)-terrain(x,z+.5f))<.35f);
 }
 assert(kinds==31);
 puts("Live places, passing, wrecks, recoverable impacts and five terrain profiles passed.");
}
int main(){
 size(360,800);boot(1,0);ecologyChecks();raceChecks();
 loop(i,7){
  startRace();
  for(int j=0;j<120*125&&mode!=RESULT;j++){
   if(mode==RUN){
    keys=i==1||i>=3?POWER:0;
    if(i==4)keys=RIGHT;
    if(i==6)keys=sn(raceTime*1.96f)>.02f?POWER:0;
    if(i>=2&&i!=4){stick=courseInput(7.06f,.22f,.05f,.13f);if(i==5)stick=stick>.18f?1:stick<-.18f?-1:0;}
   }
   clockT+=STEP;run(STEP);assert(isfinite(ship.p.x)&&isfinite(ship.p.y)&&isfinite(ship.p.z));
  }
  if(i==0||i==1){assert(ship.dead&&mode==RESULT);assert(ship.done>1100);assert(file.record>=ship.done);}
  if(i==1)assert(peak>1000);
  if(i==2)assert(ship.done>3000||ship.p.z>3000);
  printf("Pilot %d: %.1fm, %.2fs. Peak %d km/h, close %d, smashed %d, scrapes %d, damage %d, end %d\n",i,ship.p.z,raceTime,peak,ship.passes,smashes,ship.scrape,ship.broken,mode);
 }

 startRace();mode=RUN;
 strike(0,1,41,1);assert(!ship.dead&&ship.broken==1);
 assert(debris[0].type==PORT);
 float y=debris[0].p.y;
 stepParts(STEP);assert(debris[0].p.y>y);
 ship.bump=0;strike(0,1,61,1);assert(ship.dead&&mode==COAST);
 int pieces=0;
 V wallHit=ground(wall(6088,-1)+1,6088);
 wallHit.y+=6;
 shed(wallHit,v(-71,0,-15),.78f,1,STEEL);
 stepParts(STEP);
 Part *d=&debris[headPart-1];assert(d->v.x>0&&d->p.x>wall(d->p.z,-1));
 loop(i,COUNT(debris))if(debris[i].life>0)pieces++;
 assert(pieces>=90);
 startRace();mode=RUN;
 Spire s=spike(2);
 spawn(0,s.x,s.z-1,225);obstacles(0,v(s.x,ship.p.y,s.z-2));
 assert(smashes==1&&shattered(2)&&!ship.dead);
 startRace();assert(!shattered(2));
 file.record=55.7f;file.sound=1;file.tag=0x53554e31;
 restore();assert(file.record==0&&mute);
 puts("Impacts, ejection, breakable rock, restart and save migration passed.");
}

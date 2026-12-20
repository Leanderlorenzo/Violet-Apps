#include <stdio.h>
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
// Feed a smooth steering signal to the normal 120 Hz simulation.
int main(void){
 size(540,1200);boot(1,0);int ending=0,done=0;
 FILE *f=fopen("flight.pcm","wb");
 for(int frame=0;frame<6300&&!done;frame++){
  if(frame==105)key(ENTER,1);
  if(mode==RUN){
   stick=courseInput(7.063272f,.306406f,.042350f,.057993f);
   keys=raceTime>1.02f&&sn(raceTime*1.96f)>.02f?POWER:0;
   if(raceTime>23.7f){keys=POWER;stick=-1;}
  }
  if(mode==RESULT&&++ending>=114)done=1;
  advance(1.f/60);
  fwrite(page,4,W*H,stdout);
  int16_t *m=audio(800,48000),*st=pan(),out[1600];
  loop(i,800){out[i*2]=m[i]-st[i];out[i*2+1]=m[i]+st[i];}
  fwrite(out,2,1600,f);
  if(!(frame%300))fprintf(stderr,"%d | %.2f m, %d km/h, %d close passes, %d rocks, damage %d\n",frame,ship.p.z,peak,ship.passes,smashes,ship.broken);
 }
 fprintf(stderr,"Flight %.1fm, %.2fs, %d close passes.\n",ship.done,raceTime,ship.passes);
 fclose(f);
}

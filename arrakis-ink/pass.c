// Record the same encounter using the keyboard in daylight and a thumb at dusk.
#include <stdio.h>
#include "engine.c"
int main(){
 size(604,1240);
 FILE *out=fopen("encounter.pcm","wb");
 // Keep both runs in real time, including the controls and return to play.
 loop(amberRun,2){
 boot(amberRun,0);
 int frames=600,pull=0,last=-1;
 loop(i,frames){
  if(!i){
   key(16,1);key(16,0);
   // Isolated recording checkpoint beside a thumper. The playable
   // game always starts a new hunt at 20 metres. Remove the introductory
   // patrol from this fixture to keep the measurement fixed at 70 m.
   mass=shownSize=70;girth=radiusOf(mass);level=stage(mass);resetPath();placeThumper(land(.74f,96),1,1);
   loop(k,CAP)if(folk[k].active&&folk[k].type<=ROVER&&folk[k].id<=10)folk[k].active=0;
   camY=G+3.15f+2.41f*girth;
   if(amberRun)loop(j,3)key(2048,1);
  }
  if(ride.mode!=last){
   fprintf(stderr,"Frame %d, rider %d at %.1f m.\n",i,ride.mode,head.z);
   last=ride.mode;
  }
  if(ride.mode==ASTRIDE&&ride.phase>.72f){
   if(amberRun){
    if(!pull)contact(1,302,898);
    float dx=105*sn(pull*.137f);
    contact(2,302+dx,997);
   }else{
    key(16,1);
    key(1,(pull/15)%2);key(2,1-(pull/15)%2);
   }
   pull++;
  }
  if(ride.mode==FLUNG&&ride.phase>1.39f&&pull){
   if(amberRun)contact(3,302,997);
   else{key(16,0);key(1,0);key(2,0);}
   pull=0;
  }
  advance(.025f);
  fwrite(page,4,W*H,stdout);
  int16_t *mono=audio(1200,48000),lr[2400];
  loop(j,1200){
   float dx=spatialTrack()[j]+sn(rigPulse.yaw)*.85f*tremorTrack()[j];
   float t=(i+j/1200.f)/40.f;
   float fade=ramp(0,.08f,t)*ramp(frames/40.f,frames/40.f-.24f,t);
   lr[j*2]=fade*bounded(mono[j]-dx,-32767,32767);
   lr[j*2+1]=fade*bounded(mono[j]+dx,-32767,32767);
  }
  fwrite(lr,2,2400,out);
  if(i%80==0){
   fprintf(stderr,"Frame %d, mass %.1f m, landed %d, caught %d Harkonnen.\n",i,mass,vessel.landed,eaten[HARKONNEN]);
  }
 }
 }
 fclose(out);
}

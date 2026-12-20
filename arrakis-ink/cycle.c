#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "engine.c"
static U film[390*782*6];
static void phase(int n,float time,int preview){
 solarTime=time;if(preview){skyTurn=0;illumination(0);skyTurn=angle(camYaw-az-.26f);}else skyTurn=0;
 advance(0);
 loop(y,H)memcpy(film+(6*y+n)*W,page+W*y,W*4);
 printf("time %.1f phase %d amber %.4f\n",time,phaseOfDay,amber);
}
int main(void){
 size(390,782);boot(0,0);typeTime=2;typeMode=COVER;now=1.75f;
 advance(0);assert(amber==0);begin(0);noHud=1;
 loop(i,166){simulate(step);steerCam(step);dustStep(step,0);}
 phase(0,4,0);phase(1,32,1);phase(2,71,0);phase(3,95,1);phase(4,123,1);phase(5,169,0);
 FILE*f=fopen("phases.raw","wb");fwrite(film,4,W*H*6,f);fclose(f);
 float prev=0;
 loop(i,1840){
  solarTime=i*.1f;illumination(0);
  assert(absf(amber-prev)<.009f);
  if(phaseOfDay==0||phaseOfDay==1)assert(amber==0);
  if(phaseOfDay==3||phaseOfDay==4)assert(amber==1);
  prev=amber;
 }
 return 0;
}

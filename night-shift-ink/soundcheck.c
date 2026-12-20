// Native listening test. With a path argument, capture every choreography
// and a series of quiet steps on each material to 48 kHz mono PCM.
#include "engine.c"
#include <stdio.h>
#include <assert.h>
static FILE *reel;
static int peak;
static int activeCue(int id){
 for(int i=0;i<POLYPHONY;i++)if(voices[i].id==id&&voices[i].vol)return 1;
 return 0;
}
static void blockAudio(int rate,int n){
 int16_t *s=audio(n,rate);
 for(int j=0;j<n;j++){
  int a=__builtin_abs(s[j]);assert(a<31000);if(a>peak)peak=a;
 }
 if(reel&&rate==48000)fwrite(s,2,n,reel);
}
static void performanceTest(int style,int rate){
 reset(0,0);silence();total=2;me.p=goal=P(11.18f,10.18f);me.ang=-PI*.25f;firstTap=1;
 people[1].p=add(me.p,mul(dir(me.ang),.74f));
 int sector=style<4?BEHIND:style<6?SIDE:FACING;
 int aware=style==BRACE||style==REBOUND||style==DIP;
 people[1].ang=me.ang+(sector==FACING?PI:sector==SIDE?1.42f:0);
 me.pace=3.48f;me.gait=.39f;downed=0;
 startPair(1,style,sector,aware,aware);
 int contact=-1,airAt=-1,trail=-1,land=-1;
 for(int j=0;j<117;j++){
  advance(1.f/60);
  if(airAt<0&&activeCue(SWISH))airAt=j;
  if(contact<0&&activeCue(TAKE)){
   assert(people[1].dead&&activeCue(TEAR)&&activeCue(EDGE_TONE)&&activeCue(FLECK));
   contact=j;
  }
  if(trail<0&&activeCue(TRAILING))trail=j;
  if(land<0&&activeCue(THUD)){land=j;assert(activeCue(GEAR));}
  blockAudio(rate,rate/60);
 }
 assert(airAt>0&&contact>airAt&&trail>contact&&land>trail);
 assert(__builtin_abs(contact-(int)(beat.contact*60))<=1);
 if(rate==48000)printf("Clip %d, motion %d, contact %d, follow %d, landing %d\n",style,airAt,contact,trail,land);
}
int main(int argc,char **argv){
 size(360,764);boot(0,0);
 if(argc>1)reel=fopen(argv[1],"wb");
 int rates[]={48000,44100,96000};
 for(int k=0;k<3;k++)for(int i=0;i<VARIATIONS;i++)performanceTest(i,rates[k]);
 for(int i=0;i<MATERIAL_COUNT;i++){
  silence();me.p=P(4,4);me.ang=0;tagFloor(4,4,2,2,i);
  for(int j=0;j<3;j++){
   footstep(&me,j%2,j*.5f);
   assert(activeCue(FOOT));
   for(int n=0;n<16;n++)blockAudio(48000,800);
  }
 }
 if(reel)fclose(reel);
 reel=0;
 boot(0,0);assert(footing(P(2.55f,2.49f))==SILL);
 int water=0;
 for(unsigned i=0;i<sizeof floorTags;i++)if(((uint8_t*)floorTags)[i]==WATER)water++;
 assert(water>64);
 boot(1,0);assert(footing(P(20.51f,3.3f))==CARPET&&footing(P(3.74f,12.63f))==CARPET);
 assert(footing(P(2.55f,3.31f))==BOARDS&&footing(P(11,3.31f))==TILE);
 boot(4,0);assert(footing(P(4.58f,3.83f))==CARPET);
 U state=rng;sound(TAKE,1);blockAudio(48000,2048);
 assert(rng==state);
 silence();mute=1;
 for(int i=0;i<2;i++){
  int16_t *s=audio(2048,48000);
  for(int j=0;j<2048;j++)assert(s[j]==0);
  mute=0;mode=PAUSE;
 }
 printf("Ten performances at 44.1, 48 and 96 kHz. Nine surfaces, silence and independent randomness passed. Peak %d.\n",peak);
}

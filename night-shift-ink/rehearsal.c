// Offline deterministic playthrough. Uses the public contact and frame APIs.
#ifdef TEST_PHONE
#include "phone.c"
static U screenTest[SW*SH];
#else
#include "engine.c"
#endif
#include <stdio.h>
#include <stdlib.h>
#include <assert.h>
static int frameNo,video;
static FILE *pcm;

static void frameStep(void){
 int prev=downed,health=hp;
 advance(1/60.f);assert(zoom==lens);
 if(mode==RUN){
  assert(px(me.p)>24&&px(me.p)<W-24);
  assert(py(me.p,1.82f)>39&&py(me.p,0)<H-15);
 }
 if(prev!=downed)fprintf(stderr,"Move %d style %d frame %d at %.2f s sector %d noticed %d\n",downed,variation,frameNo,frameNo/60.f,meeting,noticed);
 if(hp<health)fprintf(stderr,"Damage frame %d\n",frameNo);
 if(video){
  if(frameNo%3==0)fwrite(pixels(),4,W*H,stdout);
  fwrite(audio(800,48000),2,800,pcm);
 }
 frameNo++;
}
static void waitFrames(int frames){for(int i=0;i<frames;i++)frameStep();}
static void tapAt(float x,float y){
 fprintf(stderr,"L%d F%d  %.1f,%.1f\n",level+1,frameNo,x,y);
 assert(x>=0&&x<W&&y>=0&&y<H);
#ifndef TEST_PHONE
 x=(int)(x*10+.5f)*.1f;y=(int)(y*10+.5f)*.1f;
#endif
#ifdef TEST_PHONE
 int tx=landscape?719-(int)(y*2):(int)(x*2),ty=SAFE+(int)((landscape?x:y)*2);
 event((Event){.type=1,.x=tx,.y=ty});
 event((Event){.type=3,.x=tx,.y=ty});
#else
 contact(1,x,y);contact(3,x,y);
#endif
}
static V routes[5][32]={
 {{-1,0},{19.23,13.5},{16.1,11.62},{12.21,10.63},{11.25,8.1},{8,7.87},{4.08,8.4},{3.02,5.11},{2.55,3.28}},
 {{-1,0},{7.9,3.56},{10.97,2.57},{14.26,2.2},{18.61,2.4},{22.01,4.12},{25.45,3.28}},
 {{-1,0},{21.08,4.24},{19.38,7.95},{18.36,11.34},{19.15,13.97},{16.02,15.87},{11.61,16.34},{7.22,15.87},{7.37,11.74},{7.41,7.86},{6.24,5.46},{3.61,5.09},{2.55,3.28}},
 {{-1,0},{3.75,7.98},{-2,0},{8.01,8.62},{8.21,5.19},{9.47,2.82},{13.77,3.94},{17.34,3.88},{21.14,3.43},{25.45,3.28}},
 {{-1,0},{25.64,8.61},{23.84,10.16},{21.43,12.64},{19.74,14.75},{17.67,14.87},{13.8,14.41},{10.68,14.53},{8.06,14.89},{5.03,15.27},{3.02,12.07},{5.73,10.53},{5.08,8.11},{5.04,6.29},{2.37,4.88},{-10,0}}
};
static int timing[][18]={
 {60,16,8,14,15,15,43,6,3},
 {39,3,8,8,3,78,4},
 {39,11,16,12,8,10,10,4,14,4,16,3,7},
 {39,7,7,7,7,7,7,7,5,3},
 {39,16,8,14,15,15,43,6,3,80,49,7,10,7,13,6}
};
static void levelRun(int l){
 for(int i=0;routes[l][i].x&&mode==RUN;i++){
  V p=routes[l][i];int g=p.x<0?-(int)p.x:0;
  waitFrames(timing[l][i]);
  if(g){if(people[g].dead)continue;p=people[g].p;}
  // If a long corridor extends beyond the closer view, walk partway
  // along it first. Every input in this replay must be a visible tap.
  if(!g&&(px(p)<2||px(p)>W-2||py(p,0)>H-2)){
   V mid=lerp2(me.p,p,.56f);
   tapAt(px(mid),py(mid,.012f));
   waitFrames(14);
  }
  fprintf(stderr,"L%d.%d me%.2f,%.2f hp%d alerts%d down%d ",l,i,me.p.x,me.p.z,hp,alarms,downed);
  tapAt(px(p),py(p,g?.86f:.012f));
  int last=0;
  do{frameStep();last++;}while(mode==RUN&&(victim||tracked||path)&&last<440);
  assert(last<440);
 }
 fprintf(stderr,"Completed L%d at %d mode%d hp%d alerts%d down%d\n",l,frameNo,mode,hp,alarms,downed);
 if(l<4){
  assert(mode==UP);
  while(mode==UP)frameStep();
  assert(level==l+1);
 }else{assert(mode==WIN);waitFrames(175);}
}
int main(int argc,char**argv){
 video=argc>1;
#ifdef TEST_PHONE
 orientPhone(0);
 if(argc>1&&strcmp(argv[1],"wide")==0){orientPhone(1);video=0;}
#else
 size(1152,648);
#endif
 if(video)pcm=fopen(argv[1],"wb");
 boot(0,0);
#ifdef TEST_PHONE
 present(screenTest,720);
 for(int i=0;i<SAFE*720;i++)assert(!screenTest[i]);
 for(int y=0;y<H;y++)for(int x=0;x<W;x++)assert(screenTest[landscape?(SAFE+2*x)*SW+718-2*y:(SAFE+2*y)*SW+2*x]==frame[y*W+x]);
#endif
 for(int i=0;i<5;i++)levelRun(i);
 fprintf(stderr,"Outcome %d at %d frames. %d takedowns, %d alerts, %d HP\n",mode,frameNo,downed,alarms,hp);
 if(video)fclose(pcm);
 return 0;
}

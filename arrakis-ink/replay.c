#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "engine.c"
// Render a run through the same controls used by a player. No simulation state edits.
static int choice=-1;
static int evading=-1;
static int diveEnd=0,avoid=1;
static int steer(int frame){
 float best=1e6f,aim=0,range=0;int id=-1;
 loop(i,CAP+COUNT(worms)){
  int enemy=i>=CAP;
  V p;float a,speed0;
  if(!enemy){
   Animal b=folk[i];if(!b.active||mass<limit[b.type])continue;
   p=b.p;a=b.a;speed0=b.speed;
  }else{
   Rival r=worms[i-CAP];
   if(r.size>=mass||r.swallowed>0)continue;
   p=r.p;a=r.a;speed0=r.pace;
  }
  V r=sub(p,head);float dist=len(r),ang=angle(arc(r.x,r.z)-heading);
  float cost=dist+absf(ang)*(speed*1.9f+15);
  if(i==choice)cost*=.67f;
  if(enemy)cost*=.81f;
  if(!enemy&&folk[i].type>=ROVER)cost*=.70f;
  if(!enemy&&folk[i].type>=HARVESTER&&!eaten[HARVESTER])cost*=.55f;
  if(absf(ang)>1.8f&&dist<speed)cost*=4;
  if(cost<best){
   best=cost;id=i;range=dist;
   V t=along(r,dir(a),speed0*min(1.51f,dist/max(speed,5)));
   aim=angle(arc(t.x,t.z)-heading)-turn*.105f;
  }
 }
 // Listen for the next rig over the ridge right after the first catch.
 if(!avoid&&frame>=805&&frame<1170){
  loop(i,CAP)if(folk[i].active&&folk[i].type==CARRIER&&len(sub(folk[i].p,head))<288){
   V r=sub(folk[i].p,head);
   aim=angle(arc(r.x,r.z)-heading)-turn*.132f;
   range=len(r);id=i;break;
  }
  if(frame<950)diveEnd=0;
  if(frame==952)diveEnd=1035;
 }
 choice=id;
 if(avoid&&threat>=0&&alertDist<66)diveEnd=frame+108;
 if(frame>=diveEnd&&burst<=0&&range>32&&range<43+girth*2&&absf(aim)<.26f)diveEnd=frame+(frame<150?39:34);
 float a=bounded(aim*2.88f,-1,1);
 if(frame<120)a=0;
 float amount=(root(.51f*.51f+1.96f*absf(a))-.51f)/.98f;
 float x=W*.48f+padRadius()*(a<0?-1:1)*(.079f+.91f*amount);
 float y=H*.835f+padRadius()*(frame<diveEnd?.91f:(range>32&&frame>205)?-.96f:0);
 contact(2,x,y);
 return id;
}
static void inputs(int frame){
 if(frame<0)return;
 if(!frame)contact(1,W*.48f,H*.835f);
 if(!avoid&&(frame==759||frame==1090)){
  illumination(0);
  do key(2048,1);while(phaseOfDay!=(frame==759?2:3));
 }
 if(frame%2==0&&mode==PLAY)steer(frame);
}
static void photo(int n){
 char name[100];snprintf(name,sizeof name,"pic%04d.ppm",n);
 FILE*f=fopen(name,"wb");fprintf(f,"P6\n%d %d\n255\n",W,H);
 loop(i,W*H){U c=page[i];fputc(c>>16,f);fputc(c>>8,f);fputc(c,f);}fclose(f);
}
int main(int argc,char**argv){
 int film=argc>1&&!strcmp(argv[1],"film"),poster=argc>1&&!strcmp(argv[1],"poster");
 int frames=argc>2?atoi(argv[2]):6000;
 avoid=argc<=3||atoi(argv[3]);
 size(poster?1920:648,poster?1080:1376);
 boot(!poster,0);
 if(poster){now=1.25f;typeMode=0;typeTime=1.25f;advance(.08f);photo(9999);return 0;}
 FILE*audioOut=film?fopen("run.s16",avoid?"ab":"wb"):NULL;
 int last=0,lost=-1,th=-1,lv=0,totalFrames=0;
 for(int i=-72;i<frames;i++){
  inputs(i);
  int record=film&&(!avoid?
   (i<290||(i>=568&&i<1580)):
   ((i>=3421&&i<3706)||(i>=4930&&i<5110)||(i>=6960&&i<7150)||
    (i>=8234&&i<8540)||(i>=9567&&i<9740)||(i>=9940&&i<10253)));
  if(record){
   totalFrames++;advance(1.f/40);fwrite(page,4,W*H,stdout);int16_t *mix=audio(1200,48000),*hammer=tremorTrack(),lr[2400];
   float pan=sn(rigPulse.yaw)*.85f;
   loop(j,1200){
    float k=pan*hammer[j]+spatialTrack()[j];
    lr[2*j]=bounded(mix[j]-k,-32766,32766);lr[2*j+1]=bounded(mix[j]+k,-32766,32766);
   }
   fwrite(lr,2,2400,audioOut);
  }else{
   if(i<0){loop(k,3){now+=step;dustStep(step,1);}continue;}
   loop(k,3){simulate(step);steerCam(step);dustStep(step,0);}
   if(film)audio(1200,48000);
   if(argc>4){
    loop(j,argc-4)if(i==atoi(argv[j+4])){compose(0);illustrate(0);hud();photo(i);}
   }
  }
  if(i%400==0||total()!=last||th!=threat||lv!=level||dying&&lost<0){
   fprintf(stderr,"%5d  %5.1fs %5.0fm  len %5.1f  ate %2d  trucks %2d %2d %2d   worm %d   lv %d   threat %2d %3.0f   aim %3d  %.0f %.0f %s\n",i,i/40.,distRun,mass,total(),eaten[3],eaten[4],eaten[5],eaten[6],level,threat,alertDist,choice,head.x,head.z,dying?"DEVOUR":"");last=total();th=threat;lv=level;
  }
  if(dying&&lost<0)lost=i;
  if(lost>0&&i>lost+188)break;
 }
 if(film){fclose(audioOut);fprintf(stderr,"Encoded %d frames, %.3f seconds.\n",totalFrames,totalFrames/40.0);}
}

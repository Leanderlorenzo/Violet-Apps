/* VioletOS. Native portrait framebuffer with reserved system area. */
#define PHONE
#include <poll.h>
#include <fcntl.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <unistd.h>
#include <time.h>
#include "engine.c"
enum{SW=720,SH=1600,SAFE=72,LW=SW,LH=SH-SAFE};
typedef struct{uint64_t when;uint16_t type,code;int x,y,value;} Event;
static int focussed=1,stop,changed=1;
// Under load the touch driver can break a continuous drag into short
// chains. Rejoin nearby samples, including a release and press delivered
// together. Single taps and the pause hot spot still act immediately.
static float tailTime,tailX,tailY,dragY,dragX;
static int lifted,dragged;
static void releaseDrag(float dt){
 if(tailTime>0)tailTime=max(0,tailTime-dt);
 if(lifted&&(tailTime<.14f||mode!=PLAY)){
  contact(3,tailX,tailY);lifted=0;
 }
}
static void event(Event e){
 if(e.type==7){
  if(e.value==1)focussed=changed=1;
  if(e.value==2){focussed=0;pauseGame();}
  if(e.value==3)stop=1;
  lifted=dragged=0;tailTime=0;
  return;
 }
 if(!focussed||e.type<1||e.type>3)return;
 float x=e.x,y=e.y-SAFE;
 if(e.type==1&&e.y<SAFE)return;
 if(e.type==1){
  if(mode==PLAY&&tailTime>0&&sq(x-tailX)+sq(y-tailY)<sq(108)&&!(x>W-114&&y<108)){
   lastX=dragX;lastY=dragY;pressed=1;e.type=2;
  }else{
   if(lifted)contact(3,tailX,tailY);
   dragged=0;
  }
  lifted=0;tailTime=0;
 }
 if(e.type==2&&pressed){dragged=1;lifted=0;tailTime=0;}
 if(e.type==3&&pressed&&dragged&&mode==PLAY){
  tailTime=.215f;dragX=lastX;dragY=lastY;lifted=1;
 }else{
  contact(e.type,x,y);tailX=x;tailY=y;
 }
 changed=1;
}
static void present(U *dst,int pitch){
 const U*src=pixels();
 // The interface uses every physical pixel, excluding the system bar.
 loop(y,LH){
  U *p=dst+(SAFE+y)*pitch;
  loop(x,LW)p[x]=src[y*LW+x];
 }
}
#ifndef TEST_PHONE
static uint64_t micros(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec*1000000ull+t.tv_nsec/1000;}
#define FILE_PATH "/data/arrakis-erg"
int main(void){
 int screen=open("/dev/violet/screen",O_RDWR),events=open("/dev/violet/events",O_RDONLY);
 U info[6]={0};
 if(screen<0||events<0||ioctl(screen,0x5601,info)||info[0]!=SW||info[1]!=SH||info[2]<SW*4||info[3]!=1||info[5]<info[2]*SH)return 2;
 U*base=mmap(0,info[5],PROT_READ|PROT_WRITE,MAP_SHARED,screen,0);
 if(base==MAP_FAILED)return 3;
 int speaker=open("/dev/violet/audio",O_WRONLY|O_NONBLOCK);
 U spec[]={48000,1,1,0};
 if(speaker>=0&&ioctl(speaker,0x5610,spec)<0){close(speaker);speaker=-1;}
 size(LW,LH);boot(1,0);
 float quality=.686f;int heavy=0,light=0;sceneScale(quality);
 int data=open(FILE_PATH,O_RDONLY);
 if(data>=0){int n=read(data,storage(),bytes());if(n==bytes()||n==bytes()-8)restore();close(data);}
 uint64_t saved=0;
 uint64_t last=micros();double remain=0;
 while(!stop){
  int wait=!focussed?-1:(mode>=PAUSE&&!changed?100:0);
  for(int i=0;i<40;i++){
   struct pollfd p={events,POLLIN,0};
   if(poll(&p,1,i?0:wait)<=0)break;
   Event e;if(!(p.revents&POLLIN)||read(events,&e,sizeof e)!=sizeof e)return 4;
   event(e);
  }
  if(!focussed||stop){last=micros();continue;}
  uint64_t now=micros();float dt=min(.10f,(now-last)*.000001f);last=now;
  advance(dt);releaseDrag(dt);
  if(speaker>=0&&mode==PLAY&&!mute){
   remain+=48000*dt;int n=(int)remain;remain-=n;
   if(n>0)write(speaker,audio(n,48000),n*2);
  }
  present(base,info[2]/4);changed=0;
  U region[6]={0,SAFE,SW,SH-SAFE,0,0};
  if(write(screen,region,sizeof region)!=sizeof region)return 5;
  if(mode!=COVER&&(now-saved>2500000||mode>=PAUSE)){
   int fd=open(FILE_PATH,O_WRONLY|O_CREAT|O_TRUNC,0600);
   if(fd>=0){write(fd,storage(),bytes());close(fd);}
   saved=now;
  }
  uint64_t spent=micros()-now;
  if(mode==PLAY){
   heavy=spent>36000?heavy+1:0;
   light=spent<20500?light+1:0;
   if(heavy>=8||light>=72){
    quality=bounded(quality*(heavy?.91f:1.08f),.52f,1);
    sceneScale(quality);light=heavy=0;
   }
  }
  if(spent<15500){struct timespec t={0,(long)(15900-spent)*1000};nanosleep(&t,0);}
 }
 return 0;
}
#endif

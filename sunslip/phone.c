/* VioletOS. Native portrait framebuffer with reserved system area. */
#define PHONE
#include <poll.h>
#include <fcntl.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <unistd.h>
#include <time.h>
#include "engine.c"
enum{SW=720,SH=1600,SAFE=72,LW=360,LH=764};
typedef struct{uint64_t when;uint16_t type,code;int x,y,value;} Event;
static int focussed=1,stop,changed=1;
static void event(Event e){
 if(e.type==7){
  if(e.value==1)focussed=changed=1;
  if(e.value==2){focussed=0;pauseGame();}
  if(e.value==3)stop=1;
  return;
 }
 if(!focussed||e.type<1||e.type>3||(e.type==1&&e.y<SAFE))return;
 contact(e.type,e.x*.5f,(e.y-SAFE)*.5f);changed=1;
}
static void present(U *dst,int pitch){
 const U*src=pixels();
 // Two physical pixels per sample in each direction. Preserve the status area.
 loop(y,LH){
  U *p=dst+(SAFE+y*2)*pitch;
  loop(x,LW){
   U c=src[y*LW+x];
   p[0]=p[1]=p[pitch]=p[pitch+1]=c;p+=2;
  }
 }
}
#ifndef TEST_PHONE
static uint64_t micros(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec*1000000ull+t.tv_nsec/1000;}
#define FILE_PATH "/data/sunslip-v1"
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
 int data=open(FILE_PATH,O_RDONLY);
 if(data>=0){int n=read(data,storage(),bytes());if(n==bytes())restore();close(data);}
 float best=file.record;int quiet=file.sound;
 uint64_t last=micros();double remain=0;
 while(!stop){
  int wait=(!focussed||(mode>=RESULT&&!changed))?-1:0;
  for(int i=0;i<40;i++){
   struct pollfd p={events,POLLIN,0};
   if(poll(&p,1,i?0:wait)<=0)break;
   Event e;if(!(p.revents&POLLIN)||read(events,&e,sizeof e)!=sizeof e)return 4;
   event(e);
  }
  if(wait<0)last=micros();
  if(!focussed||stop)continue;
  uint64_t now=micros();float dt=min(.10f,(now-last)*.000001f);last=now;
  advance(dt);
  if(speaker>=0&&mode>=COUNTDOWN&&mode<=COAST&&!mute){
   remain+=48000*dt;int n=(int)remain;remain-=n;
   if(n>0)write(speaker,audio(n,48000),n*2);
  }
  present(base,info[2]/4);changed=0;
  U region[6]={0,SAFE,SW,SH-SAFE,0,0};
  if(write(screen,region,sizeof region)!=sizeof region)return 5;
  if(file.record!=best||file.sound!=quiet){
   int fd=open(FILE_PATH,O_WRONLY|O_CREAT|O_TRUNC,0600);
   if(fd>=0){
    if(write(fd,storage(),bytes())==bytes()){best=file.record;quiet=file.sound;}
    close(fd);
   }
  }
  uint64_t spent=micros()-now;
  if(spent<15500){struct timespec t={0,(long)(15900-spent)*1000};nanosleep(&t,0);}
 }
 return 0;
}
#endif

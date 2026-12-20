/* VioletOS. Portrait by default. Optional landscape with the top on the left. */
#define PHONE
#include <poll.h>
#include <fcntl.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <unistd.h>
#include <time.h>
#include "engine.c"
enum{SW=720,SH=1600,SAFE=72,LW=764,LH=360};
typedef struct{uint64_t when;uint16_t type,code;int x,y,value;} Event;
static int focussed=1,stop,changed=1;
static void orientPhone(int wide){
 landscape=wide;
 size(wide?LW:LH,wide?LH:LW);
 changed=1;touching=0;
}
static void event(Event e){
 if(e.type==7){
  if(e.value==1)focussed=changed=1;
  if(e.value==2){focussed=0;touching=0;pauseGame();}
  if(e.value==3)stop=1;
  return;
 }
 if(focussed&&e.type>=1&&e.type<=3){
  if(e.type==1&&(e.y<SAFE||e.x<0||e.x>=SW||e.y>=SH))return;
  if(landscape)contact(e.type,(e.y-SAFE)*.5f,(SW-1-e.x)*.5f);
  else contact(e.type,e.x*.5f,(e.y-SAFE)*.5f);
  if(e.type==1)changed=1;
 }
}
static void present(U *dst,int pitch){
 const U*src=pixels();
 if(!landscape){
  for(int y=0;y<LW;y++){
   U *top=dst+(SAFE+y*2)*pitch;
   for(int x=0;x<LH;x++)top[x*2]=top[x*2+1]=src[y*LH+x];
   memcpy(top+pitch,top,SW*sizeof(U));
  }
  return;
 }
 // Rotate in small cache-friendly strips. Never touch the trusted top area.
 for(int i=0;i<LW;i+=16)for(int y=0;y<LH;y++){
  U *p=dst+(SAFE+i*2)*pitch+SW-2-y*2;
  for(int j=i;j<i+16&&j<LW;j++,p+=pitch*2){
   U c=src[y*LW+j];
   p[0]=p[1]=p[pitch]=p[pitch+1]=c;
  }
 }
}
#ifndef TEST_PHONE
static uint64_t micros(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec*1000000ull+t.tv_nsec/1000;}
#define FILE_PATH "/data/sunfall1"
int main(void){
 int screen=open("/dev/violet/screen",O_RDWR),events=open("/dev/violet/events",O_RDONLY);
 U info[6]={0};
 if(screen<0||events<0||ioctl(screen,0x5601,info)||info[0]!=SW||info[1]!=SH||info[2]<SW*4||info[3]!=1||info[5]<info[2]*SH)return 2;
 U*base=mmap(0,info[5],PROT_READ|PROT_WRITE,MAP_SHARED,screen,0);
 if(base==MAP_FAILED)return 3;
 int speaker=open("/dev/violet/audio",O_WRONLY|O_NONBLOCK);
 U spec[]={48000,1,1,0};
 if(speaker>=0&&ioctl(speaker,0x5610,spec)<0){close(speaker);speaker=-1;}
 int data=open(FILE_PATH,O_RDONLY);uint8_t prefs[6]={0};
 if(data>=0){if(read(data,prefs,6)<2||prefs[0]>LAST)prefs[0]=0;close(data);}
 orientPhone((prefs[1]>>1)&1);boot(prefs[0],prefs[1]&1);
 if(prefs[0])restore(prefs[2],prefs[3],prefs[4]+256*prefs[5]);
 uint64_t last=micros(),nextFrame=0;double remain=0;
 while(!stop){
  int wait=(!focussed||(mode==PAUSE&&!changed))?-1:0;
  for(int i=0;i<40;i++){
   struct pollfd p={events,POLLIN,0};
   if(poll(&p,1,i?0:wait)<=0)break;
   Event e;if(!(p.revents&POLLIN)||read(events,&e,sizeof e)!=sizeof e)return 4;
   event(e);
  }
  if(!focussed||stop){last=micros();continue;}
  uint64_t now=micros();float dt=wait<0?0:min(.10f,(now-last)*.000001f);last=now;
  advance(dt);
  if(speaker>=0){
   remain+=48000*dt;int n=(int)remain;remain-=n;
   if(n>0)write(speaker,audio(n,48000),n*2);
  }
  if(now>=nextFrame||changed){
  if(!nextFrame||now>nextFrame+67000||changed)nextFrame=now;
  nextFrame+=50000;
  present(base,info[2]/4);changed=0;
  U region[6]={0,SAFE,SW,SH-SAFE,0,0};
  if(write(screen,region,sizeof region)!=sizeof region)return 5;
  }
  int checkpoint=mode==WIN?0:level;
  int options=mute|(landscape<<1);
  if(checkpoint!=prefs[0]||options!=prefs[1]){
   prefs[0]=checkpoint;prefs[1]=options;prefs[2]=prevDown;prefs[3]=prevAlarms;
   prefs[4]=(int)lastTime&255;prefs[5]=(int)lastTime>>8;
   int fd=open(FILE_PATH,O_WRONLY|O_CREAT|O_TRUNC,0600);
   if(fd>=0){write(fd,prefs,6);close(fd);}
  }
  uint64_t spent=micros()-now;
  if(spent<15500){struct timespec t={0,(long)(15900-spent)*1000};nanosleep(&t,0);}
 }
 return 0;
}
#endif

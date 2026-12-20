// Native VioletOS adapter. Rotate in strips, leaving the system band alone.
#include <stdint.h>
#include <poll.h>
#include <fcntl.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <unistd.h>
#include <time.h>
#define PHONE 1
#include "engine.c"
enum { SW=720,SH=1600,TOP=72,LW=509,LH=240 };
typedef struct {uint64_t micros;uint16_t kind,code;int x,y,value;} InputEvent;
static int focus=1,quit,dirty=1;
static void process(InputEvent e){
 if(e.kind==7){
  if(e.value==1)focus=dirty=1;
  if(e.value==2){focus=0;pauseGame();}
  if(e.value==3)quit=1;
 }else if(focus&&e.kind>=1&&e.kind<=3){
  if(e.kind==1&&e.y<TOP)return;
  contact(e.kind,(e.y-TOP)/3.f,(SW-1-e.x)/3.f);dirty=1;
 }
}
static void display(U *mem,int pitch){
 U *img=pixels();
 for(int i=0;i<LW;i+=16)for(int y=0;y<LH;y++){
  U *p=mem+(TOP+3*i)*pitch+SW-3-y*3;
  for(int j=i;j<i+16&&j<LW;j++,p+=3*pitch){
   U k=img[y*LW+j];
   p[0]=p[1]=p[2]=k;
   p[pitch]=p[pitch+1]=p[pitch+2]=k;
   p[pitch*2]=p[pitch*2+1]=p[pitch*2+2]=k;
  }
 }
}
#ifndef TEST_PHONE
static uint64_t clockUs(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec*1000000ull+t.tv_nsec/1000;}
static const char *savefile="/data/sandwakeink1";
int main(void){
 int screen=open("/dev/violet/screen",O_RDWR),events=open("/dev/violet/events",O_RDONLY);
 U spec[6]={0};
 if(screen<0||events<0||ioctl(screen,0x5601,spec)||spec[0]!=SW||spec[1]!=SH||spec[2]<4*SW||spec[3]!=1||spec[5]<spec[2]*SH)return 1;
 U *fb=mmap(0,spec[5],PROT_READ|PROT_WRITE,MAP_SHARED,screen,0);
 if(fb==MAP_FAILED)return 2;
 int audioFD=open("/dev/violet/audio",O_WRONLY|O_NONBLOCK);
 U format[4]={48000,1,1,0};
 if(audioFD>=0&&ioctl(audioFD,0x5610,format)<0){close(audioFD);audioFD=-1;}
 int handle=open(savefile,O_RDONLY);
 B prefs[4]={0};
 if(handle>=0){if(read(handle,prefs,4)!=4||prefs[0]>=LAST||prefs[3]>3)memset(prefs,0,4);close(handle);}
 size(LW,LH);touchMode(1);boot((prefs[2]+prefs[3]*256)%997,prefs[0],prefs[1]&1);
 uint64_t last=clockUs(),next=0;double carry=0;
 while(!quit){
  int block=!focus||(mode==PAUSE&&!dirty&&typeAge>=1.3f);
  for(int i=0;i<48;i++){
   struct pollfd p={events,POLLIN,0};
   if(poll(&p,1,i==0&&block?-1:0)<=0)break;
   InputEvent e;if(!(p.revents&POLLIN)||read(events,&e,sizeof e)!=sizeof e)return 3;
   process(e);
  }
  uint64_t now=clockUs();
  if(!focus||quit){last=now;continue;}
  float dt=block?0:minf(.115f,(now-last)*.000001f);last=now;
  advance(dt);
  if(audioFD>=0&&mode!=TITLE){
   carry+=dt*48000;int samples=(int)carry;carry-=samples;
   if(samples>0)write(audioFD,audio(samples,48000),samples*2);
  }
  if(mode==WALK||dirty||now>=next){
   next=now+31500;
   display(fb,spec[2]/4);
   U regionInfo[6]={0,TOP,SW,LW*3,0,0};
   if(write(screen,regionInfo,sizeof regionInfo)!=sizeof regionInfo)return 4;
   dirty=0;
  }
  B data[4]={status(1),muted,routeSeed&255,routeSeed>>8};
  if(memcmp(data,prefs,4)){
   int fd=open(savefile,O_WRONLY|O_CREAT|O_TRUNC,0600);
   if(fd>=0){if(write(fd,data,4)==4)memcpy(prefs,data,4);close(fd);}
  }
  uint64_t spent=clockUs()-now;
  if(spent<16667){struct timespec t={0,(long)(16667-spent)*1000};nanosleep(&t,0);}
 }
 return 0;
}
#endif

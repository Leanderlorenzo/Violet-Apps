#include "letters.h"
#define PAPER 0xfff5dc
#define DIM 0xc5b9a7
#define RED 0xff6139
#define GOLD 0xffcf62
#define INK 0x070609
static int small(void){return H<476||W<660;}
static int grid(void){return H>=476&&W>=560?2:1;}
#ifdef PHONE
static int landscape;
static void orientPhone(int wide);
#define MENU_COUNT 5
#else
#define MENU_COUNT 4
#endif
static void stamp(int x,int y,int w,int h,U c){
 int right=min(x+w,W),bottom=min(y+h,H);
 for(int j=max(0,y);j<bottom;j++)for(int i=max(0,x);i<right;i++)frame[j*W+i]=c;
}
static int advanceCell(int a){
 return a==' '?5:a=='.'||a==':'?4:a=='I'||a=='!'?6:a=='T'||a=='Y'?7:8;
}
static int width(int s,const char*t){
 int w=0;for(;*t;t++)w+=advanceCell(*t);return (w-1)*s;
}
static int fit(int s,int maxWidth,const char*t){
 while(s>1&&width(s,t)>maxWidth)s--;
 return s;
}
static void printAt(int x,int y,int s,const char*t,U c){
 for(;*t;t++){
  int a=*t;
  for(int j=0;j<7;j++){
   int mask=cells[a][j];
   for(int i=0;i<7;i++)if(mask&(64>>i))
    stamp(x+(i-(a=='I'||a=='!'||a=='.'||a==':'))*s,y+j*s,s,s,c);
  }
  x+=advanceCell(a)*s;
 }
}
static void label(int x,int y,int s,const char*t,U c,int centre){
 if(centre)x-=width(s,t)/2;
 int q=grid();x-=x%q;y-=7*s/2;y-=y%q;
 int d=max(1,(s+1)/2);
 printAt(x+d,y+d*2,s,t,INK);
 printAt(x,y,s,t,c);
}
#include "tally.h"
// Only the outbound lift is marked. A small pixel arrow stays at the
// boundary while the landing is outside the current field of view.
static void beacon(void){
 if(mark)return;
 V p=P(exitPt.x,2.26f);
 int x=px(p),y=py(p,2.87f),s=grid();
 int pad=34*s+11;
 int u=clamp(x,pad,W-pad);
 // A marker projected onto the top edge must clear both the count and pause.
 int line=small()?18:28;
 int top=line+((__builtin_abs(u-W/2)<121*s||u>W-55*s-28)?19*s:0);
 int v=clamp(y,top,H-16*s);
 const char*a=x<pad?"<":x>W-pad?">":y<top?"^":y>H-16*s?"_":0;
 U ink=liftReady()?GOLD:DIM;
 if(a)label(u+(a[0]=='>'?1:-1)*(width(s,"LIFT")/2+8*s),v,s,a,ink,1);
 label(u,v,s,"LIFT",ink,1);
}
static int rowSpacing(void){return (H>W&&H>498)?54:small()?42:52;}
static int menuY(int i){
 return H/2-(small()?36:45)+(i*rowSpacing())-(MENU_COUNT==5?rowSpacing()/2:0);
}
static int buttonSpan(void){return min(W-16,286);}
static void button(int y,const char*t,int main){
 int s=fit(2,buttonSpan()-14,t);
 label(W/2,y,s,t,main?PAPER:DIM,1);
 if(main)label(W/2-width(s,t)/2-11*s,y,s,">",GOLD,1);
}
static void lineOfType(int y,int s,const char*t,U c){
 label(W/2,y,fit(s,W-24,t),t,c,1);
}
static void hud(void){
 int compact=small();
 if(mode==RUN){
  label(W-(compact?26:34),compact?18:28,grid()+1,"=",PAPER,1);
  tally();
  beacon();
 }else if(mode==PAUSE){
  lineOfType(menuY(0)-(compact?58:78),compact?3:5,"NIGHT SHIFT",PAPER);
  button(menuY(0),"RESUME",1);button(menuY(1),"RESTART FLOOR",0);
  button(menuY(2),mute?"SOUND OFF":"SOUND ON",0);
  button(menuY(3),"RESTART CONTRACT",0);
#ifdef PHONE
  button(menuY(4),landscape?"USE PORTRAIT":"USE LANDSCAPE",0);
#endif
 }else if((mode==WIN||mode==DOWN)&&timer>.69f){
  int won=mode==WIN;
  if(won)tally();
  lineOfType(H/2-28,compact?3:5,won?"CONTRACT COMPLETE":"AGENT DOWN",PAPER);
  button(H/2+32,won?"PLAY AGAIN":"RETRY FLOOR",1);
 }
}
static void input(int kind,float x,float y){
 if(kind==3){touching=0;return;}
 if(kind==2){dragx=x;dragy=y;return;}
 if(kind!=1)return;
 touching=0;
 if(mode==RUN){
  if(x>W-(small()?60:71)&&y<(small()?55:67)){mode=PAUSE;silence();return;}
  dragstart=P(x,y);dragx=x;dragy=y;touching=1;steering=0;holdAge=dragTime=0;order(x,y,0);
 }else if(mode==PAUSE&&absf(x-W/2)<max(127,buttonSpan()/2)){
  for(int i=0;i<MENU_COUNT;i++)if(absf(y-menuY(i))<rowSpacing()*.5f){
   if(i==0)mode=RUN;
   if(i==1)reset(level,0);
   if(i==2){mute=!mute;silence();if(!mute)sound(DING,.5f);}
   if(i==3)newGame();
#ifdef PHONE
   if(i==4)orientPhone(!landscape);
#endif
   break;
  }
 }else if((mode==DOWN||mode==WIN)&&timer>.7f&&absf(y-H/2-32)<40&&absf(x-W/2)<max(140,buttonSpan()/2)){
  if(mode==WIN)newGame();else reset(level,0);
 }
}

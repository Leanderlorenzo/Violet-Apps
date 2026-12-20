#include <stdio.h>
#include <assert.h>
#include "engine.c"
static U checkInk(int height,const char *text,int style,float when){
  for(int n=0;n<W*H;n++)pix[n]=0xeee4d2;
  lettering(8,8,text,height,3,BLACK,style,when);
  U checksum=0;
  for(int n=0;n<W*H;n++)checksum=checksum*71+pix[n];
  return checksum;
}
int main(){
 size(448,252);boot(0,0,0);
 const int heights[]={7,8,12,14,16,18,20,22,24};
 for(int i=0;i<N(heights);i++){
  const Glyph *bank=cut(heights[i]);
  for(int c=0;c<40;c++){
   Glyph g=bank[c];int visible=0;
   for(int y=0;y<heights[i];y++){
    Stroke r=inkRows[g.at+y];assert(!(r.core&~r.full));visible+=__builtin_popcount(r.core);
   }
   assert(visible);
  }
 }
 U a=checkInk(12,"SANDWAKE",TEXT_INK,.08f);
 U b=checkInk(12,"SANDWAKE",TEXT_INK,.68f);
 U c=checkInk(12,"SANDWAKE",TEXT_INK,2.f);
 assert(a!=b&&b!=c&&a!=c);
 assert(c==checkInk(12,"SANDWAKE",TEXT_INK,7.51f));
 assert(widthOf("SANDWAKE",titleHeight(240),3)<=125);
 assert(widthOf("SANDWAKE",titleHeight(448),3)<=162);
 assert(widthOf("BEGIN CROSSING",7,2)<=100);
 assert(widthOf("SPACE",8,1)<=58&&widthOf("TAP NOW",8,1)<=58);
 assert(widthOf("WAIT",8,1)<=42);

 assert(measure("SANDSTORM / HOLD C TO SNEAK",1)<220);
 assert(measure("THUMPER / 7-20M / TAP ON FLASH",1)<=224);
 assert(measure("SPACE ON FLASH / A OR D TO STEER",1)<=224);
 assert(measure("THE WORM STEERS ITSELF",1)<=224);
 assert(measure("SPACE TO PLANT / MOVE 7-20M",1)<=224);
 for(int i=0;i<5;i++){
  int w[]={240,320,392,509,640},h[]={533,400,212,240,212};
  size(w[i],h[i]);insets(i==3?24:0,i==0?33:0,i==3?24:0,i==0?17:0,1);
  for(int kind=0;kind<=1;kind++){
   touchMode(kind);
   for(int m=TITLE;m<=WIN;m++){
    mode=m;chapter=deadTime=2.1f;
    tickLetters(.03f);ui();tickLetters(.1f);ui();
    if(m==WALK){
     timingCue();actionIcon();
     beast.state=RIDE;autoRide=kind;
     for(int i=-1;i<2;i++){ix=i;hasInput=i!=0;gripLeft=i<0?.3f:1;ui();}
     beast.state=REST;
    }
   }
  }
 }
 mode=WALK;pauseGame();
 int now=solarTick;advance(.016f);assert(status(28));for(int i=0;i<18;i++)advance(.09f);
 assert(!status(28)&&solarTick==now);
 puts("Type masks, animated strokes, prompt fit, pause settling, all screens and timing keys passed.");
}

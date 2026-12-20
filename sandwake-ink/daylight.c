#include <stdio.h>
#include <assert.h>
#include "engine.c"
static void ticks(int n){while(n-->0)advance(1.f/90);}
static void look(U sky,U ink,float dark){
 light();
 assert(skyA==sky&&sand[90]==ink&&amberLight==dark);
}
static void palette(int t,U sky,U mist,U shelf,U lamp){
 setSun(t*90);light();pigments();
 assert(skyB==sky&&fog==mist&&rock[26]==shelf&&sun==lamp);
}
int main(void){
 boot(0,0,0);
 // Guard the three reference palettes separately from cycle timing.
 palette(32,0x7b2208,0x80280e,0x220907,0xbd571f);
 palette(65,0xca600b,0xa1430d,0x230c09,0xe4973b);
 palette(0,0xeee8df,0xe6dccc,0x322b23,0xf0e0c5);
 ticks(1200);
 assert(solarTick==0);look(0xe3ddd6,0xc2ad8c,0);
 key(1);ticks(9*90);look(0xe3ddd6,0xc2ad8c,0);
 ticks(9*90);light();assert(absf(paleDay-.5f)<.001f);
 ticks(12*90);look(0x591100,0x7d2009,0);
 pauseGame();ticks(531);assert(solarTick==30*90);
 key(2);ticks(23*90);assert(absf(amberLight-.5f)<.001f);
 ticks(12*90);look(0x923c0e,0x812f07,1);
 hero.p=land(target.x,target.z);ticks(1);
 assert(region==1&&solarTick==65*90+1);
 key(2);key(4);assert(solarTick==65*90+1);look(0x923c0e,0x812f07,1);
 ticks(25*90-1);assert(solarTick==0);look(0xe3ddd6,0xc2ad8c,0);
 ticks(DAY_TICKS*2+3600);assert(solarTick==3600);
 key(2);key(5);assert(solarTick==0);look(0xe3ddd6,0xc2ad8c,0);
 boot(0,3,0);key(1);assert(region==3&&solarTick==0);
 puts("Daylight sequence, 90-second wrap, midpoints, pause, checkpoint, retry, continue and new journey passed.");
}

#include <stdio.h>
#include "engine.c"
int main(){
 size(432,960);boot(1,0);studioLabels();
 for(int frame=0;frame<212;frame++){
  if(frame==63){contact(1,213,780);contact(3,213,780);}
  if(frame==142)pauseGame();
  if(frame==178){key(128,1);key(128,0);contact(1,200,744);contact(2,220,827);}
  if(frame==197)contact(3,220,827);
  advance(1.f/20);
  fwrite(page,4,W*H,stdout);
 }
}

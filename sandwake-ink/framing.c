#include <stdio.h>
#include <assert.h>
#include "engine.c"

// Compare the visible terrain and dust with an undisturbed surface
// rendered under the same lens. A screen drawing cannot pass this test.
static void strikeFrame(int visible){
 static float surface[PIXEL_CAP];
 static B material[PIXEL_CAP];
 static U frame[PIXEL_CAP];
 pixels();
 assert(breakingSand()==visible);
 memcpy(surface,dep,W*H*sizeof(float));
 memcpy(material,kind,W*H);
 memcpy(frame,pix,W*H*sizeof(U));
 for(int i=0;i<W*H;i++)dep[i]=999;
 float span=warningSpan;warningSpan=0;
 ground();warningSpan=span;
 int shifted=0,columns=0;
 // Use the reference depth to distinguish genuine uplift from
 // shading changes. Exclude the sky and the player's body.
 for(int x=0;x<W;x++){
  int changed=0;
  for(int k=x;k<W*H;k+=W){
   if(material[k]!=DUNE&&material[k]!=LEE)continue;
   if(absf(surface[k]-dep[k])>.096f&&dep[k]<160&&surface[k]<160){
    float d=surface[k];
    float dx=(x+.5f-mid)*d/F;
    float px=cam.x+sa*d+ca*dx,pz=cam.z+ca*d-sa*dx;
    if(len(px-impact.x,pz-impact.z)<hitRadius+1.1f&&
       absf(contactHeight(px,pz)-field(px,pz)-broadSwell(px,pz))>.08f){
     shifted++;changed=1;
    }
   }
  }
  columns+=changed;
 }
 if(!visible){assert(!shifted);return;}
 assert(columns>W/9&&shifted>W/2);
 // Count actual shaded facets after atmospheric scattering.
 int lo=255,hi=0;
 for(int k=0;k<W*H;k++)if(material[k]==DUNE||material[k]==LEE){
  float d=surface[k],dx=(k%W+.5f-mid)*d/F;
  float px=cam.x+sa*d+ca*dx,pz=cam.z+ca*d-sa*dx;
  if(len(px-impact.x,pz-impact.z)>hitRadius)continue;
  int red=BL(frame[k]);
  lo=minf(lo,red);hi=maxf(hi,red);
 }
 assert(hi-lo>24);
}

int main(void){
 const int sizes[][2]={{960,540},{509,240},{480,1066}};
 const int phases[]={0,32,65};
 for(int i=0;i<N(sizes);i++){
  size(sizes[i][0],sizes[i][1]);boot(0,0,0);start(0);
  move(0,1,1);
  for(int j=0;j<32;j++){
   advance(.05f);
   if(j<8)continue;
   pixels();
   assert(hor>H*.26f&&hor<H*.52f);
   S q=project(add(hero.p,v(0,1,0)));
   assert(q.z>0&&q.y>0&&q.y<H&&q.x>0&&q.x<W);
  }
  move(0,0,0);hero.p=land(0,18);camY=hero.p.y;time=bootTime+4;
  impact=land(1,24);lockSpan=1.85f;hitRadius=5;swoop=.84f;
  beast=(Worm){.p=land(8,25),.state=LOCK,.alpha=1};
  for(int p=0;p<N(phases);p++){
   setSun(90*phases[p]);
   storm=.92f;warningSpan=.99f;
   beast.age=.6f;strikeFrame(0);
   beast.age=1.38f;strikeFrame(1);
   storm=0;warningSpan=lockSpan;strikeFrame(1);
  }
 }
 puts("Sprint framing and strike visibility passed at three sizes in all three light phases, clear and storm.");
}

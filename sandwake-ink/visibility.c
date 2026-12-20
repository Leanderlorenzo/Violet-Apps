#include <stdio.h>
#include "engine.c"

// A complete cross section, including its longest spikes, must finish
// under the local sand. Check around the perimeter on uneven slopes.
static int openEnd(float r){
 V p=body[JOINTS-1];
 for(int j=0;j<24;j++){
  float a=j*TAU/24;
  if(!(p.y+r<field(p.x+r*cs(a),p.z+r*sine(a))))return 1;
 }
 return 0;
}

// Test the camera above the breaking wave and through the fall at
// twelve approach bearings on three different dune slopes.
static int checkFall(void){
 boot(0,0,0);
 size(448,226);
 int bad=0, count=0;
 for(int site=0;site<3;site++)for(int j=0;j<12;j++){
  start(site);hero.p=land(0,site==0?16:site==1?114:199);
  camY=hero.p.y;time=bootTime+2;
  float a=TAU*j/12;hitRadius=4.9f;
  impact=add(hero.p,v(5.72f*sine(a),0,-5.72f*cs(a)));
  launch=impact;beast=(Worm){.p=impact,.state=LOCK,.tgt=impact};lockSpan=warningSpan=1.7f;
  for(int f=0;f<28;f++){
   advance(.1f);
   if(f<18)continue;
   pixels();
   if(openEnd(4.2f)){fprintf(stderr,"Tail exposed during breach\n");return 1;}
   S q=project(add(hero.p,v(0,footLift+.24f,0)));
   int n=0;
   for(int i=-4;i<=4;i++)for(int y=-4;y<=4;y++){
    int k=(int)q.x+i+((int)q.y+y)*W;
    if(k<0||k>=W*H||dep[k]<q.z-1)n++;
   }
   count++;
   if(n>62){fprintf(stderr,"%d/%d at %.2f ang %.3f f %.2f y %.1f dep %.1f vs %.1f\n",site,j,beast.age,orbit,footLift,q.y,q.z>0&&q.y>0&&q.y<H?dep[(int)q.x+(int)q.y*W]:0,q.z);bad++;}
  }
 }
 printf("Fall visibility: %d obscured frames in %d samples\n",bad,count);return bad;
}

int main(){
 size(544,256);boot(0,0,0);int bad=0;
 pixels();
 if(openEnd(5)){fprintf(stderr,"Tail exposed on title\n");return 1;}
 for(int j=0;j<LAST;j++){
  start(j);camY=hero.p.y;move(0,1,.68f);
  for(int i=0;i<24;i++){
   advance(.10f);pixels();
   int hits=0;
   for(int k=3;k<17;k++){
    S q=project(add(hero.p,v(0,k*.10f,0)));
    if(q.y>=0&&q.y<H&&dep[(int)q.x+(int)q.y*W]<q.z-1.1f)hits++;
   }
   if(hits>=5){fprintf(stderr,"obscured checkpoint %d frame %d height %d\n",j,i,hits);bad++;}

  }
 }
 fprintf(stderr,"Exit visibility: %d failures\n",bad);
 return bad!=0||checkFall()!=0;
}

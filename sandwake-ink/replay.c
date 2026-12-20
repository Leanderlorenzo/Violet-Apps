#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include "engine.c"
int main(int argc,char**argv){
 int show=argc>1?atoi(argv[1]):0;
 int fps=argc>2?atoi(argv[2]):24;
 int approach=argc>3?atoi(argv[3]):0;
 int world=argc>4?atoi(argv[4]):0;
 int phone=approach==3; if(phone)approach=0;
 boot(world,0,0);touchMode(phone);
 FILE*out=0,*snd=0;if(show){out=stdout;snd=fopen("snd.raw","wb");}
 int won=0,dead=0,old=-1,stage=-1,tries=0;
 for(int i=0;i<(approach==2?720:240)*fps;i++){
  if(i==fps*2)button();
  if(mode==DEAD&&deadTime>2.74f){
   button();if(++tries>4)break;
  }
  if(region!=stage){fprintf(stderr,"%.1f  region %d  x=%.1f z=%.1f   sun=%.2f\n",i/(float)fps,region,hero.p.x,hero.p.z,skyTime);stage=region;}
  if(mode==WALK){
   float x=target.x-hero.p.x,z=target.z-hero.p.z;
   float power=approach==1?1:.66f;
   if(approach==0||approach==2){
    // Walk around the small outcrop to the left of the third pass.
    if(region==2&&hero.p.z>192&&hero.p.z<224){
     x=mix(reefs[region].x,target.x,.43f)+4-hero.p.x;z=226-hero.p.z;
    }
    if(!knocked&&!safe&&beast.state==REST&&charge<=0&&distance>46&&(region==0||region>=3)&&!plantTime)button();
    // Run off the lure and stop within line reach. A fresh action is
    // needed on the flash. This pilot reacts about 150 ms into it.
    if(approach==0&&preparing()&&beast.state!=BREACH){
     if(lineDistance()>=11.4f)power=0;
     else if(lineDistance()<7.5f)power=1;
    }
    if(canRide()&&beast.age>catchBeat+.145f&&approach==0)button();
    if(region==1&&hero.noise>.74f&&charge<=0&&beast.state==REST&&!safe&&!knocked&&!plantTime)button();
    // Allow 200 ms of reaction time after the first visible sand break. In a
    // squall, take the shortest way out. Else run across its path.
    if(locationKnown()&&beast.age>=lockSpan-warningSpan+.2f&&dist(hero.p,impact)<hitRadius+2.7f){
      x=hero.p.x-impact.x;z=hero.p.z-impact.z;
      if(!thumped&&warningSpan==lockSpan){x=impact.x>hero.p.x?-1:1;z=.15f;}power=1;
    }
    if(beast.state==RIDE){
     // Digital left and right corrections with a dead zone. No input
     // of any kind after a phone catch.
     float wish=x/len(x,maxf(z,7));
     float error=wish-rideYaw-turnVelocity*.34f;
     x=phone?0:error<-.082f?-1:error>.082f?1:0;
     z=0;power=absf(x);
    }
   }
   move(x,z,power);
  }
  advance(1.f/fps);
  static int down,shocks,plant,front,window,marker;
  if(canRide()!=window||locationKnown()!=marker){
   fprintf(stderr,"%.2f   flash %d wake %d storm %.2f ride %d auto %d grip %.2f\n",i/(float)fps,canRide(),locationKnown(),storm,rideCount,autoRide,gripLeft);
   window=canRide();marker=locationKnown();
  }
  if(knocked!=down||shockCount!=shocks||(plantTime>0)!=plant||front!=(storm>.52f)){
   fprintf(stderr,"%.2f   down %d   wave %.2f   setting %d   storm %.2f\n",i/(float)fps,knocked,stagger,plantTime>0,storm);
   down=knocked;shocks=shockCount;plant=plantTime>0;front=storm>.52f;
  }
  if(old!=beast.state||dead!=(mode==DEAD)){
   fprintf(stderr,"%.2fs   %d   %.1f,%.1f  y=%.1f   %s  dist%.1f, impact%.1f\n",i/(float)fps,beast.state,hero.p.x,hero.p.z,hero.p.y,mode==DEAD?"DEAD":safe?"STONE":"SAND",distance,dist(hero.p,impact));old=beast.state;dead=mode==DEAD;
  }
  if(show){
   if(show==1||i%10==0){U*f=pixels();fwrite(f,4,W*H,out);}fwrite(audio(48000/fps,48000),2,48000/fps,snd);
  }
  if(mode==WIN&&chapter>2.4f){won=1;break;}
 }
 fprintf(stderr,"WON %d ATTEMPTS %d RIDES %d THROWS %d STEPS %d\n",won,tries,rideCount,throws,steps);
 return !won;
}

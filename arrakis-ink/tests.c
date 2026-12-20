#include <assert.h>
#include <stdio.h>
#include <math.h>
#include "engine.c"
static void moveFor(int frames){loop(i,frames){simulate(step);steerCam(step);dustStep(step,0);}}
static void isolate(void){loop(i,CAP)folk[i].active=0;loop(i,COUNT(worms))placeRival(i,v(780,0,780),0,16);}
// No colour from a previous frame is allowed to survive. This covers the
// strip below the old horizon as well as fast pitch and camera changes.
static int cycles;
static void checkScene(void){
 loop(k,W*H)page[k]=0x12345678u;
 compose(mode==COVER);illustrate(mode==COVER);hud();
 loop(i,W*H){
  assert((page[i]>>24)==255);
  assert(isfinite(depth[i])&&depth[i]>=0);
 }
 cycles++;
}
static void hit(int id){
 Region a=menuArea(id);assert(a.w&&tapZone(a.x,a.y)==id);
 contact(1,a.x,a.y);contact(3,a.x,a.y);
}
int main(void){
 size(764,360);boot(1,0);advance(.017f);assert(mode==COVER);checkScene();
 contact(1,360,179);contact(3,360,179);assert(mode==PLAY);
 int close=0;V initial=v(0,0,0);int foot=-1;
 loop(i,CAP)if(folk[i].active&&len(sub(folk[i].p,head))<160){
  close++;if(folk[i].id==1){foot=i;initial=folk[i].p;}
 }
 assert(close==9&&foot>=0&&folk[foot].type==HARKONNEN&&mass==20);
 moveFor(192);
 Animal b=folk[foot];assert(b.fear>.12f&&len(sub(initial,b.p))>1);
 moveFor(30);assert(folk[foot].speed>3&&dot(dir(folk[foot].a),sub(folk[foot].p,head))>0);
 moveFor(487);printf("Opening %.1fm after %d catches.\n",mass,total());assert(eaten[HARKONNEN]==2&&eaten[ROVER]==1&&mass>25&&mass<26);
 assert(scene.type==EAT_RIG&&scene.rig.type==ROVER&&scene.small==factor(ROVER));
 moveFor(154);checkScene();assert(scene.phase>.4f);
 // Compare the actual last feeding frame to the first chase frame.
 while(scene.type&&scene.t+step<scene.span)moveFor(1);
 checkScene();V previousEye=cam;float oldYaw=camYaw,oldLens=F,oldHorizon=HZ;
 moveFor(1);assert(!scene.type&&afterglow>0&&returning>0);
 checkScene();assert(len(sub(cam,previousEye))<.35f&&absf(angle(camYaw-oldYaw))<.024f);
 assert(absf(F-oldLens)<.018f*F&&absf(HZ-oldHorizon)<.032f*H);
 assert(headHeight< -1.5f&&trail(2).raise< -1.5f);
 float cruise0=speed;contact(1,380,144);contact(2,433,224);moveFor(125);assert(charge>.98f&&heading>.6f&&dive>.91f&&speed>2.2f*cruise0);checkScene();
 contact(3,433,224);moveFor(49);assert(leap>.89f&&dive<.1f&&fronts[1].spread>2);checkScene();
 float yaw=heading;contact(1,744,22);assert(mode==PAUSE);
 advance(.09f);assert(yaw==heading);
 hit(INSTRUCTIONS);assert(panel==GUIDE);hit(RETURN_MENU);
 hit(OPTIONS);hit(AUDIO_SETTING);assert(mute==1);
 hit(MOTION_SETTING);assert(reduced==1);hit(RETURN_MENU);
 hit(START_OVER);assert(mode==CONFIRM);hit(KEEP_HUNT);
 hit(PRIMARY);assert(mode==PLAY&&eye==0);key(64,1);assert(eye==1);
 loop(i,9){
  key(2048,1);checkScene();assert(phaseOfDay==(i+1)%6);
 }

 advance(.02f);float clock=solarTime,m=mass;V p=head;assert(bytes()<=4096);unsigned id=taken[0];int n=total();
 boot(1,0);restore();assert(saveSize>0);key(16,1);assert(mass==m&&len(sub(head,p))<.002f&&eye==1&&mute==1&&total()==n);
 assert(solarTime==clock);gameSave.time=gameSave.sky=0;boot(1,0);restore();key(16,1);assert(solarTime==0&&mass==m);
 loop(i,CAP)assert(!folk[i].active||folk[i].id!=id);
 key(512,1);assert(mode==CONFIRM);key(128,1);assert(mode==PAUSE);
 key(512,1);key(16,1);assert(mass==20&&mode==PLAY&&world!=313);key(32,1);
 // The smallest truck can be eaten even in a legacy 18 m save.
 resetGame();isolate();mass=shownSize=18;moveFor(24);
 for(int n=1;n<=4;n++){
  V p=along(head,dir(heading),1);
  addBeast(ROVER,p.x,p.z,0,900+n);moveFor(1);
  assert(eaten[ROVER]==n&&mass>21&&missing(900+n));
  if(n<=2){
   assert(scene.type==EAT_RIG&&scene.rig.type==ROVER&&scene.small==factor(ROVER));
   moveFor(201);checkScene();assert(scene.phase>.5f);
   moveFor(191);assert(!scene.type&&afterglow>0);
  }else{
   assert(!scene.type&&catch[(gulp+COUNT(catch)-1)%COUNT(catch)].actor.type==ROVER);
  }
  remember();boot(1,0);restore();begin(0);isolate();
  assert(eaten[ROVER]==n&&!scene.type&&!filmRig(FREMEN));
  assert(filmRig(HARVESTER)&&filmRig(CARRIER));
 }
 begin(1);assert(!eaten[ROVER]&&filmRig(ROVER));
 // A glancing pass should unsettle the patrol, including on a deep dive.
 for(int deep=0;deep<=1;deep++){
  resetGame();isolate();addBeast(SARDAUKAR,5,5,0,901);
  if(deep){keys=16;diving=1;dive=1;}
  moveFor(15);assert(brace(&folk[0])>.8f&&folk[0].fear>.25f);
  int sound=0;loop(i,COUNT(footfall))if(footfall[i].k==6&&footfall[i].amp>0)sound++;
  assert(sound==1&&folk[0].active);
  moveFor(94);assert(folk[0].active&&brace(&folk[0])==0);
 }
 for(int k=4;k<=5;k++){
  resetGame();isolate();mass=shownSize=limit[k]-.1f;
  addBeast(k,0,1,0,0);moveFor(1);assert(!eaten[k]&&warning>0);
  mass=limit[k];moveFor(1);assert(eaten[k]==1&&mass>limit[k]&&level==k-2&&banner>3);
  moveFor(24);checkScene();
  if(k>=HARVESTER){
   assert(scene.type==EAT_RIG&&scene.rig.type==k);
   loop(i,6){moveFor(52);checkScene();}
   assert(scene.phase>.8f);moveFor(65);assert(!scene.type&&afterglow>0);checkScene();
  }else assert(!scene.type);
 }
 resetGame();isolate();elapsed=9;
 placeRival(0,land(0,1),PI,12);worms[0].grace=0;moveFor(2);
 assert(eaten[RIVAL]==1&&mass>19&&dying==0&&scene.type==EAT_WORM);
 loop(i,6){moveFor(39);checkScene();}
 moveFor(17);assert(!scene.type&&mode==PLAY&&total()==1);
 resetGame();isolate();elapsed=11;
 placeRival(0,land(0,37),PI,58);worms[0].grace=0;keys=16;moveFor(151);
 assert(dive>.91f&&dying==0&&worms[0].grace>0);
 resetGame();isolate();elapsed=11;
 placeRival(0,land(0,37),PI,58);worms[0].grace=0;moveFor(6);
 assert(threat==0);moveFor(143);assert(dying>0&&scene.type==EATEN);checkScene();moveFor(169);checkScene();
 moveFor(300);remember();assert(mode==LOST&&gameSave.magic==0);checkScene();
 contact(1,400,273);assert(mode==PLAY&&mass==20&&dying==0);
 for(int scale=0;scale<6;scale++){
  int w[]={320,476,764,958,1400,1920},h[]={670,530,360,590,731,1080};
  size(w[scale],h[scale]);boot(scale<2,0);advance(.01f);checkScene();begin(1);
  loop(i,18){
   if(!(i%4))mass+=27;
   key(2048,1);view(i%3);keys=(i%5?2:1)|(i%3==0?16:4);moveFor(117);
   advance(.02f);assert(isfinite(head.x+head.z+camY+girth));checkScene();
  }
 }
 size(460,244);begin(1);loop(i,2100){
  keys=16|(i%140==0?2:0);moveFor(25);
  if(i%100==0){
   assert(mode==PLAY);assert(len(sub(head,trail(0).p))<.52f);
   int cnt=0;loop(j,CAP)cnt+=folk[j].active;assert(cnt>25&&cnt<CAP);
   advance(.05f);checkScene();
  }
 }
 // Straddle the meridian at several camera pitches, then cross streaming seams.
 float covered=distRun;size(360,764);boot(1,0);begin(0);
 loop(i,6){
  key(2048,1);
  loop(j,4){
   huntYaw=heading=angle(PI+(j-1.5f)*.002f);view(j%3);moveFor(2);checkScene();
  }
 }
 contact(1,124,630);contact(2,158,698);
 float f=finger;assert(held);
 size(540,1146);contact(2,237,1047);assert(held&&absf(finger-f)<.0002f);contact(3,237,1047);
 for(int n=-4;n<5;n++){
  V origin=land(820*n+409.99f,409.99f);
  formations(1,origin);
  Mesa old[49];int count=nMesas;loop(i,count)old[i]=mesas[i];
  formations(0,along(origin,v(.1f,0,.1f),1));
  loop(i,count)if(len(sub(old[i].p,origin))<2110){
   int found=0;loop(j,nMesas)if(mesas[j].id==old[i].id)found++;
   assert(found==1);
  }
 }
 int power=0;loop(j,14){int16_t*b=audio(4096,48000);loop(i,4096)if(b[i]>power)power=b[i];}
 assert(power>100);
 printf("OK. Walking, flight, feeding, enemies, death, evasion, contact controls, unlocks, reload, menus, breach, %d complete frame checks, %.0fm travelled, audio peak %d.\n",cycles,covered,power);return 0;
}

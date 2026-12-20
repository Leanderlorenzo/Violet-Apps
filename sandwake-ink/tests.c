// Portable integration checks for the native adapter and the game state machine.
#include <assert.h>
#include <stdio.h>
#define TEST_PHONE
#include "phone.c"
static U testScreen[SW*SH];
static void press(int type,int x,int y){
 process((InputEvent){.kind=type,.x=SW-1-y*3,.y=TOP+x*3});
}
static void run(float seconds){
 for(int i=0;i<(int)(seconds*30+.5f);i++)advance(1.f/30);
}
static void checkScreen(void){
 display(testScreen,SW);
 for(int i=0;i<SW*TOP;i++)assert(testScreen[i]==0);
 for(int j=0;j<LW;j++)for(int y=0;y<LH;y++){
  int offset=(TOP+j*3)*SW+SW-3-y*3;
  assert(testScreen[offset]==pix[y*LW+j]);
  assert(testScreen[offset+2*SW+2]==pix[y*LW+j]);
  assert((pix[y*LW+j]>>24)==255);
 }
}
static void focusEvent(int n){process((InputEvent){.kind=7,.value=n});}
// A clear patch of the first crossing is the repeatable test surface.
static void dune(void){
 start(0);hero.p=land(0,27);safe=0;camY=hero.p.y;time=bootTime+2;
}
static void strike(float gap){
 hitRadius=4.92f;impact=v(hero.p.x+hitRadius+gap,0,hero.p.z);
 beast=(Worm){.p=impact,.state=LOCK,.age=.99f,.alpha=1,.tgt=impact};
 launch=impact;lockSpan=1;
 run(.034f);
}
static void characterMotion(void){
 // Quiet motion is continuous, including the instant a boot lands.
 dune();move(0,1,.28f);
 int first=steps,pauses=0;
 float maxJump=0;V last=clothP[ROWS-1][COLS/2];
 for(int t=0;t<5*90;t++){
  float z=hero.p.z;
  advance(1.f/90);
  if(t>24&&hero.p.z-z<.011f)pauses++;
  assert(absf(hero.p.x)<.01f);
  if(t>45){
   V p=clothP[ROWS-1][COLS/2],delta=sub(p,last);
   maxJump=maxf(maxJump,root(dot(delta,delta)));
  }
  last=clothP[ROWS-1][COLS/2];
 }
 assert(!pauses&&steps-first>=8&&steps-first<=12&&hero.noise<.4f);
 assert(maxJump<.092f);
 move(0,0,0);run(.67f);assert(runCycle<.01f&&load<.01f);
 press(1,92,175);press(2,92,164);run(.9f);
 assert(quiet&&hero.vel.z>1.13f);
 press(2,92,142);run(.4f);assert(hardStep&&hero.vel.z>4.75f);
 press(3,92,142);
 // At rest the cape settles. As the air changes, the lower folds
 // follow the collar without reversing or stretching across a frame.
 for(int i=0;i<ROWS;i++)for(int j=0;j<COLS;j++){
  V a=clothP[i][j];assert(a.z<.13f&&dot(a,a)<3);
 }
 printf("Continuous sneak, stop and touch sprint passed. Largest quiet hem motion %.1f mm per tick.\n",maxJump*1000);
}
static void physics(void){
 dune();strike(-.2f);assert(mode==DEAD);
 dune();strike(1);assert(mode==WALK&&!knocked&&shockDelay>0);
 run(.39f);checkScreen();assert(knocked&&stagger>.7f&&fallen()>.8f);
 float t=fallAge;pauseGame();run(.4f);assert(fallAge==t);button();
 run(.48f);assert(knocked&&riseProgress==0);
 float x=hero.p.x;
 move(1,0,.66f);run(.43f);assert(knocked&&riseProgress>.25f&&absf(hero.p.x-x)<.14f);
 run(1.35f);assert(!knocked&&mode==WALK&&hero.p.x>x+1);
 dune();strike(.55f);run(.6f);assert(knocked);checkScreen();
 press(1,465,204);press(3,465,204);run(1.2f);
 assert(!knocked&&life==0&&plantTime==0);
 dune();strike(1);run(13);assert(mode==DEAD);
 dune();strike(4.5f);run(.34f);assert(!knocked&&stagger>.46f&&shake>.3f);
 move(0,1,.68f);run(.25f);float shaken=hero.vel.z;
 dune();move(0,1,.68f);run(.25f);assert(shaken<hero.vel.z*.82f);
 dune();strike(14);run(.9f);assert(!knocked&&stagger==0);
 start(0);strike(-2);run(.93f);assert(mode==WALK&&safe&&!knocked&&stagger==0);
 dune();int beats=beatCount;button();run(.5f);
 assert(plantTime>0&&life==0&&beatCount==beats);
 run(.06f);assert(beatCount==beats+1&&life>0&&dist(lure,planting)<.001f);
 dune();move(0,1,.28f);run(.9f);float soft=hero.noise;
 dune();move(0,1,.68f);run(.9f);float normal=hero.noise;
 dune();move(0,1,1);run(.9f);float loud=hero.noise;
 assert(loud>normal*1.7f&&normal>soft*1.8f);
 start(1);hero.p=land(0,117);hero.noise=0;safe=0;camY=hero.p.y;run(2.1f);
 assert(storm>.65f);checkScreen();float wind=storm;
 move(0,1,1);run(.25f);float pace=hero.vel.z;
 start(1);hero.p=land(0,117);safe=0;move(0,1,1);run(.25f);
 assert(pace<hero.vel.z*.82f);
 printf("Thumper timing, breach, fall, rise and shelter passed. Soft / walk / sprint %.2f %.2f %.2f. Storm %.2f, speed %.2f vs %.2f m/s.\n",soft,normal,loud,wind,pace,hero.vel.z);
}
static void rideStart(int mobile){
 start(5);side=0;touchMode(mobile);
 move(0,1,.66f);run(3.6f);
 button();button();run(3.7f);move(0,0,0);
 for(int frame=0;frame<120&&!canRide();frame++)advance(1.f/30);
 assert(beast.state==BREACH&&canRide()&&equipment>.93f);
 button();run(.1f);assert(beast.state==RIDE&&autoRide==mobile);
}
static void rides(void){
 rideStart(1);
 int lost=throws;
 run(1.3f);assert(rideYaw<0);float yaw=rideYaw;
 pauseGame();touchMode(0);run(.4f);assert(rideYaw==yaw);key(2);assert(autoRide);
 run(23);
 assert(mode==WIN&&safe&&throws==lost&&region==LAST);
 // Two runs with exactly the same start. Neither uses a timing prompt.
 for(int side=-1;side<=1;side+=2){
  rideStart(0);run(1.1f);float startYaw=rideYaw;
  move(side,0,.68f);run(.6f);
  assert(side*(rideYaw-startYaw)>.095f&&hero.roll*side>.49f&&rein*side>.94f&&bank*side>.40f);
  float prior=rideYaw;
  move(0,0,0);run(.24f);assert((rideYaw-prior)*side>.012f&&absf(rein)<.13f);
  move(-side,0,.68f);run(.81f);assert(turnVelocity*side<-.3f&&hero.roll*side<-.33f);
  assert(gripLeft==1);
 }
 // A sustained hard turn strains the rider. Releasing it restores grip.
 rideStart(0);run(1.2f);move(-1,0,.68f);run(3.1f);
 assert(gripLeft<.97f&&gripLeft>.32f);
 float strained=gripLeft;
 move(0,0,0);run(2.1f);assert(gripLeft>strained+.04f);
 rideStart(0);run(1.2f);move(-1,0,.68f);
 for(int i=0;i<450&&beast.state==RIDE;i++)advance(1.f/30);
 assert(thrown&&release>0&&throws==lost+1);
 move(0,0,0);
 for(int i=0;i<35;i++){
  advance(1.f/30);
  if(i%5==0){
   pixels();S q=project(hero.p);
   assert(q.y<H*.923f&&q.y>H*.21f);
  }
 }
 assert(knocked);button();run(1.68f);assert(!knocked);
 puts("Hands-free final crossing, steering, counterturn, grip recovery, ejection and rise passed.");
 // Wild worms cannot be boarded, even during the correct interval.
 dune();strike(6.5f);run(.73f);assert(!canRide()&&!equipment);button();run(.09f);
 assert(beast.state==BREACH&&hero.ride==0);
 // The pursuit follows motion only up to reveal. Reverse direction as
 // soon as the sand breaks and check that the target stays stationary.
 dune();storm=.9f;impact=land(0,31);launch=land(8,34);
 beast=(Worm){.p=launch,.tgt=impact,.state=LOCK,.age=.24f,.alpha=1};
 lockSpan=1.89f;warningSpan=1.01f;hitRadius=5;
 move(1,0,.68f);run(.47f);
 assert(!locationKnown()&&impact.x>3);
 run(.23f);assert(locationKnown()&&shownStrike);
 V committed=impact;move(-1,0,1);run(.62f);
 assert(locationKnown()&&dist(committed,impact)<.001f);
 // The local deformation is gated by the same commit as the dust.
 dune();impact=land(0,31);beast.state=LOCK;hitRadius=5;storm=.5f;
 lockSpan=1.89f;warningSpan=.84f;beast.age=.95f;
 assert(!breakingSand()&&swell(0,31)==broadSwell(0,31));
 beast.age=1.17f;
 assert(breakingSand()&&swell(0,31)>broadSwell(0,31)+.1f);
 assert(swell(8,31)==broadSwell(8,31));
 beast.state=BREACH;beast.age=.021f;assert(breakingSand());
 beast.age=.36f;assert(!breakingSand());
 puts("Storm reveal, moving strike surface and overlap with the breach wave passed.");
 // Lines can only catch a single, reachable shoulder.
 dune();thumped=1;beast.state=BREACH;beast.age=catchBeat+.1f;equipment=1;
 impact=land(0,48);assert(!canRide());act();assert(castMiss==WRONG);
 impact=land(0,39);assert(!canRide());castMiss=0;assert(canRide());
 act();assert(beast.state==RIDE);
 // Tapping Space after a catch cannot affect grip or queue a plant.
 for(int j=0;j<20;j++){key(1);run(.1f);assert(!action&&gripLeft==1&&plantTime==0);}
 assert(beast.state==RIDE&&bank!=0);
 puts("Target fixed at reveal, line reach and no action input while mounted passed.");
 // Drop the panel in a lull, then verify that each crosswind lifts it.
 dune();bootTime=-3;wind=0;time=(.54f-.018f*hero.p.z)/.485f;
 for(int i=0;i<180;i++)drape(1.f/90);
 assert(absf(airX)<.01f&&absf(clothP[ROWS-1][COLS/2].x)<.18f&&clothP[ROWS-1][COLS/2].y<-.98f);
 for(int sign=-1;sign<=1;sign+=2){
  time=(TAU+sign*PI*.5f+.54f-.018f*hero.p.z)/.485f;
  for(int i=0;i<180;i++)drape(1.f/90);
  assert(airX*sign>6&&clothP[ROWS-1][COLS/2].x*sign>.38f);
 }
 puts("Gravity and both directions of wind passed.");
}
// Exercise both boundary ticks, the short lead allowance, cancellation,
// and the exact centre of the cue with and without a walking thumb.
static void staged(float distance,float offset){
 dune();thumped=1;equipment=1;catchBeat=.71f;
 impact=land(0,27+distance);strikeDir=v(0,0,-1);
 beast=(Worm){.state=BREACH,.p=impact,.age=catchBeat+offset,.alpha=1};
}
static void mountTiming(void){
 size(240,533);insets(0,0,0,0,1);touchMode(1);
 for(int j=0;j<6;j++){
  staged(12,0);region=j;
  float window=catchSpan();
  int ms=820-30*j;
  assert(window>.66f&&window<.83f);
  for(int i=-26;i<90;i++){
   staged(12,-.1f);region=j;
   hero.p=land(reefs[j].x,reefs[j].z+27);
   target=reef(j+1);impact=land(hero.p.x,hero.p.z+12);
   safe=boulder(hero.p.x,hero.p.z)<-.25f;assert(!safe);
   // A late centre tap only belongs to the prompt if it flashed first.
   if(i>=0){beast.age=catchBeat;rigLines(1.f/90);assert(castChime);}
   beast.age=catchBeat+(i*10==ms?window:i*.01f);
   assert(aimPrompt()==(i*10<ms));
   int prior=rideCount;
   if(i%3==0)key(1);
   else if(i%3==1)contact(1,W-43,H-36);
   else {contact(1,21,H-114);contact(4,W/2,promptY()-3);}
   run(.25f);
   int success=i>=-22&&i*10<ms;
   assert(rideCount-prior==success);
   assert((beast.state==RIDE)==success);
   if(!success)assert(castMiss==(i<0?0:LATE));
   contact(3,0,0);
  }
 }
 staged(12,-.04f);act();assert(castQueued&&beast.state==BREACH);
 impact=land(0,48);run(.1f);assert(castMiss==WRONG&&!castQueued&&beast.state==BREACH);
 staged(12,-.30f);act();assert(!castMiss&&!castQueued);run(.36f);act();assert(!castMiss&&beast.state==RIDE);
 staged(12,.1f);safe=1;assert(!canRide()&&!aimPrompt());
 staged(12,.1f);thumped=0;assert(!canRide()&&!aimPrompt());
 staged(7,.1f);assert(inReach()&&canRide()&&aimPrompt());
 staged(20,.1f);assert(inReach()&&canRide()&&aimPrompt());
 staged(20.15f,.1f);assert(!inReach()&&!canRide()&&!aimPrompt());
 staged(6.9f,.1f);assert(!inReach()&&!canRide()&&!aimPrompt());
 // Near the lower edge the shock should shake a prepared rider, not
 // consume the catch. The same wave still knocks an unprepared one down.
 staged(7,-.57f);shockDelay=.005f;shockPower=.96f;impactDir=v(0,0,-1);
 run(.61f);assert(!knocked&&stagger>0&&canRide());key(1);run(.1f);assert(beast.state==RIDE);
 staged(7,-.57f);thumped=0;shockDelay=.005f;shockPower=.96f;run(.12f);assert(knocked);
 staged(12,-.6f);run(.45f);assert(castLead&&rangeChime&&!canRide()&&!castChime);
 run(.2f);assert(canRide()&&aimPrompt()&&castChime);
 run(.85f);assert(!aimPrompt()&&tapCast(120,promptY()));contact(1,120,promptY());run(.1f);assert(castMiss==LATE);
 staged(12,0);lure=impact;beast.state=LOCK;lockSpan=1.72f;warningSpan=.96f;beast.age=.28f;
 assert(!aimPrompt());beast.age=1.34f;
 assert(aimPrompt()&&toCatch()>1.08f&&toCatch()<1.10f);
 act();assert(!castQueued&&!castMiss);
 puts("696 timed inputs, distance limits, hidden approach, wild worm, late touch, early retry and drift passed.");
}
static void autoLandings(void){
 size(240,533);touchMode(1);boot(0,0,0);
 int losses=0,ok=0;
 for(int j=0;j<6;j++)for(int i=-2;i<=2;i++)for(int gap=-1;gap<=1;gap++)for(int startSide=0;startSide<2;startSide++){
  start(j);side=startSide;
  hero.p=land(reefs[j].x+i*8,reefs[j].z+25);
  safe=0;time=bootTime+2;thumped=1;equipment=1;catchBeat=.71f;
  impact=land(hero.p.x,hero.p.z-(13+6*gap));strikeDir=v(0,0,1);
  beast=(Worm){.state=BREACH,.p=impact,.age=.85f,.alpha=1};
  act();for(int k=0;k<328&&region==j;k++)advance(.083333f);
  if(region==j){printf("Lost %d at %d gap %d side %d x %.1f to %.1f %d\n",j,i,gap,startSide,hero.p.x,target.x,thrown);losses++;}
  else ok++;
 }
 printf("Mobile landings over six stages with offset starts: %d reached, %d lost.\n",ok,losses);assert(ok==180&&losses==0);
}

int main(void){
 size(LW,LH);boot(0,0,0);touchMode(1);
 checkScreen();assert(status(0)==TITLE);
 press(1,374,201);press(3,374,201);assert(mode==WALK);
 press(1,113,172);press(2,113,149);run(3.65f);press(3,113,149);run(.3f);
 assert(hero.p.z>11&&!safe);checkScreen();
 float peak=hero.noise;run(1);assert(hero.noise<peak);
 press(1,465,204);press(3,465,204);run(.4f);assert(!life&&plantTime>0);checkScreen();run(.4f);assert(life>0&&beast.state==SEEK);checkScreen();
 press(1,99,148);press(2,99,75);run(1.2f);press(3,99,75);
 focusEvent(2);assert(!focus&&mode==PAUSE);float z=hero.p.z;run(4);assert(z==hero.p.z);
 checkScreen();focusEvent(1);press(1,319,164);assert(muted);press(1,319,164);assert(!muted);
 press(1,254,139);assert(mode==WALK);run(3);checkScreen();assert(mode==WALK);
 restart();move(.15f,1,.68f);run(11);assert(mode==DEAD);checkScreen();run(4);checkScreen();
 button();assert(mode==WALK&&region==0&&safe);
 boot(0,3,0);assert(status(1)==3);button();assert(region==3&&safe&&hero.p.z==reefs[3].z);
 move(0,1,.66f);run(3.6f);move(0,0,0);assert(!safe);
 button();run(.8f);assert(life>0);
 move(0,1,.67f);run(3.07f);move(0,0,0);
 for(int i=0;i<120&&!canRide();i++)advance(1.f/30);
 assert(canRide());checkScreen();press(1,466,204);run(.5f);assert(beast.state==RIDE);checkScreen();
 run(.8f);checkScreen();assert(hero.ride>.99f);
 assert(autoRide&&!held);
 press(1,93,169);press(2,116,169);press(3,116,169);
 assert(!held);run(3.1f);assert(gripLeft==1&&beast.state==RIDE);checkScreen();
 run(11.f);assert(region==4&&safe&&throws==0&&mode==WALK);
 pauseGame();key(5);assert(region==0&&routeSeed==811&&mode==WALK);
 bake(0);characterMotion();physics();rides();mountTiming();autoLandings();
 int peakSample=0;for(int i=0;i<27;i++){I*a=audio(2048,48000);for(int j=0;j<2048;j++)if(a[j]>peakSample)peakSample=a[j];}
 assert(peakSample>15&&peakSample<32767);
 key(3);audio(8192,48000);I*a=audio(1024,48000);
 for(int i=0;i<1024;i++)assert(!a[i]);
 puts("Violet screen rotation, protected band, touch, pause, mute, death, retry, resume, mounting, steering and audio passed.");
}

#define POSE_CHECK
#include "engine.c"
#include <assert.h>
#include <stdio.h>
static void tap(float x,float y){
 contact(1,x,y);contact(3,x,y);
}
static void waitFor(float seconds){for(int i=0;i<(int)(seconds*60+.5f);i++)advance(1.f/60);}
static void interactions(void){
 size(1152,648);boot(0,0);
 waitFor(1);
 pixels();
 int x=px(P(20.54f,13.48f)),y=py(P(20.54f,13.48f),0);
 int u=px(P(20.6f,16.58f)),v=py(P(20.6f,16.58f),0);
 int inside=0,outside=0;
 for(int i=-5;i<=5;i++)for(int j=-5;j<=5;j++){
  inside+=G(frame[(y+i)*W+x+j]);outside+=G(frame[(v+i)*W+u+j]);
 }
 printf("Beam %.2f, unlit %.2f on the 0-255 green channel.\n",inside/121.,outside/121.);
 // Shadow values include the warm black point in the final grade. Check
 // darkness on screen as well as scene contrast above that black point.
 assert(inside>121*85 && outside<121*13 && inside>outside*8);
 assert(inside-121*10 > (outside-121*10)*8);
 assert((py(me.p,0)-py(me.p,1.8f))/H>.23f);
 assert((py(me.p,0)-py(me.p,1.8f))/H<.28f);
 tap(px(people[1].p),py(people[1].p,.87f));assert(tracked==1);
 waitFor(1.1f);assert(victim==1&&action<.32f);
 waitFor(.31f);assert(!people[1].dead&&victim&&gripWeight(action)>.999f);
 waitFor(.35f);assert(people[1].dead&&victim&&cursor>=18&&zoom==lens);
 waitFor(1);assert(!victim&&people[1].fall==1&&cursor>=40&&hp==3);
 tap(px(P(24.71f,15.58f)),py(P(24.71f,15.58f),1.32f));
 // Props and walls remain solid after single or repeated taps.
 V table=P(24.76f,15.62f);assert(!freeAt(table,.18f));
 waitFor(1.9f);assert(!freeAt(table,.18f));
 boot(1,0);waitFor(.51f);
 V p=P(6.4f,5.25f),a=P(5.8f,5.25f),b=P(7.1f,5.25f);
 tap(px(p),py(p,1.49f));waitFor(.11f);tap(px(p),py(p,1.49f));
 waitFor(2);assert(!clear(a,b,.2f,0)&&!clear(a,b,0,1));
 boot(0,0);waitFor(1);
 me.p=P(21.56f,13.48f);firstTap=1;
 for(int j=0;j<80&&hp==3;j++)advance(1/60.f);
 assert(stun>0&&hp==2&&shake>.04f);
 V start=me.p;waitFor(.19f);assert(dist(start,me.p)>.09f&&zoom==lens);
 waitFor(2.7f);assert(mode==DOWN&&hp==0&&alarms>0);
 tap(W/2,H/2+53);assert(mode==RUN&&hp==3);
 puts("Beam contrast, paired action, static cover, recoil, detection and retry passed.");
}
static void verifyPose(void){
 size(764,360);boot(0,0);total=1;me.p=P(0,0);me.ang=0;
 ox=340;oy=250;scale=zoom;cx=cy=0;
 for(int run=0;run<2;run++){
  float previous=0;
  for(int n=0;n<=128;n++){
   me.gait=n/64.f;me.pace=run?3.48f:1.f;
   rig(&me,0);
   for(int k=0;k<13;k++){
    Joint b=bones[k];
    assert(vd(b.x,b.x)>.99f&&vd(b.y,b.y)>.99f&&vd(b.z,b.z)>.99f);
    assert(absf(vd(b.x,b.y))<.001f);
   }
   assert(absf(vd(vs(bones[8].p,bones[9].p),vs(bones[8].p,bones[9].p))-.442f*.442f)<.001f);
   assert(absf(vd(vs(bones[12].p,bones[11].p),vs(bones[12].p,bones[11].p))-.302f*.302f)<.001f);
   float h=bones[0].p.y;
   assert(!n||absf(h-previous)<.027f);previous=h;
   for(int j=0;j<2;j++){
    Joint ankle=bones[j?10:5];
    assert(map(ankle,Q(0,-.07f,-.029f)).y>-.01f);
    assert(map(ankle,Q(0,-.055f,.16f)).y>-.01f);
   }
  }
 }
 puts("Walk / run transforms, limb lengths, floor contact, pelvis continuity passed.");
}
static float distance3(Vec a,Vec b){
 Vec v=vs(a,b);return root(vd(v,v));
}
static void limbs(int id){
 Joint *b=poses[id].joints;
 for(int j=0;j<13;j++){
  assert(absf(vd(b[j].x,b[j].x)-1)<.003f);
  assert(absf(vd(b[j].y,b[j].y)-1)<.003f);
  assert(absf(vd(b[j].z,b[j].z)-1)<.003f);
  assert(absf(vd(b[j].x,b[j].y))<.002f);
 }
 for(int k=0;k<2;k++){
  int j=k?11:6;
  assert(absf(distance3(b[j].p,b[j+1].p)-.302f)<.001f);
 }
}
static void recoilCheck(void){
 size(764,360);boot(0,0);
 perform(people+1,1);Performance guard=poses[1];
 perform(&me,0);Performance idle=poses[0];hitPace=me.pace;
 for(int a=0;a<16;a++){
  stagger=dir(TAU*a/16);hitStep=dot(stagger,perp(dir(me.ang)))<0?-1:1;
  for(int i=0;i<=60;i++){
   hit=.44f*(1-i/60.f);
   perform(&me,0);limbs(0);
   assert(poses[0].joints[1].y.y>.953f);
   perform(people+1,1);
   for(int k=0;k<13;k++){
    Joint p=poses[1].joints[k],r=guard.joints[k];
    assert(distance3(p.p,r.p)+distance3(p.y,r.y)<.0001f);
    if(!i||i==60)assert(distance3(poses[0].joints[k].p,idle.joints[k].p)<.0001f);
   }
  }
  stagger=P(0,0);
  me.tilt=me.ang+PI-a*.007f;
  for(int i=0;i<=60;i++){
   me.fall=i/60.f;perform(&me,0);limbs(0);
  }
  me.fall=0;
 }
 stagger=P(0,1);hit=.41f;reset(0,0);
 assert(hit==0&&len(stagger)==0);
 // Back wall, then far sleeve, near sleeve and a far surface arriving last.
 int k=1+W;dep[k]=surfaceDepth[k]=13500;who=0;occluded=1;sampleW=W;sampleH=H;
 for(int j=0;j<3;j++){
  float d=j==1?10600:9700;
  Vertex a={0,0,d,j==1?163:11,0,0},b=a,c=a;b.x=c.y=6;
  tri(a,b,c);
 }
 assert(dep[k]==10600 && R(frame[k])>110);
 puts("16 recoil directions, isolated guard pose, recovery, fall, sleeve depth and reset passed.");
}
static void contextCheck(void){
 size(360,764);boot(0,0);
 // Walk into view and tap during the alert. This uses real contacts, patrol
 // updates and damage, including a hit before the two poses meet.
 waitFor(.9f);V p=P(21.19f,13.48f);
 tap(px(p),py(p,0));
 int i=0;while(!people[1].awake&&i++<110)advance(1.f/60);
 assert(people[1].awake);
 waitFor(10.f/60);
 tap(px(people[1].p),py(people[1].p,.94f));
 i=0;while(!victim&&i++<100)advance(1.f/60);
 assert(victim==1&&noticed&&meeting==FACING&&hp==2);
 assert(variation==REBOUND||variation==BRACE);
 assert(alarmAt(action)>.98f&&resistAt(.18f)>.96f);
 waitFor(.29f);
 assert(dot(dir(me.ang),dir(people[1].ang))<-.82f);
 waitFor(1.7f);assert(!victim&&downed==1&&people[1].dead);
 // Different histories with exactly the same score. Avoid repeats for each
 // incoming angle, including consecutive retries of the same encounter.
 for(int sector=0;sector<=2;sector++){
  resetMoves();int prev=-1,mask=0;
  for(int a=0;a<9;a++){
   reset(0,0);Actor*g=people+1;g->p=add(me.p,P(-.76f,0));
   g->ang=PI+(sector==SIDE?1.4f:sector==FACING?PI:0);
   g->awake=sector==FACING;g->awareness=g->awake;
   strike(1,0);
   assert(meeting==sector&&variation!=prev);
   assert(noticed==(sector==FACING));
   assert(variation>=0&&variation<VARIATIONS);
   assert((variation<4?BEHIND:variation<6?SIDE:FACING)==meeting);
   mask|=1<<variation;prev=variation;
  }
  assert(__builtin_popcount(mask)==(sector==SIDE?2:4));
 }
 resetMoves();
 assert(chooseMove(FACING,1,-3,0,0)!=chooseMove(FACING,0,-3,0,0));
 assert(chooseMove(FACING,1,-3,0,1)==REBOUND);
 assert(chooseMove(SIDE,0,-1.4f,1,0)!=chooseMove(SIDE,0,1.4f,1,0));
 assert(chooseMove(BEHIND,0,.3f,1,0)!=chooseMove(BEHIND,0,.3f,0,0));
 reset(0,0);downed=alarms=prevDown=prevAlarms=0;
 puts("Live alert, recoil, facing, incoming angle, movement and repeat prevention passed.");
}
static void clipCheck(void){
 size(1152,648);boot(0,0);
 Vec distinct[VARIATIONS][3];
 for(int style=0;style<VARIATIONS;style++)for(int dirIndex=0;dirIndex<4;dirIndex++){
  reset(0,0);total=2;me.p=P(11.18f,10.18f);me.ang=-PI*.25f+dirIndex*PI*.5f;entry=0;firstTap=1;
  people[1].p=add(me.p,mul(dir(me.ang),.74f));
  int sector=style<4?BEHIND:style<6?SIDE:FACING;
  int aware=style==BRACE||style==REBOUND||style==DIP;
  people[1].ang=me.ang+(sector==FACING?PI:sector==SIDE?(dirIndex%2?1:-1)*1.42f:0);
  me.pace=3.48f;me.gait=.39f;downed=0;
  startPair(1,style,sector,aware,aware);
  Performance previous[2]={0};int contactFrame=-1,bound=0;float initial=0,nearest=10;
  assert(beat.end>1.25f&&beat.finish-beat.wind>.442f);
  for(int i=0;i<243;i++){
   perform(people+1,1);perform(&me,0);
   limbs(0);limbs(1);
   if(!dirIndex)for(int k=0;k<3;k++)if(i==37+34*k)distinct[style][k]=poses[0].hand;
   if(victim&&action>=GRIP_AT&&action<beat.letGo-.042f){
    Joint arm=poses[0].joints[7];
    Vec hand=off(arm.p,arm.y,-.337f);
    assert(distance3(hand,jacketPoint(poses[1].joints[1]))<.005f);
    if(!bound)initial=dist(me.p,people[1].p);
    nearest=min(nearest,dist(me.p,people[1].p));
    assert(people[1].fall<.14f);
    bound++;
   }
   if(i==56){
    float clock=action;pauseGame();advance(.12f);assert(mode==PAUSE&&clock==action);
    tap(W/2,menuY(0));assert(mode==RUN);
   }
   for(int a=0;a<2;a++){
    if(i)for(int j=0;j<13;j++)
     assert(distance3(previous[a].joints[j].p,poses[a].joints[j].p)<.093f);
    previous[a]=poses[a];
   }
   if(people[1].dead&&contactFrame<0){
    contactFrame=i;assert(absf(action-score[style].contact)<.009f);
    assert(impact>0&&people[1].motion==style);
   }
   advance(1.f/120);
  }
  assert(bound>83&&initial-nearest>.125f);
  assert(!victim&&contactFrame>0&&downed==1&&people[1].fall==1);
  for(int earlier=0;earlier<style;earlier++){
   float diff=0;
   for(int k=0;k<3;k++)diff+=distance3(distinct[style][k],distinct[earlier][k]);
   assert(diff>.17f);
  }
 }
 puts("Ten distinct clips in four orientations passed grip, continuity, pause, contact, release and landing tests.");
}
static void soundCheck(void){
 reset(0,0);silence();mute=0;unsigned start=channel;
 me.p=P(10,10);me.gait=.007f;
 walk(&me,P(9.981f,10),1.f/60);
 assert(channel==start+1&&voices[start%POLYPHONY].vol<.11f);
 me.gait=.83f;walk(&me,P(9.942f,10),1.f/60);
 assert(channel==start+2&&voices[(start+1)%POLYPHONY].vol<.16f);
 stun=.21f;me.gait=.83f;walk(&me,P(9.942f,10),1.f/60);
 assert(channel==start+2);
 puts("Walk and run levels, no footsteps during stagger passed.");
}

static void letteringCheck(void){
 for(const char *p="ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789/.:?!<>=^_";*p;p++){
  int ink=0;
  for(int j=0;j<7;j++)ink+=cells[(int)*p][j];
  assert(ink>0);
 }
 for(const char *p="KILLSTOFTREADYDIRECTORCLEAR";*p;p++)
  for(int j=0;j<9;j++)assert(caps[*p-'A'][j]);
 for(int n=0;n<10;n++)for(int j=0;j<13;j++)assert(figures[n][j]);
 for(int i=0;i<7;i++){
  int w=(int[]){764,1152,852,360,320,390,424}[i],h=(int[]){360,648,479,764,568,844,932}[i];
  size(w,h);int q=grid();
  // The legacy floor-name layout covers the wide view only. On phones
  // the running score and lift requirement occupy the top line.
  if(W>H)for(int k=0;k<=LAST;k++)assert(width(fit(q+1,W*.365f,names[k]),names[k])<=W*.365f);
  assert(width(2,"RESTART CONTRACT")<buttonSpan());
  mode=RUN;mark=1;total=2;people[1].awake=1;
  memset(frame,0,W*H*sizeof(U));hud();int pixelsOn=0,scoreInk=0;
  for(int y=0;y<H;y++)for(int x=0;x<W;x++)if(frame[y*W+x]){
   if(x>W-60)assert(y<60);
   else{
    assert(__builtin_abs(x-W/2)<=88*q&&y<50);
    assert(__builtin_abs(x-W/2)>8*q);
    scoreInk++;
   }
   pixelsOn++;
  }
  assert(scoreInk>350&&pixelsOn>scoreInk);
  mark=0;exitPt=P(0,2);cx=cy=0;hud();
  int count=0;for(int i=0;i<W*H;i++)if(frame[i])count++;
  assert(count>pixelsOn);
 }
 puts("Score, camera clearance, pause and lift marker passed in seven layouts.");
}
static void liftCheck(void){
 size(360,764);
 for(int f=0;f<LAST;f++){
  boot(f,0);restore(3*f,0,0);
  assert(status(12)==2&&!status(13));
  me.p=exitPt;waitFor(.1f);
  assert(!openGate&&mode==RUN);
  downed++;advance(.05f);
  assert(status(12)==1&&!status(13)&&!openGate&&mode==RUN);
  reset(f,0);assert(downed==3*f&&killsNeeded()==2);
  downed+=2;assert(liftReady()&&!killsNeeded());
  downed++;assert(!killsNeeded());
  me.p=exitPt;advance(.05f);
  assert(mode==UP);
  waitFor(2.8f);
  assert(mode==RUN&&level==f+1&&prevDown==3*f+3&&downed==prevDown);
  assert(!liftReady()&&killsNeeded()==(level==LAST?1:2));
 }
 downed+=4;assert(killsNeeded()==1&&!liftReady());
 people[mark].dead=1;assert(!killsNeeded()&&!liftReady());
 newGame();assert(downed==0&&level==0&&killsNeeded()==2);
 puts("Locked lift, unlock, extra credit, checkpoint, descent, director and replay passed.");
}
static void fingerCheck(void){
 size(360,764);boot(0,0);waitFor(1);
 Actor *g=&people[1];
 for(int i=0;i<=12;i++){
  float height=1.83f*i/12;
  for(int side=-1;side<=1;side++){
   float u=px(g->p)+side*19,v=py(g->p,height);
   assert(targetAt(u,v)==1);
  }
 }
 // A near miss from the fingertip, an unintended drift, then an intentional drag.
 float x=px(g->p),y=py(g->p,1.36f);
 contact(1,x-17,y);contact(2,x-5,y+9);waitFor(.19f);
 assert(tracked==1&&!steering);
 contact(2,75,412);waitFor(.10f);assert(!tracked&&steering);contact(3,75,412);
 reset(0,0);waitFor(1);
 tap(px(g->p),py(g->p,1.77f));assert(tracked==1);
 tap(px(me.p),py(me.p,0));assert(!tracked&&!path);
 // The near guard looks across the lane within automatic contact range.
 reset(0,0);total=1;me.p=P(19.14f,13.48f);
 guard(P(19.46f,14.13f),P(19.46f,15.13f),P(19.46f,14.13f),10);
 guard(P(22.23f,13.48f),P(23.81f,13.48f),P(22.23f,13.48f),.14f);
 waitFor(.18f);V prev=people[2].p;
 tap(px(prev),py(prev,1));assert(tracked==2);
 waitFor(1.24f);assert(victim==2&&!g->dead&&dist(grabbed,prev)>.41f);
 tap(px(people[2].p),py(people[2].p,1));assert(!path&&!tracked);
 // The next target can be tapped during the paired animation.
 tap(px(g->p),py(g->p,1));assert(tracked==1);
 waitFor(4);assert(!victim&&g->dead&&people[2].dead&&downed==2&&!path);
 // A tap behind a wall must use the existing passage rather than cross it.
 boot(1,0);total=1;
 me.p=P(5.24f,5.19f);V p=P(7.48f,4.78f);
 assert(freeAt(me.p,.251f)&&freeAt(p,.251f));guard(p,P(8,4.78f),p,12);
 waitFor(.45f);
 assert(!clear(me.p,p,BODY,0));
 tap(px(p),py(p,1.21f));assert(tracked==1&&path>=2);
 for(int t=0;t<240&&!g->dead;t++){
  V before=me.p;advance(1.f/60);
  assert(clear(before,me.p,.219f,0)&&freeAt(me.p,.221f));
 }
 assert(g->dead);
 puts("Head-to-foot taps, thumb drift, drag, cancel, passing a nearer guard, queuing and doorway tracking passed.");
}
// Exercise the real raster pass and verify that selection never sticks on
// the previous actor. Check the final graded pixels, including 2x displays.
static int whiteAt(int id){
 int count=0;
 V p=people[id].p;
 for(int y=max(0,py(p,2.02f));y<min(H,py(p,-.28f));y++)
  for(int x=max(0,px(p)-zoom*.93f);x<min(W,px(p)+zoom*.93f);x++)
   count+=frame[y*W+x]==0xfcfcfc;
 return count;
}
static void visibilityCheck(void){
 size(360,800);boot(0,0);waitFor(1);
 static U blank[360*800];memcpy(blank,pixels(),sizeof blank);
 assert(!selected&&whiteAt(1)<12&&whiteAt(2)<12);
 V first=people[1].p,next=people[2].p;
 contact(1,px(first),py(first,1.3f));pixels();
 assert(selected==1&&whiteAt(1)>90&&whiteAt(2)<12);
 int count=0,light=0;
 for(int y=0;y<H;y++)for(int x=0;x<W;x++){
  int k=y*W+x;
  if(albedo[k]==(1u<<24)){count++;light+=G(frame[k]);}
  if(frame[k]!=blank[k]){
   assert(x>=selL-1&&x<=selR+1&&y>=selT-1&&y<=selB+1);
   assert((albedo[k]>>24)!=1);
  }
 }
 assert(count>380&&light>count*42);
 printf("Player mean green %.1f, selected contour %d white pixels.\n",light/(float)count,whiteAt(1));
 contact(3,0,0);
 tap(px(next),py(next,1));pixels();
 assert(selected==2&&whiteAt(1)<12&&whiteAt(2)>90);
 tap(px(me.p),py(me.p,0));pixels();
 // A stop tap marks our feet and clears the guard selection.
 assert(!selected&&tapTime>0);
 for(int y=0;y<H;y++)for(int x=0;x<W;x++)if(frame[y*W+x]!=blank[y*W+x]){
  assert(absf(x-px(me.p))<13&&absf(y-py(me.p,0))<12);
 }
 tap(px(first),py(first,.9f));waitFor(.41f);pixels();
 assert(selected==1&&whiteAt(1)>90&&tapTime==0);
 pauseGame();pixels();assert(!selected);
 tap(W/2,menuY(0));pixels();assert(selected==1);
 for(int j=0;j<60&&!victim;j++)advance(1/60.f);
 pixels();assert(victim==1&&selected==1);
 waitFor(.14f);pixels();assert(selected&&selectionStrength<.7f&&selectionStrength>0);
 waitFor(.12f);pixels();assert(!selected);
 reset(0,0);size(1152,648);waitFor(1);
 tap(px(first),py(first,1));pixels();assert(selected==1&&whiteAt(1)>220);
 reset(0,0);strike(1,0);pixels();assert(!selected);
 puts("White selection, retarget, cancellation, suit contrast, pause, contact fade and 2x presentation passed.");
}
// Compare two renders of the same instant to measure only the tap feedback.
static int rippleCheck(V p,int bands){
 static U marked[LIM];
 pixels();memcpy(marked,frame,W*H*sizeof(U));
 float saved=tapTime;tapTime=0;pixels();tapTime=saved;
 int step=min(W,H)>=476?2:1;
 int x=px(p),y=py(p,0),peak=0,n=0,last=0;
 for(int k=0;k<W*H;k++)if(marked[k]!=frame[k]){
  float r=root(sq(k%W+.5f-px(p))+sq((k/W+.5f-py(p,0))/.78f))/step;
  assert(r>1.5f&&r<33); // Hollow centre, no feedback at a stale position.
  peak=max(peak,(int)G(marked[k])-(int)G(frame[k]));
 }
 // Count the separate wave fronts along one radius on clear ground.
 if(bands>=0){
  for(int i=0;i<34;i++){
   int k=y*W+x+i*step;
   int lit=(int)G(marked[k])-(int)G(frame[k])>45;
   if(lit&&!last)n++;
   last=lit;
  }
  assert(n==bands);
 }
 return peak;
}
static void tapFeedbackCheck(void){
 for(int i=0;i<3;i++){
  size((int[]){360,764,1152}[i],(int[]){764,360,648}[i]);boot(0,0);waitFor(1);
  V p=P(20.15f,14.4f);float x=px(p),y=py(p,0);
  contact(1,x,y);
  assert(dist(aim,p)<.002f&&tapTime==TAP_TIME&&!tracked);
  assert(rippleCheck(p,1)>155);
  contact(3,x,y);waitFor(.167f);
  assert(dist(aim,p)<.002f&&rippleCheck(p,2)>120);
  assert(absf(px(p)-x)+absf(py(p,0)-y)>1);
  V next=P(22.16f,15.7f);
  tap(px(next),py(next,0));
  assert(!tracked&&dist(aim,next)<.002f&&rippleCheck(next,-1)>150);
  pauseGame();float before=tapTime;waitFor(.2f);assert(tapTime==before);
  tap(W/2,menuY(0));waitFor(.41f);
  int peak=rippleCheck(next,-1);
  assert(tapTime>0&&peak>0&&peak<95);
  waitFor(.16f);assert(mode==RUN&&tapTime==0&&rippleCheck(next,0)==0);
  reset(0,0);waitFor(1);
  contact(1,px(p),py(p,0));contact(2,W*.29f,H*.53f);waitFor(.19f);
  assert(steering&&dist(aim,p)<.002f&&tapTime<TAP_TIME-.18f);
  waitFor(.4f);assert(!tapTime);contact(3,0,0);
 }
 puts("Ground ripple, two hollow waves, camera motion, retap, pause, fade and steering passed.");
}
static void cameraCheck(void){
 const int layout[][2]={{320,568},{360,764},{360,800},{390,844},{424,932},{764,360},{1152,648}};
 for(int i=0;i<7;i++){
  int w=layout[i][0],h=layout[i][1];
  size(w,h);boot(0,0);waitFor(1);
  float height=py(me.p,0)-py(me.p,1.8f);
  if(w<h)assert(height>.183f*w&&height<.186f*w);
  else assert(height>.263f*h&&height<.268f*h);
  V guard=people[1].p;
  assert(px(guard)<W-23&&py(guard,1.82f)>40&&py(guard,0)<H-15);
  tap(px(guard),py(guard,1));assert(tracked==1);
 }
 puts("Closer framing, first patrol clearance and tap projection passed in seven layouts.");
}
static void lane(void){
 reset(0,0);silence();total=1;me.p=goal=P(19.14f,13.48f);
 cx=sx(me.p.x,me.p.z);cy=sy(me.p.x,.82f,me.p.z);
}
static void proximityCheck(void){
 size(360,764);downed=alarms=0;boot(0,0);lane();
 V a=me.p,g=P(22.23f,13.48f),stop=P(21.15f,13.48f);
 int rate[]={20,30,60,120};
 for(int r=0;r<4;r++){
  lane();guard(g,add(g,P(1,0)),g,10);
  tap(px(stop),py(stop,0));assert(firstTap&&!tracked);
  int met=0;
  for(int i=0;i<rate[r]*3;i++){
   V p=me.p;advance(1.f/rate[r]);
   if(!met){
    assert(dist(p,me.p)<3.55f/rate[r]);
    if(victim){
     assert(victim==1&&dist(me.p,g)>1&&dist(me.p,g)<=AUTO_REACH);
     assert(dist(people[1].p,g)<.001f&&selectedOnContact);met=1;
    }
   }
  }
  assert(met&&downed==1&&!victim&&people[1].dead&&!path&&hp==3);
 }
 // A longer floor order should resume, even when it was made by steering.
 lane();guard(g,add(g,P(1,0)),g,10);V next=P(23.5f,13.48f);
 contact(1,px(a),py(a,0));
 for(int f=0;f<15;f++){
  contact(2,px(next),py(next,0));advance(1.f/60);
 }
 assert(steering&&!tracked);contact(3,px(next),py(next,0));
 V end=goal;waitFor(4);assert(downed==1&&!path&&dist(end,me.p)<.01f);
 // No trigger on an untouched floor or in the pause menu. Nearest wins,
 // including when it is an alerted guard facing the stationary player.
 lane();guard(add(a,P(1.18f,0)),g,g,10);
 guard(add(a,P(0,.97f)),a,g,10);
 waitFor(.4f);assert(!victim&&!downed&&!firstTap);
 Actor *close=people+2;close->awake=1;close->burst=.7f;
 tap(px(a),py(a,0));assert(!tracked&&!path);
 pauseGame();waitFor(.2f);assert(mode==PAUSE&&!victim);
 tap(W*.5f,menuY(0));advance(1/60.f);
 assert(victim==2&&meeting==FACING&&noticed&&hp==3);
 // A guard moving into reach triggers even without a new command.
 lane();guard(add(a,P(.96f,1.03f)),add(a,P(.96f,-.26f)),g,0);
 firstTap=1;advance(1/60.f);assert(!victim);
 waitFor(.37f);assert(victim==1&&!tracked);
 // A thin wall, a low solid prop and a closed sliding panel block contact.
 lane();firstTap=1;V b=add(a,P(1.14f,0)),mid=lerp2(a,b,.5f);
 guard(b,g,b,10);assert(nearbyActor()==1);
 block(mid.x,mid.z,.13f,1,1);assert(!nearbyActor());
 obs[nr-1].solid=0;assert(!nearbyActor());nr--;
 doors[countDoors++]=(Door){mid,0,0,1};assert(!nearbyActor());
 doors[countDoors-1].move=1;assert(nearbyActor()==1);countDoors--;
 // Being hit mid-hold must never leave a delayed movement lock.
 advance(1/60.f);waitFor(.33f);assert(victim==1);
 guard(g,add(g,P(1,0)),g,10);shoot(people+2);assert(hp==2&&!stun);
 waitFor(1.9f);assert(!victim&&!stun&&downed==1);
 // Check the displayed camera, the screen-to-ground inverse at peak
 // recoil, bounded displacement and automatic return to the queued order.
 lane();guard(g,add(g,P(1,0)),g,10);shoot(people+1);advance(1.f/60);pixels();
 assert(hp==2&&impact>.06f&&len(viewKick)>.155f&&len(viewKick)<.23f);
 V p=add(a,P(-.98f,0));
 tap(px(p)-zoom*viewKick.x,py(p,0)-zoom*viewKick.z);
 assert(!tracked&&dist(goal,p)<.005f&&dist(aim,p)<.005f);
 waitFor(.27f);assert(dist(me.p,a)>.26f&&dist(me.p,a)<.36f);
 waitFor(1);pixels();assert(!stun&&!hit&&len(viewKick)==0&&dist(me.p,p)<.01f);
 lane();guard(g,add(g,P(1,0)),g,10);shoot(people+1);
 int peak=0;double energy=0;
 for(int k=0;k<26;k++){
  int16_t *v=audio(800,48000);
  for(int i=0;i<800;i++){
   int n=__builtin_abs(v[i]);if(peak<n)peak=n;
   if(k<6)energy+=v[i]*(double)v[i];
  }
 }
 assert(peak>20000&&peak<31000&&energy>4800.*4700*4700&&duck==0);
 printf("Automatic contact at 20–120 Hz, selection priority, steering, guards, blockers and hit recovery passed. Audio peak %d.\n",peak);
}

int main(void){
 proximityCheck();
 contextCheck();cameraCheck();
 tapFeedbackCheck();
 liftCheck();
 visibilityCheck();
 fingerCheck();
 letteringCheck();
 recoilCheck();clipCheck();soundCheck();
 verifyPose();
 interactions();
 size(764,360);
 for(int f=0;f<=LAST;f++){
  downed=alarms=mute=0;boot(f,0);
  for(int k=0;k<20*60;k++)advance(1.f/60);
  assert(mode==RUN&&hp==3&&alarms==0);
  assert(plan(exitPt));
  assert(numNodes<NODES && nr<240 && countDoors<32 && total<=12);
  assert(spanX*spanZ>=460 && countDoors>=4);
  for(int j=0;j<numNodes;j++)if(connected[j]){
   assert(nodes[j].x>0&&nodes[j].x<spanX&&nodes[j].z>0&&nodes[j].z<spanZ);
  }

  for(int i=1;i<total;i++){
   Actor*g=people+i;
   for(int k=0;k<g->count;k++)assert(clear(g->route[k],g->route[(k+1)%g->count],BODY,0));
  }
  for(int i=0;i<countDoors;i++){
   V p=doors[i].pos,d=doors[i].side?P(.51f,0):P(0,.51f);
   assert(clear(add(p,d),sub(p,d),BODY,0));
  }
  for(int i=0;i<450;i++){
   V v=P(ran(.3f,spanX-.35f),ran(.3f,spanZ-.35f));
   if(!freeAt(v,.248f))continue;
   assert(plan(v));V start=me.p;
   for(int j=path-1;j>=0;j--){assert(clear(start,steps[j],BODY,0));start=steps[j];}
   assert(dist(start,v)<(reachable(v)?.005f:1.8f));
  }
  for(int i=0;i<12;i++){
   reset(f,0);int m=0;
   for(int k=0;k<260&&mode==RUN;k++){
    if(k%30==0)contact(1,ran(0,W-80),ran(0,H));
    if(k%30==4)contact(2,ran(0,W),ran(0,H));
    if(k%30==18)contact(3,0,0);
    advance(1/50.f);
    assert(zoom==lens);if(++m%75==0){pixels();audio(1024,48000);}
    assert(freeAt(me.p,.234f));
   }
  }
  reset(f,0);contact(1,W-26,22);assert(mode==PAUSE);pixels();advance(.06f);contact(1,W/2,menuY(2));assert(mute);contact(1,W/2,menuY(0));assert(mode==RUN);
  printf("Floor %d passed navigation, patrol, safe start, input and pause checks.\n",f+1);
 }
 return 0;
}

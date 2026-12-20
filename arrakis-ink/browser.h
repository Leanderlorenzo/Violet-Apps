// Discrete controls for browsers without a scripting runtime. The server
// advances the same world at 120 Hz and renders only the last frame of a turn.
enum {FRAME,START,LEFT,FORWARD,RIGHT,SUBMERGE,TRACK,NEXT,CAMERA,SKY,RESET,NEW,BACK};
static int below;
static V aimAtPrey(void){
 V rel=target>=0?sub(folk[target].p,head):mul(dir(heading),2500);
 if(quarry>=0){
  V rival=sub(worms[quarry].p,head);
  if(len(rival)<len(rel)*1.25f)rel=rival;
 }
 return rel;
}
int browserStep(int action){
 webTurns=1;
 int count=0;
 if((action==START&&(mode==COVER||mode==LOST))||(action==NEW&&mode==CONFIRM)){
  begin(mode!=COVER);count=65;below=0;
 }else if(mode==CONFIRM&&action==BACK)mode=PLAY;
 else if(mode==PLAY){
  if(scene.type&&action==NEXT)count=420;
  else if(!scene.type){
   if(action==CAMERA)view((eye+1)%3);
   if(action==SKY)key(2048,1);
   if(action==RESET)mode=CONFIRM;
   if(action==SUBMERGE){below=onBack()?1:!below;count=below?78:57;}
   if(action==LEFT||action==RIGHT)count=54;
   if(action==TRACK||action==FORWARD){
    float distance=len(aimAtPrey());
    count=(int)mix(84,below?252:304,ramp(19,126,distance));
    if(threat>=0&&!below)count=min(count,74);
   }
  }
 }
 int steering=action==LEFT||action==RIGHT;
 int beats=scene.type?(scene.phase<.32f?1:scene.phase<.56f?2:scene.phase<.81f?3:4):1;
 float end=beats==1?.33f:beats==2?.57f:beats==3?.82f:1;
 int stop=-1, alert=threat;
 float startMass=mass;
 for(int i=0;i<count&&mode==PLAY;i++){
  keys=(below?16:0)|((action==TRACK||action==FORWARD)?4:0);
  if(steering&&i<25)keys|=(action==LEFT?1:2);
  if(action==TRACK&&!scene.type){
   V d=aimAtPrey();
   finger=bounded(angle(arc(d.x,d.z)-heading)*4.3f-.12f*turn,-1,1);
  }
  int shot=scene.type,before=ride.mode;
  simulate(step);steerCam(step);dustStep(step,0);
  if(before!=ride.mode&&rideScene())break;
  if(shot&&!scene.type){below=0;break;}
  if(scene.type){
   if(scene.phase>=end)break;
   count=max(count,i+2);
   continue;
  }
  if(stop<0&&mass>startMass)stop=i+28;
  if(stop>=0&&i>=stop)break;
  if(i>=22&&threat>=0&&alert<0&&!below)break;
 }
 keys=0;finger=0;
 advance(0);
 return below;
}

// Draw the same small optical size for the script-free browser controls.
// This is called on a private instance, never on the player's live game.
int buttonMark(int index,int style,int width){
 static const char *words[]={"BEGIN HUNT","NEW HUNT","KEEP PLAYING","CONTINUE","LEFT","HUNT","RIGHT","AHEAD","BREACH","DIVE","VIEW","CHANGE SKY","RESTART","HUNT FOLLOWS PREY. DIVE TO EVADE LARGER WORMS."};
 static const U paper[]={0x543221,0xf4c88a,0x352218,0x211711};
 static const U color[]={0xffe2b6,0x2f1c13,0xe9bd8e,0xe9bd8e};
 if((unsigned)index>=COUNT(words)||(unsigned)style>3||width<32||width>1024)return 0;
 webTurns=1;mode=COVER;printFace();
 W=width;H=44;CX=W*.5f;
 loop(i,W*H)page[i]=paper[style]|0xff000000;
 inscription(CX,22,style>1?27:32,3,words[index],0,1,1,color[style],W-10);
 return 1;
}

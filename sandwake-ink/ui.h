#include "letters.h"
#define CREAM 0xe3cda8
#define PALE 0xf7e7c8
#define RED 0xe17740
#define GOLD 0xdeb47e
#define BLACK 0x201612
static int uiIndex(int x,int y){return uiFactor==1?y*W+x:2*(y*uiStride+x);}
static void point(int x,int y,U c){
 if((unsigned)x>=W||(unsigned)y>=H)return;
 int k=uiIndex(x,y);
 pix[k]=c;
 if(uiFactor==2)pix[k+1]=pix[k+uiStride]=pix[k+uiStride+1]=c;
}
static void fill(int x,int y,int w,int h,U c){for(int i=y;i<y+h;i++)for(int j=x;j<x+w;j++)point(j,i,c);}
static void diamond(int x,int y,int r,int solid,U c){
 for(int i=-r;i<=r;i++){
  int a=r-absf(i);
  if(solid)fill(x-a,y+i,2*a+1,1,c);else{point(x+a,y+i,c);point(x-a,y+i,c);}
 }
}
static void dim(float a){
 if(a>0)for(int k=0;k<(uiFactor==1?W*H:uiStride*(H*2));k++)pix[k]=tint(pix[k],0x110d0c,a);
}
#include "type.h"
static char*metres(int d){
 static char b[9];
 int n=0;if(d>=100)b[n++]='0'+d/100;if(d>=10)b[n++]='0'+d/10%10;b[n++]='0'+d%10;b[n++]='M';b[n]=0;return b;
}
static int titleHeight(int space){
 return space<270?12:space<440?14:16;
}
static void titleArt(void){
 float tall=portraitMix(),aspect=W/(float)H;
 float banner=ss(1.21f,.77f,aspect);
 int space=W-padL-padR;
 int h=titleHeight(space),gap=3;
 int width=widthOf("SANDWAKE",h,gap);
 int x=padL+mix(space*.071f,(space-width)*.5f,banner);
 float square=ss(.69f,.95f,aspect)*ss(1.26f,1.10f,aspect);
 int y=padT+(H-padT-padB)*(.111f+.072f*tall-.045f*square);
 lettering(x,y,"SANDWAKE",h,gap,0x3a3029,TEXT_INK,typeAge);
 const char*go=region?"CONTINUE":"BEGIN CROSSING";
 int w=widthOf(go,7,2);
 int p=padL+mix(space*.747f,space*.5f,tall)-w/2;
 int q=H-padB-(H-padT-padB)*(.154f-.046f*tall)-3;
 for(int j=-8;j<=14;j++)for(int i=-14;i<w+14;i++)
  glaze(p+i,q+j,BLACK,.49f*ss(11,3,absf(j-3))*ss(14,0,maxf(-i,i-w)));
 lettering(p,q,go,7,2,0xf1dfc2,TEXT_HUD,typeAge);
}
static void lineGuide(void){
 int x=W/2,y=promptY(),ok=inReach();
 float d=lineDistance();
 // Use the actual grab limits for the marker and both ends of the band.
 int lo=x-42+(int)(CATCH_NEAR*3),hi=x-42+(int)(CATCH_FAR*3);
 int z=x-42+(int)(clamp(d,0,28)*3+.5f);
 int moving=len(hero.vel.x,hero.vel.z)>.83f;
 const char *s=d<CATCH_NEAR?"MOVE AWAY TO RIDE":d>CATCH_FAR?"MOVE CLOSER TO RIDE":
   moving?"STOP HERE TO RIDE":touchUI?"TAP ON FLASH":"SPACE ON FLASH";
 strip(y-7,s,ok?PALE:CREAM);
 y+=7;
 fill(x-43,y-1,87,3,BLACK);fill(x-42,y,85,1,0xb69b7c);
 fill(lo-1,y-2,hi-lo+3,5,BLACK);
 fill(lo,y-1,hi-lo+1,3,ok?0xf0bd74:0xb17844);
 fill(lo,y-3,1,7,PALE);fill(hi,y-3,1,7,PALE);
 diamond(z,y,5,1,BLACK);diamond(z,y,3,1,0xffefca);
 if(!ok)diamond(z,y,1,1,BLACK);
}
// The one timed press is the catch.
static void timingCue(void){
 int x=W/2,y=promptY()-1,live=canRide();
 float elapsed=-toCatch();
 float remain=live?1-sat(elapsed/catchSpan()):sat(-elapsed/CAST_LEAD);
 U edge=live?PALE:CREAM;
 const char*call=live?(touchUI?"TAP NOW":"SPACE"):
   len(hero.vel.x,hero.vel.z)>1.5f?"STOP":"WAIT";
 int w=widthOf(call,8,1);
 for(int j=-9;j<=9;j++){
  int b=37-absf(j);
  for(int i=-b;i<=b;i++){
   int rim=live&&(absf(i)==b||absf(j)==9);
   glaze(x+i,y+j,live&&!rim?PALE:BLACK,rim?.75f:live?1:.88f);
  }
 }
 int offset=40+(int)(live?0:17*remain);
 for(int s=-1;s<=1;s+=2)for(int j=-4;j<=4;j++){
  int tip=x+(offset+(int)absf(j))*s;
  glaze(tip,y+j+1,BLACK,.88f);point(tip,y+j,edge);
 }
 lettering(x-w/2,y-4,call,8,1,live?BLACK:PALE,TEXT_PLAIN,0);
 int left=(int)(28*remain+.5f);
 fill(x-left,y+11,2*left+1,2,BLACK);
 fill(x-left,y+11,2*left+1,1,edge);
}
// The action never changes place or glyph. Its job changes with
// the equipment and its fill is tied to the input window.
static void actionIcon(void){
 int q=W-padR-38,cy=H-padB-33;
 int ready=preparing()&&!plantTime&&!castMiss&&!castOver();
 int live=canRide();
 U ink=live||knocked?PALE:ready?GOLD:charge>0?0xc69e78:CREAM;
 U face=live?BLACK:ink;
 if(touchUI){
  diamond(q,cy,11,1,BLACK);
  diamond(q,cy,10,1,live?PALE:BLACK);
  diamond(q,cy,10,0,ink);
  fill(q,cy-4,1,9,face);fill(q-3,cy-2,7,2,face);
 }else{
  int w=measure("SPACE",1);
  for(int i=-6;i<=6;i++){
   int radius=w/2+5-(absf(i)>5);
   fill(q-radius,cy+i,2*radius+1,1,live?PALE:BLACK);
  }
  fill(q-w/2-3,cy+6,w+7,1,live?GOLD:0x987e5d);
  lettering(q-w/2,cy-3,"SPACE",7,1,face,TEXT_PLAIN,0);
 }
 if(charge>0&&!ready&&!knocked)fill(q-12,cy+11,24*(1-charge/15.5f),1,GOLD);
 const char *job=knocked?"RISE":ready?"RIDE":
    !plantTime&&charge<=0&&(phase<5||(!region&&!safe))?"THUMPER":0;
 if(job)label(q,cy+(touchUI?15:11),job,1,1,ink,1);
}
static void instrument(void){
 int x=padL+17,y=H-padB-24;
 if(release>0)return;
 if(beast.state==RIDE){
  if(autoRide)return;
  // Two quiet keycaps in the place the thumper occupied. Only a
  // physical steering input lights one. There is no timed prompt.
  int q=W-padR-38,cy=H-padB-33;
  for(int side=-1;side<=1;side+=2){
   int cx=q+side*10,pressed=hasInput&&ix*side>.05f;
   const char *key=side<0?"A":"D";
   for(int i=-6;i<=6;i++){
    int r=8-(absf(i)==6);
    fill(cx-r,cy+i,2*r+1,1,pressed?PALE:BLACK);
   }
   fill(cx-5,cy+6,11,1,pressed?GOLD:0x987e5d);
   lettering(cx-measure(key,1)/2,cy-3,key,7,1,pressed?BLACK:PALE,TEXT_PLAIN,0);
  }
  if(beast.age<3.15f)label(q,cy+11,"STEER",1,1,CREAM,1);
  if(gripLeft<.985f){
   U ink=gripLeft<.45f?RED:CREAM;
   fill(x-1,y-1,45,4,BLACK);fill(x,y,43,2,0x71331e);
   fill(x,y,(int)(43*gripLeft),2,ink);
   label(x,y+6,"GRIP",1,1,ink,0);
  }
  return;
 }
 actionIcon();
 float val=hero.noise;
 U c=safe?CREAM:danger>.77f?RED:GOLD;
 if(!safe||phase<4||checkpoint>0||knocked){
 for(int i=0;i<41;i++){
  float amp=sat(danger)*ss(21,4,absf(i-20));
  float wave=sine(1.95f*i-time*(5+11*val))*(.32f+.52f*sine(i*.41f+time*3))+.17f*sine(time*15+i);
  int h=absf(wave*amp)*9;
  fill(x+i,y-h+1,1,2*h+1,BLACK);
  fill(x+i,y-h,1,2*h+1,i/41.f<val?c:0xa28a6d);
 }
 const char*text=knocked?"DOWN":plantTime?"SETTING":stagger>.4f?"SHAKEN":safe?"STONE":!hasInput||hero.moving<.1f?"STILL":quiet?"SOFT":hardStep?"SPRINT":"WALK";
 label(x,y+6,text,1,1,c,0);
 }
}
static void guide(void){
 V t=target;t.y=field(t.x,t.z)+3.5f;S p=project(t);
 int x=clamp(p.x,16,W-16);int y=clamp(p.y-17,x>W-65||x<86?H*.227f:H*.142f,H*.33f);
 if(p.z<=0)x=lateral(t)>0?W-14:14;
 y=maxf(y,padT+45);
 diamond(x,y,4,1,BLACK);diamond(x,y,3,0,CREAM);point(x,y,GOLD);
 if(p.x<14||p.x>W-14||p.z<0){
  int s=x<W/2?-1:1;
  for(int j=-3;j<=3;j++)point(x+s*(10-absf(j)),y+j,CREAM);
 }
 if(storm<.62f){
  const char *m=metres((int)(distance+.5f));
  int left=clamp(x-measure(m,1)/2,padL+3,W-padR-measure(m,1)-3);
  // Sample the whole word to keep a single moving grain from flipping it.
  int level=0;
  for(int i=-8;i<=8;i+=4)level+=G(pix[uiIndex(x+i,y-10)]);
  if(level>5*162)lettering(left,y-14,m,7,1,0x483b31,TEXT_PLAIN,typeAge);
  else label(x,y-14,m,1,1,PALE,1);
 }
 for(int k=0;k<LAST;k++){
  diamond(padL+19+8*k,padT+19,3,1,BLACK);diamond(padL+19+8*k,padT+19,2,k<region,k==region?GOLD:CREAM);
  if(k==region)diamond(padL+19+8*k,padT+19,1,1,GOLD);
 }
 for(int i=0;i<2;i++){fill(W-padR-23+i*4,padT+15,3,9,BLACK);fill(W-padR-23+i*4,padT+15,2,8,CREAM);}
}
static void exitLink(void){
 if(embedded&&mode==TITLE)lettering(W-padR-37,padT+15,"EXIT",7,1,BLACK,TEXT_INK,typeAge+.4f);
 else if(embedded)label(W-padR-27,padT+15,"EXIT",1,1,PALE,1);
}
static void labels(void){
 if(mode==TITLE){titleArt();exitLink();return;}
 if(mode==PAUSE){
  dim(.74f);
  int y=H/2,x=W/2;float col=minf(.24f*H,.225f*W);
  int row=minf(H*.061f,19);int tips=y-H*.127f-row*1.5f;
  headerText(x,maxf(padT+20,y-.35f*H),"PAUSED",12,3,CREAM,TEXT_DISPLAY,typeAge*1.52f,W-22);
  int mobile=beast.state==RIDE?autoRide:touchUI;
  label(x,tips+0*row,mobile?"DRAG TO WALK / FARTHER TO RUN":"WASD OR ARROWS / SHIFT TO RUN",1,1,PALE,1);
  label(x,tips+1*row,mobile?"SHORT DRAG FOR SOFT STEPS":"HOLD C FOR SOFT STEPS",1,1,PALE,1);
  label(x,tips+2*row,mobile?"THUMPER / 7-20M / TAP ON FLASH":"SPACE TO PLANT / MOVE 7-20M",1,1,PALE,1);
  label(x,tips+3*row,mobile?"THE WORM STEERS ITSELF":"SPACE ON FLASH / A OR D TO STEER",1,1,PALE,1);
  headerText(x,y+.078f*H,"RESUME",8,2,GOLD,TEXT_DISPLAY,typeAge*1.6f,W-16);
  label(x-col,y+.177f*H,"RETRY",1,1,CREAM,1);
  label(x+col,y+.177f*H,muted?"SOUND OFF":"SOUND ON",1,1,CREAM,1);
  headerText(x,y+.31f*H,"NEW JOURNEY",7,2,CREAM,TEXT_DISPLAY,typeAge*1.42f,W-16);exitLink();return;
 }
 if(mode==WIN||mode==DEAD){
  float t=mode==DEAD?deadTime-.62f:chapter;
  if(t>0)dim(ss(0,.7f,t)*(mode==DEAD?.91f:.52f));
  if(t>.36f)headerText(W/2,H*.417f,mode==DEAD?"TAKEN BY THE SAND":"THE FAR SHORE",W-padL-padR<315?8:12,2,CREAM,TEXT_DISPLAY,(t-.36f)*1.58f,W-20);
  if(t>.68f)label(W/2,H*.524f,mode==DEAD?"BREAK RHYTHM OR LURE IT AWAY":"SIX CROSSINGS COMPLETE",1,1,GOLD,1);
  if(t>1.04f)headerText(W/2,H*.72f,mode==DEAD?"TRY AGAIN":"NEW JOURNEY",8,2,PALE,TEXT_DISPLAY,(t-1.04f)*2,W-16);exitLink();
  return;
 }
 if(hidden)return;
 guide();instrument();
 if(held&&hasInput&&beast.state!=RIDE){
  for(int i=0;i<40;i++){
   float f=TAU*i/40;
   glaze(downX+stickRadius()*.875f*cs(f),downY+stickRadius()*.875f*sine(f),GOLD,.64f);
  }
  diamond(downX,downY,2,1,CREAM);diamond(stickX,stickY,4,0,CREAM);
 }
 const char*note=0;U ink=CREAM;
 if(knocked){
  note=touchUI?"DRAG OR TAP RISE":"MOVE OR SPACE TO RISE";
  int x=W/2,y=promptY()+13;
  fill(x-43,y,86,2,BLACK);fill(x-43,y,86*riseProgress,1,GOLD);
 }
 else if(release>0)note=thrown?(gripLeft<=0?"LOST GRIP":"THROWN OFF"):
    dist(landingSite,target)<reefs[region+1].r?"LANDING ON STONE":"DISMOUNTING";
 else if(beast.state==RIDE){
  if(beast.age<.51f){note="HOOKED";ink=PALE;}
  else if(!autoRide&&loadTime>1.36f&&gripLeft<.73f){note="EASE THE TURN";ink=RED;}
 }
 else if(plantTime&&plantTime<.54f)note="SETTING THUMPER";
 else if(castFlare>0){
  note=castMiss==WRONG?(safe?"RIDE FROM SAND":lineDistance()<CATCH_NEAR?"TOO CLOSE / MOVE AWAY":"TOO FAR / STAY WITHIN 20M"):
       "LATE / GO ON THE FLASH";ink=0xffab67;
 }
 else if(preparing()&&!castMiss){
  if(aimPrompt())timingCue();
  else if(!castOver()){
   if(safe)note="RIDE FROM OPEN SAND";
   else if(lineDistance()<=28)lineGuide();
   else note="CLEAR OF THE THUMPER";
  }else if(castChime&&inReach()&&toCatch()>-catchSpan()-.61f)note="RIDE WINDOW CLOSED";
 }
 else if(locationKnown()){
  int close=dist(impact,hero.p)<hitRadius+.24f&&!safe;
  V future=add(hero.p,mul(hero.vel,lockSpan-beast.age));
  int headingIn=dist(impact,future)<hitRadius;
  note=headingIn&&!close?"TURN AWAY":close?(touchUI?"RUN CLEAR":"SHIFT / RUN CLEAR"):"HOLD CLEAR";
  ink=close?0xff9148:PALE;
 }
 else if(beast.state==SEEK)note="WORM / CHANGE DIRECTION";
 else if(notice>0&&beast.state!=LOCK)note=safe?"PLANT ON OPEN SAND":charge>0?"THUMPER RECHARGING":"TOO LATE / RUN";
 else if(checkpoint>1.35f)note="STONE REACHED";
 else if(safe&&!region&&beast.state==REST&&phase>=5&&phase<7.5f&&!hasInput)note="STONE IS SAFE";
 else if(storm>.42f&&beast.state==REST)note=touchUI?"SANDSTORM / DRAG GENTLY":"SANDSTORM / HOLD C TO SNEAK";
 else if(!region&&phase<4&&safe&&!hasInput)note=touchUI?"DRAG TOWARD THE DIAMOND":"WASD / REACH THE DIAMOND";
 else if(!region&&beast.state==REST&&!safe&&charge<=0&&phase>7&&phase<11&&hero.noise<.6f)note=touchUI?"TAP THUMPER TO LURE A WORM":"SPACE TO PLANT A THUMPER";
 else if(!region&&beast.state==REST&&phase<9&&!safe&&hero.noise<.6f)note=touchUI?"SHORT DRAG TO TREAD SOFTLY":"HOLD C TO TREAD SOFTLY";
 else if(hero.noise>.63f&&beast.state==REST)note=charge>0?"REST TO QUIET THE SAND":touchUI?"STOP OR PLANT A THUMPER":"REST OR SPACE TO LURE";
 if(note)strip(promptY(),note,ink);else previousHint=0;
 if(locationKnown()&&!thumped&&!knocked){ // The shrinking gauge is the exact time to impact.
  int x=W/2,y=promptY()+13;
  fill(x-43,y,86,2,BLACK);int s=43*sat((lockSpan-beast.age)/maxf(.01f,warningSpan));
  fill(x-s,y,s*2,1,ink);
 }
 if(arrival>0)dim(arrival);
}

// Keep the camera's true resolution and draw the small glyphs at whole
// pixel multiples. Restore the physical viewport before the next input.
static void ui(void){
 if(units()==1){labels();return;}
 int w=W,h=H,l=padL,t=padT,r=padR,b=padB;
 uiFactor=2;uiStride=w;W/=2;H/=2;
 padL/=2;padT/=2;padR/=2;padB/=2;
 F*=.5f;mid*=.5f;hor*=.5f;
 stickX*=.5f;stickY*=.5f;downX*=.5f;downY*=.5f;
 labels();
 stickX*=2;stickY*=2;downX*=2;downY*=2;
 F*=2;mid*=2;hor*=2;
 W=w;H=h;padL=l;padT=t;padR=r;padB=b;uiFactor=1;
}

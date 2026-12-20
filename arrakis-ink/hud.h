static const U ivory=0xffe9cc,coal=0x201619;
static char textBuf[128];static int indexBuf;
static void put(const char*s){
 while(*s&&indexBuf<120)textBuf[indexBuf++]=*s++;
 textBuf[indexBuf]=0;
}
static void num(int val){
 if(val>9)num(val/10);
 textBuf[indexBuf++]='0'+val%10;textBuf[indexBuf]=0;
}
static char* format(const char*s,int n,const char*t){
 indexBuf=0;put(s);num(n);put(t);return textBuf;
}
#include "inscription.h"
static void wash(U c,float op){int a=256*sat(op);loop(i,W*H)page[i]=over(page[i],c,a);}
static int noHud,hover=-1,saveSize;
#include "menu.h"
// Measure the actual sky or land behind a label. Select warm bone or
// brown-black ink with hysteresis so lettering survives changes in elevation.
static float readings[8];static int bright[8];
static U ink(int n,float cx,float cy,float w){
 float l=0;
 loop(j,3)loop(i,13){
  int x=bounded(cx+w*(i/12.f-.5f),0,W-1),y=bounded(cy+unit*12*(j-1),0,H-1);
  U p=page[y*W+x];l+=.34f*((p>>16)&255)+.56f*((p>>8)&255)+.10f*(p&255);
 }
 readings[n]=mix(readings[n],l/39,readings[n]&&!webTurns?.72f:1);
 bright[n]=readings[n]>(webTurns?139:bright[n]?116:136);
 return bright[n]?coal:ivory;
}
static void metres(double v){
 if(v<1.e9){num((int)v);return;}
 int exponent=0;
 while(v>=10){exponent++;v*=.1;}
 num((int)v);put(".");num((int)(v*10)%10);put("E");num(exponent);
}
static void decimal(double v){
 if(v>=100000){metres(v);return;}
 int n=(int)(v*10+.5f);
 num(n/10);put(".");num(n%10);
}
static void bearing(V to,const char*what,int isWorm,float size){
 float a=angle(arc(to.x,to.z)-heading);
 indexBuf=0;if(a<-.066f)put(a<-.82f?"<<   ":"<   ");
 if(isWorm){metres(size);put(" M  ");}
 put(what);put("    ");num((int)len(to));put(" M");
 if(a>.066f)put(a>.82f?"   >>":"   >");
}
// All marks are white at display resolution, including the charging arc.
// Coverage is evaluated at pixel centres to retain fine edges on mobile.
static void whiteMark(int i,int j,float coverage){
 U *dst=&page[j*W+i];*dst=blend(*dst,0xffffff,sat(coverage));
}
static void thumbRing(float x,float y,float r,float weight,float opacity,float sweep){
 if(opacity<.004f||r<=0||sweep<=0)return;
 float reach=r+weight*.5f+1;
 int x0=max(0,fl(x-reach)),x1=min(W-1,x+reach),y0=max(0,fl(y-reach)),y1=min(H-1,y+reach);
 float bound=cs(PI*sweep);
 for(int j=y0;j<=y1;j++)for(int i=x0;i<=x1;i++){
  float a=i+.5f-x,b=j+.5f-y,d=root(a*a+b*b);
  float cover=weight*.5f+.5f-absf(d-r);
  if(cover<=0)continue;
  if(sweep<1)cover=min(cover,.5f-b-bound*d);
  if(cover>0)whiteMark(i,j,sat(cover)*opacity);
 }
}
static void thumbLine(float x,float y,float a,float b,float w,float opacity){
 float r=w*.5f;
 int x0=max(0,fl(x+min(0,a)-r-1)),x1=min(W-1,x+max(0,a)+r+1);
 int y0=max(0,fl(y+min(0,b)-r-1)),y1=min(H-1,y+max(0,b)+r+1);
 float inv=1/max(.0001f,a*a+b*b);
 for(int j=y0;j<=y1;j++)for(int i=x0;i<=x1;i++){
  float dx=i+.5f-x,dy=j+.5f-y,t=sat((dx*a+dy*b)*inv);
  float c=r+.5f-root(sq(dx-t*a)+sq(dy-t*b));
  if(c>0)whiteMark(i,j,sat(c)*opacity);
 }
}
static void thumbArrow(float x,float y,float dx,float dy,float u,float active,float alpha){
 float len=(9.1f+1.4f*active)*u,half=(10+1.45f*active)*u;
 float w=(2.7f+.72f*active)*u;
 for(int s=-1;s<=1;s+=2)
  thumbLine(x,y,-dx*len+dy*half*s,-dy*len+dx*half*s,w,alpha);
}
static void thumbstick(void){
 if(!touch||webTurns||mode!=PLAY||noHud||dying>0||scene.type)return;
 float u=min(min(W,H)/360.f,H/548.f);
 float x=CX,y=H-min(H*.226f,141*u);
 float t=gesture.clock;
 int demo=!gesture.user&&!pressed&&t<5.4f&&!rideScene();
 float dx=gesture.x,dy=gesture.y;
 if(rideScene()&&!pressed){dx=dy=0;}
 float hold=gesture.press;
 float k=demo?1-ramp(4.87f,5.4f,t):hold;
 float alpha=(.74f+.26f*k)*(reduced?1:ramp(.06f,.36f,elapsed));
 float b=sat(dy);
 if(reduced&&demo){dx=dy=0;hold=0;}
 float bx=x+dx*56*u,by=y+dy*46*u;
 float r=(18+3*hold)*u;
 float ring=gesture.ring;
 if((reduced&&demo)||(rideScene()&&!pressed))ring=0;
 // Keep the horizontal pair alongside the indicator when diving so
 // steering still reads as available while the worm is underground.
 float row=y+max(0,dy)*46*u;
 for(int s=-1;s<=1;s+=2){
  float act=sat(s*gesture.x);
  float edge=(89+(reduced?0:act*7))*u;
  thumbArrow(x+s*edge,row,s,0,u,act,alpha*(.88f+.12f*act-.39f*sat(-s*gesture.x)));
 }
 thumbArrow(x+dx*56*u,y+(80+(reduced?0:7*b))*u,0,1,u,b,alpha*(.87f+.13f*b));
 // Fine guide and hollow origin remain behind a moving thumb.
 float dist=root(sq(bx-x)+sq(by-y));
 float move=ramp(3*u,36*u,dist);
 if(move>0){
  thumbLine(x,y,bx-x,by-y,2.5f*u,move*.44f*alpha);
  thumbRing(x,y,6*u,1.85f*u,move*.73f*alpha,1);
 }
 thumbRing(bx,by,r,2.25f*u,alpha*(1-.58f*ring),1);
 thumbRing(bx,by,r,3.6f*u,alpha,ring);
 float core=(10.4f+2*hold+2.7f*ring)*u;
 thumbRing(bx,by,core*.5f,core,alpha,1);
 if(gesture.release>0&&!reduced){
  float f=1-gesture.release/.43f;
  thumbRing(x+gesture.originX*56*u,y+gesture.originY*46*u,(21+21*ease(f))*u,2.6f*u,.8f*(1-f),1);
 }
}
#include "tracker.h"
static void ridingPrompts(float top,float u,float s,U c){
 Ride*r=&ride;
 float t=r->phase;
 int mount=r->mode==VAULT,toss=r->mode==FLUNG;
 float alpha=mount?ramp(.29f,.65f,t):toss?ramp(1.59f,.92f,t):1;
 float impulse=reduced?0:r->hit;
 const char*name=toss?"RIDER THROWN":"FREMEN RIDER";
 float line=max(14,34*u);
 label(CX,top-impulse*2*u,s*(1.14f+impulse*.1f),2.28f*u,name,0,1,alpha,c);
 if(!toss){
  float fade=mount?ramp(1.1f,jumpTime,t):1;
  const char*hint=webTurns?(r->effort>.16f?"STEER LEFT AND RIGHT":"DIVE TO SHAKE FREE"):
    r->effort>.16f?(touch?"ROCK LEFT AND RIGHT":"ALTERNATE A AND D"):
    touch?"PULL DOWN TO SHAKE FREE":"HOLD SPACE TO SHAKE FREE";
  label(CX,top+line,s*.91f,1.69f*u,hint,0,1,fade,c);
  // Twelve brush ticks wear away with the rider's remaining grip.
  float sep=12*u,y=top+line*1.95f;
  loop(i,12){
   float strain=sat((1-r->slip)*12-i);
   float h=(8+4*rand01(i+16)+strain*impulse*4)*u;
   float x=CX+(i-5.5f)*sep;
   stroke(x-.16f*h,y+h*.5f,h*.32f,-h,max(.81f,1.87f*u),c,fade*(.19f+.81f*strain),2843+13*i);
  }
 }
 thumbstick();
}
static void hud(void){
 float u=wide?unit:W/680.f;
 if(mode==COVER){
  float x=wide?.24f*W:CX;
  float y=wide?.14f*H:.127f*H;
  float tracking=(wide?.0094f:.0188f)*W;
  float px=titleHeight();
  label(x,y,px,tracking,"ARRAKIS",1,1,1,lead);
  float cap=min(uiSize()*10.8f,H*.021f);
  label(x,editionY(),cap,cap*.37f,"INK",0,1,.87f,lead);
  primaryText();
  return;
 }
 if(mode==LOST){
  wash(blend(lead,0x170e0c,.53f),.67f);
  label(CX,H*.32f,67*u,7*u,"DEVOURED",1,1,1,ivory);
  indexBuf=0;metres(worms[slayer].size);put(" M SANDWORM     /     ");decimal(mass);put(" M AT THE END");
  label(CX,H*.432f,19*u,1.92f*u,textBuf,0,1,1,ivory);
  indexBuf=0;num(total());put(" EATEN     /     ");num((int)distRun);put(" M TRAVELLED");
  label(CX,H*.51f,17*u,1.6f*u,textBuf,0,1,.88f,ivory);
  if(!webTurns)seal(REPLAY,"NEW HUNT");
  return;
 }
 if(webTurns&&mode==CONFIRM){
  wash(blend(lead,0x170e0c,.53f),.68f);
  label(CX,H*.45f,61*u,4*u,"NEW HUNT?",1,1,1,ivory);
  label(CX,H*.55f,26*u,1.2f*u,"CURRENT PROGRESS WILL BE LOST",0,1,1,ivory);return;
 }
 if(mode>=PAUSE){menu();return;}
 if(noHud||scene.type||dying>0||(!reduced&&intro<.07f))return;
 float edge=wide?38*u:W*.057f,base=wide?47*u:W*.102f;
 if(!wide)u=W/642.f;
 float small=max(10.8f,(wide?18.0f:22.5f)*u);
 U l=ink(0,edge+74*u,base+12*u,151*u);
 indexBuf=0;decimal(shownSize);put(" M");
 label(edge,base,(28+2.5f*chew)*u,1.27f*u,textBuf,0,0,1,l);
 const char*next=level==1?"HARVESTERS AT 68 M":level==2?"HEAVIES AT 116 M":level==3?"ELDER AT 195 M":"ELDER";
 if(level>=4){indexBuf=0;put("NEXT  ");metres(milestone(mass));put(" M");next=textBuf;}
 label(edge,base+35*u,small*.9f,1.38f*u,next,0,0,.98f,ink(6,edge+77*u,base+35*u,154*u));
 if(!webTurns)label(W-edge,base,28*u,2*u,"II",0,2,1,ink(1,W-edge,base,42*u));
 float top=wide?base+8*u:base+108*u;
 U c=ink(2,CX,top,254*u);
 if(rideScene()){ridingPrompts(top,u,small,c);return;}
 int lure=ride.mode==THUMPING&&ride.distance<68+2*girth&&dot(sub(ride.point,head),dir(heading))>-.26f*ride.distance;
 // Keep a close catch in sight before calling out a more distant lure.
 if(lure&&target>=0&&ride.distance>25){
  V delta=sub(folk[target].p,head);
  if(dot(delta,dir(heading))>0&&len(delta)<ride.distance*.72f)lure=0;
 }
 int danger=threat>=0&&dive<.65f;
 if(danger){
  Rival*r=worms+threat;
  bearing(sub(r->p,head),"WORM",1,r->size);
  float beat=.5f+.5f*sn(now*8.21f);
  label(CX,top,small*1.08f,1.91f*u,textBuf,0,1,1,c);
  label(CX,top+32*u,small*.91f,2.3f*u,webTurns?"DIVE TO EVADE":touch?"PULL DOWN TO EVADE":"HOLD SPACE TO EVADE",0,1,.78f+.22f*beat,c);
 }else if(lure&&banner<=0){
  bearing(sub(ride.point,head),"THUMPER",0,0);
  float beat=reduced?0:ramp(.42f,0,ride.beat);
  label(CX,top,small*(1+.09f*beat),u*(2+1.27f*beat),textBuf,0,1,.96f,c);
  trackLabel(top+max(36*u,small*1.6f),small,u,0);
 }else if(warning>0){
  label(CX,top,small,1.8f*u,format("NEEDS ",limit[nextStage]," M"),0,1,ramp(0,.26f,warning),c);
 }else if(banner<=0){
  float range=target<0?1e5f:len(sub(folk[target].p,head));
  int wormFirst=quarry>=0&&len(sub(worms[quarry].p,head))<range*1.25f;
  if(wormFirst)
   bearing(sub(worms[quarry].p,head),"WORM",1,worms[quarry].size);
  else if(target>=0)bearing(sub(folk[target].p,head),kind[folk[target].type],0,0);
  else textBuf[0]=0;
  int same=!wormFirst&&(target<0||rigPulse.i==target);
  if(!same)label(CX,top,small*.97f,1.71f*u,textBuf,0,1,.94f,c);
  trackLabel(same?top:top+max(36*u,small*1.6f),small,u,same);
 }
 if(!danger&&warning<=0&&banner<=0&&rigPulse.i>=0&&rigPulse.audible&&rigPulse.distance<92&&till<=0&&dive>.42f){
  float y=H*(wide?.354f:.248f);
  U dye=ink(3,CX,y,215*u)==coal?0x85390f:0xffd092;
  label(CX,y,small*.87f,2.36f*u,"SPICE SCENT",0,1,.95f*rigPulse.scent*ramp(.42f,.88f,dive),dye);
 }
 if(banner>0){
  float a=3.12f-banner,k=1-sq(1-ramp(0,.89f,a)),t=ramp(0,.29f,a)*ramp(0,.58f,banner);
  float y=H*(wide?(danger?.307f:.217f):.307f)+(1-k)*24*u;
  float px=(42+8*k)*u;
  U color=ink(3,CX,y,365*u);
  const char*name=level==2?"HARVESTERS":level==3?"HEAVY HARVESTERS":"ELDER";
  if(level==4&&mass>=250){indexBuf=0;metres(milestone(mass)*.5);put(" M");name=textBuf;}
  label(CX,y,px,(1+4.6f*k+1.57f*a)*u,name,1,1,t,color);
  if(level==4){indexBuf=0;put("NEXT  ");metres(milestone(mass));put(" M");}
  else format("",(int)limit[level+2]," M     /     NEW PREY");
  label(CX,y+51*u,small*.91f,(1.7f+.46f*a)*u,textBuf,0,1,t*ramp(.15f,.57f,a),color);
 }
 if(till>0){
  float k=ramp(1.46f,1.07f,till),t=ramp(0,.49f,till);
  // Keep the catch label off the worm's crest on a tall touch display.
  float lane=touch&&!wide?(banner>0?.438f:.326f):(wide?.542f:.512f);
  float y=lane*H-(k*27+(1.46f-till)*9)*u;
  indexBuf=0;put("+");decimal(lastMass);put(" M");
  U hit=ink(4,CX,y,119*u);
  label(CX,y,(26+9*(1-k))*u,1.64f*u,textBuf,0,1,t,hit);
  indexBuf=0;put(kind[recent]);if(chain>1){put("    ");num(chain);put("X");}
  label(CX,y+32*u,small*.85f,1.7f*u,textBuf,0,1,t,hit);
 }
 if(webTurns){
  if(diving)label(CX,H-39*u,small,1.64f*u,"TAP BREACH TO SURFACE",0,1,1,ink(5,CX,H-39*u,288*u));
  return;
 }
 thumbstick();
 if(touch)return;
 float bottom=H-42*u;
 U help=ink(5,CX,bottom,283*u);
 if(diving)label(CX,bottom,small,2.12f*u,charge>.95f?"RELEASE TO BREACH":"DIVING",0,1,1,help);
 else if(elapsed<4.1f)label(CX,bottom,small,1.69f*u,"A D   STEER      W S   SPEED",0,1,ramp(4.1f,3.4f,elapsed),help);
 else if(!learned&&elapsed<13)label(CX,bottom,small,1.39f*u,"HOLD SPACE TO DIVE   /   RELEASE TO BREACH",0,1,ramp(5.5f,6.1f,elapsed)*ramp(13,12.4f,elapsed),help);
}

void studioLabels(void){studioFace=1;}
static void violetText(void){
 if(!studioFace||mode==PLAY||mode==CONFIRM)return;
 U c=mode==COVER?coal:ivory;
 inscription(W*.0556f,H*.0336f,W*.037f,W*.0032f,"HOME",0,0,1,c,W*.182f);

}

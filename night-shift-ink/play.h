enum {RUN,PAUSE,DOWN,UP,WIN};
enum {FOOT,STEP,TAKE,SHOT,NOTICE,DING,OUCH,BEEP,SLIDE,FINISH,GRAB,THUD,HAUL,SWISH,CLOTH,SCUFF,TRAILING,DOOR_OPEN,LATCH};
static void sound(int id,float volume);
static void silence(void);
typedef struct{
 V p,route[10],next;
 float ang,pace,gait,idle,awareness,burst,hit,fall,tilt,lean,wait,lost,turn,floaty,signal;
 int count,way,dead,awake,kind,back,motion;
} Actor;
static void footstep(Actor*g,int foot,float run);
static void landingSound(Actor*g);
static void airStroke(float lead);
static Actor people[12];
#define me people[0]
static int total,mode,hp,mark,downed,alarms,attempts,prevDown,prevAlarms,quiet,firstTap,tracked,touching;
// The checkpoint captures the count on arrival. Extra kills add to the
// contract total without carrying over as credit toward the next lift.
enum {LIFT_QUOTA=2};
static int killsNeeded(void){
 if(mark)return !people[mark].dead;
 int left=LIFT_QUOTA-(downed-prevDown);
 return left>0?left:0;
}
static int liftReady(void){return !mark&&!killsNeeded();}
static float lastTime,elapsed,chapter,hit,flash,shake,impact,timer,transition,cooldown,tapTime,zoomAim,entry,panX,panY,hush,orderAge,holdAge,dragx,dragy,dragTime;
static V focus,goal,aim,dragstart;
#define TAP_TIME .55f
static int mute,steering;
// Number of logical render pixels per touch point. Browser zoom and
// render density can change without altering how a thumb tap behaves.
static float pointScale=1;
static float portraitBias(void){return sm((1.16f-W/(float)H)*2.5f);}
static float fromX,fromY;
static const float coneSlope=.379f;
static float torchDrift(Actor *g){
 return sn(g->idle*1.9f)*.013f+.021f*sat(g->pace/.85f)*sn(g->gait*PI);
}
// The light starts at the hand. Include the leading edge of the suit, and
// share the beam's sway with the simulation even on frames we don't draw.
static int inBeam(Actor *g,V p){
 V v=dir(g->ang),w=sub(p,g->p);
 float d=dot(w,v)-.638f;
 float across=dot(w,perp(v))-.023f-d*torchDrift(g);
 // Require the brighter part inside the feathered perimeter.
 return d>0&&absf(across)<.16f+.92f*coneSlope*d;
}
static float reach(void){return 5.48f+.19f*level;}
typedef struct{V from,to;float time;} Trail;
static Trail bullet[8];
static int nshot;
static int freeAt(V p,float rad){
 if(p.x<rad||p.z<rad||p.x>spanX-rad||p.z>spanZ-rad)return 0;
 for(int i=0;i<nr;i++){Rect r=obs[i];if(p.x>r.l-rad&&p.x<r.r+rad&&p.z>r.t-rad&&p.z<r.b+rad)return 0;}
 return 1;
}
// Intersection over a finite segment, shared by movement and flashlight shadows.
static float cast(V a,V u,float length,float rad,int vision){
 if(vision){
  for(int i=0;i<countDoors;i++){
   Door d=doors[i];if(d.move>.8f)continue;
   float delta=d.side?u.x:u.z;
   if(absf(delta)<.0001f)continue;
   float t=(d.side?d.pos.x-a.x:d.pos.z-a.z)/delta;
   if(t>0&&t<length){
    float u0=d.side?a.z+u.z*t-d.pos.z:a.x+u.x*t-d.pos.x;
    if(u0>-.9f+1.8f*sm(d.move)&&u0<.96f)length=t;
   }
  }
 }
 float invx=absf(u.x)<.000001f?1e8f:1/u.x,invz=absf(u.z)<.000001f?1e8f:1/u.z;
 for(int i=0;i<nr;i++){
  Rect r=obs[i];if(vision&&!r.solid)continue;
  float x1=(r.l-rad-a.x)*invx,x2=(r.r+rad-a.x)*invx;
  float z1=(r.t-rad-a.z)*invz,z2=(r.b+rad-a.z)*invz;
  float t=max(min(x1,x2),min(z1,z2)),b=min(max(x1,x2),max(z1,z2));
  if(t<=b&&b>=0&&t<length)length=max(t,0);
 }
 return length;
}
static int clear(V a,V b,float rad,int vision){return cast(a,sub(b,a),1,rad,vision)>.9999f;}
#define BODY .235f
#define NODES 580
static V nodes[NODES],steps[NODES];static int numNodes,path;
static uint8_t graph[NODES][NODES],connected[NODES];
static void navigation(void){
 numNodes=0;
 for(int i=0;i<nr;i++)for(int k=0;k<4;k++){
  Rect r=obs[i];V p=P(k&1?r.l-.271f:r.r+.271f,k&2?r.t-.271f:r.b+.271f);
  if(!freeAt(p,.24f))continue;
  for(int j=0;j<numNodes;j++)graph[j][numNodes]=graph[numNodes][j]=clear(p,nodes[j],BODY,0);
  nodes[numNodes++]=p;
 }
 int q[NODES],head=0,tail=0;
 for(int i=0;i<numNodes;i++){
  connected[i]=clear(spawn,nodes[i],BODY,0);
  if(connected[i])q[tail++]=i;
 }
 while(head<tail){
  int j=q[head++];
  for(int i=0;i<numNodes;i++)if(!connected[i]&&graph[j][i]){
   connected[i]=1;q[tail++]=i;
  }
 }
}
static int reachable(V v){
 if(!freeAt(v,.244f))return 0;
 if(clear(v,spawn,BODY,0))return 1;
 for(int i=0;i<numNodes;i++)if(connected[i]&&clear(v,nodes[i],BODY,0))return 1;
 return 0;
}
static int plan(V p){
 V start=me.p;float best=1e6f;V snap=start;
 p.x=clamp(p.x,.29f,spanX-.29f);p.z=clamp(p.z,.29f,spanZ-.29f);
 if(!reachable(p)){
  for(int i=1;i<=53&&i*.095f<=best;i++)for(int k=0;k<28;k++){
   V v=add(p,mul(dir(k*TAU/28),i*.095f));
   if(reachable(v)){
    float d=dist(v,p)+dist(v,start)*.041f;
    if(d<best){snap=v;best=d;}
   }

  }
  p=snap;
 }
 goal=p;path=0;steps[path++]=p;
 if(clear(start,p,BODY,0))return 1;
 float cost[NODES];int via[NODES];uint8_t used[NODES]={0};
 for(int i=0;i<numNodes;i++){cost[i]=clear(start,nodes[i],BODY,0)?dist(start,nodes[i]):1e6f;via[i]=-1;}
 int last=-1;
 for(int k=0;k<numNodes;k++){
  int j=-1;float d=1e6f;
  for(int i=0;i<numNodes;i++)if(!used[i]&&cost[i]<1e5f){
   float a=cost[i]+dist(nodes[i],p);if(a<d){d=a;j=i;}
  }
  if(j<0)break;
  if(clear(nodes[j],p,BODY,0)){last=j;break;}
  used[j]=1;
  for(int i=0;i<numNodes;i++)if(!used[i]&&graph[i][j]){
   float a=cost[j]+dist(nodes[i],nodes[j]);
   if(a<cost[i]){cost[i]=a;via[i]=j;}
  }
 }
 if(last<0){path=0;goal=start;return 0;}
 while(last>=0&&path<NODES){steps[path++]=nodes[last];last=via[last];}return 1;
}
static void guard(V a,V b,V c,float pause){
 Actor*g=people+total++;
 g->p=a;g->route[0]=a;g->route[1]=b;g->route[2]=c;g->count=dist(c,a)<.05f?2:3;g->way=1;
 g->kind=1;g->ang=angle(sub(b,a));g->wait=pause;
}
#include "effects.h"
static int victim,arriving,selectedOnContact;static float action,drop,openGate,sideSign,stun;static V stagger;static float hitPace,hitStep;
#define AUTO_REACH 1.22f
#define STUN_TIME .248f
static float stepIn,contactAge;
static V viewKick;
static V grabbed,grabber,pairPos,liftStart,liftFrom;
static float starting,enemyStart,pairAngle;
static void patrol(float a,float b,float c,float d,float pause){guard(P(a,b),P(c,d),P(a,b),pause);}
#include "patrols.h"
static void reset(int floor,int fresh){
 if(fresh){build(floor);navigation();}
 if(fresh){prevDown=downed;prevAlarms=alarms;lastTime=elapsed;}
 else{downed=prevDown;alarms=prevAlarms;elapsed=lastTime;}
 cursor=victim=arriving=selectedOnContact=0;
 viewKick=P(0,0);stepIn=contactAge=action=stun=drop=openGate=0;zoom=lens;stagger=P(0,0);sideSign=0;
 memset(bits,0,sizeof bits);memset(people,0,sizeof people);memset(bullet,0,sizeof bullet);
 for(int i=0;i<countDoors;i++)doors[i].wait=doors[i].move=0;
 total=1;mark=0;me.p=focus=goal=spawn;me.ang=floor?PI/2:-1.88f;
 positionPatrols(floor);
 for(int i=0;i<total;i++){
  Actor*g=people+i;g->idle=i*1.44f;g->turn=1;g->gait=i*.27f;
 }
 cx=sx(spawn.x,spawn.z)+(floor?-.39f:-.08f+portraitBias()*1.04f);
 cy=sy(spawn.x,0,spawn.z)+(floor?.08f:-1.26f-portraitBias()*1.71f);
 hp=3;mode=RUN;path=firstTap=tracked=touching=0;entry=1;timer=transition=chapter=hit=flash=shake=impact=cooldown=tapTime=panX=panY=hush=0;
}
static void newGame(void){elapsed=0;downed=alarms=attempts=0;reset(0,1);}
static void turnTo(Actor*g,float a,float rate,float dt){
 float e=wrap(a-g->ang);g->lean=mix(g->lean,clamp(e,-1,1),min(1,dt*9));
 g->ang=wrap(g->ang+clamp(e*min(1,dt*16),-rate*dt,rate*dt));
}
static void walk(Actor*g,V old,float dt){
 V v=sub(g->p,old);float d=len(v),speed=d/dt;
 float run=sat((speed-1.68f)*.72f),strideLength=mix(.755f,1.235f,run);
 float prev=g->gait;
 g->gait+=d/strideLength;g->idle+=dt;g->pace=mix(g->pace,speed,1-1/(1+dt*21));
 // The heel settles just after the cycle begins when walking, earlier in a run.
 float settle=.986f+run*.169f;
 if((int)(g->gait+settle)!=(int)(prev+settle)&&!victim&&!g->dead&&speed>.41f){
  footstep(g,(int)(g->gait+settle)&1,run);
 }
}
#include "action.h"
static void liftTick(float dt){
 float t=timer*1.43f;float x=liftStart.x;dt*=1.43f;
 float enter=ease(t,0,.874f),leave=ease(t,2.84f,3.73f);
 V old=me.p;me.p=lerp2(liftFrom,P(x,1.27f),enter-leave);
 turnTo(&me,t<1.36f?-PI*.5f:PI*.5f,8,dt);walk(&me,old,dt);
 openGate=1-ease(t,.81f,1.23f)+ease(t,2.48f,2.9f);
 drop=ease(t,1.08f,1.58f)-ease(t,2.17f,2.61f);
 float u=ease(t,0,1.32f)-ease(t,2.52f,3.74f);
 zoom=lens;
 cx=mix(fromX,sx(x,1.36f),u);cy=mix(fromY,sy(x,.74f,1.36f),u)-drop*.145f*sn(4.21f*(t-1.16f));
 if(t>=1.12f&&t-dt<1.12f)sound(HAUL,.83f);
 if(t>=1.89f&&!arriving){
  Actor keep=me;float c=cx,d=cy,z=zoom;reset(level+1,1);
  mode=UP;arriving=1;liftFrom=spawn;drop=1;entry=0;timer=t/1.43f;me=keep;

  fromX=cx;fromY=cy;cx=c;cy=d;zoom=z;
 }
 if(t>=2.45f&&t-dt<2.45f){sound(DING,.61f);sound(SLIDE,.53f);}
 if(t>=3.73f){mode=RUN;timer=0;firstTap=0;arriving=0;openGate=0;zoom=lens;me.p=spawn;}
}
static void shoot(Actor*g){
 g->burst=.763f;g->hit=.19f;
 V u=unit(sub(me.p,g->p));bullet[(nshot++)%8]=(Trail){add(g->p,mul(u,.7f)),me.p,.108f};
 shake=.105f;flash=.096f;sound(SHOT,.95f);
 if(hush<=0){
  hp--;hitPace=me.pace;hitStep=dot(u,perp(dir(me.ang)))<0?-1:1;hit=.44f;hush=.49f;
  // The paired animation already owns both roots. Never save a shove
  // until the end of that animation, when the player may be moving again.
  stun=victim?0:STUN_TIME;stagger=u;impact=.089f;
  shake=.14f;sound(OUCH,.94f);
  bleed(add(me.p,mul(u,.104f)),1.1f,u,9);
  if(!hp){victim=tracked=0;mode=DOWN;me.dead=1;me.tilt=angle(u);timer=0;impact=.102f;touching=0;attempts++;}
 }
}
// Give the whole silhouette a finger-sized hit area. In groups, favour
// the closest body and use depth only to break visually identical hits.
static int targetAt(float x,float y){
 int lock=0;
 float radius=max(23*pointScale,zoom*.51f),best=1e8f;
 for(int i=1;i<total;i++)if(!people[i].dead&&i!=victim){
  V v=people[i].p;
  float ax=px(v),top=py(v,1.78f),foot=py(v,0);
  if(ax+zoom*.27f<0||ax-zoom*.27f>=W||foot<0||top>=H)continue;
  float dx=x-ax,dy=max(0,max(top-y,y-foot));
  if(sq(dx)+sq(dy*1.28f)>sq(radius))continue;
  float mid=y-(foot+top)*.5f;
  float cost=sq(dx)+sq(dy*1.47f)+.051f*sq(mid)-foot*.002f;
  if(cost<best){best=cost;lock=i;}
 }
 return lock;
}
static void order(float x,float y,int drag){
 // Map to the most recent displayed view, including the hit impulse.
 x+=viewKick.x*zoom;y+=viewKick.z*zoom;
 V p=inverse(cx+(x-W*.5f)/zoom,cy+(y-H*.5f)/zoom,0);
 int lock=drag?0:targetAt(x,y);
 // A second tap on the same actor during contact should not become
 // a floor order behind them. Another live actor can still be queued.
 if(victim&&!lock&&!drag){
  V held=people[victim].p;
  if(absf(x-px(held))<max(19*pointScale,.36f*zoom)&&
     absf(y-py(held,.86f))<.77f*zoom+9*pointScale){touching=0;return;}
 }
 // Keep the ripple at the point of contact even if the path ends short.
 // Steering changes the path without retriggering the press animation.
 if(!drag){
  tapTime=lock?0:TAP_TIME;
  if(!lock)aim=p;
 }
 if(lock)p=people[lock].p;
 int gate=!mark&&!drag&&!lock&&absf(px(P(exitPt.x,2.33f))-x)<zoom*1.2f&&absf(py(P(exitPt.x,2.33f),1.14f)-y)<zoom*1.35f;
 if(gate)p=exitPt;
 selectedOnContact=0;
 tracked=lock;
 if(!lock&&dist(p,me.p)<.33f){path=0;goal=me.p;}else plan(p);
 if(!drag)sound(BEEP,lock?.241f:.135f);
 orderAge=0;firstTap=1;
}
static void input(int kind,float x,float y);
// Commit once, before any patrol can act. Ground movement uses the nearest
// reachable actor. A specific tap reserves the approach for that actor.
static int nearbyActor(void){
 if(!firstTap||victim||cooldown>0||mode!=RUN)return 0;
 int best=0;float range2=sq(AUTO_REACH);
 for(int i=1;i<total;i++){
  Actor *g=people+i;
  if(g->dead||(tracked&&tracked!=i))continue;
  V delta=sub(g->p,me.p);float d2=dot(delta,delta);
  if(d2>range2||!clear(me.p,g->p,BODY,0)||!clear(me.p,g->p,0,1))continue;
  best=i;range2=d2;
 }
 return best;
}
static void tick(float dt){
 if(mode==PAUSE)return;
 clocktime+=dt;timer+=dt;
 if(mode==UP){liftTick(dt);return;}
 if(mode==RUN&&touching&&!victim){
  holdAge+=dt;dragTime-=dt;
  // A tap locks immediately. Only a deliberate swipe takes over.
  if(!steering&&holdAge>.105f&&dist(P(dragx,dragy),dragstart)>(tracked?30:11)*pointScale)steering=1;
  if(steering&&dragTime<=0){
   order(dragx,dragy,1);dragTime=.049f;
  }
 }
 entry=max(0,entry-dt*1.75f);tapTime=max(0,tapTime-dt);hit=max(0,hit-dt);hush=max(0,hush-dt);
 if(hit==0)stagger=P(0,0);
 flash=max(0,flash-dt);shake*=max(0,1-dt*15);orderAge+=dt;
 for(int i=0;i<8;i++)bullet[i].time=max(0,bullet[i].time-dt);
 if(impact>0){impact-=dt;dt*=.13f;}
 if(mode==RUN){chapter+=dt;if(firstTap)elapsed+=dt;}
 if(mode==WIN||mode==DOWN)dt*=timer<1.3f?.69f:0;
 if(dt<=0)return;
 particles(dt);
 for(int i=0;i<total;i++){
  Actor*g=people+i;g->hit=max(0,g->hit-dt);g->signal=max(0,g->signal-dt);
  if(g->dead){
   float old=g->fall;
   float rate=score[g->motion].dropRate;
   if(i==victim&&i)rate=mix(.145f,rate,ease(action,beat.letGo-.119f,beat.letGo+.014f));
   g->fall=sat(g->fall+dt*rate);
   if(old<.79f&&g->fall>=.79f){
    landingSound(g);shake=.032f;pool(add(g->p,mul(dir(g->tilt),.94f)));
   }
  }
 }
 if(mode==RUN){
  for(int i=0;i<countDoors;i++){
   Door*d=doors+i;float gap=dist(me.p,d->pos);
   for(int k=1;k<total;k++)if(!people[k].dead)gap=min(gap,dist(people[k].p,d->pos)+.58f);
   if(gap<2.03f){
    if(d->move==0&&dist(me.p,d->pos)<4.5f)sound(DOOR_OPEN,.29f*ease(dist(me.p,d->pos),4.6f,.9f));
    d->wait=1.03f;
   }else d->wait-=dt;
   float prior=d->move;
   d->move=sat(d->move+dt*(d->wait>0?3.17f:-1.47f));
   if(prior>0&&!d->move&&dist(me.p,d->pos)<5)sound(LATCH,.26f*ease(dist(me.p,d->pos),5,1));
  }
  if(victim){
   sequence(dt);
  }else{
  V old=me.p;
  cooldown=max(0,cooldown-dt);
  if(tracked&&orderAge>.085f){
   V to=people[tracked].p;
   if(!path||dist(to,goal)>.065f){
    if(clear(me.p,to,BODY,0)){
     steps[0]=goal=to;path=1;
    }else plan(to);
   }
   orderAge=0;
  }
  int recoiling=stun>0;
  if(recoiling){
   me.lean*=max(0,1-15*dt);
   float t=stun;stun=max(0,stun-dt);
   V q=add(me.p,mul(stagger,dt*3.69f*sq(t/STUN_TIME)));
   if(freeAt(q,.241f)&&clear(me.p,q,BODY,0))me.p=q;
   if(!stun&&path)plan(goal);
  }else if(path&&cooldown<.24f){
   V v=sub(steps[path-1],me.p);float d=len(v);
   float speed=min(3.48f,me.pace+dt*48+.84f);
   if(path==1)speed=min(speed,.62f+root(d*29));
   if(d>.002f){turnTo(&me,angle(v),18,dt);me.p=add(me.p,mul(v,min(1,speed*dt/d)));}
   if(d<=speed*dt+.001f){me.p=steps[--path];}
  }else me.lean*=max(0,1-9*dt);
  walk(&me,recoiling?me.p:old,dt);
  }
  int near=nearbyActor();
  if(near)strike(near,people[near].kind==1&&inBeam(people+near,me.p));
  for(int i=1;i<total&&mode==RUN;i++){
   Actor*g=people+i;if(g->dead||i==victim)continue;
   V was=g->p;float distance=dist(g->p,me.p);
   int visible=distance<reach()&&clear(g->p,me.p,0,1);
   float facing=dot(dir(g->ang),unit(sub(me.p,g->p)));
   int spotted=firstTap&&g->kind==1&&visible&&inBeam(g,me.p);
   if(g->kind==2){
    V v=sub(g->route[g->way],g->p);float d=len(v);
    g->wait-=dt;
    if(d<.03f){g->way=1-g->way;g->wait=1.67f;}
    else if(g->wait>0)turnTo(g,-PI*.5f+.26f*cs(clocktime*1.4f),2.38f,dt);
    else{turnTo(g,angle(v),4,dt);if(dot(dir(g->ang),unit(v))>.7f)g->p=add(g->p,mul(unit(v),dt*(alarms>prevAlarms?1.23f:.56f)));}
    exitPt=g->p;walk(g,was,dt);continue;
   }
   if(!g->awake){
    g->awareness=sat(g->awareness+dt*(spotted?3.25f:-2.64f));
    if(spotted){turnTo(g,angle(sub(me.p,g->p)),3.5f,dt);}
    else{
     V dest=g->route[g->way],v=sub(dest,g->p);float d=len(v);
     g->wait-=dt;
     if(g->wait<.69f){
      float a=angle(v);
      if(i==1&&absf(wrap(a-g->ang))>2.95f){
       float mid=level==1?0:-PI/2;
       turnTo(g,mid,3.15f,dt);
      }else turnTo(g,a,3.15f,dt);
     }
     else {g->ang+=.3f*sn(6*g->wait)*dt;g->lean*=max(0,1-12*dt);}
     if(g->wait<=0&&d>.012f&&dot(dir(g->ang),unit(v))>.77f){
      g->p=add(g->p,mul(v,min(1,dt*(.975f+.076f*level)/d)));
     }
     if(d<=.012f){g->way=(g->way+1)%g->count;g->wait=1.12f+.28f*sn(i*4.4f);}
    }
    if(g->awareness>=1){g->awake=1;g->signal=.24f;g->burst=.317f;g->lost=0;alarms++;sound(NOTICE,.8f);}
   }else{
    g->lost+=dt;g->burst-=dt;
    if(distance<reach()+1.8f&&clear(g->p,me.p,0,1)){
     g->lost=0;turnTo(g,angle(sub(me.p,g->p)),5.75f,dt);
     if(g->burst<=0&&facing>.86f)shoot(g);
    }
    if(g->lost>1.55f){g->awake=0;g->awareness=0;g->wait=.3f;}
   }
   walk(g,was,dt);
  }
  openGate=liftReady()?ease(dist(me.p,exitPt),3.41f,1.1f):0;
  if(liftReady()&&!victim&&!tracked&&mode==RUN&&dist(me.p,exitPt)<.58f&&clear(me.p,exitPt,0,1)){
   mode=UP;timer=0;touching=0;liftFrom=me.p;liftStart=exitPt;fromX=cx;fromY=cy;sound(SLIDE,.68f);
  }
 }
 zoom=lens;
 float tx=sx(me.p.x,me.p.z),ty=sy(me.p.x,0,me.p.z);
 float h=H/zoom,w=W/zoom;
 // Keep the player nearer the middle of the narrow axis so the building
 // centre doesn't draw the camera away from the ends of long passages.
 float portrait=portraitBias();
 tx=mix(tx,sx(spanX*.5f,spanZ*.5f),min(.23f,w*mix(.012f,.007f,portrait)));
 ty=mix(ty,sy(spanX*.5f,0,spanZ*.5f),min(.27f,h*.022f))-.73f;
 if(!level&&me.p.z>spanZ-1)ty-=sm((me.p.z-spanZ+1)*.5f)*1.04f;
 if(portrait){
  // Leave room at the short edges for both the agent and the first
  // patrol. Look into the building instead of across the roof boundary.
  float start=!level?1-ease(dist(me.p,spawn),.1f,2.78f):0;
  tx+=portrait*start*1.01f;
  float centre=sy(spanX*.5f,0,spanZ*.5f);
  ty+=portrait*clamp((centre-ty)*.27f,-1.85f,1.85f);
 }
 if(!victim&&path&&mode==RUN){V v=unit(sub(steps[path-1],me.p));tx+=sx(v.x,v.z)*.49f;ty+=sy(v.x,0,v.z)*.47f;}
 // Critically damped follow with a short look ahead in the direction of travel.
 float k=11.6f;
 float decay=1/(1+k*dt+.5f*sq(k*dt));
 float vx=panX+k*(cx-tx),vy=panY+k*(cy-ty);
 cx=tx+(cx-tx+vx*dt)*decay;cy=ty+(cy-ty+vy*dt)*decay;
 panX=(panX-k*vx*dt)*decay;panY=(panY-k*vy*dt)*decay;
 cx=clamp(cx,sx(spanX*.5f,spanZ*.5f)-MW*.5f/SC+w/2+.25f,sx(spanX*.5f,spanZ*.5f)+MW*.5f/SC-w/2-.25f);
 cy=clamp(cy,sy(spanX*.5f,0,spanZ*.5f)-MH*.5f/SC+h/2+.3f,sy(spanX*.5f,0,spanZ*.5f)+MH*.5f/SC-h/2-.3f);
}

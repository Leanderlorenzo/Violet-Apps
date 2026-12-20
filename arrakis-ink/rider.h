// The rider's boots and the ends of the lines are located on actual
// annuli. The saddle tips through the spiral as the worm tries to dive.
// A close lens on the narrow juvenile crest exaggerated the rider.
// Keep the boots on the same annulus and ease back to patrol scale
// during the landing, before control passes to the runner on foot.
static float youngMount(void){return ramp(radiusOf(70),radiusOf(20),girth);}
static float rideScale(void){
 float land=ride.mode==FLUNG?ramp(.55f*throwTime,throwTime,ride.phase):0;
 return factor(FREMEN)*(1-.36f*youngMount()*(1-land));
}
static V saddle(void){
 int ring=4,N=ringSides(0);
 Joint j=joint(.04f+ring*.244f,0);
 return shellPoint(j,ring,1,N/4,N,ringRadius(ring)*1.015f);
}
static V anchor(int m){
 int ring=1,N=ringSides(0);
 Joint j=joint(.04f+ring*.244f,0);
 float a=N*(.25f-m*(.92f-.18f*ride.slip)/TAU);
 int k=fl(a);
 float radius=ringRadius(ring)*1.015f;
 return between(shellPoint(j,ring,1,k,N,radius),shellPoint(j,ring,1,k+1,N,radius),a-k);
}
static V runnerPos(void){
 Ride*r=&ride;
 V q=saddle();
 if(r->mode==VAULT){
  float t=r->phase/jumpTime,s=ramp(.04f,.28f,t);
  V start=ground(along(r->runFrom,side(dir(heading)),-r->side*(1.31f+.24f*girth)*s));
  float a=sat((t-.24f)/.76f);
  // Wide, low step, then a fast spring and a taut pendulum swing.
  V p=between(start,q,a*(.31f+.69f*ease(a)));
  p.y=mix(start.y,q.y,a)+4*a*(1-a)*(1.94f+.55f*girth+.42f*max(0,girth-1.15f));
  p=along(p,side(dir(heading)),r->side*sn(a*PI)*(.73f+.16f*girth));
  p.y-=1.13f*ramp(.139f,0,t);
  return p;
 }
 if(r->mode==FLUNG&&r->impact){
  float elapsed=r->phase-kickTime;
  float t=sat(elapsed/r->airTime);
  if(t<1){
   V p=along(r->release,r->velocity,elapsed);
   p.y+=sq(t)*(r->contact.y-r->release.y-r->velocity.y*r->airTime);
   p.y=max(p.y,sand(p.x,p.z));
   return p;
  }
  float slide=sat((elapsed-r->airTime)/(throwTime-kickTime-r->airTime));
  return ground(between(r->contact,r->land,1-sq(1-slide)));
 }
 return r->mode==FLUNG?slipOff():q;
}
static void followRider(void){
 Ride*r=&ride;
 int jump=r->mode==VAULT,fall=r->mode==FLUNG;
 float t=jump?r->phase/jumpTime:fall?r->phase/throwTime:0;
 float giant=ramp(1.65f,8.5f,girth);
 float enter=jump?ramp(.01f,.49f-.127f*giant,t):1;
 float amount=enter*(fall?ramp(catchTime,1.31f,r->phase):1);
 if(amount<=0)return;
 // In close-up, run alongside the shell before easing back to the chase.
 // The yaw is photographic only. Steering stays in the player's frame.
 float modest=reduced?.22f:1;
 float orbit=jump?.38f+.76f*ramp(0,.71f,t)-.18f*ramp(.73f,1,t):
             fall?.45f+.62f*sn(PI*t):.43f+.51f*ramp(1.12f,0,r->phase)+.12f*sn(2.3f*r->phase);
 // A large worm can otherwise hide the entire run-up behind its crest.
 if(jump)orbit+=giant*(.67f*ramp(1,.29f,t)+.36f*sn(PI*t));
 float swing=fall?mix(r->exitAngle,-r->exitSide*.40f,ramp(.04f,.93f,t)):-r->side*orbit;
 float yaw=angle(huntYaw+modest*swing);
 V actor=runnerPos();
 float focus=jump?.71f+.17f*giant:fall?.75f+.12f*ramp(.38f,.81f,t):.75f;
 V aim=between(saddle(),actor,focus);
 aim=lift(aim,.76f*rideScale());
 float lens=min(.96f*H,1.04f*W);
 float drama=jump?sn(PI*t):fall?ramp(.79f,0,t):r->effort;
 float dist=(jump?5.1f+1.45f*(1-enter):fall?5.4f+.92f*ramp(.43f,1.75f,r->exitPhase)+1.52f*ramp(0,.73f,t):5.4f+.92f*ramp(.43f,1.75f,r->phase));
 // Track the performer more closely on the back of an elder.
 float extra=jump?ramp(.33f,1,t):fall?ramp(.49f,0,t):1;
 dist=(dist+1.54f*girth-giant*extra*.78f*girth)*(1.04f-.12f*drama*modest);
 if(!jump&&!fall)dist+=ramp(1,3,r->phase)*(1-r->effort)*(1.59f+girth);
 dist+=youngMount()*(jump?1.34f:1.84f);
 if(reduced)dist+=1.24f+.52f*girth;
 V eye0=along(aim,dir(yaw),-dist);
 eye0.y=mix(aim.y,saddle().y,.31f)+dist*(jump?.046f+.19f*ramp(.62f,1,t):fall?mix(.15f+.16f*ramp(.6f,2,r->exitPhase),.18f,ramp(.08f,.86f,t)):.15f+.16f*ramp(.6f,2,r->phase));
 eye0.y+=dist*giant*extra*(.30f+.43f*ramp(8,18,girth)+absf(r->roll)*.24f);
 eye0.y=max(eye0.y,sand(eye0.x,eye0.z)+.97f);
 // Allow a crest to pass beneath the flying camera without hiding the rider.
 for(int i=1;i<7;i++){
  float u=i*.125f;V pt=between(eye0,aim,u);
  eye0.y+=max(0,sand(pt.x,pt.z)+.34f-pt.y)/(1-u);
 }
 float zAim=H*(jump?.535f:fall?.484f:.528f)+lens*(aim.y-eye0.y)/dist;
 zAim+=modest*H*(.012f*r->hit*sn(64*r->phase)+.009f*r->effort*cs(2*r->gait));
 float a=amount;
 // Avoid interpolating straight through the animal from the front view.
 if(eye&&amount>.001f)a=1;
 V eyePos=between(cam,eye0,a);
 float sweep=angle(camYaw+a*angle(yaw-camYaw)),framing=mix(HZ,zAim,a);
 if(giant>0&&a<1){
  // Follow a curved dolly path outside the shell instead of cutting
  // through the nearest ring on the way into or out of a close-up.
  V delta=sub(aim,cam);delta.y=0;
  float oldAngle=arc(delta.x,delta.z),dist0=len(delta);
  float next=angle(oldAngle+a*angle(yaw-oldAngle));
  V arcPos=along(aim,dir(next),-mix(dist0,dist,a));
  arcPos.y=eyePos.y+4*a*(1-a)*girth*.56f;
  eyePos=between(eyePos,arcPos,giant);
  float faceDelta=angle(oldAngle-camYaw)*(1-a);
  sweep=angle(sweep+giant*angle(next-faceDelta-sweep));
  framing-=4*a*(1-a)*giant*lens*.56f*girth/max(1,mix(dist0,dist,a));
 }
 camera(eyePos,sweep,mix(F,lens,a),framing);
}
static void drawThumper(void){
 Ride*r=&ride;float t=r->beat;
 int keep=brush;
 if(zdist(r->point)<.51f||zdist(r->point)>175)return;
 float sink=r->mode==VAULT?ramp(.03f,.51f,r->phase):0;
 if(sink>=1)return;
 V p=lift(r->point,-1.54f*sink);
 Frame a=orient(p,.48f,1);
 float drop=ramp(.05f,0,t)+ramp(.16f,1.13f,t)*ramp(1.29f,1.18f,t);
 float h=.26f*sat(drop);
 shadow(ground(p),.25f,.36f,.84f,.83f);
 brush=GRAPHITE;
 lathe(a,0,-.09f,0,.22f,.26f,.21f,.73f,10,0x837867);
 lathe(a,0,.13f,0,.106f,.88f,.106f,.85f,9,0x6f6451);
 for(int m=-1;m<=1;m+=2)limb(a,v(m*.123f,.22f,0),v(m*.107f,1.25f,0),.021f,1,0xbb9766);
 brush=WEAVE;
 loop(j,5)lathe(a,0,.34f+j*.09f,0,.126f,.044f,.127f,.92f,9,0xc6a478);
 brush=GRAPHITE;lathe(a,0,.95f+h,0,.173f,.156f,.174f,.85f,10,0xbfac7e);
 brush=GLINT;lathe(a,0,.959f+h,0,.177f,.039f,.177f,1,10,0xe7ae51);
 brush=GRAPHITE;lathe(a,0,1.104f+h,0,.154f,.061f,.154f,.51f,10,0x867b65);
 if(t<.44f)loop(i,22){
  V d=dir(TAU*i/22);
  float u=t/.44f,f=rand01(i+29);
  V q=ground(along(p,d,.26f+(1-sq(1-u))*(1.45f+.59f*f)));
  q.y+=.045f+.21f*f*sn(PI*u);
  vapor(q,.14f+.23f*f,0xffdda5,(1-u)*.81f);
 }
 brush=keep;
}
static void cord(V hand,V plate,int m,float cast,float slack,float snap){
 int prev=brush;
 V end=between(hand,plate,cast),a=hand;
 float reach=len(sub(end,hand)),toss=sn(PI*cast);
 end=lift(end,toss*(.64f+.11f*reach));
 float w=bounded(.016f*rideScale()*F/max(1,zdist(hand)),.46f,2.26f);
 loop(i,17){
  float q=(i+1)/17.f,u=sn(PI*q);
  V b=between(hand,end,q);
  float flutter=.028f*sn(16*q-12*now+m);
  b=along(b,side(dir(heading)),m*u*(flutter+.33f*toss+slack*.16f));
  b.y+=u*((toss+.18f*snap)*sn(6*q+m-18*now)-slack*(.34f+.057f*reach)+flutter);
  brush=GRAPHITE;fiber(project(a),project(b),w,w*.96f,0x31281f,1);
  if(i%5!=2){
   brush=WEAVE;fiber(project(lift(a,.012f)),project(lift(b,.012f)),.4f*w,.25f*w,0xeed6a4,.93f);
  }
  a=b;
 }
 if(cast>.73f){
  Frame tip=orient(end,heading,.92f*rideScale());
  brush=GRAPHITE;lathe(tip,0,-.042f,0,.074f,.148f,.062f,.65f,7,0x554736);
  brush=GLINT;lathe(tip,0,.04f,0,.056f,.032f,.054f,.9f,6,0xffce84);
 }
 brush=prev;
}
static void drawEncounter(void){
 Ride*r=&ride;
 if(r->mode==THUMPING||r->mode==VAULT)drawThumper();
 if(!rideScene()||(r->mode==FLUNG&&r->impact>=2))return;
 int jump=r->mode==VAULT,fall=r->mode==FLUNG;
 float t=jump?r->phase/jumpTime:fall?r->phase/throwTime:0;
 V p=runnerPos();
 float scale=rideScale();
 float air=fall&&r->impact?sat((r->phase-kickTime)/r->airTime):0;
 float slide=fall&&r->snap?ramp(kickTime+r->airTime,throwTime,r->phase):0;
 float flight=jump?ramp(.19f,.39f,t)*ramp(1,.72f,t):fall?ramp(0,.25f,air)*ramp(1,.63f,air):0;
 float weight=jump?ramp(.19f,.39f,t):fall?ramp(.34f,.095f,t):1;
 float stride=jump?13*r->phase:fall?3.4f*sn(PI*air):0;
 float yaw=heading+(jump?-r->side*1.46f*ramp(.94f,.37f,t):.25f*sn(r->gait));
 if(fall&&r->impact)yaw+=angle(r->slipYaw-yaw)*ramp(0,.94f,air);
 Frame a=orient(p,yaw,scale);
 if(fall){
  // Pivot about the hips. Legs trail until the rider reaches for the
  // ground, then compress into the skid instead of spinning feet-first.
  float brace=ramp(.64f,1,air)*(1-slide);
  float lean=-.16f*ramp(.27f,0,t)+.43f*flight-.58f*brace;
  float bank=-r->roll*.41f*weight+r->exitSide*(.52f*flight+.21f*brace);
  V hips=at(a,0,.77f,0);
  tilt(&a,lean,bank);
  a.p=along(hips,a.y,-.77f);
 }else{
  float lean=jump?-.31f*r->side*flight:-r->roll*.41f;
  tilt(&a,jump?-.34f*sn(PI*t):-.16f*r->effort,lean);
 }
 if(flight>.1f)shadow(ground(p),.42f*scale,.78f*scale,yaw,.41f*flight);
 float push=jump?.32f:fall?.22f+.61f*ramp(.26f,0,t):sat(.35f+.55f*r->effort-.32f*cs(2*r->gait)*r->effort+r->impact);
 float loose=jump?flight*.55f:fall?flight:.97f*ramp(.63f,.95f,r->slip);
 reins=(Rigging){weight,1-flight,push,-r->roll,loose,r->hit,.54f*flight+.49f*r->effort};
 pose(a,FREMEN,stride,.89f,1.3f,flight,.87f*flight,jump?.81f*ramp(.22f,0,t):fall?ramp(.83f,1,air)*(1-.21f*slide):0);
 for(int m=-1;m<=1;m+=2){
  float cast=jump?ramp(m<0?.23f:.39f,m<0?.48f:.63f,t):1;
  if(m>0)cast*=ramp(.87f,.68f,r->slip);
  if(fall)cast*=ramp(.23f,.11f,t);
  if(cast<.01f)continue;
  V hand=reins.hands[m>0],tip=anchor(m);
  cord(hand,tip,m,cast,jump?.34f:fall?.78f:.17f+.15f*sn(r->gait+m),r->hit);
 }
 reins=(Rigging){0};
}

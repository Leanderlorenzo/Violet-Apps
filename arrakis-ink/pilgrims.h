// A pair of constrained hands provide the two endpoints of the reins.
typedef struct {float weight,set,pull,lean,splay,reel,wind;V hands[2];} Rigging;
static Rigging reins;
#include "loom.h"
// Hips, swinging arms and cloth each run at a different phase of the stride.
// The drape is a folded surface with fixed shoulders and a free hem.
static void drape(Frame a,float phase,float fear,float stride,int narrow,int close,U cloth){
 int rows=close?7:3,cols=close?9:5;
 V line[10]={0};
 loop(j,rows+1){
  float t=j/(float)rows,whip=sn(phase+now*6.1f-5.4f*t);
  float swirl=sn(phase*2+now*3.72f-3.1f*t)+.27f*whip;
  V prev=v(0,0,0),last=prev;
  loop(i,cols+1){
   float x=i/(float)cols-.5f;
   float curl=sn(18*x+phase+whip*.7f-t*1.4f);
   float spread=narrow?.36f+.16f*t:.48f+.32f*t;
   float across=spread*x+t*t*(.154f*swirl+.082f*stride+.081f);
   float ease=t*t*(.49f*fear+.123f*whip+.17f*x*swirl);
   float down=.52f-t*(narrow?.73f:1.23f)+ease+.058f*t*curl+.18f*t*x;
   down+=t*t*(.035f*sn(32*x+phase)+.093f*cs(phase*1.3f));
   float back=-.17f-t*(.23f+.91f*fear)-.12f*sn(t*PI)+x*x*(.59f-.30f*t)+curl*(.021f+.04f*t);
   if(reins.weight){
    float billow=sn(8.3f*now-5.12f*t+2.7f*x);
    float swing=cs(4.9f*now-3.18f*t);
    across+=reins.weight*t*(.26f*swing+.20f*billow*t+.25f*x-.4f*reins.lean);
    down+=reins.weight*t*(.25f+.22f*billow+.13f*swirl+.24f*reins.wind);
    back-=reins.weight*t*(.27f+.32f*reins.wind+.16f*swirl);
   }
   V pt=project(at(a,across,down,back));
   if(i&&j){
    float l=.56f-.48f*x+.33f*curl+.096f*whip;
    if(j==rows)l*=.54f;
    if(i==cols||i==1)l*=1.3f;
    quad(prev,pt,line[i],last,light(cloth,l,a.d));
   }
   last=line[i];line[i]=pt;prev=pt;
  }
 }
}
static void pose(Frame a,int k,float walk,float fear,float phase,float air,float flare,float land){
 int keep=brush;
 int desert=k==FREMEN,guard=k==SARDAUKAR;
 int dye=desert?MANTLE:guard?CERAMIC:GRAPHITE;
 int under=k==HARKONNEN?OBSIDIAN:WEAVE;
 float height=len(a.y),detail=F*height/max(a.d,.5f);
 int near=detail>12,close=detail>23;
 float moving=1-max(land,air);
 float frame=walk+phase,s=sn(frame)*moving,j=cs(frame)*moving;
 float gaze=sn(now*2.16f+phase);
 float bob=.018f+.021f*cs(now*2.6f+phase)+(.043f+.091f*fear)*sq(s);
 U cloth=desert?0xb6a484:guard?0xe4cfaa:0x887e6e;
 U suit=desert?0x96816a:guard?0xa99781:0x665750;
 bob*=moving;
 float squat=.34f*land;
 float mount=reins.weight;
 squat=mix(squat,.14f+.21f*reins.pull+.17f*reins.reel,mount);
 bob*=1-mount;
 a.x=mul(a.x,k==HARKONNEN?1.045f:.98f);a.z=mul(a.z,1.06f);
 a.p=along(a.p,a.y,bob);
 brush=under;
 for(int m=-1;m<=1;m+=2){
  float off=m*s*(.33f+.24f*fear),swing=max(0,j*m);
  V hip=v(m*.113f,.91f-squat,.033f*s*m);
  float fy=.069f+swing*(.15f+.34f*fear)-bob;
  V foot=v(m*.125f,fy,off-.23f*fear*swing);
  foot.x+=m*(land*.083f+flare*.041f);
  foot.y+=air*(.05f+(.073f+.041f*m)*sn(phase+now*3.1f)+.156f*(1-flare));
  foot.z+=air*(-.17f+.118f*m+.15f*flare)+land*.095f*m;
  if(mount){
   V brace=v(m*(.271f+.075f*reins.splay),.033f+(.07f+.23f*(m==1))*(1-reins.set),m*.175f-(1-reins.set)*.35f);
   foot=between(foot,brace,mount);
   hip.x+=mount*(reins.lean*.094f+.032f*m);
  }
  if(near&&!mount&&!air&&absf(a.p.y-sand(a.p.x,a.p.z))<.32f){
   V base=at(a,foot.x,0,foot.z);
   foot.y+=(sand(base.x,base.z)-sand(a.p.x,a.p.z))/height;
  }
  // Two equal leg segments bend forward in the plane of travel.
  float dy=hip.y-foot.y,dz=foot.z-hip.z,d=root(dy*dy+dz*dz);
  float bow=root(max(.004f,.236f-.25f*d*d))/max(.14f,d);
  V knee=v(m*.12f,(hip.y+foot.y)*.5f+dz*bow,(hip.z+foot.z)*.5f+dy*bow);
  if(close&&!casting){
   sleeve(a,hip,knee,.116f,suit,phase+m,1);
   sleeve(a,knee,foot,.091f,0x786458,2.8f*m,0);
  }else{
   limb(a,hip,knee,.111f,.78f,suit);
   limb(a,knee,foot,.088f,.74f,0x655142);
  }
  if(near){
   Frame shoe=a;shoe.p=at(a,foot.x,foot.y,foot.z);tilt(&shoe,-swing*.46f,0);
   lathe(shoe,0,-.062f,.038f,.093f,.124f,.166f,.69f,7,0x33281f);
   if(!desert){
    brush=dye;limb(a,knee,between(knee,foot,.46f),.112f,.81f,cloth);
    if(close)limb(a,between(knee,foot,.06f),between(knee,foot,.15f),.121f,.95f,suit);
    brush=under;
   }
  }
 }
 a.p=along(a.p,a.y,.89f-squat);
 tilt(&a,-.07f-.39f*fear-.57f*land+.18f*air-.21f*flare,.057f*s+air*.091f*sn(now*2+phase));
 if(mount)tilt(&a,mount*(.16f-.17f*reins.pull+.23f*reins.reel),reins.lean*.48f*mount);
 V right0=a.x;a.x=along(a.x,a.z,-.18f*s);a.z=along(a.z,right0,.18f*s);
 lathe(a,0,-.06f,0,.199f,.57f,.133f,1.24f,7,suit);
 brush=dye;
 if(!desert&&near&&!casting)cuirass(a,guard,cloth);
 else{
  lathe(a,0,.23f,0,.217f,.25f,.158f,1.18f,8,cloth);
  lathe(a,0,.46f,0,.27f,.125f,.186f,.61f,8,cloth);
 }
 if(near){
  brush=under;lathe(a,0,.097f,0,.226f,.072f,.165f,.95f,12,0x473a2e);
  for(int m=-1;m<=1;m+=2){
   lathe(a,.172f*m,.017f,.101f,.059f,.133f,.054f,1.12f,7,suit);
   if(close)lathe(a,.172f*m,.118f,.1f,.073f,.044f,.064f,.99f,7,0x523e2d);
   limb(a,v(m*.149f,.51f,.14f),v(m*.103f,.156f,.169f),.024f,1,0x2b241c);
  }
  if(close&&!desert)loop(q,3)lathe(a,0,.244f+q*.047f,.163f,.068f,.021f,.027f,1.07f,7,0x463c31);
 }
 for(int m=-1;m<=1;m+=2){
  float swing=-m*s;
  V shoulder=v(.24f*m,.438f,0);
  V elbow=v(m*(.313f+.052f*fear),.145f+.078f*sq(s),swing*(.155f+.17f*fear));
  V hand=v(.24f*m,.062f+.258f*fear+.14f*swing,elbow.z+.212f+.05f*j*m);
  float reach=air*(.31f+.51f*flare)+.72f*land;
  elbow.x+=m*.21f*reach; elbow.y+=.19f*reach;
  hand.x+=m*.54f*reach;hand.y+=reach*(.24f+.067f*m);
  hand.z-=.17f*air;
  if(mount){
   float load=reins.pull,dip=m*reins.lean,free=sat(reins.splay*(m==1?1.36f:.62f));
   V grip=v(m*(.34f+.07f*load),.27f+.18f*load+.12f*dip+.15f*reins.reel,.515f-.19f*load);
   grip=between(grip,v(m*.68f,.65f+.33f*reins.reel,-.18f+.36f*dip),free);
   hand=between(hand,grip,mount);
   V mid=between(shoulder,hand,.48f);
   float reach0=root(max(0,.1024f-.25f*dot(sub(hand,shoulder),sub(hand,shoulder))));
   elbow=along(mid,norm(v(m*.43f,-.84f,-.52f)),reach0);
  }
  reins.hands[m>0]=at(a,hand.x,hand.y,hand.z);
  brush=dye;
  if(close&&!casting)sleeve(a,shoulder,elbow,.101f,desert?cloth:suit,1.4f*m+phase,1);
  else limb(a,shoulder,elbow,.105f,.75f,suit);
  if(!desert&&(!near||casting))lathe(a,.26f*m,.342f,0,.128f,.17f,.164f,.81f,7,cloth);
  brush=under;limb(a,elbow,hand,.086f,.78f,suit);
  if(near){
   brush=dye;
   if(close&&!casting)sleeve(a,elbow,between(elbow,hand,.78f),.088f,cloth,phase-.83f*m,0);
   else limb(a,elbow,between(elbow,hand,.64f),.091f,.88f,cloth);
   brush=under;lathe(a,hand.x,hand.y-.05f,hand.z,.059f,.11f,.058f,.73f,5,0x211d1a);
  }
 }
 brush=dye;
 if(desert||guard){
  drape(a,phase,fear,s,guard,near,cloth);
 }else{
  lathe(a,0,.126f,-.166f,.17f,.382f,.107f,1.06f,10,0x504940);
  if(near){
   for(int m=-1;m<=1;m+=2)lathe(a,.112f*m,.155f,-.277f,.062f,.354f,.06f,.95f,7,0x8b8065);
   if(close)loop(q,5)block(a,0,.21f+q*.054f,-.283f,.056f,.012f,.02f,0x17130e);
  }
 }
 float glance=(sn(phase)<0?-1:1)*fear*1.21f*sq(ramp(.12f,.9f,gaze));
 if(mount)glance=mix(glance,.14f*sn(now*3.4f)-reins.lean*.52f,mount);
 Frame hood=orient(at(a,0,.536f,.04f),arc(a.z.x,a.z.z)+glance+.078f*s,height);
 tilt(&hood,-.089f+.057f*cs(frame*2),.042f*s);
 if(desert){
  if(near&&!casting)headCloth(hood,phase,cloth,close);
  else{
  lathe(hood,0,-.057f,-.042f,.241f,.17f,.218f,.83f,9,cloth);
  lathe(hood,0,.078f,-.026f,.198f,.171f,.195f,.93f,9,cloth);
  lathe(hood,0,.239f,-.026f,.185f,.091f,.181f,.44f,9,cloth);
  }
  if(near){
   // A loose end lifts from the head wrap and trails behind the neck.
   V left={0},right={0};
   loop(i,9){
    float t=i/8.f,wind=sn(now*5.3f+phase-t*5);
    V point=at(hood,.146f+t*(.24f+.116f*wind),.088f-t*(.48f-.37f*fear)+.069f*wind*t,-.12f-t*(.27f+.57f*fear));
    V edge=along(point,hood.y,.098f*(1-.52f*t));
    if(i)quad(project(left),project(right),project(edge),project(point),light(cloth,.71f+.27f*wind,a.d));
    left=point;right=edge;
   }
  }

 }else{
  if(near&&!casting)helmet(hood,guard,cloth);
  else{
  lathe(hood,0,-.036f,.003f,.215f,.123f,.199f,.86f,9,cloth);
  lathe(hood,0,.057f,0,.19f,.159f,.196f,1,10,cloth);
  lathe(hood,0,.216f,0,.19f,.083f,.196f,.69f,10,cloth);
  lathe(hood,0,.299f,0,.131f,.026f,.132f,.46f,10,cloth);
  }
 }
 if(near){
  brush=VISOR;
  // Recessed, curved visor. The wrap on a Fremen leaves only the eyes visible.
  float eyeH=desert?.025f:guard?.041f:.065f;
  loop(i,9){
   float p=i*.21f-.95f,q=p+.21f;
   V l=at(hood,.181f*sn(p),.17f+.021f*sq(p),.21f*cs(p));
   V r=at(hood,.181f*sn(q),.17f+.021f*sq(q),.21f*cs(q));
   V rise=mul(hood.y,eyeH);
   quad(project(add(l,rise)),project(add(r,rise)),project(sub(r,rise)),project(sub(l,rise)),0x11100e);
  }
  if(!desert){
   lathe(hood,0,.035f,.146f,.094f,.097f,.086f,1.13f,7,0x28231c);
   if(close)for(int m=-1;m<=1;m+=2){
    limb(hood,v(.135f*m,.065f,.134f),v(.175f*m,.062f,-.06f),.033f,1,0x44382a);
    brush=dye;lathe(hood,.19f*m,.073f,0,.041f,.119f,.065f,.85f,6,cloth);brush=VISOR;
   }
  }
  if(close&&k==HARKONNEN){
   // Sealed breathing mask with paired ribbed hoses and a black face shield.
   brush=OBSIDIAN;
   for(int m=-1;m<=1;m+=2){
    V r=at(hood,m*.074f,.066f,.211f);
    loop(i,5){
     float f=(i+1)/5.f;
     V q=at(hood,m*(.074f+.121f*f),.064f-.134f*sn(f*PI*.77f),.21f-.174f*f);
     Frame tube={r,hood.x,hood.y,hood.z,hood.d};
     V v0=norm(sub(q,r)),v1=norm(cross(v0,up));
     tube.x=mul(v1,height);tube.y=v0;tube.z=mul(cross(v0,v1),height);
     lathe(tube,0,0,0,.022f,len(sub(q,r)),.021f,.88f,6,i%2?0x534b48:0x221c1c);
     r=q;
    }
   }
  }
  if(close&&k!=HARKONNEN){
   brush=desert?IRIS:GLINT;
   if(desert)for(int m=-1;m<=1;m+=2)lathe(hood,.058f*m,.167f,.205f,.016f,.014f,.005f,.63f,6,0x89b1bf);
   else lathe(hood,0,.195f,.20f,.076f,.007f,.016f,.89f,9,0xcb9058);
  }
 }
 brush=keep;
}

static void person(Frame a,int k,float walk,float fear,float phase){
 pose(a,k,walk,fear,phase,0,0,0);
}
static void footSoldier(Frame a,Animal*b){
 float t=1-b->landing/.57f;
 float compression=ramp(-.075f,.22f,t)*ramp(.97f,.25f,t);
 float jolt=brace(b);
 if(b->stagger>0){
  float t=.68f-b->stagger;
  V offset=sub(b->p,head);offset.y=0;
  float shake=sn(29*t)*ramp(.68f,.09f,t);
  float lean=(.23f*jolt+.081f*shake)*(reduced?.5f:1);
  V away=norm(offset);
  tilt(&a,lean*dot(away,a.z),-lean*dot(away,a.x));
  a.p.y+=wakeLift(len(offset),girth,dive)+.055f*max(0,shake);
 }
 pose(a,b->type,b->walk,b->fear,b->phase,0,0,max(compression,jolt*.84f));
}

// Foot contacts are stored in the world. A quick turn, a slide or a
// change of slope releases a planted foot before it can drag the knee.
typedef struct { V anchor; float weight; int locked; } Contact;
static Contact feet[2];
static float clothYaw,clothVel;
static float swingPhase(int s){return fract(hero.stride/TAU+.25f+(s>0?.5f:0));}
static float stance(void){return .381f-.124f*hero.pace+.119f*load;}
static float stepLength(void){return (1.23f+.55f*hero.pace-.25f*load)*stance();}
static V landing(int s){
 V p=add(add(hero.p,mul(right(hero.fwd),s*.117f)),mul(hero.fwd,stepLength()));
 return land(p.x,p.z);
}
static float fallen(void){return knocked?ss(.01f,.29f,fallAge)*(1-ease(riseProgress)):0;}
// One continuous bias-cut panel. Each cross-section follows the previous
// one through a damped bend, and carries the same pleats from neck to hem.
// The airflow lives in world space so turning the shoulders does not
// instantly turn the entire hanging weight.
#define ROWS 13
#define COLS 13
static V clothP[ROWS][COLS],flow[ROWS],flowVelocity;
static float airX,airZ;
static int draped;
static void drape(float dt){
 float intro=mode==TITLE?1:ss(1.04f,0,time-bootTime);
 float pulse=sine(.485f*time+.018f*hero.p.z-.54f);
 float lift=ss(.51f,.94f,absf(pulse));
 float speed=(pulse>0?1:-1)*lift*(6.7f+2*wind);
 airX=mix(speed,8.1f+wind,intro)*(1-storm)+storm*(10+7*gust);
 airZ=(1-intro)*lift*sine(time*.39f+.94f)*1.88f;
 blownX+=dt*airX;blownZ+=dt*airZ;
 float yaw=-2.57f*intro;
 V front=add(mul(hero.fwd,cs(yaw)),mul(right(hero.fwd),sine(yaw)));
 V air=sub(v(airX,0,airZ),add(hero.vel,mul(hero.fwd,11*hero.ride)));
 if(!draped){
  for(int i=0;i<ROWS;i++)flow[i]=air;
  flowVelocity=v(0,0,0);draped=1;
 }
 flowVelocity=add(flowVelocity,mul(sub(mul(sub(air,flow[0]),209),mul(flowVelocity,24)),dt));
 flow[0]=add(flow[0],mul(flowVelocity,dt));
 // Asymmetric pleats are part of the mesh. The outer selvage is longer
 // on one side and the hem is cut back over the moving heel.
 const float pleat[COLS]={.04f,.38f,.82f,.62f,-.38f,.18f,.61f,.51f,-.58f,-.25f,.60f,.36f,-.05f};
 const float cut[COLS]={.143f,.119f,.063f,.092f,.067f,.032f,.024f,.016f,-.022f,-.073f,-.111f,-.154f,-.193f};
 V center=v(0,0,-.040f);
 for(int i=0;i<ROWS;i++){
  float t=i/(float)(ROWS-1);
  if(i)flow[i]=lerp(flow[i],flow[i-1],sat(dt*(35+13*hero.ride)));
  float side=dot(flow[i],right(front)),along=dot(flow[i],front);
  float a=ss(.12f,8.58f,len(side,minf(0,along)));
  float wave=.73f*sine(3.61f*time-4.52f*t)+.27f*sine(6.55f*time-6.31f*t+.54f);
  float lateral=.131f*side*(.2f+1.0f*ss(.0f,.56f,t));
  float back=minf(-.079f,-.116f+.142f*minf(.45f,along)-.24f*ss(.32f,.02f,t)-.115f*runCycle);
  float push=ss(.14f,1,t);
  float drop=-1+a*(.48f+.203f*intro+(.19f+.44f*push)*wave)+.026f*runCycle;
  drop-=.026f*runCycle*cs(hero.stride*2-3*t);
  // A fold lifts further out at the loose end. Keep the upper
  // third of the back covered in gusts and at riding speed.
  drop-=.36f*a*ss(.52f,.01f,t);
  V down=unit(v(lateral,drop,back));
  // The first few centimetres hang from the clasp even at speed.
  down=unit(lerp(v(0,-.92f,-.39f),down,ss(0,.31f,t)));
  if(i)center=add(center,mul(down,(1.051f+.312f*intro+.15f*hero.ride)/(ROWS-1)));
  // Transport the width across the bend. This keeps the outside edge
  // from collapsing when a crosswind turns the cape almost horizontal.
  float halfAngle=down.x/maxf(.1f,1-down.y);
  V span=v(1-down.x*halfAngle,down.x,-down.z*halfAngle);
  V normal=cross(span,down);
  float unfurl=ss(.0f,.72f,t);
  float foldOver=ss(.19f,2.41f,-along)*(.746f-.37f*ss(4.5f,7.5f,-along));
  float roll=-unfurl*(.035f+mix(foldOver,.45f,intro));
  roll+=unfurl*(.116f*a*sine(3.64f*time-3.42f*t)+.11f*clothYaw);
  span=add(mul(span,cs(roll)),mul(normal,sine(roll)));
  normal=cross(span,down);
  float spread=.238f+(.142f+.021f*intro-.042f*a)*ss(.0f,.79f,t);
  float fold=.023f+.042f*ss(.03f,.86f,t);
  for(int j=0;j<COLS;j++){
   float s=(j-6)/6.f;
   float billow=.047f*s*t*a*sine(3.61f*time-4.52f*t+.83f*s);
   float ridge=fold*pleat[j]-.062f*s*s+billow;
   ridge+=.036f*(1-s*s)*sine(5.62f*t+.61f*s-.34f*wave);
   float fan=(.029f+.014f*a)*sine(3.8f*t+s*3.45f-.25f*wave)*t;
   ridge+=fan;
   V p=add(center,add(mul(span,spread*s+.039f*t*sine(4.1f*t+s*2.68f)),mul(normal,ridge)));
   float taper=t*t;
   float tail=(cut[j]+.069f*(1-s*s)*wave)*taper;
   p=add(p,mul(down,tail));
   p.y+=.081f*s*ss(.44f,.035f,t)+taper*(.034f*s+.04f*a*sine(4*t-5*time+2*s));
   // The collar sits over the pack. In a tailwind the panel folds
   // down its back instead of flipping through the torso.
   p.z=minf(p.z,-.028f-.105f*ss(0,.29f,t)+.097f*ss(.22f,.48f,absf(p.x)));
   clothP[i][j]=p;
  }
 }
}
static void motionRig(float dt){
 drape(dt);
 float pace=hero.pace,m=hero.moving;
 load=mix(load,quiet&&hasInput?m:0,dt*9);
 leanPitch=mix(leanPitch,(.099f+.198f*pace)*m+.049f*load+storm*(.11f+.07f*gust)+.24f*hero.ride,dt*10);
 runCycle=mix(runCycle,m*(1-hero.ride),dt*19);
 armSwing=mix(armSwing,runCycle*(1-.34f*load)*sine(hero.stride+.33f+.076f*pace),dt*25);
 bodyTurn=mix(bodyTurn,hero.roll,dt*9);
 headTurn=mix(headTurn,hero.roll,dt*17);
 clothVel+=dt*(55*(hero.roll-clothYaw)-10*clothVel);clothYaw+=clothVel*dt;
 for(int i=0;i<2;i++){
  int s=i?1:-1;Contact*c=feet+i;
  float f=swingPhase(s);
  if(f>=stance()||m<.28f||knocked||plantTime||hero.ride>0||absf(hero.roll)>.5f){
   c->weight=maxf(0,c->weight-18*dt);c->locked=0;
  }else{
   if(!c->locked){
    c->anchor=add(landing(s),mul(hero.fwd,-2*stepLength()*f/stance()));
    c->locked=1;
   }
   c->weight=minf(1,c->weight+dt*33)*ss(.64f,.5f,dist(hero.p,c->anchor));
  }
 }
}

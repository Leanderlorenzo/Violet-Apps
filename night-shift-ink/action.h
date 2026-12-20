// The two performers share a timeline. Choose a pair from the way they
// actually meet, then keep that context stable while the next tap is queued.
enum {PULL, RISE, SWEEP, RETURN, TURN, DIP, BRACE, REBOUND, CROSS, RUSH, VARIATIONS};
enum {BEHIND, SIDE, FACING};
typedef struct {
 float wind,contact,finish,letGo,end,dropRate,fallAngle,shock,voice;
} Cue;
static const Cue score[VARIATIONS]={
 {.433f,.689f,.913f,.988f,1.293f,1.86f,-.78f,.068f,.92f},
 {.513f,.749f,.995f,1.063f,1.392f,1.94f,.61f,.064f,1.05f},
 {.512f,.807f,1.041f,1.113f,1.451f,2.03f,-.55f,.077f,.84f},
 {.426f,.723f,.961f,1.041f,1.382f,1.89f,.82f,.069f,.99f},
 {.433f,.681f,.921f,1.000f,1.319f,2.15f,1.04f,.067f,1.08f},
 {.521f,.768f,1.022f,1.084f,1.426f,1.92f,-.83f,.073f,.91f},
 {.580f,.854f,1.074f,1.147f,1.496f,1.97f,.36f,.075f,.86f},
 {.538f,.789f,1.027f,1.110f,1.467f,2.09f,-1.13f,.081f,.92f},
 {.475f,.727f,.951f,1.033f,1.364f,2.12f,.91f,.072f,1.02f},
 {.413f,.671f,.888f,.982f,1.282f,2.18f,-.39f,.061f,1.12f}
};
// Stage directions are measured in the moving frame of the two actors.
// pivot is the initial turn, wheel is the continued turn through the hold.
typedef struct {
 float pivot,swivel,retreat,step,wheel,bend,sink,spread;
} Blocking;
static const Blocking blockPose[VARIATIONS]={
 {.725f,.084f,.082f,.049f,-.08f,-.183f,.071f,.205f},
 {.892f,-.196f,.108f,.108f,.15f,-.232f,.086f,.252f},
 {.776f,.201f,.061f,.021f,-.23f,-.144f,.133f,.136f},
 {.623f,-.15f,.096f,.083f,.28f,-.181f,.079f,.214f},
 {.54f,.25f,.057f,.111f,.69f,-.085f,.059f,.265f},
 {.46f,-.29f,.119f,-.065f,-.33f,.198f,.216f,.141f},
 {.62f,.117f,.084f,.014f,-.14f,.066f,.044f,.27f},
 {.55f,-.268f,.135f,.112f,.37f,-.186f,.122f,.196f},
 {.51f,.292f,.062f,-.11f,-.64f,.158f,.143f,.165f},
 {.67f,-.132f,.028f,.064f,.21f,-.126f,.064f,.31f}
};
#define GRIP_AT .207f
static int variation,meeting,noticed;
static Cue beat;
static float approach[2],space,entryAngle,guardOffset,turnSide,alertAtStart;
static int usedAt[VARIATIONS],serial;
static void resetMoves(void){memset(usedAt,0,sizeof usedAt);serial=0;}
// Prefer the most suitable performance, letting a recent one rest when
// another fits. History is independent of the score and survives a retry.
static int chooseMove(int sector,int aware,float angleIn,float pace,int hurt){
 int fav,alt,third,fourth;
 if(sector==FACING){
  int resist=hurt||angleIn>.18f;
  fav=aware?(resist?REBOUND:BRACE):(pace>.72f?RUSH:CROSS);
  alt=aware?(resist?BRACE:REBOUND):(fav==CROSS?RUSH:CROSS);
  third=aware?CROSS:REBOUND;fourth=aware?RUSH:BRACE;
 }else if(sector==SIDE){
  fav=(aware||angleIn>0)?DIP:TURN;alt=fav==DIP?TURN:DIP;
  return usedAt[fav]&&usedAt[fav]>=usedAt[alt]?alt:fav;
 }else{
  fav=pace>.64f?(angleIn>0?RISE:SWEEP):(angleIn>0?PULL:RETURN);
  alt=fav^1;third=fav^2;fourth=fav^3;
 }
 int choices[]={fav,alt,third,fourth};
 int best=-1,cost=100;
 for(int j=0;j<4;j++){
  int v=choices[j],gap=serial-usedAt[v];
  int rank=j+(usedAt[v]&&gap<4?10-gap*2:0);
  if(rank<cost){cost=rank;best=v;}
 }
 return best;
}
static inline float interval(float t,float a,float b,float c,float d){
 return ease(t,a,b)-ease(t,c,d);
}
static float resistAt(float t){
 if(!noticed)return 0;
 float rise=interval(t,.016f,.164f,.217f,beat.wind+.025f);
 return rise*(variation==REBOUND?1.08f:variation==BRACE?1:.62f);
}
static float alarmAt(float t){return alertAtStart*(1-ease(t,.075f,beat.wind+.065f));}

static inline float beatAccent(float t){
 return interval(t,beat.wind+.035f,beat.contact-.082f,beat.contact+.08f,beat.finish+.09f);
}
static float torchFade(float t){
 return (1-.255f*ease(t,GRIP_AT,beat.wind))*(1-ease(t,beat.contact-.013f,beat.finish+.061f));
}
static float gripWeight(float t){
 return interval(t,.01f,GRIP_AT,beat.letGo-.042f,beat.letGo+.166f);
}
static float pullWeight(float t){
 float plant=ease(t,GRIP_AT-.01f,beat.wind+.009f);
 float settle=sn(PI*ease(t,beat.wind-.065f,beat.contact-.032f));
 return plant+.052f*settle-ease(t,beat.letGo-.039f,beat.end-.08f);
}
typedef struct {
 Vec carry;
 float twist,lower,pitch,arc;
} PoseKey;
// Five pose samples per gesture. Keys follow the partner’s chest.
// In opposed poses the lateral and forward axes follow the shared turn.
static const PoseKey actions[VARIATIONS][5]={
 {
  {{.365f,-.113f,-.178f},.23f,.046f,.093f,-.57f},
  {{-.041f,.365f,.222f},-.36f,.087f,.018f,.34f},
  {{.242f,.338f,.082f},-.12f,.113f,-.049f,.08f},
  {{.554f,.271f,-.162f}, .46f,.085f,-.055f,-.12f},
  {{.534f,.057f,-.226f}, .29f,.033f,.056f,-.43f}
 },{
  {{.431f,-.235f,-.296f},.36f,.096f,.088f,-.63f},
  {{.006f,.219f,.228f},-.41f,.164f,.021f,.56f},
  {{.242f,.314f,.127f},-.21f,.119f,-.046f,.19f},
  {{.536f,.528f,-.016f},.41f,.044f,-.114f,.41f},
  {{.512f,.196f,-.175f},.16f,.021f,-.006f,-.22f}
 },{
  {{.383f,.115f,-.117f},.17f,.032f,.148f,.58f},
  {{.013f,.465f,.208f},-.364f,.041f,.037f,-.16f},
  {{.241f,.348f,.11f},-.08f,.079f,-.026f,-.08f},
  {{.528f,.016f,.082f},.562f,.16f,.075f,-.54f},
  {{.444f,-.109f,-.188f},.29f,.117f,.12f,-.61f}
 },{
  {{.435f,.011f,-.243f},.36f,.074f,.026f,-.14f},
  {{.465f,.346f,.032f},.424f,.072f,-.078f,.17f},
  {{.178f,.341f,.143f},-.138f,.118f,-.052f,.012f},
  {{-.112f,.241f,.165f},-.54f,.155f,.045f,-.135f},
  {{.196f,.035f,.235f},-.32f,.101f,.084f,-.38f}
 },{
  {{.436f,.061f,-.282f},.33f,.067f,.084f,-.43f},
  {{.539f,.423f,-.137f},.48f,.032f,-.052f,.39f},
  {{.143f,.321f,-.105f},-.19f,.089f,.039f,.04f},
  {{-.232f,.224f,-.094f},-.66f,.124f,.107f,-.27f},
  {{.154f,.109f,-.151f},-.24f,.063f,.055f,-.57f}
 },{
  {{.269f,.425f,-.302f},-.16f,.048f,-.019f,.48f},
  {{-.062f,.373f,-.177f},-.49f,.157f,.129f,.11f},
  {{.182f,.296f,-.12f},.135f,.236f,.227f,-.23f},
  {{.449f,-.033f,-.192f},.59f,.211f,.19f,-.73f},
  {{.404f,-.126f,-.252f},.36f,.158f,.14f,-.61f}
 },{
  {{.358f,.214f,-.362f},.29f,.118f,-.082f,.32f},
  {{.253f,.554f,-.173f},.46f,.134f,.169f,.41f},
  {{.034f,.369f,-.133f},-.283f,.12f,.072f,-.09f},
  {{-.277f,.155f,-.196f},-.63f,.189f,.011f,-.27f},
  {{.092f,-.047f,-.182f},-.44f,.109f,.014f,-.32f}
 },{
  {{.521f,-.133f,-.298f},.49f,.089f,-.069f,-.41f},
  {{.398f,.058f,-.272f},.58f,.225f,.169f,-.28f},
  {{.139f,.322f,-.119f},-.11f,.111f,.089f,.28f},
  {{-.095f,.528f,-.045f},-.57f,.019f,-.192f,.68f},
  {{.201f,.32f,-.126f},-.31f,.036f,-.112f,.27f}
 },{
  {{.395f,.312f,-.289f},.42f,.104f,.044f,.13f},
  {{-.163f,.26f,-.248f},-.58f,.055f,.04f,.06f},
  {{.103f,.341f,-.126f},-.06f,.124f,.122f,-.14f},
  {{.557f,.298f,-.037f},.58f,.18f,.092f,-.18f},
  {{.398f,.019f,-.173f},.36f,.123f,.16f,-.32f}
 },{
  {{.36f,-.166f,-.221f},.26f,.155f,.18f,-.64f},
  {{.082f,.091f,-.138f},-.224f,.166f,.118f,-.07f},
  {{.173f,.32f,-.131f},.036f,.075f,.019f,.14f},
  {{.483f,.556f,-.139f},.421f,.022f,-.139f,.44f},
  {{.502f,.244f,-.301f},.19f,.066f,-.077f,.196f}
 }
};
static float hermite(float a,float b,float c,float d,float t,float l,float r){
 return mix(b,c,sm(t))+t*(1-t)*((1-t)*(c-a)*l-t*(d-b)*r);
}
static PoseKey keyAt(float t){
 float time[]={GRIP_AT,beat.wind,beat.contact,beat.finish,beat.letGo+.11f};
 const PoseKey *k=actions[variation];int i=0;
 while(i<3&&t>time[i+1])i++;
 int lo=i?i-1:0,hi=i<3?i+2:4;
 PoseKey a=k[lo],b=k[i],c=k[i+1],d=k[hi],out;
 float dur=time[i+1]-time[i],u=sat((t-time[i])/dur);
 float l=dur/(time[i+1]-time[lo]),r=dur/(time[hi]-time[i]);
 #define CURVE(p) out.p=hermite(a.p,b.p,c.p,d.p,u,l,r)
 CURVE(carry.x);CURVE(carry.y);CURVE(carry.z);
 CURVE(twist);CURVE(lower);CURVE(pitch);CURVE(arc);
 #undef CURVE
 return out;
}
static void accent(V f,V side,int follow){
 Actor*g=people+victim;
 V at=add(g->p,mul(f,follow?.058f:.022f));
 V spray=variation==RETURN?mul(side,-1):variation==SWEEP?add(mul(f,.71f),mul(side,.44f)):side;
 if(follow)spray=add(spray,f);
 bleed(at,follow?1.31f:1.45f,spray,follow?7:18);
 if(!follow){
  g->dead=1;g->tilt=pairAngle+beat.fallAngle*sideSign;g->fall=0;g->hit=.151f;
  g->back=cs(g->tilt-g->ang)<0;g->motion=variation;downed++;shake=impact=beat.shock;
  sound(TAKE,1);
 }
}
static void startPair(int i,int style,int sector,int saw,float initialAlarm){
 Actor*g=people+i;victim=i;action=0;
 selectedOnContact=firstTap||tracked==i;
 if(tracked==i)path=0;
 stun=0;stepIn=contactAge=0;
 tracked=touching=0;g->awake=0;g->awareness=0;
 approach[0]=me.pace;approach[1]=g->pace;
 variation=style;beat=score[variation];usedAt[style]=++serial;
 meeting=sector;noticed=saw;alertAtStart=initialAlarm;
 grabbed=g->p;grabber=me.p;starting=me.ang;enemyStart=g->ang;
 // Cover the extra reach with a final stride. Keep the partner in place
 // and preserve the original spacing for all ten paired performances.
 V delta=sub(grabbed,grabber);float extra=max(0,len(delta)-.853f);
 if(extra>0&&len(delta)<=AUTO_REACH+.001f){
  grabber=add(me.p,mul(unit(delta),extra));
  stepIn=extra/3.48f;
 }
 pairAngle=angle(sub(grabbed,grabber));
 turnSide=wrap(enemyStart-pairAngle)>0?1:-1;
 guardOffset=meeting==FACING?PI:meeting==SIDE?turnSide*1.36f:0;
 sideSign=dot(perp(dir(pairAngle)),P(.707f,.707f))>=0?1:-1;
 float angleGoal=sideSign>0?-PI*.25f:.75f*PI;
 pairPos=lerp2(grabber,grabbed,.54f);
 space=0;
 for(int j=6;j>=0;j--){
  float a=pairAngle+wrap(angleGoal-pairAngle)*(j/6.f*blockPose[style].pivot);
  if(absf(wrap(a+guardOffset-enemyStart))>1.23f&&j)continue;
  V v=dir(a),s=mul(perp(v),sideSign);
  V q=add(pairPos,mul(v,-.286f)),z=add(pairPos,mul(v,.337f));
  if(freeAt(q,.248f)&&freeAt(z,.224f)&&clear(q,z,.203f,0)&&clear(grabber,q,.229f,0)){
   pairAngle=a;
   // A broad turn needs room on both sides. Compress the travel near walls.
   space=freeAt(add(q,mul(s,.19f)),.247f)&&freeAt(add(q,mul(s,-.19f)),.247f)&&
         freeAt(add(z,mul(s,.17f)),.221f)&&freeAt(add(z,mul(s,-.17f)),.221f)?1:.22f;
   break;
  }
 }
 entryAngle=pairAngle;
 // A tap beside a guard ends here. Longer paths and lift orders continue.
 if(dist(goal,g->p)<=AUTO_REACH&&(mark||dist(goal,exitPt)>.58f))path=0;
}
static void strike(int i,int spotted){
 Actor*g=people+i;
 // Decide before resetting the patrol state. A guard who has just looked up
 // still reacts if contact happens before the alert has fully registered.
 float delta=wrap(g->ang-angle(sub(g->p,me.p)));
 int seen=g->awake||g->awareness>.055f||spotted;
 int sector=absf(delta)>2.17f?FACING:absf(delta)>.965f?SIDE:BEHIND;
 int style=chooseMove(sector,seen,delta,g->pace,hush>0);
 startPair(i,style,sector,seen,g->awake?1:.7f*g->awareness);
}
static void sequence(float dt){
 Actor*g=people+victim;
 contactAge+=dt;
 if(stepIn>0){
  float step=min(stepIn,dt);
  V prev=me.p;
  turnTo(&me,angle(sub(grabbed,me.p)),18,step);
  me.p=lerp2(me.p,grabber,step/stepIn);
  walk(&me,prev,step);walk(g,g->p,step);
  starting=me.ang;approach[0]=me.pace;approach[1]=g->pace;
  stepIn-=step;dt-=step;
  if(dt<.000001f)return;
 }
 float old=action;action+=dt;
 float c=beat.contact,reach=ease(action,0,GRIP_AT);
 float pull=pullWeight(action),drop=ease(action,beat.letGo-.024f,beat.end-.053f);
 float bind=interval(action,.057f,GRIP_AT,beat.letGo-.024f,beat.end);
 float turn=ease(action,0,GRIP_AT+.021f);
 const Blocking *d=blockPose+variation;
 float brace=resistAt(action);
 float spin=interval(action,.103f,beat.finish+.015f,beat.letGo+.157f,beat.end+.49f);
 pairAngle=entryAngle+space*d->wheel*sideSign*spin;
 V f=dir(pairAngle),side=mul(perp(f),sideSign);
 me.ang=starting+wrap(entryAngle-starting)*turn+(pairAngle-entryAngle);
 g->ang=enemyStart+wrap(entryAngle+guardOffset-enemyStart)*ease(action,.009f,GRIP_AT+.043f)
        +(pairAngle-entryAngle)+sideSign*(d->swivel*pull+.278f*drop);
 V back=me.p,front=g->p;
 // Both roots travel together during the brace and turn. Let the shoulder
 // contact lead the change of weight rather than snapping to a preset pose.
 float shift=d->retreat*pull+.089f*brace;
 float travel=space*(d->step*pull+.119f*drop);
 float gap=meeting==FACING?.423f:meeting==SIDE?.397f:.347f;
 float distance=gap+.167f*(1-pull)+.039f*brace;
 float mid=.077f-shift+.042f*drop-.081f*pull;
 V j=add(pairPos,add(mul(f,mid-distance*.5f),mul(side,travel)));
 V gp=add(pairPos,add(mul(f,mid+distance*.5f),mul(side,-space*(.025f*bind+.163f*drop))));
 V w=lerp2(grabber,j,reach),dest=lerp2(grabbed,gp,reach);
 if(freeAt(w,.236f)&&clear(back,w,.22f,0)&&freeAt(dest,.203f)&&clear(front,dest,.172f,0)){
  me.p=w;g->p=dest;
 }
 walk(&me,back,dt);walk(g,front,dt);
 if(old<GRIP_AT-.057f&&action>=GRIP_AT-.057f)sound(GRAB,noticed?.88f:.71f);
 if(noticed&&old<.071f&&action>=.071f)sound(SCUFF,.78f);
 if(old<.32f&&action>=.32f)sound(CLOTH,.85f);
 float settle=beat.letGo+.048f;
 if(old<settle&&action>=settle)sound(SCUFF,variation==DIP?.61f:.39f);
 // The rush of air ends at contact. The trailing sound waits for
 // the follow-through pose, including any pause at the impact frame.
 float lead=(c-beat.wind)*.71f;
 if(old<c-lead&&action>=c-lead)airStroke(c-action);
 if(old<c&&action>=c)accent(f,side,0);
 if(old<c+.103f&&action>=c+.103f){
  accent(f,side,1);sound(TRAILING,1);
 }
 if(action>beat.end){
  me.pace=me.lean=0;victim=0;cooldown=.085f;
  if(tracked)plan(people[tracked].p);
  else if(path)plan(goal);
  if(g==people+mark){mode=WIN;timer=0;touching=0;sound(FINISH,.8f);}
 }
}

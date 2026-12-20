// The sound streams never advance actor, geometry or particle state.
enum {EDGE_TONE=64,TEAR,FLECK,GEAR};
enum {POLYPHONY=24};
typedef struct {
 int id,style,surface,foot;
 float age,vol,rate,life,low,mid,bass,lp,bp,grain;
 float drive,colour,lead,distance,send;
 U stream;
} Voice;
static Voice voices[POLYPHONY];
static unsigned channel;
static U soundSeed=77392,roomSeed=9337;
static float duck,air,low,ambience,focusSound;
static inline float audioRand(U *s){
 *s=*s*1664525u+1013904223u;
 return (int32_t)*s*(1.f/2147483648.f);
}
static float jitter(float span){return span*audioRand(&soundSeed);}

// Each movement has its own air trajectory, transient spacing, low note,
// metal resonance and follow-through. Time values are in seconds.
typedef struct {
 float startHz,endHz,wind,weight,split,tear,ringHz,metal,trail,fall;
} Gesture;
// Secondary accents are offset from the pose that triggered them.
// Distinguish a lingering pull, a turning swish and a short rush.
typedef struct {float cuff,twist,glint,catchAt,crackle,drag,clatter;} Phrasing;
static const Phrasing phrase[VARIATIONS]={
 [PULL]   ={.83f,.79f,.31f,.108f,.85f,.76f,.151f},
 [RISE]   ={.71f,1.21f,.84f,.117f,.39f,.32f,.051f},
 [SWEEP]  ={.61f,.76f,.26f,.148f,.73f,.97f,.123f},
 [RETURN] ={.81f,1.36f,.24f,.041f,.57f,.34f,.091f},
 [TURN]   ={.97f,1.18f,.86f,.065f,.36f,.41f,.069f},
 [DIP]    ={.73f,.83f,.22f,.088f,.93f,.95f,.104f},
 [BRACE]  ={1.1f,.71f,.11f,.126f,.71f,.89f,.172f},
 [REBOUND]={.84f,.94f,.38f,.109f,.89f,.51f,.055f},
 [CROSS]  ={.64f,1.24f,1.f,.071f,.67f,.64f,.083f},
 [RUSH]   ={.69f,1.47f,.17f,.035f,1.f,.32f,.126f}
};
static const Gesture gestures[VARIATIONS]={
 [PULL]   ={ 410,1720,.79f,1.06f,.052f,.95f,2743,.36f,.39f,1.01f},
 [RISE]   ={ 370,3820,.81f, .78f,.027f,.84f,3586,.90f,.75f, .83f},
 [SWEEP]  ={2050, 340,1.13f,1.13f,.071f,1.08f,2210,.56f,.66f,1.09f},
 [RETURN] ={2420, 750,.75f, .87f,.035f,.78f,3057,.54f,1.09f,.94f},
 [TURN]   ={ 720,2740,1.0f, .91f,.022f,.99f,3371,.71f,.46f,.94f},
 [DIP]    ={3020, 275,.83f,1.20f,.063f,1.04f,1811,.33f,.31f,1.17f},
 [BRACE]  ={ 385,1030,.84f,1.25f,.043f,.88f,1687,.47f,.67f,1.22f},
 [REBOUND]={1820,3400,.93f,1.02f,.084f,.91f,2521,.65f,.93f,1.08f},
 [CROSS]  ={3520, 815,.99f, .95f,.034f,1.19f,2993,.75f,.58f, .93f},
 [RUSH]   ={ 530,2490,1.17f,.91f,.018f,1.07f,3833,.51f,.24f,1.06f}
};
typedef struct {float pitch,tap,ring,hardness,grit,level;} Sole;
static const Sole soles[MATERIAL_COUNT]={
 [DECK]   ={114, 412,.12f,.72f,.91f,1},
 [WATER]  ={102, 333,.04f,.32f,.19f,.94f},
 [BOARDS] ={131, 313,.57f,.59f,.32f,.95f},
 [TILE]   ={145, 947,.35f,1.1f,.16f,.93f},
 [FREIGHT]={ 95, 364,.23f,.67f,1.3f,1},
 [PUMP]   ={108, 529,.51f,.89f,.54f,.96f},
 [PANEL]  ={127, 640,.36f,.84f,.46f,.95f},
 [CARPET] ={ 91, 226,.01f,.08f,.25f,.65f},
 [SILL]   ={138,1181,.65f,1.1f,.19f,1.04f}
};

// Three differently damped reflections. Tap times track the device rate.
typedef struct {float history[16384],a,b,c;unsigned pos;} RoomTone;
static RoomTone roomTail;
static void silence(void){
 memset(voices,0,sizeof voices);
 memset(&roomTail,0,sizeof roomTail);
 duck=focusSound=0;
}
static Voice* layer(int id,float gain,float rate,float delay,float life,float send){
 unsigned slot=channel++%POLYPHONY;
 if(voices[slot].vol){
  for(int i=0;i<POLYPHONY;i++)if(!voices[i].vol){slot=i;break;}
 }
 Voice*v=voices+slot;
 *v=(Voice){.id=id,.style=variation,.age=-delay*rate,.vol=gain,.rate=rate,
            .life=life,.drive=1+jitter(.13f),.colour=1+jitter(.09f),.send=send};
 v->stream=hash(soundSeed+channel*317u);
 return v;
}
static void footstep(Actor*g,int foot,float run){
 int agent=g==&me;
 if(mute||(agent&&(stun||(mode!=RUN&&mode!=UP))))return;
 float d=agent?0:dist(g->p,me.p);
 if(d>=5)return;
 float blocked=!agent&&!clear(me.p,g->p,0,1);
 float vol=agent?.099f+.051f*run:.128f*ease(d,5,.75f)*(1-.52f*blocked);
 if(vol<.002f)return;
 float pace=1+jitter(.071f)+.069f*run+(foot?.025f:-.029f);
 V forward=dir(g->ang);
 V sole=add(g->p,add(mul(perp(forward),foot?.102f:-.102f),mul(forward,.133f)));
 Voice*v=layer(agent?FOOT:STEP,vol,pace,0,.235f,agent?.32f:.56f);
 v->surface=footing(sole);v->foot=foot;v->lead=run;
 v->distance=sat(d*.161f+blocked*.49f);
}
static void landingSound(Actor*g){
 if(mute)return;
 int style=g->motion;
 V p=add(g->p,mul(dir(g->tilt),.82f));
 int floor=footing(p);
 Voice*v=layer(THUD,.514f*gestures[style].fall,score[style].voice+jitter(.058f),0,.449f,.89f);
 v->surface=floor;v->style=style;
 v=layer(GEAR,(floor==CARPET?.16f:.33f),.94f+jitter(.19f),phrase[style].clatter+jitter(.015f),.24f,.69f);
 v->surface=floor;
}
static void airStroke(float lead){
 if(mute)return;
 layer(SWISH,gestures[variation].wind,1,0,lead+.103f,.52f)->lead=max(.03f,lead);
}
static void sound(int id,float volume){
 if(mute||volume<.001f)return;
 if(id==OUCH)duck=.315f;
 const Gesture*g=gestures+variation;
 float rate=1+jitter(.051f);
 if(id==TAKE){
  focusSound=.274f;
  float pitch=beat.voice*rate;
  layer(TAKE,volume*g->weight,pitch,0,.36f,.92f);
  layer(TEAR,1.19f*g->tear*(1+jitter(.075f)),pitch,.003f,.22f,.71f);
  layer(EDGE_TONE,1.24f*g->metal,1+jitter(.065f),.005f+jitter(.004f),.309f,1);
  layer(FLECK,.71f+jitter(.13f),.96f+jitter(.17f),g->split+jitter(.007f),.202f,.49f);
  layer(FLECK,phrase[variation].crackle,1.19f+jitter(.27f),phrase[variation].catchAt,.173f,.46f);
  return;
 }
 if(id==TRAILING){
  layer(TRAILING,g->trail,beat.voice*rate,0,.278f,.68f);
  if(variation==RETURN||variation==REBOUND||variation==RISE)
   layer(EDGE_TONE,g->metal*.49f,1.13f+jitter(.077f),.027f,.188f,.86f);
  return;
 }
 if(id==GRAB)volume*=phrase[variation].cuff;
 if(id==CLOTH){rate*=phrase[variation].twist;volume*=.73f;}
 if(id==SCUFF&&action>.4f)volume*=phrase[variation].drag;
 if(id==GRAB&&noticed)layer(GEAR,.26f,1.05f+jitter(.1f),.089f,.201f,.38f);
 float life=id==HAUL||id==DING||id==FINISH?1.40f:
            id==BEEP?.075f:id==GRAB?.251f:id==SCUFF?.25f:
            id==CLOTH?.339f:id==LATCH?.187f:id==NOTICE?.225f:.62f;
 Voice*v=layer(id,volume,rate,0,life,id==BEEP?0:id==SHOT?.74f:.53f);
 if(id==BEEP)v->lead=tracked!=0;
 if(id==SCUFF||id==GRAB)v->surface=footing(me.p);
}

static inline float decay(float t,float seconds){
 if(t<0||t>=seconds)return 0;
 return sq(1-t/seconds);
}
static inline float bump(float t,float peak,float width){
 return sq(sat(1-absf(t-peak)/width));
}
static inline float bandNoise(Voice*v,float input,float hz,float width,float dt){
 float f=min(.76f,TAU*hz*dt);
 v->lp+=f*v->bp;
 float hp=input-v->lp-width*v->bp;
 v->bp+=f*hp;
 return v->bp;
}
static inline float flecks(float t,float n,float s){
 float u=t*s;
 return n*(decay(u,.007f)+.76f*decay(u-.011f,.005f)+.49f*decay(u-.032f,.012f)
           +.47f*decay(u-.039f,.004f)+.37f*decay(u-.066f,.008f)+.21f*decay(u-.092f,.006f));
}
static inline float soleSound(Voice*v,float t,float n,float dt){
 const Sole*f=soles+v->surface;
 int boot=v->id==STEP;
 float k=v->lead,near=1-.76f*v->distance;
 float ankle=(boot?.94f:1.04f)*v->colour;
 float roll=(.054f-.028f*k)*(v->foot?1.09f:.96f)*v->drive;
 float toe=t-roll,grain=v->mid-v->low;
 float knock=TAU*t*f->pitch*ankle*(1.19f-.39f*sat(t*9));
 float heel=(.139f*sn(knock)+.069f*sn(2.19f*knock)+.81f*v->bass)*decay(t,.112f);
 float press=.169f*v->low*decay(t,.06f)+.197f*v->low*decay(toe,.036f);
 float hiss=(.31f*grain+.059f*n)*decay(t,.018f)+(.28f*grain+.023f*n)*decay(toe,.021f);
 float hard=f->hardness*(boot?1.41f:.78f);
 float a=TAU*t*f->tap*ankle;
 float box=(sn(a)+.43f*sn(1.544f*a)+.19f*sn(2.93f*a))*decay(t,.124f);
 float tap=f->ring*(boot?.146f:.117f)*box;
 float u=TAU*toe*ankle*f->tap;
 tap+=hard*(.083f*sn(2.34f*a)+.077f*sn(.74f*a))*decay(t,.031f);
 tap+=hard*(.065f*sn(1.36f*u)+.078f*sn(.68f*u))*decay(toe,.029f);
 float grit=(.093f*v->mid+.012f*n)*bump(t,roll+.025f,.06f);
 grit+=.101f*flecks(t-.019f,grain,v->colour);
 if(v->surface==WATER){
  float drip=t-roll-.018f;
  grit+=.37f*bandNoise(v,n,1230+851*sn(74*t),.34f,dt)*bump(t,roll,.051f);
  grit+=.33f*flecks(t-.007f,v->mid,v->drive)+.078f*sn(TAU*drip*(545+6490*drip))*decay(drip,.048f);
  float flick=t-.115f*v->drive;
  grit+=.033f*sn(TAU*flick*(1186+9284*flick))*decay(flick,.044f);
 }
 if(v->surface==PUMP||v->surface==SILL)
  tap+=.026f*sn(1.911f*a)*decay(toe,.133f);
 if(v->surface==CARPET)press+=.23f*v->low*bump(t,roll,.075f);
 if(boot)grit+=.081f*flecks(t-.093f,n,v->drive);
 return (boot?1:.831f)*f->level*(.82f*heel+press+near*(tap+hard*hiss+(v->surface==WATER?1:f->grit)*grit));
}

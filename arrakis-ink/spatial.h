// Footsteps and the transport are local sources. Their side channel
// follows the worm's heading independently of wind and body rumble.
typedef struct {V src;float t,amp;int k;} StepNoise;
static StepNoise footfall[6];
static int footprint;
static float pollCamp,soleAt,carrierPitch,hullBass,hullWind;
static int16_t directional[8192];
int16_t *spatialTrack(void){return directional;}
static void stopEngines(void){
 hullBass=hullWind=carrierPitch=0;
}
static void resetSpatial(void){
 footprint=0;soleAt=pollCamp=0;
 loop(j,COUNT(footfall))footfall[j].amp=0;
 stopEngines();
}
static void stepAt(V p,float amp,int k){
 if(mute||webTurns)return;
 footprint=(footprint+1)%COUNT(footfall);
 footfall[footprint]=(StepNoise){p,0,amp,k};
}
static void bootStrike(V p,float k){stepAt(p,k,3);}
static void nearbySteps(float dt){
 pollCamp-=dt;
 if(pollCamp>0||webTurns||mute)return;
 pollCamp=.072f;
 if(now<=soleAt)return;
 Animal *nearest=0;
 float closest=sq(14);
 loop(i,CAP){
  Animal *b=folk+i;
  if(!b->active||b->type>=ROVER||b->landing>0)continue;
  V d=sub(b->p,head);float r=dot(d,d);
  if(r<closest){nearest=b;closest=r;}
 }
 if(nearest){
  soleAt=now+.295f-.107f*nearest->fear;
  stepAt(nearest->p,.31f+.21f*nearest->fear,nearest->type);
 }
}
static float sourcePan(V p,float *distance){
 V d=sub(p,head);
 *distance=len(d);
 return .82f*dot(d,side(dir(heading)))/max(2,*distance);
}
typedef struct{float jet,drift,pitch,hatch,volume[6],at[6];} Soundstage;
static Soundstage prepareMix(void){
 Soundstage s={0};float d;
 if(vessel.active&&amberNight()){
  s.drift=sourcePan(vessel.p,&d);
  s.jet=ramp(337,39,d)*(.92f-.33f*dive);
  s.pitch=1+.24f*ramp(6.8f,8.73f,vessel.age)+.12f*ramp(3.45f,1.8f,vessel.age);
  s.hatch=sn(vessel.door*PI);
 }
 loop(j,COUNT(footfall)){
  StepNoise *f=footfall+j;
  if(f->amp<=0)continue;
  s.at[j]=sourcePan(f->src,&d);
  s.volume[j]=f->amp*(f->k==6?1:1-.78f*dive)/(1+sq(d/(f->k==4?46:f->k>=3?36:11)));
 }
 return s;
}
static inline float emit(Soundstage *s,float dt,float noise,float *lateral){
 float all=0;
 if(s->jet>.0001f){
  carrierPitch+=dt*TAU*33.6f*s->pitch;
  if(carrierPitch>TAU*100)carrierPitch-=TAU*100;
  float f=carrierPitch;
  hullBass+=.009f*(noise-hullBass);
  hullWind+=.054f*(noise-hullWind);
  float beat=.72f+.14f*sn(.11f*f)+.14f*sn(.19f*f);
  float vibration=.106f*sn(f+.64f*sn(.04f*f))+.069f*sn(2.01f*f)+.047f*sn(3*f+.32f*sn(f*.27f));
  float whine=.046f*sn(4.03f*f+.21f*sn(f*.31f))+.026f*sn(f*6.01f+.64f*sn(.12f*f));
  float port=s->jet*(beat*(vibration*1.15f+whine)+.49f*hullBass+.125f*hullWind+s->hatch*(.42f*hullWind+.054f*sn(f*6.19f)));
  all+=port;*lateral+=port*s->drift;
 }
 loop(j,COUNT(footfall)){
  StepNoise *q=footfall+j;
  if(q->amp<=0)continue;
  int k=q->k;
  float t=q->t;q->t+=dt;
  float a=sq(sat(1-t/(k==6?.53f:k==4?.57f:k==3?.36f:.213f)))*sat(t*365)*s->volume[j];
  if(a<=0&&t>0){q->amp=0;continue;}
  float f=t*TAU;
  // A low ground roll and a second, gritty heel impact. It stays
  // audible below the surface and pans from the disturbed patch of sand.
  float tick=k==6?(.26f*sn(f*46+1.8f*sn(f*5))+.13f*sn(f*94)+.87f*bass+
     ramp(.12f,.16f,t)*ramp(.31f,.16f,t)*(.39f*hiss+.073f*noise)):
    k==4?(.46f*sn(f*51+2.67f*sn(45*t)*ramp(.11f,0,t))+.23f*sn(f*102)+.07f*sn(f*205)+.71f*hiss+.3f*noise*ramp(.035f,0,t)):
    k==5?(.29f*sn(f*378)+.16f*sn(f*868)+.28f*noise+.19f*sn(f*1163))*(.35f+.65f*ramp(.09f,0,t)):
    k==FREMEN?.076f*noise+.19f*hiss:
    k==HARKONNEN?.071f*sn(f*338)+.077f*noise+.041f*sn(f*590):
    k==SARDAUKAR?.085f*sn(f*226)+.069f*sn(f*670)+.037f*noise:
    .32f*sn(f*(47+47*sq(ramp(.121f,0,t))))+.81f*hiss+.06f*noise;
  float boot=a*(tick+.13f*sn(f*91)*ramp(.089f,0,t));
  all+=boot;*lateral+=boot*s->at[j];
 }
 return all;
}

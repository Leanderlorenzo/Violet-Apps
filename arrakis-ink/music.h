// Real-time synthesis. Wind, a low resonator following the body,
// and separate transient envelopes for the dive, breach and impacts.
typedef struct{float age,weight,phase;int type;} Transient;
static Transient transients[12];static int pick;
static float resonance,hiss,bass,tide,osc,ac,volume;
static U randomSound=12541;
static int16_t samples[8192],tremorBuffer[8192];
int16_t *tremorTrack(void){return tremorBuffer;}

static void note(int id,float power){pick=(pick+1)%COUNT(transients);transients[pick]=(Transient){0,power,0,id};}
static float low(float x){return x/(1+1.03f*absf(x));}
#include "spatial.h"
int16_t* audio(int count,int rate){
 Soundstage stage=prepareMix();
 float dt=1.f/max(8000,rate),move=sat(speed/23);
 for(int i=0;i<count&&i<8192;i++){
  randomSound=randomSound*1664525u+1013904223u;float noise=(int)randomSound/2147483648.f;
  hiss+=.042f*(noise-hiss);
  bass+=.0063f*(noise-bass);
  resonance+=.012f*(bass-resonance);
  osc+=(29+move*16+2.2f*sn(tide))*dt*TAU;if(osc>TAU)osc-=TAU;
  tide+=dt*1.62f;if(tide>200*PI)tide-=200*PI;
  float a=.24f+.07f*sn(tide*.57f)+.07f*sn(tide*1.7f);
  float g=(move*.34f+.18f);
  float out=(1-dive*.87f)*(hiss*a+g*bass)+resonance*(.85f+move+1.3f*dive)+sn(osc)*(.035f+.021f*sn(tide*3)+dive*.077f);
  float tracks=0;
  loop(j,COUNT(transients)){
   Transient*v=transients+j;
   if(v->weight==0)continue;
   int k=v->type;float t=v->age;
   float duration=k==9?.69f:k==7?1.82f:k==8?1.04f:k==6?2.3f:k==4?3.1f:k==3?1.08f:k==1?.63f:.74f;
   float f=t/duration;
   if(f>=1){v->weight=0;continue;}
   float vol=sq(1-f)*sat(t*235)*v->weight;
   float hz=k==9?21+99*sq(1-f):k==7?26+49*sq(f):k==8?28+117/(1+t*25):k==6?32+23*sq(sn(f*PI)):k==4?97.99f:k==5?132:k==0?88-f*57:k==1?41+127/(1+47*t):28+97/(1+44*t);
   v->phase+=dt*hz*TAU;
   float p=v->phase;
   if(k>=10){
    // A short track impact, a low resonant body and an audible overtone.
    float body=k==10?52:k==11?37:45;
    v->phase+=dt*TAU*(body-hz+41*sq(ramp(.14f,0,t)));
    float q=v->phase;
    tracks+=vol*(.32f*sn(q)+.18f*sn(2.03f*q)+.13f*sn(3.96f*q)*ramp(.42f,0,t)
             +(.38f*bass+.15f*hiss)*ramp(.18f,0,t));
   }else if(k==9){
    float sink=sat(t*24)*v->weight*(1-sq(f));
    out+=sink*(.62f*sn(p+.57f*sn(p*.5f))+.22f*sn(2.02f*p)+3.9f*resonance+1.72f*hiss*(1-f));
   }else if(k==7){
    out+=vol*sat(t*3.74f)*(.49f*sn(p+.64f*sn(p*1.87f))+.29f*sn(p*2.01f)+bass*2.31f+.68f*hiss);
   }else if(k==8)out+=vol*(.75f*sn(p+.37f*sn(p*.74f))+.25f*sn(p*1.51f)+2.15f*resonance);
   else if(k==4){
    float body=(.24f*sn(p)+.16f*sn(p*1.502f)+.092f*sn(p*2.01f))*sat(t*4);
    out+=vol*(body+.17f*sn(p*.5f)+.113f*sn(p*2.246f)*ramp(.29f,.71f,t)+.8f*resonance);
   }else if(k==6){
    float tremor=.61f+.38f*sn(16*t+sn(t*2)*1.61f);
    out+=vol*tremor*(.51f*sn(p+.65f*sn(.81f*p))+.19f*sn(p*2.45f)+1.7f*bass)*ramp(0,.28f,t);
   }
   else if(k==5)out+=vol*(sn(p)+.32f*sn(p*1.405f))*.33f;
   else{
    float impact=sn(p+.24f*sn(2.03f*p))*.51f+.24f*sn(p*.51f);
    float grit=(hiss*.85f+1.75f*bass+.09f*noise*ramp(.14f,0,t));
    if(k==1)impact+=.35f*sn(.68f*p+sn(p*.11f))+.29f*sn(2.55f*p)*sq(sn(t*12.6f));
    if(k==3)grit+=.23f*noise*sq(sn(53*f))+.15f*sn(2.63f*p);
    out+=vol*(impact+grit);
   }
   v->age+=dt;
  }
  float lateral=0;out+=emit(&stage,dt,noise,&lateral);
  volume=mix(volume,(mute||mode!=PLAY)?0:.68f,.002f);
  ac+=.0014f*(out-ac);
  // Isolate the hammer from the ambient wind so only the tracks pan.
  float mono=low((out-ac)*volume),full=low((out-ac+tracks)*volume);
  directional[i]=16350*(low((out-ac+tracks+lateral)*volume)-low((out-ac+tracks-lateral)*volume));
  samples[i]=32700*full;tremorBuffer[i]=32700*(full-mono);
 }
 return samples;
}

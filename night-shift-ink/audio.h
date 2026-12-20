#include "foley.h"

// One tick of an individual voice. Each layer owns its filtered noise and
// tuning so overlapping sounds cannot reinforce the same noise sample.
static inline float sampleVoice(Voice*v,float dt){
 float t=v->age;
 v->age+=dt*v->rate;
 if(t<0)return 0;
 if(t>=v->life){v->vol=0;return 0;}
 float n=audioRand(&v->stream);
 float fs=min(1.43f,dt*48000.f);
 v->mid+=.446f*fs*(n-v->mid);
 v->low+=.144f*fs*(n-v->low);
 v->bass+=.019f*fs*(n-v->bass);
 v->grain+=.0029f*fs*(n-v->grain);
 float a=0,l=v->low,m=v->mid,b=v->bass;
 float dust=m-l, flutter=clamp(1+v->grain*9,.28f,1.7f);
 const Gesture*g=gestures+v->style;
 const Phrasing*p=phrase+v->style;
 switch(v->id){
  case FOOT:case STEP:a=soleSound(v,t,n,dt);break;
  case GRAB:{
   float u=t-.047f*v->colour;
   float knock=TAU*u*(146-246*u)*p->twist;
   float grab=(.212f*sn(knock)+.113f*sn(knock*1.86f)+.8f*b)*decay(u,.124f);
   float fold=bump(t,.037f,.054f)+.6f*bump(t,.103f,.067f);
   a=(.39f*l+.086f*dust)*fold*flutter+.29f*dust*decay(u,.024f)+grab;
   if(v->style==REBOUND||v->style==BRACE)a+=.63f*l*decay(t-.138f,.082f);
   break;
  }
  case CLOTH:{
   float stretch=.059f*v->drive;
   float f=.67f*bump(t,stretch,.059f)+bump(t,stretch+.091f,.107f)+.42f*bump(t,.211f,.084f);
   float rub=bandNoise(v,n,375+1090*sm(5*t),.67f,dt);
   a=f*(.124f*l+.186f*rub+.023f*dust)*flutter;
   break;
  }
  case SCUFF:{
   float r=sm(t*67)*decay(t,.201f);
   float j=soles[v->surface].hardness;
   a=((.37f*l+.18f*j*dust)*flutter+.1f*sn(TAU*t*(134-182*t)))*r;
   a+=j*.156f*flecks(t-.013f,dust,v->colour);
   break;
  }
  case SWISH:{
   float x=t/v->lead;
   float bend=sm(x*.932f);
   if(v->style==TURN||v->style==CROSS)bend=sn(PI*.87f*sat(x));
   if(v->style==REBOUND)bend=absf(1-2*bend);
   float hz=mix(g->startHz,g->endHz,bend)*v->colour;
   float s=bandNoise(v,n,hz,.32f,dt);
   float arc=x<1?sm(x*1.18f)*(.24f+.76f*x):decay(t-v->lead,.087f);
   if(v->style==REBOUND||v->style==SWEEP)arc+=.44f*bump(x,.47f,.34f);
   float flow=.138f*s+.147f*l+.069f*dust+.013f*n;
   float k=TAU*t*g->ringHz;
   float draw=.061f*sn(k*.68f)+.037f*sn(k*.706f)+.027f*sn(k*1.31f);
   a+=p->glint*draw*bump(x,.804f,.411f);
   a+=flow*arc*(.66f+.34f*flutter)+.78f*b*bump(x,.876f,.506f);
   break;
  }
  case TAKE:{
   // A narrow initial crack, the low chest note and its upper partial
   // share one onset. The partial carries the hit on small speakers.
   float u=min(t,.171f);
   float phase=TAU*(t*64+(u-u*u/.342f)*71)*v->colour;
   float thump=.334f*sn(phase)+.129f*sn(phase*2.036f)+.062f*sn(phase*3.12f);
   float snap=(.28f*n+.59f*m)*decay(t,.018f)+.41f*l*decay(t,.065f);
   float punch=v->style==BRACE||v->style==DIP?.259f:.169f;
   a=snap+(thump+.66f*b)*decay(t,punch);
   if(v->style==BRACE||v->style==REBOUND)
    a+=(.18f*sn(phase*.88f)+.51f*l)*decay(t-g->split,.109f);
   break;
  }
  case TEAR:{
   float f=t*v->drive;
   float close=g->split;
   float hz=(v->style==RISE||v->style==RUSH)?490+2020*sm(f*11):2370-1930*sm(f*13);
   float rip=bandNoise(v,n,hz,.335f,dt);
   float rasp=decay(t,.09f)+.61f*bump(f,close,.034f)+.27f*bump(f,close+.024f,.033f);
   a=(.318f*rip+.296f*l+.127f*dust)*rasp*flutter;
   a+=.181f*flecks(t-.003f,dust,v->colour);
   if(v->style==PULL||v->style==REBOUND||v->style==DIP)
    a+=.46f*(l+.75f*m)*decay(t-p->catchAt,.054f);
   if(v->style==SWEEP||v->style==CROSS||v->style==RISE)
    a+=.125f*(dust+.24f*n)*bump(t,.047f,.122f);
   if(v->style==SWEEP||v->style==CROSS)a+=.19f*m*bump(t,.126f,.048f);
   break;
  }
  case EDGE_TONE:{
   float k=TAU*t*g->ringHz;
   float chime=.091f*sn(k)+.042f*sn(1.489f*k)+.025f*sn(k*.7067f);
   float shine=bandNoise(v,n,g->ringHz*.76f,.19f,dt);
   a=chime*decay(t,.164f+.104f*p->glint)+.077f*shine*decay(t,.159f);
   a+=.021f*sn(k*1.011f)*decay(t,.293f);
   break;
  }
  case FLECK:{
   // Several irregular, soft-edged wet contacts. A tiny upward chirp
   // and a coarse second transient separate them from the main stroke.
   float f=t*v->drive;
   float r=bandNoise(v,n,660+1480*sm(t*16),.17f,dt);
   a=.76f*flecks(f,m+r*.92f,v->colour)+.19f*l*decay(f,.122f);
   a+=.072f*sn(TAU*f*(372+6022*f))*decay(f,.037f);
   a+=.28f*flecks(f-.057f,dust,1.16f);
   break;
  }
  case TRAILING:{
   float s=sm(6.7f*t);
   float f=mix(g->endHz,g->startHz,s);
   float n1=bandNoise(v,n,f,.49f,dt);
   float envelope=bump(t,.027f,.108f)+.245f*bump(t,.123f,.098f);
   if(v->style==RETURN)envelope+=.91f*bump(t,.104f,.077f);
   if(v->style==REBOUND)envelope+=1.03f*bump(t,.174f,.097f);
   a=(.21f*l+.088f*n1+.032f*dust)*envelope*flutter;
   a+=.31f*flecks(t-.036f,m,v->colour);
   break;
  }
  case THUD:{
   float thump=TAU*t*(86-67*t);
   float floorGain=soles[v->surface].hardness;
   float u=t-(.026f+.063f*p->drag)*v->drive;
   a=(.381f*sn(thump)+.107f*sn(2.097f*thump)+1.43f*b+.361f*l)*decay(t,.271f);
   a+=(.55f*l+.178f*sn(thump*1.36f))*decay(u,.143f);
   a+=.21f*floorGain*m*decay(t,.031f);
   a+=p->drag*.25f*(l+.29f*dust)*bump(t,.151f,.147f)*flutter;
   float q=TAU*t*soles[v->surface].tap;
   a+=soles[v->surface].ring*.156f*(sn(q)+.37f*sn(1.75f*q))*decay(t,.079f);
   if(v->surface==CARPET)a*=.69f;
   if(v->surface==WATER)a+=.47f*flecks(t,m,v->colour);
   break;
  }
  case GEAR:{
   float q=TAU*t*874*v->colour;
   float ticks=decay(t,.067f)+.64f*decay(t-.037f*v->drive,.063f)+.27f*decay(t-.115f,.052f);
   a=(.53f*m+.126f*sn(q)+.089f*sn(2.73f*q))*ticks;
   break;
  }
  case LATCH:{
   float q=TAU*t*439;
   a=(.41f*l+.201f*sn(q)+.109f*sn(q*2.48f))*decay(t,.063f)+
    (.39f*m+.174f*sn(q*.56f))*decay(t-.031f,.109f);
   break;
  }
  case DOOR_OPEN:{
   float q=TAU*t*(367-113*t);
   a=(.395f*m+.176f*sn(2.13f*q))*decay(t,.052f);
   a+=(.237f*l+.053f*sn(q)+.046f*sn(1.29f*q))*bump(t,.162f,.172f);
   break;
  }
  case HAUL:a=(.15f*air+.18f*sn(t*TAU*(44+7*sn(t*2.3f))))*sat(1-absf(t-.67f)*1.48f);break;
  case SLIDE:{
   float u=t-.475f;
   a=(.43f*l+.065f*sn(t*TAU*69))*sat(1-absf(t-.29f)*3.5f);
   a+=(.34f*l+.172f*sn(TAU*u*108))*decay(u,.112f);
   break;
  }

  case SHOT:
   a=.71f*n*sq(sat(1-t*18))+.92f*v->low*sq(sat(1-t*2))+.61f*sn(t*TAU*(122-271*t))*sq(sat(1-t*5))+.16f*n*sq(sat(1-absf(t-.079f)*14));break;
  case NOTICE:
   a=.185f*sn(t*TAU*(545+t*1395))*sq(sat(1-absf(t-.05f)*7));break;
  case OUCH:{
   // Short snap, a pitch fall with a phone-speaker harmonic, then the
   // delayed shuffle as the character catches their balance.
   float phase=t*TAU*(103-105*t);
   float body=sn(phase)*.71f+sn(phase*2.035f)*.247f+sn(phase*3.06f)*.176f;
   float ring=sn(TAU*t*(936-107*t))*.074f*sq(sat(1-t*2.63f));
   a=(.37f*n+.52f*v->low)*sq(sat(1-53*t))+
     body*sq(sat(1-3.74f*t))+.53f*v->low*sq(sat(1-7*t))+ring+
     (.46f*v->low+.17f*sn(TAU*t*131))*sq(sat(1-absf(t-.143f)*13));
   break;
  }
  case BEEP:{
   // The two rings have a soft tick. A selected guard adds a high reply.
   a=(.124f*sn(TAU*t*(v->lead?816:622))+.145f*m)*decay(t,.028f);
   if(v->lead)a+=.109f*sn(TAU*(t-.019f)*1224)*decay(t-.019f,.051f);
   break;
  }
  case FINISH:case DING:{
   float key=v->id==DING?784:293.66f;
   a=(.29f*sn(t*TAU*key)+.13f*sn(t*TAU*key*2.014f))*sq(sat(1-t*.94f));
   if(t>.14f)a+=.18f*sn((t-.14f)*TAU*key*1.5f)*sq(sat(1-(t-.14f)*.86f));break;
  }
 }
 return a*sat(t*1050)*sat((v->life-t)*240)*v->vol;
}

static int16_t samples[8192];
int16_t *audio(int count,int rate){
 if(count<=0||rate<=0)return samples;
 if(count>8192)count=8192;
 if(mute||mode==PAUSE){memset(samples,0,count*sizeof *samples);return samples;}
 float step=1.f/rate;
 static const float wet[]={.032f,.083f,.114f,.142f,.072f};
 static const float sizeMs[]={24,17,26,33,20};
 static const float hum[]={51,47,40,56,61};
 float distance=sizeMs[level]*.001f*rate;
 unsigned t1=(unsigned)distance,t2=(unsigned)(distance*1.5193f),t3=(unsigned)(distance*2.3177f);
 float dampAir=min(.8f,12200*step),wetness=wet[level];
 RoomTone*q=&roomTail;
 int active[POLYPHONY],nv=0;
 for(int j=0;j<POLYPHONY;j++)if(voices[j].vol)active[nv++]=j;
 for(int i=0;i<count;i++){
  float n=audioRand(&roomSeed);air+=dampAir*(n-air);low+=.007f*(n-low);
  ambience+=step;if(ambience>=2)ambience-=2;
  float tonePhase=ambience*TAU*hum[level];
  float humGain=level==3?.006f:.0034f;
  float bed=humGain*(sn(tonePhase)+.46f*sn(2*tonePhase)+.18f*sn(3*tonePhase));
  bed+=(.021f*air+.162f*low)*(!level?.89f:level==1?.29f:.48f);
  float damp=ease(duck,0,.245f),focus=ease(focusSound,0,.214f);
  duck=max(0,duck-step);focusSound=max(0,focusSound-step);
  float sum=bed*(1-.78f*damp)*(1-.59f*focus);
  float send=0;
  for(int j=0;j<nv;j++){
   Voice*v=voices+active[j];if(!v->vol)continue;
   float gain=v->id==OUCH?1:v->id==SHOT?1-.44f*damp:1-.65f*damp;
   if(v->id==FOOT||v->id==STEP||v->id==SLIDE||v->id==DOOR_OPEN)gain*=1-.53f*focus;
   float a=sampleVoice(v,step)*gain;
   sum+=a;send+=a*v->send;
  }
  unsigned p=q->pos++;
  q->a+=dampAir*(q->history[(p-t1)&16383]-q->a);
  q->b+=dampAir*.67f*(q->history[(p-t2)&16383]-q->b);
  q->c+=dampAir*.489f*(q->history[(p-t3)&16383]-q->c);
  float tail=q->a-.77f*q->b+.63f*q->c;
  q->history[p&16383]=send+tail*(.141f+.89f*wetness);
  sum+=tail*wetness;
  if(absf(sum)>.86f){
   float over=absf(sum)-.86f;
   sum=(sum<0?-1:1)*(.86f+over/(1+3.01f*over));
  }
  samples[i]=(int16_t)clamp(sum*25100,-31000,31000);
 }
 return samples;
}

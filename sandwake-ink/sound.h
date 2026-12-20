// Continuous modal score, noise bands for wind and grit, and a shared delay
// network. Frequencies are in Hz. No encoded music or sound samples.
static float trig[4096],aTime,osc[24],airLow,airHi,airMid,windLF,gravel;
static float echo[32768],delay[16384],amp[VOICES],age[VOICES],gain,swirl,room;
static U idx,rng=32;
static I pcm[8192];
static void sound(int kind,float a){amp[kind]=a;age[kind]=0;}
static inline float oscS(float t){return trig[((int)(t*4096.f))&4095];}
static inline float tone(int i,float hz,float dt){
 osc[i]=fract(osc[i]+hz*dt);return oscS(osc[i]);
}
static inline float white(void){rng=rng*1664525u+1013904223u;return (int)rng*(1.f/2147483648.f);}
static inline float env(float t,float attack,float duration){return sat(t*attack)*SQ(maxf(0,1-t/duration));}
static void initSound(void){for(int i=0;i<4096;i++)trig[i]=sine(TAU*i/4096.f);}
I *audio(int n,int rate){
 float dt=1.f/rate;int quiet=mode==PAUSE||mode==TITLE||muted;
 n=(int)clamp(n,0,N(pcm));
 float dark=amberLight;
 const float notes[]={1,1.059463f,1.33484f,1.49831f,1.5874f,1.49831f,1.1892f,1.059463f,1, .74915f,.7937f,1};
 float freq=48.999f;
 for(int i=0;i<n;i++){
  gain+=.0022f*((quiet?0:.83f)-gain);
  if(quiet&&gain<.0002f){pcm[i]=0;continue;}
  aTime+=dt;
  float slow=oscS(.072f*aTime),swell=oscS(.051f*aTime+.37f);
  float noise=white();
  windLF+=(noise-windLF)*.006f;airLow+=(noise-airLow)*.021f;
  airMid+=(noise-airMid)*(.114f+.019f*slow);
  airHi+=(noise-airHi)*.37f;gravel+=(white()-gravel)*.32f;
  float windBed=(windLF*1.1f+(airMid-airLow)*.093f+(airHi-airMid)*.024f);
  float v=windBed*(.41f+.17f*slow+.09f*swell+.27f*hero.ride);
  // Crosswinds become audible before the far stone disappears.
  v+=storm*(.3f+.66f*gust)*(windBed*.98f+.16f*(airMid-airLow)+.052f*gravel);
  v+=stumble*(.17f*tone(16,45+7*slow,dt)+windLF*.68f);
  if(beast.state==RIDE){
   float strain=sat(.43f*absf(rein)+absf(buck)*(.29f+.71f*(1-gripLeft)));
   v+=strain*(.048f*tone(17,109+76*strain+windLF*52,dt)+.095f*airMid+.57f*windLF);
  }
  // A low, slowly beating string choir with a second, sliding upper voice.
  float drone=tone(0,freq+.09f*swell,dt)+.57f*tone(1,freq*2+.28f*slow,dt)+.23f*tone(2,freq*3-.12f,dt)+.19f*tone(3,freq*4.01f+.29f*swell,dt);
  float pad=tone(4,freq*1.5f,dt)+.62f*tone(5,freq*3.0007f,dt)+.19f*tone(6,freq*6.004f-.72f*slow,dt);
  v+=drone*(.044f+.015f*swell+.012f*dark)+pad*(.016f+.008f*slow+.011f*hero.ride);
  float position=aTime*.181f;int bar=(int)position%12;
  float k=fract(position);
  float pitch=mix(notes[(bar+11)%12],notes[bar],ss(.01f,.18f,k));
  float f=freq*4*pitch*(1+.0043f*oscS(aTime*4.65f)*ss(.27f,.65f,k)+.0017f*slow);
  float breath=ss(.02f,.38f,k)*ss(.985f,.59f,k);
  float voice=tone(7,f,dt)+.37f*tone(8,2*f,dt)+.46f*tone(9,3*f,dt)+.13f*tone(10,5*f,dt)+.08f*tone(11,8*f,dt);
  float reply=tone(12,f*.501f,dt)+.31f*tone(13,f*1.502f,dt);
  v+=(voice*(bar%4==1?.014f:.043f)+reply*.047f)*(breath+.08f)*(.78f+.28f*dark+.36f*hero.ride);
  float risk=beast.state==LOCK?1:beast.state==SEEK?.79f:beast.state==RIDE?.68f:danger*.41f;
  swirl+=(risk-swirl)*.00028f;
  v+=swirl*(tone(14,35+4.1f*slow,dt)*.123f+tone(15,70+windLF*47,dt)*.069f+windLF*1.26f);
  float pulse=fract(aTime*1.28f);v+=swirl*swirl*env(pulse,102,.45f)*.147f*oscS(36*pulse+1.1f*ss(0,.12f,pulse));
  for(int j=0;j<VOICES;j++)if(amp[j]>0){
   float t=age[j];age[j]+=dt;
   if(t>4){amp[j]=0;continue;}
   float a=amp[j];float fx=0;
   if(j==STEP){
    float tap=env(t,462,.128f),trail=env(t,18,.34f);
    fx=(.37f*airMid+.076f*gravel+.15f*oscS(81*t+ss(0,.05f,t)))*tap+(.41f*gravel+.33f*airLow)*trail*SQ(gravel);
    if(safe)fx+=tap*.1f*(oscS(700*t)+oscS(917*t));if(t>.36f)amp[j]=0;
   }else if(j==LINE_READY){
    fx=env(t,130,.26f)*(.17f*oscS(t*294)+.11f*oscS(t*588)+.046f*airMid);
   }else if(j==LINE_TICK){
    fx=env(t,380,.13f)*(.22f*oscS(t*660)+.16f*oscS(t*330)+.08f*airHi);
   }else if(j==CLICK){
    fx=env(t,385,.19f)*(.23f*oscS(t*990)+.18f*oscS(t*495)+.19f*airHi);
   }else if(j==SNAP){
    fx=env(t,310,.20f)*(.41f*airHi+.21f*oscS(260*t-437*t*t))+
       env(t,23,.72f)*(.68f*airLow+.17f*gravel+.19f*oscS(t*61-t*t*28));
   }else if(j==LATCH){
    fx=env(t,380,.135f)*(.3f*airHi+.076f*oscS(948*t)+.09f*oscS(t*431))+.093f*env(t-.058f,135,.22f)*oscS(216*t);
   }else if(j==LAND){
    fx=env(t,49,.57f)*(.26f*oscS(74*t-35*t*t)+1.13f*airLow+.14f*gravel);
   }else if(j==THUD){
    fx=env(t,177,.868f)*(.52f*oscS(t*41+1.7f*ss(-.04f,.117f,t))+.18f*oscS(t*82))+env(t,350,.14f)*(airHi*.29f+oscS(384*t)*.092f);
   }else if(j==CHIME){
    fx=env(t,9,3.65f)*(.14f*oscS(t*293.66f)+.095f*oscS(t*440.5f)+.051f*oscS(t*882.11f))+.074f*env(t-.22f,16,3.27f)*oscS(t*587.34f);
   }else if(j==BURST||j==TAKE){
    fx=env(t,22,2.62f)*(windLF*3.3f+airLow*.93f+.29f*oscS(37*t+3*oscS(t*.41f))+.18f*oscS(t*55+windLF))+.39f*env(t,9,.69f)*airHi;
   }else if(j==WHIRL){
    fx=ss(0,1.37f,t)*ss(1.9f,1.42f,t)*(.21f*oscS(69*t+24*t*t)+.16f*oscS(104*t+31*t*t)+.86f*airLow);
   }else if(j==DIVE){
    fx=env(t,3,2.9f)*(.21f*oscS(58*t-6*t*t)+windLF*1.5f+.19f*oscS(42*t));
   }else if(j==HOOK){
    fx=.58f*env(t,9,3)*(.24f*oscS(147*t)+.23f*oscS(220*t)+.18f*oscS(294*t))+.34f*env(t,88,.55f)*airMid;
   }
   v+=a*fx;
  }
  float a=echo[(idx-23837)&32767],b=delay[(idx-12377)&16383];
  room+=(b*.61f+a*.39f-room)*.117f;
  echo[idx&32767]=v+.31f*a+.34f*room;delay[idx&16383]=v*.67f+.52f*a-.23f*b;
  v+=room*.41f+.127f*b;idx++;
  v*=gain*1.56f;v=v/(1+absf(v)*.77f);
  pcm[i]=(I)(clamp(v,-1,1)*32750.f);
 }
 return pcm;
}

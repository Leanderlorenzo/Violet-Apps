// Continuous phase for the turbine and for its small, detuned overtone.
// Triggered accents, pass-by Doppler and rolling air use the audio clock.
static struct Note{int kind;float age;} voices[9];
static int noteIndex;
static void cue(int id){
 if(id==GOOD||id==CRASH||id==BOOST||id==WRECK||id==GO){jolt=id;eventId++;}
 if(mute)return;
 voices[noteIndex]=(struct Note){id,0};noteIndex=(noteIndex+1)%COUNT(voices);
}
static int16_t samples[9216],stereo[9216];
static float osc[12],motor,air,hiss,grind,air2,hum;
static U audioSeed=54;
static float ph(int n,float step){
 osc[n]+=step;
 if(osc[n]>=TAU)osc[n]-=TAU;
 return osc[n];
}
static float echo(float t,float length,float note){
 if(t<0||t>length)return 0;
 float a=t*note*TAU;
 return ramp(0,.007f,t)*sq(1-t/length)*(sn(a)+.27f*sn(a*2.002f)+.15f*sn(3.001f*a));
}
static float fx(int k,float t,float buzz){
 float r=0;
 if(k==STARTBELL)r=.155f*echo(t,.29f,370);
 if(k==GO)r=.22f*(echo(t,.49f,740)+echo(t-.06f,.26f,1109));
 if(k==READY)r=.12f*echo(t,.23f,554);
 if(k==GOOD)r=.14f*echo(t,.23f,740)+.15f*echo(t-.054f,.3f,1109)+buzz*ramp(.26f,.03f,t)*.45f;
 if(k==FLOWER)r=.36f*buzz*ramp(.28f,.01f,t)+.1f*echo(t,.15f,286)+.046f*echo(t-.037f,.21f,568);
 if(k==CHIME)r=.31f*buzz*ramp(.11f,0,t)+.1f*echo(t,.31f,1321)+.06f*echo(t-.018f,.24f,2076)+.07f*echo(t-.041f,.3f,978);
 if(k==PASS)r=.071f*echo(t,.22f,554)+.08f*echo(t-.07f,.25f,740);
 if(k==BOOST)r=.42f*ramp(.57f,0,t)*buzz+.085f*sn(TAU*t*(73+137*t))*ramp(.47f,.06f,t);
 if(k==CRASH)r=.73f*buzz*ramp(.48f,0,t)+.36f*sn(TAU*t*(113-94*t))*sq(ramp(.56f,0,t));
 if(k==WRECK)r=ramp(1.42f,.01f,t)*(.52f*sn(TAU*(75*t-17*t*t))+.91f*buzz*ramp(.85f,0,t)+1.12f*grind)+.30f*echo(t,.51f,166);
 if(k==SHATTER)r=ramp(.36f,.01f,t)*(.73f*buzz+.29f*sn(692*t+4*sn(31*t)));
 return r;
}
int16_t *pan(void){return stereo;}
int16_t *audio(int n,int rate){
 float tick=1.f/max(8000,rate);
 float speed=ship.speed*.008f;
 float target=36+speed*38+ship.thrust*19;
 float dop[N],gain[N],panF[N];
 for(int j=1;j<N;j++){
  Racer*r=&team[j];V d=sub(r->p,ship.p);
  float dist=len(d);
  float vrel=((r->speed-ship.speed)*d.z+(r->vx-ship.vx)*d.x)/(dist+.1f);
  dop[j]=(128+j*5)*bounded(1-vrel*.00285f,.56f,1.54f)*TAU*tick;
  gain[j]=r->dead?0:ramp(68,0,dist)*.085f;
  panF[j]=bounded(d.x/(absf(d.z)+6),-1,1)*.83f;
 }
 loop(i,min(n,9216)){
  audioSeed=1664525*audioSeed+1013904223;
  float noise0=(int32_t)audioSeed*(1.f/2147483648.f);
  air+=(noise0-air)*.049f;hiss+=(noise0-hiss)*.29f;grind+=(air-grind)*.10f;
  motor+=bounded((target-motor)*tick*7,-.011f,.011f);
  float hz=motor*TAU*tick;
  float u=ph(0,hz),b=ph(1,hz*1.507f),c=ph(2,hz*3.018f);
  float p=ph(3,hz*5.03f);
  float y=.13f*sn(u+.33f*sn(b))+.049f*sn(b)+.037f*sn(c+.09f*sn(p))+.014f*sn(p);
  y*=.85f+.16f*sn(ph(4,TAU*1.53f*tick));
  y+=.318f*grind+(.027f+.094f*ship.thrust+.022f*speed)*(hiss-air);
  y+=ship.thrust*.036f*sn(ph(5,hz*7.92f));
  if(ship.dead)y*=ramp(.32f,0,stageTime);
  float z=y*ship.bank*-.09f;
  for(int j=1;j<N;j++)if(gain[j]>.0003f){
   float s=ph(5+j,dop[j]);float v=gain[j]*(sn(s)+.41f*sn(3*s)+air);
   y+=v;z+=v*panF[j];
  }
  loop(j,COUNT(voices)){
   struct Note *v=&voices[j];
   if(v->kind){
    y+=fx(v->kind,v->age,hiss+.34f*air);
    v->age+=tick;
    if(v->age>(v->kind==WRECK?1.61f:.61f))v->kind=0;
   }
  }
  float mixout=mute||mode==TITLE||mode==PAUSED||mode==RESULT?0:.80f;
  hum+=(mixout-hum)*tick*80;
  samples[i]=25500*bounded(hum*y,-1,1);stereo[i]=25500*bounded(hum*z,-.24f,.24f);
 }
 return samples;
}

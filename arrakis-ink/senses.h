// The two engine strokes reach the head at different times. Keep the source
// stable while turning, but let a better aligned, nearer rig take over.
typedef struct {
 int i,heavy,audible,second;
 U id;
 float yaw,distance,scent,power,age,period,scan,shock,echo;
 V origin;
} Tremor;
static Tremor rigPulse={.i=-1};
static int pulseId;
static void quietSand(void){rigPulse=(Tremor){.i=-1};}
static void readSand(float dt){
 Tremor *s=&rigPulse;
 s->scan-=dt;
 if(s->scan<=0||s->i>=0&&(!folk[s->i].active||folk[s->i].id!=s->id)){
  int winner=-1;float best=1e9f;
  loop(i,CAP){
   Animal *b=folk+i;if(!b->active||b->type<HARVESTER)continue;
   V d=sub(b->p,head);d.y=0;float dist=len(d);
   if(dist>738+105*dive)continue;
   float alignment=dot(dir(heading),d)/max(dist,.01f);
   float reach=b->type==CARRIER?436:282;
   float score=dist*(1+.59f*(1-alignment))*(b->type==CARRIER?.83f:1);
   if(dist>reach*(1+.56f*dive))score*=1.45f;
   if(b->type<=level+2)score*=.83f;
   if(i==s->i&&s->id==b->id)score*=.74f;
   if(score<best){winner=i;best=score;}
  }
  if(winner!=s->i||(winner>=0&&s->id!=folk[winner].id)){
   quietSand();s->i=winner;
   if(winner>=0){s->id=folk[winner].id;s->heavy=folk[winner].type==CARRIER;}
  }
  s->scan=.12f;
 }
 if(s->i<0)return;
 Animal *b=folk+s->i;
 V r=sub(b->p,head);r.y=0;
 s->origin=b->p;s->distance=len(r);
 s->yaw=angle(arc(r.x,r.z)-heading);
 float reach=(s->heavy?436:282)*(1+.56f*dive);
 float scent=ramp(754+110*dive,78,s->distance);
 s->scent=mix(s->scent,.24f+.76f*scent,min(1,dt*3.4f));
 float energy=ramp(reach,14,s->distance);
 s->power=mix(s->power,sat(.11f+.81f*energy+.1f*dive),min(1,dt*6));
 int heard=s->distance<reach*(s->audible?1.06f:1);
 s->shock=max(0,s->shock-dt*3.9f);
 s->echo=max(0,s->echo-dt*4.1f);
 if(!heard){s->audible=0;return;}
 if(!s->audible){s->period=.56f;s->age=0;s->second=1;s->audible=1;}
 s->age+=dt;
 if(s->age>=s->period){
  s->age-=s->period;s->second=0;
  s->period=(s->heavy?2.57f:2.21f)-energy*.92f;
  s->shock=1;
  if(threat<0||dive>.65f){
   note(s->heavy?11:10,s->power*.88f);pulseId++;
  }
 }else if(s->heavy&&!s->second&&s->age>=.204f){
  s->echo=.84f;s->second=1;
  if(threat<0||dive>.65f)note(12,s->power*.66f);
 }
}

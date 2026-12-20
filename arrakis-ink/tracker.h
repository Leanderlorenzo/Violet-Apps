// The ridge of displaced ink follows the side the thump came from. Keep it
// separate from the prey bearing and make rear bearings explicit.
static void trackLabel(float y,float small,float u,int replacing){
 if(rigPulse.i<0||rigPulse.scent<.02f)return;
 float a=rigPulse.yaw;
 int rear=absf(a)>PI*.57f;
 int dir0=a<-.092f?-1:a>.092f?1:0;
 float beat=max(rigPulse.shock,rigPulse.echo);
 float k=rigPulse.audible?rigPulse.power:.4f*rigPulse.scent;
 float px=small*(replacing?1:.9f);
 float fade=ramp(.1f,.62f,intro);
 float spacing=1.26f*u;
 float cap=wide?W*.423f:W*.693f;
 indexBuf=0;
 if(dir0<0)put(rear?"<<  ":"<  ");
 if(!rigPulse.audible)put("SPICE SCENT");
 else put(rigPulse.heavy?"HEAVY HARVESTER":"HARVESTER");
 if(rear)put("  BEHIND");
 if(rigPulse.audible){put("   ");num((int)rigPulse.distance);put(" M");}
 if(dir0>0)put(rear?"  >>":"  >");
 float h=px*.785f;
 float width=min(cap,typeWidth(textBuf,h,.845f,bounded(.78f*spacing+.077f*h,.19f*h,.30f*h)));
 U ink0=ink(7,CX,y,width);
 U copper=bright[7]?0x874016:0xffbe65;
 float rise=reduced?0:beat*k;
 inscription(CX,y-rise*u*1.84f,px,spacing,textBuf,0,1,.96f*fade,rigPulse.audible?ink0:copper,cap);
 // Reserve the rounded phone bezel even for three-digit rear bearings.
 float freeSpace=W*.451f-width*.5f;
 float gap=min(.74f*small,freeSpace*.22f);
 float size=min(min(W*.112f,small*3.28f),freeSpace-gap);
 for(int m=-1;m<=1;m+=2){
  if(dir0&&dir0!=m)continue;
  float edge=CX+m*(width*.5f+gap);
  float phase=rigPulse.audible?rigPulse.age:now*.5f;
  loop(i,16){
   float t=i/15.f;
   float r=1-t;
   float incoming=ramp(.37f,0,absf(phase*2.7f-r));
   if(rigPulse.heavy&&rigPulse.audible)incoming+=ramp(.37f,0,absf((phase-.204f)*2.7f-r));
   float energy=reduced?.68f:.38f+.58f*incoming+.44f*beat;
   float power=(.43f+.6f*k)*energy*(.49f+.51f*sq(cs(.89f*i+phase*5)));
   float radius=max(.76f,u*1.39f);
   float l=.41f*pen+small*power*.91f*sn(PI*(t*.88f+.06f));
   float x=edge+m*t*size,cy=y-rise*u*1.84f;
   if(amber>.2f)stroke(x,cy-l,.15f*u,2*l,radius+.6f,ink0==coal?ivory:coal,.42f*amber*fade,hash(i+291));
   stroke(x,cy-l,.15f*u,2*l,radius,rigPulse.audible?ink0:copper,.86f*fade,hash(i+291));
  }
 }
}

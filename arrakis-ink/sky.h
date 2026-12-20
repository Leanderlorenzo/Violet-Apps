// A full solar day. The clock advances during the hunt and rests in menus.
// The cut across the sun and the penumbra on the moon have separate orbits.
static float solarTime,skyTurn,night,amber,dusk,solar,lunar,atten,az,alt;
static int phaseOfDay;
static const char *skyName[]={"DAYLIGHT","SOLAR ECLIPSE","SUNSET","NIGHT","LUNAR ECLIPSE","DAWN"};
static float clockPhase(float t){return t-184*fl(t/184);}
static void illumination(int cover){
 float t=cover?0:solarTime;
 solar=ramp(11,1.3f,absf(t-33));lunar=ramp(15,3,absf(t-123));
 // Full amber across NIGHT and LUNAR ECLIPSE. Always pale on the cover.
 amber=ramp(58,84,t)*ramp(181,160,t);
 night=ramp(69,89,t)*ramp(172,150,t);
 dusk=ramp(46,72,t)*ramp(90,77,t)+ramp(148,167,t)*ramp(184,167,t);
 atten=max(night,solar*.91f);
 phaseOfDay=t<22?0:t<44?1:t<58?0:t<84?2:t<108?3:t<138?4:t<160?3:t<181?5:0;
 az=angle((cover?0:skyTurn)+(night>.5f?.33f+.16f*sn((t-123)*.031f):-.416f-.51f*sn((t-33)*.03415f)));
 alt=night>.5f?.188f*ramp(76,96,t)*ramp(163,147,t):.174f*ramp(82,49,t)+.174f*ramp(158,182,t);
 horizonColor=blend(0xebb585,0xe67e48,dusk);
 horizonColor=blend(horizonColor,0x524153,solar);
 horizonColor=blend(horizonColor,blend(0x565369,0x774035,lunar),night);
}
// Solar eclipse darkens the pale desert too, so brightness alone is
// insufficient. Transports fly exclusively in the fully amber interval.
static int amberNight(void){return solarTime>=84&&solarTime<160;}
static void checkSky(void);
static void nextSky(float yaw){
 static const float marks[]={4,32,67,95,122,166};
 int p=(phaseOfDay+1)%6;solarTime=marks[p];skyTurn=0;illumination(0);
 skyTurn=angle(yaw-az-.26f);illumination(0);checkSky();
}
// Day and night lighting comes from the Ink palette. Only a solar
// eclipse dims the source luminance used to index those ramps.
static inline V relight(V day){
 if(solar<=.0001f)return day;
 float l=(day.x*.44f+day.y*.44f+day.z*.12f)/255,lit=l*l;
 V shadow=v(10+119*l+35*lit,9+54*l+32*lit,17+54*l+19*lit);
 return between(day,shadow,solar*.82f);
}
static U worldLight(U c){
 if(solar<=.0001f)return c|0xff000000;
 return tone(relight(pigment(c)));
}
static void stars(float t,float cutoff){
 float fade=max(solar*.82f,night)*ramp(.31f,.81f,atten);
 if(fade<=0)return;
 loop(i,3700){
  float a=angle(rand01(i+234)*TAU+.00085f*t-camYaw);
  if(absf(a)>1.51f)continue;
  float h=rand01(i+399)*1.57f+.022f;
  float x=CX+F*sn(a)/cs(a),y=HZ-F*h/cs(a);
  if(x<1||y<1||x>=W-2||y>=cutoff||y>=H-2||absf(angle(a+camYaw-az))<.065f&&absf(h-alt)<.069f)continue;
  int u=fl(x),b=fl(y);float light=fade*ramp(.081f,.19f,h)*(.16f+.84f*sq(rand01(i+741)))*(.88f+.12f*cs(now*2.5f+i));
  float size=bounded(unit,.65f,2);
  for(int j=-1;j<=2;j++)for(int k=-1;k<=2;k++){
   if((U)(b+j)>=(U)H||(U)(u+k)>=(U)W)continue;
   int at=(b+j)*W+u+k;
   float r2=(sq(x-u-k)+sq(y-b-j))/sq(size);
   page[at]=blend(page[at],i%7?0xffefda:0xffdda7,light*.67f/(1+3*r2*r2));
  }
 }
}
static V starLight(V sky,float x,float h,float t){
 float y=h-alt;
 float r=night>.5f?.051f:.043f;
 float d2=x*x+y*y,d=root(d2)/r;
 if(night<=.5f){
  float off=bounded((t-33)*.23f,-3.6f,3.6f);
  float md=root(sq(x/r-off)+sq(y/r+.058f*off));
  float total=ramp(1.45f,.08f,absf(off));
  float angle0=arc(x,y);
  float corona=.43f+.095f*sn(17*angle0+.6f)+.09f*cs(angle0*7)+.12f*sn(angle0*4+.3f);
  float glow=(1+.75f*total)/(1+5.6f*sq(d-.96f));
  V c=between(sky,v(255,206,127),sat(glow*(corona*total+.32f)));
  float pix=1.12f/(F*r);
  float light=ramp(1+pix,1-pix,d)*ramp(82,72,t)+ramp(1+pix,1-pix,d)*ramp(157,167,t);
  c=between(c,v(255,249,201),light);
  if(t>17&&t<49){
   float occ=ramp(.95f+pix,.95f-pix,md)*ramp(3.3f,1.85f,absf(off));
   c=between(c,between(sky,v(26,16,29),ramp(1.68f,.69f,absf(off))),occ);
   c=between(c,v(255,228,164),.61f*total*ramp(.14f,0,absf(d-.977f)));
  }
  return c;
 }
 float u=x/r,w=y/r;
 V c=between(sky,between(v(204,204,216),v(232,78,35),lunar),.25f/(1+sq(d)*.57f));
 if(d>1.1f)return c;
 float nz=root(max(0,1-d*d)),f=field(44*u+16*nz,49*w-14*nz);
 float mineral=.56f*f+.37f*field(u*112+f*.09f,w*138);
 V lit=v(239,214,166);
 lit=mul(lit,.73f+.26f*nz+mineral*.0038f);
 float sweep=root(sq(u-(t-123)*.192f)+sq(w+.32f));
 float shadow=ramp(1.86f,1.24f,sweep);
 lit=between(lit,mul(v(204,78,38),.51f+.37f*nz+.23f*w+mineral*.004f),shadow);
 return between(c,lit,ramp(1+.8f/(F*r),1-.8f/(F*r),d));
}
// Projection of an unbroken celestial sphere. All directional noise is
// periodic through the rear meridian and both layers fade into the same air.
static void sky(void){
 float t=solarTime;
 int end=bounded(HZ+H*.108f,0,H);
 for(int k=W*end;k<H*W;k++)page[k]=horizonColor;
 V air=pigment(horizonColor);
 loop(x,W){
  float slope=(x-CX)/F,sec=root(1+slope*slope);
  float sa=(fwd.x+slope*right.x)/sec,ca=(fwd.z+slope*right.z)/sec;
  float bearing=arc(sa,ca),a=angle(bearing-az);
  float nearSun=sq(sat(cs(a))),light=sq(nearSun)*ramp(.002f,.056f,alt);
  float at=bearing*(256.f/TAU);
  float rag=field(at*9,33+ca*4)*.000135f;
  float high=.018f+.064f*noise(sa*6,ca*6)+.015f*noise(sa*24,ca*24)+rag;
  float low=.009f+.033f*noise(sa*12+4,ca*12)+.004f*noise(sa*87,ca*87)+rag*.54f;
  float d=1/(F*sec);
  V top=between(pigment(0x8a4332),pigment(0xf5c595),.22f+light*.71f);
  V bottom=between(pigment(0xf1c692),pigment(0xffedc0),.21f+light*.8f);
  top=between(top,v(91,39,49),dusk);
  bottom=between(bottom,v(255,150,67),dusk);
  top=between(top,v(17,11,26),solar);bottom=between(bottom,v(108,56,47),solar);
  top=between(top,v(5,10,26),night);bottom=between(bottom,between(v(62,67,96),v(94,43,49),lunar),night);
  V far=relight(between(pigment(0xbd7957),pigment(0xfad7a3),.45f*light));
  V mid=relight(between(pigment(0x945539),pigment(0xeaba85),.42f*light));
  for(int y=0;y<end;y++){
   float h=(HZ-y)*d;
   if(h<-.031f){page[y*W+x]=horizonColor;continue;}
   float n=field(at*2+now*.14f+h*25,h*211+ca*25);
   float fall=1/(1+h*h*(16+36*night));
   V c=between(top,bottom,fall+.0029f*n);
   float veil=field(4*at+.56f*now+18*h,518*h-23*sa+n*.59f);
   float drift=sat(.39f+.021f*veil-.015f*n);
   c=along(c,v(1,.90f,.78f),(drift-.31f)*(13.6f-9.62f*atten)*ramp(.033f,.225f,h));
   float gap=sq(a)+sq(h-alt);
   c=between(c,v(255,231,175),(.73f-.66f*atten)*ramp(.003f,.052f,alt)/(1+44*gap));
   if(gap<.147f&&alt>.002f)c=between(c,starLight(c,a,h,t),ramp(.147f,.058f,gap)*ramp(.002f,.042f,alt));
   if(h<high+d)c=between(c,far,ramp(high+d,high-d,h)*.65f);
   if(h<low+d)c=between(c,mid,ramp(low+d,low-d,h)*.65f);
   page[y*W+x]=tone(between(c,air,ramp(.052f,.001f,h)));
  }
 }
 stars(t,end);
}

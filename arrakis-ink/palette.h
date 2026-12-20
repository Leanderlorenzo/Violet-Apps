// Pale Sand by day and Amber Haze at night. The ramps receive light
// separately before the pen, wind ripples, sand trails and lettering.
typedef struct {
 U sand[7], shell[6], vehicle[5];
 U ink,shade,fleck,plume,haze,rock,highlight;
} Palette;
static const Palette palettes[2]={
 {{0x78654a,0x948062,0xa69274,0xb7a482,0xc3b190,0xcebe9e,0xe3d1b1},
  {0x352e27,0x504538,0x675847,0x84765f,0xbca98e,0xfff5dc},
  {0x2e2a23,0x453f35,0x756756,0x97856f,0xcbb99b},
  0x26231f,0x67584a,0xfff9e9,0xf8ebd3,0xeaddc3,0x86755d,0xfffae9},
 {{0x381007,0x471507,0x561a07,0x662005,0x802b07,0x943d0a,0xc36312},
  {0x160b09,0x22100c,0x30130c,0x3e180b,0x7e3107,0xe78121},
  {0x1d100e,0x28100c,0x35130a,0x4e1e0a,0xa9430e},
  0x1b0d08,0x4c1b0b,0xffb63c,0xd67523,0xac450c,0x57200a,0xff9b23}
};

static Palette lightSet;
static void setPalette(void){
 const Palette *a=palettes,*b=palettes+1;
 loop(i,7)lightSet.sand[i]=blend(a->sand[i],b->sand[i],amber);
 loop(i,6)lightSet.shell[i]=blend(a->shell[i],b->shell[i],amber);
 loop(i,5)lightSet.vehicle[i]=blend(a->vehicle[i],b->vehicle[i],amber);
 lightSet.ink=blend(a->ink,b->ink,amber);
 lightSet.shade=blend(a->shade,b->shade,amber);
 lightSet.fleck=blend(a->fleck,b->fleck,amber);
 lightSet.plume=blend(a->plume,b->plume,amber);
 lightSet.haze=blend(a->haze,b->haze,amber);
 lightSet.rock=blend(a->rock,b->rock,amber);
 lightSet.highlight=blend(a->highlight,b->highlight,amber);
 lead=lightSet.ink;umber=lightSet.shade;cream=lightSet.plume;
 loop(i,7)clay[i]=blend(lightSet.sand[i],blend(lead,0x574e65,i*.098f),solar*.57f);
}
static void inkSky(int cover){
 float t=now*.005f;
 float skyH=cover?H*.371f:max(.18f*H,HZ);
 loop(x,W){
  float slope=(x-CX)/F,sec=root(1+slope*slope);
  float bearing=angle(camYaw+arc(slope,1));
  float horiz=cover?(x-CX)/(float)W:sn(bearing)*.94f;
  float center=sat(.85f-.83f*sq(horiz-.097f)+.19f*cs(bearing+.16f));
  float da=angle(bearing-az);
  int limit=cover?min(H,paperY[x]+1):min(H,floors[x]);
  // The sky wash varies slowly along a ray. Sample it in short spans,
  // retaining the full-resolution mask of rocks, craft and eclipses.
  int stride=mobilePass&&!(atten>0&&absf(da)<.16f&&alt>0)?6:1;
  for(int y=0;y<limit;y+=stride){
   int p=y*W+x;
   if(stride==1&&media[p]!=AIR)continue;
   float v0=cover?y/skyH:1-(HZ-y)/skyH;
   float a=field(horiz*21+2*t,v0*46+13+horiz*3)*.0074f+.5f;
   U c=0;
   if(amber<1){
    float haze=sat(.24f+.56f*center+.23f*v0+.12f*(a-.5f));
    c=blend(0xe4ddd2,0xf2f0e9,haze+.14f-.19f*v0);
    c=blend(c,0xe0d0b5,.27f*ramp(.81f,1,v0));
   }
   if(amber>0){
    float glow=.71f*center+.34f*ramp(.04f,.98f,v0)+.066f*(a-.5f)-.11f*sq(horiz*1.97f+.09f);
    U haze=blend(0x7c2f07,0xd76d24,glow);
    haze=blend(haze,0xde6b0c,.74f*ramp(.49f,.98f,v0)*center);
    c=blend(c,haze,amber);
   }
   // Keep the eclipse separate from the daily change in pigment.
   // Project the celestial disc on the same rays as the desert.
   if(solar>0)c=blend(c,0x34201e,solar*.72f);
   if(atten>0&&absf(da)<.16f&&alt>0){
    float h=(HZ-y)/(F*sec);
    float weight=atten*ramp(.003f,.072f,alt)*ramp(.16f,.086f,absf(da))*ramp(.16f,.086f,absf(h-alt));
    if(weight>0)c=blend(c,tone(starLight(pigment(c),da,h,solarTime)),weight);
   }
   for(int v=0;v<stride&&y+v<limit;v++,p+=W)if(media[p]==AIR)page[p]=c|0xff000000;
  }
 }
 if(!cover&&atten>.15f)stars(solarTime,HZ*.88f);
}

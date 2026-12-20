// Only the sand beside the treads moves. Sound, haptics and bearings
// can carry far beyond the last visible ripple.
static float amplitudes[176],trackReach;
static float trackFront(float t){
 float u=t*25;
 return 1.12f*ramp(1,0,absf(u))-.84f*ramp(1.13f,0,absf(u-1.2f))
        +.38f*ramp(1.24f,0,absf(u-2.76f));
}
static int activeField;
static void prepareField(int cover){
 activeField=!cover&&!scene.type&&rigPulse.i>=0&&rigPulse.audible&&rigPulse.scent>.015f;
 if(!activeField)return;
 trackReach=rigPulse.heavy?21.f:15.f;
 float tread=rigPulse.heavy?9.4f:5.8f;
 float amp=(.25f+.45f*dive+.14f*rigPulse.heavy)*rigPulse.power*(reduced?.28f:1);
 // Time each impact at its source. Cache one sample per eighth of a
 // metre so changing the viewpoint cannot drag the wave across a dune.
 loop(i,COUNT(amplitudes)){
  float radius=i*.125f;
  float travel=max(0,radius-tread);
  float t=rigPulse.age-travel*(.031f+.0014f*travel);
  float x=trackFront(t);
  if(rigPulse.heavy)x+=.79f*trackFront(t-.204f);
  amplitudes[i]=amp*x*ramp(trackReach,tread+1.2f,radius);
 }
}
static inline U spiceSand(U c,int x,int y,float z){
 if(!activeField||z<=1.f/74.f)return c;
 float d=1/z;
 float lateral=(x-CX)*d/F;
 float u=cam.x+fwd.x*d+right.x*lateral-rigPulse.origin.x;
 float v=cam.z+fwd.z*d+right.z*lateral-rigPulse.origin.z;
 float rr=u*u+v*v;
 if(rr>=sq(trackReach))return c;
 float pos=8*root(rr);
 int i=fl(pos);
 float strength=mix(amplitudes[i],amplitudes[i+1],pos-i);
 if(strength!=0){
  float k=strength*ramp(74,19,d);
  float f=field(.56f*u,.8f*v);
  c=blend(c,k>0?lightSet.fleck:lead,absf(k)*sat(.82f+.008f*f));
 }
 return c;
}
// The mineral is part of the dune. Scatter fixed facets on broken,
// wind-sorted ripples. The camera, wind and solar orbit move the glint,
// never the mineral. Integrate small highlights across adjacent pixels.
static void facet(float x,float z,float phase,float cut,float gain){
 V a=v(x,0,z),rel=sub(a,cam);
 float d=dot(rel,fwd);
 if(d<1||d>129||absf(dot(rel,right))>d*(CX+3)/F)return;
 float view=(rel.x*.76f+rel.z*.65f)/max(1,root(sq(rel.x)+sq(rel.z)));
 float tilt=phase+view*8.4f+az*.92f;
 float gust=sn(now*1.84f-.28f*x+.16f*z+phase*1.4f);
 float refl=sat(cs(tilt+(reduced?.06f:.65f)*gust));
 float peak=sq(sq(sq(sq(refl))));
 float tint0=.058f+.16f*cut+(.99f+.43f*(1-amber))*peak;
 float light=gain*ramp(129,37,d)*tint0;
 if(light<.057f)return;
 a.y=surface(x,z);
 V p=project(a);
 if(p.y<1||p.y>=H-1)return;
 float radius=bounded(.034f*F*p.z*(.57f+.63f*cut),.64f,1.1f*pen+.12f);
 // Retain a bright centre in the scaled Violet display. The bright
 // sky washes out a smaller point in daylight. Only the sun-facing
 // fraction of each bed needs the extra footprint.
 float noon=(1-amber)*(1-.74f*solar);
 float width=radius+.26f*peak+.27f+noon*(.14f+.78f*peak*(.56f+cut*.61f));
 width+=.15f*peak*ramp(.7f,1.2f,pen);
 int n=fl(width)+1;
 float inv=1/(width*width);
 float margin=.18f+d*(.012f+1.7f*d/F);
 // Amber edges and an occasional white-hot facet share the sand's
 // reflected light. Pale sand keeps the warmth at the very edge.
 U pearl=blend(0xecab5b,0xfff9dd,.13f+.87f*peak);
 if(cut>.58f)pearl=blend(pearl,0xfffffa,peak*.85f);
 U honey=blend(0xffba5a,0xfff0b1,.19f+.81f*peak);
 U shine=blend(pearl,honey,amber);
 for(int j=max(0,fl(p.y)-n);j<=min(H-1,fl(p.y)+n);j++)
 for(int i=max(0,fl(p.x)-n);i<=min(W-1,fl(p.x)+n);i++){
  float w=1-(sq(i-p.x)+1.2f*sq(j-p.y))*inv;
  if(w<=0)continue;
  int k=j*W+i;
  if(media[k]!=SAND||depth[k]<=0)continue;
  float dot0=absf(1.f/depth[k]-d)/margin;
  if(dot0>=1)continue;
  float f=light*ease(w)*(1-dot0*dot0);
  float exposed=ramp(mix(73,9,amber),mix(138,51,amber),(page[k]>>8)&255);
  U glimmer=blend(0xeaa553,shine,.21f+.83f*ease(w));
  page[k]=blend(page[k],glimmer,f*(.25f+.83f*exposed));
 }
}
static void spiceBeds(void){
 float luster=(1-.63f*solar)*(1-.17f*amber)*(1-.14f*lunar);
 loop(k,COUNT(beds)){
  Bed bed=beds[k];
  if(!bed.seed||sq(bed.x-cam.x)+sq(bed.z-cam.z)>sq(230))continue;
  // Partition the drift into overlapping windrows separated by clean sand.
  float scale=bed.heavy?1.24f:1;
  loop(j,13){
   U s=hash(bed.seed+1639*j);
   float drift=(j-6)*10.f,stagger=16*rand01(s+34)-8;
   float span=18+22*rand01(s+53);
   float band=rand01(s+33)*TAU;
   float amount=(.78f+.39f*rand01(s))*(1-.39f*sq(drift/60));
   loop(i,503){
    U q=s+97*i;
    float t=rand01(q)*2-1;
    float cross=rand01(q+13)-rand01(q+14);
    float b=t*span+stagger;
    float curl=sn(.22f*b+band);
    float a=drift+cross*(4.1f+2.85f*curl)+2.84f*sn(.134f*b+band)+1.07f*curl;
    float x=bed.x+scale*(.813f*b-.582f*a);
    float z=bed.z+scale*(.582f*b+.813f*a);
    float strength=luster*amount*(1-t*t)*(.92f+.29f*sn(b*.57f+band)+.21f*curl);
    facet(x,z,TAU*rand01(q+2),rand01(q+3),strength);
   }
  }
 }
}

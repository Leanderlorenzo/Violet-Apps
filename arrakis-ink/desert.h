// A connected, asymmetric dune field. Phase warps with the two wind directions.
// Ground evaluation is shared by the renderer, footprint solver and contact physics.
static float noise(float x,float y){
 int i=fl(x),j=fl(y);float a=x-i,b=y-j;
 a=a*a*(3-2*a);b=b*b*(3-2*b);
 U k=i*1627u+j*3593u;
 return mix(mix(rand01(k),rand01(k+1627),a),mix(rand01(k+3593),rand01(k+5220),a),b);
}
// Transverse dunes form in two overlapping wind systems. A sharp convex
// crest spills onto a short lee slope, then blends into the next basin.
static U world=313;
static float sand(float x,float z){
 float shift=ramp(134,555,max(absf(x),absf(z)));
 x+=195+shift*((int)(world&127)-57)*.84f;
 z+=221+shift*((int)((world>>8)&127)-1)*.68f;float a=.0107f*x+.0063f*z,b=.0104f*z-.0033f*x;
 float basin=sn(a+.63f*sn(b))+.62f*sn(b*1.37f-a*.48f);
 float crosswind=sn(b*2.42f+.61f*sn(a*2.08f));
 float p=a*2.61f+1.48f*crosswind+.51f*sn(a*3.37f-b*2.89f)+.21f*sn(6.7f*b+basin);
 float k=sn(p+.46f*sn(p+.86f));
 float ridge=.93f-root(1.002f-k);
 float sub=p*2.12f-3.6f*b+.67f*sn(6*a+crosswind*2);
 float h=(9.4f+2.64f*sn(b*2.1f))*ridge+6.5f*basin+.86f*sn(sub)+.36f*sn(a*9+5.1f*b+crosswind*1.8f)+.08f*sn(sub*2.7f);
 return h+23*(noise(x*.0022f+8,z*.0022f-6)-.5f);
}
static V land(float x,float z){return v(x,sand(x,z),z);}
static V ground(V p){return land(p.x,p.z);}
static V lift(V p,float h){p.y+=h;return p;}
// Domain-warped mineral deposits and wind ripples, evaluated in world space.
// The periodic table stores scalar field coefficients. No colour images or screen noise.
static int8_t flow[65536],wind[65536];
static float slopeTable[2048];
static void erosion(void){
 // Directional slope over one cycle of a wind-cut slip face.
 loop(k,2048){
  float a=TAU*k/2048.f;
  float n=cs(a)*(.94f+.74f*sn(a))+.33f*sn(2*a-.12f);
  slopeTable[k]=n*8.7f-2.14f*sq(sat(-cs(a)));
 }
 loop(y,256)loop(x,256){
  float a=0,b=0;
  for(int n=4;n<=128;n*=2){
   float u=x*(n/256.f),w=y*(n/256.f);
   int i=fl(u),j=fl(w),s=(i+1)%n,t=(j+1)%n;
   float f=mix(mix(rand01(j*n+i),rand01(j*n+s),u-i),mix(rand01(t*n+i),rand01(t*n+s),u-i),w-j);
   a+= (f-.5f)*(n<=16?53:30);
   b+=(f-.5f)*(n<16?16:46);
  }
  flow[y*256+x]=bounded(a,-115,115);wind[y*256+x]=bounded(b,-115,115);
 }
}
static inline int ix(int x,int z){return (x&255)|((z&255)<<8);}
static inline float field(float x,float z){
 int a=fl(x),b=fl(z);
 return mix(mix(flow[ix(a,b)],flow[ix(a+1,b)],x-a),mix(flow[ix(a,b+1)],flow[ix(a+1,b+1)],x-a),z-b);
}
// Micro-relief on the solid itself, indexed by world-space intersection.
static float materialGain;
#include "carapace.h"
#include "foundry.h"
#include "sky.h"
static inline U shade(U c,int x,int y,float q){
 float d=1/q;
 if(material==HIDE)return chitin(c,x,y,d);
 float across=(x-CX)*d/F;
 float u=cam.x+fwd.x*d+right.x*across;
 float w=cam.z+fwd.z*d+right.z*across;
 float h=cam.y+(HZ-y)*d/F;
 float s=u+.59f*w;
 float n;
 if(material==ROCK){
  float reach=(1-ramp(175,1700,d));
  float j=field(s*.129f,h*.091f+w*.084f);
  float base=h+.037f*j+.96f*sn(s*.132f+w*.074f);
  float bed=field(s*.094f+w*.07f,base*1.89f);
  float cut=field(s*1.146f+j*.039f,w*.74f+h*.154f);
  float flake=field(s*2.17f+bed*.064f,w*1.16f+h*.78f);
  float split=sat((cut-23)*.055f);
  float rim=sat(1-absf(cut-24)*.148f);
  float fault=sat(1-absf(bed+6)*.14f);
  n=(.39f*j+.24f*bed+.31f*flake-29*split-11*fault+12*rim)*reach;
  if(d<295){
   float l=field(s*5.91f+cut*.15f,4.41f*h+w*3.09f);
   n+=.28f*l*ramp(295,95,d);
  }
  // Fractures interrupt the soft bands of iron oxide. The rock's
  // windward ridges keep a warm reflected light even at a low sun angle.
  float face=field(.32f*s+.218f*w,.114f*h+.08f*s);
  float strata=ramp(-18,9,face+.49f*j-.342f*cut+.27f*bed);
  float ridge=sat(1-absf(4+face+.41f*bed+.72f*cut)*.084f);
  V rock=pigment(c);
  rock=between(rock,v(78,35,34),.23f*(1-strata)*reach*materialGain*(1-solar));
  float heat=strata*ramp(1,34,h)*reach;
  rock=along(rock,v(53,23,5),heat*sq(1-solar));
  n+=reach*(ridge*16-12*(1-strata));
  return tone(along(rock,v(1,.77f,.57f),n*materialGain));
 }else if(material==ALLOY){
  if(machineryDetail<=.02f)return c;
  return weather(c,v(u,h,w));
 }else{
  n=flow[ix(fl(s*67+63*h),fl(w*56-14*h))]*.155f+wind[ix(fl(s*169),fl((h-w)*99))]*.086f;
 }
 return tint(c,n);
}
static float heat;
static V bow,direction,scar;
static float radius,dig,churn,surge,breakTime;
typedef struct{V p;float r,spread,force,age,life;} Front;
static Front fronts[5];
static int ringBuf;
static void wavefront(V p,float size,float force,float life){
 fronts[ringBuf]=(Front){p,size,.55f*size,force,0,life};ringBuf=(ringBuf+1)%COUNT(fronts);
}
static void pressure(float dt){
 loop(i,COUNT(fronts)){
  Front *r=fronts+i;if(r->age>=r->life)continue;
  r->age+=dt;
  // Preserve the first kick, then let compression of the loose sand
  // brake the crest. Position and velocity both ease out continuously.
  float k=sat(r->age/r->life);
  r->spread=.55f*r->r+(12+6*r->r)*r->life*k/(1+2.25f*k);
 }
}
// Deposits carry signed height, age and cell identity. Stored in world
// coordinates, these furrows persist behind the crawler and slowly refill.
typedef struct{int x,z;float stamp,h;} Furrow;
static Furrow rut[256*256];
static void trench(V p,float w,float power){
 int i=fl(p.x*2),j=fl(p.z*2),a=(int)(2*w)+2;
 for(int u=i-a;u<=i+a;u++)for(int v=j-a;v<=j+a;v++){
  float d=(sq(.5f*u-p.x)+sq(.5f*v-p.z))/(w*w);
  if(d>=1)continue;
  Furrow *r=&rut[ix(u,v)];
  float depth=-power*sq(1-d);
  if(r->x==u&&r->z==v&&r->h<depth&&now-r->stamp<1.2f)continue;
  *r=(Furrow){u,v,now,depth};
 }
}
static float depression(int x,int z){
 Furrow*r=&rut[ix(x,z)];float dt=now-r->stamp;
 return x==r->x&&z==r->z&&dt<11&&dt>=0?r->h*ramp(11,3,dt):0;
}
static float tracks(float x,float z){
 x*=2;z*=2;int u=fl(x),v=fl(z);
 return mix(mix(depression(u,v),depression(u+1,v),x-u),mix(depression(u,v+1),depression(u+1,v+1),x-u),z-v);
}
static float basinRadius,collapse;
static float wakeLift(float d,float size,float depth){
 float reach=11+min(7,size*1.37f)+2*depth;
 float phase=d*3.24f-now*18;
 return (.012f+.014f*depth)*ramp(reach,3,d)*ramp(.4f,2,d)*
        (sn(phase)+.32f*sn(1.74f*phase+.7f));
}
static float surface(float x,float z){
 float h=sand(x,z);
 float off2=sq(x-bow.x)+sq(z-bow.z);
 if(radius<=0)return h;
 if(off2<3600)h+=tracks(x,z)*ramp(3600,2025,off2);
 if(off2>sq(46+12*radius))return h;
 loop(i,COUNT(fronts)){
  Front f=fronts[i];if(f.age>=f.life)continue;
  float off=sq(x-f.p.x)+sq(z-f.p.z);
  float w=.49f+.42f*f.r+.055f*f.spread;
  if(off>sq(f.spread+2*w))continue;
  float d=(root(off)-f.spread)/w;
  float amp=ramp(0,.065f,f.age)*sq(1-f.age/f.life)*f.force;
  h+=f.r*amp*(.57f*sq(sat(1-d*d))-.21f*sq(sat(1-sq(d+1.1f))));
 }
 // A shallow packet of compression waves moves with the head. Taper
 // it off locally so passing a patrol never launches a distant shockwave.
 if(basinRadius<=0&&off2<sq(11+min(7,radius*1.37f)+2*dig)){
  float d=root(off2);
  h+=wakeLift(d,radius,dig);
 }
 if(basinRadius>0){
  float dx=(x-bow.x)/basinRadius,dz=(z-bow.z)/basinRadius;
  float d=root(off2)/basinRadius;
  if(d>2)return h;
  d*=.964f+.071f*noise(3.47f*dx,3.47f*dz)+.021f*sn(dx*7-dz*4+collapse*2);
  float crater=-.54f*sq(sat(1-d*d*.65f))+.22f*sq(sat(1-sq((d-1.11f)*2.36f)));
  return h+basinRadius*crater*collapse;
 }
 float a=(x-bow.x)/radius,b=(z-bow.z)/radius;
 if(a*a+b*b>116)return h;
 float rear=a*direction.x+b*direction.z;
 float lateral=a*direction.z-b*direction.x+.23f*sn(churn+.98f*rear);
 float d=sq(lateral)+sq(max(0,rear));
 float bank=sq(sat(1-1.2f*sq(root(d)-1.18f)));
 float rise=.86f*dig*sq(sat(1-.19f*d))-.25f*(1-dig)*sat(1-d);
 rise+=bank*(.34f+.042f*sn(7*rear+churn*3)+.065f*sn(11*lateral+churn))*(1-.57f*dig);
 return h+radius*rise*ramp(-9,-3,rear);
}
typedef struct{float y,h,r,g,b,bend,height;} Ridge;
static Ridge strip[2][MAXW+2];
static int floors[MAXW];
// Lazy world-space visibility cache. A low sun reaches across several ridges.
// Only the near field needs fine soft shadows.
typedef struct{int x,z;float visibility;} ShadeCell;
static ShadeCell lightMap[256*256];
static float visibility(int i,int j){
 ShadeCell *m=&lightMap[ix(i,j)];
 if(m->x==i+1&&m->z==j+1&&m->visibility>=.001f)return m->visibility;
 float x=i*1.47f,z=j*1.47f,h=sand(x,z);
 float diff=0;
 for(float l=3.8f;l<=94;l*=1.74f){
  float y=sand(x+l*sun.x,z+l*sun.z);
  diff=max(diff,(y-h)/l);
 }
 *m=(ShadeCell){i+1,j+1,.001f+.999f*ramp(.284f,.176f,diff)};
 return m->visibility;
}
static float shadowLight(float x,float z){
 x*=1/1.47f;z*=1/1.47f;
 int i=fl(x),j=fl(z);
 return mix(mix(visibility(i,j),visibility(i+1,j),x-i),mix(visibility(i,j+1),visibility(i+1,j+1),x-i),z-j);
}
static Ridge dune(float x,float z,float q,float y,float dx,float dz,float haze){
 float light=(sun.y-dx*sun.x-dz*sun.z)/root(1+dx*dx+dz*dz);
 float occ=1;
 if(q>.0075f&&light>0)occ=mix(1,shadowLight(x,z),ramp(.0075f,.011f,q));
 // The two grain sizes separate along the lee face. The high, exposed
 // shoulders pick up a narrow strip of sky light.
 float a=x*.81f+z*.586f,b=z*.81f-x*.586f;
 float iron=field(a*.57f+.27f*y,b*.29f);
 float sweep=field(a*.31f+.064f*iron,b*1.12f+.18f*y);
 float fine=sn(x*.032f-z*.019f+.24f*y)*.092f+sn(.029f*z+.031f*x)*.035f;
 float slope=ramp(-.32f,.34f,light);
 float stain=(.14f*iron+.19f*sweep)*(1-haze);
 float warmth=sn(.144f*iron+sweep*.085f)*.027f;
 float bend=0,ridge=0;
 if(q>.01538f){
  float s=field(2.27f*a+b*.54f,3.11f*b);
  float s1=field(1.25f*a,.812f*b-.114f*s);
  bend=.136f*s+.092f*s1+1.78f*sn(.62f*a+b*.18f);
  float shade=sat(.89f+light*.43f);
  ridge=(.408f+1.045f*ramp(-46,42,s1+1.14f*s))*shade*ramp(49,14,1/q);
  stain+=ramp(65,28,1/q)*(.183f*s+.084f*s1);
  y+=ramp(52,10,1/q)*.00081f*s;
 }
 V shade=between(v(79,37,33),v(187,93,55),.18f+.71f*slope+fine+warmth);
 V hot=between(v(181,84,38),v(255,216,149),ramp(-.073f,.721f,light)+fine*.54f+.024f);
 float exposure=ramp(-.06f,.15f,light)*occ;
 V c=between(shade,hot,exposure);
 c=along(c,v(1,1.16f,.77f),stain);
 // Forward scatter off a sun-facing crest and warm bounce under the ridge.
 float grazing=sat((dx*fwd.x+dz*fwd.z)*-1.95f);
 float scatter=sq(grazing)*(.29f+.71f*sat(dot(sun,fwd)));
 c=between(c,v(255,194,113),.26f*scatter+.07f*ramp(.26f,.07f,occ));
 c=between(c,v(244,191,129),haze);
 return (Ridge){HZ+(cam.y-y)*F*q,y,c.x,c.y,c.z,bend,ridge};
}
static void landscape(void){
 for(int i=0;i<W*H;i++){depth[i]=0;media[i]=AIR;mist[i]=0;}brush=0;
 materialGain=1-.46f*solar;
 heat=.5f+.5f*sn(cam.z*.007f+cam.x*.002f-.81f);
 loop(i,W*H)page[i]=0xfff3f3c3;
 int cols=basinRadius>0?bounded(W*.32f,145,312):bounded(W*.171f,102,228),steps=0;
 loop(i,W)floors[i]=H;
 float z=max(.37f,(cam.y-sand(cam.x,cam.z))*.36f),prev=0;
 float scale=(float)W/cols,inv=1.f/F;
 while(z<2260){
  float q=1/z,dz=z-prev;
  Ridge *a=strip[steps&1],*b=strip[1-(steps&1)];
  V center=along(cam,fwd,z);
  float haze=mix(fogginess(z),1,ramp(830,1520,z)),gap=scale*inv*z;
  float height[MAXW+4];
  for(int i=-1;i<=cols+1;i++){
   V p=along(center,right,(scale*i-CX)*inv*z);
   height[i+1]=surface(p.x,p.z);
  }
  for(int i=0;i<=cols;i++){
   float slope=(scale*i-CX)*inv;
   V p=along(center,right,slope*z);
   float lateral=(height[i+2]-height[i])*(.5f/gap);
   float along=steps?(height[i+1]-b[i].h)/dz-slope*lateral:0;
   float dx=lateral*right.x+along*fwd.x,dz0=lateral*right.z+along*fwd.z;
   a[i]=dune(p.x,p.z,q,height[i+1],dx,dz0,haze);
  }
  if(steps){
   for(int i=0;i<cols;i++){
    Ridge *r=&a[i],*s=&b[i];
    int first=fl(i*scale),last=i==cols-1?W:fl((i+1)*scale);
    float invS=1.f/(last-first);
    for(int x=first;x<last;x++){
     float t=(x-first)*invS;
     float yt=mix(r->y,r[1].y,t);
     int l=max(0,fl(yt)+1),e=floors[x];
     if(l>=e)continue;
     float yb=mix(s->y,s[1].y,t),invy=1/max(.001f,yb-yt);

     V c0=v(mix(r->r,r[1].r,t),mix(r->g,r[1].g,t),mix(r->b,r[1].b,t));
     V c1=v(mix(s->r,s[1].r,t),mix(s->g,s[1].g,t),mix(s->b,s[1].b,t));
     float u0=mix(r->bend,r[1].bend,t),u1=mix(s->bend,s[1].bend,t);
     float h0=mix(r->h,r[1].h,t),h1=mix(s->h,s[1].h,t);
     float pos=(x-CX)*inv,wx=fwd.x+right.x*pos,wz=fwd.z+right.z*pos;
     float prevq=1/prev;
     float start=min(1,(l-yt)*invy),dc=(prevq-q)*invy,d=q+(prevq-q)*start;

     // Reuse the smooth ripple term along short spans on phone screens.
     // The terrain silhouette and depth are still evaluated on every row.
     int hop=mobilePass&&q>.01538f&&e-l>=4?2:1;
     for(int y=l;y<e;y+=hop,d+=hop*dc){
      float f=sat((y-yt)*invy);
      float dist=1/d;
      float xx=cam.x+dist*wx,zz=cam.z+dist*wz;
      V c=between(c0,c1,f);
      // The red channel carries local relief into the sand material.
      // Wind packs the surface into shallow ridges. They are measured in
      // world metres so they slide beneath the camera without swimming.
      c.x=128;
      if(dist<65){
       float b=xx*.813f+zz*.582f,a=zz*.813f-xx*.582f;
       float m=field(1.7f*b+.008f*flow[ix(fl(8*b),fl(12*a))],3.4f*a);
       c.y+=.28f*m+.11f*flow[ix(fl(11*b),fl(26*a+.022f*m))];
       float gain=sat((F*d*d*max(1,cam.y-mix(h0,h1,f))-5)*.054f);
       if(gain>.01f){
        float eddy=sn(.65f*b+.36f*a)+.39f*sn(1.41f*b-.82f*a);
        float spread=ramp(-.61f,.66f,sn(.74f*a+.24f*b)+sn(.91f*b-.35f*a)+.025f*m);
        float phase=11.9f*a+1.94f*eddy+1.67f*sn(1.56f*a-.38f*b)+.016f*m;
        float h=sn(phase);
        float slope=cs(phase)*sq(sat(.54f+.52f*h));
        c.x+=gain*spread*109*slope;
       }
      }
      int k=y*W+x;
      page[k]=tone(c);media[k]=SAND;
      depth[k]=d;
      if(hop==2&&y+1<e){
       depth[k+W]=d+dc;media[k+W]=SAND;
       c.y+=(c1.y-c0.y)*(sat(f+invy)-f);
       page[k+W]=tone(c);
      }
     }
     floors[x]=l;
    }
   }
  }
  prev=z;z+=.072f+z*(basinRadius>0&&z<11*basinRadius?.0125f:W>900?.022f:.030f);steps++;
 }
}

// Each formation occupies an exclusion zone. The boundary is also used
// by patrol route planning, pursuit and the camera, in the same coordinates.
typedef struct {V p;float r,h;U id;} Mesa;
static Mesa mesas[49];static int nMesas,rockX,rockZ;
static void formations(int start,V center){
 int i=fl((center.x+410)/820),j=fl((center.z+410)/820);
 if(!start&&i==rockX&&j==rockZ)return;
 nMesas=0;rockX=i;rockZ=j;
 for(int u=i-3;u<=i+3;u++)for(int w=j-3;w<=j+3;w++){
  U id=hash(u*57271u+w*9139u+world);
  float x=(u+.58f*rand01(id+23)-.29f)*820,z=(w+.59f*rand01(id+7)-.29f)*820;
  float r=67+87*rand01(id+3),h=65+rand01(id+4)*144;
  if(u==0&&w==1){x=-325;z=604;r=157;h=217;id=7911;}
  else if(u==1&&w==1){x=640;z=777;r=124;h=119;id=577;}
  else if((u==0&&w==0)||id%4==1)continue;
  // Keep the complete visible radius even at a sector corner.
  if(sq(i*820.f-x)+sq(j*820.f-z)>sq(2880)||nMesas>=COUNT(mesas))continue;
  mesas[nMesas++]=(Mesa){land(x,z),r,h,id};
 }
}
static int blocked(V p,float pad){
 loop(i,nMesas)if(sq(p.x-mesas[i].p.x)+sq(p.z-mesas[i].p.z)<sq(mesas[i].r+pad))return i;
 return -1;
}
static float skirt(float a,V p,float pad,float rate){
 int i=blocked(p,pad);
 if(i<0)return a;
 V n=sub(p,mesas[i].p);
 float across=angle(arc(n.x,n.z)-a);
 float change=absf(across)-1.42f;
 if(change<=0)return a;
 return angle(a+(across>=0?1:-1)*min(change,rate));
}

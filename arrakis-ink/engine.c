// Arrakis. The world is in metres, with +Y up and yaw zero looking along +Z.
#include <stdint.h>
typedef uint32_t U;
typedef uint8_t B;
#define PI 3.14159265359f
#define TAU 6.28318530718f
#define COUNT(x) ((int)(sizeof(x)/sizeof(x[0])))
#define loop(i,n) for(int i=0;i<(n);i++)
#ifdef __wasm__
void *memset(void*d,int v,unsigned long n){B*a=d;while(n--)*a++=v;return d;}
void *memcpy(void*d,const void*s,unsigned long n){B*a=d;const B*b=s;while(n--)*a++=*b++;return d;}
#endif
static inline float min(float a,float b){return a<b?a:b;}
static inline float max(float a,float b){return a>b?a:b;}
static inline float bounded(float a,float lo,float hi){return min(max(a,lo),hi);}
static inline float sat(float a){return bounded(a,0,1);}
static inline float absf(float a){return __builtin_fabsf(a);}
static inline float root(float a){return __builtin_sqrtf(a);}
static inline int fl(float x){int i=x;return i-(i>x);}
static inline float mix(float a,float b,float f){return a+(b-a)*f;}
static inline float ease(float x){x=sat(x);return x*x*(3-2*x);}
static inline float ramp(float a,float b,float x){return ease((x-a)/(b-a));}
static inline float sq(float x){return x*x;}
static U hash(U n){n^=n>>16;n*=0x7feb352d;n^=n>>15;n*=0x846ca68b;n^=n>>16;return n;}
static float rand01(U n){return (hash(n)>>8)*(1.f/16777216.f);}
static U seed=33;
static float rnd(void){return rand01(++seed);}
static float wave[8193];
static void waves(void){
 double a=0,b=1;loop(i,8193){wave[i]=a;double o=a;a=a*.99999970586288222+b*.0007669903187427045;b=b*.99999970586288222-o*.0007669903187427045;}
}
static inline float sn(float a){
 // Reduce the phase before converting large accumulated distances to table indices.
 if(absf(a)>1500000.f)a-=TAU*fl(a/TAU);
 a*=8192.f/TAU;int i=fl(a);return mix(wave[i&8191],wave[(i&8191)+1],a-i);}
static inline float cs(float a){return sn(a+PI*.5f);}
static float angle(float a){return a-TAU*fl((a+PI)/TAU);}
static float approach(float a,float b,float speed){return a+bounded(b-a,-speed,speed);}
static float arc(float x,float z){
 float a=absf(x),b=absf(z),t=min(a,b)/(max(a,b)+.000001f),tt=t*t;
 float q=t*(.999866f+tt*(-.3302995f+tt*(.180141f+tt*(-.085133f+.0208351f*tt))));
 if(a>b)q=PI*.5f-q;
 if(z<0)q=PI-q;
 return x<0?-q:q;
}
typedef struct{float x,y,z;} V;
static inline V v(float x,float y,float z){return (V){x,y,z};}
static inline V add(V a,V b){return v(a.x+b.x,a.y+b.y,a.z+b.z);}
static inline V sub(V a,V b){return v(a.x-b.x,a.y-b.y,a.z-b.z);}
static inline V mul(V a,float n){return v(a.x*n,a.y*n,a.z*n);}
static inline V along(V a,V b,float n){return add(a,mul(b,n));}
static inline V between(V a,V b,float n){return along(a,sub(b,a),n);}
static inline float dot(V a,V b){return a.x*b.x+a.y*b.y+a.z*b.z;}
static inline V cross(V a,V b){return v(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x);}
static inline float len(V a){return root(dot(a,a));}
static inline V norm(V a){return mul(a,1.f/max(len(a),.00001f));}
static inline V dir(float a){return v(sn(a),0,cs(a));}
static inline V side(V a){return v(a.z,0,-a.x);}
static const V up={0,1,0};
static inline U rgb(int a,int b,int c){return 0xff000000|(a<<16)|(b<<8)|c;}
static inline U tint(U c,int a){
 int r=((c>>16)&255)+a,g=((c>>8)&255)+a,b=(c&255)+a;
 return rgb(bounded(r,0,255),bounded(g,0,255),bounded(b,0,255));
}
static inline U over(U a,U b,int n){
 U rb=a&0xff00ff,g=a&0xff00;
 return 0xff000000|((rb+((((b&0xff00ff)-rb)*n)>>8))&0xff00ff)|((g+((((b&0xff00)-g)*n)>>8))&0xff00);
}
static inline U blend(U a,U b,float f){return over(a,b,(int)(256*sat(f)));}
static inline V pigment(U c){return v((c>>16)&255,(c>>8)&255,c&255);}
static inline U tone(V a){return rgb(bounded(a.x,0,255),bounded(a.y,0,255),bounded(a.z,0,255));}
#ifdef PHONE
enum{MAXW=720,MAXH=1528,PIXELS=720*1528};
#else
enum{MAXW=1920,MAXH=2160,PIXELS=1920*1440};
#endif
static U page[PIXELS];
static float depth[PIXELS];
enum {AIR,SAND,TUFF,COAT,RIG,RIND,WELL,FANG,SPOOR,BAND_A,BAND_B,RUBBLE,MANTLE,GRAPHITE,CERAMIC,VISOR,GLINT,IRIS,OBSIDIAN,WEAVE,COCKLE,KEEL};
static B media[PIXELS], mist[PIXELS];
static int brush;
static inline int medium(void);
static int W=MAXW,H=PIXELS/MAXW;
static float F,HZ,CX,camYaw,unit,now;
static V cam,right,fwd;
static int wide;
static int mobilePass;
static float stickX,stickY;
// Input, menus and type always use the display grid. Only the cost of
// the moving world varies with the device's sustained rendering speed.
static int renderW,renderH;
static float detail=1;
void sceneScale(float q){detail=bounded(q,.34f,1);}
static void layout(int w,int h){
 W=w;H=h;CX=w*.5f;unit=min(h/720.f,w/940.f);wide=w>1.15f*h;
}
void size(int w,int h){
 w=bounded(w,160,MAXW);h=bounded(h,160,min(MAXH,PIXELS/w));
 float sx=(float)w/W,sy=(float)h/H;
 stickX*=sx;stickY*=sy;layout(w,h);
}
static inline int surfaceAt(int x,int y){
 if((renderW==W&&renderH==H)||!renderW)return media[y*W+x];
 return media[(y*renderH/H)*renderW+x*renderW/W];
}
static void camera(V eye,float yaw,float focal,float horizon){
 cam=eye;camYaw=yaw;fwd=dir(yaw);right=side(fwd);F=focal;HZ=horizon;
}
static inline float zdist(V p){return dot(sub(p,cam),fwd);}
static int casting;static V footPlane,planeN;
static B umbra[PIXELS];
static int minCastX,maxCastX,minCastY,maxCastY;
static const V sun={-.811f,.235f,.536f};
static inline V project(V a){
 if(casting){
  float h=dot(sub(a,footPlane),planeN);
  a=along(a,sun,-max(h,0)/max(.32f,dot(sun,planeN)));
 }
 a=sub(a,cam);float z=dot(a,fwd);
 if(z<.12f)return v(0,0,-1);
 float d=1.f/z;return v(CX+F*d*dot(a,right),HZ-F*d*a.y,d);
}
static U horizonColor;
static U worldLight(U c);
static void pixel(int x,int y,float d,U c,float a){
 if((U)x>=(U)W||(U)y>=(U)H)return;
 int p=y*W+x;
 if(d<depth[p])return;
 if(a>.65f)depth[p]=d; if(a>.44f)media[p]=medium();
 page[p]=blend(page[p],worldLight(c),a);
}
// Perspective depth for every triangle including the moving throat vanes.
enum {PLAIN,ROCK,ALLOY,SHELL,HIDE};
static int material;
static inline int medium(void){return brush?brush:material==ROCK?TUFF:material==ALLOY?RIG:material>=SHELL?RIND:COAT;}
static inline U shade(U c,int x,int y,float z);
static void tri(V a,V b,V c,U col){
 if(min(a.z,min(b.z,c.z))<0)return;
 if(a.y>b.y){V t=a;a=b;b=t;}if(b.y>c.y){V t=b;b=c;c=t;}if(a.y>b.y){V t=a;a=b;b=t;}
 if(a.y>=H||c.y<0||min(a.x,min(b.x,c.x))>=W||max(a.x,max(b.x,c.x))<0)return;
 int y0=max(0,fl(a.y)+1),y1=min(H,fl(c.y)+1),yb=bounded(fl(b.y)+1,y0,y1);
 if(y1<=y0)return;
 float ac=(c.x-a.x)/(c.y-a.y),az=(c.z-a.z)/(c.y-a.y);
 float w=b.x-a.x-ac*(b.y-a.y);
 if(absf(w)<.0001f)return;
 float dz=(b.z-a.z-az*(b.y-a.y))/w;
 if(!casting){
  col=worldLight(col);
  if(material==ROCK&&a.z+b.z+c.z<.0025f)col=blend(col,horizonColor,ramp(1200,1990,3/(a.z+b.z+c.z)));
 }
 loop(i,2){
  int y=i?yb:y0,end=i?y1:yb;
  if(y>=end)continue;
  V u=i?b:a,t=i?c:b;
  float ab=(t.x-u.x)/(t.y-u.y);
  float x=a.x+(y-a.y)*ac,x2=u.x+(y-u.y)*ab,d=a.z+(y-a.y)*az;
  for(;y<end;y++,x+=ac,x2+=ab,d+=az){
   int l=max(fl(min(x,x2))+1,0),r=min(W,fl(max(x,x2))+1);
   float z=d+(l-x)*dz;
   if(casting){
    if(l>=r)continue;
    minCastX=min(minCastX,l);maxCastX=max(maxCastX,r);
    minCastY=min(minCastY,y);maxCastY=max(maxCastY,y+1);
    for(int p=y*W+l,e=y*W+r;p<e;p++,z+=dz)
     if(!umbra[p]&&absf(depth[p]-z)<.17f*z){
      umbra[p]=1;
     }
   }else for(int p=y*W+l,e=y*W+r;p<e;p++,z+=dz)if(z>depth[p]){depth[p]=z;media[p]=medium();page[p]=col|0xff000000;}
  }
 }
}
static void quad(V a,V b,V c,V d,U col){tri(a,b,c,col);tri(c,d,a,col);}
// A tapered strand in 3D. Used for shell fissures, teeth, sand streaks and rigging.
static void fiber(V a,V b,float w0,float w1,U ink,float opacity){
 if(casting||a.z<0||b.z<0||min(a.x,b.x)>W+10||min(a.y,b.y)>H+10||max(a.x,b.x)<-10||max(a.y,b.y)<-10)return;
 int swap=absf(a.x-b.x)<absf(a.y-b.y);
 if(swap){a=v(a.y,a.x,a.z);b=v(b.y,b.x,b.z);}
 if(a.x>b.x){V t=b;b=a;a=t;float s=w0;w0=w1;w1=s;}
 int start=max(0,fl(a.x+.5f)),end=min(swap?H:W,fl(b.x+.5f));
 float k=1/max(b.x-a.x,.01f);
 for(int x=start;x<end;x++){
  float t=sat((x-a.x)*k),y=mix(a.y,b.y,t),z=mix(a.z,b.z,t)*1.001f;
  float w=mix(w0,w1,t)*.5f;
  int lo=max(0,fl(y-w+.5f)),hi=min(swap?W:H,fl(y+w+.5f)+1);
  for(int j=lo;j<hi;j++){
   float alpha=min(1,min(w*2,w+.5f-absf(j-y)));
   if(alpha>0)pixel(swap?j:x,swap?x:j,z,ink,alpha*opacity);
  }
 }
}
static void line3(V a,V b,float w,U c){fiber(project(a),project(b),w,w,c,1);}
static float fogginess(float z){return 1-1/(1+.00123f*max(0,z-22)+sq(.00092f*z));}
static U fog(U c,float z){return blend(c,0xebb585,fogginess(z));}
#include "desert.h"
#include "hunt.h"
#include "model.h"
#include "worm.h"
#include "dust.h"
#include "lighter.h"
#include "rider.h"
static int webTurns;
#include "ink.h"
#include "hud.h"
#include "music.h"
#include "director.h"
#ifdef __wasm__
#include "browser.h"
#endif

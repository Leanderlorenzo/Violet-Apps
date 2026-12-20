#define time gameTime
// Sandwake. Right-handed world with +z down the route, distances in metres.
// Self contained to run the identical scene in VioletOS and in WebAssembly.
typedef unsigned int U;
typedef unsigned char B;
typedef signed short I;
typedef struct {float x,y,z;} V;
typedef struct {float x,y,z;} S;
#define PI 3.14159265f
#define TAU 6.28318531f
#define N(x) (int)(sizeof(x)/sizeof((x)[0]))
#ifdef PHONE
#define MAXW 768
#define MAXH 640
#define PIXEL_CAP (MAXW*360)
#else
#define MAXW 1280
#define MAXH 1170
#define PIXEL_CAP 760000
#endif
#define SQ(x) ((x)*(x))
static inline float minf(float x,float y){return x<y?x:y;}
static inline float maxf(float x,float y){return x>y?x:y;}
static inline float clamp(float x,float a,float b){return maxf(a,minf(x,b));}
static inline float sat(float x){return clamp(x,0,1);}
static inline float mix(float a,float b,float t){return a+(b-a)*t;}
static inline float ease(float a){a=sat(a);return a*a*(3-2*a);}
static inline float ss(float a,float b,float v){return ease((v-a)/(b-a));}
static inline float fl(float f){return __builtin_floorf(f);}
static inline float fract(float x){return x-fl(x);}
static inline float absf(float f){return __builtin_fabsf(f);}
static inline float root(float f){return __builtin_sqrtf(maxf(0,f));}
static inline float len(float x,float y){return root(x*x+y*y);}
static inline float sine(float x){float t=fract(x*(1/TAU)+.5f)*2-1; t=4*t*(1-absf(t));return t*(.775f+.225f*absf(t));}
static inline float cs(float x){return sine(x+PI*.5f);}
static inline V v(float x,float y,float z){return (V){x,y,z};}
static inline V add(V a,V b){return v(a.x+b.x,a.y+b.y,a.z+b.z);}
static inline V sub(V a,V b){return v(a.x-b.x,a.y-b.y,a.z-b.z);}
static inline V mul(V a,float t){return v(a.x*t,a.y*t,a.z*t);}
static inline V lerp(V a,V b,float t){return add(a,mul(sub(b,a),t));}
static inline float dot(V a,V b){return a.x*b.x+a.y*b.y+a.z*b.z;}
static inline V cross(V a,V b){return v(a.y*b.z-b.y*a.z,a.z*b.x-b.z*a.x,a.x*b.y-b.x*a.y);}
static inline V unit(V a){return mul(a,1/root(maxf(dot(a,a),.00000001f)));}
static inline V right(V a){return v(a.z,0,-a.x);}
static inline float dist(V a,V b){return len(a.x-b.x,a.z-b.z);}
static V up={0,1,0};
static inline U hash(U n){ n^=n>>16; n*=0x7feb352du;n^=n>>15;n*=0x846ca68bu;return n^(n>>16);}
static inline float randf(U n){return (hash(n)>>8)*(1.f/16777216);}
static U seed=801;
static float r(void){seed=seed*1664525u+1013904223u;return (seed>>8)*(1.f/16777216);}
static float noise(float x,float y){int a=(int)fl(x),b=(int)fl(y);float f=ease(x-a),g=ease(y-b); U k=a+b*4793;return mix(mix(randf(k),randf(k+1),f),mix(randf(k+4793),randf(k+4794),f),g);}
#ifdef __wasm__
void *memset(void*d,int n,unsigned long count){B*p=d;while(count--)*p++=n;return d;}
void *memcpy(void*d,const void*s,unsigned long count){B*p=d;const B*q=s;while(count--)*p++=*q++;return d;}
#else
#include <string.h>
#endif
// Internally RGB. The last pass only changes byte order for the display.
static inline int R(U c){return (c>>16)&255;}
static inline int G(U c){return (c>>8)&255;}
static inline int BL(U c){return c&255;}
static inline U rgb(int r,int g,int b){return (r<<16)+(g<<8)+b;}
static inline U tint(U a,U b,float t){
 U f=(int)(sat(t)*256),g=256-f;
 return ((((a&0xff00ff)*g+(b&0xff00ff)*f)>>8)&0xff00ff) | ((((a&0xff00)*g+(b&0xff00)*f)>>8)&0xff00);
}
static inline U shift(U a,int n){return rgb(clamp(R(a)+n,0,255),clamp(G(a)+n,0,255),clamp(BL(a)+n,0,255));}
static int W=512,H=288;
static U pix[PIXEL_CAP];
static float dep[PIXEL_CAP];
// Every visible fragment carries a material so pen widths can be chosen
// independently for dust, rock, fabric, distant horizons and close forms.
enum {AIR,DUNE,LEE,FLOOR,CAST,CRAG,HIDE,SUIT,SHAWL,DUST,CHIP};
static B kind[PIXEL_CAP],paint;
static float lipX,lipZ;
static int throwingShade;
static U pen;
static V onSand(V);

// Use one logical type grid for the prompts and their hit regions.
static int padL,padT,padR,padB,embedded,exitRequested;
static int uiFactor=1,uiStride;
static int units(void){return W>=480&&H>=424&&uiFactor==1?2:1;}
static int promptY(void){
 int u=units();
 return H-padB-(W-padL-padR<392*u?minf(93*u,H*.24f):25*u);
}
static float stickRadius(void){return .16f*minf(H,1.18f*W);}
static float portraitMix(void){return ss(1.4f,.51f,W/(float)H);}
static V cam;
static float F,mid,hor,orbit,orbitSide,ca=1,sa;
static float depthOf(V p){return (p.z-cam.z)*ca+(p.x-cam.x)*sa;}
static float lateral(V p){return (p.x-cam.x)*ca-(p.z-cam.z)*sa;}
static S project(V p){
 if(throwingShade)p=onSand(p);
 float z=depthOf(p),s=F/maxf(.08f,z);
 return (S){mid+lateral(p)*s,hor+(cam.y-p.y)*s,z};
}
static void dotP(int x,int y,float z,U c){
 if((unsigned)x>=W||(unsigned)y>=H)return;
 int k=x+y*W;if(z<dep[k]){dep[k]=z;pix[k]=c;kind[k]=paint;}
}
static void streak(S a,S b,U c,int w){
 if(throwingShade)return;
 float dx=b.x-a.x,dy=b.y-a.y;
 int n=1+(int)maxf(absf(dx),absf(dy));
 if(n>W*2||a.z<.15f||b.z<.15f)return;
 float s=1.f/n;
 for(int i=0;i<=n;i++){
  float t=i*s;int x=a.x+dx*t,y=a.y+dy*t;float z=mix(a.z,b.z,t);
  dotP(x,y,z,c);if(w>1){dotP(x+1,y,z,c);dotP(x,y+1,z,c);}
 }
}
static void tri(S a,S b,S c,U col){
 if(a.z<.09f||b.z<.09f||c.z<.09f)return;
 if(a.y>b.y){S t=a;a=b;b=t;}if(b.y>c.y){S t=b;b=c;c=t;}if(a.y>b.y){S t=a;a=b;b=t;}
 int lo=maxf(0,fl(a.y+.5f)),hi=minf(H,fl(c.y+.5f));
 if(lo>=hi||maxf(a.x,maxf(b.x,c.x))<0||minf(a.x,minf(b.x,c.x))>W)return;
 float abx=b.x-a.x,aby=b.y-a.y,acx=c.x-a.x,acy=c.y-a.y;
 float area=abx*acy-acx*aby;if(absf(area)<.0001f)return;
 if(throwingShade)col=pen;
 float dx=((b.z-a.z)*acy-(c.z-a.z)*aby)/area,dy=(abx*(c.z-a.z)-acx*(b.z-a.z))/area;
 float l=acx/acy,m=abx/maxf(aby,.00001f),n=(c.x-b.x)/maxf(c.y-b.y,.00001f);
 for(int y=lo;y<hi;y++){
  float yy=y+.5f,u=a.x+l*(yy-a.y),w=yy<b.y?a.x+m*(yy-a.y):b.x+n*(yy-b.y);
  int start=maxf(0,fl(minf(u,w)+.5f)),end=minf(W,fl(maxf(u,w)+.5f));
  float z=a.z+dy*(yy-a.y)+dx*(start+.5f-a.x);
  int k=y*W+start;
  for(int x=start;x<end;x++,k++,z+=dx){
   if(throwingShade){
    if(kind[k]>=DUNE&&kind[k]<=FLOOR&&absf(dep[k]-z)<.93f){
     pix[k]=tint(pix[k],pen,.36f);kind[k]=CAST;
    }
   }else if(z<dep[k]){dep[k]=z;pix[k]=col;kind[k]=paint;}
  }
 }
}
static void quad(S a,S b,S c,S d,U color){tri(a,b,c,color);tri(c,d,a,color);}
static void face(V a,V b,V c,V d,U color){quad(project(a),project(b),project(c),project(d),color);}
static float breeze,time,wind,amberLight,day,dusk,shake;
#include "clock.h"
static U fog,sun,skyA,skyB,sand[128],rock[128];
static int region,muted,touchUI,hidden;

static U haze(U c,float z){return tint(c,fog,.59f*ss(7,169,z)+.32f*ss(8,82,z));}
enum {TITLE,WALK,DEAD,PAUSE,WIN};
static int mode;
#include "world.h"
#include "play.h"
#include "rig.h"
#include "light.h"
#include "pigment.h"
#include "ground.h"
#include "stone.h"
#include "figure.h"
#include "leviathan.h"
#include "weather.h"
#include "nib.h"
#include "ui.h"
#include "sound.h"
#include "loop.h"

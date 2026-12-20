/* Night Shift | CPU orthographic renderer & simulation. metres, seconds, Y up. */
#include <stdint.h>
#include <stddef.h>
#ifdef __wasm__
void* memset(void *p,int b,size_t n){ unsigned char *s=p; for(;n;n--)*s++=b;return p;}
void* memcpy(void *p,const void*q,size_t n){unsigned char*s=p; const unsigned char*t=q; for(;n;n--)*s++=*t++;return p;}
#else
#include <string.h>
#endif
typedef uint32_t U;
typedef struct {float x,z;} V;
typedef struct {float x,y,z;} Vec;
#define P(a,b) ((V){(a),(b)})
#define Q(a,b,c) ((Vec){(a),(b),(c)})
#define PI 3.14159265f
#define TAU 6.2831853f
#define SQ .70710678f
#define EL .60f
#define EV .80f
#define absf __builtin_fabsf
#define root __builtin_sqrtf
static inline float min(float a,float b){return a<b?a:b;}
static inline float max(float a,float b){return a>b?a:b;}
static inline float clamp(float a,float b,float c){return min(max(a,b),c);}
static inline float sat(float a){return clamp(a,0,1);}
static inline float sm(float a){a=sat(a);return a*a*(3-2*a);}
static inline float mix(float a,float b,float t){return a+(b-a)*t;}
static inline float wrap(float a){a-=TAU*(int)(a/TAU);return a>PI?a-TAU:a<-PI?a+TAU:a;}
static inline float sn(float a){a=wrap(a);float b=1.27323954f*a-.405284735f*a*absf(a);return b*(.775f+.225f*absf(b));}
static inline float cs(float a){return sn(a+PI*.5f);}
static inline float sq(float x){return x*x;}
static inline float dot(V a,V b){return a.x*b.x+a.z*b.z;}
static inline V add(V a,V b){return P(a.x+b.x,a.z+b.z);}
static inline V sub(V a,V b){return P(a.x-b.x,a.z-b.z);}
static inline V mul(V a,float s){return P(a.x*s,a.z*s);}
static inline V perp(V a){return P(-a.z,a.x);}
static inline float len(V a){return root(dot(a,a));}
static inline V unit(V a){return mul(a,1/max(.00001f,len(a)));}
static inline float dist(V a,V b){return len(sub(a,b));}
static inline V dir(float a){return P(cs(a),sn(a));}
static float angle(V v){float x=absf(v.x),z=absf(v.z),r=min(x,z)/max(.0001f,max(x,z)),a=r*(.785398f+.273f*(1-r));if(z>x)a=PI/2-a;if(v.x<0)a=PI-a;return v.z<0?-a:a;}
static U rng=3;
static inline U hash(U h){h=(h^(h>>16))*0x7feb352d;h=(h^(h>>15))*0x846ca68b;return h^(h>>16);}
static float rnd(void){rng^=rng<<13;rng^=rng>>17;rng^=rng<<5;return (rng>>8)/16777216.f;}
static float ran(float a,float b){return mix(a,b,rnd());}
#define R(c) (((c)>>16)&255)
#define G(c) (((c)>>8)&255)
#define B(c) ((c)&255)
static inline U rgb(float r,float g,float b){return (U)clamp(r,0,255)*65536+(U)clamp(g,0,255)*256+(U)clamp(b,0,255);}
static inline U tone(U c,float f){return rgb(f*R(c),f*G(c),f*B(c));}
static inline U blend(U a,U b,float t){return rgb(mix(R(a),R(b),t),mix(G(a),G(b),t),mix(B(a),B(b),t));}
static inline U plus(U a,float r,float g,float b){return rgb(R(a)+r,G(a)+g,B(a)+b);}

#ifdef PHONE
#define SC 32
#define MW 1664
#define MH 1360
#define LIM (764*360)
#else
#define SC 44
#define MW 2272
#define MH 1856
#define LIM (1280*800)
#endif
static int spanX,spanZ;
static int W=1024,H=552,level;
// Use the same fixed magnification for rendering and inverse touch projection.
#define CAMERA_SCALE 1.08f
static float lens=SC,zoom=SC,cx,cy,clocktime;
static U scene[MW*MH],frame[LIM];
static int16_t alt[MW*MH],dep[LIM];
static float roof[640*512]; // elevation buffer for baked occlusion
static int16_t surfaceDepth[LIM];
static int drawing=-1;
static int ghost;static int stride,rows,baking;
static float scale,ox,oy;
static inline float sx(float x,float z){return SQ*(x-z);}
static inline float sy(float x,float y,float z){return SQ*EL*(x+z)-EV*y;}
static inline float px(V a){return W*.5f+(sx(a.x,a.z)-cx)*zoom;}
static inline float py(V a,float y){return H*.5f+(sy(a.x,y,a.z)-cy)*zoom;}
static inline V inverse(float u,float v,float h){float a=(v+h*EV)/EL;return P((a+u)*SQ,(a-u)*SQ);}
typedef struct{float x,y,h;} Screen;
static Screen project(Vec v){return (Screen){ox+scale*sx(v.x,v.z),oy+scale*sy(v.x,v.y,v.z),v.y};}
static inline Screen delta(Screen a,Screen b){return (Screen){a.x-b.x,a.y-b.y,a.h-b.h};}
static inline void quad(Screen p,Screen u,Screen v,U c){
 float determinant=u.x*v.y-u.y*v.x;
 if(absf(determinant)<.005f)return;
 float inv=1/determinant,ax=v.y*inv,bx=-u.y*inv,ay=-v.x*inv,by=u.x*inv;
 int l=max(0,p.x+min(0,u.x)+min(0,v.x)),r=min(stride,p.x+max(0,u.x)+max(0,v.x)+1);
 int t=max(0,p.y+min(0,u.y)+min(0,v.y)),b=min(rows,p.y+max(0,u.y)+max(0,v.y)+1);
 U*buf=baking?scene:frame;int16_t*depth=baking?alt:dep;
 float hh=(p.h+4)*2048,du=u.h*2048,dv=v.h*2048;
 for(int y=t;y<b;y++){
  float a=(l+.5f-p.x)*ax+(y+.5f-p.y)*ay,k=(l+.5f-p.x)*bx+(y+.5f-p.y)*by;
  for(int x=l;x<r;x++,a+=ax,k+=bx){
   if(a<-.0004f||a>1.0004f||k<-.0004f||k>1.0004f)continue;
   int i=y*stride+x,h=(int)(hh+a*du+k*dv);
   if(h>=depth[i]){buf[i]=c;depth[i]=h;}
   else if(!baking&&ghost&&drawing>=0&&surfaceDepth[i]>h+26&&depth[i]==surfaceDepth[i]&&surfaceDepth[i]>8540&&!(buf[i]&0xff000000)){
    buf[i]=0x1000000|blend(buf[i],drawing==0?0xfff3d6:0xd7d3be,drawing==0?.57f:.26f);
   }
  }
 }
}
static inline void box(float x,float y,float z,float w,float h,float d,U col){
 float l=x-w*.5f,r=l+w,t=z-d*.5f,b=t+d;
 Screen p=project(Q(r,y+h,b)),a=delta(project(Q(l,y+h,b)),p),s=delta(project(Q(r,y+h,t)),p),down={0,EV*scale*h,-h};
 if(h>.001f){quad(p,a,down,col|0x1000000);quad(p,s,down,col|0x2000000);}
 quad(p,s,a,col);
 if( h>.025f){
 int X=max(0,(l+4)*16+.5f),Z=max(0,(t+4)*16+.5f),XX=min(640,(r+4)*16+.5f),ZZ=min(512,(b+4)*16+.5f);
 for(int j=Z;j<ZZ;j++)for(int i=X;i<XX;i++)roof[j*640+i]=max(roof[j*640+i],y+h);
 }
}
static inline float surface(float x,float z){int i=(x+4)*16,j=(z+4)*16;return (U)i<640&&(U)j<512?roof[j*640+i]:-.3f;}
static inline int inside(float x,float z){return x>0&&x<spanX&&z>0&&z<spanZ;}
#define MX (MW/2-SC*SQ*(spanX-spanZ)*.5f)
#define MY (MH/2-SC*(spanX+spanZ)*.5f*SQ*EL)
#include "print.h"
static void illuminate(void){
 palette();
 for(int j=0;j<MH;j++)for(int i=0;i<MW;i++){
  int k=j*MW+i; U c=scene[k];int f=(c>>24)&3;
  if(!c){scene[k]=0;continue;}
  float y=alt[k]/2048.f-4;V p=inverse((i+.5f-MX)/SC,(j+.5f-MY)/SC,y);
  float x=p.x,z=p.z;int in=inside(x,z);
  if(f==1)z+=.06f;if(f==2)x+=.06f;
  float oc=0;
  for(int n=0;n<8;n++){
   float dx=cs(n*PI*.25f),dz=sn(n*PI*.25f);
   oc+=sat((surface(x+dx*.14f,z+dz*.14f)-y)*5)+.79f*sat((surface(x+dx*.56f,z+dz*.56f)-y)*1.8f);
  }
  float a=(1-oc*.056f)*(f==2?.61f:f==1?.77f:1);
  scene[k]=press(c,f,y,x,z,a,!in,k);
  if(c&0x8000000)scene[k]|=0x80000000;
  else if(!f&&y>.245f)scene[k]|=0x1000000;
  else if(f)scene[k]|=0x2000000;
 }
}
typedef struct{float l,t,r,b;int solid;} Rect;
static Rect obs[240];static int nr;
static void block(float x,float z,float w,float d,int solid){obs[nr++]=(Rect){x-w*.5f,z-d*.5f,x+w*.5f,z+d*.5f,solid};}
typedef struct{V pos;float move,wait;int side;} Door;
static Door doors[32];static int countDoors;
static V spawn,exitPt,entryPoint;
static float cabinX[2];
static const char*names[]={"ROOF / SIGNAL DECK","01 / OPERATIONS","G / FREIGHT","B1 / PUMP HALL","B2 / COMMAND"};
#define LAST 4
#include "vectors.h"
#include "building.h"
#include "play.h"
#include "actors.h"
#include "render.h"
#include "hud.h"
#include "audio.h"

void size(int w,int h){
 if(w<1||w>1600||h<1||h>1400||w*h>LIM)return;
 W=w;H=h;viewKick=P(0,0);
 float wide=max(h/7.65f,min(w/10.4f,h/5.84f));
 lens=CAMERA_SCALE*mix(wide,w/8.45f,portraitBias());zoom=lens;
}
void density(float pixelsPerPoint){pointScale=clamp(pixelsPerPoint,.55f,2.5f);}
void boot(int floor,int muted){mute=muted;silence();resetMoves();reset(floor,1);}
void restore(int knocked,int alerts,int seconds){
 downed=prevDown=(int)clamp(knocked,0,48);alarms=prevAlarms=(int)clamp(alerts,0,99);
 elapsed=lastTime=clamp(seconds,0,5999);
}
void contact(int k,float x,float y){input(k,x,y);}
int status(int key){
 if(key==0)return mode;if(key==1)return level;if(key==2)return mute;
 if(key==3)return hp;if(key==4)return downed;if(key==5)return alarms;

 if(key==6)return firstTap;
 if(key==7)return prevDown;
 if(key==8)return prevAlarms;
 if(key==9)return (int)lastTime;
 if(key==10)return tracked;
 if(key==11)return victim;
 if(key==12)return killsNeeded();
 if(key==13)return liftReady();
 return 0;
}
void pauseGame(void){if(mode==RUN&&firstTap){mode=PAUSE;touching=0;silence();}}
#ifdef __wasm__
// Escape operates directly on the play state, independent of menu layout.
void toggleSound(void){mute=!mute;silence();}
void togglePause(void){
 if(mode==PAUSE)mode=RUN;
 else if(mode==RUN){mode=PAUSE;touching=0;silence();}
}
#endif
void advance(float dt){dt=min(dt,.12f);while(dt>.000001f){float step=min(dt,1.f/90);tick(step);dt-=step;}}
U* pixels(void){
 // The 3D pass uses an integer pixel grid. Text and hit testing keep display coordinates.
 int w=W,h=H;
 int pair=min(W,H)>=594;
 if(pair){W=(w+1)>>1;H=(h+1)>>1;zoom=lens*.5f;}
 drawScene();grade();tapRipples();showSelection();
 if(pair){
  for(int y=h-1;y>=0;y--)for(int x=w-1;x>=0;x--)frame[y*w+x]=frame[(y>>1)*W+(x>>1)];
  W=w;H=h;zoom=lens;
 }
 hud();
#ifdef __wasm__
 for(int i=0;i<W*H;i++){U c=frame[i];frame[i]=0xff000000|(B(c)<<16)|(G(c)<<8)|R(c);}
#endif
 return frame;
}

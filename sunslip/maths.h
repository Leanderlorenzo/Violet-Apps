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

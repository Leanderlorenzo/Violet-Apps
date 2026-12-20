/* Native CPU rendering milestone for the exact MAD MAX original scene.
 * Geometry/tints/camera are extracted from the original game's unmodified
 * gameplay setup. Terrain displacement translates original ink.js equations.
 * This milestone has no gameplay replacement and is not a finished port.
 */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
#include <time.h>
static double stamp(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec+t.tv_nsec*.000000001;}
static double cacheSecs,sceneSecs,trafficSecs;
#include "scene.inc"
#include "original-ui.inc"
#include "traffic.inc"
#include "gauge.inc"
#define W 240
#define H 510
typedef struct{float x,y,z,r,g,b;} V;
static uint32_t pixels[W*H];
static float depth[W*H],view[16],projection[16];
#include "handling.h"
static void follow_camera(void){
 float aspect=limitf(.53f/((float)720/1528),.96f,1.44f),spread=1+.37f*(aspect-1);
 float punch=car.kick,snap=expf(-6.1f*(1.83f-car.boost));
 float fov=59.8f+(14.6f+10.6f*snap)*punch+2.25f*(1-sm(0,.84f,car.time));
 memset(projection,0,sizeof projection);float f=1/tanf(fov*.00872664626f);projection[0]=f/((float)720/1528);projection[5]=f;
 float len=(14.56f+2.24f+4.274f*2)*spread*(1-.074f*punch),height=12.78f*spread;
 float floorY=level(car.x-sinf(car.camA)*len,car.z+cosf(car.camA)*len)-car.elevation+2.4f;
 float alt=fmaxf(floorY,height*(1-.245f*punch)-car.horizon*len*.32f);
 float pitch=.337f+atan2f(alt-3.56f*.43f,len)-atan2f(height-3.56f*.43f,len)-.041f*punch;
 float side=limitf(sinf(car.camA-car.tow)*(2.24f+4.274f*2)*.32f,-2.18f,2.18f);
 float cx=car.x+side*cosf(car.camA),cz=car.z+side*sinf(car.camA),cy=alt+car.elevation;
 float ex=cx-sinf(car.camA)*len,ey=cy,ez=cz+cosf(car.camA)*len;
 float tx=cx,ty=cy-tanf(pitch)*len,tz=cz,fx=tx-ex,fy=ty-ey,fz=tz-ez;
 float d=sqrtf(fx*fx+fy*fy+fz*fz);fx/=d;fy/=d;fz/=d;
 float rx=-fz,rz=fx;d=hypotf(rx,rz);rx/=d;rz/=d;
 float ux=-rz*fy,uy=rz*fx-rx*fz,uz=rx*fy;
 memset(view,0,sizeof view);view[0]=rx;view[8]=rz;view[1]=ux;view[5]=uy;view[9]=uz;view[2]=-fx;view[6]=-fy;view[10]=-fz;view[12]=-(rx*ex+rz*ez);view[13]=-(ux*ex+uy*ey+uz*ez);view[14]=fx*ex+fy*ey+fz*ez;view[15]=1;
}
#include "traffic.h"
static float clampf(float v,float a,float b){return fminf(b,fmaxf(a,v));}
static float smooth(float a,float b,float x){float t=clampf((x-a)/(b-a),0,1);return t*t*(3-2*t);}
static float dune(float x,float z){
 float a=.034f*x-.041f*z+.65f*sinf(.026f*x+.015f*z);
 float b=.025f*x+.031f*z+.75f*sinf(.019f*x-.018f*z);
 float ridge=smooth(28,87,hypotf(x,z))*(5.55f*sinf(a-1.72f)+1.07f*sinf(2*a-2.11f)+3.8f*cosf(b-.3f)+1.31f*sinf(.049f*x+.014f*z));
 float r=hypotf(x-car.x,z-car.z),u=.046f*z+.013f*x+1.24f*sinf(.033f*x-.007f*z),v=.024f*x-.036f*z+.78f*sinf(.043f*z);
 float dunes=smooth(112,204,r)*(6.4f+8.37f*(sinf(u)+.28f*sinf(2*u+.7f))+6.17f*(sinf(v)-.31f*fabsf(sinf(v+.45f)))+2.7f*cosf(x*.066f+z*.015f))+smooth(112,362,r)*(13+11*cosf(.021f*x+.019f*z));
 return ridge+dunes+.52f*sinf(.106f*x+.087f*z)+.39f*cosf(.146f*z-.049f*x)+.18f*sinf(.209f*x-.135f*z);
}
static float body_matrix[2][9];
static void body_matrices(void){for(int i=0;i<2;i++){
 float yaw=i?car.tow:car.a,slope=i?car.rearslope:car.slope,cross=i?car.rearcross:car.cross;
 float sy=sinf(yaw),cy=cosf(yaw),sp=sinf(slope),cp=cosf(slope),sr=sinf(cross),cr=cosf(cross);float*m=body_matrix[i];
 m[0]=cr*cy-sr*sp*sy;m[1]=-sr*cy-cr*sp*sy;m[2]=-cp*sy;
 m[3]=sr*cp;m[4]=cr*cp;m[5]=-sp;
 m[6]=cr*sy+sr*sp*cy;m[7]=-sr*sy+cr*sp*cy;m[8]=cp*cy;
}}
static V world(AssetVertex a){
 if(a.part){
   float*m=body_matrix[a.part==2],x=a.x,y=a.y,z=a.z;
   a.x=m[0]*x+m[1]*y+m[2]*z+(a.part==2?car.rearx:car.x);
   a.y=m[3]*x+m[4]*y+m[5]*z+(a.part==2?car.reary:car.y);
   a.z=m[6]*x+m[7]*y+m[8]*z+(a.part==2?car.rearz:car.z);
 }else if(a.k==63||a.k==76||a.k==82||a.k==83){a.x+=car.x;a.z+=car.z;a.y+=dune(a.x,a.z);}
 return (V){a.x,a.y,a.z,a.r,a.g,a.b};
}
static V camera(V p){
 return(V){view[0]*p.x+view[4]*p.y+view[8]*p.z+view[12],view[1]*p.x+view[5]*p.y+view[9]*p.z+view[13],view[2]*p.x+view[6]*p.y+view[10]*p.z+view[14],p.r,p.g,p.b};
}
static V interp(V a,V b,float t){return(V){a.x+(b.x-a.x)*t,a.y+(b.y-a.y)*t,a.z+(b.z-a.z)*t,a.r+(b.r-a.r)*t,a.g+(b.g-a.g)*t,a.b+(b.b-a.b)*t};}
static float edge(float ax,float ay,float bx,float by,float x,float y){return(x-ax)*(by-ay)-(y-ay)*(bx-ax);}
static unsigned draws;
static float wave[1024];
static float fastsin(float x){return wave[((int)(x*162.9746617f))&1023];}
static void triangle(V a,V b,V c,int kind){
 V p[3]={a,b,c};float x[3],y[3],z[3];
 for(int i=0;i<3;i++){z[i]=1/-p[i].z;x[i]=(projection[0]*p[i].x*z[i]+1)*W*.5f;y[i]=(1-projection[5]*p[i].y*z[i])*H*.5f;}
 float area=edge(x[0],y[0],x[1],y[1],x[2],y[2]);if(fabsf(area)<.01f)return;float invArea=1/area;
 int x0=fmaxf(0,floorf(fminf(x[0],fminf(x[1],x[2])))),x1=fminf(W-1,ceilf(fmaxf(x[0],fmaxf(x[1],x[2]))));
 int y0=fmaxf(0,floorf(fminf(y[0],fminf(y[1],y[2])))),y1=fminf(H-1,ceilf(fmaxf(y[0],fmaxf(y[1],y[2]))));
 if(x0>x1||y0>y1)return;
 float ax=b.x-a.x,ay=b.y-a.y,az=b.z-a.z,bx=c.x-a.x,by=c.y-a.y,bz=c.z-a.z;
 float nx=ay*bz-az*by,ny=az*bx-ax*bz,nz=ax*by-ay*bx;float len=sqrtf(nx*nx+ny*ny+nz*nz)+.0001f;
 float wx=(view[0]*nx+view[1]*ny+view[2]*nz)/len,wy=(view[4]*nx+view[5]*ny+view[6]*nz)/len,wz=(view[8]*nx+view[9]*ny+view[10]*nz)/len;
 float bright=wx*-.520364f+wy*.725357f+wz*-.449405f;
 float lit=smooth(-.09f,.14f,bright);
 float light=lit*.38f+.54f+.11f*fmaxf(0,wy);
 if(kind==63)light=.88f+.18f*lit;
 float red=(a.r+b.r+c.r)/3,green=(a.g+b.g+c.g)/3,blue=(a.b+b.b+c.b)/3;
 if(kind==63){float bank=sm(-.112f,.337f,.14f+.45f*wy+.3f*wx);red=.548f+(.809f-.548f)*bank;green=.41f+(.711f-.41f)*bank;blue=.274f+(.568f-.274f)*bank;}
 float red0=red,green0=green,blue0=blue;
 float du=(y[2]-y[1])*invArea,dv=(y[0]-y[2])*invArea;
 for(int j=y0;j<=y1;j++){
 float u=edge(x[1],y[1],x[2],y[2],x0+.5f,j+.5f)*invArea,v=edge(x[2],y[2],x[0],y[0],x0+.5f,j+.5f)*invArea;
 for(int i=x0;i<=x1;i++,u+=du,v+=dv){
  red=red0;green=green0;blue=blue0;
  float w=1-u-v;
  if(u<0||v<0||w<0)continue;float d=u*z[0]+v*z[1]+w*z[2];int k=j*W+i;if(d<=depth[k])continue;
  if(kind==-1){
   float su=(u*a.r*z[0]+v*b.r*z[1]+w*c.r*z[2])/d,sv=(u*a.g*z[0]+v*b.g*z[1]+w*c.g*z[2])/d;
   float opacity=.43f*(1-smooth(.66f,1.f,fmaxf(fabsf(su),fabsf(sv))));
   uint32_t old=pixels[k];unsigned rr=((old>>16)&255)*(1-opacity),gg=((old>>8)&255)*(1-opacity),bb=(old&255)*(1-opacity);
   pixels[k]=0xff000000|(rr<<16)|(gg<<8)|bb;continue;
  }
  depth[k]=d;float fog=smooth(45,260,1/d)*.8f;
  if(kind!=63){red+=.022f;green+=.014f;blue+=.018f;}
  float grain=0;
  if(kind==63){
    /* World-anchored stipple: a deterministic inexpensive substitute for the
       original 3D salt texture, preserving the source's ochre wash palette. */
    float cx=((i+.5f)*2/W-1)/(projection[0]*d),cy=(1-(j+.5f)*2/H)/(projection[5]*d),cz=-1/d;
    float qx=view[0]*(cx-view[12])+view[1]*(cy-view[13])+view[2]*(cz-view[14]);
    float qz=view[8]*(cx-view[12])+view[9]*(cy-view[13])+view[10]*(cz-view[14]);
    uint32_t h=(uint32_t)(int32_t)floorf(qx*9.1f)*374761393u+(uint32_t)(int32_t)floorf(qz*9.1f)*668265263u;h=(h^(h>>13))*1274126177u;
    grain=((h>>24)/255.f-.5f)*.047f*(1-fog);
    float ripple=qx*3.24f+qz*16.7f+1.64f*fastsin(qx*1.62f+qz*.61f);
    grain+=(.018f*fastsin(ripple)-.009f*fastsin(2*ripple))*(1-smooth(20,65,1/d));
    if((h&1023)<12)grain-=.17f*(1-smooth(30,65,1/d));
    red+=grain*.83f;green+=grain*.79f;blue+=grain*.74f;
    light=1;
  }
  unsigned r=clampf((red*light*(1-fog)+.72f*fog)*255,0,255),g=clampf((green*light*(1-fog)+.48f*fog)*255,0,255),b2=clampf((blue*light*(1-fog)+.33f*fog)*255,0,255);
  pixels[k]=0xff000000|(r<<16)|(g<<8)|b2;
 }
 }
 draws++;
}
/* Ground-projected soft contact shadows use the original sun direction.
 * Two clipped triangles per hull; depth testing preserves foreground geometry. */
static void hull_shadow(float x,float z,float yaw,float width,float length,float elevation){
 V v[4];float cy=cosf(yaw),sy=sinf(yaw);
 for(int i=0;i<4;i++){float u=(i==0||i==3)?-1:1,t=i<2?-1:1;
 float xx=x+u*width*.72f*cy-t*length*.59f*sy+elevation*.7174f;
 float zz=z+u*width*.72f*sy+t*length*.59f*cy+elevation*.6196f;
 v[i]=camera((V){xx,level(xx,zz)+.045f,zz,u,t,0});}
 int index[6]={0,1,2,0,2,3};
 for(int t=0;t<6;t+=3){V out[5];int n=0;for(int q=0;q<3;q++){V a=v[index[t+q]],b=v[index[t+(q+1)%3]];int ai=a.z<-.1f,bi=b.z<-.1f;if(ai)out[n++]=a;if(ai!=bi)out[n++]=interp(a,b,(-.1f-a.z)/(b.z-a.z));}for(int q=1;q+1<n;q++)triangle(out[0],out[q],out[q+1],-1);}
}
/* Exact duplicate vertex sharing; no geometry or shading changes. */
static uint32_t *scene_index, *scene_source, scene_unique;
static V *scene_camera;
static uint32_t *traffic_index,*traffic_source,traffic_unique,traffic_cache_range[5][2];
static V *traffic_camera;
static void prepare_scene(void){
 uint32_t cap=1;while(cap<scene_vertex_count*2)cap*=2;
 uint32_t*table=calloc(cap,sizeof *table);
 scene_index=malloc(scene_vertex_count*sizeof *scene_index);scene_source=malloc(scene_vertex_count*sizeof *scene_source);scene_camera=malloc(scene_vertex_count*sizeof *scene_camera);
 if(!table||!scene_index||!scene_source||!scene_camera)abort();
 for(unsigned i=0;i<scene_vertex_count;i++){
  const uint32_t*p=(const uint32_t*)&scene_vertices[i];uint32_t h=2166136261u;for(int j=0;j<8;j++)h=(h^p[j])*16777619u;
  unsigned slot=h&(cap-1);while(table[slot]&&memcmp(&scene_vertices[scene_source[table[slot]-1]],&scene_vertices[i],sizeof(AssetVertex)))slot=(slot+1)&(cap-1);
  if(!table[slot]){scene_source[scene_unique]=i;table[slot]=++scene_unique;}
  scene_index[i]=table[slot]-1;
 }
 unsigned total=sizeof(traffic_vertices)/sizeof(traffic_vertices[0]);
 traffic_index=malloc(total*4);traffic_source=malloc(total*4);traffic_camera=malloc(total*sizeof(V));if(!traffic_index||!traffic_source||!traffic_camera)abort();
 for(int actor=0;actor<5;actor++){
  memset(table,0,cap*4);traffic_cache_range[actor][0]=traffic_unique;
  unsigned first=traffic_ranges[actor][0],count=traffic_ranges[actor][1];
  for(unsigned i=first;i<first+count;i++){
   const uint32_t*p=(const uint32_t*)&traffic_vertices[i];uint32_t h=2166136261u;for(int j=0;j<8;j++)h=(h^p[j])*16777619u;
   unsigned slot=h&(cap-1);while(table[slot]&&memcmp(&traffic_vertices[traffic_source[table[slot]-1]],&traffic_vertices[i],sizeof(AssetVertex)))slot=(slot+1)&(cap-1);
   if(!table[slot]){traffic_source[traffic_unique]=i;table[slot]=++traffic_unique;}traffic_index[i]=table[slot]-1;
  }traffic_cache_range[actor][1]=traffic_unique-traffic_cache_range[actor][0];
 }
 free(table);printf("MAD_TRAFFIC_CACHE vertices=%u unique=%u\n",total,traffic_unique);printf("MAD_CACHE vertices=%u unique=%u\n",scene_vertex_count,scene_unique);
}
static void frame(void){
 memset(depth,0,sizeof depth);draws=0;body_matrices();
 for(int y=0;y<H;y++){float f=y/(float)H;float sky=sm(0,.23f,fmaxf(0,.56f-f*.6f));uint32_t r=(.933f+.007f*sky)*255,g=(.877f+.056f*sky)*255,b=(.788f+.126f*sky)*255;for(int x=0;x<W;x++)pixels[y*W+x]=0xff000000|(r<<16)|(g<<8)|b;}
 double cacheStart=stamp();
 for(unsigned i=0;i<scene_unique;i++)scene_camera[i]=camera(world(scene_vertices[scene_source[i]]));
 double sceneStart=stamp();cacheSecs+=sceneStart-cacheStart;
 for(unsigned i=0;i<scene_vertex_count;i+=3){
  int kind=(int)scene_vertices[i].k;
  if(kind==65||kind==66)continue; /* analytical transparent shadow passes are not ported */
  V in[5]={scene_camera[scene_index[i]],scene_camera[scene_index[i+1]],scene_camera[scene_index[i+2]]},out[5];int n=0;
  for(int q=0;q<3;q++){V a=in[q],b=in[(q+1)%3];int ai=a.z<-.1f,bi=b.z<-.1f;if(ai)out[n++]=a;if(ai!=bi)out[n++]=interp(a,b,(-.1f-a.z)/(b.z-a.z));}
  for(int q=1;q+1<n;q++)triangle(out[0],out[q],out[q+1],kind);
 }
 double trafficStart=stamp();sceneSecs+=trafficStart-sceneStart;
 for(int actor=0;actor<5;actor++){
  Pursuer*c=&pursuers[actor];if(!c->active)continue;
  V center=camera((V){c->x,c->y,c->z,0,0,0});if(center.z>c->L+5||center.z< -300||fabsf(center.x)>-center.z*1.3f+c->L+10)continue;
  unsigned first=traffic_ranges[actor][0],count=traffic_ranges[actor][1];
  float yaw=c->a,slope=c->slope,roll=c->cross+c->bank,cy=cosf(yaw),sy=sinf(yaw),cp=cosf(slope),sp=sinf(slope),cr=cosf(roll),sr=sinf(roll);
  unsigned cacheFirst=traffic_cache_range[actor][0],cacheCount=traffic_cache_range[actor][1];
  for(unsigned i=cacheFirst;i<cacheFirst+cacheCount;i++){
   AssetVertex a=traffic_vertices[traffic_source[i]];float x=a.x*cr-a.y*sr,y=a.x*sr+a.y*cr,z=a.z,yy=y*cp-z*sp,zz=y*sp+z*cp;
   float damage=1-.13f*c->stage;traffic_camera[i]=camera((V){x*cy-zz*sy+c->x,yy+c->y+c->lift,x*sy+zz*cy+c->z,a.r*damage,a.g*damage,a.b*damage});
  }
  for(unsigned i=first;i<first+count;i+=3){
   V input[5]={traffic_camera[traffic_index[i]],traffic_camera[traffic_index[i+1]],traffic_camera[traffic_index[i+2]]},out[5];int n=0;
   for(int q=0;q<3;q++){V a=input[q],b=input[(q+1)%3];int ai=a.z<-.1f,bi=b.z<-.1f;if(ai)out[n++]=a;if(ai!=bi)out[n++]=interp(a,b,(-.1f-a.z)/(b.z-a.z));}
   for(int q=1;q+1<n;q++)triangle(out[0],out[q],out[q+1],(int)traffic_vertices[i].k);
  }
 }
 trafficSecs+=stamp()-trafficStart;
 hull_shadow(car.x,car.z,car.a,3.4f,8.5f,1.3f);
 hull_shadow(car.rearx,car.rearz,car.tow,3.4f,8.5f,1.2f);
 for(int actor=0;actor<5;actor++)if(pursuers[actor].active){Pursuer*c=&pursuers[actor];hull_shadow(c->x,c->z,c->a,c->width*2,c->L*2,1.7f);}
 /* Direct native projection of original gauge.js mesh and life mask. */
 float scale=W*.53f/224,origin=(W-W*.53f)/2,oy=H*.049f+17*scale;
 for(unsigned i=0;i<original_gauge_vertices;i+=3){
  float gx[3],gy[3];for(int j=0;j<3;j++){gx[j]=origin+original_gauge[i+j][0]*scale;gy[j]=oy-original_gauge[i+j][1]*scale;}
  float ar=edge(gx[0],gy[0],gx[1],gy[1],gx[2],gy[2]);if(fabsf(ar)<.01f)continue;
  int x0=fmaxf(0,floorf(fminf(gx[0],fminf(gx[1],gx[2])))),x1=fminf(W-1,ceilf(fmaxf(gx[0],fmaxf(gx[1],gx[2]))));
  int y0=fmaxf(0,floorf(fminf(gy[0],fminf(gy[1],gy[2])))),y1=fminf(H-1,ceilf(fmaxf(gy[0],fmaxf(gy[1],gy[2]))));
  for(int y=y0;y<=y1;y++)for(int x=x0;x<=x1;x++){
   float u=edge(gx[1],gy[1],gx[2],gy[2],x+.5f,y+.5f)/ar,v=edge(gx[2],gy[2],gx[0],gy[0],x+.5f,y+.5f)/ar,w=1-u-v;if(u<0||v<0||w<0)continue;
   float px=(x-origin)/scale,py=(oy-y)/scale,part=original_gauge[i][5],a=1;
   if(part>.5f&&part<1.5f){float along=limitf((fabsf(px-112)-.43f*py-17.24f)/90.2f,0,1);a=.19f+.81f*(1-sm(integrity-.005f,integrity+.005f,along));}
   unsigned r=limitf(original_gauge[i][2]*a*255,0,255),g=limitf(original_gauge[i][3]*a*255,0,255),b=limitf(original_gauge[i][4]*a*255,0,255);pixels[y*W+x]=0xff000000|(r<<16)|(g<<8)|b;
  }
 }
 const char**stamp=paused?pause_triangle:pause_bars;
 unsigned rows=paused?sizeof(pause_triangle)/sizeof(pause_triangle[0]):sizeof(pause_bars)/sizeof(pause_bars[0]);
 for(unsigned y=0;y<rows;y++)for(unsigned x=0;stamp[y][x];x++){
  char mark=stamp[y][x];if(mark==' ')continue;int k=(y+12)*W+W-29+x;float a=mark=='.'?.44f:mark=='@'?.77f:1;uint32_t c=pixels[k];
  unsigned r=((c>>16)&255)*(1-a)+255*a,g=((c>>8)&255)*(1-a)+253*a,b=(c&255)*(1-a)+244*a;
  pixels[k]=0xff000000|(r<<16)|(g<<8)|b;
 }
}
static void init(void){prepare_scene();for(int i=0;i<1024;i++)wave[i]=sinf(i*.006135923f);memcpy(view,original_view,sizeof view);memcpy(projection,original_projection,sizeof projection);}
#ifdef HOST
int main(void){
 init();begin_drive();clear_chase();
 for(int i=0;i<120;i++)step_drive(1.f/120);
 printf("NATIVE_REFERENCE straight x=%.7f z=%.7f speed=%.7f a=%.7f\n",car.x,car.z,car.speed,car.a);
 press_drive(-1);for(int i=0;i<120;i++)step_drive(1.f/120);
 printf("NATIVE_REFERENCE left x=%.7f z=%.7f speed=%.7f a=%.7f\n",car.x,car.z,car.speed,car.a);
 release_drive();for(int i=0;i<120;i++)step_drive(1.f/120);
 printf("NATIVE_REFERENCE release x=%.7f z=%.7f speed=%.7f a=%.7f boost=%.7f\n",car.x,car.z,car.speed,car.a,car.boost);
 follow_camera();frame();FILE*f=fopen("native-scene.ppm","wb");fprintf(f,"P6\n%d %d\n255\n",W,H);
 for(int i=0;i<W*H;i++){unsigned char rgb[3]={pixels[i]>>16,pixels[i]>>8,pixels[i]};fwrite(rgb,1,3,f);}fclose(f);
 unsigned occupied=0;for(int i=0;i<W*H;i++)if(depth[i]>0)occupied++;printf("ORIGINAL_NATIVE_SCENE vertices=%u drawn_triangles=%u occupied_pixels=%u\n",scene_vertex_count,draws,occupied);return occupied?0:1;
}
#else
#include <poll.h>
#include <time.h>
#include <fcntl.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <unistd.h>
typedef struct{uint64_t when;uint16_t kind,code;int x,y,value;} Event;
int main(void){
 printf("MADSCENE_MAIN\n");
 int screen=open("/dev/violet/screen",O_RDWR),events=open("/dev/violet/events",O_RDONLY);uint32_t info[6]={0};
 if(screen<0||events<0||ioctl(screen,0x5601,info)||info[0]!=720||info[1]!=1600)return 2;
 uint32_t*base=mmap(0,info[5],PROT_READ|PROT_WRITE,MAP_SHARED,screen,0);if(base==MAP_FAILED)return 3;
 init();begin_drive();clear_chase();follow_camera();
 int active=1;unsigned frames=0,touches=0;float accumulator=0;double renderSum=0,presentSum=0,nextFrame=0;
 struct timespec ts;clock_gettime(CLOCK_MONOTONIC,&ts);double last=ts.tv_sec+ts.tv_nsec*.000000001,meter=last;
 for(;;){
  struct pollfd poller={events,POLLIN,0};
  for(int n=0;n<30;n++){
   if(poll(&poller,1,n?0:(active&&!paused?0:500))<=0)break;
   Event e;if(read(events,&e,sizeof e)!=sizeof e)return 4;
   if(e.kind==7){if(e.value==3)return 0;if(e.value==1)active=1;if(e.value==2){active=0;car.dir=0;}continue;}
   if(!active)continue;
   if(e.kind==1&&e.x>600&&e.y<170){paused=!paused;car.dir=0;held=0;car.locktime=0;continue;}
   if(e.kind==1&&integrity<=0){begin_drive();clear_chase();}
   if((e.kind==1||e.kind==2)&&e.y>72&&e.y<1488){if(e.kind==1){press_drive(e.x<360?-1:1);touches++;}else car.dir=e.x<360?-1:1;}
   if(e.kind==3)release_drive();
  }
  clock_gettime(CLOCK_MONOTONIC,&ts);double now=ts.tv_sec+ts.tv_nsec*.000000001;
  float dt=fminf(.1f,now-last);last=now;
  if(!active)continue;
  accumulator+=dt;while(accumulator>=1.f/120){if(integrity>0){step_drive(1.f/120);step_chase(1.f/120);}accumulator-=1.f/120;}
  clock_gettime(CLOCK_MONOTONIC,&ts);double r0=ts.tv_sec+ts.tv_nsec*.000000001;
  follow_camera();frame();
  clock_gettime(CLOCK_MONOTONIC,&ts);double r1=ts.tv_sec+ts.tv_nsec*.000000001;renderSum+=r1-r0;
  for(int y=0;y<1528;y++)for(int x=0;x<720;x++)base[(y+72)*(info[2]/4)+x]=pixels[(y*H/1528)*W+x*W/720];
  uint32_t rect[6]={0,72,720,1528,0,0};write(screen,rect,sizeof rect);frames++;clock_gettime(CLOCK_MONOTONIC,&ts);presentSum+=ts.tv_sec+ts.tv_nsec*.000000001-r1;
  if(now-meter>3){printf("MAD_RENDER render_ms=%.3f present_ms=%.3f active_cars=%d\n",renderSum*1000/frames,presentSum*1000/frames,pursuers[0].active+pursuers[1].active+pursuers[2].active+pursuers[3].active+pursuers[4].active);printf("MAD_STAGES cache_ms=%.3f scene_ms=%.3f traffic_ms=%.3f\n",cacheSecs*1000/frames,sceneSecs*1000/frames,trafficSecs*1000/frames);cacheSecs=sceneSecs=trafficSecs=0;renderSum=presentSum=0;printf("MAD_NATIVE frames=%u fps=%.2f inputs=%u x=%.3f z=%.3f steer=%.3f speed=%.3f distance=%.2f boost=%.3f health=%.3f hits=%u wrecks=%u paused=%d\n",frames,frames/(now-meter),touches,car.x,car.z,car.steer,car.speed,car.distance,car.boost,integrity,hits,wrecks,paused);fflush(stdout);frames=0;meter=now;}
  double completed=stamp();
  if(active&&!paused){
   nextFrame+=1.0/60;if(nextFrame<completed)nextFrame=completed;
   double wait=nextFrame-completed;if(wait>0){struct timespec delay={0,(long)(wait*1000000000)};nanosleep(&delay,0);}
  }else nextFrame=completed;
 }

}
#endif
void rust_eh_personality(void){__builtin_trap();}

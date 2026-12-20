/* Native C rasterizer for original Mulholland geometry and source-derived driving. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <zlib.h>
#include <time.h>
#include "data.h"
#include "drive.h"
#include "traffic.h"
#include "hud-font.h"
#define W 240
#define H 533
#define PI 3.14159265358979323846f
#define MIN(a,b) ((a)<(b)?(a):(b))
#define MAX(a,b) ((a)>(b)?(a):(b))
typedef struct {float x,y,z,r,g,b,k,u,v;} Vertex;
typedef struct {float x,y,z;} Point;
typedef struct {uint32_t nv,ni;Vertex*vertices;uint32_t*indices;} Geometry;
typedef struct {uint32_t geometry;float matrix[16];} Mesh;
static unsigned ng,nm;static int ground_mesh=-1;
static Geometry *geos;
static Mesh *meshes;
static unsigned char *raw;
static uint32_t pixels[W*H];static float zbuffer[W*H];
static struct Drive car;static float view[16],eye[3],cars[56],lights[56];static float lamp_sources[96],lamp_glow[72];static int lamp_count;
static unsigned triangles,culled;
static float cf(float x,float a,float b){return fminf(b,fmaxf(a,x));}
static float sm(float a,float b,float x){float t=cf((x-a)/(b-a),0,1);return t*t*(3-2*t);}
static float sq(float x){return x*x;}
static double ms(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec*1000.+t.tv_nsec*.000001;}
static uint32_t rd32(unsigned char **p){uint32_t x;memcpy(&x,*p,4);*p+=4;return x;}
static Point transform(Point p,const float*m){return(Point){m[0]*p.x+m[4]*p.y+m[8]*p.z+m[12],m[1]*p.x+m[5]*p.y+m[9]*p.z+m[13],m[2]*p.x+m[6]*p.y+m[10]*p.z+m[14]};}
static Point minus(Point a,Point b){return(Point){a.x-b.x,a.y-b.y,a.z-b.z};}
static Point cross(Point a,Point b){return(Point){a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x};}
static float dot(Point a,Point b){return a.x*b.x+a.y*b.y+a.z*b.z;}
static Point norm(Point a){float r=1.f/sqrtf(fmaxf(1e-20f,dot(a,a)));return(Point){a.x*r,a.y*r,a.z*r};}
static Point add(Point a,Point b){return(Point){a.x+b.x,a.y+b.y,a.z+b.z};}
static Point mul(Point a,float b){return(Point){a.x*b,a.y*b,a.z*b};}
static uint32_t pack(Point c){return 0xff000000|((uint32_t)(cf(sqrtf(fmaxf(0,c.x)),0,1)*255)<<16)|((uint32_t)(cf(sqrtf(fmaxf(0,c.y)),0,1)*255)<<8)|(uint32_t)(cf(sqrtf(fmaxf(0,c.z)),0,1)*255);}
/* Original ambient and local lamp response; native material-specific finishing below. */
static Point static_light(Point pos,Point n){
 float up=fmaxf(n.y,0);Point light={.071f+.051f*up,.088f+.059f*up,.143f+.089f*up};
 for(int i=0;i<lamp_count;i++){const float*s=lamp_sources+i*4;Point d={s[0]-pos.x,s[1]-pos.y,s[2]-pos.z};float d2=dot(d,d),r=s[3];if(d2>=r*r)continue;float inv=1.f/sqrtf(d2+.00001f);Point l=mul(d,inv);float incident=dot(l,n);int high=r>9;float cone=high?sm(.035f,.652f,l.y):.43f+.57f*sm(-.85f,.58f,l.y);float fall=1-d2/(r*r);float lamp=cone*fall*fall*fall*(high?1.503f/(.476f+.034f*d2):1.23f/(.94f+.083f*d2));float power=lamp*(.11f+.89f*fmaxf(incident,0));light.x+=lamp_glow[i*3]*power;light.y+=lamp_glow[i*3+1]*power;light.z+=lamp_glow[i*3+2]*power;}
 return light;
}
static Point headlight(Point p,Point n,int kind){Point out={0};int street=kind==1||kind==2||kind==9;float up=fmaxf(n.y,0);
 for(int i=0;i<(int)u_vehicles[0];i++){
 const float*c=cars+i*4,*s=lights+i*4;float dx=p.x-c[0],dz=p.z-c[1];if(dx*dx+dz*dz>400)continue;
 float side0=dx*c[2]+dz*c[3],fore=dx*c[3]-dz*c[2],along=fore-s[0],height=p.y-s[2],flank=fabsf(side0);
 if(s[1]<=.01f||p.y>4.3f)continue;
 if(along>.056f&&along<16.82f&&flank<1.575f+.556f*along){float side=flank-(.612f+along*.042f),wide=side/(.316f+.250f*along),splay=side/(.621f+.351f*along),cutoff=height-.664f+(.082f-s[3])*along,low=1-sm(.057f,.237f+.098f*along,cutoff),hot=exp2f(-sq(wide)*2.27f),soft=exp2f(-sq(splay)*1.83f),throwLight=(.581f*hot+.49f*soft)*low;throwLight*=sm(.07f,1.544f,along+.032f)*(1-sm(7.66f,16.82f,along))/(.88f+.011f*along*along);Point toward=norm((Point){-c[3]*along-c[2]*side*(side0<0?-1:1),.63f-height,c[2]*along-c[3]*side*(side0<0?-1:1)});float facing=.175f+.825f*fmaxf(0,dot(n,toward)),surface=street?(.705f+.295f*up):facing,power=(i==0?.815f:.661f)*s[1]*throwLight*surface;out.x+=power*(i==0?1:.824f);out.y+=power*(i==0?.94f:.896f);out.z+=power*(i==0?.847f:1);
 }else if(fore<-s[0]&&flank<3.74f){float trail=-fore-s[0],pool=exp2f(-sq((flank-.641f)/(.46f+trail*.408f))-trail*.992f-fabsf(height-.21f)*1.41f),power=(i==0?1.134f:.691f)*s[1]*pool;out.x+=power;out.y+=power*.028f;out.z+=power*.007f;}
 }
 return out;
}
static Point finish_material(Point color,Point light,Point pos,Point n,int k){
 float factor=(k==1||k==2||k==9)?(k==2?.861f:.771f):1;
 Point c={fmaxf(.009f,color.x)*light.x*factor,fmaxf(.009f,color.y)*light.y*factor,fmaxf(.009f,color.z)*light.z*factor};
 float peak=fmaxf(c.x,fmaxf(c.y,c.z));if(peak>.557f)c=mul(c,(.557f+.362f*(1-expf(-2.73f*(peak-.557f))))/peak);
 if(k==7||k==30)c=mul(color,1.31f);
 if(k==31||k==39){float t=sm(5.63f,6.112f,pos.y);Point lamp=k==39?(Point){.68f,.856f,1.14f}:(Point){1.3f,1.036f,.555f};c=add(mul(c,1-t),mul(lamp,t));}
 if(k==10||k==11){float flash=(sinf(car.time*6.21f+(k==10?0:PI))>.1f)?1:.09f;c=mul(color,flash*1.1f+.13f);}
 if(k==36||k==37)c=(Point){k==37?1.42f:1,k==37?1.42f:1,k==37?1.42f:1};
 if(k==38)c=add(mul(color,.812f),(Point){.043f,.017f,.009f});
 return c;
}
typedef struct{Point camera,world;Point color;} Projected;
static Projected mixv(Projected a,Projected b,float t){return(Projected){add(mul(a.camera,1-t),mul(b.camera,t)),add(mul(a.world,1-t),mul(b.world,t)),add(mul(a.color,1-t),mul(b.color,t))};}
static float edge(float ax,float ay,float bx,float by,float x,float y){return(x-ax)*(by-ay)-(y-ay)*(bx-ax);}
static void triangle(Projected a,Projected b,Projected c,int kind,Point normal){
 Projected v[3]={a,b,c};float x[3],y[3],z[3];for(int i=0;i<3;i++){z[i]=1.f/-v[i].camera.z;x[i]=(projection[0]*v[i].camera.x*z[i]+1)*W*.5f;y[i]=(1-projection[5]*v[i].camera.y*z[i])*H*.5f;}
 float area=edge(x[0],y[0],x[1],y[1],x[2],y[2]);if(fabsf(area)<.01f)return;int x0=MAX(0,(int)floorf(fminf(x[0],fminf(x[1],x[2])))),x1=MIN(W-1,(int)ceilf(fmaxf(x[0],fmaxf(x[1],x[2])))),y0=MAX(0,(int)floorf(fminf(y[0],fminf(y[1],y[2])))),y1=MIN(H-1,(int)ceilf(fmaxf(y[0],fmaxf(y[1],y[2]))));if(x0>x1||y0>y1)return;
 Point mid=mul(add(add(a.world,b.world),c.world),1.f/3),albedo=mul(add(add(a.color,b.color),c.color),1.f/3);Point lit=static_light(mid,normal);int street=kind==1||kind==2||kind==9;
 Point dynamic=street?(Point){0}:headlight(mid,normal,kind);Point faceColor=finish_material(albedo,add(lit,dynamic),mid,normal,kind);uint32_t flat=pack(faceColor);
 for(int j=y0;j<=y1;j++)for(int i=x0;i<=x1;i++){float u=edge(x[1],y[1],x[2],y[2],i+.5f,j+.5f)/area,vv=edge(x[2],y[2],x[0],y[0],i+.5f,j+.5f)/area,w=1-u-vv;if(u<0||vv<0||w<0)continue;float d=u*z[0]+vv*z[1]+w*z[2];int k=j*W+i;if(d<=zbuffer[k])continue;zbuffer[k]=d;
 if(street){float q0=u*z[0]/d,q1=vv*z[1]/d,q2=w*z[2]/d;Point p=add(add(mul(a.world,q0),mul(b.world,q1)),mul(c.world,q2));Point lamps=static_light(p,normal),beams=headlight(p,normal,kind);Point col=finish_material(albedo,add(lamps,beams),p,normal,kind);pixels[k]=pack(col);}else pixels[k]=flat;
 }triangles++;
}
#include "walls.h"
#include "city-stream.h"
static int visible(const float*b,const float*m){unsigned mask=63;for(int i=0;i<8;i++){Point world=transform((Point){b[(i&1)?3:0],b[(i&2)?4:1],b[(i&4)?5:2]},m),p=transform(world,view);float cx=projection[0]*p.x,cy=projection[5]*p.y,cz=projection[10]*p.z+projection[14],cw=-p.z;unsigned q=(cx<-cw?1:0)|(cx>cw?2:0)|(cy<-cw?4:0)|(cy>cw?8:0)|(cz<-cw?16:0)|(cz>cw?32:0);mask&=q;if(!mask)return 1;}return !mask;}
static int load(void){unsigned long n=scene_uncompressed;raw=malloc(n);if(!raw||uncompress(raw,&n,scene_data,sizeof scene_data)!=Z_OK)return 0;unsigned char*p=raw;ng=rd32(&p);nm=rd32(&p);geos=calloc(ng,sizeof*geos);meshes=calloc(nm,sizeof*meshes);for(unsigned i=0;i<ng;i++){geos[i].nv=rd32(&p);geos[i].ni=rd32(&p);geos[i].vertices=(Vertex*)p;p+=geos[i].nv*sizeof(Vertex);geos[i].indices=(uint32_t*)p;p+=geos[i].ni*4;}for(unsigned i=0;i<nm;i++){meshes[i].geometry=rd32(&p);memcpy(meshes[i].matrix,p,64);p+=64;}for(unsigned i=0;i<nm;i++)if(roles[i]==0&&geos[meshes[i].geometry].nv==4)ground_mesh=i;return p==raw+n;}
static Projected *workspace;static size_t capacity;
static void render(void){drive_camera(&car,view,eye);memcpy(cars,u_cars,sizeof cars);memcpy(lights,u_vehicleLight,sizeof lights);lights[0]=2.57;lights[1]=1;cars[0]=car.x;cars[1]=car.z;cars[2]=cosf(car.heading);cars[3]=sinf(car.heading);for(int n=0;n<(int)ACTORS;n++){lights[(n+1)*4]=actors[n].L;lights[(n+1)*4+1]=actors[n].dead?0:.708;lights[(n+1)*4+2]=lights[(n+1)*4+3]=0;cars[(n+1)*4]=actors[n].dead<0?1e6:actors[n].x;cars[(n+1)*4+1]=actors[n].z;cars[(n+1)*4+2]=cos(actors[n].a);cars[(n+1)*4+3]=sin(actors[n].a);}for(unsigned i=0;i<W*H;i++){zbuffer[i]=0;pixels[i]=0xff0a111b;}triangles=culled=0;
 for(unsigned i=0;i<nm+city_mesh_n;i++){int streamed=i>=nm;Mesh*m=streamed?city_meshes+(i-nm):meshes+i;if(!streamed&&roles[i]==0&&(int)i!=ground_mesh)continue;if(!streamed&&roles[i]>=2&&actors[roles[i]-2].dead<0)continue;Geometry*g=streamed?&city_geos[m->geometry].g:geos+m->geometry;const float*box=streamed?city_geos[m->geometry].bounds:bounds[m->geometry];float model[16];if(!streamed&&roles[i]==1)drive_model(&car,m->matrix,model);else if(!streamed&&roles[i]>=2)actor_model(&actors[roles[i]-2],m->matrix,model);else memcpy(model,m->matrix,64);if(!streamed&&(int)i==ground_mesh){model[12]=round(car.x/33)*33;model[13]=-.001;model[14]=round(car.z/58)*58;}if(!visible(box,model)){culled++;continue;}if(g->nv>capacity){workspace=realloc(workspace,g->nv*sizeof*workspace);capacity=g->nv;}for(unsigned j=0;j<g->nv;j++){Vertex*v=g->vertices+j;Point p=transform((Point){v->x,v->y,v->z},model);workspace[j]=(Projected){transform(p,view),p,{v->r,v->g,v->b}};}
 for(unsigned j=0;j+2<g->ni;j+=3){unsigned ia=g->indices[j],ib=g->indices[j+1],ic=g->indices[j+2];if(ia>=g->nv||ib>=g->nv||ic>=g->nv)continue;Projected a=workspace[ia],b=workspace[ib],c=workspace[ic];if(a.camera.z>-.5f&&b.camera.z>-.5f&&c.camera.z>-.5f)continue;Point normal=norm(cross(minus(b.world,a.world),minus(c.world,a.world))),toward=minus((Point){eye[0],eye[1],eye[2]},a.world);if(dot(normal,toward)<0)normal=mul(normal,-1);int kind=(int)(g->vertices[ia].k+.5f);Projected in[3]={a,b,c},out[5];int n=0;for(int k=0;k<3;k++){Projected u=in[k],v=in[(k+1)%3];int ui=u.camera.z<-.5f,vi=v.camera.z<-.5f;if(ui)out[n++]=u;if(ui!=vi)out[n++]=mixv(u,v,(-.5f-u.camera.z)/(v.camera.z-u.camera.z));}for(int k=1;k+1<n;k++)triangle(out[0],out[k],out[k+1],kind,normal);}
 }
}
#if defined(STREAMTEST)
int main(void){setvbuf(stdout,0,_IONBF,0);car=drive_new();traffic_new();if(!load()||!city_init()||!city_step(car.x,car.z,1))return 2;drive_press(&car,1);drive_lift(&car);for(int j=0;j<3600;j++){drive_step(&car,1./120);traffic_step(&car,1./120);walls_step(1./120);if(j%12==0&&!city_step(car.x,car.z,0))return 3;if(j%600==599){double st=ms();render();printf("SUSTAINED second=%d x=%.2f z=%.2f roads=%u triangles=%u render_ms=%.2f updates=%u\n",(j+1)/120,car.x,car.z,road_count,triangles,ms()-st,city_updates);}}return 0;}
#elif defined(HOST)
int main(void){car=drive_new();traffic_new();if(!load()||!city_init()||!city_step(car.x,car.z,1))return 2;double start=ms();render();printf("CPU_SCENE geometries=%u meshes=%u triangles=%u culled=%u render_ms=%.2f\n",ng,nm,triangles,culled,ms()-start);FILE*f=fopen("cpu-scene.ppm","wb");fprintf(f,"P6\n%d %d\n255\n",W,H);for(int i=0;i<W*H;i++){unsigned char rgb[3]={pixels[i]>>16,pixels[i]>>8,pixels[i]};fwrite(rgb,1,3,f);}fclose(f);return 0;}
#else
#include <poll.h>
#include <fcntl.h>
#include <sys/mman.h>
#include <sys/ioctl.h>
#include <unistd.h>
static void hud_text(uint32_t*fb,int stride,int x,int y,const char*text){for(;*text;text++){unsigned c=(unsigned char)*text;if(c<32||c>126)continue;for(int yy=0;yy<48;yy++)for(int xx=0;xx<64;xx++){unsigned a=hud_glyph[c-32][yy*64+xx];int at=(y+yy)*stride+x+xx;if(a&&x+xx>=0&&x+xx<720&&y+yy>=72&&y+yy<1600){unsigned col=fb[at],r=(((col>>16)&255)*(255-a)+255*a)/255,g=(((col>>8)&255)*(255-a)+253*a)/255,b=((col&255)*(255-a)+244*a)/255;fb[at]=0xff000000|(r<<16)|(g<<8)|b;}}x+=hud_advance[c-32];}}
static void hud(uint32_t*fb,int stride){hud_text(fb,stride,28,92,"MULHOLLAND DRIVE");char status[64];snprintf(status,sizeof status,"%.0f km/h",car.speed*3.6);hud_text(fb,stride,28,1468,status);hud_text(fb,stride,28,1520,car.paused?"PAUSED":!car.playing?"Tap either side to drive":"Hold left / right to steer");for(int y=97;y<137;y++)for(int x=643;x<653;x++)fb[y*stride+x]=0xfffffdf4;for(int y=97;y<137;y++)for(int x=666;x<676;x++)fb[y*stride+x]=0xfffffdf4;}
typedef struct{uint64_t when;uint16_t kind,code;int32_t x,y,value;}Event;
int main(void){setvbuf(stdout,0,_IONBF,0);car=drive_new();traffic_new();if(!load()||!city_init()||!city_step(car.x,car.z,1))return 2;int screen=open("/dev/violet/screen",O_RDWR),events=open("/dev/violet/events",O_RDONLY);uint32_t info[6]={0};if(screen<0||events<0||ioctl(screen,0x5601,info)||info[0]!=720||info[1]!=1600)return 3;uint32_t*fb=mmap(0,info[5],PROT_READ|PROT_WRITE,MAP_SHARED,screen,0);if(fb==MAP_FAILED)return 4;fcntl(events,F_SETFL,O_NONBLOCK);double last=ms(),meter=last;float accum=0;unsigned frames=0;int active=1,dirty=1;
 printf("MUL_NATIVE_CPU_START geometry=%u meshes=%u\n",ng,nm);
 for(;;){Event e;for(int n=0;n<40&&read(events,&e,sizeof e)==sizeof e;n++){dirty=1;if(e.kind==1||e.kind==3)printf("MUL_INPUT kind=%u t_ms=%.2f event_t=%llu x=%d y=%d\n",e.kind,ms(),(unsigned long long)e.when,e.x,e.y);if(e.kind==7){if(e.value==3)return 0;if(e.value==1)active=1;if(e.value==2){active=0;car.paused=1;drive_lift(&car);}continue;}if(!active)continue;if(e.kind==1){if(e.x>620&&e.y<170){car.paused=!car.paused;drive_lift(&car);}else drive_press(&car,e.x<360?-1:1);}if(e.kind==2&&car.pressed){int k=e.x<335?-1:e.x>385?1:0;if(k&&k!=car.pressed)drive_press(&car,k);}if(e.kind==3)drive_lift(&car);}
  double t=ms(),dt=fmin(.09,(t-last)*.001);last=t;if(!active){usleep(20000);continue;}if(!dirty&&(!car.playing||car.paused)){usleep(10000);continue;}dirty=0;accum+=dt;while(accum>=1.f/120){drive_step(&car,1.f/120);traffic_step(&car,1.f/120);walls_step(1.f/120);accum-=1.f/120;}if(!city_step(car.x,car.z,0))return 5;double begin=ms();render();double cost=ms()-begin;for(int y=0;y<1528;y++)for(int x=0;x<720;x++)fb[(y+72)*(info[2]/4)+x]=pixels[y*H/1528*W+x*W/720];hud(fb,info[2]/4);uint32_t msg[6]={0,72,720,1528,0,0};write(screen,msg,sizeof msg);frames++;if(ms()-meter>2000||frames==1){printf("MUL_NATIVE_CPU frames=%u render_ms=%.2f triangles=%u culled=%u x=%.5f z=%.5f speed=%.4f dir=%d paused=%d contacts=%u rams=%u wrecks=%u police_x=%.3f traffic_x=%.3f wall_contacts=%u wall_hits=%u hero_wall=%u actor_wall=%u\n",frames,cost,triangles,culled,car.x,car.z,car.speed,car.dir,car.paused,contacts,rams,wrecks,actors[0].x,actors[2].x,wall_contacts,wall_hits,hero_wall_contacts,actor_wall_contacts);meter=ms();}
 }
}
#endif
void rust_eh_personality(void){__builtin_trap();}

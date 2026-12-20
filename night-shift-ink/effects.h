// Short-lived ballistic droplets and the small pools left at contact points.
enum {DROP,STAIN};
typedef struct {Vec p,v,size;float age,turn;U c;int type;} Fragment;
#define CAP 272
static Fragment bits[CAP];static int cursor;
static Fragment*emit(Vec p,Vec v,Vec size,int type,U c){
 Fragment*f=bits+((cursor++)%CAP);
 *f=(Fragment){p,v,size,0,ran(0,TAU),c,type};return f;
}
static void bleed(V where,float height,V heading,int count){
 for(int j=0;j<count;j++){
  V u=dir(angle(heading)+ran(-.8f,.8f));float w=ran(.016f,.049f);
  Vec v=lift(mul(u,ran(.61f,3.01f)),ran(-1.1f,2.41f));
  emit(lift(add(where,mul(u,rnd()*.17f)),height+ran(-.09f,.06f)),v,Q(w,w*.81f,w*ran(1,2.55f)),DROP,tone(0xde1d22,ran(.55f,1)));
 }
}
static void pool(V p){
 for(int j=0;j<24;j++){
  float a=j*2.4f,w=ran(.12f,.31f);
  V v=add(p,mul(dir(a),ran(0,.38f)));
  Fragment*f=emit(lift(v,.026f+ran(0,.011f)),Q(0,0,0),Q(w,.013f,w*ran(.55f,1.21f)),STAIN,tone(0x6b080d,ran(.55f,1)));
  f->age=-.3f*rnd();
 }
}
static void particles(float dt){
 for(int i=0;i<CAP;i++){
  Fragment*f=bits+i;if(!f->c)continue;
  f->age+=dt;
  if(f->type!=DROP)continue;
  f->p=va(f->p,vm(f->v,dt));f->v.y-=dt*18;
  if(f->p.y<.037f){
   f->p.y=ran(.027f,.037f);f->size.y=.009f;f->size.x*=1.53f;
   f->type=STAIN;f->age=.87f;f->c=tone(f->c,.53f);
  }
 }
}

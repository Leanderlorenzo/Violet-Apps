typedef struct {V p,v;float age,life,r;U c;int kind;} Dust;
static Dust pool[1770];static int nozzle;
static void clearParticles(void){loop(i,COUNT(pool))pool[i].life=0;nozzle=0;}
static void grit(V p,V speed,float r,float life,U color,int type){
 pool[nozzle]=(Dust){p,speed,0,life,r,color,type};nozzle=(nozzle+1)%COUNT(pool);
}
static void spray(V p,float power,int n,int debris){
 loop(i,n){
  V d=dir(rnd()*TAU);float s=power*(.82f+.49f*rnd());
  V u=mul(lift(mul(d,1+2*rnd()),1+5*rnd()),root(s));
  int chip=debris&&i%4==0;
  grit(lift(along(p,d,rnd()*s),.26f),u,s*(chip?.081f:i%5?.023f:.29f),.42f+rnd()*.66f,chip?0x552635:rnd()>.45f?0xfce1a8:0xcd7847,chip?2:i%5?0:1);
 }
}
static float flowCount;
static void dustStep(float dt,int cover){
 float r=cover?3.09f:girth;
 flowCount+=dt*(cover?350:212+speed*7);
 int n=fl(flowCount);flowCount-=n;
 if(!scene.type||cover)loop(i,n){
  float t=rnd(),s=rnd(),m=i%2?-1:1;
  V p=cover?spine(.06f+sq(t)*2.03f,1):spine(t*3.23f,0);
  V across=cover?v(1,0,0):side(dir(heading));
  V dir0=cover?v(.14f,0,-1):dir(heading);
  float force=cover?1.25f:1.11f+.57f*chew+leap*.76f;
  float w=m*r*(cover?(s*1.8f-.57f):(.7f+s*.35f)*(1-dive*.65f));
  p=ground(along(along(p,across,w),dir0,cover?.95f:.2f));
  if(!cover){
   p=along(p,across,m*r*(.45f+.14f*dive));
   p=along(p,dir0,(1+leap)*r*(.5f+s));
   p.y=sand(p.x,p.z)+r*(.16f+.32f*dive);
  }
  V u=along(mul(across,(m*(1.1f+rnd()*2.58f)+.54f)*force),dir0,cover?1.1f:speed*.44f);
  u.y=(1.1f+rnd()*5.53f)*force*root(r*.51f+.32f);
  int smoke=rnd()<(cover?.274f:.43f);
  grit(p,u,smoke?(.37f+.48f*rnd())*r:(.009f+.036f*rnd())*root(r),.42f+rnd()*.54f,
   smoke?(s<.6f?0xefab67:0xffda97):rnd()<.7f?0xffde99:0x743932,smoke);
 }
 if(scene.type&&!cover){
  float t=scene.phase,R=scene.R;
  if(t>.137f&&t<.89f){
   loop(i,3){
    V a=dir(rnd()*TAU);
    float f=rnd(),m=rnd(),height=ramp(.21f,.55f,t)*ramp(.94f,.75f,t);
    V p=along(scene.center,a,R*(.83f+.37f*f));
    p.y+=R*(height*.77f+(.07f+m*.29f));
    V u=along(v(0,(.91f+2.9f*m)*root(R),0),a,(t<.38f?1:-.78f)*(1+3*f)*root(R));
    int plume=i==1&&rnd()<.62f;
    grit(p,u,R*(plume?.32f+.19f*f:.004f+.012f*f),.34f+.43f*rnd(),plume?0xf4b773:m<.5f?0x9d582c:0xffdb95,plume);
   }
  }
 }
 if(!cover&&n>0){
  if(!scene.type)loop(j,COUNT(worms)){
   Rival*r=worms+j;if(r->swallowed>0)continue;
   if(dot(sub(r->p,head),sub(r->p,head))>12100)continue;
   float w=radiusOf(r->size);V a=dir(r->a);
   loop(i,2){
    float x=rnd(),ff=rnd();int m=i?1:-1;
    V p=ground(along(along(r->p,a,-x*w*3),side(a),m*w*(.77f+.22f*ff)));
    V u=along(mul(a,r->pace*.34f),side(a),m*root(w)*(1.9f+ff*2));u.y=root(w)*(.84f+4*ff);
    grit(lift(p,.18f*w),u,w*(.011f+.016f*ff),.36f+ff*.42f,i?0xf6cc8d:0xd38b4d,0);
   }
  }
  loop(j,COUNT(fronts)){
   Front f=fronts[j];if(f.age>=f.life*.52f)continue;
   loop(i,2){
    V a=dir(rnd()*TAU);float ff=rnd();V p=ground(along(f.p,a,f.spread));
    // Airborne grains leave the lip at a fraction of its current speed.
    float drag=1+2.25f*f.age/f.life;
    float speed0=(12+6*f.r)/sq(drag);
    V u=mul(a,(.16f+.42f*ff)*speed0);u.y=(1.46f+3.1f*ff)*root(f.r);
    grit(lift(p,f.r*.23f),u,root(f.r)*(.008f+.023f*ff),.19f+ff*.21f,i?0xffdc99:0xb56f3f,0);
   }
  }
 }
 loop(i,COUNT(pool)){
  Dust *p=pool+i;if(p->age>=p->life)continue;
  p->age+=dt;p->p=along(p->p,p->v,dt);
  p->v.x+=dt*.92f;
  p->v.y-=dt*(p->kind==1?5.4f:15.6f);
  if(p->kind==1)p->v=mul(p->v,1-dt*1.6f);
 }
}
static void vapor(V p,float w,U c,float amount){
 c=worldLight(c);V q=project(p);if(q.z<0)return;
 float r=w*F*q.z;if(r<1||r>W*.33f)return;
 int l=max(0,q.x-r),e=min(W,q.x+r+1),b=max(0,q.y-r),t=min(H,q.y+r+1);
 float k=1/(r*r);
 for(int y=b;y<t;y++){
  float j=1-sq(y-q.y)*k;
  for(int x=l;x<e;x++){
   int n=y*W+x;
   if(depth[n]>q.z)continue;
   float a=j-sq(x-q.x)*k;
   if(a>0)mist[n]+=(B)((255-mist[n])*sat(a*a*amount));
  }
 }
}
static void dustDraw(int cover){
 brush=SPOOR;
 // A centrifugally thrown lip of sand follows the moving pressure front.
 // Use a coherent row of rising columns in addition to ballistic grains.
 if(!cover){
  loop(j,COUNT(fronts)){
   Front f=fronts[j];
   if(f.age>=f.life)continue;
   float k=f.age/f.life;
   float amount=sq(1-k)*ramp(0,.12f,k);
   int n=min(139,38+f.spread*5);
   loop(i,n){
    V a=dir(TAU*i/n+.016f*sn(17*i));
    float w=f.r*(.38f+.44f*rand01(i+48))+.075f*f.spread;
    V p=ground(along(f.p,a,f.spread+w*(rand01(i+17)-.56f)));
    p.y+=.27f*w+.25f*f.r*amount;
    vapor(p,w,0xffdb9e,.65f*amount);
    if(i%2)vapor(lift(along(p,a,-.41f*w),w*.36f),w*.82f,0xda9053,.51f*amount);
   }
  }
  if(!scene.type)loop(j,COUNT(worms)){
   Rival*r=worms+j;float w=radiusOf(r->size);
   float dist=zdist(r->p);
   if(dist<-6*w||dist>427||absf(dot(right,sub(r->p,cam)))>dist*CX/F+14*w||r->swallowed>.56f)continue;
   V a=dir(r->a),side0=side(a);
   loop(i,45){
    float f=(i*.664f+now*.84f);f-=fl(f);
    V b=rivalBone(r,(.05f+f*4.4f));
    float dx=(i%2?1:-1)*(.74f+.55f*rand01(i))*(.65f+f);
    b=ground(along(b,side0,w*dx));
    b.y+=w*(.13f+f*.94f*rand01(i+82));
    vapor(b,w*(.45f+f*1.47f),i%3?0xffc789:0xc27539,(1-f)*.55f);
   }
  }
 }

 if(!cover&&!scene.type)loop(i,CAP){
  Animal*b=&folk[i];if(!b->active||b->type<ROVER)continue;
  float z=zdist(b->p);if(z<3||z>138||absf(dot(right,sub(b->p,cam)))>z*CX/F+9)continue;
  float s=factor(b->type);
  if(i==rigPulse.i&&rigPulse.audible){
   float pulse=max(rigPulse.shock,rigPulse.echo);
   if(pulse>.02f)for(int side0=-1;side0<=1;side0+=2){
    V a=dir(b->a),p=ground(along(along(b->p,a,s*1.7f),side(a),side0*s*(2.25f-pulse*.65f)));
    vapor(lift(p,.18f*s),(.72f-.38f*pulse)*s,0xffc582,pulse*.67f);
   }
  }
  float wake=b->type==ROVER?ramp(0,6.5f,b->speed):1;
  loop(k,23){
   float j=(k+now*4.26f+b->phase)/23;j-=fl(j);
   V p=along(b->p,dir(b->a),-(2.36f+j*5.2f)*s);
   p=ground(along(p,side(dir(b->a)),(k%2?1:-1)*1.34f*s));
   vapor(add(p,v(j*3,.22f*s+j*1.71f*s*wake,.3f)),(.76f+1.43f*j)*s*(.56f+.44f*wake),k%3?0xf2b978:0xd08d59,(1-j)*(.10f+.40f*wake));
  }
 }
 loop(i,COUNT(pool)){
  Dust *p=pool+i;if(p->age>=p->life)continue;
  float t=p->age/p->life;
  V a=project(p->p);if(a.z<0)continue;
  if(p->kind==1){vapor(p->p,p->r*(.45f+t*1.23f),p->c,(cover?.38f:.66f)*sq(1-t));continue;}
  float w=min(16,p->r*F*a.z)*(1-t*.68f);
  if(p->kind==2){
   Frame f=orient(p->p,t*8+i,.58f*p->r);tilt(&f,t*13,t*4);
   block(f,0,0,0,1,.41f,1.8f,p->c);
  }else fiber(a,project(along(p->p,p->v,-.021f)),max(.88f,w),.27f*w,p->c,sat((1-t)*4));
 }
}

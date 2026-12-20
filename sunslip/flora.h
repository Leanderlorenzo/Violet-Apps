// Wind bends the tips while roots keep their footing in the shale.
// Pass the pressure crest outwards, then let each stem spring back.
static float sway(V p,U id){
 float phase=rand01(id)*TAU;
 if(calm)return 0;
 float wind=.05f*sn(1.77f*elapsed+.035f*p.z+phase)+.02f*sn(4*elapsed+phase);
 float x=p.x-ship.p.x;
 float t=raceTime>0?ship.p.z-p.z-.52f*absf(x):-100;
 float gust=ramp(54,6,absf(x))*ramp(-20,8,t)*ramp(110,8,t);
 return wind+(x>0?1:-1)*.36f*gust;
}
// A ring of offset ribs, shared between successive tiers of a plant.
// Different widths make a flared cap, a fluted bole or a seed lantern.
typedef struct {float y,r;U dye;} Tier;
static void whorl(V root0,float w,float h,float lean,float wave0,U id,
                  const Tier* tiers,int count,float d,int n){
 V last[13];U ink=mist(0x302039,d);
 float phase=rand01(id)*TAU;
 loop(i,count){
  float t=tiers[i].y,r=w*tiers[i].r;
  V p=add(root0,v(t*h*(lean+wave0*t),t*h,h*.022f*t*sn(t*PI+phase)));
  V ring[13];
  loop(j,n){
   float a=phase+TAU*j/n;
   V edge=dir(a);
   float scallop=1+.08f*signedRand(id+57*j);
   ring[j]=along(p,edge,r*scallop);
   ring[j].y+=r*(.042f*signedRand(id+j*37)-wave0*t*edge.x);
  }
  ring[n]=ring[0];
  if(i)loop(j,n){
   V a=last[j],b=last[j+1],c=ring[j+1],e=ring[j];
   V normal=norm(cross(sub(b,a),sub(e,a)));
   float l=dot(normal,v(.62f,.68f,-.39f));
   float facing=dot(normal,norm(sub(cam,a)));
   U dye=tiers[i].dye;
   U colour=mist(l<-.32f?blend(dye,0x311930,.59f):l<.13f?blend(dye,0x421b49,.29f):
                 l>.72f?blend(dye,0xffefb1,.37f):dye,d);
   quad(a,b,c,e,colour);
   if(absf(facing)<.42f||j%3==0)seam(a,e,ink,.83f);
   if(i==count-1||tiers[i].r>tiers[i-1].r*1.37f)seam(e,c,ink,.88f);
   if(facing>.04f&&d<225&&r>1){
    loop(k,3){
     float u=.18f+.27f*k;
     V from=between(e,c,u),to=between(a,b,u+.12f);
     seam(from,between(from,to,.14f+.47f*rand01(id+i*9+j*21+k)),blend(colour,ink,.6f),.57f);
    }
   }
  }
  loop(j,n+1)last[j]=ring[j];
 }
}
// Individual folded blades with their own bend, twist and midrib.
static void fan(V p,float h,U id,float d,int species0){
 float wind=sway(p,id);
 int leaves=d>176?6:10;
 loop(i,leaves){
  U k=id+i*1447;
  float a=rand01(id)*TAU+i*2.4f;
  V u=dir(a),side0=side(u);
  float length=h*(.62f+.48f*rand01(k+5)),spread=.24f+.74f*rand01(k+7);
  U base=species0?0xa63855:0x205663;
  U light=species0?0xff9654:0x75c6ab;
  U ink=mist(0x251931,d);
  V l=p,m=p,r=p;
  int steps=d<148?5:3;
  for(int j=1;j<=steps;j++){
   float t=j/(float)steps,bend=t*t;
   float width=h*(.074f+.07f*rand01(k+4))*sn(PI*t);
   float flex=wind+.032f*sn((calm?0:3.3f*elapsed)+a);
   V tip=along(p,u,length*spread*bend);
   tip.y+=length*(t+.6f*spread*(t-1.43f*bend));
   tip.x+=flex*bend*length;
   V wing=add(side0,mul(up,.48f*sn(a+3*t)));
   V left=along(tip,wing,-width),right=along(tip,wing,width);
   V mid=along(tip,u,width*.53f);
   U shade=mist(blend(base,light,t*.78f),d);
   quad(l,left,mid,m,shade);
   quad(m,mid,right,r,mist(j==steps?(species0?0xffcd71:0xe6d88c):blend(light,base,.3f*cs(a)+.27f),d));
   seam(left,l,ink,.81f);seam(right,r,ink,.66f);
   if(d<148)seam(mid,m,mist(0xffdf97,d),.66f);
   l=left;m=mid;r=right;
  }
 }
}
static void crown(V a,float radius,float h,float tilt,U id,float d){
 static const Tier gills[]={
  {0,1.19f,0},{.10f,1,0x553449},{.49f,.56f,0x864250},
  {.66f,.75f,0xe1765b},{.73f,1.91f,0x79304c},{.77f,2.6f,0xffb262},
  {.88f,2.13f,0xe64c3e},{.98f,1,0xf87548},{1,0,0xffbb71}};
 float wind=.38f*sway(a,id);
 whorl(a,radius,h,tilt,wind,id,gills,COUNT(gills),d,d>290?7:11);
 if(d>330)return;
 // Fine seed tassels swing from the underside of the bell.
 loop(i,9){
  V ray=dir(i*2.4f);
  V top=add(a,v((tilt+.75f*wind)*.75f*h,.75f*h,0));
  V o=along(top,ray,1.93f*radius);
  V tip=add(o,v((wind+.07f*sn(i+(calm?0:elapsed*3)))*h,h*(-.07f-.15f*rand01(id+i)),0));
  seam(o,tip,mist(0x42203d,d),1.21f);
  seam(tip,along(tip,up,.046f*h),mist(0xffc75b,d),2.37f);
 }
}
// The stepped cliffs carry tall branching succulents. The fluted trunk
// follows the same contact radius as a bell tree at wing height.
static void candelabra(V a,float r,float h,float tilt,U id,float d){
 static const Tier trunk[]={
  {0,1.15f,0},{.16f,.96f,0x433145},{.32f,.79f,0x304356},
  {.58f,.62f,0x336363},{.88f,.42f,0x598a7b},{1,0,0x94b683}};
 static const Tier arm[]={
  {0,.9f,0},{.35f,1,0x285765},{.75f,.84f,0x528c80},
  {.9f,.67f,0xd3545b},{.96f,.61f,0xf68544},{1,0,0xffda68}};
 float wind=.36f*sway(a,id);
 whorl(a,r,h,tilt,wind,id,trunk,COUNT(trunk),d,d>290?6:9);
 loop(j,5){
  float level=.31f+j*.098f;
  float direction=j%2?-1:1;
  float span=r*(1.43f+rand01(id+j));
  float angle=.58f*signedRand(id+131*j);
  V p=add(a,v(level*h*(tilt+wind*level),h*level,.017f*h));
  float length=h*(.33f+.13f*rand01(id+35*j));
  V elbow=add(p,v(span*direction*cs(angle),length*.34f,span*sn(angle)));
  float radius=r*(.26f+.12f*rand01(id+j+54));
  V perp=mul(side(norm(sub(elbow,p))),radius);
  V axis=mul(up,radius);
  V from[4]={add(p,axis),add(p,perp),sub(p,axis),sub(p,perp)};
  V delta=sub(elbow,p);
  loop(i,4){
   V p0=from[i],p1=from[(i+1)%4];
   quad(p0,p1,add(p1,delta),add(p0,delta),mist(i==0?0x518977:0x244453,d));
   seam(p0,add(p0,delta),mist(0x25182e,d),.8f);
  }
  elbow.y-=radius*.44f;
  whorl(elbow,radius,length,direction*.12f,wind,id+j*43,arm,COUNT(arm),d,5);
 }
}
static void lantern(V p,float r,U id,float d){
 static const Tier pod[]={
  {0,.28f,0},{.17f,.39f,0x244354},{.36f,.93f,0xe05634},
  {.65f,1,0xff9b2e},{.82f,.7f,0xffce43},{.91f,.21f,0xffeb8a},
  {1,0,0x723141}};
 whorl(p,r,2.44f*r,0,sway(p,id)*.23f,id,pod,COUNT(pod),d,9);
 if(d<220)fan(p,r*1.09f,id+312,d,0);
}
static void crystals(V p,float r,U id,float d){
 static const Tier glass[]={
  {0,.98f,0},{.23f,1,0x26445e},{.79f,.85f,0x26c5bf},
  {.86f,.64f,0x96edcf},{1,0,0xeeffeb}};
 loop(i,5){
  V axis0=dir(i*2.4f);
  V a=i?along(p,axis0,r*.69f):p;
  float h=r*(i?1.46f+rand01(id+15*i):3.4f);
  whorl(a,r*(i?.34f:.54f),h,.19f*axis0.x,0,id+i,glass,COUNT(glass),d,5);
  V tip=add(a,v(h*.19f*axis0.x,h,0));
  float glint=calm?0:ramp(.91f,1,sn(4*elapsed+i*3.1f+id%17));
  if(glint>0&&d<172){
   P q=project(tip);
   float s=min(14*unit,focus*r*q.z*.68f)*glint;
   line((P){q.x-s,q.y,q.z},(P){q.x+s,q.y,q.z},0xfffce3,unit,glint);
   line((P){q.x,q.y-s,q.z},(P){q.x,q.y+s,q.z},0xfffce3,unit,glint);
  }
 }
}
static void shadeRoot(V p,float radius,float length,float d){
 V root0=p;root0.y+=.14f;
 V last=p;
 loop(i,9){
  float t=i*TAU/8;
  V q=ground(p.x-.41f*length+cs(t)*(.45f*length+radius),p.z+radius*sn(t));
  q.y+=.13f;
  if(i)quad(root0,last,q,q,mist(0x713047,d));
  last=q;
 }
}
static void gardens(void){
 if(cam.z<0)return;
 int first=fl(cam.z/56);
 for(int i=first;i<=first+8;i++){
  U k=hash(i*971u);
  float z=i*56+20*signedRand(k+71);
  if(z<155)continue;
  float side0=(i&1)?1:-1;
  Reach a=reachAt(z);
  int red=a.kind==RIFT||a.kind==STEPS;
  float bank=margin(z);
  float x=channel(z)+side0*min(bank-8,20+rand01(k+81)*bank*.41f);
  V p=ground(x,z),rel=sub(p,cam);
  float d=dot(rel,look);
  if(d<8||d>422||absf(dot(rel,axis))>cx*d/focus+19)continue;
  // The soft growth folds below the wings as the bow wave reaches it.
  float near=absf(x-ship.p.x);
  float flatten=ramp(20,5,near)*ramp(54,13,absf(ship.p.z-z));
  float h=ramp(422,308,d)*(1-.94f*flatten);
  if(h<.05f)continue;
  if(i%4==2){
   // Flexible reeds bend together in gusts. The bowed cluster stays
   // distinct from the thick, solid trunks in the racing line.
   static const Tier cane[]={
    {0,.84f,0},{.55f,.48f,0x283749},{.74f,.36f,0x356563},
    {.83f,1.26f,0xc52c50},{.94f,.91f,0xff725a},{1,0,0xffce62}};
   float height=(10+rand01(k)*9)*h;
   shadeRoot(p,2.8f*h,height,d);
   loop(j,5){
    float bend=(j-2)*.21f;
    V o=add(p,v(2*bend,-.37f,1.5f*sn(2*j)));
    whorl(o,h*(.65f+.56f*rand01(k+7*j)),height*(1-.6f*absf(bend)),
       bend,sway(p,k+j),k+j,cane,COUNT(cane),d,5);
   }
   if(d<186)fan(p,height*.30f,k,d,red);
  }else{
   int n=d>246?1:3;
   loop(j,n){
    V root0=ground(x+side0*j*3.4f,z+4*j);
    float size=h*(j?2.7f:5.4f)*(1+.6f*rand01(k+j));
    shadeRoot(root0,size*.49f,size,d);
    fan(root0,size,k+j*29,d,red);
   }
  }
 }
}
// The stone's rotation is its lateral distance divided by its radius.
// The same offset drives the swept collision test and the pilots.
static void roller(Spire s,V p,U id,float d){
 float x=rollOffset(s.id,raceTime),a=-x/s.r;
 float sn0=sn(a),cs0=cs(a);
 V centre=along(p,up,.92f*s.r),last[11];
 U ink=mist(0x281830,d);
 for(int i=0;i<=6;i++){
  float t=PI*i/6;
  V ring[11];
  loop(j,10){
   float u=TAU*j/10;
   float r=s.r*(1+signedRand(id+j*41+i*11)*.105f);
   V v0=v(cs(u)*sn(t),cs(t),sn(u)*sn(t));
   ring[j]=along(centre,v(v0.x*cs0-v0.y*sn0,v0.x*sn0+v0.y*cs0,v0.z),r);
  }
  ring[10]=ring[0];
  if(i)loop(j,10){
   V p0=last[j],q=last[j+1],b=ring[j+1],c=ring[j];
   V n=norm(sub(between(p0,b,.5f),centre));
   float l=dot(n,v(.59f,.74f,-.32f));
   U dye=l<-.18f?0x291e37:l<.32f?0x533251:l<.76f?0x815267:0xb47b76;
   quad(p0,q,b,c,mist(dye,d));
   seam(p0,c,ink,.96f);
   seam(c,b,ink,.8f);
   if((j+2*i)%4==0){
    V toe=between(c,b,.39f);
    quad(p0,toe,between(toe,b,.21f),p0,mist(0xffae58,d));
    seam(p0,toe,mist(0xffe7a8,d),1.14f);
   }
  }
  loop(j,11)last[j]=ring[j];
 }
 if(calm||d>220)return;
 loop(i,8){
  float u=raceTime*2.5f+i*.125f;u-=fl(u);
  float back=rollOffset(s.id,raceTime-u*.4f)-x;
  V o=add(p,v(back,1+u*1.7f,signedRand(id+i)*s.r*.67f));
  nimbus(o,(.54f+u*1.17f)*(.5f+absf(back)*.17f),.8f,1,-.68f-u*.7f);
 }
}
static void obstacleModel(Spire s,U key){
 int kind=species(s.id);
 if(kind==CHALK||kind==SHARD){tower(s,key);return;}
 V p=ground(s.x,s.z),rel=sub(p,cam);
 float d=dot(rel,look);
 if(d<0||absf(dot(rel,axis))>cx*d/focus+3.5f*s.r+8)return;
 if(d<390)shadeRoot(p,s.r,s.h*.72f,d);
 p.y-=.16f;
 switch(kind){
  case CROWN:{
   int kind=reachAt(s.z).kind;
   if(kind==RIFT||kind==STEPS||kind==GORGE)candelabra(p,s.r,s.h,s.tilt,key,d);
   else crown(p,s.r,s.h,s.tilt,key,d);
   break;
  }
  case ROLLER:roller(s,p,key,d);break;
  case GLASS:crystals(p,s.r,key,d);break;
  case SEEDPOD:lantern(p,s.r,key,d);break;
 }
}

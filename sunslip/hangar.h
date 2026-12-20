// A spindle, a pilot, and two cantilevered skids. Build rings in hull
// space so both the rivets and the scarf attachment follow the bank.
typedef struct{V p,x,y,z;} Frame;
static Frame pose(Crumb t){
 V f=dir(t.yaw),u=add(mul(up,cs(t.pitch)),mul(f,-sn(t.pitch))),s=side(f);
 return (Frame){t.p,add(mul(s,cs(t.bank)),mul(u,sn(t.bank))),
  add(mul(s,-sn(t.bank)),mul(u,cs(t.bank))),add(mul(f,cs(t.pitch)),mul(up,sn(t.pitch)))};
}
static inline V at(Frame a,float x,float y,float z){return along(along(along(a.p,a.x,x),a.y,y),a.z,z);}
static inline Frame move(Frame a,float x,float y,float z){a.p=at(a,x,y,z);return a;}
static float hair;
static U dark,metal,glint,blue,trim,glass,alloy;
static int low;
static void joint(V a,V b){seam(a,b,dark,hair);}
static void foil(V a,V b,V c,V d,U color){rim4(a,b,c,d,color,dark,hair);}
static void band(Frame f,float a,float b,float ra,float rb,float tall,U color,int lines){
 int count=low?8:20;
 V x=at(f,ra,0,a),y=at(f,rb,0,b),end=at(f,0,0,b);
 V sun=norm(v(.66f,.83f,.08f));
 V to=sub(cam,f.p);
 int lastSide=0;
 for(int i=1;i<=count;i++){
  float q=i*TAU/count,mid=q-PI/count;
  V c=at(f,ra*cs(q),ra*tall*sn(q),a),d=at(f,rb*cs(q),rb*tall*sn(q),b);
  V normal=norm(add(mul(add(mul(f.x,cs(mid)),mul(f.y,sn(mid)/tall)),b-a),mul(f.z,ra-rb)));
  float light=dot(normal,sun);
  U tone0=(lines&4)?color:light>.905f?blend(color,glint,.85f):light>.43f?tint(color,13):light>-.23f?color:light>-.63f?blend(color,blue,.67f):blend(color,dark,.58f);
  int facing=dot(normal,to)>0;
  quad(x,y,d,c,tone0);
  if(lines&8)fill(project(end),project(y),project(d),color);
  if((lines&1))joint(x,c);
  if((lines&2))joint(y,d);
  if((i>1&&lastSide!=facing)||((lines&16)&&i%5==1))joint(x,y);
  x=c;y=d;lastSide=facing;
 }
}
static void hatch(Frame f,float x,float y,float z,float length,U color,float w){
 seam(at(f,x,y,z),at(f,x,y,z+length),color,w);
}
static void scarf(Frame f,int j){
 V a=at(f,-.16f,1.19f,-.3f),b=at(f,.15f,1.18f,-.31f);
 float t=fl(18*clockT)*.05555f+.43f*j;
 int count=low?5:15;
 for(int i=1;i<=count;i++){
  float k=i/(float)count;
  float drift=sn(17*t-9*k)+.53f*sn(33*t-18*k+.73f);
  float x=(.37f*sn(8*t-5*k)-.18f)*k;
  float y=1.2f+k*(.31f+.22f*drift);
  float z=-.32f-k*2.24f;
  V c=at(f,x-.21f,y-.11f*k*drift,z),d=at(f,x+.16f,y+.12f*sn(19*t-14*k)+.06f,z+(i==count?.42f:0));
  quad(a,b,d,c,blend(trim,0x49091d,.17f+.24f*cs(18*t-9*k)));
  joint(a,c);joint(b,d);if(i==count)joint(c,d);
  if(i%3==1)seam(a,between(c,d,.63f),dark,hair*.61f);
  a=c;b=d;
 }
}
static void bay(Frame f,int s,int j){
 // Swept wing, angled brace and runner.
 V a=at(f,.39f*s,.02f,.8f),b=at(f,3.28f*s,-.52f,-1.3f),c=at(f,3.06f*s,-.49f,-1.75f),d=at(f,.4f*s,-.09f,-.48f);
 foil(a,b,c,d,metal);
 V knee=at(f,1.54f*s,-.48f,-1.78f);
 foil(d,c,knee,at(f,.38f*s,-.35f,-.96f),blue);
 V pt=between(a,b,.73f);
 foil(pt,b,c,between(d,c,.73f),j?trim:glint);
 if(!low){
  joint(between(a,b,.19f),between(d,c,.25f));
  joint(between(a,b,.24f),between(d,c,.29f));
  seam(between(a,b,.26f),between(a,b,.67f),glint,.61f);
  joint(between(a,b,.81f),between(d,c,.81f));
  foil(at(f,s*2.95f,-.48f,-1.22f),b,at(f,3.28f*s,-.56f,-1.3f),at(f,2.91f*s,-.56f,-1.2f),alloy);
 }
 Frame e=move(f,s*2.21f,-.53f,-1.25f);
 foil(at(e,-.11f,0,-.16f),at(e,.1f,0,.13f),at(e,.1f,-.28f,.22f),at(e,-.12f,-.28f,-.11f),blue);
 e=move(e,0,-.26f,0);
 band(e,-.77f,.38f,.111f,.115f,1,metal,3);
 band(e,.38f,1.42f,.12f,.011f,1,glint,0);
 if(!low){
  joint(at(e,0,-.1f,-.77f),at(e,0,-.01f,1.42f));
  joint(at(e,0,.1f,-.77f),at(e,0,.01f,1.42f));
  band(e,-.79f,-.72f,.105f,.16f,1,trim,3);
 }
}
static void rider(Frame f,int j){
 float move0=team[j].thrust;
 float dip=move0*.136f+.056f*cs(clockT*5.3f)+.11f*team[j].bump;
 f=move(f,team[j].steer*.107f,-dip*.41f,move0*.088f);
 Frame man=move(f,0,.42f,-.48f);
 band(man,-.25f,.22f,.33f,.384f,2.12f,blue,3);
 loop(i,2){
  float s=i*2-1;
  Frame side0=move(man,.328f*s,.32f,.09f);
  foil(at(side0,0,.29f,0),at(side0,.13f*s,.16f,-.2f),at(side0,.15f*s,-.1f,.03f),at(side0,0,-.08f,.19f),metal);
  foil(at(side0,0,.24f,0),at(side0,.12f*s,-.13f,0),at(side0,.1f*s,-.17f,.74f),at(side0,0,-.04f,.81f),blue);
 }
 Frame dome=move(man,team[j].steer*.07f,.958f+.022f*sn(10*clockT)-dip,.38f+move0*.184f);
 band(dome,-.295f,-.16f,.16f,.29f,1.09f,metal,9);
 band(dome,-.16f,.075f,.29f,.31f,1.11f,glint,2);
 band(dome,.075f,.28f,.32f,.17f,.94f,glass,9);
 if(!low){
  band(dome,-.33f,-.29f,.125f,.165f,1,blue,3);
  band(dome,-.14f,-.10f,.302f,.311f,1.12f,trim,0);
  loop(j,2){
   V p=at(dome,j?.30f:-.30f,0,0);P q=project(p);
   ball(q,q.z*focus*.084f,q.z*focus*.102f,alloy,dark,.8f*hair);
  }
  seam(at(dome,.277f,.105f,.12f),at(dome,.17f,.125f,.265f),glint,.67f);
 }
 scarf(f,j);
}
static void vessel(int j){
 Racer*r=&team[j];Frame f=pose(behind(r,0));P p=project(f.p);
 if(p.z<0||p.z>.56f||p.x< -focus*p.z*5||p.x>W+focus*p.z*5||(!j?0:p.z<.0032f))return;
 float pix=p.z*focus;
 low=pix<10;
 hair=bounded(pix*.049f,.41f,1.45f)/inkWidth;
 U livery[]={0xdf1833,0xefd67f,0x74cfcc,0xee8051,0xe8e5d7};
 trim=livery[j];dark=weather(0x171622,0x081824,0x242d20,0x231c24);
 metal=weather(0x8da1b5,0x6298a3,0xbec5a8,0xaea7a4);
 glint=weather(0xf8eedf,0xc1eedb,0xffffe4,0xffdebe);
 blue=weather(0x465970,0x1e4d5c,0x414c34,0x4c4051);
 alloy=weather(0x646f85,0x437886,0x869273,0x887472);
 glass=0x242a39;
 if(pix<1.45f){
  ball(p,2.9f*pix,1.03f*pix,dark,dark,0);ball(p,1.1f*pix,.66f*pix,trim,0,0);return;
 }
 loop(k,2)if(!(r->broken&(1<<k)))bay(f,k*2-1,j);
 band(f,-2.48f,-1.76f,.58f,.68f,1,alloy,3);
 band(f,-1.76f,.55f,.686f,.692f,.98f,j?blend(metal,trim,.48f):metal,27);
 band(f,.55f,1.3f,.716f,.62f,.96f,metal,3);
 band(f,1.30f,1.94f,.57f,.5f,.98f,blue,3);
 band(f,1.94f,2.16f,.58f,.62f,1,alloy,1);
 band(f,2.16f,2.88f,.62f,.51f,1,metal,3);
 band(f,2.88f,4.28f,.51f,.025f,1,glint,0);
 if(!low){
  // Dorsal fin and a thin stabilizer on a strut above the turbine.
  V pin0=at(f,0,.53f,-2.64f), pin1=at(f,0,.61f,-1.53f);
  float flap=.08f*team[j].steer;
  V vane=at(f,flap,1.15f,-2.6f),nose=at(f,flap,1.15f,-2.02f);
  foil(pin0,vane,nose,pin1,metal);
  seam(between(pin0,vane,.64f),between(pin1,nose,.64f),trim,.99f);
  foil(at(f,-1.26f+flap,1.17f,-2.74f),at(f,-.92f+flap,1.17f,-2),at(f,.92f+flap,1.17f,-2),at(f,1.26f+flap,1.17f,-2.74f),alloy);
 }
 if(!low){
  band(f,-2.29f,-2.17f,.636f,.656f,1,trim,3);
  band(f,1.57f,1.77f,.565f,.562f,1,metal,2);
  band(f,2.52f,2.63f,.576f,.56f,1,trim,1);
  loop(k,2){
   int s=2*k-1;
   joint(at(f,0,-.51f,2.88f),at(f,0,-.03f,4.26f));
   hatch(f,.687f*s,.081f,-1.59f,1.85f,dark,.72f);
   hatch(f,.527f*s,.46f,-1.74f,1.23f,glint,.82f);
   hatch(f,.555f*s,0,1.28f,.62f,glint,.68f);
   for(int i=0;i<6;i++){
    float z=-1.46f+i*.127f;
    V a=at(f,.661f*s,.22f,z);
    seam(a,at(f,.602f*s,.373f,z+.065f),dark,.62f);
   }
   foil(at(f,.49f*s,.5f,-.83f),at(f,.46f*s,.5f,.75f),at(f,.31f*s,.82f,.52f),at(f,.38f*s,.73f,-.71f),blue);
   foil(at(f,.44f*s,.47f,-1.95f),at(f,1.28f*s,.88f,-2.43f),at(f,1.19f*s,.92f,-2.68f),at(f,.43f*s,.44f,-2.35f),alloy);
  }
 }
 rider(f,j);
 band(f,-2.72f,-2.42f,.74f,.696f,1,metal,3);
 band(f,-2.81f,-2.72f,.69f,.74f,1,glint,3);
 // Concentric rings left open at the tail.
 band(f,-2.81f,-2.794f,.70f,.538f,1,metal,6);
 band(f,-2.795f,-2.768f,.539f,.421f,1,blue,5);
 band(f,-2.768f,-2.755f,.422f,.05f,1,dark,12);
 if(!low){
  loop(i,17){float a=i*TAU/17;
   seam(at(f,.59f*cs(a),.59f*sn(a),-2.824f),at(f,.653f*cs(a),.653f*sn(a),-2.824f),dark,.62f);
  }
 }
}
// Scattered flint. Show its lit upper planes, a dark root and broken hatching.
static void stones(void){
 int cx0=fl(ship.p.z/26);
 for(int i=cx0-6;i<=cx0+14;i++){
  U id=i*831u;
  float z=i*26;
  int sign=i%2?1:-1;
  float dist=28+rand01(id+11)*77;
  float x=(state()==TITLE?0:channel(z))+sign*dist;
  if(absf(x)>154||rand01(id+6)<.29f)continue;
  int n=rand01(id+88)*17+6;
  for(int j=0;j<n;j++){
   U m=id+j*217;
   V point=ground(x+signedRand(m+4)*13,z+signedRand(m+3)*11);
   P q=project(point);if(q.z<.0026f||q.z>.11f||q.x<-12||q.x>W+12||q.y<-12||q.y>H+12)continue;
   float k=rand01(m+5),r=.075f+k*k*.74f;
   if(r*q.z*focus<.48f)continue;
   float h=r*(.37f+1.61f*rand01(m+77));
   Frame f={point,v(1,0,0),up,v(0,0,1)};
   V a=at(f,-r,-.21f,0),b=at(f,r*.88f,-.17f,0),c=at(f,.62f*r,.77f*h,.13f),d=at(f,.07f*r,h,.11f),e=at(f,-.77f*r,.35f*h,0);
   U dark=blend(0x25232b,farSoil,ramp(31,335,1/q.z));
   quad(a,b,c,d,blend(dark,soil,.26f));fill(project(e),project(a),project(d),dark);
   seam(d,c,blend(sandLight,0xffd4ae,.57f),.93f);seam(a,e,dark,.8f);seam(d,e,dark,.92f);seam(c,b,dark,.75f);
   seam(a,at(f,2*r,.03f,-r),dark,.97f);
  }
 }
}

#include "acoustics.h"
// Hand-built architectural kit. Every board, light, mullion and chip has depth.
#define LIT 0x8000000
#define IRON 0x414346
#define RUST 0x924837
#define STONE 0x9a9486
#define OAK 0x805b40
static void rubble(float x,float z,int n,float span){
 for(int i=0;i<n;i++){
  float u=x+ran(-span,span),v=z+ran(-span,span);
  float w=ran(.035f,.16f);
  box(u,.003f,v,w,ran(.01f,.072f),w*(.5f+rnd()),tone(i%6==0?0xe4dcca:i%3?0x635c50:0x877c70,ran(.6f,1.25f)));
 }
}
static void plant(float x,float z,float size,int outside){
 float start=outside?-.12f:0;
 if(!outside){
  block(x,z,.59f,.59f,0);
  box(x,0,z,.44f,.45f,.44f,0x88624f);box(x,.41f,z,.5f,.1f,.5f,0xa28067);
  box(x,.51f,z,.42f,.02f,.42f,0x30251f);
 }
 box(x,start,z,size*.15f,size*1.7f,size*.15f,0x493d34);
 int count=outside?1050:90;
 for(int n=0;n<count;n++){
  float a=rnd()*TAU,t=rnd(),rad=(.14f+.54f*rnd())*(1-t*t*.85f)*size;
  float y=(.88f+t*1.25f+.1f*rnd())*size;
  float w=ran(.07f,.19f)*size;
  U base=n%4==0?0x777845:n%4==1?0x454d31:0x545e3f;
  box(x+rad*cs(a),y+start,z+rad*sn(a),w,w*ran(.45f,1.4f),w,tone(base,ran(.65f,1.4f)));
 }
}
static int axis;static float origin;
static void board(float u,float y,float v,float w,float h,float d,U c){
 if(axis)box(origin+v,y,u,d,h,w,c);else box(u,y,origin+v,w,h,d,c);
}
static void wallpiece(int vertical,float line,float l,float r,float height,int window){
 axis=vertical;origin=line;float len=r-l,m=(l+r)/2;

 U color=level==2?0x927563:level?0x868a85:0xa49f91;
 if(window)color=0x8e8e86;
 board(m,-.03f,0,len,height,.21f,color);
 for(int sign=-1;sign<=1;sign+=2){
  board(m,.03f,sign*.117f,len,.145f,.042f,0x3c342e);
  board(m,.17f,sign*.11f,len,min(height-.2f,.59f),.034f,level==2?0x614330:level==1?0x525c58:0x676154);
  board(m,min(.78f,height-.13f),sign*.12f,len,.065f,.06f,0x594737);
 }
 for(float x=l+.12f;x<r-.1f;x+=.49f)board(x,.16f,.131f,.025f,min(height-.18f,.59f),.01f,0x423c36);
 for(int i=0;i<len*8;i++){
  float u=ran(l,r),y=ran(.13f,height-.15f);
  board(u,y,.113f,ran(.04f,.19f),.07f,.022f,tone(y>.78f?color:0x645d52,ran(.52f,1.12f)));
 }
 board(m,height-.03f,0,len,.065f,.26f,0xb9b4a9);
 board(m,height+.035f,-.032f,len,.026f,.088f,window?0x804135:0x554d44);
 for(float i=l+.2f;i<r;i+=.46f)board(i,height+.038f,.068f,.035f,.009f,.088f,0x656058);
 for(int i=0;i<2;i++){
  float u=i?r-.053f:l+.053f;
  board(u,0,0,.115f,height+.08f,.32f,0x50473a);board(u,height+.07f,0,.135f,.052f,.34f,0x9d9484);
 }
 if(!window)return;
 for(float u=l+1.28f;u<r-.82f;u+=2.68f){
  float y=height<1.9f?.37f:.84f,h=height-y-.16f;
  board(u,y,0,1.67f,h,.28f,0x3b3731);
  board(u,y+.08f,0,1.49f,h-.15f,.296f,0x58616a);
  board(u,y+.085f,0,.074f,h-.1f,.324f,0x29292a);
  board(u,y+h*.65f,0,1.5f,.055f,.32f,0x353332);
  board(u,y-.06f,0,1.9f,.082f,.45f,STONE);
  for(int i=0;i<4;i++)board(u,y+h-.08f-i*.073f,0,1.55f,.04f,.337f,0x757365);
  board(u,height+.055f,-.04f,1.68f,.015f,.143f,0x54332a);
  if(height<2){
   board(u,-.86f,.2f,1.44f,.88f,.32f,0x76776c);
   for(int j=0;j<6;j++)board(u,-.76f+j*.105f,.37f,1.24f,.064f,.055f,0x303335);
  }
 }
}
static void wall(int v,float line,float l,float r,float h,int win){
 if(r<=l+.002f)return;
 block(v?line:(l+r)*.5f,v?(l+r)*.5f:line,v?.22f:r-l,v?r-l:.22f,1);
 int n=(int)((r-l)/1.81f+.58f);if(n<1)n=1;
 float d=(r-l)/n;
 for(int i=0;i<n;i++){
  float a=l+i*d;
  wallpiece(v,line,a,a+d,h,win);
 }
}
static void jamb(int a,float line,float u){
 axis=a;origin=line;

 for(int s=-1;s<=1;s+=2){
  board(u+s*.91f,0,0,.145f,2.21f,.29f,0x664630);
  board(u+s*.91f,.02f,.142f,.15f,2.13f,.045f,0x9a7750);
  for(int j=0;j<3;j++)board(u+s*.85f,.22f+j*.76f,.14f,.062f,.127f,.056f,0xb69661);
 }
 board(u,0,0,1.8f,.024f,.27f,0xbaa682);
 doors[countDoors++]=(Door){a?P(line,u):P(u,line),0,0,a};
 block(a?line-.68f:u+.94f,a?u+.94f:line-.68f,a?1.32f:.12f,a?.12f:1.32f,1);
}
static void paper(float x,float y,float z,int n){
 for(int i=0;i<n;i++){
  float w=ran(.12f,.23f);box(x+ran(-.38f,.38f),y+i*.004f,z+ran(-.24f,.24f),w,.006f,w*1.37f,tone(i%4?0xd0c7b4:0x956d45,ran(.66f,1)));
 }
}
static void seat(float x,float z,float w,U fabric,int facing){
 block(x,z,w,.863f,0);
 box(x,.05f,z,w-.1f,.33f,.7f,0x352a22);
 box(x,.32f,z,w,.18f,.82f,fabric);
 box(x,.38f,z-.35f*facing,w,.53f,.22f,tone(fabric,.87f));
 int n=(int)(w/.65f+.18f);if(n<1)n=1;
 for(int i=0;i<n;i++){
  float u=x+(i+.5f-n*.5f)*(w-.21f)/n;
  box(u,.48f,z+.06f*facing,(w-.21f)/n-.025f,.12f,.62f,tone(fabric,1.22f));
  box(u,.55f,z-.245f*facing,(w-.22f)/n-.015f,.34f,.16f,fabric);
 }
 for(int i=-1;i<=1;i+=2)box(x+i*(w*.5f-.072f),.35f,z,.145f,.35f,.84f,tone(fabric,.85f));
}
static void desk(float x,float z,float w,int pc){
 block(x,z,w,.96f,0);
 U wood=level==1?0x79766a:0x80563a;
 for(int i=-1;i<=1;i+=2){
  float u=x+i*(w*.5f-.34f);
  box(u,0,z,.61f,.781f,.85f,tone(wood,.75f));
  for(int j=0;j<3;j++){
   box(u,.06f+j*.24f,z+.435f,.54f,.21f,.06f,wood);
   box(u,.18f+j*.24f,z+.47f,.18f,.04f,.044f,0xbaa179);
  }
 }
 box(x,.78f,z,w,.105f,.96f,wood);box(x,.884f,z,w-.02f,.017f,.96f,tone(wood,1.32f));
 paper(x+w*.21f,.91f,z,6);
 if(pc){
  box(x-.24f,.914f,z-.18f,.36f,.04f,.27f,IRON);
  box(x-.24f,.928f,z-.18f,.095f,.24f,.08f,IRON);
  box(x-.24f,1.083f,z-.18f,.71f,.451f,.095f,0x242328);
  box(x-.24f,1.115f,z-.125f,.62f,.378f,.006f,pc==2?0x1f292a:0x658489);
  box(x-.27f,.906f,z+.21f,.55f,.052f,.18f,0x2e2f2d);
  box(x-.521f,1.105f,z-.119f,.017f,.014f,.015f,LIT|0x8cd2a0);
  for(int j=0;j<6;j++){
   box(x-.33f,1.421f-j*.045f,z-.117f,.23f+.081f*sn(j*17),.014f,.009f,0xa9c7bd);
   box(x-.044f,1.26f+j*.026f,z-.117f,.098f,.011f,.008f,0x293832);
  }
  for(int j=0;j<4;j++)box(x-.27f,.958f,z+.14f+j*.04f,.51f,.011f,.023f,0x605e54);
 }
 box(x-w*.37f,.91f,z,.13f,.15f,.13f,0xb9a881);box(x-w*.37f,1.059f,z,.095f,.002f,.095f,0x4d3729);
 if(w>2.4f){
  box(x+w*.38f,.91f,z-.2f,.21f,.055f,.2f,IRON);box(x+w*.38f,.91f,z-.2f,.039f,.51f,.049f,0xab8653);
  box(x+w*.38f,1.33f,z-.18f,.36f,.21f,.32f,0x435543);
  box(x+w*.38f,1.293f,z-.18f,.33f,.047f,.29f,0x735934);
 }
}
static void shelf(float x,float z,int count,int type){
 for(int i=0;i<count;i++){
  float u=x+.84f*(i+.5f-count*.5f);
  block(u,z,.84f,.57f,1);
  U paint=type==1?0x944639:type==2?0x545d58:0x684935;
  box(u,.012f,z,.82f,1.97f,.52f,tone(paint,.58f));
  box(u,1.982f,z,.83f,.038f,.56f,tone(paint,1.2f));
  for(int n=0;n<5;n++){
   float y=.07f+n*.38f;
   if(type){
    box(u,y,z+.26f,.772f,.346f,.047f,tone(paint,ran(.88f,1.11f)));box(u,y+.17f,z+.286f,.23f,.12f,.022f,0xbdb5a3);
    box(u,y+.08f,z+.3f,.25f,.063f,.058f,0x393433);
   }else{
    box(u,y,z+.14f,.815f,.04f,.36f,paint);
    for(int j=0;j<7;j++){
     U cols[]={0x765240,0x454835,0xae8660,0x994532,0x50585b,0x806956};
     float p=u+.109f*(j-3);box(p,y+.04f,z+.25f,.098f,ran(.23f,.32f),.105f,cols[(int)(rnd()*6)]);
     box(p,y+.113f,z+.31f,.085f,.032f,.02f,0xb2ad90);
    }
   }
  }
 }
}
static void rug(float x,float z,float w,float d){
 tagFloor(x,z,w,d,CARPET);
 box(x,.001f,z,w,.009f,d,0x68362c);
 for(int i=0;i<4;i++)box(x,.01f+.002f*i,z,w-.12f-i*.11f,.002f,d-.12f-i*.11f,i%2?0x69372c:0x9c7756);
 for(float i=-w/2+.38f;i<w/2-.26f;i+=.22f)for(float j=-d/2+.38f;j<d/2-.26f;j+=.22f)
 box(x+i,.018f,z+j,.113f,.002f,.11f,rnd()<.5f?0x754239:0x7b4837);
}


// Architecture for a continuous descent. The two lift shafts line up vertically.
static void drum(float x,float y,float z,float rad,float h,U c){
 int count=2+(int)(rad*18);float dz=rad*2/count;
 for(int j=0;j<count;j++){
  float v=-rad+dz*(j+.5f),w=root(max(.0001f,rad*rad-v*v));
  box(x,y,z+v,2*w,h,dz+.001f,tone(c,.94f+.06f*cs(v/rad*PI)));
 }
}
static void motor(float x,float z,float w,float length){
 block(x,z,w,length,1);
 box(x,.08f,z,w,1.12f,length,0x788486);
 box(x,1.2f,z,w+.03f,.073f,length+.03f,0xabb2af);
 for(int n=-1;n<=1;n+=2){
  box(x+n*w*.42f,0,z,.105f,.18f,length+.23f,IRON);
  box(x+n*w*.472f,.09f,z,.062f,1.17f,length+.067f,0xb3b0a1);
 }
 for(int n=0;n<12;n++){
  box(x,.32f+n*.056f,z+length*.5f,w*.81f,.032f,.063f,0x1a2328);
  box(x+w*.5f,.25f+n*.068f,z,.061f,.045f,length*.82f,0x222b2e);
 }
 int count=length>w*1.49f?2:1;
 for(int j=0;j<count;j++){
  float v=z+((j+.5f)/count-.5f)*length;
  float r=.399f*min(w,length/count);
  drum(x,1.274f,v,r,.046f,0x283137);
  for(int i=0;i<20;i++){
   float a=(i-9.5f)*r*.098f;
   box(x+a,1.32f,v,r*.034f,.021f,2*root(r*r-a*a),0x788483);
  }
  drum(x,1.34f,v,r*.23f,.05f,0x97958a);
 }
}
static void antenna(float x,float z){
 block(x,z,.72f,.78f,1);
 box(x,0,z,.69f,.56f,.78f,0x62676b);box(x,.56f,z,.114f,3.36f,.114f,IRON);
 for(int i=0;i<5;i++){
  float y=1.71f+.42f*i;
  box(x,y,z,.166f,.088f,.16f,0x998574);
  box(x,y+.07f,z,1.72f-i*.241f,.035f,.071f,0x9a9a9a);
  for(int s=-1;s<=1;s+=2)box(x+s*(.812f-.12f*i),y+.085f,z,.05f,.05f,.35f,0xc1bbbb);
 }
}
static void crate(float x,float z,float w,float d,float h,int steel){
 block(x,z,w,d,h>=1.13f);
 U c=steel?0x566253:0x96734f;
 box(x,.06f,z,w,h-.12f,d,tone(c,.84f));
 for(int i=0;i<6;i++)box(x+((i+.5f)/6-.5f)*w,h-.061f,z,w/6-.015f,.057f,d,tone(c,ran(.89f,1.15f)));
 for(int s=-1;s<=1;s+=2){
  box(x+s*w*.343f,.03f,z,.083f,h+.015f,d+.048f,steel?0x292822:0xb89572);
  box(x,h*.5f+s*(h*.5f-.075f),z,w+.061f,.115f,d+.067f,tone(c,1.16f));
 }
 box(x,h*.62f,z+.5f*d,.29f,.146f,.035f,0xc2af84);
 for(int j=0;j<4;j++)box(x-.089f+j*.048f,h*.65f,z+.5f*d+.021f,.022f,.071f,.01f,IRON);
}
static void drums(float x,float z,int n){
 for(int j=0;j<n;j++){
  float u=x+.772f*j;block(u,z,.69f,.69f,0);
  drum(u,0,z,.336f,.976f,j%2?0x925736:0x725343);
  for(int k=0;k<4;k++)drum(u,.01f+.31f*k,z,.36f,.042f,IRON);
  drum(u,.975f,z,.303f,.029f,0x846353);drum(u+.17f,1,z,.054f,.024f,0x393635);
 }
}
static void tank(float x,float z,float rad){
 block(x,z,rad*1.94f,rad*1.94f,1);
 drum(x,0,z,rad,2.02f,0x657879);
 for(int j=0;j<4;j++)drum(x,.13f+j*.61f,z,rad+.052f,.081f,j==2?0xb98a42:0x484e50);
 for(int i=0;i<5;i++)drum(x,2.016f+i*.063f,z,rad*(1-.12f*i),.068f,0x879596);
 drum(x,2.353f,z,.3f,.12f,0x4d5153);
 for(int i=0;i<12;i++){float a=TAU*i/12;box(x+cs(a)*.235f,2.467f,z+sn(a)*.235f,.042f,.034f,.042f,0xa9aab2);}
 for(int j=-1;j<=1;j+=2)box(x+j*.22f,0,z+rad,.046f,2.33f,.068f,0x98988c);
 for(int j=0;j<9;j++)box(x,.185f+.25f*j,z+rad,.48f,.059f,.07f,0x98988c);
}
static void pipes(int side,float u,float a,float b){
 for(float v=a;v<b;v+=1.5f){
  float w=min(b-v,1.5f),m=v+.5f*w;
  axis=side;origin=u;
  for(int j=0;j<3;j++){
   float h=.52f+.35f*j;
   board(m,h,0,w,.183f,.203f,j==1?0x9a4930:0x70787b);
   board(m,h+.15f,0,w,.051f,.15f,j==1?0xc67045:0x9da8aa);
   board(m-w*.34f,h-.03f,0,.078f,.26f,.26f,0x31373b);
  }
  block(side?u:m,side?m:u,side?.26f:w,side?w:.26f,0);
 }
}
static void rack(float x,float z,int count){
 for(int n=0;n<count;n++){
  float u=x+n*.932f;
  block(u,z,.92f,.98f,1);
  box(u,0,z,.89f,2.119f,.96f,0x424854);
  box(u,2.115f,z,.91f,.045f,.972f,0x979e98);
  for(int j=0;j<15;j++){
   float y=.15f+j*.122f;box(u,y,z+.49f,.81f,.097f,.063f,0x27282a);
   box(u+.24f,y+.026f,z+.53f,.17f,.034f,.036f,0x777675);
   if(n%2||j%3==0)box(u-.34f,y+.02f,z+.533f,.024f,.025f,.02f,LIT|(j%4?0x65a49c:0xa64b39));
  }
  for(int j=0;j<6;j++)box(u,2.16f,z-.33f+j*.124f,.72f,.012f,.06f,0x22262a);
 }
}
static void perimeter(void){
 // Only the roof has weather, parapets and an open view down to other buildings.
 for(int i=0;i<4;i++){
  int v=i&1;float e=i<2?0:v?spanX:spanZ;
  float length=v?spanZ:spanX;
  float h=!level?.43f:(i<2?2.58f:.94f);
  axis=v;origin=e;
  board(length*.5f,-3.39f,0,length,3.38f,.45f,0x34383b);
  for(float u=0;u<length;u+=2){
   board(u+1,-.02f,0,1.984f,h,.261f,level>=3?0x696760:0x737675);
   board(u+1,h-.024f,0,1.994f,.07f,.31f,0xaaa8a1);
   if(level>=3){
    for(int j=0;j<5;j++)board(u+1,.15f+.46f*j,.124f,1.96f,.025f,.033f,0x41403c);
    board(u+.09f,.01f,.1f,.121f,h+.13f,.22f,0x7c7d77);
   }else if(level&&i<2){
    board(u+1,.72f,.144f,1.762f,1.42f,.044f,0x171d2b);
    for(int j=0;j<12;j++)board(u+1,1.27f+j*.07f,.194f,1.75f,.041f,.09f,0x707780);
    board(u+1,.675f,.17f,1.85f,.12f,.235f,0x9d9f97);
   }
   if(!level){
    board(u+.12f,.36f,0,.061f,.58f,.062f,0x949697);
    board(u+1,.91f,0,2,.041f,.057f,0xa0a2a1);
    board(u+1,.668f,0,2,.029f,.042f,0x757775);
   }
  }
  block(v?e:length/2,v?length/2:e,v?.3f:length,v?length:.3f,1);
 }
}
static void underlay(void){
 if(!level){
  for(int i=-3;i<=7;i++)for(int j=-3;j<=6;j++){
   float x=i*6.3f-2,z=j*6.3f-2;
   if(x>-3&&x<spanX+3&&z>-3&&z<spanZ+3)continue;
   float y=ran(-3.59f,-1.45f);
   box(x,-3.81f,z,5.31f,3.81f+y,5.71f,0x343b48);
   for(int b=0;b<4;b++){
    box(x+ran(-1.8f,1.8f),y,z+ran(-1.8f,1.8f),.83f,.27f,.95f,0x464a49);
    for(int r=0;r<2;r++)if(rnd()<.49f)box(x-2+b*1.18f,y-.45f-r*.72f,z+2.86f,.56f,.245f,.044f,0x938271);
   }
  }
 }else if(level>=3){
  for(int i=-7;i<spanX*2+7;i++)for(int j=-7;j<spanZ*2+7;j++){
   float x=i*.51f,z=j*.51f;
   if(x>.14f&&x<spanX-.2f&&z>.14f&&z<spanZ-.2f)continue;
   float h=sat(1-max(max(-x,x-spanX),max(-z,z-spanZ))*.32f);
   box(x,-2,z,.54f,1.97f*h*ran(.63f,1),.54f,tone(0x514c41,ran(.78f,1.18f)));
  }
 }
 if(!level){
  // Two visible storeys of the base beyond the lip of the roof.
  for(int k=0;k<2;k++){
   axis=k;origin=k?spanX:spanZ;
   for(int j=0;j<(k?spanZ:spanX)/2;j++){
    float u=1+j*2;
    board(u,-3.57f,.035f,1.985f,3.53f,.337f,0x696967);
    board(u,-.61f,.236f,1.99f,.16f,.27f,0x827e72);
    board(u,-2.69f,.198f,1.44f,1.67f,.083f,0x192639);
    board(u,-2.72f,.267f,1.59f,.103f,.238f,0x7c837e);
    for(int n=-1;n<=1;n++)board(u+.597f*n,-2.65f,.251f,.046f,1.62f,.072f,0x656862);
    for(int n=0;n<5;n++)board(u,-1.15f-.142f*n,.247f,1.41f,.072f,.083f,0x545761);
    board(u-.914f,-3.53f,.251f,.137f,3.54f,.144f,0x757478);
   }
  }
 }
 box(spanX*.5f,-3.3f,spanZ*.5f,spanX+.15f,3.256f,spanZ+.15f,0x494846);
 for(int j=0;j<spanZ*2;j++)for(int i=0;i<spanX*2;i++){
  float x=i*.5f+.25f,z=j*.5f+.25f;
  U c=level==0?0x727a83:level==1?0x827f79:level==2?0x898478:level==3?0x777773:0x6e7477;
  float t=.92f+.061f*sn(x*4+sn(z*2))*cs(z*1.3f)+ran(-.074f,.074f);
  if(level==1&&x<8.6f&&z<10)c=0x776050;
  if(level>=3&&j%5==2)t*=.84f;
  box(x,-.045f,z,i%2?.499f:.491f,.045f,j%2?.499f:.491f,tone(c,t));
  if(i%2&&j%2)box(x+.203f,.001f,z+.199f,.037f,.005f,.04f,0x343335);
  if(!level||level==2)for(int k=0;k<4;k++){
   float u=ran(-.23f,.23f),v=ran(-.22f,.22f);
   box(x+u,.002f,z+v,.096f,.003f,.087f,tone(c,ran(.6f,1.45f)));
  }
 }
 for(int i=0;i<82;i++)rubble(ran(.48f,spanX-.48f),ran(.45f,spanZ-.45f),6,.39f);
 if(!level){
  // Shallow water gathered in the joints of the roof.
  U seed=rng;
  for(int p=0;p<37;p++){
   float x=ran(.6f,spanX-.6f),z=ran(.6f,spanZ-.6f),w=ran(.46f,1.21f),d=ran(.29f,.69f);
   for(int i=-12;i<=12;i++)for(int j=-7;j<=7;j++){
    float u=i*.097f,v=j*.097f;
    if(sq(u/w)+sq(v/d)+.21f*sn(j*.96f+i*.72f)+.17f*sn(i*.76f)>ran(.76f,1.13f))continue;
    tagFloor(x+u,z+v,.098f,.098f,WATER);
    box(x+u,.004f,z+v,.098f,.004f,.098f,tone(0x9aa9b8,.77f+.15f*sn(i*.74f-j*.46f)+ran(-.084f,.126f)));
   }
  }
  rng=seed;
 }
 perimeter();
}
static void cabin(float x){
 tagFloor(x,1.606f,2.55f,2.57f,SILL);
 // Fixed shaft with a real open floor and a landing. Sliding leaves are dynamic.
 block(x,1.15f,2.74f,2.31f,1);
 box(x,.009f,1.22f,2.63f,.043f,2.05f,0x868b88);
 box(x,0,.23f,2.74f,2.34f,.14f,0x757973);
 for(int j=-1;j<=1;j+=2){
  box(x+j*1.29f,0,1.3f,.132f,2.38f,2.18f,0x666966);
  box(x+j*1.289f,0,2.34f,.191f,2.437f,.189f,0xadaa98);
  box(x+j*1.265f,1.18f,2.43f,.129f,.41f,.052f,0x60594f);
  box(x+j*1.265f,1.399f,2.472f,.067f,.093f,.049f,0xcbac7c);
 }
 for(int n=0;n<13;n++)box(x-1.2f+n*.2f,.061f,1.33f,.032f,.015f,2,0x3e4346);
 for(int n=0;n<4;n++)box(x,.021f,2.34f+n*.075f,2.52f,.066f,.042f,0xab9a80);
 for(int j=0;j<11;j++)box(x-1.08f+j*.216f,.028f,2.83f,.119f,.012f,.12f,0xb69351);
}
static void partition(int v,float line,float a,float b,float door,float h){
 if(door>a&&door<b){wall(v,line,a,door-.94f,h,0);wall(v,line,door+.94f,b,h,0);jamb(v,line,door);}
 else wall(v,line,a,b,h,0);
}
#include "plans.h"

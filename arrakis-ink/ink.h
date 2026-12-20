// Ink edition. The washes follow the projected relief. The pen sees the
// nearest piece of geometry and has its own six drawings per gait cycle.
#include "pigments.h"
static int tick;
static float pen, paperY[MAXW], lipY[MAXW];
static U lead,umber,cream,clay[7];
static float frontX,frontY,frontR;

#include "palette.h"
static void preparePaint(int cover){
 tick=reduced?0:fl(now*10+.0001f)%42;
 pen=bounded(min(W/562.f,H/536.f),.69f,2.76f);
 setPalette();
}
static void frontispiece(void){
 float focal=min(H*(wide?.831f:.667f),.863f*W);
 camera(v(0,100,-21),0,focal,H*.69f);
 frontX=W*(wide?.665f:.613f);frontY=H*(wide?.525f:.612f);
 frontR=(wide?3.13f:2.83f)*focal/10.4f;
 float phase=fl(now*10)*.1f,stir=reduced?0:sn(phase*TAU/4.2f);
 // A sloped bank in front of the head clips the moving rings in depth.
 loop(x,W){
  int X=x*640/W;
  // Aeolian slip faces. A long convex shoulder rolls over into the lee.
  float u0=x/(float)W,h=0;
  for(int n=-15;n<=15;n++)h+=crestY[(int)bounded(X+n,0,639)]*(16-absf(n));
  paperY[x]=H*(W<H*.77f?.109f:0)+H*h/(640.f*256)*(W<H*.77f?.84f:1.f);
  float farBank=H*(.372f-.067f*u0-.029f*sn(6.7f*u0+.17f)+.01f*sn(17*u0));
  float back=H*(.407f-.052f*u0+.027f*sn(9.3f*u0-.58f)+.014f*sn(14.4f*u0));
  float mid=H*(.587f-.15f*u0+.047f*sn(6.12f*u0-1.81f));
  float front=H*(.785f+.081f*sn(4.16f*u0-.61f)-.122f*u0);
  float arc=H*(.994f-.156f*u0-.045f*sn(5*u0+.38f));
  float u=(x-frontX)/frontR;
  float cut=.69f+.126f*stir-.135f*u+.072f*cs(u*3.5f)+.037f*sn(10*u+stir)+.017f*cs(23*u+stir);
  cut-=.4f*ramp(1.48f,2.44f,-u);
  lipY[x]=frontY+frontR*cut;
  loop(y,H){
   int k=x+y*W;
   mist[k]=0;depth[k]=0;page[k]=0xfff3f3c3;media[k]=AIR;
   if(y<paperY[x]){
    if(y>=farBank){media[k]=SAND;mist[k]=y>=back?120:110;}
    continue;
   }
   media[k]=SAND;
   int Y=bounded(crestY[X]+(y-paperY[x])*640/H,0,639);
   float along=y/(float)H+.096f*u0;
   float a=field(5*u0,8*along);
   float b=field(14*u0,43*along+.009f*a);
   float wash=.0066f*a+.0056f*b+.0032f*field(u0*59,along*107);
   float texture=ochre[(Y>>1)*320+(X>>1)]*.15f+wash;
   float wave=(y-paperY[x])/H;
   float crest=(.19f-.095f*sn(4.3f*u0+.14f))*(.16f+1.34f*u0);
   float edge=H*(.0037f*wash+.000081f*field(x*12.f/W,y*21.f/H));
   float light=4.85f+texture-1.34f*ramp(.006f,.19f,wave);
   if(wave>crest+edge/H)light=1.62f+1.75f*ramp(0,.14f,wave-crest)+texture;
   if(y>mid+edge)light=5.68f+texture-2.25f*ramp(0,.22f,(y-mid)/H);
   if(y>mid+edge+H*(.03f+.19f*sq(u0-.73f)*2.8f))
    light=1.25f+.48f*sn(7*u0)+texture+1.4f*ramp(.03f,.22f,(y-mid)/H);
   if(y>front+edge)light=5.73f-2.67f*ramp(0,.16f,(y-front)/H)+texture;
   if(y>arc+edge)light=2.09f+.51f*cs(6*u0)+texture;
   if(y-paperY[x]<max(1,H*.003f))light=6;
   mist[k]=bounded(light*16,0,96);
   if(y>=lipY[x])depth[k]=.26f;
  }
 }
 materialGain=1;
 drawWorm(1);
}
// A pressure mark has dense paint at its centre and dry fibres at the edge.
// Vary the edge per drawing, independent of the simulation or display rate.
static inline void dab(float x,float y,float radius,U c,float opacity,U s){
 float end=radius+.68f;
 int top=max(0,fl(y-end)),bottom=min(H-1,fl(y+end)),a=max(0,fl(x-end)),b=min(W-1,fl(x+end));
 for(int j=top;j<=bottom;j++)for(int i=a;i<=b;i++){
  int k=j*W+i;
  float d=sq(x-i)+sq(y-j);
  if(d>end*end)continue;
  float br=rand01((U)k*379u+s);
  float strength=sat(radius+.38f-root(d)+.78f*(br-.5f));
  page[k]=blend(page[k],c,opacity*strength);
 }
}
static void stroke(float x,float y,float dx,float dy,float r,U c,float strength,U s){
 int n=max(1,root(dx*dx+dy*dy)/max(.84f,r*.93f));
 float curl=.53f*pen*(rand01(s+67)-.5f);
 loop(i,n+1){
  float t=i/(float)n,w=(.68f+.51f*rand01(i+82*s))*(.47f+1.75f*t*(1-t));
  dab(x+t*dx+4*curl*t*(1-t),y+t*dy,w*r,c,strength,s*217u);
 }
}
// Breaks in depth and materials drive the contour. Avoid an outline around
// every triangle, or every tooth when the creature is a speck on the horizon.
static inline int flesh(int a){return a==RIND||a==BAND_A||a==BAND_B;}
static void edgeMark(int k,int j,int x,int y,int cover,U s){
 int a=media[k],b=media[j];
 int ship=a==COCKLE||b==COCKLE||a==KEEL||b==KEEL;
 int trooper=!ship&&(a>=MANTLE||b>=MANTLE);
 if(a>=MANTLE)a=COAT;
 if(b>=MANTLE)b=COAT;
 if(a==FANG||b==FANG){
  if(s%5<3)dab(x+.36f*pen,y+.13f*pen,pen*(.66f+.74f*rand01(s)),s&4?cream:lead,.47f,s);
  return;
 }
 if(a==b||a==SPOOR||b==SPOOR||a==RUBBLE||b==RUBBLE||a+b==1)return;
 float z=max(depth[k],depth[j]),size=bounded(F*z*.145f,.44f,1);
 float r=1.78f*pen,alpha=.91f;
 U c=lead;
 if(a==TUFF||b==TUFF){
  if(a<=TUFF&&b<=TUFF){r*=.71f;alpha*=.66f*ramp(.00044f,.004f,z);c=umber;}
 }else if(flesh(a)&&flesh(b)){
  if(F*z<7||s%17==3)return;
  r*=.73f;alpha*=.79f;
 }else if(a==WELL||b==WELL){
  if(flesh(a)||flesh(b)){alpha=.81f;r*=.88f;}
 }else if((a==RIG||b==RIG||a==COAT||b==COAT)&&z>.016f)r*=(a==COAT||b==COAT)?.68f:.91f;
 if(j==k+W&&(a==SAND||a==AIR)&&(flesh(b)||b==RIG||b==COAT)&&amber>0){
  c=blend(c,lightSet.highlight,amber);alpha*=1-.15f*amber;r*=1-.28f*amber;
 }
 if(ship){r*=.52f;alpha*=.46f;}
 if(trooper){
  float resolve=ramp(4,28,F*z);
  alpha*=.32f+.59f*resolve;r*=.51f+.37f*resolve;
 }
 if(alpha<.02f)return;
 float dx=.71f*rand01(s+13)-.35f,dy=.91f*rand01(s*43)-.46f;
 r*=size*(.72f+.61f*rand01(s))*(1+.12f*sn(.3f*x+.45f*y+.54f*tick));
 dab(x+dx*pen,y+dy*pen,max(.57f,r),c,alpha,s);
 if((s&7)==1&&r>1)stroke(x-.43f*r,y-.59f*r,r+1,r*1.19f,.63f*r,c,.43f,s+5);
}
// Sharp ridges have a narrow light-catching lip and a warm shaded side.
// Ground only. In particular the contour cannot run across the worm or a fleet.
static void duneEdges(int cover){
 loop(x,W){
  int y0=bounded(paperY[x],0,H-1);
  if(!y0)continue;
  int k=y0*W+x;
  if(cover&&media[k]!=SAND&&y0+1<H){y0++;k+=W;}
  if(media[k]!=SAND)continue;
  float age=tick/42.f;
  float q=x*1.f/W;
  float light=.75f+.18f*sn(24*q+age*TAU);
  if(y0>0&&media[k-W]==AIR)page[k-W]=blend(page[k-W],clay[3],.42f);
  for(int n=0;n<min(3*pen,H-y0);n++)
   if(media[k+W*n]==SAND)page[k+W*n]=blend(page[k+W*n],clay[6],light*ramp(3*pen,0,n));
 }
 if(cover)return;
 for(int y=2;y<H;y++)for(int x=0;x<W;x++){
  if(y<floors[x]+2)continue;
  int k=y*W+x;
  if(media[k]!=SAND||media[k-W]!=SAND||depth[k]<.003f||depth[k]<depth[k-W]*1.25f)continue;
  float a=ramp(1.2f,1.84f,depth[k]/max(depth[k-W],.000001f));
  page[k-W]=blend(page[k-W],clay[0],.39f*a);
  page[k]=blend(page[k],clay[6],.84f*a);
 }
}
// Wind corrugations on the title bank narrow and fade into the distance.
static void bankRipples(void){
 loop(x,W){
  float q=x/(float)W;
  float tilt=sn(5.1f*q+.42f);
  float zone=H*(.91f-.074f*q-.059f*tilt);
  float lower=H*(.489f-.178f*q+.012f*cs(q*11));
  loop(i,17){
   int group=i>=10;
   float row=group?i-10:i;
   float dx=q-(group?.84f:.37f)+.022f*row;
   float where=group?lower:zone;
   float flare=1+.166f*sn(8*q+.36f*row);
   float y=where+H*((group?.0071f:.0093f)*row*flare+.003f*sn(q*17+row*.47f)+.0027f*sn(q*32+row*.94f));
   float a=ramp(group?.284f:.413f,.058f,absf(dx))*ramp(0,1.6f,row+1)*ramp(group?7:10,2,row);
   a*=.81f+.19f*sn(22*q+.95f*row);
   if(y<=paperY[x]+5||y>=H-2||y<3||a<.04f)continue;
   int k=fl(y)*W+x;
   float f=y-fl(y);
   if(media[k]==SAND&&media[k-W]==SAND&&media[k+W]==SAND){
    page[k-W]=blend(page[k-W],clay[6],.52f*a*(1-f));
    page[k]=blend(page[k],f>.5f?clay[6]:clay[0],absf(.5f-f)*a);
    page[k+W]=blend(page[k+W],clay[0],.51f*a*f);
   }
  }
 }
}
static void windMarks(int cover){
 if(cover){
  bankRipples();
  // Sand piled on the lower lip casts a broken umber shadow.
  loop(x,W){
   int cut=fl(lipY[x]);
   if(cut<2||cut>=H||!flesh(media[(cut-1)*W+x]))continue;
   float a=ramp(-2.31f,-1.41f,(x-frontX)/frontR);
   float width=frontR*(.075f+.057f*sn(x*6.2f/frontR)+.022f*sn(x*22.f/frontR));
   for(int y=cut;y<min(H,cut+width);y++){
    int k=y*W+x;
    if(media[k]==SAND)page[k]=blend(page[k],umber,.47f*a*ramp(width,0,y-cut));
   }
  }
  // The bank throws short arcs of dry paint when the head lifts.
  loop(i,88){
   float t=rand01(711+i)+(tick/14.f)*(i%3==1?2:1);t-=fl(t);
   float side=i%2?-1:1,height=(.038f+.24f*rand01(i+36))*frontR;
   float u=side*(.57f+.32f*rand01(i+17));
   float x0=frontX+frontR*u;
   float x=x0+t*side*frontR*(.12f+rand01(i+59)*.74f);
   if(x<0||x>=W)continue;
   float y=lipY[(int)bounded(x0,0,W-1)]-4*height*t*(1-t)+.22f*height*t;
   float size=(.58f+.54f*rand01(i+217))*pen;
   if(y<0||y>H-1)continue;
   stroke(x,y,side*size*(4.3f+2*rand01(i+238)),size*(t-.5f)*4,size,i%4==0?clay[1]:cream,.75f*sn(PI*t),i+tick);
  }
 }
 loop(i,cover?12:6){
  float t=rand01(i+31)-tick/42.f;t=t-fl(t);
  float X=t*W,Y=(.066f+rand01(437+i)*.63f)*H+pen*18*sn(TAU*t+3*i);
  if(Y<0||Y>=H||X<0||X>=W)continue;
  if(media[fl(Y)*W+fl(X)]>SAND||(cover&&Y<H*.26f))continue;
  U c=Y<=paperY[fl(X)]?blend(cream,umber,.25f):cream;
  float l=pen*(3+7*rand01(i));
  l*=1.52f;
  stroke(X,Y,l,.13f*l*sn(18*t+i),.81f*pen,c,.62f,i+tick*31);
 }
}
#include "spice.h"
// Cache the daylight ramp once per frame instead of re-evaluating
// the whole palette for each wind ripple. Depth is quantized only for
// the low-frequency light and haze, never for silhouettes or collisions.
static U sandLight[65][256];
static float fogDepth[1025],fogGust[1025];
static void mobileLight(void){
 loop(j,65)loop(l,256){
  float v=l<42?l/42.f:l<112?1+(l-42)/43.f:l<169?2.63f+.044f*(l-112):5.14f+.018f*(l-169);
  v+=mix(1.41f*j/64,.63f,amber);
  int b=bounded(v,0,5);
  float f=v-b;
  sandLight[j][l]=blend(clay[b],clay[b+1],.63f*f+.37f*ramp(.39f,.61f,f));
 }
 loop(j,1025){
  float z=j*(1.f/8192.f),fog=ramp(.018f,.0012f,z),fall=1-.86f*solar;
  fogDepth[j]=fall*fog*mix(.56f,.8f,amber);
  fogGust[j]=fall*(1-amber)*.42f*ramp(.096f,.009f,z);
 }
}
static void illustrate(int cover){
 prepareField(cover);
 preparePaint(cover);inkSky(cover);
 if(!cover)loop(x,W)paperY[x]=floors[x];
 if(mobilePass)mobileLight();
 loop(y,H)loop(x,W){
  int k=y*W+x,m=media[k];U c=page[k];
  if(m==AIR)continue;
  int l=(c>>8)&255,r=(c>>16)&255;
  switch(m){
   case SAND:{
    if(cover){
     int ramp16=mist[k],t=ramp16>>4;
     c=ramp16==110?lightSet.haze:ramp16==120?blend(clay[2],lightSet.haze,.6f):t>=6?clay[6]:over(clay[t],clay[t+1],(ramp16&15)*16);
    }else if(mobilePass){
     int slice=(int)(.5f+64*ramp(.026f,.13f,depth[k]));
     c=sandLight[slice][l];
    }else{
     // A small amount of wet colour between the seven ochre tones
     // keeps the transition off the long face of each dune.
     float light=l<42?l/42.f:l<112?1+(l-42)/43.f:l<169?2.63f+.044f*(l-112):5.14f+.018f*(l-169);
     light+=mix(1.41f*ramp(.026f,.13f,depth[k]),.63f,amber);
     int t=bounded(light,0,5);
     float a=light-t;
     c=blend(clay[t],clay[t+1],.63f*a+.37f*ramp(.39f,.61f,a));
    }
    if(!cover&&r!=0){
     if(r>128)c=blend(c,clay[6],(r-128)*.0053f);
     else c=blend(c,clay[0],(128-r)*.0047f);
    }
    if(!cover){
     c=spiceSand(c,x,y,depth[k]);
     if(mobilePass){
      int z=(int)min(1024,depth[k]*8192+.5f);
      float fog=fogDepth[z];
      if(fogGust[z]>0){
       float gust=field((x&~3)*.008f+now*.35f,y*.13f+now*.13f)*.006f+.45f;
       fog+=fogGust[z]*gust;
      }
      c=blend(c,lightSet.haze,fog);break;
     }
     float fog=ramp(.018f,.0012f,depth[k]);
     if(amber<1){
      float gust=field(x*.008f+now*.35f,y*.13f+now*.13f)*.006f+.45f;
      fog=mix(sat(.56f*fog+.42f*ramp(.096f,.009f,depth[k])*gust),.8f*fog,amber);
     }else fog*=.8f;
     c=blend(c,lightSet.haze,fog*(1-.86f*solar));
    }
    break;
   }
   case RUBBLE:c=clay[l<54?0:3];break;
   case TUFF:{
    float fog=ramp(.005f,.00058f,depth[k]);
    c=blend(lightSet.rock,clay[3],ramp(33,165,l)*.76f);
    c=blend(c,lightSet.haze,mix(.97f,.79f,amber)*fog);
    if(solar>0)c=blend(c,clay[1],.84f*solar);
    break;
   }
   case RIG:
    c=lightSet.vehicle[l<43?0:l<67?1:l<100?2:l<148?3:4];break;
   case WEAVE:{
    float ink0=ramp(8,171,l);
    c=lightSet.shell[ink0<.1f?0:ink0<.29f?1:ink0<.57f?2:ink0<.86f?3:4];
    break;
   }
   case MANTLE:case CERAMIC:{
    float sheen=ramp(9,205,l);
    sheen=.33f*sheen+.67f*fl(5*sheen+.5f)*.2f;
    U light=m==MANTLE?blend(0x392e24,0xe7d1a5,sheen):blend(0x4b4237,0xfff3d5,sheen);
    U dark=m==MANTLE?blend(0x2e1207,0xce6920,sheen):blend(0x421b0c,0xffb357,sheen);
    c=blend(light,dark,amber);if(solar>0)c=blend(c,lead,solar*.55f);
    break;
   }
   case OBSIDIAN:case GRAPHITE:{
    // Black textile, matte plate and a narrow grazing reflection.
    float sheen=ramp(11,139,l);
    sheen=.39f*sheen+.61f*fl(5*sheen+.5f)*.2f;
    U hi=m==GRAPHITE?0x554e48:0x302e2b;
    c=blend(0x08070a,hi,sheen*.83f);
    if(amber>0)c=blend(c,blend(0x0d0708,0x382221,sheen),.81f*amber);
    break;
   }
   case COCKLE:case KEEL:{
    float lum=(c&255)/255.f;
    float spec=ramp(.61f,1,lum);
    U charcoal=blend(0x0f0d10,0x5b524c,lum*.91f);
    U copper=blend(0x18090a,0x692610,lum*.77f);
    c=blend(charcoal,copper,amber);
    if(m==KEEL)c=blend(c,0x060507,.47f);
    c=blend(c,blend(0xd7bf90,0xfc9b1a,amber),spec*.93f);
    c=blend(c,lightSet.haze,ramp(.009f,.001f,depth[k])*.58f);
    break;
   }
   case VISOR:c=0x070609;break;
   case GLINT:c=blend(0xe5a358,0xffb255,amber);break;
   case IRIS:c=0x7ab4ce;break;
   case COAT:c=lightSet.vehicle[l<35?0:l<65?1:l<115?2:l<154?3:4];break;
   case WELL:c=blend(lead,0x080503,l<19?.77f:.35f);break;
   case FANG:c=r<123?lightSet.shell[2]:r<182?lightSet.shell[4]:lightSet.fleck;break;
   case RIND:
   case BAND_A:case BAND_B:{
    c=lightSet.shell[l<22?0:l<38?1:l<56?2:l<100?3:l<151?4:5];
    if(solar>0)c=blend(c,lead,solar*.38f);
    break;
   }
   default:c=l>122?cream:umber;
  }
  page[k]=c|0xff000000;
 }
 duneEdges(cover);
 for(int y=0;y<H-1;y++)for(int x=0;x<W-1;x++){
  int k=y*W+x;
  if(media[k]!=media[k+1])edgeMark(k,k+1,x,y,cover,hash(k+tick%6*31831));
  if(media[k]!=media[k+W])edgeMark(k,k+W,x,y,cover,hash(k+tick%6*31831+51));
 }
 windMarks(cover);
 if(!cover&&!scene.type)spiceBeds();
 if(!cover)loop(k,W*H)if(mist[k]>18){
  int m=mist[k];if(scene.type&&media[k]>=COAT&&media[k]!=SPOOR)m=m*3/5;
  int x=k%W,y=k/W;
  float q=field(.26f*(x-y),.09f*y+24*(tick%6))+.62f*flow[ix(x,y)];
  if(m+.92f*q>73)page[k]=blend(page[k],cream,m+q>138?.76f:.39f);
  if(m+q>101&&hash(k*191u+tick%6)%319u==0)stroke(x,y,pen*8,pen*2,1.2f*pen,rand01(k)<.84f?cream:clay[1],.76f,k);
 }

}

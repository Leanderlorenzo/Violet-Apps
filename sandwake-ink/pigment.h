// Interpolate the material coordinates and direct light at the pixel centre.
// These marks belong to a point on the model, including when the fabric
// deforms or the animal turns. No screen-space pattern or texture lookup.
typedef struct {S p; float u,v,l;} Sample;
static Sample sample3(V p,float u,float t,float l){
 return (Sample){project(p),u,t,l};
}
enum {BASALT,PLATE,HEM,INNER};
static U shroud[16],scaleInk[16],stoneInk[16];
static U clothLow;
static void pigments(void){
 // Cel steps are picked from the old shell, shale and mantle ramps.
 // Their relative values change with the light, including in the folds.
 for(int i=0;i<16;i++){
  int at=i*8;
  scaleInk[i]=tint(rock[at],sand[at],.09f+.31f*ss(8,15,i));
  stoneInk[i]=tint(rock[at],sand[at],.03f+.15f*ss(11,15,i));
  int k=(i*7+11)*clothLux;
  U dyed=tint(rock[k],sand[k],.24f+.38f*(i/15.f));
  // Dust caught in the raised weave takes the colour of the light.
  float sunlit=ss(3,16,i);
  shroud[i]=tint(dyed,highlight,(.17f-.08f*paleDay)*sunlit);
 }
 clothLow=shroud[1];
}
static inline U surface(int style,float u,float w,float light,float z){
 U c;
 if(style==BASALT){
  float slant=u+.11f*w+.08f*sine(w*2.1f+u);
  float vein=fract(slant*.84f);
  float chip=fract(w*1.2f+sine(u*1.9f)*.29f);
  c=stoneInk[(int)clamp(light*.117f,0,15)];
  if((vein<.018f&&chip<.67f)||(chip<.027f&&vein<.29f))c=tint(c,pen,.73f);
 }else if(style==PLATE){
  float s=fract(w+.021f*sine(u*5.f)+.011f*sine(u*8.14f+w*3));
  float crack=fract(u*.88f+.18f*w+.042f*sine(w*8.1f+u));
  float ridge=light+(s<.10f?-3:s<.32f?12:5);
  c=scaleInk[(int)clamp(ridge*.125f,0,15)];
  if(s<.024f||s>.989f)c=pen;
  else if(s<.042f||s>.966f||(crack<.033f&&(s<.19f||s>.71f)))c=tint(pen,c,.28f);
  else if(s<.094f&&light>53)c=tint(c,sandLit,.56f);
  else if((crack<.064f||crack>.97f)&&s>.64f&&crack>.96f)c=tint(c,pen,.43f);
 }else if(style==HEM){
  // Taper the two inked valleys before the hem. The outer fold
  // catches the light from the right. Only the lit plane changes
  // tone as the garment twists.
  float a=u-(4.02f-.73f*w+.28f*w*w);
  float b=u-(7.91f+.91f*w-.62f*w*w);
  float low=minf(absf(a)*1.37f,absf(b));
  float key=light-11*ss(.91f,.0f,low)+5*ss(.05f,.46f,w);
  int band=key<24?1:key<40?3:key<57?5:key<73?7:key<88?9:11;
  c=shroud[band];
  if((a<.08f&&a>-.235f+.31f*w&&w<.88f)||
     (b>-.09f&&b<.16f-.34f*w&&w<.64f)||
     (w>.73f&&absf(b-.36f*(1-w))<.29f*(w-.73f)))c=tint(c,pen,.74f);
  if(u<.107f||u>11.873f)c=tint(c,clothLow,.58f);
  if(w>.944f)c=tint(c,clothLow,.52f);
  if(w>.938f&&w<.951f)c=tint(c,pen,.81f);
  return c;
 }else c=light<24?pen:light<40?scaleInk[2]:scaleInk[4];
 return haze(c,z);
}
static inline Sample invZ(Sample a){
 float f=1.f/a.p.z;
 return (Sample){{a.p.x,a.p.y,f},a.u*f,a.v*f,a.l*f};
}
static inline V values(Sample a){return v(a.u,a.v,a.l);}
static void skinTri(Sample t,Sample u,Sample w,int style){
 if(minf(t.p.z,minf(u.p.z,w.p.z))<.085f)return;
 if(t.p.y>u.p.y){Sample h=t;t=u;u=h;}if(u.p.y>w.p.y){Sample h=u;u=w;w=h;}if(t.p.y>u.p.y){Sample h=t;t=u;u=h;}
 int lo=maxf(0,fl(t.p.y+.5f)),hi=minf(H,fl(w.p.y+.5f));
 if(lo>=hi||maxf(t.p.x,maxf(u.p.x,w.p.x))<0||minf(t.p.x,minf(u.p.x,w.p.x))>W)return;
 t=invZ(t);u=invZ(u);w=invZ(w);
 S a=t.p,b=u.p,c=w.p;
 float abx=b.x-a.x,aby=b.y-a.y,acx=c.x-a.x,acy=c.y-a.y;
 float area=abx*acy-acx*aby;if(absf(area)<.0001f)return;
 float inv=1.f/area;
 float dx=((b.z-a.z)*acy-(c.z-a.z)*aby)*inv,dy=(abx*(c.z-a.z)-acx*(b.z-a.z))*inv;
 V base=values(t),ab=sub(values(u),base),ac=sub(values(w),base);
 V tx=mul(sub(mul(ab,acy),mul(ac,aby)),inv),ty=mul(sub(mul(ac,abx),mul(ab,acx)),inv);
 float l=acx/acy,m=abx/maxf(aby,.00001f),n=(c.x-b.x)/maxf(c.y-b.y,.00001f);
 for(int y=lo;y<hi;y++){
  float yy=y+.5f,s=a.x+l*(yy-a.y),q=yy<b.y?a.x+m*(yy-a.y):b.x+n*(yy-b.y);
  int start=maxf(0,fl(minf(s,q)+.5f)),end=minf(W,fl(maxf(s,q)+.5f));
  float z=a.z+dy*(yy-a.y)+dx*(start+.5f-a.x);
  V point=add(base,add(mul(ty,yy-a.y),mul(tx,start+.5f-a.x)));
  int k=y*W+start;
  for(int x=start;x<end;x++,k++,z+=dx,point=add(point,tx)){
   if(z*dep[k]<=1)continue;
   float d=1.f/z;
   pix[k]=surface(style,point.x*d,point.y*d,point.z*d,d);
   dep[k]=d;kind[k]=style==HEM?SHAWL:paint;
  }
 }
}
static void skin(Sample a,Sample b,Sample c,Sample d,int style){
 if(throwingShade){quad(a.p,b.p,c.p,d.p,pen);return;}
 skinTri(a,b,c,style);skinTri(c,d,a,style);
}

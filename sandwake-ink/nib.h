// Sparse pieces of shale. The same shard stays on the sand from either
// side of the camera, from grazing incidence to overhead.
static void pebbles(void){
 int r=31,u=(int)cam.x,z=(int)cam.z;
 paint=CHIP;
 for(int i=z-r;i<=z+r;i++)for(int j=u-r;j<=u+r;j++){
  int key=i*391+j*69833;
  float a=(j-cam.x)*sa+(i-cam.z)*ca;
  if(a< -3||absf((j-cam.x)*ca-(i-cam.z)*sa)>(a+9)*1.81f+5)continue;
  for(int l=0;l<2;l++){
   U id=hash(key+613*l);
   if(l&&id%5!=0)continue;
   float x=j+randf(id+1),zz=i+randf(id+2);
   V p=land(x,zz);float depth=depthOf(p);
   if(depth<1||depth>30)continue;
   p.y+=swell(x,zz)+.012f;
   S t=project(p);
   if(t.y<-3||t.y>=H+7||t.x<-8||t.x>W+8)continue;
   float f=randf(id+9),r=(.017f+.087f*f*f*f)*F/t.z;
   U ink=tint(pen,sandLit,.23f+.38f*randf(id+5)+.4f*ss(13,30,t.z));
   if(r<1.57f){
    int xx=(int)fl(t.x),yy=(int)fl(t.y);
    if((unsigned)xx>=W||(unsigned)yy>=H)continue;
    int k=xx+yy*W;
    if(absf(dep[k]-t.z)>.31f)continue;
    float solid=sat(1.39f*r);
    pix[k]=tint(pix[k],ink,solid);
    if(r>.65f&&xx<W-1)pix[k+1]=tint(pix[k+1],ink,.62f*solid);
    continue;
   }
   float size=r*t.z/F;
   S prev={0};
   S cap=project(add(p,v(size*.18f,size*.23f,0)));
   U face=tint(sandLit,sandLee,.17f+.27f*randf(id+22));
   for(int n=0;n<=5;n++){
    float ang=TAU*n/5+.53f*randf(id+63);
    float w=size*(.69f+.42f*randf(id+n%5));
    V point=land(x+w*cs(ang),zz+.69f*w*sine(ang));
    point.y+=swell(point.x,point.z)+.011f;
    S end=project(point);
    if(n)tri(cap,prev,end,n==2?sandLee:face);
    prev=end;
   }
  }
 }
}
static inline float separation(int k,int l,float d,B a){
 B b=kind[l];float gap=dep[l]-d;
 if(a!=b){
  if(a==DUST&&b!=SUIT&&b!=SHAWL)return .55f;
  if(b==DUST)return 0;
  if(a<=CAST&&b<=CAST){
   if(b==AIR)return .86f;
   return a>b?(a==CAST?.44f:.68f):0;
  }
  if(b==AIR||gap>.035f||(absf(gap)<=.035f&&a>b))return a==CHIP?.58f:1;
  return 0;
 }
 if(a==DUST)return 0;
 if(a<=CAST)return gap>maxf(1.64f,.082f*d)?.73f:0;
 float cut=a==SUIT||a==SHAWL?.049f+.0034f*d:.142f+.013f*d;
 return gap>cut?(gap>4*cut?.93f:.56f):0;
}
// Use the visible side of a silhouette, so a thin strap stays one stroke
// wide and very distant edges become softer through the air.
static void inkContours(void){
 for(int y=1;y<H-1;y++)for(int x=1;x<W-1;x++){
  int k=y*W+x;
  B type=kind[k];if(type==AIR)continue;
  float z=dep[k];
  // Most pixels are inside a single dune or shell plate. Their
  // four depth comparisons use the same threshold and ink weight.
  if(kind[k-1]==type&&kind[k+1]==type&&kind[k-W]==type&&kind[k+W]==type){
   if(type==DUST)continue;
   float gap=maxf(maxf(dep[k-1],dep[k+1]),maxf(dep[k-W],dep[k+W]))-z;
   float limit=type<=CAST?maxf(1.64f,.082f*z):
               type==SUIT||type==SHAWL?.049f+.0034f*z:.142f+.013f*z;
   if(gap<=limit)continue;
  }
  float a=maxf(separation(k,k-1,z,type),separation(k,k+1,z,type));
  float b=maxf(separation(k,k-W,z,type),separation(k,k+W,z,type));
  float strength=maxf(a,b);
  if(strength<=0)continue;
  if(type==SUIT||type==SHAWL)strength=ss(.1f,1.f,strength)*.96f;
  else if(type==CRAG||type==HIDE)strength*=.92f;
  // The same dust softens the pen and the faces it encloses.
  float veil=.64f*ss(7,121,z)+.32f*ss(9,67,z);
  if(type<=CAST||type==CRAG)veil+=paleDay*.27f*ss(10,56,z);
  strength*=1-minf(.95f,veil);
  // Let the upper and sun-facing cut of the garment pick up the
  // key light. Internal folds and the opposite edge stay in shadow.
  U line=pen;
  if(type==SHAWL||type==SUIT){
   float key=.84f*ca-.54f*sa;
   int side=key>0?1:-1;
   float open=ss(.33f,1.1f,dep[k+side]-z)*absf(key);
   float top=ss(.45f,1.42f,dep[k-W]-z);
   float rim=sat(.85f*open+.49f*top);
   float energy=.96f-.53f*paleDay;
   line=tint(pen,highlight,rim*energy);
  }
  pix[k]=tint(pix[k],line,strength);
 }
}
// Small suspended grains catch the light at different depths. Their
// parallax is especially legible as the camera swings around the worm.
static void motes(void){
 float height=26,range=58;
 for(int i=0;i<2350;i++){
  U s=hash(7121*i+33);
  float dx=fract(randf(s)+(blownX*.39f-cam.x)/range)*range-range*.5f;
  float dz=fract(randf(s+2)+(blownZ*.36f-cam.z)/range)*range-range*.5f;
  float dy=fract(randf(s+4)+(.51f*sine(.62f*time+i)-.31f*time-cam.y)/height)*height-height*.5f;
  if(dy<-.7f||absf(dx)>27||absf(dz)>27)continue;
  S t=project(add(cam,v(dx,dy,dz)));
  if(t.z<2||t.x<2||t.x>=W-2||t.y<2||t.y>=H-2||t.y>hor+6)continue;
  float w=ss(1.5f,6,t.z)*ss(27,21,t.z)*ss(13,10,dy)*ss(29,25,absf(dx))*ss(29,25,absf(dz));
  int k=(int)t.y*W+(int)t.x;
  if(dep[k]<t.z)continue;
  float r=minf(1.86f,(.008f+.011f*randf(s+17))*F/t.z);
  int n=(int)minf(2,r+.53f);
  for(int y=-n;y<=n;y++)for(int x=-n;x<=n;x++){
   int j=k+y*W+x;
   float d=len(x+.5f-fract(t.x),y+.5f-fract(t.y));
   float power=sat(r+.52f-d)*w*(1-.71f*paleDay);
   U tone=tint(pen,sun,ss(.62f,0,d/r)*ss(.45f,1.26f,r));
   pix[j]=tint(pix[j],tone,.81f*power);
  }
 }
}

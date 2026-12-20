// Open sand, bedrock and the path through the six basins.
#define MX 448
#define MZ 1610
#define OX 224
#define OZ 96
#define LAST 6
typedef struct {float x,z,r,h;} Isle;
static Isle reefs[24]={{0,0,8,2.2},{13,68,7,2.4},{-18,166,8,2},{25,295,7,2.5},{-26,512,9,2.3},{21,680,7,2.4},{-9,1020,12,3.1}};
static int isles;
static int routeSeed;
static inline V reef(int i){return v(reefs[i].x,0,reefs[i].z);}
static float elev[MX*MZ];
static B curve[MX*MZ],solid[MX*MZ],occluded[MX*MZ],shade[MX*MZ];
typedef struct {V p;float w,h;U id;} Pillar;
static Pillar pillars[420];
static int npillars;
static void spires(void){
 npillars=0;
 for(int j=1;j<isles;j++){
  int n=j<=LAST?23:10;
  for(int k=0;k<n;k++){
   U id=j*1177+k*63+474;
   float side=k%2?1:-1,r=reefs[j].r;
   float x=reefs[j].x+side*r*(1.01f+.79f*randf(id));
   float z=reefs[j].z+r*(randf(id+1)*.83f+.42f);
   float h=1.2f+3.9f*randf(id+13);
   if(k<3&&j<=LAST){h*=2.13f;z=reefs[j].z+r*.82f+k;}
   else if(j>LAST)h*=.7f;
   float w=.39f*h;
   if(j<LAST){
    float course=(reefs[j+1].x-reefs[j].x)/(reefs[j+1].z-reefs[j].z);
    x+=course*(z-reefs[j].z+4);
   }
   pillars[npillars++]=(Pillar){{x,0,z},w,h,id};
   // Project each buttress along the prevailing light vector. Use an
   // elliptical penumbra at the base so low sun has a soft transition.
   for(int b=-2*h;b<h;b++)for(int a=-2*h;a<h;a++){
    float d=-.81f*a-.59f*b,c=-.59f*a+.81f*b;
    float pen=ss(w+1.1f,.6f*w,absf(c))*ss(-w,0,d)*ss(h*1.99f,h*1.12f,d);
    int p=((int)z+b+OZ)*MX+(int)x+a+OX;
    shade[p]=maxf(shade[p],pen*255.f);
   }
  }
 }
}
static V walkable(V p){
 for(int i=0;i<npillars;i++){
  Pillar q=pillars[i];
  if(absf(q.p.z-p.z)>6||absf(q.p.x-p.x)>6)continue;
  float x=p.x-q.p.x,z=(p.z-q.p.z)*1.32f;
  float d=len(x,z),r=.76f*q.w+.18f;
  if(d<r&&d>.001f){p.x+=x*(r/d-1);p.z+=z*(r/d-1)*.76f;}
 }
 return p;
}
static float boulder(float x,float z){float d=999;for(int i=0;i<isles;i++){
 float dz=z-reefs[i].z;if(absf(dz)>30)continue;
 d=minf(d,len(x-reefs[i].x,dz)-reefs[i].r);
}return d;}
static inline float field(float x,float z){
 x=clamp(x+OX,0,MX-2);z=clamp(z+OZ,0,MZ-2);
 int i=(int)z*MX+(int)x;float u=x-(int)x,w=z-(int)z;
 float*a=elev+i;
 return mix(mix(a[0],a[1],u),mix(a[MX],a[MX+1],u),w);
}
static inline V land(float x,float z){return v(x,field(x,z),z);}
static float ridge(float f){
 // Sharp lip on the lee side, long windward slope.
 float t=fract(f);float h=t<.28f?1-t*3.571429f:(t-.28f)*1.388889f;
 return h*h*(1.64f-.64f*h);
}
static void bake(int world){
 routeSeed=world;
 seed=world+2284;isles=LAST+1;
 for(int j=1;j<=LAST;j++){
  if(j>=2){float q=18+12*r(); reefs[j].x=j==LAST?-10:(j%2?q:-q);}
  for(int k=0;k<4;k++){
   float f=.16f+k*.21f;
   float x=mix(reefs[j-1].x,reefs[j].x,f)+(k%2?1:-1)*(23+r()*39);
   if(j>1&&k==1)x=mix(reefs[j-1].x,reefs[j].x,f)+(j%2?-10:10);
   if(isles<N(reefs))reefs[isles++]=(Isle){x,mix(reefs[j-1].z,reefs[j].z,f),3.5f+r()*2,1.2f+r()};
  }
 }
 memset(shade,0,sizeof shade);spires();
 float s=(world%997)*2.321f;
 for(int j=0;j<MZ;j++)for(int i=0;i<MX;i++){
  float x=i-OX,z=j-OZ,dz=z+s;
  float gust=noise(x*.017f+81,dz*.016f)-.5f;
  float curl=noise(x*.036f,dz*.033f);
  float scale=1+.32f*sine(z*.027f-1)+.35f*ss(25,75,absf(x));
  float fan=ss(166,320,z)*ss(694,390,z);
  float bowl=ss(529,686,z);
  float d=ridge(.039f*x+.019f*z+gust*.8f+fan*(.016f*z-.022f*x)+bowl*.35f*sine(x*.076f+z*.023f)+.125f*curl+.32f+ .135f*sine(z*.18f+x*.05f));
  float e=ridge(.013f*x-.033f*z+gust*.7f+.04f*sine(x*.32f)+.53f);
  float m=noise(x*.025f+3,dz*.013f);
  float h=scale*(mix(d*3.75f,e*4.1f,.18f+.63f*m)+gust*4+1.35f*curl+noise(x*.009f,dz*.007f)*8-4);
  h*=(.68f+.32f*ss(8,48,z))*(1+.42f*fan+.32f*bowl);
  h+=ss(48,112,absf(x))*(15*noise(x*.02f+32,dz*.014f)+7*d);
  float stone=0;
  for(int k=0;k<isles;k++){
   Isle q=reefs[k];if(absf(q.z-z)>q.r*2.8f)continue;
   float w=len(q.x-x,q.z-z)/q.r;
   float rough=.22f*(noise(x*.41f,z*.41f)-.5f);
   h=mix(h,q.h+.15f*curl+.35f*gust+rough*.52f,ss(2.5f,.6f,w));
   stone=maxf(stone,ss(1.18f,.78f,w+rough));
  }
  int k=i+j*MX;elev[k]=h;solid[k]=stone*255;
 }
 // Horizon test for low raking sunlight from the right.
 for(int j=MZ-1;j>=0;j--)for(int i=MX-1;i>=0;i--){
  int k=i+j*MX;float high=0;
  for(int a=1;a<34&&i+a<MX&&j+a<MZ;a++){
   float rise=elev[k+a+(int)(a*.64f+.5f)*MX]-elev[k]-.125f*a;
   high=maxf(high,rise);
  }
  occluded[k]=sat(high*1.84f)*255;
   if(i>=2&&i<MX-2&&j>=2&&j<MZ-2){
    float crown=4*elev[k]-elev[k+2]-elev[k-2]-elev[k+MX*2]-elev[k-MX*2];
    curve[k]=255*sat(.61f*crown);
   }
 }

 // Resolve the fractional sun direction on the elevation grid before
 // evaluating the cel boundary, especially across shallow slip faces.
 for(int j=0;j<MZ;j++){
  B *r=occluded+j*MX;
  int a=r[0];for(int i=1;i<MX-1;i++){int b=r[i];r[i]=(a+b*2+r[i+1]+2)/4;a=b;}
 }
 for(int i=0;i<MX;i++){
  int a=occluded[i];for(int j=1;j<MZ-1;j++){
   B *r=occluded+i+j*MX;int b=r[0];r[0]=(a+b*2+r[MX]+2)/4;a=b;
  }
 }
}

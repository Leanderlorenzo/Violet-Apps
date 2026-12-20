// Sand bunches over the back of the animal. The thumper and the
// pressure wave after a breach travel on this same metre grid.
static float broadSwell(float x,float z){
 float h=0;if(mode==DEAD)return 0;
 if(life>0&&absf(z-lure.z)<10){
  float d=len(x-lure.x,z-lure.z);
  h+=.11f*maxf(0,1-d*.11f)*sine(d*4+life*22);
 }
 if(beast.alpha>0&&absf(z-beast.p.z)<22){
  float dx=x-beast.p.x,dz=z-beast.p.z;
  float a=dx*beast.dir.x+dz*beast.dir.z;
  float b=dx*beast.dir.z-dz*beast.dir.x;
  float d=len(a<0?a*.27f:a,b);
  float submergence=beast.state==BREACH?ss(.33f,0,beast.age):1;
  h+=beast.alpha*submergence*(1.6f*ss(5,0,d)+.2f*sine(d*2-time*8)*ss(8,2,d))*ss(-20,-5,a);
 }
 if(beast.state==BREACH&&beast.age<1.48f){
  float d=len(x-impact.x,z-impact.z);
  float trail=hitRadius+21*(beast.age-.074f)-d;
  float front=ss(-1.35f,0,trail)*ss(5,0,trail)*ss(hitRadius+12,hitRadius,d);
  h+=front*(.39f+.24f*cs(2.5f*trail));
  // The high crown stays inside the mouth. Wider oscillations travel
  // through the surrounding sand, dissipating at the edge of the wake.
  float amplitude=.76f*ss(6.71f,3.5f,d)+.195f*ss(14,5,d);
  h+=ss(1.45f,.2f,beast.age)*amplitude*(sine(d*2.31f-beast.age*13)+1);
 }
 return h;
}
// Once the worm commits, the cover above it starts to fail. The
// pressure eases through the opening instant of the breach, so sand
// already moving underfoot rolls straight into the outgoing wave.
static int breakingSand(void){
 return locationKnown()||(beast.state==BREACH&&beast.age<.178f&&mode!=DEAD);
}
static float ruptureTime(void){
 return beast.state==BREACH?beast.age:beast.age-lockSpan;
}
static float pressureAt(float x,float z){
 float dx=x-impact.x,dz=z-impact.z;
 float r2=dx*dx+dz*dz;
 if(r2>SQ(hitRadius+1.64f))return 0;
 float r=root(r2),t=ruptureTime(),age=t+warningSpan;
 float press=ss(0,.145f,age)*ss(.178f,.015f,t);
 float surge=ss(-maxf(warningSpan,.001f),0,t);
 // The sand shears in banks of different lengths. Fixed ground
 // coordinates keep the breaks in the same place as the lens turns.
 float bank=noise(x*.84f,z*.84f),strata=noise(x*1.92f,z*1.92f);
 float offset=(bank-.5f)*.8f+(strata-.5f)*.29f;
 float edge=r-hitRadius+offset;
 float push=.5f+.5f*cs(14*age+5*bank+3*strata-1.74f*r);
 float split=ss(.17f,.79f,bank+.23f*(strata-.5f));
 float lip=ss(-1.32f,-.24f,edge)*ss(.68f,-.16f,edge);
 float trough=ss(-2.09f,-1.16f,edge)*ss(-.44f,-1.16f,edge);
 float fold=(.40f+.65f*split)*(.60f+.18f*surge+.27f*push);
 float h=fold*(.81f*lip-.51f*trough);
 // A second, broader uplift pushes through the slumping centre.
 float cap=ss(hitRadius-.42f,0,r+offset);
 h+=cap*(.19f+.41f*surge+.53f*ss(-.43f,.02f,t)+.33f*push+.39f*(strata-.5f));
 // Rock at a shelter boundary stays put even if the predicted
 // impact lands directly on the sand beside it.
 int k=((int)fl(z)+OZ)*MX+(int)fl(x)+OX;
 float u=fract(x),w=fract(z);
 float bedrock=mix(mix(solid[k],solid[k+1],u),mix(solid[k+MX],solid[k+MX+1],u),w);
 return press*h*ss(140,18,bedrock);
}
static float swell(float x,float z){
 return broadSwell(x,z)+(breakingSand()?pressureAt(x,z):0);
}
static V strikeBed(float x,float z){
 V p=land(x,z);p.y+=swell(x,z);return p;
}
static V onSand(V p){
 float height=p.y-field(p.x,p.z),h=maxf(.01f,height);
 for(int n=0;n<3;n++)h=mix(h,maxf(.02f,p.y-field(p.x-lipX*h,p.z-lipZ*h)),.66f);
 V a=land(p.x-lipX*h,p.z-lipZ*h);a.y+=swell(a.x,a.z);return a;
}
typedef struct {S p;float edge,stone;} Bed;
// Material and distance are independent. Bake the original sand and
// basalt values into depth bands once per frame. The actual face still
// decides which band is visible, including across a breaking dune.
static U sandTone[256][12],rockTone[256][8];
static U deepRamp[256],crestRamp[256];
static inline __attribute__((always_inline)) void duneFace(Bed a,Bed b,Bed c,int sheared){
 if(minf(a.p.z,minf(b.p.z,c.p.z))<.16f)return;
 if(a.p.y>b.p.y){Bed q=a;a=b;b=q;}if(b.p.y>c.p.y){Bed q=b;b=c;c=q;}if(a.p.y>b.p.y){Bed q=a;a=b;b=q;}
 int lo=maxf(0,fl(a.p.y+.5f)),hi=minf(H,fl(c.p.y+.5f));
 if(lo>=hi||maxf(a.p.x,maxf(b.p.x,c.p.x))<0||minf(a.p.x,minf(b.p.x,c.p.x))>=W)return;
 float ax=a.p.x,ay=a.p.y;
 float bx=b.p.x-ax,by=b.p.y-ay,cx=c.p.x-ax,cy=c.p.y-ay;
 float det=bx*cy-cx*by;
 if(absf(det)<.0001f)return;
 float iz=1.f/a.p.z,jz=1.f/b.p.z,kz=1.f/c.p.z;
 V p=v(iz,iz*a.edge,iz*a.stone);
 V ab=sub(v(jz,jz*b.edge,jz*b.stone),p),ac=sub(v(kz,kz*c.edge,kz*c.stone),p);
 V dx=mul(sub(mul(ab,cy),mul(ac,by)),1/det);
 V dy=mul(sub(mul(ac,bx),mul(ab,cx)),1/det);
 float m=cx/cy,n=bx/maxf(.000001f,by),l=(cx-bx)/maxf(.000001f,cy-by);
 for(int j=lo;j<hi;j++){
  float y=j+.5f-ay;
  float x1=ax+m*y,x2=y<by?ax+n*y:b.p.x+l*(y-by);
  int start=maxf(0,fl(minf(x1,x2)+.5f)),end=minf(W,fl(maxf(x1,x2)+.5f));
  V t=add(p,add(mul(dx,start+.5f-ax),mul(dy,y)));
  for(int i=j*W+start;i<j*W+end;i++,t=add(t,dx)){
   if(dep[i]*t.x<=1)continue;
   float z=1/t.x;int k=(int)minf(255,z*1.53f);
   B id=t.z>0?FLOOR:t.y>0?DUNE:LEE;
   float level=t.y*z;
   if(id!=FLOOR)pix[i]=sandTone[k][(int)clamp(level*4.18f+5.02f,0,11)];
   else{
    // The stone shelves fracture along slanting beds. Evaluate the
    // mineral bands at the visible point in the ledge as the lens turns.
    float l=2.06f+level*1.72f;
    if(z<24){
     float offs=(i-j*W+.5f-mid)*z/F;
     float x=cam.x+ca*offs+sa*z,w=cam.z-sa*offs+ca*z;
     float u=x+.36f*w;
     float bed=noise(u*1.66f,w*3.16f);
     float chip=noise(x*6.1f+w*1.68f,w*12.4f+1.17f*bed);
     float ridge=absf(bed+.28f*(chip-.5f)-.48f);
     float split=ridge<.045f&&chip<.54f?-1.42f:ridge<.098f&&chip>.57f?1.65f:0;
     l+=(3.15f*(bed-.55f)+2.17f*(chip-.5f)+split)*ss(24,12,z);
    }
    pix[i]=rockTone[k][(int)clamp(l,0,7)];
   }
   if(sheared&&id!=FLOOR){
    if(t.y< -1.45f*t.x)pix[i]=deepRamp[k];
    if(t.y>1.39f*t.x)pix[i]=crestRamp[k];
   }
   kind[i]=id;dep[i]=z;
  }
 }
}
static void slopeTri(Bed a,Bed b,Bed c){duneFace(a,b,c,0);}
static void slipFace(Bed a,Bed b,Bed c){duneFace(a,b,c,1);}
static inline float duneLight(int k,float x,float z,float h){
 float slope=-.8f*(elev[k+1]-elev[k-1])-.6f*(elev[k+MX]-elev[k-MX]);
 if(h>.003f)slope+=1.7f*(h-broadSwell(x+.74f,z+.54f));
 float shadow=occluded[k]*(1.f/255);
 float exposed=ss(-.24f,.06f,slope);
 float face=ss(-.046f,.073f,slope-.113f*shadow);
 float light=36+22*slope+10*exposed+35*face+15*ss(.05f,.68f,slope);
 light+=clamp(2.43f*elev[k],-9,11)-shadow*(12+23*face)*(1-.41f*day);
 light+=ss(.11f,.6f,curve[k]/255.f)*(1-shadow*.84f)*(19+8*(1-face));
 light-=shade[k]*(.152f-day*.047f);
 float edge=(mix(light,73,.091f*day)-57.f)/48;
 return edge;
}
// Split the existing dune triangles under a breach. The outer row
// interpolates the original vertices. The displaced interior is shaded
// by the dune shader, using its actual slopes and the local sun horizon.
enum { HALF_BANK=8, SUBDIV=3, SIDE=2*HALF_BANK*SUBDIV+1 };
static float bankY[SIDE][SIDE];
static int bankX,bankZ;
// Resolve boot, thumper and dust contact from the very triangles
// submitted for this frame. Only call after the terrain has been drawn.
static float contactHeight(float x,float z){
 if(breakingSand()){
  float u=(x-bankX)*SUBDIV,w=(z-bankZ)*SUBDIV;
  if(u>=0&&w>=0&&u<SIDE-1&&w<SIDE-1){
   int i=(int)u,j=(int)w;u-=i;w-=j;
   return bankY[j][i]*(1-maxf(u,w))+bankY[j+1][i+1]*minf(u,w)+
          bankY[j+(w>=u)][i+(u>w)]*absf(u-w);
  }
 }
 return field(x,z)+swell(x,z);
}
static void fracture(int cx,int cz){
 bankX=cx;bankZ=cz;
 enum { GRID=HALF_BANK*2+1 };
 static float displacement[SIDE][SIDE];
 V base[GRID*GRID];
 for(int j=0;j<GRID;j++)for(int i=0;i<GRID;i++){
  int x=cx+i,z=cz+j,k=(z+OZ)*MX+x+OX;
  float h=broadSwell(x,z);
  base[j*GRID+i]=v(elev[k]+h,duneLight(k,x,z,h),solid[k]-134.f);
 }
 const float step=1.f/SUBDIV;
 for(int j=0;j<SIDE;j++)for(int i=0;i<SIDE;i++)
  displacement[j][i]=pressureAt(cx+i*step,cz+j*step);
 Bed rows[2][SIDE];
 for(int j=0;j<SIDE;j++){
  Bed *row=rows[j&1],*last=rows[1-(j&1)];
  int iz=cz+j/SUBDIV;
  float w=(j%SUBDIV)*step;
  for(int i=0;i<SIDE;i++){
   int ix=cx+i/SUBDIV,k=(j/SUBDIV)*GRID+i/SUBDIV;
   float u=(i%SUBDIV)*step;
   V anchor=base[k];
   if(u!=0||w!=0){
    anchor=mul(anchor,1-maxf(u,w));
    if(u!=w)anchor=add(anchor,mul(base[k+(u>w?1:GRID)],absf(u-w)));
    if(u*w!=0)anchor=add(anchor,mul(base[k+GRID+1],minf(u,w)));
   }
   float y=anchor.x,edge=clamp(anchor.y,-1.35f,1.32f),stone=anchor.z;
   float h=displacement[j][i];
   if(i&&j&&i<SIDE-1&&j<SIDE-1){
    float dx=displacement[j][i-1]-displacement[j][i+1];
    float dz=displacement[j-1][i]-displacement[j+1][i];
    float shade=0;
    for(int l=1;l<=6&&i+l<SIDE&&j+l<SIDE;l++)
     shade=maxf(shade,displacement[j+(2*l+1)/3][i+l]-h-.12f*l*step);
    // Ambient occlusion in the slumping trough, and glancing
    // sunlight grazing the exposed bevel above it.
    float cavity=displacement[j][i-1]+displacement[j][i+1]+
                 displacement[j-1][i]+displacement[j+1][i]-4*h;
    edge+=SUBDIV*(.76f*dx+.52f*dz)-1.37f*shade-2.54f*cavity;
   }
   bankY[j][i]=y+h;
   row[i]=(Bed){project(v(ix+u,bankY[j][i],iz+w)),edge,stone};
   if(j&&i){
    slipFace(last[i-1],last[i],row[i]);
    slipFace(row[i],row[i-1],last[i-1]);
   }
  }
 }
}
static void ground(void){
 for(int i=0;i<256;i++){
  float z=i*(1.f/1.53f);
  float veil=(.62f*ss(3,178,z)+.23f*ss(2,55,z))*airDepth;
  veil+=paleDay*(.26f*ss(4,33,z)+.10f*ss(5,20,z));
  veil+=.119f*ss(26,92,z)+.078f*ss(55,110,z);
  // Keep a trace of the slip-face colour even far into white haze.
  veil=minf(.91f,veil);
  for(int j=0;j<12;j++){
   U colour=tint(sand[j*11],sand[j>0?j*11-11:0],.4f*amberLight*ss(11,4,j));
   sandTone[i][j]=tint(colour,fog,veil);
  }
  for(int j=0;j<8;j++)rockTone[i][j]=tint(rock[j*13],fog,veil);
  deepRamp[i]=tint(tint(sand[0],rock[0],.52f),fog,veil);
  crestRamp[i]=tint(dustHue,fog,veil);
 }
 // Keep the 1 m grid around the player and the strike. Distant rows
 // use progressively wider triangles. All samples stay aligned to world
 // coordinates, and the transition rows share their edge vertices.
 int x0=maxf(4,((int)(cam.x+OX)-164)&~3),x1=minf(MX-4,((int)(cam.x+OX)+168)&~3);
 int z0=maxf(4,((int)(cam.z+OZ)-164)&~3),z1=minf(MZ-2,((int)(cam.z+OZ)+168)&~3);
 if(absf(sa)<.001f)z0=maxf(z0,((int)(cam.z+OZ)-1)&~3);
 Bed rows[2][MX];
 float view=maxf(mid,W-mid)/F;
 int last=0,id=0;
 int cut=breakingSand();
 int cx=(int)fl(impact.x+.5f)-HALF_BANK,cz=(int)fl(impact.z+.5f)-HALF_BANK;
 if(cut)fracture(cx,cz);
 for(int j=z0;j<=z1;){
  Bed *row=rows[id],*prev=rows[id^1];
  int zi=j-OZ;
  float dz=zi-cam.z;
  int step=absf(dz)<37?1:absf(dz)<83?2:4;
  // A lock behind the camera can put its nearest edge far downrange.
  if((cut||beast.state==BREACH)&&absf(zi-impact.z)<12)step=1;
  float pad=6.f*step;
  for(int x=x0;x<=x1;x+=step){
   int xi=x-OX;float dx=xi-cam.x;
   float depth=dx*sa+dz*ca,lateral=dx*ca-dz*sa;
   if(depth<.16f||depth>162||absf(lateral)>depth*view+pad){
    row[x].p.z=-1;continue;
   }
   int k=j*MX+x;float y=elev[k],h=0;
   if(step==1&&(life>0||beast.alpha>0))h=broadSwell(xi,zi);
   float mag=F/depth;
   S q={mid+lateral*mag,hor+(cam.y-y-h)*mag,depth};
   float edge=duneLight(k,xi,zi,h);
   row[x]=(Bed){q,edge,solid[k]-134.f};
  }
  if(last){
   int span=step>last?step:last;
   for(int x=x0;x<x1;x+=span){
    if(row[x].p.z<0||prev[x].p.z<0||row[x+span].p.z<0||prev[x+span].p.z<0)continue;
    if(cut&&zi>cz&&zi<=cz+2*HALF_BANK&&x>=cx+OX&&x<cx+OX+2*HALF_BANK)continue;
    if(step==last){
     slopeTri(prev[x],prev[x+step],row[x+step]);
     slopeTri(row[x+step],row[x],prev[x]);
    }else{
     for(int f=x;f<x+span;f+=last)slopeTri(prev[f],prev[f+last],row[x+span]);
     for(int f=x;f<x+span;f+=step)slopeTri(row[f+step],row[f],prev[x]);
    }
   }
  }
  last=step;id^=1;
  // Step down at aligned boundaries on the approach to the player.
  j+=step-(j&(step-1));
 }
}

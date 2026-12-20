// Articulated suit, with ribs, pressurised joints, filter and mantle.
enum {INK,WRAP,LEATHER,LINEN,BRONZE,SEAL,PLATELET,HOSE,FABRICS};
static U cloth[FABRICS][8];
static void fabrics(void){
 // Retain the separate suit materials. They share the same desert
 // bounce and grazing light as the cape, without losing the dark seals.
 const int offset[FABRICS]={0,11,5,17,27,-5,6,3};
 const float warmth[FABRICS]={.07f,.26f,.12f,.43f,.33f,.025f,.1f,.07f};
 for(int i=0;i<FABRICS;i++)for(int j=0;j<8;j++){
  // Use the same middle tones as the mantle for the hood and wrap.
  // Open up the leather and raised panels in the shade of the cowl.
  float edge=i==WRAP||i==LINEN?.22f:i==LEATHER||i==PLATELET?.156f:.042f;
  int key=clamp((j*13+offset[i])*(clothLux+edge*(.39f+.61f*paleDay)),0,127);
  U c=tint(rock[key],sand[key],warmth[i]);
  if(i==WRAP||i==LINEN)c=tint(c,shroud[(i==WRAP?2:3)+j],.32f);
  float direct=ss(3.16f,7,j)*(i==BRONZE?.45f:i==LINEN?.29f:i==SEAL?.033f:i==INK?.095f:.20f);
  cloth[i][j]=tint(c,highlight,direct);
 }
}
static V origin,A,BZ,axisY;
static V local(float x,float y,float z){return add(origin,add(mul(A,x),add(mul(axisY,y),mul(BZ,z))));}
static void tube(V p,V q,float rw,float ew,int group){
 S start=project(p),end=project(q);
 if(maxf(rw,ew)*F<minf(start.z,end.z)*.48f){
  if(!throwingShade)streak(start,end,cloth[group][3],1);
  return;
 }
 V dir=unit(sub(q,p)),x=unit(cross(dir,absf(dir.z)>.88f?up:v(0,0,1))),z=cross(x,dir);
 S a,b;
 for(int j=0;j<=8;j++){
  float f=TAU*j/8;
  V n=add(mul(x,cs(f)),mul(z,sine(f)));
  S u=project(add(p,mul(n,rw))),w=project(add(q,mul(n,ew)));
  if(j){
   float l=n.x*.82f+n.y*.47f+n.z*.37f;
   U c=cloth[group][(int)clamp(2.66f+l*3.88f+1.36f*ss(-.64f,-.04f,n.z),0,7)];
   quad(a,b,w,u,c);tri(a,u,start,c);tri(b,w,end,c);
  }
  a=u;b=w;
 }
}
typedef struct {float y,x,z,offset,rake; int mat;} Ring;
static void loft(const Ring*rows,int count){
 S lower[17];
 for(int i=0;i<count;i++){
  Ring k=rows[i];S prev={0},under={0};
  for(int j=0;j<=16;j++){
   float a=TAU*j/16,dx=cs(a),dz=sine(a),fold=j%2?.976f:1.025f;
   V n=add(mul(A,dx),mul(BZ,dz));
   S p=project(local(k.x*dx*fold,k.y+dx*k.rake,k.z*dz*fold+k.offset));
   if(i&&j){
    float l=3.12f+n.x*3.7f+n.z*2.1f+n.y*2.9f+clamp((rows[i-1].x-k.x)*15,-1,1.5f);
    int key=clamp(l+((j+i/2)%3?-.27f:.81f),0,7);
    quad(under,lower[j],p,prev,cloth[k.mat][key]);
    if(i==count-1)tri(prev,p,project(local(0,k.y,k.offset)),cloth[k.mat][key]);
   }
   if(i)under=lower[j];
   lower[j]=prev=p;
  }
 }
}
// Two-segment inverse kinematics. The pole keeps the joint in its
// anatomical plane even when a glove is pinned to the thumper.
static V joint(V a,V b,V pole,float half){
 V d=sub(b,a),u=unit(d);
 V normal=unit(sub(pole,mul(u,dot(u,pole))));
 return add(lerp(a,b,.5f),mul(normal,root(half*half-dot(d,d)*.25f)));
}
static void cord(V a,V midpt,V b,float rad,int material){
 V prev=a;
 for(int i=1;i<=7;i++){
  float f=i/7.f;
  V p=lerp(lerp(a,midpt,f),lerp(midpt,b,f),f);
  tube(prev,p,rad,rad,material);prev=p;
 }
}
// Flexible moulded panels sit on the moving limb. The raised ridge
// follows the bone, with a thin lip turned under at either joint.
static void panel(V start,V end,V toward,float radius,float lower,int material){
 V bone=unit(sub(end,start)),side=unit(cross(toward,bone)),face=unit(cross(bone,side));
 S prev[7];
 for(int i=0;i<=4;i++){
  float t=i==0?0:i==1?.13f:i==2?.43f:i==3?.89f:1;
  float r=mix(radius,lower,t);
  float rise=i==0||i==4?.84f:i==2?1.07f:1;
  V p=lerp(start,end,t);
  S left={0},under={0};
  for(int j=0;j<7;j++){
   float f=(j-3)/3.f,angle=f*(i==0||i==4?.87f:1.18f);
   V n=add(mul(face,cs(angle)),mul(side,sine(angle)));
   V q=add(add(p,mul(n,r*rise)),mul(bone,.024f*absf(f)*(i<2?1:-1)));
   S edge=project(q);
   if(i&&j){
    int light=clamp(3.71f+dot(n,v(2.8f,2.6f,2.f))+(i==1?2.2f:i==4?-2.f:j==3?.73f:-.16f),0,7);
    quad(under,prev[j],edge,left,cloth[i==4?SEAL:material][light]);
   }
   if(i)under=prev[j];
   left=prev[j]=edge;
  }
 }
}
static void device(V p,float hit){
 V head=add(p,v(0,.50f,0));
 tube(p,head,.073f,.056f,INK);
 tube(head,add(head,v(0,.052f,0)),.106f,.106f,BRONZE);
 V h=add(p,v(0,.315f-.21f*hit,0));
 tube(h,add(h,v(0,.102f,0)),.136f,.114f,INK);
 tube(h,add(h,v(0,.032f,0)),.138f,.138f,BRONZE);
 tube(p,add(p,v(0,.065f,0)),.128f,.081f,LEATHER);
}
// Attach the yoke to the moving collar. The middle and lower folds
// trail behind it, independent of the swing of either arm.
static void mantle(float intro,float down){
 V anchor=local(0,.542f,-.164f);
 V shoulder=unit(v(A.x,0,A.z));
 float yaw=-2.57f*intro-.13f*clothYaw;
 V front=add(mul(hero.fwd,cs(yaw)),mul(right(hero.fwd),sine(yaw)));
 Sample prev[COLS],cur[COLS];
 V fold[COLS];
 V last[COLS],row[COLS];
 float bend=plantingPose();
 float fall=ss(0,.84f,down);
 float tuck=.31f*bend+.43f*fall;
 float lag=.024f*runCycle*cs(hero.stride*2-.47f);
 float drop=ss(.88f,1.21f,anchor.y-hero.p.y-footLift);
 for(int i=0;i<ROWS;i++){
  float t=i/(float)(ROWS-1);
  V across=unit(lerp(shoulder,right(front),ss(0,.47f,t)));
  V frontRow=right(mul(across,-1));
  for(int j=0;j<COLS;j++){
   V q=clothP[i][j];
   q.z-=ss(0,.53f,t)*(.103f*runCycle+.078f*hero.ride+tuck);
   q.y-=t*lag;
   V p=add(anchor,add(mul(across,q.x),mul(frontRow,q.z)));
   p.y+=q.y*(1-.28f*(1-drop));
   if(i>6||bend||down){
    float floor=field(p.x,p.z)+footLift+.04f;
    float slack=maxf(0,floor-p.y);
    p=sub(p,mul(frontRow,.72f*slack));p.y+=slack;
   }
   // Join the top of the cloth to the shoulder wrap, including the
   // outer corners. The top fold covers the seam above the reservoir.
   float s=(j-6)/6.f;
   V collar=local(.26f*s,.507f+.038f*s-.035f*s*s,-.204f+.144f*s*s);
   row[j]=lerp(collar,p,ss(-.045f,.235f,t));
   if(i==2)fold[j]=row[j];
  }
  for(int j=0;j<COLS;j++){
   V edge=sub(row[j==COLS-1?j:j+1],row[j?j-1:0]);
   V n=i?unit(cross(edge,sub(row[j],last[j]))):up;
   float l=dot(n,v(.73f,.59f,.35f));
   float key=53+31*l-14*ss(.26f,.01f,t)+6*t;
   // Light and shade meet at the physical ridges of the cloth.
   if(j==4||j==8)key-=11;
   if(j==2||j==6||j==10)key+=7;
   cur[j]=sample3(row[j],j,t,key);
   if(i&&j)skin(prev[j-1],prev[j],cur[j],cur[j-1],HEM);
  }
  for(int j=0;j<COLS;j++){prev[j]=cur[j];last[j]=row[j];}
 }
 // A short fold of the neck wrap rolls over the yoke. Both edges
 // are stitched to moving geometry, so the fold stays on the shoulder.
 S rim[COLS];
 for(int k=0;k<4;k++){
  float u=k/3.f;
  V left={0};S under={0};
  for(int j=0;j<COLS;j++){
   float s=(j-6)/6.f;
   V root=local(.247f*s,.514f+.029f*s,-.214f+.138f*s*s);
   V p=lerp(root,fold[j],u*(.78f+.29f*s));
   p=sub(p,mul(front,.018f+.051f*sine(u*PI)));
   p.y+=.018f*cs(4*s)*u;
   if(k&&j){
    U c=cloth[WRAP][k==3?1:k==2?3:5];
    quad(under,rim[j],project(p),project(left),c);
   }
   if(k)under=rim[j];
   rim[j]=project(p);left=p;
  }
 }
}
static V gloves[2];
// Resolve the two boot contacts against the same shoulder triangles used
// for the visible plates. The lower knee straightens as the upper flexes.
static V shoulder[15][57];
static float probePlate(V p,V a,V b,V c,float high){
 V ab=sub(b,a),ac=sub(c,a),ap=sub(p,a);
 float d=ab.x*ac.z-ac.x*ab.z;
 if(absf(d)<.00001f)return high;
 float u=(ap.x*ac.z-ap.z*ac.x)/d,w=(ap.z*ab.x-ap.x*ab.z)/d;
 if(u<0||w<0||u+w>1.0001f)return high;
 return maxf(high,a.y+u*ab.y+w*ac.y);
}
static float underBoot(V p){
 float h=p.y-1.1f;
 for(int i=1;i<N(shoulder);i++)for(int j=1;j<57;j++){
  V a=shoulder[i-1][j-1],b=shoulder[i-1][j],c=shoulder[i][j],d=shoulder[i][j-1];
  if(maxf(maxf(a.y,b.y),maxf(c.y,d.y))<h)continue;
  h=probePlate(p,a,b,c,h);h=probePlate(p,c,d,a,h);
 }
 return h;
}
static void wanderer(void){
 if(mode==DEAD&&deadTime>.58f)return;
 fabrics();
 float intro=mode==TITLE?1:ss(1.04f,0,time-bootTime);
 float airborne=thrown&&release>0?sine(PI*release):0;
 float ride=hero.ride,m=runCycle,run=hero.pace,ph=hero.stride;
 float lower=plantingPose(),down=fallen(),bend=lower+.98f*down;
 float yaw=-2.57f*intro+handSide*.65f*lower-.155f*bodyTurn;
 V forward=add(mul(hero.fwd,cs(yaw)),mul(right(hero.fwd),sine(yaw))),side=right(forward);
 if(down>0){
  forward=unit(lerp(forward,v(.951f*fallTurn,0,.307f),down));
  side=right(forward);
 }
 V base=add(hero.p,v(0,footLift,0));
 float grip=beast.state==RIDE?ss(.94f,1,ride):0;
 float support[2]={base.y,base.y};
 if(grip>0){
  for(int i=0;i<2;i++){
   V toe=add(base,mul(add(mul(side,.29f),mul(forward,.243f)),i?1:-1));
   float a=underBoot(toe),b=underBoot(add(toe,mul(forward,.135f)));
   support[i]=mix(a,b,.34f)-.016f;
  }
  float lower=minf(support[0],support[1]);
  base.y=mix(base.y,lower+.22f*absf(support[0]-support[1]),grip);
 }
 float bob=m*(.029f+.019f*run-.014f*load)*cs(ph*2-.61f)+.053f*ride*sine(6.2f*time);
 float h=.950f-.009f*intro+bob-.119f*m-.038f*load-.169f*ride-.113f*absf(buck)*ride-.466f*lower-.675f*down+.075f*down*sine(PI*riseProgress)-.117f*stagger;
 V hip=add(base,v(0,h,0));
 hip=add(hip,mul(side,-.028f*m*cs(ph+.31f)+.059f*hero.roll));
 hip=add(hip,mul(forward,-.142f*lower-.224f*down-.021f*intro));
 for(int i=0;i<2;i++){
  int s=i?1:-1;float f=swingPhase(s),k=stance();
  float flight=sat((f-k)/(1-k));
  float swing=ease(flight),high=sine(PI*flight);
  float z=stepLength()*(f<k?1-2*f/k:2*swing-1);
  // Toe-off trails the hip. The heel folds under, then the shin
  // swings past the knee just before the next contact.
  // Ease through the passing position. Keep the recovery arc
  // short and let the sole roll from the outside heel onto the toe.
  z-=(.035f+.094f*run)*sine(TAU*flight)*high;
  float lift=high*(.124f+.192f*run-.057f*load)*(.91f+.39f*cs(swing*PI));
  float push=m*(1-bend)*(1-ride)*ss(.58f*k,k,f)*ss(k+.36f*(1-k),k,f);
  V socket=add(hip,mul(side,s*.101f));
  V foot=add(base,mul(side,s*(.13f+.035f*intro+.16f*ride+.097f*bend)));
  float kneel=lower*(s==handSide?-.33f:.29f)-down*.43f;
  foot=add(foot,mul(forward,mix(s*(.103f+.029f*intro),z,m)+kneel+s*ride*.14f));
  foot=lerp(foot,feet[i].anchor,feet[i].weight*m*(1-bend));
  float slope=clamp(field(foot.x,foot.z)-hero.p.y,-.2f,.2f);
  if(breakingSand()&&!release&&!safe&&!knocked)
   slope=clamp(contactHeight(foot.x,foot.z)-base.y,-.24f,.39f);
  foot.y=mix(base.y+m*lift+.064f*push+slope*(1-ride),support[i],grip)+.084f;
  V knee=joint(socket,foot,add(forward,mul(side,s*(.15f+.25f*bend))),.442f);
  tube(socket,knee,.112f,.075f,INK);
  tube(lerp(socket,knee,.21f),lerp(socket,knee,.68f),.116f,.09f,INK);
  V gusset=mul(side,s*.097f);
  tube(add(lerp(socket,knee,.20f),gusset),add(lerp(socket,knee,.52f),gusset),.047f,.041f,LEATHER);
  tube(lerp(socket,knee,.67f),lerp(socket,knee,.75f),.095f,.092f,LEATHER);
  V facing=add(forward,mul(side,s*.345f));
  panel(lerp(socket,knee,.158f),lerp(socket,knee,.73f),facing,.129f,.104f,PLATELET);
  V shin=lerp(knee,foot,.77f);
  tube(lerp(knee,socket,.14f),lerp(knee,foot,.17f),.09f,.087f,INK);
  tube(knee,shin,.086f,.066f,INK);
  V cap=add(knee,mul(forward,.046f));
  panel(add(lerp(knee,socket,.208f),mul(forward,.006f)),lerp(knee,foot,.215f),facing,.116f,.106f,PLATELET);
  tube(add(cap,mul(side,.079f*s)),add(cap,mul(side,.099f*s)),.034f,.029f,HOSE);
  for(int j=0;j<5;j++){
   float t=.23f+j*.105f;
   tube(lerp(knee,foot,t),lerp(knee,foot,t+.054f),.103f-.023f*t,.10f-.023f*t,j==4?LEATHER:PLATELET);
  }
  tube(shin,foot,.078f,.075f,LEATHER);
  cord(add(lerp(socket,knee,.58f),mul(side,.11f*s)),add(knee,mul(side,.152f*s)),add(shin,mul(side,.078f*s)),.012f,HOSE);
  // The ribs sit proud of the shin shell, as do the seals at the knee.
  // Each band wraps the cylinder rather than tracking the camera.
  for(int r=0;r<4;r++){
   float where=.202f+r*.118f;
   V a=lerp(knee,foot,where);
   float radius=.093f-.015f*where;
   V left=add(a,mul(side,-radius)),rightLeg=add(a,mul(side,radius));
   V front=add(a,mul(forward,radius*1.92f));
   front.y-=.026f;
   cord(left,front,rightLeg,.0105f,r==0||r==3?LEATHER:SEAL);
  }
  tube(lerp(socket,knee,.535f),lerp(socket,knee,.574f),.1265f,.123f,SEAL);
  tube(lerp(socket,knee,.55f),lerp(socket,knee,.57f),.1275f,.125f,LEATHER);

  V heel=sub(foot,mul(forward,.051f));
  V outside=mul(side,s*.084f);
  for(int r=0;r<4;r++){
   float t=.209f+r*.117f;
   V a=add(lerp(knee,foot,t),outside);
   streak(project(a),project(add(add(a,mul(forward,.048f)),v(0,.012f,0))),cloth[LEATHER][s>0?4:3],1);
  }
  V toe=add(foot,mul(forward,.164f-.022f*push));
  toe.y-=.023f+.064f*push;heel.y+=.016f*push;
  if(m>.01f&&bend<.01f&&ride<.01f){
   float roll=m*high*cs(PI*flight);
   float tilt=clamp(field(toe.x,toe.z)-field(heel.x,heel.z),-.076f,.076f)*(1-high);
   toe.y+=.76f*tilt-.059f*roll;
   heel.y+=-.24f*tilt+.027f*roll;
  }
  // Leather toe cap, sole, ankle seals and the sunward seam.
  tube(heel,toe,.091f,.072f,INK);
  tube(add(heel,v(0,.026f,0)),lerp(foot,toe,.76f),.086f,.067f,INK);
  tube(lerp(heel,toe,.65f),lerp(heel,toe,.76f),.081f,.078f,LEATHER);
  tube(lerp(heel,toe,.81f),toe,.075f,.068f,PLATELET);
  V edge=mul(side,s*.079f);
  streak(project(add(edge,heel)),project(add(edge,toe)),cloth[INK][2],1);
  for(int r=0;r<3;r++){
   float t=.71f+.084f*r;
   V root=lerp(knee,foot,t);
   tube(root,lerp(knee,foot,t+.04f),.088f,.087f,r==0?LEATHER:INK);
  }
  tube(add(heel,v(0,-.059f,0)),add(toe,v(0,-.039f,0)),.039f,.038f,INK);
 }
 // Counter-rotation of hips and shoulders. Late, shorter head movement
 // keeps the eyes level while climbing or changing direction.
 float twist=.27f*intro+(.145f+.042f*run)*armSwing+bodyTurn*.185f+.091f*lower*handSide;
 float pitch=-.025f*intro+leanPitch+.68f*lower+1.34f*down+.197f*down*sine(PI*riseProgress)+.25f*stagger-.58f*airborne+.012f*cs(time*2.2f);
 A=add(mul(side,cs(twist)),mul(forward,-sine(twist)));
 V faceDir=right(mul(A,-1));
 axisY=unit(add(add(mul(up,cs(pitch)),mul(faceDir,sine(pitch))),mul(A,hero.roll*(.16f+.28f*ride)-.13f*storm+.52f*airborne*bank)));
 BZ=unit(cross(A,axisY));A=cross(axisY,BZ);
 origin=hip;
 const Ring suit[]={
  {-.085,.153,.11},{.024,.205,.14,0,0,INK},{.102,.16,.118,0,0,INK},
  {.224,.168,.128,.008,0,INK},{.38,.212,.146,.012,0,INK},
  {.496,.226,.142,.016,0,INK},{.567,.127,.117}};
 loft(suit,N(suit));
 for(int j=0;j<5;j++){
  float t=j*.041f;
  tube(local(0,.14f+t,0),local(0,.163f+t,0),.163f+t*.17f,.166f+t*.18f,HOSE);
 }
 tube(local(0,.054f,0),local(0,.127f,0),.214f,.195f,LEATHER);
 tube(local(0,.082f,-.187f),local(0,.083f,-.227f),.042f,.037f,BRONZE);
 // The central seal closes beneath an offset belt clasp.
 tube(local(0,.13f,.183f),local(0,.476f,.178f),.021f,.017f,SEAL);
 tube(local(-.056f,.091f,.2f),local(.056f,.091f,.2f),.046f,.041f,PLATELET);
 tube(local(-.033f,.093f,.23f),local(.035f,.093f,.23f),.021f,.021f,LEATHER);
 // Ribbed reservoir and return tubes on the back.
 tube(local(0,.155f,-.138f),local(0,.45f,-.134f),.094f,.128f,INK);
 for(int i=0;i<5;i++){
  float y=.208f+i*.045f;
  tube(local(-.092f,y,-.201f),local(.091f,y,-.201f),.022f,.024f,LEATHER);
 }
 for(int s=-1;s<=1;s+=2){
  tube(local(.165f*s,.48f,-.132f),local(s*.093f,.116f,-.155f),.033f,.041f,LEATHER);
  cord(local(s*.136f,.437f,-.14f),local(s*.399f,-.188f,-.277f),local(s*.131f,.096f,-.14f),.019f,INK);
  tube(local(s*.146f,.01f,-.124f),local(s*.154f,.138f,-.135f),.064f,.06f,LEATHER);
  tube(local(s*.162f,.094f,-.168f),local(s*.162f,.1f,-.207f),.021f,.022f,BRONZE);
  // Segmented chest bellows and compression bands over the ribs.
  // The return hose loops behind the belt and into the back unit.
  for(int j=0;j<6;j++){
   float t=.166f+.046f*j,r=.114f+.011f*j;
   V inner=local(s*.025f,t-.014f,.172f+.004f*j);
   V centre=local(s*.096f,t,.166f+.004f*j);
   V flank=local(s*r,t+.024f,.091f+.005f*j);
   tube(inner,centre,.016f,.024f,PLATELET);
   tube(centre,flank,.024f,.019f,j<2?LEATHER:PLATELET);
  }
  cord(local(s*.061f,.448f,.202f),local(s*.224f,.38f,.156f),local(s*.118f,.131f,.16f),.018f,SEAL);
  cord(local(s*.15f,.423f,.136f),local(s*.313f,.158f,.102f),local(s*.154f,.11f,-.109f),.018f,HOSE);
  tube(local(s*.126f,.134f,.157f),local(s*.134f,.17f,.158f),.027f,.023f,BRONZE);
  tube(local(.146f*s,.019f,.097f),local(.153f*s,.122f,.113f),.066f,.061f,LEATHER);
  tube(local(.146f*s,.087f,.157f),local(.153f*s,.093f,.174f),.016f,.012f,BRONZE);
  tube(local(s*.154f,.343f,-.136f),local(s*.182f,.397f,-.112f),.039f,.041f,PLATELET);
  V shoulder=local(.218f*s,.487f,0);
  float swing=-s*armSwing;
  float drive=m*run;
  float wrist=-.128f+.094f*m+.168f*drive+.094f*swing*swing+(.062f+.131f*drive)*swing;
  V hand=local(s*(.309f+.032f*m-.044f*maxf(swing,0)),wrist,.067f+.042f*m+.065f*drive+swing*(.276f+.052f*drive));
  hand=lerp(hand,local(s*(s>0?.285f:.24f),s>0?-.041f:-.116f,s>0?.161f:.117f),intro);
  V brace=add(base,add(mul(side,.373f*s),mul(forward,.607f+.071f*s)));
  brace.y+=.12f+clamp(field(brace.x,brace.z)-hero.p.y,-.07f,.19f);
  if(plantTime>0&&s==handSide){
   float take=ss(.005f,.19f,plantTime),place=ss(.15f,.53f,plantTime);
   V high=add(add(base,mul(right(hero.fwd),handSide*.403f)),mul(hero.fwd,.134f));
   high.y+=1.026f+.032f*sine(place*PI);
   V grip=lerp(high,add(planting,v(0,.536f,0)),place);
   hand=lerp(hand,grip,take*ss(.96f,.627f,plantTime));
   if(plantTime<PLANT_TOUCH&&take>.04f)device(add(hand,v(0,-.536f,0)),0);
  }else{
   hand=lerp(hand,add(base,add(mul(side,s*.394f),add(mul(forward,.16f),v(0,.54f,0)))),lower);
  }
  float draw=ease(equipment);
  if(draw>.001f){
   // Reach back to the belt, draw the two reels and spread the hands.
   float lift=ss(.15f,.82f,draw);
   V stowed=local(s*.214f,.105f,-.12f);
   V spread=local(s*.475f,.227f+.055f*cs(time*3+s),.196f);
   hand=lerp(hand,lerp(stowed,spread,lift),ss(.01f,.24f,draw));
   if(draw>.16f){
    V reel=add(hand,mul(axisY,-.07f));
    V tip=add(hand,add(mul(axisY,.27f*lift),mul(A,s*.17f*lift)));
    tube(reel,tip,.032f,.023f,BRONZE);
    tube(reel,add(reel,mul(A,s*.067f)),.072f,.061f,INK);
    tube(add(reel,mul(A,s*.064f)),add(reel,mul(A,s*.073f)),.057f,.05f,BRONZE);
    V eye=add(tip,mul(A,.063f*s));
    tube(tip,eye,.028f,.021f,LINEN);
    V sag=add(local(s*.47f,-.48f*lift,-.092f),v(0,.046f*sine(6*time+s),0));
    cord(reel,sag,stowed,.015f,LEATHER);
    streak(project(hand),project(tip),cloth[BRONZE][6],1);
   }
  }
  hand=lerp(hand,brace,down*(1+.26f*sine(PI*riseProgress)));
  hand=lerp(hand,local(s*.511f,.228f+.173f*s*hero.roll+.071f*cs(time*5+s),.436f),ride);
  if(beast.state==RIDE){
   // Draw the inside hand toward the hip, let the other follow the line.
   float pull=s*rein*ss(.76f,1.16f,beast.age);
   hand=lerp(hand,local(s*.312f,.178f,-.071f),sat(pull));
   hand=lerp(hand,local(s*.562f,.39f,.52f),sat(-pull)*.8f);
  }
  if(airborne>0)hand=lerp(hand,local(s*.69f,.53f+.27f*s*bank,.077f),airborne);
  // Reach forward at the catch and draw the lines in as the feet land.
  if(beast.state==RIDE&&boarding>.02f){
   float reach=ss(0,.25f,beast.age)*ss(1.06f,.67f,beast.age);
   hand=lerp(hand,local(s*.312f,.584f+.12f*s,.53f),reach);
  }
  gloves[s>0]=hand;
  V elbow=joint(shoulder,hand,add(mul(A,s*(.24f+.5f*bend)),sub(mul(axisY,-.68f-.37f*run),BZ)),.32f);
  tube(shoulder,elbow,.092f,.062f,INK);
  tube(lerp(shoulder,elbow,.16f),lerp(shoulder,elbow,.47f),.094f,.083f,INK);
  tube(lerp(shoulder,elbow,.53f),lerp(shoulder,elbow,.61f),.088f,.086f,LEATHER);
  V armFace=add(mul(A,s),mul(BZ,.495f));
  panel(lerp(shoulder,elbow,.045f),lerp(shoulder,elbow,.49f),armFace,.109f,.091f,PLATELET);
  tube(lerp(shoulder,elbow,.63f),lerp(shoulder,elbow,.714f),.078f,.074f,HOSE);
  tube(elbow,hand,.074f,.05f,INK);
  panel(lerp(elbow,hand,.11f),lerp(elbow,hand,.72f),armFace,.083f,.07f,PLATELET);
  for(int j=0;j<4;j++){
   float t=.19f+j*.165f;
   tube(lerp(elbow,hand,t),lerp(elbow,hand,t+.093f),.084f-.026f*t,.079f-.024f*t,j==3?LEATHER:HOSE);
  }
  V fingers=add(hand,add(mul(forward,.041f),v(0,-.085f,0)));
  tube(hand,fingers,.057f,.045f,SEAL);
  tube(add(hand,mul(forward,.034f)),add(lerp(hand,fingers,.58f),mul(forward,.046f)),.031f,.02f,LEATHER);
  for(int n=-1;n<=1;n++){
   V digit=add(fingers,mul(forward,.027f*n));
   tube(digit,add(digit,add(mul(side,-.014f*s),v(0,-.026f+.007f*absf(n),0))),.018f,.012f,SEAL);
  }
  if(ride>.94f&&!release){
   V lead=add(base,add(mul(side,2.08f*s),add(v(0,-.27f,0),mul(forward,1.27f))));
   streak(project(hand),project(lead),cloth[BRONZE][7],2);
   streak(project(hand),project(add(lead,v(0,-.12f,0))),cloth[INK][1],1);
  }
 }
 mantle(intro,down);
 // The long fold wraps below the chin and falls diagonally to meet
 // the free mantle. Its underside leaves both upper arms exposed.
 const Ring collar[]={
  {.401,.193,.157,.003,.061,WRAP},{.433,.258,.196,-.007,.052,WRAP},
  {.468,.298,.216,-.023,.048,WRAP},{.494,.313,.231,-.023,.037,WRAP},
  {.504,.294,.217,-.03,.034,LEATHER},{.517,.306,.221,-.028,.026,WRAP},
  {.551,.269,.226,-.016,-.011,LINEN},{.573,.244,.22,-.017,-.017,WRAP},
  {.59,.209,.195,-.005,-.03,WRAP},{.614,.197,.165,.012,-.014,LINEN}};
 loft(collar,N(collar));
 cord(local(-.27f,.465f,-.042f),local(-.24f,.46f,.267f),local(.15f,.562f,.136f),.019f,WRAP);
 cord(local(-.177f,.447f,.104f),local(-.07f,.447f,.267f),local(.218f,.528f,.126f),.011f,LINEN);
 V neck=local(0,.579f+.009f*cs(time*2.2f),.032f);
 float glance=.101f*sine(time*.81f)+.43f*headTurn+.303f*intro+.24f*lower*handSide;
 float tilt=.079f+.052f*intro+storm*.17f+.66f*lower+down*.95f+.025f*cs(time*1.7f);
 A=add(mul(side,cs(glance)),mul(forward,-sine(glance)));
 axisY=add(mul(up,cs(tilt)),mul(right(A),-sine(tilt)));
 BZ=cross(A,axisY);origin=neck;
 // A swept, loose hood. The brim projects well out over a recessed
 // face, and a second fold of linen breaks up the edge of the opening.
 const Ring hood[]={
  {-.038,.180,.18,-.031,.012,WRAP},{.014,.213,.197,-.036,.026,WRAP},
  {.059,.201,.183,-.041,-.01,WRAP},{.106,.188,.181,-.035,.018,LINEN},
  {.191,.177,.182,-.028,.016,WRAP},{.24,.175,.221,.004,.011,WRAP},
  {.282,.159,.214,.018,.006,LINEN},{.318,.152,.188,.016,-.003,LINEN},
  {.351,.112,.143,.021,-.012,LINEN},{.365,.059,.074,.022,-.009,LINEN},
  {.37,.029,.038,.026,0,LINEN}};
 loft(hood,N(hood));
 const Ring face[]={
  {.003,.078,.067,.139,0,INK},{.059,.123,.085,.147,0,SEAL},
  {.136,.129,.071,.153,0,INK},{.154,.123,.078,.157,0,LEATHER},
  {.183,.122,.081,.152,0,LEATHER},{.214,.12,.082,.15,0,SEAL},
  {.247,.118,.084,.146,0,SEAL}};
 loft(face,N(face));
 // Face veil and the pleated return below it.
 for(int i=0;i<3;i++){
  float h=i*.035f;
  cord(local(-.135f,.136f-h,.122f),local(.019f,.11f-h,.322f),local(.134f,.12f-h,.122f),.026f,i==0?INK:HOSE);
 }
 for(int s=-1;s<=1;s+=2){
  float x=s;
  cord(local(x*.129f,.088f,.134f),local(x*.175f,.259f,.177f),local(0,.223f,.244f),.027f,WRAP);
  cord(local(x*.137f,.18f,.138f),local(x*.142f,.284f,.234f),local(0,.246f,.262f),.021f,LINEN);
  cord(local(x*.148f,.224f,.125f),local(x*.201f,.106f,-.051f),local(x*.094f,.057f,-.167f),.014f,WRAP);
  cord(local(x*.145f,.122f,.088f),local(x*.202f,.061f,-.026f),local(x*.042f,.029f,-.199f),.014f,LINEN);
  // Narrow, shaded eye opening beneath the lip.
  cord(local(s*.132f,.186f,.161f),local(s*.105f,.215f,.226f),local(.004f*s,.215f,.248f),.008f,SEAL);
  tube(local(s*.013f,.177f,.239f),local(s*.09f,.18f,.203f),.015f,.011f,SEAL);
  tube(local(s*.024f,.178f,.253f),local(s*.057f,.18f,.236f),.004f,.003f,LINEN);
  // Filter seals and return hose loop back into the cowl.
  tube(local(s*.075f,.078f,.189f),local(s*.125f,.073f,.189f),.044f,.042f,HOSE);
  tube(local(s*.125f,.073f,.189f),local(s*.139f,.073f,.189f),.034f,.033f,SEAL);
  tube(local(s*.14f,.073f,.189f),local(s*.146f,.073f,.189f),.021f,.018f,PLATELET);
  cord(local(s*.127f,.055f,.184f),local(s*.233f,-.044f,.028f),local(s*.162f,.061f,-.067f),.015f,SEAL);
  cord(local(s*.026f,.139f,.238f),local(s*.119f,.157f,.208f),local(s*.145f,.069f,.174f),.0075f,HOSE);
 }
 tube(local(0,.129f,.22f),local(0,.076f,.232f),.043f,.051f,INK);
 tube(local(0,.105f,.249f),local(0,.072f,.257f),.033f,.026f,PLATELET);
 // At a distance the folded brow and the back edge of the cowl
 // are each less than one pixel. Preserve their lit contour.
 if(F/maxf(.1f,depthOf(base))<14){
  S ridge=project(local(0,.284f,-.148f));
  S corner=project(local(.107f,.157f,-.149f));
  ridge.z-=.093f;corner.z-=.093f;
  streak(ridge,corner,cloth[LINEN][6],1);
  dotP(ridge.x,ridge.y-1,ridge.z,cloth[LINEN][7]);
 }

}

// Cast the animated mesh a second time along the light direction.
// The projected footprints of boots, hem and individual sleeves move
// over the same dune field as the walker.
static void figureLight(void){
 if(hero.ride<.06f&&mode!=DEAD){throwingShade=1;wanderer();throwingShade=0;}
 paint=SUIT;
 wanderer();
}

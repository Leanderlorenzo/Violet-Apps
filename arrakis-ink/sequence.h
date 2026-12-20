// In-world feeding shots, using the actual terrain, layered throat and the
// same articulated crawler as the hunt. Camera aim is expressed as a shifted
// perspective frustum so the voxel terrain keeps its exact depth convention.
static Joint basis(V p,V normal,float size){
 V n=norm(normal),u=norm(side(n));
 return (Joint){p,n,u,cross(n,u),size};
}
static void ringSkin(Joint j,int i,int count,int fine,float taper){
 brush=(i/4)&1?BAND_A:BAND_B;static V previous[98];V row[98];
 float fold=i%3==0?1:i%3==1?.964f:1.014f;
 for(int k=0;k<=count;k++){
  float a=k*TAU/count,r=1+ruffle(a)+.013f*(rand01(k%count+37*i)-.5f);
  V p=polar(j,a,r*fold*taper,ruffle(a)*.73f-(i%3==1?.011f:0));
  row[k]=project(p);
  if(!k||!i)continue;
  V n=norm(sub(p,j.p));
  float l=.31f+.58f*dot(n,sun)+.22f*rand01(k+177*i)+.092f*sn(a*17);
  l+=i%3==1?-.175f:i%3==0?.06f:.01f;
  U c=blend(0x23150f,0xc18953,l);
  if(l>.79f)c=blend(c,0xffce81,ramp(.79f,1.34f,l));
  V a0=row[k-1],b=row[k],d=previous[k-1],e=previous[k];
  shellPatch(a0,b,e,d,c,k-1,count,21*(i-1),21*i,6,6,-9,-9);
  if(i%3==1)fiber(a0,b,unit*1.58f,unit*1.17f,0x261612,.87f);
  if(fine)loop(m,4){
   float f=rand01(i*79+k*743+m);
   fiber(between(a0,b,f),between(d,e,f+.11f*sn(m+2*i)),unit*.98f,unit*.15f,
    m==0&&l>.41f?0xf0c489:0x24120c,.74f);
  }
 }
 loop(k,count+1)previous[k]=row[k];
}
static void giant(Joint mouth,float opening){
 material=SHELL;
 loop(i,42){
  float u=.086f*i;
  V p=along(mouth.p,mouth.n,-mouth.r*u);
  float arcBend=scene.type==EAT_RIG?.046f:.236f;
  p=along(p,mouth.u,sq(u)*arcBend*mouth.r);
  p.y-=u*u*.214f*mouth.r;
  Joint j=basis(p,lift(along(mouth.n,mouth.u,-2*u*arcBend),u*.428f),mouth.r);
  if(i>4&&p.y+j.r<sand(p.x,p.z)-.21f*j.r)break;
  ringSkin(j,i,W>830?88:62,1,1-.16f*ramp(.36f,1.71f,u)+.14f*sq(sat(1-absf(u-(scene.phase-.64f)*8))));
 }
 material=PLAIN;aperture=opening;throat(mouth,0);aperture=-1;
}
static void caughtRig(Joint j,float t){
 if(t>.755f)return;
 Animal b=scene.rig;
 float s=scene.small,k=ramp(.16f,.51f,t),fall=ramp(.47f,.77f,t);
 V a=dir(b.a);
 V front=ground(along(b.p,a,s*2.16f)),back=ground(along(b.p,a,-s*2.16f));
 V across=side(a);
 float pitch=(front.y-back.y)/(s*4.32f);
 float bank=(ground(along(b.p,across,-s)).y-ground(along(b.p,across,s)).y)/(s*2);
 float rumble=ramp(.01f,.19f,t)*ramp(.38f,.19f,t);
 pitch=mix(pitch,-.96f,k*.66f)-.79f*fall+.034f*rumble*sn(82*t);
 bank=mix(bank,.27f,k)+.37f*fall+.041f*rumble*sn(t*111);
 float size=s*(1-.26f*fall-.33f*ramp(.63f,.774f,t));
 pitch-=.174f*ramp(.318f,.557f,t);
 bank+=.041f*sn(62*t)*ramp(.19f,.41f,t)*ramp(.68f,.53f,t);
 V still=lift(b.p,s*(.96f+.064f*rumble*cs(123*t)));
 V captured=along(j.p,j.n,j.r*(.62f-1.96f*fall));
 captured=along(captured,j.u,j.r*.14f*sn(PI*k));
 V center=between(still,captured,k);
 Frame q=orient(center,b.a+.13f*k+.67f*fall,size);
 tilt(&q,pitch,bank);
 q.p=along(q.p,q.y,-.96f);
 if(t<.32f){
  shadow(b.p,s*2.28f,s*3.67f,b.a,.73f*ramp(.32f,.11f,t));
  treadShade(b.p,b.a,s,b.type>=HARVESTER,ramp(.265f,.066f,t));
  footPlane=b.p;planeN=up;beginCast();truck(q,b.type,b.walk);finishCast(zdist(b.p),s,ramp(.32f,.11f,t));
 }
 material=ALLOY;truck(q,b.type,b.walk+.51f*t);material=PLAIN;
 lamps(q,b.type);
 // Sand sloughs off the raised tread shoes and falls toward the aperture.
 if(t>.245f&&t<.682f){
  float load=ramp(.245f,.407f,t)*ramp(.682f,.503f,t);
  loop(i,222){
   float age=rand01(i+162)+scene.t*(1.42f+rand01(i+19));age-=fl(age);
   V p=at(q,(i&1?1:-1)*(1.25f+.26f*rand01(i+471)),.12f,4.46f*(rand01(i+241)-.5f));
   float falling=s*(.68f+1.32f*rand01(i+56));
   p.y-=age*age*falling;
   V sink=along(j.p,j.n,-j.r*.34f);
   V a=between(p,sink,age*age*.57f);
   V e=between(lift(p,-.09f*age*falling),sink,age*age*.62f);
   fiber(project(a),project(e),max(1,unit*1.34f),.22f,i%3?0xffcb88:0xdf9662,load*sat(3.4f*(1-age)));
   if(i%9==0)vapor(a,s*(.12f+age*.33f),0xefba78,load*.31f*(1-age));
  }
 }
}
// Pull successive sections over the lip. A fixed bend at the rim and a
// travelling lateral contraction leave the smaller worm's head visible last.
static V caughtPath(Joint j,float u,float t){
 float k=ramp(.035f,.38f,t),pull=ramp(.32f,.807f,t);
 float R=j.r,tip=1-pull;
 float dist=(1.36f-2.71f*pull)-u;
 float arc0=ramp(-.16f,.91f,dist);
 float dx=arc0*(-1.10f+.27f*sn(t*19-u*3.75f))+.214f*sn(dist*3.76f+t*9)*tip;
 V p=along(j.p,j.n,dist*R*.69f);
 p=along(p,j.u,R*dx);
 p=along(p,j.v,R*arc0*(.47f*sn(t*16+u)+.18f));
 V approach=along(scene.center,j.u,R*(-.95f+.43f*sn(u*.98f)));
 approach=along(approach,j.n,R*(.92f-u*.645f));
 approach.y=sand(approach.x,approach.z)+R*(.19f-.16f*u+.15f*sn(2*u+t*8));
 return between(approach,p,k);
}
static void captive(Joint j,float t){
 if(t>.78f)return;
 float rr=scene.small*(.90f-.42f*ramp(.48f,.78f,t));
 Joint front;material=SHELL;
 loop(i,44){
  float u=i*.078f;
  V p=caughtPath(j,u,t),d=norm(sub(caughtPath(j,u-.06f,t),caughtPath(j,u+.06f,t)));
  float n=ramp(.34f,0,u);
  V glance=norm(along(lift(mul(fwd,-1),.25f+.32f*sn(t*22)),right,.68f+.35f*sn(t*21)));
  d=norm(between(d,glance,n*.78f));
  Joint ring=basis(p,d,rr);
  if(i==0)front=ring;
  ringSkin(ring,i,56,1,1-.57f*ramp(.1f,1.89f,u));
 }
 material=PLAIN;aperture=.51f+.13f*sn(25*t);throat(front,0);aperture=-1;
}
// Orbit about the feeding site, then move the centre of the orbit onto
// the moving chase target. Keep the eye above the dunes for the entire arc.
static void rigCamera(float t,float k,float land,float settle){
 float R=scene.R;
 float orbit=scene.bearing+(reduced?0:mix(-.29f,.35f,ramp(0,1,t)));
 float reach=(5.41f-.57f*k+.42f*land)*R;
 float pitch=.235f+.453f*k-.21f*land;
 V aim=lift(scene.center,(.35f+.86f*k-.86f*land)*R);
 float time=t*scene.span+(returning>0?returnSpan-returning:0);
 float blend=ramp(.708f*scene.span,scene.span+returnSpan,time);
 float yaw=angle(orbit+angle(camYaw-orbit)*blend);
 float target=max(1,zdist(head));
 V center=between(aim,along(cam,dir(camYaw),target),blend);
 V p=along(center,dir(yaw),-mix(reach,target,blend));
 p.y=max(sand(p.x,p.z)+.94f,mix(aim.y+reach*pitch,cam.y,blend));
 float lens=min(W*(wide?1.04f:1.36f),H*1.16f);
 // Interpolate in angular space to keep the feeding site in frame.
 float slope=mix(pitch,(H*.516f-HZ)/F,blend);
 float f=mix(lens,F,blend);
 camera(p,yaw,f,H*(.516f+settle*(1-blend))-f*slope);
}
static void sequenceFrame(void){
 float t=scene.phase,R=scene.R;
 int rig=scene.type==EAT_RIG,loss=scene.type==EATEN;
 V origin=scene.center;
 float k=ramp(.152f,.512f,t),land=loss?0:ramp(.693f,1,t);
 float height=mix(-.72f,rig?1.16f:1.68f,k)-land*(rig?3.02f:2.76f);
 float strike=sq(sat(1-absf(t-.595f)*9));
 float high=rig?.93f:.287f;
 V facing=dir(scene.bearing);
 V normal=norm(lift(mul(facing,-1),high+(rig?1.19f-.49f*k:0)+.13f*sn(t*7)-.14f*strike));
 V center=lift(origin,R*height);
 center=along(center,facing,R*(rig?.44f:.53f)*(1-k));
 if(rig){
  // Roll the closed mouth forward, leaving the trailing rings visible
  // for a moment as they follow it through the collapsing rim.
  float curl=ramp(.67f,.96f,t);
  normal=norm(between(normal,lift(mul(facing,-1),-.72f),curl));
  center=along(center,facing,-.63f*R*curl);
 }
 Joint jaw=basis(center,normal,R);
 float finish=loss?ramp(.62f,1,t):0;
 float settle=reduced?0:.018f*sn(t*186)*(strike+ramp(.14f,.19f,t)*ramp(.36f,.25f,t));
 if(rig)rigCamera(t,k,land,settle);
 else{
  float a=scene.bearing-.38f*(1-ramp(.51f,.89f,t))+(reduced?0:mix(-.29f,.35f,ramp(0,1,t)));
  float dist=5.18f-.72f*k+1.08f*land-finish*(reduced?1.27f:3.31f);
  float focal=min(W*(wide?1.04f:1.36f),H*1.16f);
  float angle0=.259f+.067f*k-.116f*land;
  V focus=lift(origin,(.58f+.93f*k-.96f*land)*R);
  focus=along(focus,side(facing),.38f*(1-finish)*R);
  V p=along(focus,dir(a),-dist*R);
  p.y+=R*dist*angle0;
  camera(p,a,focal,H*(.516f+settle)-focal*angle0);
 }
 bow=origin;radius=basinRadius=R;collapse=ramp(.04f,.29f,t)*ramp(.996f,.71f,t);
 direction=facing;dig=churn=0;
 landscape();horizon(0);brush=RUBBLE;stoneFields();brush=0;
 V shade=along(origin,sun,-R*.65f*k);
 shadow(shade,R*1.61f,R*2.24f,arc(sun.x,sun.z),.62f*collapse);
 cast();
 if(t>.12f&&(rig||height>-.98f)){
  float open=.11f+.89f*ramp(.154f,.505f,t)-.94f*ramp(.614f,.766f,t)+finish*.84f;
  giant(jaw,sat(open));
 }
 if(rig)caughtRig(jaw,t);else captive(jaw,t);
 // Each column is rooted on the moving rim of the crater. The curl
 // overturns with the falling sand, exposing the jaws at peak opening.
 float flow=ramp(.13f,.32f,t)*ramp(.97f,.84f,t);
 if(flow>0)loop(i,98){
  float age=rand01(i+384)+scene.t*.84f;age-=fl(age);
  float h=rand01(i+104),r=(.93f+.41f*h+.27f*age);
  V radial=dir(i*2.39996f+.25f*age);
  V b=ground(along(origin,radial,R*r));
  b.y+=R*(.15f+.53f*h*4*age*(1-age));
  float op=flow*(.33f+.52f*h)*ramp(0,.21f,age)*ramp(1,.62f,age);
  vapor(b,R*(.13f+.19f*h+.2f*age),i%4?0xe3a263:0xffde9d,op);
 }
 dustDraw(0);
 basinRadius=0;
}

// A continuous annulated body, swept along the path the player actually took.
// Each annulus has a folded overhang. The radial vanes hinge from three moving
// rings inside a tapered oesophagus and point into the throat.
typedef struct{V p,n,u,v;float r;} Joint;
static V polar(Joint j,float a,float r,float axial){
 return along(along(along(j.p,j.n,j.r*axial),j.u,cs(a)*j.r*r),j.v,sn(a)*j.r*r);
}
static Joint face;
static float ruffle(float a){
 return .023f*sn(5*a+.3f)+.018f*sn(9*a-2)+.014f*cs(17*a)+.011f*cs(24*a+.7f)+.006f*sn(43*a)+.004f*sn(81*a);
}
static float aperture=-1;
static void throat(Joint j,int cover){
 int quality=F*j.r/max(.1f,zdist(j.p))>154;
 int N=quality?214:114;
 float breath=sn(now*1.55f)*(cover?.055f:.024f);
 float open=.755f+breath+chew*.097f+.049f*leap+(.057f*sn(now*3.2f))*(!cover);
 if(aperture>=0)open=.115f+.835f*aperture;
 U bone=0xfff2cd;
 V rim[216],last[216];
 // Dark well, a pleated dark palate and the folds of the lip.
 float radius[]={0,.17f,.37f,.66f,.875f,1,1.038f,1.09f,1.175f,1.266f,1.325f};
 float offset[]={-1.06f,-.91f,-.68f,-.32f,-.14f,-.035f,.046f,.083f,.064f,-.016f,-.145f};
 loop(row,11){
  brush=row<7?WELL:RIND;
  loop(i,N+1){
   float a=i*TAU/N,q=ruffle(a),wave=sn(a*3+now*.9f)*.014f;
   float r=radius[row]*(row>6?mix(open,.773f,(row-6)*.25f):open)*(1+q+wave);
   if(aperture>=0&&row>=6)r=mix(open,1.017f,(row-6)*.25f)*(1+q+wave);
   float k=offset[row]+q*.52f+wave;
   if(aperture>=0&&row<6)k*=1.69f;
   V w=polar(j,a,r,k);
   rim[i]=project(w);
   if(row&&i){
    float h=sn(a)*.41f-cs(a)*.32f+.32f+q*2;
    float b=rand01(741*i+row)*.2f+rand01(i)*.21f;
    U c=row<3?0x0c080e:row<6?blend(0x110a13,0x753d30,b*1.4f):row==6?0x1d1019:
       blend(0x29180f,0xb77947,h*.68f+b-.045f*(row==10)-.25f*(row==7));
    if(row==8&&h>.52f)c=blend(c,0xffda94,b);
    if(row>6) shellPatch(rim[i-1],rim[i],last[i],last[i-1],c,i-1,N,-17*(row-6),-17*(row-5),6,6,-9,-9);
    else quad(rim[i-1],rim[i],last[i],last[i-1],c);
    if(row==5||row==7||row==10)fiber(rim[i-1],rim[i],unit*2,unit*1.2f,0x170f1a,.95f);
    if(row>=7)fiber(last[i],rim[i],unit*(.4f+2*rand01(i+41)),unit*.2f,0x211321,.89f);
   }
  }
  loop(i,N+1)last[i]=rim[i];
 }
 // Different root depths, lengths, curls and tip velocities break radial symmetry.
 brush=FANG;
 for(int row=2;row>=1;--row){
  int count=row==2?43:29;
  loop(i,count){
   U h=i+row*702;
   float a=(i+rand01(h)*.51f)*TAU/count;
   float rr=(.72f+.131f*row-.057f*rand01(h+201))*open*(1+ruffle(a));
   float q=rand01(h+834),z=-.29f+row*.117f;
   float len=.148f+.172f*q+row*.065f+.014f*cs(a*19-now*3);
   if(aperture>=0)len=rr*(.11f+.54f*aperture+.16f*q)+.013f*sn(a*11+now*4);
   float drift=.18f*(rand01(h+1001)-.5f)+.04f*sn(a*4+now);
   float width=(.012f+.035f*rand01(h+44));
   V p=project(polar(j,a-width,rr,z));
   V b=project(polar(j,a+width,rr,z));
   V m=project(polar(j,a+drift*.62f+.029f*cs(a*7+now),mix(rr,len,.51f),z+.046f));
   V end=project(polar(j,a+drift,len,z-.073f+.035f*cs(a*5+now*1.8f)));
   U c=blend(0x633b36,bone,.15f+.81f*rand01(h+3)+.08f*sn(a));
   tri(p,b,m,c);
   tri(p,m,end,c);
   tri(m,b,end,c);
   if(i%3){brush=WELL;fiber(b,between(b,end,.52f+.39f*q),unit*1.42f,.14f,0x132f40,.89f);brush=FANG;}
  }
 }
 brush=0;
}
static V spine(float t,int cover){
 if(cover){
  V center=v((wide?.165f:.113f)*W/F*10.4f,(HZ-H*(wide?.525f:.612f))*10.4f/F,10.4f);
  float s=t*2.94f;
  return add(add(cam,center),v(-.046f*s-5.67f*(1-cs(t*.62f))+.17f*sn(now*.67f-t*.67f),
   .17f*sn(now*.93f-t*1.37f)+1.12f*sn(t*.69f)-1.16f*t,s*.79f));
 }
 Bend b=trail(t*girth);
 V p=b.p;
 float flex=.53f*sn(t*1.06f-distRun/(3.7f+girth))*ramp(0,2.4f,t);
 p=along(p,side(dir(b.yaw)),flex*girth);
 float h=mix(headHeight,b.raise,ramp(0,1,t))-.095f*t+.32f*sn(t*1.54f+distRun/(4.3f+girth))*ramp(0,2,t);
 if(rideScene()){
  // The lateral whip and the upward impulse propagate down the annuli.
  float fall=ramp(5.8f,.93f,t);
  // Longer shoulders flex more gradually under the rider. Local folds
  // still ripple along the plates but cannot scale up to several metres.
  float flexion=1-.77f*ramp(3.3f,11,girth);
  float delayed=sn(ride.gait-.94f*t)*ride.effort*flexion;
  p=along(p,side(dir(b.yaw)),girth*fall*(.46f*ride.roll+.32f*delayed));
  h+=fall*(ride.buck+.26f*flexion*ride.effort*sn(1.37f*t-2*ride.gait));
  float brace=ride.mode==FLUNG?ramp(.34f,.04f,ride.phase):ride.mode==VAULT?ramp(0,.26f,ride.phase):1;
  h+=fall*(.18f+.29f*ride.effort)*brace;
  // A longer shoulder bends over a broader arc. Do not let an
  // individual trailing plate overtake the rider on a sharp dip.
  float stiff=(1-flexion)*brace*ramp(4.8f,2,t);
  h=mix(h,.23f-.124f*t+fall*(ride.buck+.18f+.29f*ride.effort),stiff*.78f);
  h-=.26f*ramp(5,16,girth)*ramp(.83f,2.76f,t)*ramp(5,3,t)*brace;
 }
 return lift(p,(h-2.37f*ramp(4.37f,8.05f,t))*girth);
}
static Joint joint(float t,int cover){
 V p=spine(t,cover);
 V n=norm(sub(spine(max(0,t-.34f),cover),spine(t+.34f,cover)));
 V u=norm(side(n)),v=cross(n,u);
 if(t<1.37f&&!cover){
  float k=1-ramp(0,1.37f,t);
  V facing=norm(lift(dir(heading),.078f+.32f*leap));
  n=norm(between(n,facing,.81f*k));u=norm(side(n));v=cross(n,u);
 }
 float r=cover?(wide?3.13f:2.83f):girth;
 if(!cover)r*=1+.159f*sn(PI*ramp(-.05f,2.55f,t))+.23f*sq(sat(1-absf(t-(1-swell)*7)*.78f))
   +.34f*sq(sat(1-absf(t-(3.12f-banner)*5)*.47f))*ramp(0,1,banner);
 r*=1-.45f*ramp(3,15,t);
 if(!cover&&rideScene()){
  float tr=rollAtPlate(t);
  V a=add(mul(u,cs(tr)),mul(v,-sn(tr)));
  v=add(mul(v,cs(tr)),mul(u,sn(tr)));u=a;
 }
 return (Joint){p,n,u,v,r};
}
static int ringSides(int cover){
 return cover||eye==2?(W>830?132:80):(W>900?84:56);
}
static float ringRadius(int ring){
 return 1-.018f*sn(ring*3.5f)-.013f*sn(ring*.75f-now*2);
}
// Share plate vertices with the rider so a metre-wide flute on a very
// large worm cannot leave a human-sized figure buried or floating.
static inline V shellPoint(Joint j,int ring,int part,int i,int N,float radius){
 float a=i*TAU/N,k=rand01(i%N+ring*234),flute=ruffle(a);
 float r=radius+flute*.91f+.024f*(k-.5f);
 float offset=(part==0?.037f:part==1?-.027f:-.136f)+flute*1.48f+.026f*k;
 if(!ring&&part==0)offset=.015f;
 return polar(j,a,r,offset);
}
static void drawWorm(int cover){
 if(!cover&&((eye==1&&!rideScene())||dying>0))return;
 face=joint(0,cover);
 material=SHELL;int N=ringSides(cover);
 int rings=cover?44:34;
 V last[133],row[133],body[133];float prevLight[133]={0},lightRow[133]={0};
 float detail=F*face.r/max(1,zdist(face.p));

 for(int ring=0;ring<rings;ring++){
  brush=(ring/2)&1?BAND_B:BAND_A;
  float t=.04f+ring*(cover?.226f:.244f);
  float rr=ringRadius(ring);
  Joint j=joint(t,cover);
  if(!cover&&zdist(j.p)<-j.r*1.4f&&ring>8)break;
  if(ring>2&&j.p.y+j.r< sand(j.p.x,j.p.z)-j.r*.55f)break;
  loop(part,3){
   float dr=part==0?.982f:part==1?1.015f:1.001f;
   if(!ring&&part==0)dr=1.012f;
   loop(i,N+1){
    V p=shellPoint(j,ring,part,i,N,rr*dr);
    row[i]=project(p);body[i]=p;
   }
   if(ring||part)for(int i=0;i<N;i++){
    V a=row[i],b=row[i+1],c=last[i+1],d=last[i];
    if(max(max(a.y,d.y),max(b.y,c.y))<0||min(min(a.y,d.y),min(b.y,c.y))>H+30||
       min(min(a.x,b.x),min(c.x,d.x))>W||max(max(a.x,b.x),max(c.x,d.x))<0)continue;
    V n=norm(sub(body[i],j.p));
    if((cover||!rideScene())&&dot(n,sub(cam,body[i]))<-.36f*max(1,zdist(j.p)))continue;
    float l=dot(n,v(-.61f,.64f,.24f));
    float q=rand01(i+ring*574),f=rand01(i+19);
    float light=.334f+l*.268f+.087f*f+.089f*q-(part==0?.257f:part==2?.067f:.014f);
    if(!cover)light+=.03f;
    U col=blend(0x1b1013,0xbc7e4d,light);
    col=blend(col,0xeaba80,ramp(.72f,1.20f,light));
    float along0=ring*62+(part==0?-17:part==1?2:18);
    float along1=ring*62+(part==0?2:part==1?18:45);
    shellPatch(a,b,c,d,col,i,N,along0,along1,lightRow[i],lightRow[i+1],prevLight[i+1],prevLight[i]);
    if(part==1&&q<.052f&&!(ring&1)){
     brush=WELL;
     fiber(between(a,b,.37f),between(a,d,.98f),unit*1.72f,.4f,0x273f4a,.84f);
     brush=(ring/2)&1?BAND_B:BAND_A;
    }
   }
   loop(i,N+1){last[i]=row[i];prevLight[i]=lightRow[i];}
  }
 }
 material=PLAIN;brush=0;
 if(cover||dot(sub(cam,face.p),face.n)>-.14f*face.r)throat(face,cover);
}
// Subsampled path of an independent worm. Interpolate by distance to avoid
// stepping even when a large worm has travelled less than one segment.
static V rivalBone(Rival*r,float t){
 float w=radiusOf(r->size);
 float seg=spacingFor(r->size),dist=t*w;
 float index=max(0,(dist-r->run)/seg);
 int j=min(49,fl(index)),n=COUNT(r->track);
 V a=r->track[(r->idx+n-j)%n],b=r->track[(r->idx+n-j-1)%n];
 V p=dist<=r->run?between(r->p,a,dist/max(.00001f,r->run)):between(a,b,sat(index-j));
 float k=ramp(0,2.5f,t),bend=k*.35f*sn(t*.92f-r->cycle*.78f);
 p=along(p,side(dir(r->a)),w*bend);
 float high=.31f+.32f*sn(r->cycle-t*.88f)+.45f*k*sn(1.31f*t-r->cycle)-.103f*t;
 high+=crestRun(r->cycle,t)*(1.19f+.34f*r->alert);
 high+=r->alert*(1.31f-.24f*t)*ramp(7,2,t);
 if(r->swallowed>0){
  float f=ramp(0,.73f,r->swallowed);
  p=between(p,head,f);high-=f*1.79f;
 }
 return lift(p,w*high);
}
static void rivalModel(int idx){
 Rival *r=&worms[idx];float z=zdist(r->p),w=radiusOf(r->size);
 float d=len(sub(r->p,cam)),span=F*w/max(z,1);
 if(z<-.8f*w||d>647||absf(dot(sub(r->p,cam),right))>CX*z/F+14*w)return;
 V prev[76];Joint mouth;
 float arch=crestRun(r->cycle,0);
 float nod=.09f-.25f*r->alert+arch*(.16f+.64f*cs(r->cycle*.62f));
 int close=span>21,sections=close?48:span>7?25:13;
 int steps=span>14?50:26;
 float swallowed=ramp(.01f,.73f,r->swallowed);
 float occ=1-swallowed*.94f;
 if(d<142){
  V p=along(r->p,v(.81f,0,-.536f),w*.93f),q=ground(rivalBone(r,1.65f));
  shadow(p,1.48f*w,1.77f*w,r->a,.43f*occ);
  shadow(q,1.36f*w,2.21f*w,r->a,.46f*occ);
 }
 material=SHELL;
 loop(i,steps){
  brush=(i/4)&1?BAND_A:BAND_B;
  float t=i*(steps==50?.181f:.352f);
  V p=rivalBone(r,t);
  V n=norm(sub(rivalBone(r,max(0,t-.29f)),rivalBone(r,t+.29f)));
  if(t<1.64f)n=norm(between(n,norm(lift(dir(r->a),nod)),1-ramp(0,1.64f,t)));
  V u=norm(side(n));
  float scale=w*occ*(1+.065f*sn(t*1.61f)-.35f*ramp(3,9,t));
  Joint j={p,n,u,cross(n,u),scale};if(i==0)mouth=j;
  V row[76];float ridge=i%2?.938f:1.021f;
  loop(q,sections+1){
   float a=q*TAU/sections,o=ruffle(a);
   V vtx=polar(j,a,ridge+o,.036f+o);
   row[q]=project(vtx);
   if(i&&q){
    float light=.284f+.64f*dot(norm(sub(vtx,p)),sun)+.205f*rand01(q+173*i)+(i%2?-.16f:.05f);
    U c=fog(blend(0x301c14,0xe9ac6d,light),d);
    if(span>30)shellPatch(row[q-1],row[q],prev[q],prev[q-1],c,q-1,sections,44*(i-1),44*i,4,4,-6,-6);
    else quad(row[q-1],row[q],prev[q],prev[q-1],c);
    if(close&&i%2)fiber(row[q-1],row[q],1.25f*unit,.83f*unit,0x291711,.77f);
    if(span>44)loop(l,3){
     float k=rand01(i+q*37+l*217);
     fiber(between(row[q-1],row[q],k),between(prev[q-1],prev[q],k+.19f),unit*1.1f,.16f,0x23140d,.67f);
    }
   }
  }
  loop(q,sections+1)prev[q]=row[q];
 }
 material=PLAIN;brush=0;
 if(dot(sub(cam,mouth.p),mouth.n)>-.18f*w){
  if(span>13){
   float saved=aperture;
   aperture=sat(.47f+.06f*sn(1.61f*r->cycle)+.32f*arch+.4f*r->alert);
   throat(mouth,0);
   aperture=saved;
  }
  else{
   brush=WELL;V mid=project(mouth.p);
   loop(i,20){
    float a=i*TAU/20,b=(i+1)*TAU/20;
    V p=project(polar(mouth,a,1,.06f)),q=project(polar(mouth,b,1,.06f));
    tri(mid,p,q,fog(0x1c110e,d));
    fiber(p,q,.18f*span,.18f*span,fog(0xa9784e,d),.79f);
   }
  }
 }
}

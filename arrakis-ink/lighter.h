// Twin lobes lofted across a low continuous centre section. Each station
// records span, crown, keel, half-depth and sweep, measured in metres.
typedef struct {float x,top,heel,deep,bow;} Section;
static const Section ribs[]={
 {0,2.09f,-8.09f,7.72f,0},{1.8f,2.24f,-8.03f,8.61f,.22f},
 {3.45f,3.01f,-7.65f,9.25f,.28f},{4.58f,4.07f,-7.19f,9.54f,.14f},
 {5.66f,5.32f,-6.79f,9.71f,.08f},{7.44f,6.75f,-6.43f,10.12f,.0f},
 {9.81f,7.57f,-6.14f,10.37f,-.36f},{12.24f,7.32f,-5.91f,10.29f,-.81f},
 {14.51f,6.55f,-5.72f,9.35f,-1.14f},{16.43f,5.24f,-5.07f,8.3f,-1.66f},
 {17.96f,3.29f,-4.32f,6.73f,-2.31f},{19.15f,1.18f,-3.2f,4.67f,-2.87f},
 {19.66f,-.68f,-2.02f,1.94f,-3.37f},{19.74f,-1.36f,-1.36f,.001f,-3.52f}
};
static float curveS(float a,float b,float c,float d,float t){
 return b+.5f*t*(c-a+t*((2*a-5*b+4*c-d)+t*(3*(b-c)-a+d)));
}
static Section loft(int k,float t){
 int last=COUNT(ribs)-1;
 Section a=ribs[k?k-1:1],b=ribs[k],c=ribs[k+1],d=ribs[k+2>last?last:k+2];
 if(k==0)a.x=-a.x;
 #define station(f) curveS(a.f,b.f,c.f,d.f,t)
 return (Section){station(x),station(top),station(heel),station(deep),station(bow)};
 #undef station
}
static V carvel(Frame m,Section q,float a,int flip){
 float u=sn(a),y=cs(a),crease=.08f*sn(4*a+.26f*q.x);
 float plumb=mix(q.heel,q.top,.5f+.5f*y);
 float f=ramp(19.74f,18.6f,q.x);
 float tuck=(.42f+.16f*sn(.48f*q.x))*sq(u)*f;
 return at(m,q.x*flip,plumb-f*.45f*sq(u)+crease*f,q.bow+u*(q.deep+tuck)-.19f*plumb);
}
static void envelope(Frame m,int flip){
 enum{segments=66};
 int n=m.d<96?segments:48,steps=m.d<104?4:3;
 V older[segments+1],line[segments+1],old[segments+1],row[segments+1];
 brush=COCKLE;
 loop(i,(COUNT(ribs)-1)*steps+1){
  int k=min(i/steps,COUNT(ribs)-2);
  Section q=loft(k,(i-k*steps)/(float)steps);
  loop(j,n+1){
   float a=TAU*j/n;
   line[j]=carvel(m,q,a,flip);
   row[j]=project(line[j]);
   if(i&&j){
    V center=between(line[j-1],older[j],.5f);
    V normal=mul(norm(cross(sub(line[j],line[j-1]),sub(line[j],older[j]))),flip);
    float rim=sq(1-sat(dot(normal,norm(sub(cam,center)))));
    float edge=sat(.89f*normal.y-.111f*normal.z-.083f*normal.x);
    float crown=ramp(.37f,.892f,edge)*.36f+.59f*rim*ramp(.17f,.76f,normal.y);
    crown*=.65f+.36f*ramp(1.14f,6.9f,q.x);
    float salt=.023f*rand01(k*43+j*103);
    float shade=.175f+.136f*normal.y+.14f*edge-.083f*normal.x+crown+salt;
    shade+=.063f*sq(rim)+.042f*cs(a*9)*sq(sn(a));
    if(j>n/2&&j<n*.78f&&q.x>5)shade+=.067f*sq(sn(q.x*2.53f));
    // Broad, gently varying panels under a single strip of light.
    if(j==n*3/4||j==n*3/4+1)shade*=.84f;
    if((k==3||k==9)&&i%steps==1)shade*=.78f;
    int tone=bounded(252*shade,4,255);
    quad(old[j-1],old[j],row[j],row[j-1],rgb(tone,tone,tone));
   }
  }
  loop(j,n+1){older[j]=line[j];old[j]=row[j];}
 }
}
static void undercarriage(Frame m){
 // A heavy ventral airlock, sliding doors and nested suspension vanes.
 brush=KEEL;
 lathe(m,0,-8.43f,.13f,3.28f,1.89f,4.86f,1.72f,14,0x333335);
 lathe(m,0,-8.76f,.19f,2.74f,.41f,4.02f,1.14f,14,0x655545);
 block(m,0,-8.79f,.07f,1.97f,.065f,2.61f,0x090909);
 for(int side0=-1;side0<=1;side0+=2){
  float yaw=side0*(.97f+vessel.door*1.86f);
  block(m,yaw,-8.87f,.09f,.978f,.18f,2.73f,0x413937);
  loop(j,3){
   float x=side0*(4.07f+1.73f*j);
   float y=-8.42f+.37f*j;
   lathe(m,x,y,-1.1f-.49f*j,.62f,2.8f,1.19f,1.52f,8,0x514843);
   lathe(m,x,y-.24f,-1.1f-.49f*j,.4f,.26f,.84f,1.44f,9,0x201d1a);
  }
  loop(j,4){
   float x=side0*(9.01f+.72f*j);
   block(m,x,-5.57f,-2.16f,.217f,.72f,2.14f,0x3d3834);
  }
 }

}
static void showTransport(void){
 Flight *f=&vessel;if(!f->active||!amberNight())return;
 V c=f->p;int keep=brush;float yaw=f->yaw;
 float z=zdist(c);
 if(z>0&&z<405&&absf(dot(right,sub(c,cam)))<CX*z/F+35){
  Frame m=orient(c,yaw,1);
  tilt(&m,f->pitch,f->bank);
  if(z>8&&(c.y-cam.y-10)*F<(z+25)*HZ){
   envelope(m,-1);envelope(m,1);undercarriage(m);
  }
 }
 if(f->wind>0){
  V center=ground(c);
  V aside=side(dir(yaw));
  for(int m=-1;m<=1;m+=2){
   V p=ground(along(center,aside,m*9.6f));
   V q=ground(add(p,v(6,0,-3.5f)));
   shadow(q,16.9f,14.2f,yaw,.56f*f->wind);
   loop(j,38){
    float p0=rand01(j+712)+now*.51f;p0-=fl(p0);
    float angle0=j*2.4f+sn(.25f*now);
    V a=ground(along(p,dir(angle0),4+p0*11.53f+2*sn(j)));
    float puff=sn(p0*PI);
    a.y+=.27f+puff*(.35f+1.06f*rand01(j+159));
    vapor(a,1.25f+2.58f*p0,0xe0bd80,f->wind*puff*.35f);
   }
  }
 }
 loop(i,f->aboard){
  Drop *b=f->crew+i;
  if(b->state!=1)continue;
  float t=b->t,p=zdist(b->feet);
  if(p<1.46f||absf(dot(right,sub(b->feet,cam)))>CX*p/F+1.84f)continue;
  V sandbar=ground(b->feet);
  float gap=max(0,b->feet.y-sandbar.y);
  shadow(sandbar,.5f+.12f*gap,.66f+.14f*gap,b->yaw,.57f*ramp(17,0,gap));
  Frame a=orient(b->feet,b->yaw+sn(5*t+b->seed)*.33f*(1-t),1+.111f*sn(t*PI));
  tilt(&a,.099f*sn(b->seed+t*5),.153f*sn(b->seed+t*4)*sn(t*PI));
  pose(a,HARKONNEN,0,0,b->seed,1,b->brake,0);
  if(gap<3)loop(j,7){
   V q=ground(along(sandbar,dir(TAU*j/7.f),.41f+gap*.26f));
   vapor(lift(q,.16f),.49f,0xf0d180,.32f*ramp(3,.11f,gap));
  }
 }
 brush=keep;
}

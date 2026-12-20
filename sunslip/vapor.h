// Resolve the length of the projected jet in nozzle space. Rasterise
// luminous gas across the bent axis in one pass so shock cells merge.
static void plume(int j){
 Racer*r=&team[j];
 Frame f=pose(behind(r,0));
 V a=at(f,0,0,-2.798f);
 P p=project(a);
 if(p.z<.004f||p.z>.19f||p.x<-W*.5f||p.x>W*1.5f)return;
 float now=fl(clockT*32)*.03125f+2.5f*j,m=r->thrust;
 float size=(5.15f+m*2.35f+.53f*r->charge+.26f*sn(43*now))*(j?.84f:1);
 V e=at(f,-r->steer*.48f,.27f,-2.8f-size);
 P q=project(e);if(q.z<0)return;
 float dx=q.x-p.x,dy=q.y-p.y,length=root(dx*dx+dy*dy);
 if(length<1.1f){ball(p,.39f*p.z*focus,.38f*p.z*focus,0xc1ffff,0x1b84ff,.6f);return;}
 dx/=length;dy/=length;
 float stride=length/max(1,fl(length*2.08f));
 float radius=focus*p.z*.39f;
 for(float u=-radius;u<length;u+=stride){
  float t=sat(u/length),iz=mix(p.z,q.z,t);
  float phase=t*15-36*now;
  float bend=t*t*(.085f*sn(phase)+.058f*sn(phase*1.56f+.7f))+.029f*t*sn(phase-2);
  float offset=bend*focus*iz;
  float width=(.393f+.17f*sn(t*PI)+.084f*m)*(1-t*t)*focus*iz;
  if(u<0)width=radius*root(sat(1-sq(u/radius)));
  float sx=p.x+dx*u-dy*offset,sy=p.y+dy*u+dx*offset;
  float shock=.06f*sn(t*22-11*now);
  for(int s=-1;s<=1;s+=2){
   float curl=sn(phase+s*1.8f)+.56f*sn(t*52-56*now+s*2.41f);
   float r=width*(1+curl*(.043f+t*.13f));
   for(float k=0;k<=r*1.1f;k+=.66f){
    float b=k/max(.0001f,r);
    float z=iz*(1+width/focus*root(sat(1-b*b)));
    U c=b<(.73f-.71f*t*t+shock+.09f*curl)&&t<.818f+curl*.07f?0xfffff9:
      b<.84f-.68f*t*t+shock?0x8dfaff:b<.928f-.29f*t?0x23ceff:b<1?0x157eff:0x244af7;
    paint(ri(sx-dy*k*s),ri(sy+dx*k*s),z,c);
   }
  }
 }
 loop(i,j?7:37){
  float t=rand01(i*213u)+now*1.82f;t-=fl(t);
  float angle0=rand01(i*17+41)*TAU;
  float radius0=.48f+.56f*rand01(i*43)*t;
  float x=radius0*sn(angle0)-.47f*r->steer*t*t,y=radius0*cs(angle0)+.26f*t;
  float z=-3.15f-t*size*.91f;
  V start=at(f,x,y,z),end=at(f,x*.83f,y*.92f,z+.19f+.59f*rand01(i*5));
  line(project(start),project(end),i%4?0x67ecff:0xffffff,inkWidth*(i%3?.94f:1.74f),sn(PI*t));
 }
}
static void wake(int j){
 Racer*r=&team[j];
 if(j&&absf(r->p.z-cam.z)>148)return;
 V p=r->p;
 V a=ground(p.x+1.22f,p.z-.54f);
 P drop=project(a);
 if(drop.z>0){
  Frame craft=pose(behind(r,0));
  // Project the nose, swept wing, nacelle and tail onto the actual slope.
  const float edge[][2]={{0,4.18f},{.55f,2.41f},{.53f,1.5f},{.7f,.65f},{3.25f,-1.3f},
   {3.19f,-1.76f},{2.31f,-1.79f},{2.21f,-2.04f},{2.09f,-1.79f},{.7f,-1.22f},{.68f,-2.78f},{0,-2.82f}};
  V mid=a;mid.y+=.15f;
  for(int pass=0;pass<2;pass++){
   U shade=blend(soil,0x222035,pass?.57f:.32f);
   for(int s=-1;s<=1;s+=2){
    V last;
    loop(i,COUNT(edge)){
     if(i>=4&&i<=8&&(r->broken&(s<0?1:2)))continue;
     V b=at(craft,edge[i][0]*s,i>=4&&i<=8?-.54f:0,edge[i][1]);
     b=along(b,v(.65f,0,-.29f),b.y-a.y);
     if(pass)b=between(b,a,.113f);
     b.y=terrain(b.x,b.z)+.094f+.05f*pass;
     if(i)fill(project(mid),project(last),project(b),shade);
     last=b;
    }
   }
  }
 }
 if(j&&r->p.z<ship.p.z-1)return;
}
static void streaks(void){
 float heat0=ship.thrust+kick*.51f;
 if(calm||heat0<=.02f)return;
 loop(i,87){
  float v0=18+rand01(i*45)*55;
  float t=elapsed*v0*.15f+rand01(i*87);
  t-=fl(t);
  float x=signedRand(i*555+43),y=signedRand(i*2+23);
  if(sq(x)+sq(y)<.36f)continue;
  float s=.56f+t*.65f;
  float u=(x*cx),b=(y*cy);
  float len0=.075f+.11f*rand01(i*87);
  line((P){cx+u*s,hz+b*s,.63f},(P){cx+u*(s+len0),hz+b*(s+len0),.63f},0xfff8d3,inkWidth*.73f,heat0*.67f*sn(t*PI));
 }
}
static void wreckage(void){
 dark=0x171624;metal=0x9daabe;glint=0xf8f3ec;blue=0x3d4b6d;
 alloy=0x685c74;glass=0x222b39;trim=0xe22336;
 hair=1;low=0;
 loop(i,COUNT(debris)){
  Part*d=&debris[i];
  if(d->life<=d->age)continue;
  P q=project(d->p);if(q.z<.004f||q.z>1)continue;
  float t=d->age/d->life,r=d->r;
  if(d->type==SPARK){
   P b=project(along(d->p,d->v,-.024f));
   line(q,b,0xff6526,inkWidth*2.3f,1-t);
   line(q,b,0xffffbc,inkWidth*.91f,1-t);continue;
  }
  if(d->type==FLASH||d->type==SMOKE){
   float rad=r*(.32f+1.36f*ramp(0,.53f,t))*ramp(1,.49f,t);
   int fire=d->type==FLASH;
   loop(k,fire?5:6){
    V o=add(d->p,mul(v(signedRand(d->id+3*k),signedRand(d->id+3*k+1),signedRand(d->id+3*k+2)),rad*.71f));
    nimbus(o,rad*(.33f+.39f*rand01(d->id+k)),1,1,fire?.89f-.5f*t:ramp(.28f,0,t)*.68f-1.09f*t);
   }
   if(fire&&t<.76f){
    V u=norm(v(signedRand(d->id),signedRand(d->id+5),-.65f));
    V end=along(d->p,u,2.7f+3.1f*t);
    line(project(d->p),project(end),0xff7b22,inkWidth*2.9f,1-t);
    line(project(d->p),project(end),0xffffa0,inkWidth*1.26f,1-t);
   }
   continue;
  }
  Frame f=pose((Crumb){d->p,d->angles.x,d->angles.y,d->angles.z});
  if(d->type==PETAL||d->type==CRYSTAL){
   int leaf=d->type==PETAL;
   r*=ramp(1,.68f,t);
   V tip=at(f,0,1.8f*r,0),stem=at(f,0,-r,0);
   V l=at(f,-.55f*r,.34f*r,0),b=at(f,.49f*r,.47f*r,0),fold=at(f,0,.17f*r,.35f*r);
   quad(stem,l,tip,fold,leaf?0xf88040:0x42b4b8);
   quad(stem,fold,tip,b,leaf?0xffda65:0xc0fff5);
   seam(l,tip,dark,.74f);seam(stem,b,dark,.68f);
   continue;
  }
  if(d->type==PORT||d->type==STARBOARD){
   int s=d->type==PORT?-1:1;
   bay(move(f,-1.65f*s,.36f,1.16f),s,0);
  }else if(d->type==TURBINE){
   band(f,-1.15f,.81f,.72f,.61f,.98f,alloy,19);
   band(f,-1.3f,-1.15f,.68f,.74f,1,glint,3);
   band(f,-1.32f,-1.31f,.68f,.01f,1,blue,13);
   band(f,.81f,.96f,.61f,.05f,1,dark,9);
  }else if(d->type==BEAK){
   band(f,-1,0,.52f,.53f,1,alloy,3);
   band(f,0,1.32f,.53f,.02f,1,glint,3);
  }else{
   int rock=d->type==ROCK;
   U base=rock?0xe4d9d5:(i%4==1?trim:metal);
   V a=at(f,-r,0,0),b=at(f,r,r*.31f,0),c=at(f,-.42f*r,r,.3f*r),e=at(f,0,0,r);
   quad(a,b,c,c,base);quad(b,c,e,e,blend(base,dark,.35f));quad(a,c,e,e,glint);quad(a,b,e,e,rock?0x8a5663:blue);
   seam(a,c,dark,.82f);seam(a,b,dark,.67f);seam(b,e,dark,.73f);
  }
  if(d->p.y-terrain(d->p.x,d->p.z)<7){
   V v0=ground(d->p.x+.37f,d->p.z);v0.y+=.06f;
   P p=project(v0);ball(p,r*focus*q.z,r*focus*q.z*.28f,0x712338,0,0);
  }
 }
}
static void racers(void){
 int count=state()==TITLE?1:N;
 loop(j,count){
  if(team[j].dead)continue;
  P p=project(team[j].p);
  if(j&&(p.z<.002f||p.z>.12f||(team[j].p.z<ship.p.z-1&&absf(p.x-cx)<focus*p.z*5.3f)))continue;
  wake(j);vessel(j);plume(j);
 }
 wreckage();
 if(!ship.dead)streaks();
}

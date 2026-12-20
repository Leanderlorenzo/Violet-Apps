// The tail is carried below the dune, including during a catch or a dive.
// A transported frame avoids the twist that a world-up cross product creates
// when the burrower points straight up.
#define JOINTS 94
static V body[JOINTS+1];
static float hideScale(int j,float a,int i){
 return 1+.024f*sine(3*a+i*.072f)+.016f*cs(11*a+i*.16f)+.014f*cs(a*21+.12f*i)+.014f*(randf(328*j+71*(i/4))-.5f);
}
static void shell(int length,float radius,float open){
 Sample old[65],now[65],mouth[65];
 S shadeLast[29],shadeNow[29];int shadeReady=0;
 V X=v(1,0,0),Y=up,dir=v(0,0,-1),axis=X;
 int n=mode==TITLE?52:56;
 // The upper 15 rings also supply the rider's boot contacts.
 if(beast.state!=RIDE&&mode!=TITLE&&F<430)n=40;
 float bore=0;
 for(int i=0;i<length;i++){
  V p=body[i];
  float z=depthOf(p);
  V f=unit(sub(body[i?i-1:0],body[i+1]));
  if(!i){
   axis=unit(cross(f,up));
   if(dot(axis,axis)<.1f)axis=v(1,0,0);
  }else{
   bore+=len(dist(p,body[i-1]),p.y-body[i-1].y);
   axis=unit(sub(axis,mul(f,dot(axis,f))));
  }
  V x=axis,y=unit(cross(x,f));
  if(!i){X=x;Y=y;dir=f;}
  // Each plate rides a broad swell with an undercut just behind it.
  float band=i*.25f;
  float ring=i%4==1?1.087f:i%4==2?1.019f:i%4==3?.978f:.949f;
  float w=radius*ring*(1-.079f*ss(5,26,bore)+.022f*sine(.4f*bore-time*2.3f));
  if(!i)w=radius;
  int away=p.y<field(p.x,p.z)-radius*1.85f;
  if(i>0&&away&&body[i-1].y<field(body[i-1].x,body[i-1].z)-radius*1.85f){
   // Never join a hidden run to a visible point with a long chord.
   if(i+1<length&&body[i+1].y<field(body[i+1].x,body[i+1].z)-radius*1.85f){shadeReady=0;continue;}
  }
  for(int j=0;j<=n;j++){
   float a=(j%n)*TAU/n;
   V normal=add(mul(x,cs(a)),mul(y,sine(a)));
   float ribs=hideScale(j%n,a,i);
   V e=add(p,mul(normal,w*ribs));
   e=add(e,mul(f,radius*(.025f*sine(5*a+i*.19f)+.019f*cs(12*a+i*.32f))));
   if(beast.state==RIDE&&i<N(shoulder))shoulder[i][j]=e;
   // Project a coarser section of the same moving shell into the lee.
   // Underground portions end at the plane of the local dune.
   if(!(j&1)&&!away){
    throwingShade=1;
    V tip=e;tip.y=maxf(tip.y,field(e.x,e.z));
    shadeNow[j/2]=project(tip);
    if(j&&shadeReady)quad(shadeLast[j/2-1],shadeLast[j/2],shadeNow[j/2],shadeNow[j/2-1],pen);
    throwingShade=0;
   }
   float l=normal.x*.74f+normal.y*.63f+normal.z*.33f;
   float rim=ss(.53f,.015f,absf(dot(normal,unit(sub(cam,e)))));
   float edge=(i%4==1?22:i%4==2?0:i%4==3?-6:-16);
   float key=24+43*ss(-.07f,.83f,l)+10*l+1.02f*edge;
   key+=rim*(9+40*ss(-.13f,.41f,l));
   key+=8*(randf((j%n)*511+i*35)-.5f);
   if(i==0)key=38+63*ss(-.4f,.82f,l);
   now[j]=sample3(e,a*radius,band,key);
   if(!i)mouth[j]=now[j];
   if(j&&i&&z>-radius*1.3f&&!(away&&body[i-1].y<field(body[i-1].x,body[i-1].z)-radius*1.85f)){
    skin(old[j-1],old[j],now[j],now[j-1],PLATE);
    // Broken mineral spines, bright only where the edge catches light.
    if(i%4==1&&randf(j+i*533)>.43f){
     V tip=add(e,sub(mul(normal,radius*.056f),mul(f,radius*.16f)));
     U c=haze(scaleInk[(int)clamp((key+9)*.125f,1,15)],z);
     tri(now[j-1].p,now[j].p,project(tip),c);
    }
   }
  }
  shadeReady=!away;
  if(shadeReady)for(int j=0;j<=n/2;j++)shadeLast[j]=shadeNow[j];
  for(int j=0;j<=n;j++)old[j]=now[j];
 }
 V p=body[0];
 float z=depthOf(p);
 if(z<.5f)return;
 // A recessed, scalloped lip. The outermost ring is shared with the hide,
 // so no slivers of sky can show between the throat and the shell.
 V throat=sub(p,mul(dir,radius*1.08f));
 for(int k=0;k<5;k++){
  for(int j=0;j<=n;j++){
   float a=(j%n)*TAU/n;
   V u=add(mul(X,cs(a)),mul(Y,sine(a)));
   float lip=.055f*cs(5*a)+.026f*sine(13*a)+.019f*cs(17*a);
   float depth[]={.106f,.149f,.041f,-.43f,-1.08f};
   float span[]={.939f,.863f,.808f,.682f,.32f};
   float shine[]={68,46,25,12,5};
   float rad=span[k]*(1+.034f*cs(3*a)+.02f*cs(7*a))*mix(1,open,ss(0,2,k));
   V q=add(add(p,mul(dir,radius*(depth[k]+lip))),mul(u,radius*rad));
   float light=shine[k]+(u.x*28+u.y*23+randf(j%n)*26)*(1-.22f*k);
   now[j]=sample3(q,a*radius,(k+1)*.21f,light);
   if(j){
    skin(mouth[j-1],mouth[j],now[j],now[j-1],k<2?PLATE:INNER);
    if(k==4)tri(now[j-1].p,now[j].p,project(throat),haze(0x03070b,z));
   }
  }
  for(int j=0;j<=n;j++)mouth[j]=now[j];
 }
 for(int j=3;j>=0;j--)for(int i=0;i<n*3;i++){
  float a=TAU*(i+.31f*j)/(n*3);
  V u=add(mul(X,cs(a)),mul(Y,sine(a))),ortho=cross(u,dir);
  float uneven=randf(479*j+i);
  float fold=1+.034f*cs(3*a)+.02f*cs(7*a);
  V q=add(p,mul(dir,radius*(.108f-.212f*j+.055f*cs(a*5)+.024f*sine(13*a))));
  V s=add(q,mul(u,radius*(.845f-.063f*j)*open*fold));
  V e=add(add(q,mul(u,radius*(.542f-.065f*j+.229f*uneven)*open)),mul(dir,radius*(.112f+.02f*uneven)));
  e=add(e,mul(ortho,.041f*radius*sine(i*34)));
  V bend=add(lerp(s,e,.55f),mul(dir,radius*.047f));
  S a0=project(s),a1=project(add(s,mul(ortho,radius*.023f))),b=project(e),m=project(bend);
  U color=haze(tint(rock[30],sand[124],(.36f+.64f*randf(i+923*j))*(1-j*.29f)),z);
  tri(a0,a1,m,color);tri(a1,m,b,color);
  if((!j&&i%2==0)||i%3==1)streak(m,b,color,1);
  if(j==0&&i%3==0)streak(a0,m,haze(rock[67],z),1);
 }
}
// Loose banks break into clumps, then throw fans of individual grains.
// A vent stays anchored to one patch of sand throughout each spurt.
static void puff(V,float,float,float,float,U);
static void vent(V p,float power,float radius,U id,float age){
 float breeze=airX*.078f;
 float u=fract(age*1.74f+randf(id));
 V q=p;
 q.x+=breeze*u*u*.67f;
 q.y+=radius*(.018f+.37f*u);
 float billow=ss(0,.19f,u)*ss(1,.57f,u)*power;
 float size=radius*(.38f+.58f*u);
 puff(q,size,.47f,billow,72,id);
 q.x+=radius*(randf(id+1)-.5f);q.z+=.29f*radius;
 q.y+=radius*(.05f+.19f*u);
 puff(q,.64f*size,.67f,.71f*billow,58,id+67);
 // Each eruption has its own slant. Follow individual clods through
 // the arc so the largest grains break clear of the dust, then fall.
 float slant=TAU*randf(id+7);
 float vx=cs(slant),vz=sine(slant);
 for(int n=0;n<20;n++){
  U i=hash(23*id+n);
  float t=fract(age*(1.34f+.68f*randf(i))+randf(i+2));
  float lift=power*radius*(.69f+2.66f*randf(i+13));
  float h=t*(1-t)*4*lift;
  float a=TAU*randf(i+34),r=t*radius*(.59f+1.72f*randf(i+7));
  V e=add(p,v(r*(vx+.63f*cs(a))+breeze*t*t,.03f+h,r*(vz+.63f*sine(a))));
  if(t>.46f)e.y+=ss(.46f,1,t)*(contactHeight(e.x,e.z)-p.y-.062f);
  S s=project(e);if(s.z<.5f)continue;
  U c=haze(n%4?tint(pen,sandLee,.14f+.53f*randf(i+58)):dustHue,s.z);
  float w=radius*(.026f+.069f*randf(i+26))*ss(.97f,.56f,t);
  if(n%5==2&&F*w/s.z>.58f){
   V dir=v(cs(a+15*t)*w,1.28f*sine(a+15*t)*w,-sine(a+15*t)*w);
   V perp=v(-dir.y*ca,dir.x*ca-dir.z*sa,dir.y*sa);
   S a0=project(add(e,dir)),a1=project(sub(e,dir));
   tri(a0,project(add(e,perp)),a1,c);
   tri(a1,project(sub(e,mul(perp,.81f))),a0,haze(sand[104],s.z));
  }else{
   dotP(s.x,s.y,s.z,c);
   if(n%4==1&&F/s.z>12){
    V tail=sub(e,mul(v(radius*vx,4*(1-2*t)*lift,radius*vz),.042f));
    streak(s,project(tail),c,1);
   }
  }
 }
}
static void strikeWake(void){
 float t=ruptureTime(),age=t+warningSpan;
 float onset=ss(0,.13f,age)*ss(.173f,.02f,t);
 float force=ss(-maxf(warningSpan,.001f),.04f,t);
 for(int j=0;j<23;j++){
  U id=hash(j+routeSeed*53+region*97);
  float a=TAU*(j+.7f*randf(id))/23;
  float r=hitRadius-.4f+.24f*randf(id+2);
  V p=v(impact.x+cs(a)*r,0,impact.z+sine(a)*r);
  p.y=contactHeight(p.x,p.z);
  float shear=ss(.28f,.69f,noise(p.x*.84f,p.z*.84f));
  float gust=ss(.2f,.82f,.5f+.5f*cs(age*9+TAU*randf(id+3)));
  float power=onset*shear*(.29f+.71f*gust);
  if(power>.04f)vent(p,power,.24f+.34f*force+.13f*randf(id+12),id,age);
 }
 for(int j=0;j<9;j++){
  float a=TAU*j/9;
  float r=randf(j+944)*1.8f;
  V p=v(impact.x+r*cs(a),0,impact.z+r*sine(a));
  p.y=contactHeight(p.x,p.z);
  float power=onset*(.64f+.36f*force);
  if(power>.02f)vent(p,power,.47f+.54f*force+.11f*randf(j+13),578+j,age);
 }
}
static void tracks(void){
 for(int i=0;i<N(prints)&&i<nprint;i++){
  Mark a=prints[i];if(!visible(a.p,.3f)||time-a.phase>22)continue;
  float f=ss(22,11,time-a.phase);
  V x=v(a.side*.064f,0,-a.speed*.064f),z=v(a.speed*.139f,0,a.side*.139f);
  V p=a.p;p.y=contactHeight(p.x,p.z)+.017f;
  // Shape the heel, arch and toe separately. At phone portrait angles
  // the trailing footfalls pass very close to the bottom of the lens.
  if(depthOf(p)<.42f)continue;
  const float width[]={.39f,.82f,.84f,.52f,.79f,1,.88f,.35f};
  V left={0},rightEdge={0};
  for(int j=0;j<8;j++){
   V q=add(p,mul(z,j*(2.f/7)-1));
   q.y=contactHeight(q.x,q.z)+.017f;
   V a0=sub(q,mul(x,width[j])),b0=add(q,mul(x,width[j]));
   if(j){
    U c=tint(sand[63],sand[j==7?79:j==4?48:j==1?43:31],f);
    face(left,rightEdge,b0,a0,c);
   }
   left=a0;rightEdge=b0;
  }
 }
 if(life>0){
  V post=lure;post.y=contactHeight(post.x,post.z);
  device(post,ss(.49f,.77f,beat));
 }
 if(breakingSand())strikeWake();
}
// The arc follows the terrain where it re-enters. Past either end the
// spine continues down at full diameter, far below the lowest local sand.
static V erupt(float t){
 float distance=t*8.76f*(t<0?.36f:1.f);
 V p=add(impact,mul(strikeDir,distance));
 float floor=field(p.x,p.z),start=field(impact.x,impact.z);

 float h=1.25f+7.16f*sine(t*1.67f)-t*.76f;
 if(t<0)h=1.25f+12*t;
 if(t>1.72f)h=1.92f-(t-1.72f)*13;
 p.y=mix(start,floor,ss(.63f,2.03f,t))+h;
 p.y=minf(p.y,floor+mix(15,-8,ss(1.82f,2.89f,t)));
 if(t<-.52f)p.y=minf(p.y,floor-9*ss(-.52f,-1.33f,t));
 return p;
}
static V breachAxis(void){
 float side=absf(impact.x-hero.p.x)<1.12f&&orbitSide!=0?orbitSide:impact.x>hero.p.x?1:-1;
 // For a strike behind the runner, keep the head in profile as the
 // camera moves out to the side of the wake.
 float rear=ss(1,9,hero.p.z-impact.z);
 float width=mix(.79f,.143f,rear);
 return v(side*width,0,-root(1-width*width));
}
static void bury(int n,float radius){
 // The last few rings are always covered, even when the slope below a
 // trailing ride is steeper than the slope under the head.
 for(int j=n-17;j<=n;j++){
  V *p=body+j;
  float below=field(p->x,p->z)-3.6f*radius;
  p->y=mix(p->y,minf(p->y,below),ss(n-17,n-1,j));
 }
}
// Fans break along both banks where the body parts the surface.
static void spray(V p,float radius,float strength,int amount){
 if(strength<=0||!visible(p,radius*2.8f))return;
 for(int i=0;i<amount;i++){
  float u=randf(i+127),a=randf(i*374)*TAU;
  float k=fract(time*(.51f+randf(47+i)*.79f)+u*5);
  float r=radius*(.72f+k*(.57f+.89f*randf(i+409)));
  V g=land(p.x+cs(a)*r-k*k*2,p.z+sine(a)*r);
  g.y+=.076f+strength*(.22f+randf(i+897)*3.6f)*4*k*(1-k);
  S s=project(g);
  if(s.z<1)continue;
  U c=haze(sand[(int)(44+80*randf(i+31))],s.z);
  dotP(s.x,s.y,s.z,c);
  if(i%5==0&&F/s.z>8)dotP(s.x+1,s.y,s.z,c);
 }
}
// Lobed sand clouds, rendered from the front intersection of overlapping
// volumes. Merge their interiors, keep a fine outer edge against the dune.
static void puff(V p,float size,float lift,float amount,float key,U id){
 if(amount<.022f)return;
 size*=ss(.016f,.3f,amount);
 // Keep the near bank of lifted sand low in the player's sightline.
 if(knocked||stagger>.1f||beast.state==BREACH){
  V q=sub(p,cam),axis=unit(sub(add(hero.p,v(0,.47f+footLift,0)),cam));
  float radius=root(dot(q,q)-SQ(dot(q,axis)));
  if(depthOf(p)<depthOf(hero.p)+size)size*=ss(.48f,1.06f+size,radius);
 }
 S s=project(p);
 if(s.z<size+.45f)return;
 float w=F*size/s.z,h=w*lift;
 if(w<1||s.x+w<0||s.x-w>=W||s.y+h<0||s.y-h>=H)return;
 float rx=1/w,ry=1/h;
 // Low dust carries the lee colour. The taller plume at the
 // breaking point is high enough to catch direct sunlight.
 float high=ss(.17f,1.08f,size);
 float bounce=.21f+.26f*ss(88,33,key)+.078f*randf(id);
 // Following a runner down the lee side, the wake falls under
 // the same crest shadow as the sand at its feet.
 int ix=clamp(p.x+OX,1,MX-2),iz=clamp(p.z+OZ,1,MZ-2);
 int pos=ix+MX*iz;
 float shelter=ss(-.28f,.35f,elev[pos+1]-elev[pos-1]+.6f*(elev[pos+MX]-elev[pos-MX]));
 U bank=tint(sand[110],sand[56],bounce+.35f*shelter*(1-high));
 U cloud=tint(bank,dustHue,high*.63f);
 U c=haze(cloud,s.z);
 float tilt=(randf(id+45)-.5f)*.58f;
 for(int y=maxf(0,fl(s.y-h));y<minf(H,s.y+h);y++){
  float v=(y+.5f-s.y)*ry;
  float along=1-v*v;
  for(int x=maxf(0,fl(s.x-w));x<minf(W,s.x+w);x++){
   float u=(x+.5f-s.x)*rx;
   float chord=along-u*u+v*u*tilt-.127f*v*v-.123f*u*u;
   chord+=.14f*v*(3*u*u-v*v)*(1.f-.5f*u);
   if(chord<=0)continue;
   int k=x+W*y;
   float dz=s.z-size*root(chord);
   if(dep[k]>dz){pix[k]=c;dep[k]=dz;kind[k]=DUST;}
  }
 }
}
static void fountains(V p,float radius,float strength){
 if(strength<.06f||depthOf(p)<3)return;
 for(int i=0;i<42;i++){
  float a=TAU*(i+randf(i*697+13)*.39f)/42;
  float drift=fract(time*(.51f+.43f*randf(i+4))+randf(78+i));
  float width=radius*(.65f+.88f*drift+.16f*randf(i+97));
  V q=land(p.x+width*cs(a)+drift*drift*airX*.141f,p.z+width*sine(a));
  float height=strength*drift*(.32f+randf(i+9)*1.36f);
  float pressure=strength*ss(0,.27f,drift)*ss(1,.54f,drift);
  float size=(.66f+drift*.73f)*(.5f+randf(i+21)*.59f);
  q.y+=height;
  puff(q,size,.64f+randf(i+916)*.39f,.58f*pressure,65+31*cs(a),i);
  V tip=add(q,v(size*.48f*cs(a),size*.41f,size*.48f*sine(a)));
  puff(tip,.59f*size,.98f,.45f*pressure,74,i+135);
  q.y-=height*.88f;
  puff(q,1.52f*size,.39f,.86f*pressure,44,i+335);
 }
}
static void spindrift(void){
 // Sample the articulated spine in pairs. Adjacent samples overlap,
 // carrying a single contour from the crest to the broken tail.
 if(beast.state==RIDE||(beast.state==SINK&&retreat==2)){
  float fade=beast.state==SINK?ss(.72f,0,beast.age):1;
  float phase=rideSpeed*time/.66f;
  for(int side=-1;side<=1;side+=2){
   for(int j=0;j<48;j++){
    float trail=(j+fract(phase))*.66f;
    U k=hash(j-(int)fl(phase)+67*side);
    float u=trail/31.6f;
    float strength=fade*ss(0,.11f,u)*ss(1,.71f,u)*ss(.17f+1.73f*u,.84f+1.73f*u,beast.state==RIDE?beast.age:5);
    if(strength<.02f)continue;
    float rib=3+trail/.566f;
    int idx=(int)rib;
    V along=unit(sub(spine[idx-2],spine[idx+2]));
    V p=lerp(spine[idx],spine[idx+1],fract(rib));
    float spread=side*(3.07f+3.2f*u+.28f*randf(k+45));
    p=add(p,mul(right(along),spread));
    p=land(p.x,p.z);p.y+=.21f+.5f*u;
    float r=.56f+1.42f*u+.39f*randf(k+2);
    puff(p,r,.63f+.22f*randf(k),strength,56,k);
    p.y+=r*(.33f+.27f*randf(k+1));
    p.x+=.34f*r*side;
    puff(p,r*.69f,.69f+.44f*randf(k+97),strength*.64f,81,k+42);
   }
  }
 }
 // Keep the sand thrown up by each stride alive even after stopping.
 // Interleave low eddies between the marks along the runner's own path.
 V front=hero.p;
 float elapsed=0;
 for(int j=0;j<minf(12,nprint);j++){
  Mark m=prints[(nprint-1-j)%N(prints)];
  float age=time-m.phase;
  if(elapsed>1.68f)break;
  float reach=dist(front,m.p);
  int connected=reach<2.48f&&(j||(!release&&beast.state!=RIDE&&hero.moving>.15f));
  int count=connected?1+(int)(reach*7):1;
  for(int n=1;n<=count;n++){
   float f=(float)n/count,t=mix(elapsed,age,f);
   U k=hash((nprint-1-j)*61+count-n);
   float life=.19f+.87f*m.kick;
   float power=ss(.0f,.12f,t)*ss(life,.44f*life,t)*m.kick*ss(.22f,.79f,m.kick);
   if(power<.035f)continue;
   V p=lerp(front,m.p,f);
   p.x+=t*(.072f*airX+.107f*cs(9*t+k%7));
   p.z+=.075f*t*sine(6*t+k%13);
   float r=(.04f+.121f*ss(0,.55f,t)+.046f*randf(k+124))*(.28f+.78f*m.kick);
   p.y=contactHeight(p.x,p.z)+.038f+t*(.032f+.064f*randf(k+84));
   puff(p,r,.56f+randf(k+72)*.4f,power,68,k);
   if(k%3==1){
    p.y+=r*.65f;
    p.x+=r*.54f*(k%2?1:-1);
    puff(p,r*.57f,1,power*.62f,85,k+128);
   }
  }
  front=m.p;elapsed=age;
 }
}
static void worm(void){
 Worm b=beast;
 float intro=time-bootTime;
 if(mode==TITLE||((mode==WALK||mode==PAUSE)&&region==0&&intro<1.25f&&b.state==REST)){
  float t=.66f*sine(.58f*time);
  float dive=mode==TITLE?0:ss(0,1.23f,intro);
  for(int i=0;i<=JOINTS;i++){
   float f=i*(1.f/45);
   V p=v(12.69f-7.66f*portraitMix()+22.5f*f+5.27f*f*f-1.24f*t,7.45f+.78f*t+4.72f*sine(3.56f*f)-7.6f*f*f,30+24*f+2.3f*sine(f*5.11f));
   p.x-=dive*3.37f;p.z-=dive*6;
   p.y-=dive*(19+3*cs(f*5));
   body[i]=p;
  }
  bury(JOINTS,4.05f);
  shell(JOINTS,4.05f,.977f-.15f*dive);
  int end=3;
  while(end<JOINTS&&body[end].y>field(body[end].x,body[end].z))end++;
  fountains(body[end],4.36f,1.19f*(1-dive));
  spray(body[end],4.56f,1.22f*(1-dive),1180);
  if(dive>0)fountains(body[0],4.15f,ss(.1f,.38f,dive)*ss(1,.6f,dive));
 }else if(b.state==RIDE||(b.state==SINK&&retreat==2)){
  for(int j=0;j<=JOINTS;j++){
   V p=seat(j);
   if(b.state==SINK){
    p=add(p,mul(b.dir,b.age*15));
    p.y-=ss(0,1.02f,b.age)*(13+maxf(0,p.y-field(p.x,p.z)));
   }
   p.y-=12*ss(20,57,j);
   if(b.state==RIDE&&b.age<1.04f){
    V from=erupt(ridePhase+b.age*.77f-j*.046f);
    float lead=ss(0,1.04f,b.age);
    p=lerp(from,p,lead);
    // Carry a full turn through the camera-facing side. Interpolating
    // opposing tangents directly would collapse half the shoulder.
    float arc=sine(PI*lead);
    V crosswind=mul(right(strikeDir),strikeDir.x>0?-1:1);
    p=add(p,mul(crosswind,arc*clamp((j-6)*.55f,-4,11)));
    // Lift the shoulder first, letting the tail follow below the sand.
    p.y+=1.63f*arc*ss(25,7,j);
   }
   body[j]=p;
  }
  bury(JOINTS,3.31f);
  shell(JOINTS,3.31f,.92f);
  if(b.state==SINK){
   fountains(body[7],3.53f,ss(1,.34f,b.age));spray(body[7],3.36f,ss(.86f,.17f,b.age),680);
  }else if(b.age<.94f)fountains(impact,3.4f,ss(.94f,.15f,b.age));
  if(b.state==RIDE&&boarding>=.06f){
   int rib=6+(int)(ss(1.52f,2.36f,ridePhase)*18*boarding);
   V hook=add(body[rib],v(0,3.38f,0));
   for(int j=-1;j<=1;j+=2){
    V a=gloves[j>0],c=add(hook,v(j*.91f,0,0));
    V sag=lerp(a,c,.5f);sag.y-=.33f*boarding;
    streak(project(a),project(sag),cloth[LINEN][6],1);
    streak(project(sag),project(c),cloth[LEATHER][6],1);
   }
  }
 }else if((b.state>=BREACH&&!retreat)||(b.state==LOCK&&b.age>lockSpan-.38f)){
  float u=b.state==LOCK?b.age-lockSpan:b.state==BREACH?b.age:ridePhase+b.age*1.45f;
  if(mode==DEAD)u=minf(.607f,deadTime*.76f);
  if(b.state==LOCK)strikeDir=breachAxis();
  for(int j=0;j<=JOINTS;j++){
   float t=u-j*.046f;
   V p=erupt(t);
   if(mode==DEAD){
    p=add(impact,v(0,0,-t*10));
    p.y=field(impact.x,impact.z)+1.05f+2.47f*sine(maxf(-.45f,t)*3.6f)-13*ss(-.11f,-1.35f,t);
   }
   if(b.state==SINK){
    float bury=ss(.08f,1.12f,b.age);
    p.y-=bury*(11+maxf(0,p.y-field(p.x,p.z)));
   }
   body[j]=p;
  }
  float radius=mode==DEAD?4.9f:3.32f;
  bury(JOINTS,radius);
  shell(JOINTS,radius,1);
  if(mode!=DEAD){
   fountains(impact,3.72f,ss(-.18f,.27f,u)*ss(2.95f,1.61f,u));
   fountains(erupt(1.79f),3.55f,ss(1.21f,1.71f,u)*ss(3.31f,2.13f,u));
   spray(impact,3.42f,ss(-.22f,.21f,u)*ss(2.91f,1.22f,u),685);
   spray(erupt(1.79f),3.32f,ss(1.1f,1.77f,u)*ss(3.28f,1.99f,u),740);
  }
 }
 paint=CHIP;spindrift();
 for(int i=0;i<N(grit);i++)if(grit[i].t>0){
  Grain g=grit[i];S a=project(g.a);if(a.z<.22f)continue;
  float t=g.t/g.ttl;if((g.c==2&&t<.51f)||i%4!=0)continue;
  int w=clamp(g.size*t*F/a.z*.72f,1,g.c==2?2:3);
  U c=i%3?dustHue:pen;
  for(int j=0;j<w;j++)for(int k=0;k<w;k++)dotP(a.x+j,a.y+k,a.z,c);
 }
 // Airborne saltation. Following the camera in a wrapping volume keeps
 // individual grains continuous across long traversals.
 for(int i=0;i<315+localWind*800;i++){
  float x=fract(randf(i)+(blownX*(.4f+.2f*randf(i+89))-cam.x)/65)*65-32;
  float z=fract(randf(i+521)+(blownZ*.67f-cam.z)/53)*53;
  V a=land(cam.x+x,cam.z+z);
  a.y+=.11f+randf(i+4126)*(.4f+1.41f*ss(.66f,1,randf(i+73)))+.088f*wind;
  S q=project(a);
  if(q.z>1)dotP(q.x,q.y,q.z,randf(i+28)>.4f?sand[106]:sand[60]);
 }
}

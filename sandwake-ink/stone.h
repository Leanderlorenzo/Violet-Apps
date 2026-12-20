// Split columns and scree. Each site has its own stable
// random stream, independent of the order in which the camera visits it.
static int visible(V p,float radius){
 if(depthOf(p)<.8f)return 0;
 S a=project(p);float m=radius*F/a.z;
 return a.x>=-m&&a.x<W+m&&a.y<=H+2*m&&a.y>=-m*3;
}
// Cull only scenery that would lie between the camera and the walker.
static int inSightline(V p,float width,float margin){
 float u=depthOf(p)/depthOf(hero.p);
 if(u<0||depthOf(p)>depthOf(hero.p)+width)return 0;
 float sight=lateral(hero.p)*sat(u);
 return absf(sight-lateral(p))<width+.39f+margin*u;
}
// Vertical joints survive the whole height of a rock. Wind eats into
// alternate beds across the joints, leaving undercuts near the foot.
static void bluffRock(V base,float w,float h,U id,float z,float scale){
 int n=scale>17?19:scale>7?13:9;
 int levels=scale>20?16:scale>7?10:6;
 float rake=(randf(id+5)-.5f)*1.55f,turn=randf(id+217)*TAU;
 float shear=(randf(id+431)-.5f)*.72f;
 float breadth=.56f+.33f*randf(id+14);
 float cap=.16f+.44f*randf(id+95);
 float skew=randf(id+172);
 float strata=randf(id+64)*47;
 Sample old[21],now[21];
 V normal[21];
 float width[21],drop[21],lighting[21];
 for(int j=0;j<=n;j++){
  float a=TAU*(j%n)/n+turn;
  V norm=v(cs(a),0,sine(a));
  normal[j]=norm;
  float m=randf(id+97*(j%n));
  width[j]=.78f+.12f*cs(3*a)+.17f*m+.092f*cs(5*a+1.4f);
  drop[j]=.19f*rake*norm.x+.14f*(randf(id+571*(j%n))-.65f);
  float light=norm.x*.89f+norm.z*.58f;
  lighting[j]=15+68*ss(-.08f,.83f,light)+10*light+(m-.5f)*18;
 }
 for(int j=0;j<=levels;j++){
  float t=j/(float)levels;
  float taper=mix(1.12f,cap,ss(.04f,.93f,t));
  float bed=noise(t*h*1.61f,strata);
  float erosion=1+.21f*(bed-.5f)-.16f*ss(.82f,1,t);
  V p=add(base,v(w*rake*t,h*(j?t-.051f:-.59f),w*shear*t));
  for(int k=0;k<=n;k++){
   float joint=randf(id+(k%n)*331+j*54);
   float a=w*taper*width[k]*(erosion+.128f*(joint-.5f));
   V q=add(p,v(normal[k].x*a,h*t*drop[k]+.084f*w*(joint-.51f),normal[k].z*a*breadth));
   float l=lighting[k]*(.65f+.37f*t)+13*t+19*(bed-.5f)+11*(joint-.5f);
   if(j==levels)l+=24;
   now[k]=sample3(q,6.28f*w*k/n+skew*41,q.y+strata,l);
   if(k&&j){
    if(scale>5.3f)skin(old[k-1],old[k],now[k],now[k-1],BASALT);
    else quad(old[k-1].p,old[k].p,now[k].p,now[k-1].p,haze(rock[(int)clamp((l+now[k-1].l)*.5f,0,127)],z));
    if(j==levels){
     Sample tip=sample3(add(p,v(.12f*w,h*.031f,0)),now[k].u-.44f,now[k].v+.1f,101);
     skinTri(now[k-1],now[k],tip,BASALT);
    }
   }
  }
  for(int k=0;k<=n;k++)old[k]=now[k];
 }
}
static void crag(V base,float w,float h,U id,int major){
 if(!visible(base,maxf(w,h)))return;
 float z=depthOf(base);
 float scale=w*F/z;
 if(scale<.47f)return;
 if(h>.46f&&inSightline(base,w*1.31f,.72f))return;
 if(scale<2){S a=project(base);dotP(a.x,a.y-1,z-.02f,haze(rock[20],z));return;}
 if(major||scale>7){bluffRock(base,w,h,id,z,scale);return;}
 int n=6,levels=2;
 float j=randf(id),tilt=randf(id+3)-.5f;
 float r0=randf(id+7)*TAU;
 V prev[9],cur[9];
 for(int a=0;a<=levels;a++){
  float t=a/(float)levels;
  float bevel=a==levels?.58f:1;
  float c=.32f*t;
  float radius=w*(1-.64f*c)*bevel;
  for(int i=0;i<n;i++){
   float ang=r0+TAU*i/n;
   float k=radius*(.79f+.33f*randf(id+213*i));
   float y= h*(t*(1+.21f*cs(ang)*tilt+.07f*randf(id+103*i))-(a==0?.5f:.095f));
   cur[i]=add(base,v(w*tilt*t+k*cs(ang),y,k*sine(ang)*(.5f+.41f*j)));
  }
  cur[n]=cur[0];
  if(a){
   for(int i=0;i<n;i++){
    float angle=r0+TAU*(i+.5f)/n;
    float light=cs(angle)*.85f+sine(angle)*.54f;
    float sh=light>0?light*75:light*15;
    float bright=21+sh+24*t+randf(id+i*31+a*321)*15;
    bright+=20*(a-1);

    U color=haze(rock[(int)clamp(bright,4,123)],z);
    S p=project(prev[i]),q=project(prev[i+1]),m=project(cur[i+1]),u=project(cur[i]);
    tri(p,m,u,color);tri(p,q,m,tint(color,rock[8],.11f));
    if(a==levels){
     V tip=add(base,v(w*tilt,h*1.05f,0));
     tri(u,m,project(tip),haze(rock[(int)(72+30*randf(id+i))],z));
    }
   }
  }
  for(int i=0;i<=n;i++)prev[i]=cur[i];
 }
}
static void stones(void){

 for(int i=0;i<npillars;i++){
  Pillar k=pillars[i];V a=k.p;
  if(depthOf(a)<0||depthOf(a)>154)continue;
  if(k.h<4&&depthOf(a)>64&&i%3!=0)continue;
  if(depthOf(a)<depthOf(hero.p)&&absf(lateral(a))<k.w+.7f)continue;
  crag(land(a.x,a.z),k.w,k.h,k.id,1);
 }
 for(int j=1;j<=LAST;j++){
  V p=reef(j);if(p.z<cam.z-14||p.z>cam.z+128)continue;
  float side=(j<LAST&&reefs[j+1].x>p.x)?-1:1;
  V cairn=land(p.x+side*reefs[j].r*.64f,p.z+.81f);
  if(!inSightline(cairn,2.18f,.75f))
   for(int i=0;i<6;i++)crag(add(cairn,v(0,.575f*i,0)),1.55f-.18f*i,.89f,31*i+j,1);
 }
 // Spaced groups leave large quiet horizons between the stone shelves.
 for(int i=(int)fl((cam.z-4)/94);i<=(int)((cam.z+140)/94);i++){
  for(int q=0;q<2;q++){
   U id=hash(i*97+q*33);float x=(q?1:-1)*(69+randf(id)*44);
   for(int j=0;j<3;j++){
    float xx=x+10*(randf(id+j*7)-.5f),z=i*94+randf(id+8*j)*12;
    float h=(j?3:11)+randf(id+j*21)*(j?5:9);
    crag(land(xx,z),h*(.24f+.21f*randf(id+5*j)),h,id+j,1);
   }
  }
 }
 for(int j=0;j<isles;j++){
  V p=reef(j);float radius=reefs[j].r;
  if(p.z<cam.z-14||p.z>cam.z+64)continue;
  seed=hash(j*73+2991);
  for(int i=0;i<42;i++){
   float a=r()*TAU,rad=(.24f+1.21f*r())*radius;
   float x=p.x+cs(a)*rad,z=p.z+sine(a)*rad;
   float k=r(),n=r(),b=r(); U id=seed;
   if(depthOf(v(x,0,z))<.1f)continue;
   V u=land(x,z);
   float size=.028f+.24f*k*k*k;
   crag(u,size,size*(.26f+.53f*b),id,0);
  }
 }

}

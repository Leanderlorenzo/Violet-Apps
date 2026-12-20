// Red shale, bleached towers and the shadow of a violet escarpment.
static const U soil=0xd75965,sandLight=0xe47371,farSoil=0xb37581,haze=0xffc9b2;
static const float alpine=.87f;
static U weather(U a,U b,U c,U d){return a;}
// A sunlit satellite over the basin. The projected centre sits at
// astronomical distance. Roll and yaw move it with the sky, never the HUD.
static void satellite(void){
 float rise=ramp(2820,3840,cam.z);
 if(rise<=0)return;
 P p=project(add(cam,v(1910,1900+650*rise,10000)));
 if(p.z<=0)return;
 float radius=1390*focus*p.z;
 float t=.000012f*cam.z;
 int top=max(0,fl(p.y-radius)),bottom=min(H,ri(p.y+radius));
 int left=max(0,fl(p.x-radius)),right=min(W,ri(p.x+radius));
 for(int y=top;y<bottom;y++)for(int x=left;x<right;x++){
  float u=(x-p.x)/radius,h=(p.y-y)/radius;
  float q=1-u*u-h*h;
  if(q<=0)continue;
  float z=root(q),light=.65f*u+.42f*h+.58f*z;
  float s=u+z*t,l=h+.31f*u;
  float rock=noise(s*4,l*7)+.4f*noise(s*16,l*28)+.22f*noise(s*52,l*63);
  float shade=light+rock*.18f;
  U c=shade<-.15f?0xb47186:shade<.04f?0xe58186:shade<.43f?0xff8983:shade<.82f?0xffafa0:0xffc7a3;
  if(z<.18f)c=light>0?0xffe5bd:0x774660;
  int k=y*W+x;
  page[k]=blend(page[k],c,rise*sat(q*radius*.61f));
 }
}
static void sky(void){
 loop(y,H){
  U c=blend(0x53b3d1,0xbde3cb,ramp(-.31f*hz,hz,y));
  loop(x,W){int k=y*W+x;page[k]=c;depth[k]=0;}
 }
 satellite();
}
static void nimbus(V a,float radius,float aspect,int fire,float luminous){
 P p=project(a);if(p.z<0||p.z>1.f/(radius*1.28f))return;
 float rx=focus*radius*p.z,ry=rx*aspect;
 if(p.x+rx<0||p.x-rx>=W||p.y+ry<0||p.y-ry>=H||rx<1)return;
 float iz=p.z,rz=radius*iz*iz;
 int top=max(0,ri(p.y-ry)),bottom=min(H-1,ri(p.y+ry));
 U c0=fire?0x55263a:0xaa9dba,c1=fire?0xe15633:0xbcbccf,c2=fire?0xff952c:0xe2dfe4,c3=fire?0xffdec0:0xf5f2f4,c4=fire?0xfff5e3:0xfffffb;
 float light=sat(luminous);
 U white0=blend(0xdad7e2,0xffffff,light);
 c0=blend(c0,c2,light);c1=blend(c1,c3,light);c2=blend(c2,c4,light);
 for(int y=top;y<=bottom;y++){
  float b=(p.y-y)/ry;
  float clip0=max(0,1-b*b),r=rx*root(clip0);
  int l=max(0,ri(p.x-r)),hi=min(W-1,ri(p.x+r));
  for(int x=l;x<=hi;x++){
   int ix=y*W+x;
   float u=(x-p.x)/rx;
   float h=root(max(0,clip0-u*u));
   float z=iz+rz*h;
   if(depth[ix]>z)continue;
   float d=.26f*u+.54f*b+.22f*h+.44f*luminous;
   if(!fire)d+=.39f*b+.18f*h;
   float s=(h*h)*rx;
   U c=d<-.87f?c0:d<-.48f?c1:d<-.21f?c2:d<.36f?c3:c4;
   if(!fire){

    if(b<-.06f&&d<.14f)c=blend(c,white0,.40f);
    else c=blend(c,white0,.82f);
   }
   if(fire){
    float cool=ramp(-.07f,-.51f,luminous);
    if(cool>0)c=blend(c,d<-.19f?0x3a2337:d<.14f?0x654358:0xae7173,cool);
    if(s<1.36f*inkWidth)c=blend(0x503b46,c,.29f);
    else if(d<-.38f&&s<rx*.22f&&((x+y*2)%7==0))c=c0;
   }
   depth[ix]=z;page[ix]=c|0xff000000;
  }
 }
}

static void clouds(void){
 // Two cloud banks at very different radii. A cluster's fine tufts
 // share its air current. Light wraps from high on the right.
 loop(b,2){
  float interval=b?.50f:.62f;
  int i0=fl(yawCam/interval);
  for(int i=i0-2;i<i0+3;i++){
   U id=i*331u+b*19133;
   float t=i*interval+.16f*signedRand(id+15)+.025f*sn(.077f*elapsed+i);
   float dist=b?1640:2760;
   V p=along(cam,dir(t),dist);
   p.y+=(b?.013f:.123f)*dist+.065f*dist*rand01(id);
   loop(j,22){
    U w=id+j*421;
    float u=signedRand(w+1),h=(1-u*u);
    float r=(.014f+.058f*rand01(w+7)+h*.044f)*(b?.82f:1)*dist;
    V a=along(p,side(dir(t)),u*.329f*dist);
    a=along(a,dir(t),(.26f*rand01(w+5)-.12f)*dist);
    a.y+=dist*(h*((.09f+.056f*sn(4*i))*rand01(w+3))-.053f*rand01(w+6));
    nimbus(a,r,.87f,0,b?.05f:.44f);
   }
  }
 }
}
typedef struct {float y,z;U dye;} Bank;
static Bank roof[MAXW];
// Each vault has its own span, lean and cast shadow. The same centres
// are sampled by the strip renderer and the pillar geometry.
static float archZ(int i){return i*268.f+41*signedRand(1421u+i);}
static int hasShelf(float z){
 Reach a=reachAt(z);
 return narrows(z)>=.48f&&(a.strength<.28f||a.kind==STEPS);
}
static void land(void){
 loop(x,W){roof[x]=(Bank){H,1,soil};}
 // A polar strip is interpolated across short spans. Height and paint
 // share the same samples so hatching doesn't swim over the ridges.
 float prevZ=1;
 for(float z=1.8f;z<1850;z+=.195f+z*.058f){
  V mid=along(cam,look,z);
  int gap=z<20?24:z<130?14:z<520?8:5;
  float lastY=0,lum=0;
  float fog=ramp(120,1100,z),veil=ramp(730,3620,z);
  float f=focus/z;
  float vf=ramp(52,210,z);
  U base=blend(blend(soil,sandLight,vf*.76f),farSoil,fog);
  U lee=weather(0x69283c,0x105762,0x32402e,0x784c54);
  U lit=weather(0xff9c82,0x6bcdb2,0xd7d6a6,0xf9c893);
  for(int i=0;i<W+gap;i+=gap){
   V p=along(mid,axis,(i-cx)/f);
   float h=terrain(p.x,p.z);
   float alt=hz+(i-cx)*twist+(cam.y-h)*f;
   float s=bounded(3*(terrain(p.x+2.1f,p.z+.7f)-h)*.38f,-1,1);
   float l=s*(.42f+alpine*.46f)+.21f*sn(p.x*.05f+h*.2f+p.z*.009f)+.12f*sn(p.x*.014f-p.z*.025f);
   // Cast the shelf shadow in world coordinates before interpolating
   // samples. It conforms to the surface even when the valley dips.
   int sector=fl(p.z/1760);
   float loc=p.z-sector*1760-1515;
   if(p.z>0&&loc>=0&&loc<=147){
    float near=narrows(p.z);
    if(hasShelf(p.z-loc+21*fl(loc/21))){
     float span=margin(p.z);
     float reach=.55f+.44f*sn(.54f*loc/21);
     float width=span-(sector%2?-1:1)*(p.x-channel(p.z));
     l-=.93f*ramp(.41f,.51f,near)*ramp(2*span*reach+2,2*span*reach-2,width)*ramp(0,4,loc)*ramp(147,141,loc);
    }
   }
   if(p.z>1290){
    Reach a=reachAt(p.z);
    if(a.kind==VAULT){
     int arch=ri(p.z/268);
     float offset=p.z-archZ(arch)-.19f*(p.x-channel(p.z))-9;
     if(absf(offset)<35&&reachAt(archZ(arch)).strength>=.44f)
      l-=a.strength*.86f*ramp(35,19,absf(offset));
    }else if(a.kind==GORGE&&a.strength>.51f){
     float strip=p.z-320*fl(p.z/320);
     l-=.85f*ramp(0,10,strip)*ramp(192,182,strip);
    }else if(a.kind==STEPS){
     l+=a.strength*.18f*sn(2.1f*h+.014f*p.x);
    }
   }
   if(i){
    for(int x=i-gap;x<min(i,W);x++){
     float t=(x-i+gap)/(float)gap,y=mix(lastY,alt,t);
     Bank b=roof[x];
     float shade=mix(lum,l,t);
     if(alpine>.32f)shade=mix(shade,fl(shade*4)*.25f,alpine*.54f);
     if(b.y>y&&y<H+.6f){
      U c=shade<0?blend(base,lee,-shade*(.48f+.47f*alpine)):blend(base,lit,shade*(.37f+.46f*alpine));
      c=blend(c,haze,.55f*veil);
      if(alpine>.01f)c=blend(c,0xd98584,alpine*.23f*ramp(140,640,z));
      int top=max(0,ri(y)),end=min(H,ri(b.y));
      float v0=1/z,dz=1/prevZ-v0;
      float dv=1/(b.y-y+.001f);
      for(int j=top;j<end;j++){
       float a=sat((j-y)*dv);
       int q=j*W+x;
       page[q]=blend(c,b.dye,a);depth[q]=v0+dz*a;
      }
      if(b.z*1.31f<prevZ&&b.y<H){
       int y0=ri(b.y);
       dab(x,y0,1/b.z*1.007f,pen,.89f-.56f*alpine);
       if(inkWidth>1.28f)dab(x,y0+1,1/b.z*1.03f,pen,.44f-.3f*alpine);
      }
      roof[x]=(Bank){y,z,c};
     }
    }
   }
   lastY=alt;lum=l;
  }
  prevZ=z;
 }
 loop(x,W){Bank b=roof[x];if(b.y>=1&&b.y<H)dab(x,ri(b.y),1/b.z*1.065f,pen,(1-.82f*alpine)*.7f);}
}
static void rubble(void){
 // Isolated angular chips and clusters of dry ink slashes on the surface.
 int iz=fl(cam.z/6),ix=fl(cam.x/6);
 for(int j=-14;j<=24;j++)for(int i=-23;i<=23;i++){
  float x=(ix+i)*6,z=(iz+j)*6;
  V ray=sub(v(x,0,z),cam);
  float dist=dot(ray,look);
  if(dist< -9||dist>131||absf(dot(ray,axis))>dist*(cx/focus)+10)continue;
  U key=(ix+i)*733451u+(iz+j)*373u;
  float field=rand01(key);
  int count=dist<27?14:dist<59?6:3;
  loop(n,count){
   U s=key+n*8771;
   V a=ground(x+rand01(s+99)*6,z+rand01(s+91)*6);
   P q=project(a);if(q.z<=0||q.x<0||q.x>=W||q.y<0||q.y>=H)continue;
   float sc=focus*q.z,sz=rand01(s+12),radius=.014f+sq(sq(sz))*.167f;
   q.z*=1.026f;
   float weight=ramp(135,54,dist),r=radius*sc;
   int strip=sz<.77f||n>5;
   if(strip){
    float length=.021f+rand01(s+4)*.072f;
    V tail=along(a,norm(v(ship.vx,0,ship.speed)),-length*(1+alpine*6+ship.thrust));
    P w=project(tail);w.z*=1.025f;
    line(q,w,sz>.86f?0xffb88e:0x282432,inkWidth*min(1.24f,.49f+r*.11f),weight*(.5f+field*.35f));
   }else if(r>.9f&&dist<57){
    float h=max(1,.37f*r);
    float tilt=.54f*signedRand(s+341);
    P a0={q.x-r,q.y-tilt*h,q.z},b={q.x-r*.33f,q.y-h,q.z},c={q.x+r,q.y+tilt*h,q.z},d={q.x+r*.14f,q.y+.5f*h,q.z};
    U tan=blend(soil,0xffc58c,field*.59f);
    fill(a0,b,c,tan);fill(a0,c,d,tan);
    line(a0,b,pen,.68f*inkWidth,.84f);line(b,c,pen,.71f*inkWidth,.85f);line(d,c,pen,.73f*inkWidth,.84f);
    line(d,a0,pen,.52f*inkWidth,.71f);
   }else dab(ri(q.x),ri(q.y),q.z,pen,weight*.76f);
  }
 }
}
static U mist(U c,float d){return blend(c,0xe7bfc0,.78f*ramp(85,1100,d));}
static V shelf(float z,int sign,int band0){
 float edge=wall(z,sign),weight=z<0?0:narrows(z),t=noise(z*.029f,sign*.94f);
 float top=z<0?12+4*t:19+41*weight+10*t+8*sn(.01f*z+sign)+5*noise(z*.051f,sign);
 Reach a=reachAt(z);
 if(a.kind==BASIN)top=mix(top,8+4*t,a.strength);
 if(a.kind==STEPS)top+=a.strength*(39+19*sn(z*.007f+sign));
 if(a.kind==VAULT)top+=a.strength*14;
 if(a.kind==GORGE)top=mix(top,94+19*sn(.014f*z+sign)+12*t,a.strength);
 if(a.kind==RIFT){
  float fin=ramp(-.64f,.65f,sign*sn(z*.011f+a.phase));
  top=mix(top,10+105*fin+7*t,a.strength);
 }
 float b[]={-6,4+t*2,top*.66f,top*.86f,top,top+8,top+27};
 float x[]={.2f,0,6+4*t,5+3*t,9+3*t,37,97};
 if(a.kind==RIFT){
  float lean=a.strength*ramp(32,94,top);
  float cut[]={0,0,-17,-9,-22,10,71};
  x[band0]=mix(x[band0],cut[band0]+4*t,lean);
 }
 if(a.kind==GORGE){
  float offset[]={0,0,5,-13,-10,13,69};
  float rise[]={-6,4,top*.38f,top*.59f,top*.89f,top,top+16};
  b[band0]=mix(b[band0],rise[band0],a.strength);
  x[band0]=mix(x[band0],offset[band0]+(band0>1?4*t:0),a.strength);
 }
 if(a.kind==STEPS){
  float offset[]={0,0,3,26,28,54,107};
  float rise[]={-6,4,top*.48f,top*.51f,top*.94f,top,top+22};
  b[band0]=mix(b[band0],rise[band0],a.strength);
  x[band0]=mix(x[band0],offset[band0]+(band0>1?2*t:0),a.strength);
 }
 return v(edge+sign*x[band0],terrain(edge,z)+b[band0],z);
}
static void bluff(int i,int s){
 float z=i*16.f;
 U key=i*9121u+s*11331u;
 float x=wall(z,s);
 V diff=sub(v(x,0,z),cam);
 float d=dot(diff,look);
 if(d< -68||absf(dot(diff,axis))>d*cx/focus+132)return;
 U ink=mist(0x381f33,d);
 V a=shelf(z,s,0),b=shelf(z+16,s,0);
 float ridge=(b.x-a.x)*s;
 U face=s>0?0x732f46:0xaf5459;
 int tone0=(int)(signedRand(key)*10+ridge*1.45f);
 for(int k=1;k<=6;k++){
  V c=shelf(z+16,s,k),e=shelf(z,s,k);
  U col=mist(tint(k==1?0x572039:k==3?0x642636:k>=5?0xa9656f:face,tone0+(k==4?15:0)),d);
  quad(a,b,c,e,col);
  if(k==2||k==4){
   seam(a,e,ink,.79f);
   if(d<350){
    loop(j,6){
     float f=.05f+.147f*j+rand01(key+j)*.096f;
     V m=between(a,b,f),n=between(e,c,f);
     float h=.16f+.78f*rand01(key+j*41);
     V h0=between(m,n,h),l=between(m,n,.02f);
     V r=between(b,c,.08f);
     quad(l,h0,between(h0,r,.013f),between(l,r,.19f),j%3?blend(col,ink,.39f):tint(col,18));
     seam(m,h0,ink,.44f+rand01(key+j+4)*.43f);
    }
   }
  }
  if(k==1||k==3||k==4)seam(e,c,ink,.83f);
  if(k==1){
   V t=ground(x-s*min(32,6+rand01(key)*22),z);
   t.y+=.12f;
   V o=ground(x-s*.37f,z+16);o.y+=.25f;
   V q=ground(x-s*.31f,z);q.y+=.25f;
   quad(q,o,t,t,mist(0x64253d,d));
  }
  a=e;b=c;
 }
}
static void spine(V o,V end,float base,float tip,U id,float d,int weak){
 V spine=sub(end,o),e=norm(spine);
 V u=norm(cross(e,v(.15f,0,1))),w=cross(e,u);
 V light=norm(v(.62f,.67f,-.35f));
 U ink=mist(0x241c2a,d);
 int n=d>420?6:9;
 float offset=rand01(id)*TAU;
 V last[10];
 int rows=d>380?2:4;
 for(int j=0;j<=rows;j++){
  float f=j==0?0:j==rows?1:j==1?.13f:j==2?.53f:.87f;
  V mid=between(o,end,f);
  float r=mix(base,tip,f)*(j==0?1.15f:j==3?.91f:1);
  V ring[10];
  loop(k,n){
   float t=offset+k*TAU/n;
   V v0=add(mul(u,cs(t)),mul(w,sn(t)));
   float rad=r*(1+signedRand(id+k*117+j)*.106f);
   float chip=signedRand(id+23*k+j*3)*min(base*.38f,len(spine)*.066f);
   ring[k]=along(along(mid,v0,rad),e,chip);
  }
  ring[n]=ring[0];
  if(j)loop(k,n){
   V a=last[k],b=last[k+1],c=ring[k+1],q=ring[k];
   V normal=norm(cross(sub(b,a),sub(q,a)));
   float lit=dot(normal,light);
   U dye=lit<-.41f?0x938491:lit<-.22f?0xbbaebb:lit<.10f?0xded8da:lit<.72f?0xece8e5:0xfff8eb;
   if(j==1&&k%4==1)dye=0x352539;
   if(weak)dye=blend(dye,0xb56169,.31f);
   U col=mist(dye,d);
   quad(a,b,c,q,col);
   float side0=dot(normal,norm(sub(cam,a)));
   if(absf(side0)<.47f||lit<-.47f)seam(a,q,ink,.93f);
   if(j==rows){
    quad(q,c,end,end,mist(0xfef2e3,d));
    seam(q,c,ink,.93f);
   }
   if(d<310&&side0>-.32f){
    if(j==2&&k%3==0&&id%3&&base>3){
     // A chipped-out wedge with a chipped rim and ink on the undercut.
     V tip=between(a,q,.48f),edge=between(b,c,.45f);
     V bottom=between(a,q,.29f),point=between(b,c,.4f);
     quad(tip,edge,point,bottom,mist(0x291e2b,d));
     seam(tip,edge,ink,.97f);
     seam(tip,bottom,ink,.84f);
     V crack=between(tip,between(b,c,.66f),.41f);
     seam(tip,crack,ink,.63f);
     seam(crack,between(crack,q,.27f),ink,.47f);
    }
    U l=id+11*k+147*j;
    if(rand01(l)<.42f||j==1){
     V m=between(a,b,.39f),h=between(q,c,.26f);
     V toe=between(m,h,.24f+rand01(l+4)*.5f);
     V knee=between(b,toe,.60f);
     seam(m,knee,ink,.61f);seam(knee,toe,ink,.49f);
     if(j==1)quad(a,between(a,b,.65f),knee,between(a,q,.21f),ink);
     if(d<109)loop(k,4){
      V stem=between(a,b,.1f+k*.065f);
      seam(stem,between(stem,knee,.21f+rand01(l+8*k)*.38f),ink,.39f);
     }
    }
   }
  }
  loop(k,n+1)last[k]=ring[k];
 }
}
static void tower(Spire s,U key){
 V a=ground(s.x,s.z),b=add(a,v(s.tilt*s.h,s.h,0));
 V diff=sub(a,cam);float d=dot(diff,look);
 if(d< -s.r*1.2f||absf(dot(diff,axis))>d*cx/focus+s.h*.61f+s.r*1.32f)return;
 // Tapered shadow, reprojected on the rippling shale.
 if(d<380){
  V v0=a;
  float span=min(s.h*.83f,67);
  loop(i,6){
   float t=(i+1)/6.f;
   V v1=ground(a.x+span*t*(s.tilt-.93f),a.z+span*t*.36f);
   V p[4];
   loop(j,4){
    V o=j==0||j==3?v0:v1;
    p[j]=ground(o.x,o.z+(j<2?-1:1)*s.r*(1.15f-.58f*t));p[j].y+=.14f;
   }
   quad(p[0],p[1],p[2],p[3],mist(0x61263d,d));
   seam(p[0],p[1],mist(0x321e2d,d),.95f);
   if(d<180){
    loop(l,4){
     float f=rand01(key+43*l+i);
     V n=between(p[3],p[2],f);
     V o=ground(n.x-.23f,n.z+rand01(key+l)*1.67f);o.y+=.16f;
     quad(n,between(p[3],p[2],sat(f+.27f)),o,o,0x52233a);
     seam(n,o,0x301c2b,.79f);
    }
   }
   v0=v1;
  }
 }
 a.y-=1.8f;
 spine(a,b,s.r,s.r*(s.fragile?.46f:.39f),key,d,s.fragile);
 if(s.fragile)return;
 loop(j,2){
  U k=key+17+j*93;
  if(rand01(k)<.18f)continue;
  V o=between(a,b,.33f+.26f*rand01(k+4)+.2f*j);
  float sign=(j==0?1:-1)*(s.tilt>0?1:-1);
  V e=add(o,mul(v((.15f+.17f*rand01(k+8))*sign,.12f+.15f*rand01(k+5),.14f*signedRand(k+2)),s.h));
  spine(o,e,.325f*s.r,.142f*s.r,k,d,0);
 }
 if(d<190)loop(j,5){
  V o=along(a,dir(j*1.73f+key%13),s.r*.95f);
  spine(o,add(o,v(.86f,1.8f+s.r*(.32f+rand01(key+j)*.38f),0)),s.r*.37f,.84f,key+j,d,0);
 }
}
// An eroded arc of pale stone. Both feet stand outside the collision
// walls, and the lowest edge of the span clears the ship and camera.
static void vault(int i){
 float z=archZ(i);
 Reach a=reachAt(z);
 if(a.kind!=VAULT||a.strength<.44f||z-cam.z>1130||z<cam.z-126)return;
 U id=hash(i+735u);
 V left=ground(wall(z,-1)-18,z-14),right=ground(wall(z,1)+18,z+14);
 float rise=65+rand01(id)*38,skew=signedRand(id+31)*.21f;
 float d=max(0,z-cam.z);
 V last=left;
 for(int j=1;j<=8;j++){
  float t=j*.125f,u=t+skew*sn(PI*t);
  V p=between(left,right,u);
  p.y+=rise*sn(PI*t)*(.94f+.1f*rand01(id+j));
  p.z+=sn(PI*t)*(14+7*sn(t*TAU));
  float rootWidth=11+10*sq(2*t-1);
  spine(last,p,rootWidth+3,rootWidth,id+j*37,d,0);
  if(j==3||j==6){
   V splinter=add(p,v(6*signedRand(id+j),-14-9*rand01(id+18*j),-6));
   spine(p,splinter,6,1.2f,id+j*43,d,0);
  }
  last=p;
 }
}
// Freestanding stacks of eroded shale on the shoulders of the basin.
// Each ledge has an undercut, a sunlit lip and a broken rim shared by
// adjacent faces. The feet are outside the playable canyon.
static void mesa(int id,int side0){
 U seed0=hash(5117u*id+side0*73u);
 float z=238*id+signedRand(seed0)*78;
 Reach a=reachAt(z);
 if((a.kind!=BASIN&&a.kind!=STEPS&&a.kind!=GORGE)||a.strength<.23f)return;
 float size=50+67*rand01(seed0+35);
 float x=wall(z,side0)+side0*(111+1.6f*size+rand01(seed0+9)*84);
 V base=v(x,-32,z),delta=sub(base,cam);
 float d=dot(delta,look);
 if(d<0||absf(dot(delta,axis))>d*cx/focus+2*size)return;
 // Raise each distant stack gradually out of the horizon haze.
 float height=(49+(116+131*rand01(seed0+51))*a.strength)*ramp(2140,1610,z-cam.z);
 if(height<=24)return;
 float fog=ramp(220,2050,d);
 U skyDust=blend(0xf1b5a1,0xd4c3cc,fog),ink=blend(0x432038,skyDust,fog);
 float levels[]={0,.35f,.53f,.57f,.63f,.86f,.92f,.96f,1};
 float width[]={1.5f,1.12f,.8f,.83f,.63f,.61f,.65f,.6f,.46f};
 enum{FACES=16};
 V prev[FACES+1];
 loop(k,COUNT(levels)){
  V ring[FACES+1];
  loop(j,FACES){
   float angle=(j+.16f*signedRand(seed0+j*31))*TAU/FACES;
   float f=width[k]*(1+.22f*signedRand(seed0+j*7));
   float h=levels[k]+.034f*signedRand(seed0+11*j)+.012f*signedRand(seed0+39*j+k);
   ring[j]=add(base,v(f*size*cs(angle),height*h,f*size*sn(angle)));
  }
  ring[FACES]=ring[0];
  if(k)loop(j,FACES){
   V p=prev[j],q=prev[j+1],r=ring[j+1],s=ring[j];
   V n=norm(cross(sub(s,p),sub(q,p)));
   float sun=dot(n,v(.74f,.47f,-.37f));
   U col=k==3||k==6?0x71364e:k==4||k==8?0xffae87:sun<-.14f?0x8d445c:sun<.31f?0xbe5862:0xe77b69;
   col=blend(tint(col,ri(10*signedRand(seed0+j))),skyDust,fog);
   quad(p,q,r,s,col);
   if(k==3||k==6||k==8)seam(s,r,ink,.82f);
   if((k==2||k==5)&&d<1030){
    seam(p,s,ink,.84f);
    loop(i,4){
     float u=(i+.3f+rand01(seed0+i+j)*.58f)*.25f;
     V b=between(p,q,u),t=between(s,r,u+.03f);
     V tip=between(b,t,.25f+.66f*rand01(seed0+j*37+i));
     quad(b,between(p,q,u+.065f),tip,tip,blend(col,ink,.48f));
    }
   }
   if(k==8){
    V top=along(base,up,height);
    quad(s,r,top,top,col);
   }
  }
  loop(j,FACES+1)prev[j]=ring[j];
 }
}
// Light gaps between the natural bridges make the turns visible from
// inside the gorge. Use the cliff mesh for both spring points.
static void bridge(int id){
 float z=id*32.f;
 Reach a=reachAt(z);
 if(a.kind!=GORGE||a.strength<.51f||id%10>=6)return;
 V last[7];
 loop(j,2){
  float t=z+32*j;
  V l=shelf(t,-1,3),r=shelf(t,1,3),row[7];
  loop(i,7){
   float f=i/6.f;
   V p=between(l,r,f);
   p.y+=sn(f*PI)*(18+5*sn(t*.057f)+2*signedRand((id+j)*83+i));
   row[i]=p;
  }
  if(j){
   float d=z-cam.z;
   U ink=mist(0x281c34,d);
   loop(i,6){
    V p=last[i],q=last[i+1],b=row[i+1],c=row[i];
    quad(p,q,b,c,mist(i%2?0x542640:0x692d47,d));
    seam(p,c,ink,.9f);
    if(id%10==0||reachAt(z-32).strength<.51f){
     U key=id*83u+i;
     V u=along(p,up,15+7*signedRand(key)),v0=along(q,up,15+7*signedRand(key+1));
     V toe=between(p,u,.24f),heel=between(q,v0,.27f);
     quad(p,q,heel,toe,mist(0x904152,d));
     quad(toe,heel,v0,u,mist(tint(0xcf6a67,ri(11*signedRand(key+59))),d));
     seam(p,q,ink,1.2f);seam(u,v0,ink,1);seam(toe,heel,ink,.64f);
     if(d<460)loop(k,8){
      float f=(k+.84f*rand01(key+k))/8;
      V cap=between(u,v0,f),foot=between(p,q,f+.02f);
      V crack=between(cap,foot,.15f+.66f*rand01(key+31*k));
      seam(cap,crack,ink,.76f);
      if(k%3==0)quad(cap,between(u,v0,f+.12f),crack,crack,mist(0x733347,d));
     }
    }
   }
  }
  loop(i,7)last[i]=row[i];
 }
}
#include "flora.h"
static void course(void){
 gardens();
 if(cam.z>1550){
  int first=fl(cam.z/238);
  for(int i=first-1;i<first+10;i++){mesa(i,-1);mesa(i,1);}
 }
 if(cam.z>9500)for(int i=fl(cam.z/32)-1;i<=fl(cam.z/32)+34;i++)bridge(i);
 if(cam.z>0)for(int i=fl(cam.z/268)-1;i<=fl(cam.z/268)+5;i++)vault(i);
 int low0=fl(cam.z/16);
 for(int i=low0-15;i<low0+69;i++){
  bluff(i,-1);bluff(i,1);
 }
 // An overhanging shelf cut by the river. Its floor is high
 // above flying height. Entry and exit have unequal profiles.
 if(cam.z>=0)for(int j=fl(cam.z/1760);j<=fl(cam.z/1760)+1;j++){
  float start=j*1760+1515;
  if(start-cam.z>1080||start-cam.z< -202)continue;
  int sign=j%2?-1:1;
  loop(k,7){
   float z=start+k*21;
   if(!hasShelf(z))continue;
   V l=shelf(z,sign,2),r=shelf(z,-sign,2);
   V a=shelf(z+21,sign,2),b=shelf(z+21,-sign,2);
   float reach=.55f+.44f*sn(k*.54f);
   V tip=between(l,r,reach),tip2=between(a,b,.55f+.44f*sn((k+1)*.54f));
   V edge=along(tip,up,7+3*sn(z*.11f)),edge2=along(tip2,up,7+3*sn((z+21)*.11f));
   edge.z-=4;edge2.z-=4;
   U ink=mist(0x321d32,z-cam.z);
   quad(l,tip,tip2,a,mist(k%3?0x502438:0x4a253b,z-cam.z));
   quad(tip,edge,edge2,tip2,mist(0x954054,z-cam.z));
   V crown=along(l,up,12);
   quad(l,tip,edge,crown,mist(0x813046,z-cam.z));
   loop(j0,17){
    V toe=between(l,tip,j0/17.f),head=between(crown,edge,j0/17.f);
    seam(toe,between(toe,head,.12f+.83f*rand01(k*56+j0)),ink,.93f);
   }
   seam(tip,tip2,ink,1.29f);seam(tip,edge,ink,.91f);seam(l,tip,ink,.85f);
   if(k%3==0)spine(between(l,tip,.64f),along(between(l,tip,.69f),up,-8),3,1.1f,31+k,z-cam.z,0);
  }
 }
 // Pillars emerging from the flanks, beyond the collision surface.
 for(int i=fl(cam.z/73)-3;i<fl(cam.z/73)+15;i++){
  U id=i*113u+19;
  int s=i%2?-1:1;
  float z=i*73+signedRand(id)*26;
  float h=z<0?26+rand01(id+2)*41:30+rand01(id+2)*89;
  Reach a=reachAt(z);
  if(z>0&&z<1450&&i%3==1)continue;
  if(a.kind==GORGE&&a.strength>.45f)continue;
  if(a.kind==BASIN&&a.strength>.44f){
   if(i%3)continue;
   h+=60*a.strength;
  }
  if(a.strength>.44f&&a.kind==VAULT&&absf(z-archZ(ri(z/268)))<58)continue;
  if(a.strength>.44f&&a.kind==RIFT){
   if(s*sn(z*.011f+a.phase)>0)continue;
   h*=1.45f;
  }
  if(z>0&&narrows(z)>.77f&&rand01(id+84)<.15f){
   V a=ground(wall(z,-1)-23,z),b=ground(wall(z,1)+20,z);
   // Carry the span on shoulders outside the walls. A low diagonal
   // from the ground could clip the chase camera on the inside bend.
   float h=max(max(a.y,b.y),terrain(channel(z),z))+39;
   V left=v(a.x+6,h,z),right=v(b.x-6,h+3,z);
   V m=between(left,right,.27f+.48f*rand01(id));
   m.y+=18+rand01(id)*22;m.z+=17;
   float d=absf(z-cam.z);
   spine(a,left,16,13,id+17,d,0);spine(b,right,14,11,id+42,d,0);
   spine(left,m,14,8,id,d,0);spine(right,between(m,left,.08f),12,9,id+56,d,0);
  }else{
   float radius=6+rand01(id+6)*9;
   float setback=z<0?3:radius*1.13f+6;
   tower((Spire){wall(z,s)+s*setback,z,radius,h,-s*(.09f+rand01(id+12)*.33f),0,0},id);
  }
 }
 int row=fl((cam.z-516)/187);
 for(int i=max(0,(row-1)*3);i<(row+7)*3;i++)if(presentSpire(i))obstacleModel(spike(i),hash(i*757+74));
}

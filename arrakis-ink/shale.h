// Gravel is concentrated in deflation hollows and in the shelter
// of outcrops. Each chip is a buried
// fragment with its own wind-polished face, broken edge and contact shadow.
static void chip(V base,float r,float yaw,U key){
 float z=zdist(base),pix=F*r/max(.1f,z);
 if(z<.7f||z>110||pix<.55f)return;
 V q=project(base);
 if(q.y<-pix*3||q.y>H+pix*3||q.x<-pix*3||q.x>W+pix*3)return;
 float h=(.246f+.632f*rand01(key+91))*r;
 V center=lift(base,-.23f*h);
 V a=dir(yaw),b=side(a);
 float width=.548f+.403f*rand01(key+74);
 if(pix>1.13f)shadow(along(base,sun,-.53f*r),r*1.38f,r*2.08f,yaw,.716f);
 V apex=lift(along(center,b,r*.225f),h*1.04f);
 V mid=project(apex),p0,p1,p2;
 int n=pix>5?7:5;
 float patina=rand01(key+78);
 U body=blend(0x673a33,0xc2673b,patina);
 U top=blend(0xab5636,0xf5c785,patina);
 loop(i,n+1){
  float k=TAU*i/n;
  V radial=add(mul(a,cs(k)),mul(b,width*sn(k)));
  float dist=r*(.78f+.368f*rand01(key+i%n));
  V foot=project(lift(along(center,radial,dist),-r*.31f));
  V tip=lift(along(center,radial,dist*.74f),h*(.694f+.22f*sn(k)+.14f*rand01(key+41+i%n)));
  V lip=project(tip);
  if(i){
   float l=dot(norm(radial),sun);
   U colour=blend(0x422e29,body,.36f+.61f*l);
   if(l>.25f)colour=blend(colour,top,l-.25f);
   quad(p0,foot,lip,p1,colour);
   float exposure=dot(norm(cross(sub(p2,apex),sub(tip,apex))),sun);
   tri(mid,p1,lip,blend(body,top,.36f+.51f*exposure+.172f*rand01(i+key)));
  }
  p0=foot;p1=lip;p2=tip;
 }
}
static void scatterStone(float x,float z,U key,float r,int count){
 float bearing=rand01(key+24)*TAU;
 V root=land(x,z);
 float distance=zdist(root);
 if(distance<-6||distance>93||absf(dot(sub(root,cam),right))>distance*CX/F+5.6f)return;
 float fade=ramp(96,49,distance);
 loop(i,count){
  U seed=key+i*1531;
  V p=along(root,dir(bearing),5.2f*(rand01(seed+61)-.5f));
  p=along(p,dir(bearing+1.28f),(rand01(seed+439)-.5f)*2.98f);
  float size=fade*r*(.088f+.98f*sq(sq(rand01(seed+5))));
  if(F*size<distance*.53f||sq(p.x-bow.x)+sq(p.z-bow.z)<sq(radius*.8f))continue;
  p.y=surface(p.x,p.z);
  chip(p,size,bearing+1.26f*rand01(seed+8),seed);
 }
}
static void stoneFields(void){
 int a=fl(cam.x/22),b=fl(cam.z/22);
 for(int i=a-4;i<=a+4;i++)for(int j=b-4;j<=b+4;j++){
  U key=hash(i*19459u+j*7303u+world);
  if(key%10>2)continue;
  float x=(i+.126f+.748f*rand01(key+8))*22,z=(j+.128f+.744f*rand01(key+12))*22;
  if(sq(x-cam.x)+sq(z-cam.z)>sq(98))continue;
  float size=blocked(v(x,0,z),96)>=0?.67f:.186f;
  scatterStone(x,z,key,size,27);
 }
 scatterStone(-4,16,23071,.159f,21);
 scatterStone(6.7f,26.6f,5556,.274f,26);
}

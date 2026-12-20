static void glow(float x,float y,float size,float r,float g,float b){
 int l=max(0,x-size),right=min(W,x+size),top=max(0,y-size),bottom=min(H,y+size);
 float inv=1/(size*size);
 for(int j=top;j<bottom;j++)for(int i=l;i<right;i++){
  int k=j*W+i;float t=(sq(i-x)+sq(j-y))*inv;if(t>=1)continue;
  float a=sq(1-t)/(1+t*12);
  frame[k]=plus(frame[k],a*r,a*g,a*b);
 }
}
static void penumbra(V p,float y,float radius,float strength){
 float x=px(p),v=py(p,y),w=radius*zoom,h=w*EL;
 int l=max(0,x-w),r=min(W,x+w),t=max(0,v-h),b=min(H,v+h);
 for(int j=t;j<b;j++)for(int i=l;i<r;i++){
  int k=j*W+i;if(dep[k]>8400)continue;
  float d=sq((i-x)/w)+sq((j-v)/h);
  if(d<1)frame[k]=tone(frame[k],1-strength*sq(1-d));
 }
}
static void castShadows(Actor*g){
 if(drop>.13f)return;
 // Project the actual contact points and upper body onto the floor. Weight
 // each footprint by the height of its heel and toe through the swing phase.
 Vec centre=bones[0].p;
 float t=g->fall;
 penumbra(flat(centre),.011f,.62f,.48f);
 for(int i=0;i<2;i++){
  Joint b=bones[5+i*5];
  for(int j=0;j<2;j++){
   Vec q=map(b,Q(0,-.061f,j?.142f:-.012f));
   penumbra(flat(q),.008f,.19f+.18f*sat(q.y),.72f*ease(q.y,.28f,.015f));
  }
 }
 Vec cast=Q(.338f,0,.196f);
 if(keyPower>.48f)cast=vm(keyDir,-.74f);
 for(int i=0;i<=4;i++){
  Vec p=vmix(centre,bones[2].p,i*.25f);
  penumbra(flat(off(p,cast,p.y)),.013f,.37f+.155f*p.y,.187f+.21f*t);
 }
}
#define RAYS 112
// Sample the beam through a slice of suspended mist and onto each visible 3D surface.
static void torch(Actor*g){
 int caught=victim&&g==people+victim;
 int id=(int)(g-people);
 float loss=caught?1-torchFade(action):0;
 Vec source=lampsAt[id],axis=poses[id].lampDir;
 V origin=flat(source),v=unit(flat(axis)),lat=perp(v);
 float lead=dist(g->p,origin);
 if(!clear(g->p,origin,.0f,1))return;
 float far=max(.25f,reach()-lead)*(1-.73f*loss);
 V end=add(origin,mul(v,far));
 float extent=far*.41f+.25f,ux=px(origin),uy=py(origin,source.y),ex=px(end),ey=py(end,.57f);
 float slope=coneSlope;
 float alarm=caught?alarmAt(action):g->awake?1:g->awareness*.7f;
 float power=(caught?1:1+max(0,g->hit-.08f)*9)*(1-.96f*loss);
 lights[id]=(Beam){source,axis,power,alarm,slope,far};
 int l=max(0,min(ux-.33f*zoom,ex-extent*zoom)),r=min(W,max(ux+.33f*zoom,ex+extent*zoom));
 int t=max(0,min(uy-.2f*zoom,ey-(extent+.59f)*zoom)),b=min(H,max(uy+.85f*zoom,ey+(extent+.56f)*zoom));
 if(l>=r||t>=b)return;

 float rays[RAYS+1];
 for(int i=0;i<=RAYS;i++){
  V ray=add(v,mul(lat,slope*(2.f*i/RAYS-1)));
  rays[i]=cast(origin,ray,far,0,1);
 }
 V step=P(SQ*EV/EL,SQ*EV/EL);
 float dh=dot(step,v),dw=dot(step,lat);
 // Bound the projected shaft in the four beam directions. If the whole
 // vertical interval misses, skip all nine mist samples at this pixel.
 float lowD=-.107f*dh,highD=far-1.835f*dh;
 float startD=min(lowD,-1.835f*dh)-.001f,endD=max(highD,far-.107f*dh)+.001f;
 float loSlope=dw-slope*dh,hiSlope=-dw-slope*dh;
 float sideA=.082f-min(.107f*loSlope,1.835f*loSlope);
 float sideB=.082f-min(.107f*hiSlope,1.835f*hiSlope);
 float iZ=1/zoom;
 for(int j=t;j<b;j++){
  V start=sub(inverse(cx+(l-W*.5f)*iZ,cy+(j-H*.5f)*iZ,0),origin);
  float A=dot(start,v),B0=dot(start,lat);
  float da=(v.x-v.z)*SQ*iZ,db=(lat.x-lat.z)*SQ*iZ;
  for(int i=l;i<r;i++,A+=da,B0+=db){
   int k=j*W+i;
   float y=dep[k]*(1/2048.f)-4;
   if(y>2.75f)continue;
   float a=A+dh*y,w=B0+dw*y;
   float scatter=0,bounce=0;
   if(y>-.1f&&a>.017f&&a<far+.14f&&absf(w)<slope*a+.055f){
    float q=w/(slope*a+.055f);
    float d=rays[(int)clamp(RAYS*.5f*(q+1),0,RAYS)];
    if(a<d+(y>.21f?.26f:.14f)){
     float edge=sm((1-absf(q))*6.5f)*sm((far+.025f-a)*1.58f);
     bounce=edge*(.93f-.45f*q*q)*sat((a-.12f)*.49f+y*.71f)*sat((2.6f-y)*1.34f);
     if(y>.24f&&d<far-.1f)bounce*=ease(a,d+.259f,d+.068f)*(1+.69f*ease(a,d-.37f,d-.18f));
    }
   }
   if(A>=startD&&A<=endD&&B0-slope*A<=sideA&&-B0-slope*A<=sideB)
   for(int sample=0;sample<9;sample++){
    float sy=.107f+sample*.216f;
    if(sy<y)continue;
    float d=A+dh*sy,u=B0+dw*sy;
    if(d<0||d>far||absf(u)>d*slope+.081f)continue;
    float q=u/(slope*d+.081f);
    if(d>rays[(int)clamp(RAYS*.5f*(q+1),0,RAYS)])continue;
    float height=sy-source.y-d*axis.y;
    float mask=1-q*q-sq(height/(.16f+d*.271f));
    if(mask>0)scatter+=mask*sat((far-d)*1.4f)*(1.183f-d*.15f+1.14f/(1+d*4.7f));
   }
   if(scatter+bounce<=0)continue;
   U c=frame[k],pigment=albedo[k];
   // Two pale bands of suspended mist, and a warmer wash on the surface.
   float density=scatter*.157f;
   float mist=(.246f*band(density,.039f,.083f)+.31f*band(density,.431f,.469f)+.451f*density);
   float sheet=.41f*bounce+.351f*band(bounce,.044f,.099f)+.307f*band(bounce,.54f,.579f);
   float glow=(mist*122+sheet*54)*power;
   float reflect=sheet*power*.647f;
   float light=sat((mist+sheet)*.7f);
   float t=1-.36f*light;
   frame[k]=rgb(R(c)*t+R(pigment)*reflect*1.09f+glow*1.25f+alarm*sheet*62,
     G(c)*t+(G(pigment)*reflect*.912f+glow*1.014f)*(1-.75f*alarm),
     B(c)*t+(B(pigment)*reflect*.563f+glow*.61f)*(1-.737f*alarm));
  }
 }

}
static void line3(V a,float h,V b,float h2,U color,float opacity,int width){
 float x=px(a),y=py(a,h),dx=px(b)-x,dy=py(b,h2)-y;
 int count=max(absf(dx),absf(dy))+1;
 for(int i=0;i<=count;i++){
  float t=(float)i/count;int u=x+t*dx,v=y+t*dy;
  if(u<0||u>=W-width||v<0||v>=H-width)continue;
  if(h==.04f&&dep[v*W+u]>8600)continue;
  for(int j=0;j<width;j++)for(int m=0;m<width;m++){
   int idx=(v+j)*W+u+m;
   frame[idx]=blend(frame[idx],color,opacity);
  }
 }
}
static void weather(void){
 if(!level)for(int i=0;i<1520;i++){
  U h=hash(i+41),n=hash(1733+i);
  float x=(h%42000)*.001f-7.2f,z=(n%42000)*.001f-9.5f;
  float time=clocktime*1.89f+(h>>16)*.0001f;
  float d=time-(int)time;
  float y=5.9f-d*7.1f;
  x+=d*.85f;z+=.23f*d;
  if(px(P(x,z))<0||px(P(x,z))>=W)continue;
  line3(P(x,z),y,P(x+.042f,z+.013f),y-.157f-(n%22)*.008f,0xabb8df,.056f+(n%10)*.014f,1);
 }
 for(int i=0;i<68;i++){
  float a=clocktime+i*451.54f;
  V v=P((hash(234+i)%1000)*.001f*spanX+.61f*sn(.7f*a),(hash(i)%1000)*.001f*spanZ+.42f*sn(.95f*a));
  int x=px(v),y=py(v,1.24f+sn(a*.57f)*.59f);
  if(x>=0&&x<W&&y>=0&&y<H&&G(frame[y*W+x])>64)frame[y*W+x]=plus(frame[y*W+x],33,31,28);
 }
}
static void joinery(void){
 drawing=-1;red=0;
 for(int i=0;i<countDoors;i++){
  Door d=doors[i];float a=(PI/2)*sm(d.move)+.037f*sn(d.move*PI)*sn(d.move*TAU);
  float t=cs(a),u=sn(a);
  AX=d.side?Q(u,0,t):Q(t,0,u);AY=Q(0,1,0);
  AZ=d.side?Q(t,0,-u):Q(-u,0,t);
  base=va(Q(d.pos.x,0,d.pos.z),vm(d.side?Q(0,0,1):Q(1,0,0),.873f));
  base=va(base,vm(AX,-.836f));
  fill=.427f;
  U wood=level==1?0x727972:0x916744;
  cube(0,1.062f,0,1.68f,2.099f,.093f,tone(wood,.8f));
  for(int n=0;n<2;n++){
   cube(0,.565f+n*.983f,0,1.414f,.83f,.106f,tone(wood,1.25f));
   cube(0,.565f+n*.983f,0,1.302f,.727f,.121f,wood);
  }
  cube(0,2.116f,0,1.696f,.064f,.121f,tone(wood,1.53f));
  cube(-.69f,.95f,0,.128f,.26f,.132f,0x503d26);
  cube(-.69f,.975f,0,.077f,.075f,.29f,0xe8c387);
  cube(-.596f,.975f,.146f,.223f,.076f,.063f,0xdebb7e);
  if(level==1){cube(0,1.58f,0,.64f,.26f,.13f,0xd1c7aa);cube(0,1.58f,0,.43f,.064f,.144f,0x383930);}
 }
}
static void shaft(void){
 drawing=-1;red=0;AX=Q(1,0,0);AY=Q(0,1,0);AZ=Q(0,0,1);
 for(int i=0;i<2;i++){
  float x=cabinX[i];if(x<0)continue;int moving=mode==UP&&i!=arriving;
  if(drop>.99f&&!moving)continue;
  base=Q(x,0,1.33f);fill=.18f;
  if(moving&&drop>.001f){
   fill=.307f+.15f*drop;
   cube(0,-.049f,0,2.65f,.243f,2.09f,0x929591);
   cube(0,1.25f,-1.059f,2.65f,2.37f,.1f,0x535858);
   for(int j=-1;j<=1;j+=2){
    cube(j*1.28f,1.23f,.03f,.12f,2.47f,2.14f,0x737775);
    for(int k=-1;k<=1;k+=2){
     cube(j*1.55f,.27f,k*1.18f,.169f,7.77f,.124f,0x626667);
     cube(j*1.53f,.29f,k*1.18f,.055f,7.77f,.167f,0xacb6ba);
    }
   }
   float shift=10.5f*ease(timer*1.43f,1.07f,2.58f);
   for(int j=-1;j<=1;j+=2){
    for(int n=0;n<4;n++){
     cube(1.71f*j,.17f,-1.28f+n*.087f,.035f,8.54f,.035f,0x95958c);
     cube(1.355f*j,.14f+n*.716f,0,.073f,.084f,2.25f,0x939995);
    }
    for(int n=0;n<8;n++)cube(1.342f*j,1.25f,-.98f+n*.281f,.069f,2.32f,.029f,0x74797c);
    cube(1.31f*j,.224f,0,.15f,.147f,2.09f,0xaa8453);
    cube(1.23f*j,.88f,0,.075f,.093f,1.94f,0xa79f88);
   }
   for(int n=0;n<13;n++)cube(0,.082f,-.901f+n*.15f,2.53f,.049f,.035f,0x494d4f);
   for(int n=0;n<9;n++)cube(0,.14f+n*.24f,-1.01f,2.47f,.042f,.037f,0x6f7676);
   cube(0,.88f,-.962f,2.52f,.084f,.08f,0xb3a07b);
   for(int b=-10;b<4;b++){
    float y=shift+b*2.23f;
    if(y<-3.6f||y>4.24f)continue;
    for(int j=-1;j<=1;j+=2){
     cube(j*1.54f,y,0,.15f,.18f,2.57f,0x666d72);
     cube(j*1.64f,y+.11f,-1.09f,.25f,.23f,.26f,0xb9975c);
     cube(j*1.65f,y+.116f,-.947f,.112f,.103f,.032f,LIT|0xac693b);
     cube(j*1.54f,y-.15f,0,.116f,.051f,2.57f,0x92979a);
    }
    cube(0,y,-1.28f,3.2f,.11f,.13f,0x6d757a);
   }
  }
  float gap=moving?openGate:i?openGate:1-ease(chapter,0,.51f);
  float w=1.167f*(1-gap);
  fill=.436f+.123f*drop;
  if(w>.004f)for(int j=-1;j<=1;j+=2){
   float u=(1.166f-w*.5f)*j;
   cube(u,1.11f,1.01f,w,2.17f,.082f,0x727779);
   cube((1.17f-w)*j,1.12f,1.06f,.031f,2.21f,.052f,0x252929);
   cube(u,1.79f,1.068f,w,.089f,.035f,0x3a3f41);
   cube(u,.205f,1.068f,w,.217f,.035f,0x3b4041);
   cube(u,.321f,1.068f,w,.044f,.035f,0xa6936b);
   cube(u,1.055f,1.068f,w*.91f,1.29f,.029f,0x696d6e);
   cube(u,1.244f,1.099f,w*.61f,.295f,.021f,0x454545);
   for(int b=0;b<7;b++)cube(u+(.24f-.08f*b)*w,1.241f,1.114f,.046f*w,.227f,.018f,0x282d30);
   for(int a=1;a<7;a++)cube(u,1.81f+a*.049f,1.063f,w,.021f,.022f,0x4d5255);
  }
  for(int j=-1;j<=1;j+=2){
   cube(j*1.207f,1.161f,1.046f,.116f,2.313f,.125f,0x969d9d);
   cube(j*1.21f,1.988f,1.117f,.051f,.337f,.049f,moving||(i&&liftReady())?LIT|0xb2cec3:0x665847);
  }
  cube(0,2.301f,1.022f,2.54f,.121f,.143f,0x828585);
  for(int j=0;j<3;j++)cube(0,2.337f+j*.054f,1.038f,(3-j)*.132f,.034f,.088f,moving||(i&&liftReady())?LIT|0xcce4d5:0x6c706b);
 }
}
static inline U pairBlend(U a,U b,unsigned t){
 const U mask=0xff00ff;
 U rb=(((a&mask)*(256-t)+(b&mask)*t)>>8)&mask;
 U g=(((a&65280)*(256-t)+(b&65280)*t)>>8)&65280;
 return rb|g;
}
static int col0[1600],col1[1600];static U colMix[1600];static float falloff[1600];
static float tapX,tapY;
// Project the impulse once per frame. Equal magnitude in every direction,
// including the foreshortened axis of the floor.
static V hitVector(void){
 return unit(P(sx(stagger.x,stagger.z),sy(stagger.x,0,stagger.z)));
}
static void drawScene(void){
 memset(lights,0,sizeof lights);
 for(int i=total-1;i>=0;i--)perform(people+i,i);
 // One directed impulse, a small rebound and a settled horizon.
 float age=.44f-hit;
 float impulse=.188f*ease(age,.094f,.019f)-.058f*interval(age,.052f,.113f,.128f,.208f)
              +.014f*interval(age,.179f,.226f,.232f,.322f);
 float ripple=shake*(1-.925f*ease(hit,.163f,.272f));
 V push=mul(hitVector(),impulse);
 float jx=ripple*sn(clocktime*75)+push.x;
 float jy=ripple*sn(clocktime*87)+push.z;
 viewKick=hit>0?P(jx,jy):P(0,0);
 cx+=jx;cy+=jy;
 // Project on the same camera sample as the floor, including recoil.
 if(tapTime>0){tapX=px(aim);tapY=py(aim,0);}
 float f=SC/zoom;
 float footX=px(me.p),footY=py(me.p,0),inv=1/sq(zoom);
 float left=MX+cx*SC-W*f*.5f,top=MY+cy*SC-H*f*.5f;
 for(int x=0;x<W;x++){
  float u=clamp(left+f*x,0,MW-2);
  col0[x]=(int)u;colMix[x]=(U)((u-(int)u)*256);
  col1[x]=col0[x]+(colMix[x]>=128);falloff[x]=sq(x-footX)*inv*.157f;
 }
 for(int y=0;y<H;y++){
  float v=clamp(top+f*y,0,MH-2);int line=(int)v*MW;
  U t=(U)((v-(int)v)*256);int nearest=line+(t>=128?MW:0);float radius=1+sq(y-footY)*1.41f*inv*.157f;
  for(int x=0;x<W;x++){
   int k=y*W+x,id=line+col0[x];U p=colMix[x];
   U a=pairBlend(scene[id],scene[id+1],p),b=pairBlend(scene[id+MW],scene[id+MW+1],p);
   U c=albedo[k]=pairBlend(a,b,t);
   int n=nearest+col1[x];
   dep[k]=alt[n];
   U type=scene[n]>>24;
   float close=1/(radius+falloff[x]);
   frame[k]=moon(c,type,close,dep[k]);
  }
 }
 // Inside Command the glass relief table provides the final landmark.
 // Its light only reaches the room containing the table.
 if(mark && drop<.999f && absf(px(P(4.91f,4.47f))-W*.5f)<W*.5f+zoom*4){
  int l=max(0,px(P(4.91f,4.47f))-zoom*3.73f),r=min(W,px(P(4.91f,4.47f))+zoom*3.73f);
  for(int y=0;y<H;y++)for(int x=l;x<r;x++){
   int k=y*W+x;
   float h=dep[k]/2048.f-4;
   V at=inverse(cx+(x-W*.5f)/zoom,cy+(y-H*.5f)/zoom,h);
   float u=absf(at.x-4.91f),v=absf(at.z-4.47f);
   if(u>3.2f||v>2.93f||at.z>6.67f)continue;
   float f=sq(sat(1-sq(u*.32f)-sq(v*.374f)))*.236f;
   if(h>1&&u<1.14f&&v<.71f)f+=.46f;
   U c=albedo[k];
   frame[k]=plus(frame[k],f*R(c)*.82f,f*G(c),f*B(c)*1.06f);
  }
 }
 if(drop<.999f){

 for(int i=1;i<total;i++)if((!people[i].dead||(i==victim&&action<beat.finish+.065f))&&people[i].kind==1)torch(people+i);

 }
 stride=W;rows=H;ox=W*.5f-cx*zoom;oy=H*.5f-cy*zoom;scale=zoom;
 if(drop<.999f){joinery();fragments();}
 if(drop>.001f)for(int k=0;k<W*H;k++){
  frame[k]=tone(frame[k],1-drop);
  if(drop>.18f)dep[k]=surfaceDepth[k]=0;
 }
 shaft();
 // Include moving doors and the elevator cage in foreground cutaway tests.
 memcpy(surfaceDepth,dep,W*H*sizeof(int16_t));
 // A tap substitutes the next selection immediately. Let the last few
 // frames of a deliberate close-range tap stay readable at contact.
 selected=mode==RUN?tracked:0;
 selectionStrength=1;
 if(mode==RUN&&!selected&&victim&&selectedOnContact&&contactAge<.225f){
  selected=victim;
  selectionStrength=1-ease(contactAge,.07f,.225f);
 }
 selL=W;selT=H;selR=selB=-1;
 for(int i=total-1;i>=0;i--)if(!i||drop<.66f)drawPerformer(people+i,i);
 drawing=-1;
 if(drop<.6f)for(int i=1;i<total;i++){
  Actor*g=people+i;
  if(g->kind!=1||(g->dead&&i!=victim)||absf(px(g->p)-W*.5f)>W*.5f+zoom||absf(py(g->p,1)-H*.5f)>H*.5f+zoom)continue;
  Vec o=lampsAt[i];Screen p=project(o);
  int x=p.x,y=p.y;if(x<0||x>=W||y<0||y>=H)continue;
  if(dep[y*W+x]>(o.y+4.066f)*2048)continue;
  float light=lights[i].gain*(i==victim?1-.43f*ease(action,beat.contact-.125f,beat.contact):1);
  float alarm=i==victim?alarmAt(action):g->awake?1:g->awareness*.65f;
  glow(x,y,.87f*zoom,light*69,light*(46-alarm*37),light*(36-alarm*29));
  glow(x,y,.266f*zoom,light*171,light*(125-alarm*92),light*(103-alarm*71));
 }
 if(victim&&beatAccent(action)>.001f){
  float reflection=beatAccent(action);
  Screen p=project(tipAt);
  glow(p.x,p.y,.235f*zoom,reflection*89,reflection*103,reflection*113);
 }
 if(hit>.327f){
  float flare=ease(hit,.327f,.437f);
  V origin=sub(me.p,mul(stagger,.104f));
  glow(px(origin),py(origin,1.16f),zoom*.76f,flare*130,flare*48,flare*30);
  float spark=ease(hit,.399f,.433f);
  glow(px(origin),py(origin,1.16f),zoom*.36f,spark*173,spark*131,spark*94);
 }
 if(victim&&impact>0&&hit<.34f){
  V v=people[victim].p;float t=sat(impact/.061f);
  glow(px(v),py(v,1.48f),.445f*zoom,113*t,63*t,39*t);
 }
 for(int i=0;i<8;i++)if(bullet[i].time>0){
  Trail b=bullet[i];float t=b.time/.108f;
  line3(b.from,1.34f,b.to,1.01f,0xffda9b,t,1);
  glow(px(b.from),py(b.from,1.31f),zoom*2,180*t,111*t,53*t);
 }
 if(drop<.4f)weather();
 cx-=jx;cy-=jy;
}
// Two offset waves on the native pixel grid. The leading edge responds
// immediately. The fainter echo becomes visible as the finger lifts.
static void tapRipples(void){
 if(tapTime<=0||mode!=RUN||tracked)return;
 float age=TAP_TIME-tapTime,scale=clamp(zoom/(42.6f*CAMERA_SCALE),.88f,1.32f);
 float a=sat(age/.46f),b=sat((age-.09f)/.46f);
 float outer=scale*(22-17*sq(1-a)),inner=scale*(16-12*sq(1-b));
 float lead=1-ease(age,.057f,.46f);
 float echo=.88f*ease(age,.09f,.136f)*(1-ease(age,.18f,TAP_TIME));
 float width=(.88f-.32f*a)*scale,thin=(.77f-.26f*b)*scale;
 float pad=outer+2;
 int x0=max(0,tapX-pad),x1=min(W,tapX+pad+1);
 int y0=max(0,tapY-pad*.78f),y1=min(H,tapY+pad*.78f+1);
 for(int y=y0;y<y1;y++)for(int x=x0;x<x1;x++){
  int k=y*W+x;
  if(dep[k]!=surfaceDepth[k]||dep[k]<8000)continue;
  float r=root(sq(x+.5f-tapX)+sq((y+.5f-tapY)/.78f));
  float front=lead*sat(.5f+width-absf(r-outer));
  float back=echo*sat(.5f+thin-absf(r-inner));
  float cover=max(front,back);
  if(cover>0)frame[k]=blend(frame[k],0xffffff,cover)&0xfcfcfc;
 }
}
// One native pixel of white at the silhouette, with partial coverage at
// diagonals. Never paint over the agent or over a nearer guard.
static void showSelection(void){
 if(!selected||selR<selL)return;
 U tag=(U)(selected+1)<<24;
 float strength=selectionStrength;
 int x0=max(0,selL-1),y0=max(0,selT-1),x1=min(W-1,selR+1),y1=min(H-1,selB+1);
 for(int y=y0;y<=y1;y++)for(int x=x0;x<=x1;x++){
  int k=y*W+x;
  if(albedo[k]==tag){
   U c=frame[k];
   U white=blend(tone(c,1.24f),0xffffff,.096f);
   frame[k]=blend(c,white,strength)&0xfcfcfc;
   continue;
  }
  if(albedo[k]>>24)continue;
  int l=x>0,r=x+1<W,t=y>0,b=y+1<H;
  int edge=(l&&albedo[k-1]==tag)||(r&&albedo[k+1]==tag)||
           (t&&albedo[k-W]==tag)||(b&&albedo[k+W]==tag);
  if(!edge&&!(t&&((l&&albedo[k-W-1]==tag)||(r&&albedo[k-W+1]==tag)))&&
            !(b&&((l&&albedo[k+W-1]==tag)||(r&&albedo[k+W+1]==tag))))continue;
  frame[k]=blend(frame[k],0xffffff,strength*(edge?1:.43f))&0xfcfcfc;
 }
}
#include "impression.h"

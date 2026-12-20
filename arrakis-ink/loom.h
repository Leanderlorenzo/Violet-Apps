// A stack of offset rings cut along the local frame of a sleeve, cowl
// or plate. A gathered lip catches the sun, its tucked edge falls in ink.
// The creases stay attached to the bone through every pose.
typedef struct {float y,r,light;} Fold;
static void gather(Frame a,float w,float b,const Fold *cut,int rows,int n,float seed,float wrinkle,float slope,U colour){
 V last[25],prev={0},corner={0};
 loop(j,rows){
  float t=(float)j/(rows-1);
  loop(i,n+1){
   float u=TAU*i/n,dx=sn(u),dz=cs(u);
   float fold=.64f*sn(5*u+seed+t)+.31f*sn(8*u-t*2)+.15f*cs(13*u+.7f+seed);
   float ridge=wrinkle*(fold+.31f*cs(3*u-7*t));
   float r=cut[j].r*(1+ridge);
   float sweep=sn(2*u+seed+1.18f*t);
   float y=cut[j].y+slope*(dx*.62f+dz*.47f+.36f*sweep+.12f*fold)*min(1,r*1.3f);
   V p=project(at(a,w*dx*r,y,b*dz*r));
   if(i&&j){
    float light0=.53f+.47f*dot(sun,norm(add(mul(a.x,sn(u-PI/n)),mul(a.z,cs(u-PI/n)))));
    float val=(light0+.13f*fold+.51f*ridge+.16f*(cut[j-1].r-r))*cut[j].light;
    quad(corner,last[i],p,prev,light(colour,max(.035f,val),a.d));
   }
   if(j)corner=last[i];
   prev=last[i]=p;
  }
 }
}
static Frame shiftFrame(Frame a,float x,float y,float z){a.p=at(a,x,y,z);return a;}
static void sleeve(Frame a,V p,V b,float width,U dye,float seed,int leg){
 V q=at(a,p.x,p.y,p.z),r=at(a,b.x,b.y,b.z);
 V along0=sub(r,q),n=norm(along0),x=norm(cross(n,a.z));
 float size=len(a.y);
 Frame f={q,mul(x,size),along0,mul(cross(n,x),size),a.d};
 static const Fold pleat[]={{-.04f,.83f},{.12f,1,1},{.34f,1.04f,.87f},{.52f,.92f,1.12f},{.55f,.86f,.12f},{.66f,.97f,.8f},{.76f,.87f,1.35f},{.81f,.80f,.16f},{.94f,.89f,.99f},{1.04f,.65f,.54f}};
 static const Fold wrap[]={{-.03f,.94f},{.15f,1.05f,1.19f},{.25f,.95f,.78f},{.34f,.97f,.29f},{.42f,1,1.1f},{.61f,.81f,.85f},{.65f,.87f,.22f},{.73f,.87f,1.18f},{.91f,.73f,.6f},{1,.80f,.25f}};
 gather(f,width,width*1.08f,leg?pleat:wrap,COUNT(pleat),9,seed,.066f,.092f,dye);
}
static void headCloth(Frame a,float seed,U dye,int detail){
 static const Fold wrap[]={
  {-.077f,.67f},{-.037f,1.14f,.68f},{.005f,1.03f,1.1f},{.017f,.93f,.26f},
  {.064f,1.02f,.91f},{.084f,.99f,1.21f},{.096f,.94f,.19f},{.132f,.93f,.61f},
  {.204f,1,.39f},{.228f,1.07f,1.27f},{.238f,1.01f,.63f},{.278f,.89f,.99f},
  {.301f,.67f,1.38f},{.32f,.37f,1.2f},{.326f,0,1.53f}};
 gather(shiftFrame(a,0,0,-.008f),.177f,.198f,wrap,COUNT(wrap),detail?20:11,seed,.044f,.023f,dye);
 // The tied shawl descends diagonally over the breast.
 static const Fold shawl[]={
  {-.31f,.45f},{-.243f,.72f,.89f},{-.203f,.86f,1.13f},{-.191f,.83f,.12f},
  {-.119f,1,.93f},{-.088f,.97f,1.2f},{-.063f,.89f,.36f},{-.035f,1,1},
  {.019f,.91f,1.18f},{.039f,.78f,.58f},{.072f,.66f,.84f}};
 gather(shiftFrame(a,0,0,-.009f),.292f,.246f,shawl,COUNT(shawl),detail?19:11,seed*.37f,.073f,-.083f,dye);
}
static void cuirass(Frame a,int guard,U dye){
 static const Fold plate[]={{.105f,.71f},{.185f,.78f,.72f},{.221f,.73f,1},{.241f,.84f,.26f},{.304f,.93f,1.12f},{.342f,.97f,.85f},{.348f,.93f,.26f},{.392f,1,1.21f},{.47f,1,.99f},{.525f,.88f,1.31f},{.56f,.62f,1.19f}};
 gather(a,.257f,.181f,plate,COUNT(plate),16,.3f,.024f,.024f,dye);
 static const Fold shoulder[]={{-.096f,.98f},{-.082f,1,1.07f},{-.07f,.92f,.26f},{-.02f,.99f,.82f},{.043f,.95f,.94f},{.094f,.72f,1.14f},{.115f,.4f,1.22f},{.121f,0,1.45f}};
 for(int m=-1;m<=1;m+=2){
  Frame cap=shiftFrame(a,.252f*m,.431f,0);
  tilt(&cap,0,.245f*m);
  gather(cap,guard?.134f:.141f,.162f,shoulder,COUNT(shoulder),12,m,.035f,-m*.013f,dye);
 }
}
static void helmet(Frame a,int guard,U colour){
 static const Fold dome[]={{-.029f,.81f},{.069f,.97f,.77f},{.142f,.96f,1.01f},{.197f,.98f,.69f},{.227f,1,.27f},{.24f,1.03f,1.07f},{.273f,.95f,.93f},{.306f,.76f,1.1f},{.327f,.49f,1.49f},{.338f,0,1.52f}};
 gather(a,.181f,.195f,dome,COUNT(dome),16,guard,.018f,guard?.016f:.006f,colour);
 if(guard){
  static const Fold crest[]={{.22f,.98f},{.236f,1,.45f},{.26f,1,1.25f},{.277f,.92f,1.36f}};
  gather(a,.197f,.202f,crest,COUNT(crest),12,2,.019f,-.017f,colour);
 }
}

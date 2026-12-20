// Two parallel bands follow each letter through the bends. Cache the
// distance to the centre line once, then cut the counters at screen scale.
static const char *letters[]={
 "0821q305168m1555","080040q6062q644404m44q6466q684808","6020q000206q082868",
 "080030q606466q683808","60000868m0444","600008m0444",
 "6020q000206q082848q68666434","0008m6068m0464","3038","6065q6838q0806",
 "0008m600468","0005q083868","0800346068","08006860","30q000305q0838q686563q6030",
 "080040q6062q644404","30q000404q0838q6864q6030m4568","080040q6062q644404m3468",
 "6020q0002q042444q6466q684808","0060m3038","0005q0838q686560","003860",
 "0018345860","0068m0860","003460m3438","00600868",
 "30q000305q0838q686563q6030","123038","02q002040q6062q636334q050868","0040q6062q644424m44q6466q684808",
 "000565m5058","60000444q6466q684808","6020q000205q0838q6866q644404","006018",
 "30q0002q0434q6462q6030m34q6466q6838q0806q0434","0828q68656030q0002q042464",
 "0660","0464","3838"
};
static B glyphs[COUNT(letters)][113][93];
static int glyph(char c){
 if(c>='A'&&c<='Z')return c-'A';
 if(c>='0'&&c<='9')return 26+c-'0';
 return c=='/'?36:c=='-'?37:c=='.'?38:-1;
}
static void etch(int g,float x,float y,float u,float v0){
 x=x*10+16;y=y*10+16;u=u*10+16;v0=v0*10+16;
 float dx=u-x,dy=v0-y,scale=1/max(.001f,dx*dx+dy*dy);
 int end=min(112,max(y,v0)+16),right=min(92,max(x,u)+16);
 for(int j=max(0,fl(min(y,v0))-16);j<=end;j++)for(int i=max(0,fl(min(x,u))-16);i<=right;i++){
  float k=sat(((i-x)*dx+(j-y)*dy)*scale);
  float r=root(sq(i-x-dx*k)+sq(j-y-dy*k));
  B*a=&glyphs[g][j][i];*a=min(*a,ri(15*r));
 }
}
static void alphabet(void){
 loop(g,COUNT(letters)){
  loop(j,113)loop(i,93)glyphs[g][j][i]=255;
  const char*t=letters[g];float x=*t++-'0',y=*t++-'0';
  while(*t){
   int curve=*t=='q',lift=*t=='m';if(curve||lift)t++;
   float a=*t++-'0',b=*t++-'0';
   if(curve){
    float c=*t++-'0',d=*t++-'0',u=x,v0=y;
    for(int k=1;k<=14;k++){
     float f=k/14.f,s=mix(mix(x,a,f),mix(a,c,f),f),r=mix(mix(y,b,f),mix(b,d,f),f);
     etch(g,u,v0,s,r);u=s;v0=r;
    }
    x=c;y=d;
   }else{if(!lift)etch(g,x,y,a,b);x=a;y=b;}
  }
 }
}
static const U ivory=0xfff7e8,punch=0xf63c30,slate=0x221a2a;
static int narrow(char c){return c=='I'||c=='.';}
static void type(const char*s,float x,float y,float h,float gap,int align,U col,int split){
 float span=0,k=h/(split?102:94),b=split?12.48f:7.7f;
 for(const char*t=s;*t;t++)span+=(!narrow(*t)?(*t==' '?35:60):0)*k+2*b*k+gap;
 x-=(span-gap)*align*.5f;
 float top=y-56*k;
 for(;*s;s++){
  int g=glyph(*s),thin=narrow(*s);
  float left=x+(b-16-(thin?30:0))*k;
  if(g>=0){
   int y0=max(0,ri(top)),y1=min(H,ri(top+112*k));
   int x0=max(0,ri(left)),x1=min(W,ri(left+92*k));
   for(int j=y0;j<y1;j++){
    int yy=bounded(ri((j-top)/k),0,112);
    for(int i=x0;i<x1;i++){
     int xx=bounded(ri((i-left)/k),0,92);
     float d=glyphs[g][yy][xx]/15.f;
     if(split){
      // Flat cuts on the two tracks, as at the tips of the S.
      if(*s=='S'&&yy<31)d=max(d,xx-83.f);
      if(*s=='S'&&yy>81)d=max(d,10.f-xx);
      if(*s=='L'&&xx>58)d=max(d,xx-83.f);
      if(*s=='I'||*s=='U'||(*s=='L'&&xx<38))d=max(d,9.f-yy);
      if(*s=='I'||*s=='P')d=max(d,yy-103.f);
     }
     float coverage=sat((b-d)*k+.57f);
     int p=j*W+i;
     if(split){
      U ink=blend(0x281726,col,sat((d-1.44f)*k+.49f));
      page[p]=blend(page[p],slate,sat((b+2.55f-d)*k+.46f));
      page[p]=blend(page[p],ink,coverage);
     }else{
      if(col==slate&&(mode==RUN||mode==COUNTDOWN)){
       float border=sat((b-d)*k+1.02f*unit+.5f);
       page[p]=blend(page[p],ivory,border*.84f);
      }
      page[p]=blend(page[p],col,coverage);
     }
    }
   }
  }
  x+=(thin?0:*s==' '?35:60)*k+2*b*k+gap;
 }
}
static void text(const char*s,float x,float y,float h,float extra,int align,U ink){if(ink==slate&&mode==TITLE&&y>H*.6f)type(s,x,y+.84f*unit,h*unit,extra*unit,align,0xffebdc,0);
 type(s,x,y,h*unit,extra*unit,align,ink,0);}
static char phrase[128];static int at0;
static void put(const char*s){while(*s&&at0<118)phrase[at0++]=*s++;phrase[at0]=0;}
static void number(int a){if(a>=10)number(a/10);phrase[at0++]='0'+a%10;phrase[at0]=0;}
enum{NONE,START,HALT,CONTINUE,RETRY,MUTE,MENU,HOME,REPLAY};
typedef struct{float x,y,w,h;} Rect;
static Rect region(int id){
 float h=45*unit,w=216*unit;
 if(id==HOME&&studio&&(mode==TITLE||mode==RESULT||mode==PAUSED))return(Rect){38*unit,27*unit,74*unit,h};
 if(id==START&&mode==TITLE)return(Rect){cx,H*.291f,w,h};
 if(id==HALT&&(mode==RUN||mode==COUNTDOWN))return(Rect){W-24*unit,28*unit,48*unit,50*unit};
 if(mode==PAUSED&&id>=CONTINUE&&id<=MENU)
  return(Rect){cx,H*.408f+(id-CONTINUE)*min(53*unit,H*.123f),w,min(h,H*.116f)};
 if(mode==RESULT){
  if(id==REPLAY)return(Rect){cx,H*.762f,w,h};
  if(id==MENU)return(Rect){cx,H*.849f,w,h};
 }
 return(Rect){0};
}
float bounds(int i,int n){
 Rect a=region(i);
 return n==0?(a.x-a.w*.5f)/W:n==1?(a.y-a.h*.5f)/H:n==2?a.w/W:a.h/H;
}
static void choice(int id,const char*s,float h,U col){
 Rect a=region(id);if(!a.w)return;
 int touch=hot==id;
 text(s,a.x,a.y+(pressed==id?unit*1.24f:0),h,touch?1.8f:1.3f,1,touch?punch:col);
}
static void wash(U c,float t){loop(i,W*H)page[i]=blend(page[i],c,t);}
static void wordmark(const char*s,float y,float h){
 type(s,cx,H*y+1.5f*unit,W*h,W*.009f,1,slate,1);
 type(s,cx,H*y,W*h,W*.009f,1,punch,1);
}
static void hud(void){
 at0=0;number(fl(ship.p.z));put(" M");
 text(phrase,17*unit,31*unit,15,1.8f,0,slate);
 at0=0;number(ri(ship.speed*3.6f));put(" KM/H");
 text(phrase,17*unit,50*unit,9.1f,1.26f,0,slate);
 // Set the live place in the double-line lettering of the title.
 // Keep the field size small and fixed while the numerator settles.
 float beat=sn(PI*placePulse/.32f);
 at0=0;number(place);
 type(phrase,cx-8*unit,(36-2*beat)*unit,(29+3*beat)*unit,0,1,punch,1);
 at0=0;put("/");number(N);
 text(phrase,cx+8*unit,44*unit,11,1.2f,0,slate);
 choice(HALT,"II",14,slate);
 if(checkT>.1f)text("CLOSE PASS",cx,H*.21f-(.64f-checkT)*11*unit,11,1.5f,1,slate);
 if(hitT>.12f)text(wingLost?"WING LOST":"IMPACT",cx,H*.252f,11,1.8f,1,slate);
}
static void dial(void){
 if(white>.002f)wash(0xfff2df,white*(calm?.12f:.79f));
 if(mode==COUNTDOWN||mode==RUN){
  hud();
  if(mode==COUNTDOWN)text(mobile?"DRAG TO STEER":"A / D TO STEER",cx,H*.181f,11,1.65f,1,slate);
  return;
 }
 if(mode==COAST)return;
 if(mode==TITLE){
  wordmark("SUNSLIP",.193f,.159f);
  choice(START,mobile?"TAP TO FLY":"SPACE TO FLY",12.1f,slate);
  if(file.record>0){at0=0;put("BEST  ");number(fl(file.record));put(" M");text(phrase,cx,H*.37f,9.1f,1.5f,1,slate);}
 }else{
  wash(0x211420,mode==RESULT?.56f:.73f);
  if(mode==PAUSED){
   wordmark("PAUSED",.25f,.157f);
   choice(CONTINUE,"RESUME",14,ivory);choice(RETRY,"RESTART",12,ivory);
   choice(MUTE,mute?"SOUND OFF":"SOUND ON",12,ivory);choice(MENU,"TITLE",12,ivory);
  }else{
   wordmark("WRECKED",.187f,.138f);
   if(high)text("NEW BEST",cx,H*.285f,10,2.4f,1,ivory);
   at0=0;number(fl(ship.done));put(" M");text(phrase,cx,H*.351f,25,2.74f,1,ivory);
   at0=0;number(peak);put(" KM/H");text(phrase,cx,H*.418f,10,1.6f,1,ivory);
   at0=0;number(ship.passes);put(ship.passes==1?" CLOSE PASS":" CLOSE PASSES");text(phrase,cx,H*.453f,9.4f,1.48f,1,ivory);
   choice(REPLAY,"FLY AGAIN",14,ivory);choice(MENU,"TITLE",11,ivory);
  }
 }
 if(mode==TITLE||mode==PAUSED){
  U c=mode==TITLE?slate:ivory;
  text(mobile?"DRAG TO STEER":"A / D  STEER",cx,H*.872f,10,1.4f,1,c);
  text(mobile?"UP  BOOST     DOWN  BRAKE":"W  BOOST     S  BRAKE",cx,H*.91f,9,1.3f,1,c);
 }
 choice(HOME,"HOME",9,mode==TITLE?slate:ivory);
}

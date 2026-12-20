// Single menu layout in game pixels. The renderer, native taps and
// real browser buttons all use these bounds, at every pixel density.
enum {REST,GUIDE,PREFERENCES};
enum {NOTHING,PRIMARY,INSTRUCTIONS,OPTIONS,START_OVER,AUDIO_SETTING,
      MOTION_SETTING,SKY_SETTING,RETURN_MENU,REPLACE_HUNT,KEEP_HUNT,PAUSE_HUNT,REPLAY};
static int panel,emphasis;
static void decimal(double v);
typedef struct {float x,y,w,h;} Region;
static float uiSize(void){
 return min(W/360.f,H/568.f)*(wide?1.34f:1);
}
static float titleHeight(void){
 return wide?min(.083f*W,.162f*H):min(.149f*W,.132f*H);
}
static float editionY(void){
 return H*(wide?.14f:.127f)+titleHeight()*.5f+uiSize()*14.f;
}
static Region menuArea(int id){
 float k=uiSize(),h=55*k,w=201*k;
 float space=min(.103f*H,64*k),row=min(47*k,space*.87f);
 float mid=.442f*H;
 if(mode==COVER&&id==PRIMARY&&!webTurns){
  return (Region){wide?W*.24f:CX,max(H*.233f,editionY()+k*37.f),w*.94f,h*.91f};
 }
 if(mode==LOST&&id==REPLAY&&!webTurns)return (Region){CX,H*.71f,w,h};
 if(mode==PLAY&&id==PAUSE_HUNT&&!webTurns&&!noHud){
  float r=min(.16f*W,max(48*k,98*unit));
  return (Region){W-r*.5f,r*.5f,r,r};
 }
 if(mode==CONFIRM&&!webTurns){
  if(id==REPLACE_HUNT)return (Region){CX,.564f*H,w,h};
  if(id==KEEP_HUNT)return (Region){CX,.564f*H+space*1.32f,w,row};
 }
 if(mode!=PAUSE)return (Region){0};
 if(panel==REST){
  if(id==PRIMARY)return (Region){CX,mid,w,h};
  if(id==INSTRUCTIONS)return (Region){CX,mid+space*1.19f,w,row};
  if(id==OPTIONS)return (Region){CX,mid+space*2.08f,w,row};
  if(id==START_OVER)return (Region){CX,mid+space*3.55f,w,row};
 }else{
  if(id==RETURN_MENU)return (Region){CX,H*.814f,w,h*.91f};
  if(panel==PREFERENCES&&id>=AUDIO_SETTING&&id<=SKY_SETTING)
   return (Region){CX,.478f*H+(id-MOTION_SETTING)*space*1.27f,280*k,54*k};
 }
 return (Region){0};
}
float menuRect(int id,int field){
 Region b=menuArea(id);
 return field==0?(b.x-b.w*.5f)/W:field==1?(b.y-b.h*.5f)/H:field==2?b.w/W:b.h/H;
}
static int tapZone(float x,float y){
 for(int id=PRIMARY;id<=REPLAY;id++){
  Region a=menuArea(id);
  if(a.w&&absf(x-a.x)<=a.w*.5f&&absf(y-a.y)<=a.h*.5f)return id;
 }
 return NOTHING;
}
void menuFocus(int id,int down){
 hover=id;emphasis=down;
}
// Only the lettering changes on focus and press. Keep the full hit area.
static void primaryText(void){
 Region a=menuArea(PRIMARY);
 if(!a.w)return;
 int paused=mode==PAUSE,hot=hover==PRIMARY,down=hot&&emphasis;
 float k=uiSize(),lift=reduced?0:down?1.3f:hot?-.65f:0;
 U ink=paused?(hot?0xffedc5:0xffc984):(hot?0x865126:lead);
 inscription(a.x,a.y+lift*k,(paused?22.5f:17.6f)*k,(paused?3.75f:3.1f)*k,
             paused?"RESUME":"BEGIN",0,1,1,ink,a.w*.9f);
}
// Cut a low, gently worn bevel into the button. Light and the tiny
// cast shadow follow the height of the edge as it is pressed.
static float rim(float a,float b,float x,float y,float r){
 float dx=absf(x)-a+r,dy=absf(y)-b+r;
 return r-min(max(dx,dy),0)-root(max(0,dx)*max(0,dx)+max(0,dy)*max(0,dy));
}
static void seal(int id,const char*name){
 Region b=menuArea(id);if(!b.w)return;
 int hot=hover==id,held0=hot&&emphasis;
 float k=b.h/54.f,drop=held0?2.6f:hot&&!reduced?-.84f:0;
 float cx=b.x,cy=b.y+drop*k;
 float w=b.w*.5f,h=b.h*.5f,z=held0?.74f:3.05f;
 U face0=0xffdfaa,face1=0xe4b77d;
 U edge0=0x865633;
 int l=max(0,fl(cx-w-6*k)),r=min(W,fl(cx+w+6*k+1)),t=max(0,fl(cy-h-5*k)),end=min(H,fl(cy+h+9*k+1));
 for(int j=t;j<end;j++)for(int i=l;i<r;i++){
  float x=(i+.5f-cx)/k,y=(j+.5f-cy)/k,u=x*k/w,v0=y*k/h;
  float notch=.42f*sn(x*.121f+.7f*sn(.39f*x))+.18f*sn(x*.67f+y*.5f);
  float q=x+.19f*sn(y*.72f),s=y+notch;
  float d=rim(w/k-1,h/k-2,q,s,9);
  float depth0=rim(w/k-1,h/k-2,q,s-z,9);
  int p=j*W+i;
  float shade0=ramp(-4.6f,1,depth0)*.39f;
  U under=blend(page[p],0x1b100b,shade0);
  under=blend(under,edge0,sat(.5f+k*depth0));
  if(d>-.88f/k){
   float spec=(.53f-.24f*v0-.093f*u+.056f*sn(4*u+v0)+.037f*sn(11*u+7*v0)+.035f*sn(.5f*x-.12f*y));
   U ink0=blend(face1,face0,spec);
   if(hot)ink0=blend(ink0,0xfff1c8,held0?.13f:.29f);
   float edge=ramp(2.55f,.13f,d);
   float a=sat(.50f-.58f*v0-.15f*u);
   ink0=blend(ink0,blend(edge0,0xfff3cf,a),edge*.8f);
   under=blend(under,ink0,sat(.5f+k*d));
  }
  page[p]=under;
 }
 inscription(cx,cy-.25f*k,20.5f*k,2.55f*k,name,0,1,1,0x302016,b.w*.8f);
}
static void actionText(int id,const char*name,int low){
 Region a=menuArea(id);float k=uiSize();int hot=id==hover;
 U color=hot?0xffcb81:low?0xe3caae:ivory;
 inscription(CX,a.y+(hot&&emphasis?k:0),k*(low?14.8f:16.4f),k*(hot?2.45f:2.09f),name,0,1,1,color,a.w);
}
static void menuPair(float y,const char*left,const char*right,float sz,int hot){
 float k=uiSize(),a=k*137;
 inscription(CX-a,y,sz*k,1.1f*k,left,0,0,1,ivory,a*.96f);
 inscription(CX+a,y,sz*k,1.08f*k,right,0,2,1,hot?0xffe6ab:0xf6be7e,1.15f*a);
}
static void menu(void){
 float k=uiSize();
 wash(blend(lead,0x160f0c,.75f),.816f);
 if(mode==CONFIRM){
  inscription(CX,H*.28f,35*k,4*k,"NEW HUNT?",1,1,1,ivory,W*.89f);
  inscription(CX,H*.391f,14*k,1.27f*k,"THIS REPLACES YOUR CURRENT HUNT",0,1,1,ivory,W*.86f);
  seal(REPLACE_HUNT,"START OVER");actionText(KEEP_HUNT,"CANCEL",0);return;
 }
 if(panel==REST){
  inscription(CX,H*.207f,43*k,5.3f*k,"PAUSED",1,1,1,ivory,W*.83f);
  indexBuf=0;decimal(mass);put(" M    /    ");num(total());put(" EATEN");
  inscription(CX,H*.207f+49*k,14*k,1.59f*k,textBuf,0,1,1,0xefcb9e,W*.85f);
  primaryText();
  actionText(INSTRUCTIONS,"CONTROLS",0);actionText(OPTIONS,"SETTINGS",0);
  actionText(START_OVER,"NEW HUNT",1);
  return;
 }
 inscription(CX,H*.175f,34*k,3.7f*k,panel==GUIDE?"CONTROLS":"SETTINGS",1,1,1,ivory,W*.865f);
 if(panel==GUIDE){
  float top=H*.30f,dy=H*.081f;
  menuPair(top,"STEER",touch?"SLIDE SIDEWAYS":"A  /  D",14,0);
  menuPair(top+dy,touch?"SURGE":"SPEED",touch?"SLIDE UP":"W  /  S",14,0);
  menuPair(top+2*dy,"DIVE",touch?"PULL DOWN":"HOLD SPACE",14,0);
  menuPair(top+3*dy,"BREACH",touch?"RELEASE":"RELEASE SPACE",14,0);
  inscription(CX,H*.643f,13*k,1.1f*k,"SHAKE OFF A RIDER",0,1,1,0xf8c991,W*.86f);
  inscription(CX,H*.695f,13*k,1.1f*k,touch?"PULL DOWN AND ROCK LEFT AND RIGHT":"HOLD SPACE AND ALTERNATE A AND D",0,1,1,ivory,W*.88f);
 }else{
  for(int id=AUDIO_SETTING;id<=SKY_SETTING;id++){
   Region a=menuArea(id);
   const char*value=id==AUDIO_SETTING?(mute?"OFF":"ON"):id==MOTION_SETTING?(reduced?"REDUCED":"FULL"):skyName[phaseOfDay];
   menuPair(a.y,id==AUDIO_SETTING?"SOUND":id==MOTION_SETTING?"MOTION":"SKY",value,15.2f,hover==id);
  }
 }
 seal(RETURN_MENU,"BACK");
}

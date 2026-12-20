// The centre of each stroke is present from frame one. Heavy strokes
// take on ink once, without a looping highlight or scattered pixels.
static float typeAge;
static int typeMode=-1;
static const char *previousHint;
static float hintStart;
static void tickLetters(float dt){
 if(mode!=typeMode){typeMode=mode;typeAge=0;previousHint=0;}
 typeAge+=clamp(dt,0,.116f);
}
static int glyph(char c){return c>='A'&&c<='Z'?c-'A':c>='0'&&c<='9'?26+c-'0':c=='-'?36:c=='/'?37:c=='.'?38:c=='*'?39:40;}
static const Glyph *cut(int h){return alphabet[h==7?0:h==8?1:(h-8)/2];}
static int widthOf(const char*s,int h,int gap){
 const Glyph *face=cut(h);
 int w=0;
 for(;*s;s++)w+=face[glyph(*s)].width+gap;
 return maxf(0,w-gap);
}
static int measure(const char*s,int sp){return widthOf(s,7,sp);}
enum {TEXT_PLAIN,TEXT_SHADE,TEXT_HUD,TEXT_DISPLAY,TEXT_INK};
static void glaze(int x,int y,U c,float strength){
 if((unsigned)x<W&&(unsigned)y<H){
  U *a=&pix[uiIndex(x,y)];*a=tint(*a,c,strength);
  if(uiFactor==2){
   a[1]=tint(a[1],c,strength);
   a[uiStride]=tint(a[uiStride],c,strength);
   a[uiStride+1]=tint(a[uiStride+1],c,strength);
  }
 }
}
// A thin local shadow supports fine lettering on the dune ridges.
static void lettering(int x,int y,const char*s,int h,int gap,U color,int style,float age){
 const Glyph *face=cut(h);
 float weight=1.f/maxf(widthOf(s,h,gap),1);
 int title=style==TEXT_INK,display=title||style==TEXT_DISPLAY;
 int hud=style==TEXT_HUD,shade=hud||style==TEXT_SHADE;
 for(int coat=shade;coat>=0;coat--){
  int pen=x;
  for(const char *p=s;*p;p++){
   Glyph g=face[glyph(*p)];
   float u=(pen-x+g.width*.5f)*weight;
   float ink=display?ss(0,.68f,age-.36f*u):ss(0,.14f,age-.035f*u);
   float body=style==TEXT_PLAIN?1:display?.81f+.19f*ink:.9f+.1f*ink;
   for(int r=0;r<h;r++){
    Stroke bits=inkRows[g.at+r];
    int yy=y+r;
    for(U row=bits.full;row;row&=row-1){
     int j=__builtin_ctz(row);
     int xx=pen+j;
     if(coat){
      if(hud){
       glaze(xx-1,yy,BLACK,.48f);glaze(xx+1,yy,BLACK,.48f);
       glaze(xx,yy-1,BLACK,.46f);
      }
      glaze(xx,yy+1,BLACK,.76f);
     }else{
      float a=body;
      if(display&&!(bits.core&(1u<<j)))a=.18f+.82f*ink;
      glaze(xx,yy,color,a);
     }
    }
   }
   pen+=g.width+gap;
  }
 }
}
static int bestGap(const char*s,int h,int gap,int w){
 while(gap>1&&widthOf(s,h,gap)>w)gap--;
 return gap;
}
static void headerText(int x,int y,const char*s,int h,int gap,U color,int style,float age,int limit){
 limit=minf(limit,W-2*maxf(padL,padR)-10);
 while(h>7&&widthOf(s,h,1)>limit)h=h>12?h-2:h==12?8:7;
 gap=bestGap(s,h,gap,limit);
 int w=widthOf(s,h,gap);
 x=clamp(x-w/2,padL+3,W-padR-w-3);
 lettering(x,y-h/2,s,h,gap,color,style,age);
}
static void label(int x,int y,const char*s,int scale,int sp,U c,int center){
 int h=scale==2?8:7;
 int gap=bestGap(s,h,sp,W-padL-padR-6);
 int w=widthOf(s,h,gap);
 if(center)x-=w/2;
 x=clamp(x,padL+3,W-padR-w-3);
 lettering(x,y,s,h,gap,c,mode==WALK?TEXT_HUD:TEXT_SHADE,typeAge);
}
static void strip(int y,const char*s,U c){
 if(s!=previousHint){previousHint=s;hintStart=typeAge;}
 int w=measure(s,1);
 int x=clamp((W-w)/2,padL+3,W-padR-w-3);
 for(int i=-6;i<=12;i++){
  float a=.54f*ss(9,3,absf(i-3));
  for(int j=-9;j<w+9;j++)glaze(x+j,y+i,BLACK,a*ss(9,0,maxf(-j,j-w)));
 }
 lettering(x,y,s,7,1,c,TEXT_HUD,typeAge-hintStart);
}

// A surface wash for the architecture. Baked once at level load in world space.
// Keep landscape lighting and moving flashlights separate. A recessed ledge
// remains in shadow, but can catch the warm beam as a guard passes.
static inline float tooth(U h){return (hash(h)&65535)*(1.f/65535.f);}
static float wash(float a,float b){
 a+=2048;b+=2048;
 int x=(int)a,y=(int)b;
 U h=x+y*3709u;
 float u=sm(a-x),v=sm(b-y);
 return mix(mix(tooth(h),tooth(h+1),u),mix(tooth(h+3709),tooth(h+3710),u),v);
}
static inline float band(float t,float a,float b){return sm((t-a)/(b-a));}
static U press(U pigment,int f,float y,float x,float z,float ao,int exterior,int k){
 U seed=hash((U)k*0x9e3779b9u);
 float grain=((int)(seed&127)-63)*.00079f;
 float u=f==2?z:x,v=f?y:z;
 float spread=wash(u*1.19f,v*1.53f)-.5f;
 float dry=wash(u*4.28f+32,v*5.59f)-.5f;
 float d=grain*.8f+spread*.138f+dry*.086f;
 float L=ao+d;
 float value=.16f+.23f*band(L,.18f,.27f)+.29f*band(L,.47f,.51f)+.176f*band(L,.723f,.79f)+.18f*band(L,.91f,.97f);
 value=.69f*value+.31f*L;
 // The wet roof retains broad light patches with a hard tide mark.
 if(!level&&!f&&y>.006f&&y<.009f){
  float ripple=wash(x*1.5f,z*13.2f);
  value*=.85f+.25f*band(ripple,.51f,.57f);
 }
 float line=0;
 int side=k%MW;
 if(side&&side+1<MW&&k+MW<MW*MH&&k>=MW){
  int a=alt[k],e=alt[k+1],b=alt[k+MW],r=alt[k-1],t=alt[k-MW];
  int dropRight=a-e,dropDown=a-b;
  float skip=.86f+.135f*dry;
  if(dropDown>132||dropRight>126)line=skip;
  else if(dropDown>42||dropRight>49)line=skip*.73f;
  else if((f!=((scene[k+1]>>24)&3)||f!=((scene[k+MW]>>24)&3))&&y>.012f)line=.64f;
  else if(f&&(a-r>136||a-t>155))line=.37f;
  if(a>8030&&a<8222&&!f&&y>=-.001f&&y<.012f){
   float seam=min(absf(x*2-(int)(x*2+.5f)),absf(z*2-(int)(z*2+.5f)));
   if(seam<.032f&&dry+spread*.49f>-.18f)line=max(line,.44f+.38f*dry);
   if((a-e>=12||a-b>=12)&&y>.006f)line=max(line,.53f);
  }
 }
 // Thin broken cross-strokes on the side of a casing. Their phase is
 // measured along the 3D face so the camera never slides over them.
 if(f&&ao<.72f){
  float a=u*11.1f+v*7.36f+.16f*dry;
  float t=absf(a-(int)(a+.5f));
  if(t<.145f&&dry+spread>.083f)line=max(line,.779f);
 }
 if((seed&2047)<13)line=max(line,.69f);
 if(exterior&&y<-.02f)value*=level>=3?.116f:.59f;
 float r=R(pigment),g=G(pigment),b=B(pigment);
 float gray=(r+g+g+b)*.25f;
 float glow=(pigment&0x8000000)?.15f:0;
 float a=max(.036f,value*(1-line))+glow;
 // A short reflected stroke breaks just before the outside contour.
 if(!f&&y>.19f&&k+MW*2+2<MW*MH&&line<.1f&&dry>-.25f){
  int gap=alt[k]-alt[k+MW*2];
  if(gap>171||alt[k]-alt[k+2]>214)a+=.223f+dry*.311f;
 }
 return rgb((r*1.12f-gray*.12f)*a,(g*1.09f-gray*.09f)*a,(b*1.05f-gray*.05f)*a);
}
static const U shade[][3]={
 {0x090915,0x4a4c6a,0x9daac1}, // midnight above the city
 {0x0c0b19,0x474263,0x8fa4b3},
 {0x110c1c,0x4d3c51,0xb19b96},
 {0x090c18,0x323e58,0x82a09f},
 {0x0c0b1b,0x403c60,0x8d99b2}
};
static U tintTable[3][256];
static void palette(void){
 const U *p=shade[level];
 for(int kind=0;kind<3;kind++)for(int i=0;i<256;i++){
  float t=i/150.f;
  float z=kind==0?.44f:kind==1?1.446f:1.209f;
  float v=z*t;
  tintTable[kind][i]=v<1?blend(p[0],p[1],v):blend(p[1],p[2],sat(v-1));
 }
}
static inline U moon(U c,int type,float close,int h){
 if(type>=128)return blend(0x362230,c,.82f);
 if(!h)return 0x070714;
 int l=(R(c)+G(c)*2+B(c))>>2;
 U dye=tintTable[type][l];
 // Dim only the ambient wash. Flashlights, characters and signs use separate passes.
 float near=.89f*(.739f+.373f*close);
 if(h<=8204&&h>=8010){
  dye=tintTable[0][l];
  near*=.391f;
 }
 if(!type&&h>8204&&h<8216)near*=.85f;
 if(h>8215&&h<8440)near*=.712f;
 if(h<8050)near*=level>=3?.36f:.69f;
 float edge=(float)R(c)-B(c);
 return rgb((R(dye)+edge*.385f)*near,(G(dye)+((int)G(c)-l)*.281f)*near,(B(dye)-edge*.166f)*near+(h>=8120&&h<8204?6.f:0));
}

// Inks are resolved after lighting so they follow moving silhouettes and
// interior seams without stamping an outline onto the flashlight pools.
static inline int weightAt(int k,int r,int b,int l,int t){
 U id=albedo[k]>>24;
 int h=dep[k];
 int right=h-dep[r],down=h-dep[b];
 if(id){
  if(id!=(albedo[r]>>24)||id!=(albedo[b]>>24))return 245;
  if(id!=(albedo[l]>>24)||id!=(albedo[t]>>24))return 71;
  if(right>221||down>251||right< -269||down< -290)return 186;
  if(material[k]!=material[r]||material[k]!=material[b])return 85;
  return 0;
 }
 if((albedo[r]>>24)||(albedo[b]>>24))return 203;
 if((albedo[l]>>24)||(albedo[t]>>24))return 55;
 if(h!=surfaceDepth[k]||h<8690)return 0;
 if(right>230||down>251)return 194;
 if(right>105||down>103)return 132;
 return 0;
}
static void grade(void){
 float iw=2.f/W,ih=2.f/H;
 float lift=mode==PAUSE?.27f:mode==WIN||mode==DOWN?1-.75f*sm((timer-.32f)*1.67f):1-entry*entry*.76f;
 float punch=victim&&hit<.34f?sat(impact*17):0;
 float flashHit=ease(hit,.358f,.429f);
 float pressure=ease(hit,0,.316f);
 float blast=flashHit*.137f;
 V source=mul(hitVector(),-.257f*pressure);
 float shadow[1600];
 for(int x=0;x<W;x++)shadow[x]=sq(x*iw-1);
 for(int y=0;y<H;y++){
  float v=sq(y*ih-1);
  for(int x=0;x<W;x++){
   int k=y*W+x;
   U c=frame[k];
   int pen=weightAt(k,k+(x+1<W),k+(y+1<H?W:0),k-(x>0),k-(y?W:0));
   U h=hash((U)k*31337u);
   if(pen)c=pairBlend(c,0x0c0914,pen*(215+(h&31))>>8);
   float rr=shadow[x]+v;
   float r=R(c),g=G(c),b=B(c);
   float fade=lift*(1-rr*.134f)*(1-punch*min(.5f,.37f*rr));
   float edge=pressure*.278f+(x*iw-1)*source.x+(y*ih-1)*source.z;
   float tint=hit*rr*rr*.44f+max(0,edge)*rr+blast;
   fade*=1+.117f*flashHit-.135f*pressure*rr;
   float strength=.416f+.584f*sat(g*.016f);
   float grain=(((int)((h>>8)&127)-63)*.086f+(((x+y)&1)?2.34f:-2.34f))*strength;
   r+=punch*(r*.37f+4);g+=punch*g*.17f;b+=punch*b*.13f;
   frame[k]=rgb((r+grain+149*tint)*fade,(g+grain-24*tint)*fade,(b+grain-22*tint)*fade);
  }
 }
}

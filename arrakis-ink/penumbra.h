// The caster is projected onto the local tangent plane and depth-tested
// against the curved dune. Retain a crisp contact line under each tread
// and a wider penumbra out toward the end of the cast silhouette.
static void beginCast(void){
 minCastX=W;maxCastX=0;minCastY=H;maxCastY=0;casting=1;
}
static void finishCast(float distance,float size,float strength){
 casting=0;
 if(maxCastX<=minCastX||maxCastY<=minCastY)return;
 float blur=bounded(F*size/max(distance,.5f)*.041f,1,6);
 int k=fl(blur+.5f),half=(k+1)/2;
 int x0=max(0,minCastX-k),x1=min(W,maxCastX+k);
 int y0=max(0,minCastY-k),y1=min(H,maxCastY+k);
 U colour=worldLight(0x2a1516);
 int alpha=fl(strength*(9.42f-2.1f*atten));
 for(int y=y0;y<y1;y++){
  int top=max(0,y-k)*W,bot=min(H-1,y+k)*W;
  int mid=y*W,low=max(0,y-half)*W,high=min(H-1,y+half)*W;
  for(int x=x0;x<x1;x++){
   int a=max(0,x-k),b=min(W-1,x+k),c=max(0,x-half),d=min(W-1,x+half);
   int amount=umbra[mid+x]*4+umbra[high+x]+umbra[low+x]+umbra[mid+c]+umbra[mid+d];
   amount+=umbra[high+c]+umbra[high+d]+umbra[low+c]+umbra[low+d];
   amount+=umbra[top+x]+umbra[bot+x]+umbra[mid+a]+umbra[mid+b];
   if(amount&&depth[mid+x]>.001f)
    page[mid+x]=over(page[mid+x],colour,amount*alpha);
  }
 }
 for(int y=minCastY;y<maxCastY;y++)
  for(int x=minCastX;x<maxCastX;x++)umbra[y*W+x]=0;
}
static void treadShade(V base,float yaw,float scale,int big,float amount){
 V side0=side(dir(yaw));
 float r=big?1.62f:1.39f;
 V qa=project(base);
 if(qa.z<=0)return;
 float width=scale*(r+1.06f),length=scale*(big?3.58f:2.98f);
 V axis=dir(yaw);
 float k=F*qa.z*length*2.31f;
 int x0=max(0,qa.x-k),x1=min(W,qa.x+k+1);
 int y0=max(0,qa.y-k),y1=min(H,qa.y+k+1);
 V o=sub(cam,base);
 U colour=worldLight(0x1f1012);
 for(int y=y0;y<y1;y++)for(int x=x0;x<x1;x++){
  int n=y*W+x;float d=depth[n];
  if(d<.003f)continue;
  float horiz=(x-CX)/F;
  V p=along(o,along(fwd,right,horiz),1/d);
  float u=absf(dot(p,side0)),v=absf(dot(p,axis));
  if(u>=width||v>=length)continue;
  float e=sat((length-v)/(scale*.89f));
  float edge=sat((width-u)/(.84f*scale));
  float under=sq(sat(1-sq((u/scale-r)*.96f)));
  page[n]=blend(page[n],colour,amount*e*edge*(.46f+.371f*under));
 }
}

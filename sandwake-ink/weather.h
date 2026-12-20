// Sand in suspension. Sample the world at two distances along each
// camera ray. Wind pushes the near layer faster than the higher bank.
// Composite with the actual depth of the first surface hit by that ray.
static void squall(void){
 if(!inStorm()||mode==TITLE)return;
 float focal=depthOf(hero.p), near=minf(6,focal*.9f), far=focal+15;
 float density=storm*storm*(.79f+.29f*gust);
 U umber=sand[42],ochre=tint(sand[109],fog,.47f);
 float grid[MAXW/4+2][2];
 for(int row=0;row<H+4;row+=4){
  for(int x=0;x<W+4;x+=4){
   float u=(x-mid)*ca/F+sa,w=(hor-row)/F;
   float high=noise((cam.x+u*far-drift*.54f)*.076f,(cam.y+w*far)*.162f+.04f*cam.z);
   float curl=noise((cam.x+u*near-drift)*.34f,(cam.y+w*near)*1.03f+high+.11f*cam.z);
   float billow=noise((cam.x+u*near-drift*1.08f)*.61f,(cam.y+w*near)*4.26f+curl*1.47f);
   grid[x/4][(row/4)&1]=.57f*high+.29f*curl+.14f*billow;
  }
  if(!row)continue;
  int i=(row/4)&1;
  for(int y=row-4;y<minf(H,row);y++){
   float f=1-(row-y)*.25f;
   float a=mix(grid[0][1-i],grid[0][i],f);
   for(int x=0;x<W;x+=4){
    float b=mix(grid[x/4+1][1-i],grid[x/4+1][i],f);
    for(int j=0;j<4&&x+j<W;j++){
     int k=y*W+x+j; float plume=mix(a,b,j*.25f);
     float depth=dep[k],d=maxf(0,depth-focal+.7f);
     float dust=density*(.31f+plume*1.81f);
     float mixIn=ss(.4f,focal,depth)*(.075f+.24f*plume);
     float opacity=sat(dust*(mixIn+minf(4,d*.078f)));
     float level=sat(.064f+.87f*plume+.23f*ss(0,H*.55f,y));
     U tone=tint(umber,ochre,fl(level*28)/28);
     pix[k]=tint(pix[k],tone,opacity);
    }
    a=b;
   }
  }
 }
 // Windblown grains occupy 3D positions in front of and behind the player.
 for(int i=0;i<(int)(1740*storm);i++){
  float z=fract(randf(i+7424)-cam.z/24)*24+1.35f;
  float x=fract(randf(i)+((.79f+.42f*randf(i+33))*drift-cam.x)/28)*28-14;
  float y=fract(randf(i+404)+(.63f*cs(time*2+i)-cam.y)/13)*13-7;
  V p=add(cam,v(x,y,z));
  S q=project(p);
  if(q.x<=1||q.x>W-2||q.y<0||q.y>=H-1)continue;
  int k=(int)q.y*W+(int)q.x;
  if(dep[k]<z)continue;
  U grain=tint(pix[k],i%4?sun:rock[8],(.15f+.31f*randf(i+99))*storm);
  S tail=project(add(p,v(-.032f-.096f*gust,.022f*sine(i+time),0)));
  streak(q,tail,grain,1);
 }
}

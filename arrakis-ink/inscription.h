// Arrakis. The marks below sample a pen's centre and pressure on a 100-unit
// cap height. Each row of pen work is a separate touch of the nib. Stops
// and pressure changes are intentional, especially near the ends of curves.
typedef struct { B width; const int8_t *pen; } Letter;
#define MARK(c,w,...) [c-32]={w,(const int8_t[]){__VA_ARGS__,-127}}
#define LIFT -126
static const Letter faceTable[59]={
 MARK(' ',43,-127),
 MARK('A',99,
  4,100,3, 4,78,4, 6,54,6, 11,38,9, 19,24,9, 31,11,6, 43,5,5, 51,3,4, 58,5,7, 69,12,11, 82,27,14, 89,46,17, 90,59,16, 90,100,17,
  LIFT,3,62,3, 29,61,4, 62,59,6, 87,58,11,
  LIFT,59,58,3, 71,53,5, 83,53,4),
 MARK('B',88,
  4,0,5, 4,39,3, 5,73,5, 4,99,4,
  LIFT,1,5,5, 25,5,8, 51,6,12, 65,10,14, 74,20,14, 75,30,11, 70,40,7, 53,49,4, 2,50,4,
  LIFT,29,49,3, 57,50,6, 72,57,10, 80,69,15, 78,80,14, 71,89,11, 56,96,6, 35,98,5, 1,98,3),
 MARK('C',94,
  92,5,3, 66,5,5, 44,6,10, 27,12,11, 16,24,15, 9,41,16, 9,58,16, 17,76,14, 32,89,12, 50,96,7, 65,98,3, 94,98,3,
  LIFT,23,18,4, 34,12,5, 70,12,4),
 MARK('D',98,
  4,0,5, 4,31,4, 4,60,2, 4,90,2,
  LIFT,-2,15,2, 19,13,4, 34,13,6, 52,12,6,
  LIFT,15,6,2, 36,7,13, 53,8,16, 66,13,17, 80,25,17, 87,39,17, 89,55,15, 87,67,9, 82,76,5, 74,85,4, 60,94,4, 49,98,5, 18,98,5, 2,98,2),
 MARK('E',102,
  79,7,14, 54,7,14, 37,9,11, 20,18,10, 10,32,11, 7,48,14, 10,64,14, 18,78,14, 31,88,17, 48,95,11, 62,97,5, 100,97,3,
  LIFT,42,14,3, 67,14,4, 94,14,4,
  LIFT,7,45,8, 25,44,12, 46,45,14, 49,49,5, 100,50,2,
  LIFT,4,52,3, 36,50,4, 68,50,3),
 MARK('F',84,
  7,100,15, 7,39,14, 8,25,12, 15,12,11, 28,6,8, 46,3,4, 84,3,3,
  LIFT,4,51,8, 29,51,7, 70,51,3, 78,51,2),
 MARK('G',100,
  90,5,3, 63,5,4, 42,6,8, 26,15,12, 14,28,13, 9,42,16, 9,60,17, 17,76,14, 31,88,11, 44,95,8, 62,98,4, 78,94,5, 91,85,7, 92,55,14,
  LIFT,51,55,3, 74,54,4, 99,54,8),
 MARK('H',92,
  5,0,7, 4,35,6, 4,79,4, 3,100,3,
  LIFT,85,0,15, 85,36,15, 84,67,17, 84,100,14,
  LIFT,2,53,3, 31,52,4, 61,52,6, 80,49,11),
 MARK('I',18,
  9,0,13, 9,23,16, 9,50,14, 8,61,9, 8,88,5, 9,100,4,
  LIFT,15,51,2, 14,76,2, 13,95,1),
 MARK('J',78,
  69,0,17, 69,46,16, 69,65,14, 62,81,12, 52,91,9, 40,97,6, 25,97,5, 11,90,4, 2,78,4),
 MARK('K',96,
  8,0,15, 8,40,16, 7,59,13, 6,86,6, 6,100,5,
  LIFT,8,64,3, 41,43,5, 61,30,6, 79,12,8, 86,1,7,
  LIFT,40,45,14, 59,64,16, 75,86,12, 85,95,6, 96,99,2),
 MARK('L',83,
  8,0,15, 8,51,16, 8,68,13, 13,81,12, 24,92,9, 41,97,6, 63,98,3, 83,97,3),
 MARK('M',119,
  3,100,4, 3,42,5, 6,20,6, 14,8,8, 25,4,8, 36,5,9, 47,13,11, 54,28,14, 57,43,14, 57,77,10,
  LIFT,57,45,5, 62,21,5, 70,9,6, 80,5,6, 89,4,8, 101,12,12, 109,26,16, 111,48,15, 111,100,16),
 MARK('N',101,
  5,100,6, 5,82,4, 5,57,9, 7,42,12, 13,30,8, 19,18,6, 30,11,9, 43,4,7, 49,4,8, 57,6,8, 66,8,6, 76,12,9, 84,25,14, 92,42,17, 92,58,15, 92,100,17,
  LIFT,10,37,5, 15,45,6, 23,47,2),
 MARK('O',101,
  51,3,5, 36,5,7, 22,12,8, 10,27,11, 6,48,12, 8,65,14, 19,83,16, 34,93,13, 49,98,6, 62,97,4, 78,90,5, 91,76,7, 95,57,10, 94,39,13, 85,21,15, 70,9,14, 54,4,7, 46,4,4),
 MARK('P',88,
  5,1,6, 5,48,6, 4,80,4, 4,100,3,
  LIFT,0,9,3, 24,7,10, 48,7,15, 61,10,14, 74,19,16, 79,32,15, 77,44,11, 68,54,8, 50,60,5, 3,60,3),
 MARK('Q',105,
  51,3,5, 36,5,7, 22,12,8, 10,27,11, 6,48,12, 8,65,14, 19,83,16, 34,93,13, 49,98,6, 62,97,4, 78,90,5, 91,76,7, 95,57,10, 94,39,13, 85,21,15, 70,9,14, 54,4,7, 46,4,4,
  LIFT,59,70,5, 75,85,9, 91,97,12, 104,102,3),
 MARK('R',96,
  4,1,5, 5,23,6, 4,59,5, 4,93,3, 4,100,3,
  LIFT,-1,12,2, 16,11,4, 40,12,5, 56,12,4,
  LIFT,15,5,3, 36,7,13, 54,7,15, 67,10,16, 78,22,16, 79,34,14, 76,43,10, 68,51,6, 56,56,5, 40,57,4, 3,57,3,
  LIFT,51,56,10, 62,67,15, 71,80,16, 79,91,12, 88,96,5, 96,98,3),
 MARK('S',91,
  87,5,3, 69,4,5, 40,4,7, 25,7,8, 13,14,11, 9,24,14, 11,34,16, 20,43,15, 33,48,14, 52,51,12, 67,54,13, 78,62,15, 82,74,16, 79,85,13, 68,94,8, 52,97,5, 31,98,4, 2,98,3,
  LIFT,6,92,2, 27,92,2, 42,96,4),
 MARK('T',91,
  1,5,4, 34,5,8, 55,5,8, 91,5,3,
  LIFT,46,4,16, 46,30,15, 45,56,11, 45,89,5, 45,100,4),
 MARK('U',102,
  4,1,3, 6,14,4, 5,46,3, 4,57,10, 8,71,6, 15,81,6, 29,89,14, 43,94,12, 56,96,8, 71,91,7, 82,82,10, 90,66,14, 94,43,17, 94,0,16,
  LIFT,81,78,6, 85,55,5, 87,42,5),
 MARK('V',99,
  2,1,4, 19,53,6, 28,74,9, 39,91,12, 47,96,9, 54,95,6, 63,83,8, 73,61,11, 83,29,14, 91,1,16),
 MARK('W',119,
  5,0,5, 4,50,6, 6,74,10, 14,91,13, 25,96,9, 36,95,7, 49,82,7, 57,59,7, 58,26,7,
  LIFT,58,38,13, 59,62,12, 62,79,13, 72,91,14, 83,96,9, 95,93,7, 105,82,10, 110,66,16, 111,0,16),
 MARK('X',95,
  4,2,11, 21,27,15, 45,53,16, 73,83,11, 92,99,4,
  LIFT,90,1,6, 72,20,6, 39,58,6, 4,98,5),
 MARK('Y',95,
  3,0,5, 7,20,5, 15,39,9, 32,51,11, 46,54,8, 58,52,6, 72,43,9, 83,25,15, 87,0,17,
  LIFT,47,53,15, 48,79,11, 47,100,5),
 MARK('Z',92,
  4,5,4, 26,5,7, 66,5,8, 88,5,6,
  LIFT,86,6,7, 69,26,13, 43,54,15, 23,79,11, 4,96,6,
  LIFT,1,96,7, 38,96,7, 92,96,3),
 MARK('0',76,
  41,4,6, 28,5,7, 15,15,10, 8,34,12, 7,54,14, 11,77,14, 22,92,11, 35,97,6, 48,95,5, 61,83,8, 68,66,11, 69,39,14, 64,22,14, 54,9,12, 39,4,6),
 MARK('1',76,
  12,24,5, 32,11,9, 47,4,7, LIFT,46,2,15, 46,54,16, 45,81,10, 45,99,6, LIFT,13,98,3, 65,98,4),
 MARK('2',76,
  5,23,6, 12,11,10, 27,5,11, 42,6,14, 59,12,15, 67,25,15, 66,36,13, 56,49,10, 39,60,7, 20,71,6, 10,82,6, 4,97,6, LIFT,3,95,10, 34,95,10, 74,96,4),
 MARK('3',76,
  5,5,4, 39,5,9, 69,6,10, LIFT,67,7,9, 54,21,9, 30,44,6, LIFT,25,45,4, 43,46,6, 58,51,10, 67,64,16, 67,78,15, 58,90,11, 42,96,7, 26,98,4, 3,96,3),
 MARK('4',76,
  48,2,7, 28,29,8, 13,49,6, 5,68,6, LIFT,3,68,5, 74,68,7, LIFT,56,1,12, 55,45,14, 55,74,12, 55,100,7),
 MARK('5',76,
  72,5,4, 38,5,7, 9,6,12, LIFT,11,3,9, 8,44,7, LIFT,5,45,4, 26,42,5, 43,43,8, 58,50,12, 67,62,14, 66,79,14, 56,90,12, 41,96,8, 22,97,4, 4,97,3),
 MARK('6',76,
  63,3,4, 42,6,6, 27,13,10, 16,26,14, 9,45,15, 8,65,14, 15,85,12, 29,96,9, 43,97,6, 57,91,6, 68,79,10, 68,63,14, 58,50,12, 44,45,8, 29,46,5, 10,56,5),
 MARK('7',76,
  2,6,5, 37,6,8, 72,6,11, LIFT,68,9,7, 52,31,10, 35,57,14, 27,78,14, 23,100,7),
 MARK('8',76,
  37,48,8, 20,40,11, 12,26,13, 18,10,11, 35,4,8, 50,6,7, 62,15,10, 65,28,12, 57,41,10, 36,49,6, 18,56,5, 8,69,11, 9,83,13, 21,94,10, 37,97,6, 54,93,6, 68,81,11, 68,67,14, 56,55,13, 35,48,7),
 MARK('9',76,
  12,97,4, 32,95,6, 48,86,9, 61,72,13, 67,49,16, 67,28,15, 59,12,11, 44,4,8, 29,4,5, 13,14,8, 8,30,14, 13,45,14, 29,54,9, 46,54,5, 65,45,5),
 MARK('?',72, 4,19,7, 15,7,8, 34,5,9, 53,8,13, 63,21,16, 62,36,14, 54,47,9, 34,58,7, 32,73,6, LIFT,33,86,13, 33,99,13),
 MARK('.',20, 10,84,16, 10,99,16),
 MARK(':',20, 10,23,16, 10,38,16, LIFT,10,72,16, 10,87,16),
 MARK('!',19, 9,0,15, 9,36,12, 9,71,6, LIFT,9,85,14, 9,99,14),
 MARK('/',50, 47,0,6, 22,53,8, 3,101,4),
 MARK('+',77, 2,50,6, 74,50,9, LIFT,38,13,12, 38,87,8),
 MARK('-',57, 2,52,9, 55,52,6),
 MARK('>',63, 6,9,6, 55,49,10, 6,91,12),
 MARK('<',63, 56,9,6, 7,49,10, 56,91,12)
};
#undef MARK
#undef LIFT

// Cache the signed distance and order of deposition. Small optical sizes
// use a wider nib so that the thinnest lines survive the phone compositor.
enum { ROW=112, COL=96, FIELDS=ROW*COL };
typedef struct {B distance,order;} Deposit;
static Deposit letters[59][FIELDS],caption[59][FIELDS];
static int faceReady,studioFace;
static float typeTime,enteredAt;
static int typeMode=-1;
static void printFace(void){
 if(faceReady)return;
 loop(c,COUNT(faceTable)){
  const int8_t *trace=faceTable[c].pen;
  if(!trace||c==0)continue;
  int count=0;
  for(const int8_t*q=trace;*q!=-127;q+=*q==-126?1:3)if(*q!=-126)count++;
  int mark=0;
  while(*trace!=-127){
   int first=1;
   while(trace[3]!=-127&&trace[3]!=-126){
    float x0=trace[0]*.8f+8,y0=trace[1]*.8f+8,x1=trace[3]*.8f+8,y1=trace[4]*.8f+8;
    float dx=x1-x0,dy=y1-y0,len=root(dx*dx+dy*dy);
    int last=trace[6]==-127||trace[6]==-126;
    int l=max(0,min(x0,x1)-17),r=min(ROW,max(x0,x1)+18);
    int t=max(0,min(y0,y1)-17),b=min(COL,max(y0,y1)+18);
    for(int y=t;y<b;y++)for(int x=l;x<r;x++){
     float u=(dx*(x-x0)+dy*(y-y0))/len,f=sat(u/len);
     float width=mix(trace[2],trace[5],f);
     float d=root(sq(x-x0-dx*f)+sq(y-y0-dy*f));
     int k=x+y*ROW;
     float grain=.27f*sn(.58f*x+.42f*y+9*c)+.21f*sn(.17f*x-.49f*y+3*c)+.31f*(rand01(k+137*c)-.5f);
     grain*=.71f;
     loop(opt,2){
      float w=opt?.4f*(10.7f+.50f*width):width*.4f;
      float taper=opt?1.95f:0;
      float dist=w-d;
      if(first)dist=min(dist,u+taper);
      if(last)dist=min(dist,len-u+taper);
      float value=128+15*(dist+grain*(opt?.16f:1));
      Deposit *m=(opt?caption[c]:letters[c])+k;
      if(value>m->distance){m->distance=min(value,255);m->order=255*(mark+f)/(count-1);}
     }
    }
    trace+=3;mark++;first=0;
   }
   trace+=3;mark++;
   if(*trace==-126)trace++;
  }
 }
 faceReady=1;
}
static void penFrame(float dt){
 printFace();typeTime+=min(.12f,dt);
 if(typeMode!=mode){typeMode=mode;enteredAt=typeTime;}
}
// Keep gauge digits tabular so numbers move only when the number of digits changes.
static float typeWidth(const char*s,float height,float stretch,float gap){
 float w=0;for(;*s;s++)if((unsigned)(*s-32)<59)w+=faceTable[*s-32].width*(.01f*height*stretch)+gap;
 return max(0,w-gap);
}
static inline float sampleNib(const Deposit *g,float x,float y){
 if(x<0||y<0||x>=ROW-1||y>=COL-1)return -8;
 int i=x,j=y;g+=i+ROW*j;
 return (mix(mix(g[0].distance,g[1].distance,x-i),mix(g[ROW].distance,g[ROW+1].distance,x-i),y-j)-128)*(1.f/15);
}
static B lettering[PIXELS];
static void inscription(float x,float y,float px,float tracking,const char*s,int display,int align,float opacity,U c,float limit){
 if(!s[0]||opacity<.002f)return;
 float h=px*(display?.782f:.785f);
 float stretch=display?1:.845f;
 float gap=display?bounded(tracking,.12f*h,.225f*h):bounded(.78f*tracking+.077f*h,.19f*h,.30f*h);
 float w=typeWidth(s,h,stretch,gap);
 if(w>limit){
  float f=max(display?.82f:.72f,limit/w);
  gap*=f;stretch*=f;w*=f;
  float a=min(1,limit/w);gap*=a;h*=a;w*=a;
 }
 float saveX=x-align*w*.5f,top=y-.5f*h;
 float height=h*.0125f,width=height*stretch;
 float ix=1/width,iy=1/height;
 float clock=webTurns?9:typeTime-enteredAt;
 float t=typeTime;
 int still=reduced||webTurns;
 int introLine=mode==COVER||mode>=PAUSE;
 if(mode==PLAY&&banner>0&&display){clock=3.12f-banner;introLine=1;}
 if(mode==PLAY&&till>0&&!display&&absf(y-H*.51f)<H*.103f){clock=1.46f-till;introLine=1;}
 float pulse=display?1:.23f;
 float pad=h*.16f+3;
 int L=max(0,fl(saveX-pad)),R=min(W,fl(saveX+w+pad)+1);
 int Y=max(0,fl(top-pad)),Btm=min(H,fl(top+h+pad)+1);
 if(R<=L||Btm<=Y)return;
 for(int j=Y;j<Btm;j++)for(int i=L;i<R;i++)lettering[j*W+i]=0;
 float start=saveX;
 int n=0;
 for(;*s;s++,n++){
  int g=*s-32;
  if((unsigned)g>=59)continue;
  float adv=width*faceTable[g].width*.8f;
  float origin=start;
  start+=adv+gap;
  if(g==0||!faceTable[g].pen)continue;
  const Deposit *base=display?letters[g]:caption[g];
  float phase=(origin-saveX)/max(1,w);
  float entrance=still||!introLine?2:(clock-phase*(display?.31f:.10f))/(display?.51f:.29f);
  float settle=1-ramp(-.2f,.89f,entrance);
  float crest=sn(2.44f*t-phase*4.6f),osc=cs(1.9f*t-phase*3.92f);
  float drift=still?0:pulse;
  float lift=drift*(.014f*crest+.081f*settle);
  float lean=drift*(.018f*osc+.036f*settle);
  float a=(t*.267f-phase*.38f);
  float travel=still?3:(a-fl(a))*2.52f-.67f;
  float small=ramp(display?36:17,6,h);
  int x0=max(L,fl(origin-.11f*h)-1),x1=min(R,fl(origin+adv+.12f*h)+2);
  float power=opacity*(1-(display?.32f:.09f)*settle);
  for(int j=Y;j<Btm;j++){
   float dy=(j+.5f-top)*iy+8-80*lift;
   if(dy<0||dy>=COL-1)continue;
   float swing=lean*(dy-48)+drift*.27f*sn(dy*.12f+2.31f*t+g*.71f);
   for(int i=x0;i<x1;i++){
    float dx=(i+.5f-origin)*ix+8+swing;
    if(dx<0||dx>=ROW-1)continue;
    int k=fl(dy)*ROW+fl(dx);
    float where=base[k].order*(1.f/255);
    float ink=sampleNib(base,dx,dy);
    if(ink<=-7.86f&&h>11)continue;
    float wet=display?.78f*small:.64f*small;
    wet+=drift*(display?1.31f:1.68f)*ramp(.26f,0,absf(travel-where));
    if(entrance<1.25f){
     float d=entrance-where;
     wet+=(display?1.60f:1.05f)*ramp(.27f,0,absf(d));
     // Preserve a fine unbroken stroke even on the very first frame.
     float reserve=display?min(1.46f,.32f+.40f*max(0,ink)):.94f;
     wet-=reserve*ramp(.085f,-.21f,d);
    }
    float value;
    if(h<15){
     // Four subpixel taps keep narrow counters open after minification.
     float ox=.233f*ix,oy=.23f*iy;
     value=0;
     loop(z,4)value+=sat(.5f+(sampleNib(base,dx+(z&1?ox:-ox),dy+(z&2?oy:-oy))+wet)*height*1.83f);
     value*=.25f;
    }else value=sat(.5f+(ink+wet)*height);
    int p=j*W+i;
    lettering[p]=max(lettering[p],value*255*power);
   }
  }
 }
 int halo=mode==PLAY;
 int darkText=(((c>>8)&255)<112);
 U backdrop=darkText?ivory:coal;
 for(int j=Y;j<Btm;j++)for(int i=L;i<R;i++){
  int p=j*W+i,a=lettering[p];
  int m=halo?surfaceAt(i,j):0,onHull=m==COCKLE||m==KEEL;
  if(halo&&j>Y&&j<Btm-1&&i>L&&i<R-1){
   int e=max(max(lettering[p-1],lettering[p+1]),max(lettering[p-W],lettering[p+W]));
   if(e>a)page[p]=over(page[p],onHull?coal:backdrop,(e-a)*(onHull?.87f:darkText?.62f:.88f));
  }
  if(a)page[p]=over(page[p],onHull?ivory:c,a+1);
 }
}
static void label(float x,float y,float px,float tracking,const char*s,int display,int align,float opacity,U c){
 if(mode==PLAY&&!reduced)opacity*=ramp(.07f,.26f,intro);
 float limit=W*.913f;
 if(mode==COVER&&wide)limit=W*.394f;
 inscription(x,y,px,tracking,s,display,align,opacity,c,limit);
}

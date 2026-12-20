// The score has its own condensed nine-row caps and fixed-width thirteen-row
// figures. Draw on the final pixel grid so a moving camera never shifts text.
static const uint8_t caps[26][9]={
 ['A'-'A']={12,30,51,51,51,63,63,51,51},
 ['C'-'A']={30,63,51,48,48,48,51,63,30},
 ['D'-'A']={60,62,51,51,51,51,51,62,60},
 ['E'-'A']={63,63,48,48,62,48,48,63,63},
 ['F'-'A']={63,63,48,48,62,48,48,48,48},
 ['I'-'A']={15,15,6,6,6,6,6,15,15},
 ['K'-'A']={51,51,54,60,56,60,54,51,51},
 ['L'-'A']={48,48,48,48,48,48,48,63,63},
 ['O'-'A']={30,63,51,51,51,51,51,63,30},
 ['R'-'A']={62,63,51,51,62,60,54,51,51},
 ['S'-'A']={31,63,48,56,30,7,3,63,62},
 ['T'-'A']={63,63,12,12,12,12,12,12,12},
 ['Y'-'A']={51,51,51,30,12,12,12,12,12}
};
static const uint16_t figures[10][13]={
 {124,254,455,387,387,387,387,387,387,387,455,254,124},
 {24,56,120,248,216,24,24,24,24,24,24,255,255},
 {124,254,455,387,3,7,14,28,56,112,224,511,511},
 {510,511,7,14,28,62,63,7,3,387,455,254,124},
 {14,30,62,118,230,454,390,511,511,6,6,6,6},
 {511,511,384,384,508,510,7,3,3,387,455,254,124},
 {62,126,224,384,384,508,510,455,387,387,455,254,124},
 {511,511,3,7,14,28,56,48,48,48,48,48,48},
 {124,254,455,387,451,254,124,254,451,387,455,254,124},
 {124,254,455,387,387,455,255,127,3,3,14,252,248}
};
static void tallyWord(int x,int y,int s,const char *p,U c){
 for(;*p;p++){
  if(*p==' '){x+=3*s;continue;}
  int w=*p=='I'?4:6;
  for(int j=0;j<9;j++){
   unsigned row=caps[*p-'A'][j];
   for(int i=0;i<w;i++)if(row&(1<<(w-1-i)))stamp(x+i*s,y+(j-4)*s,s,s,c);
  }
  x+=(w+2)*s;
 }
}
static void figure(int x,int y,int s,int n,U c){
 for(int j=0;j<13;j++){
  unsigned row=figures[n][j];
  for(int i=0;i<9;i++)if(row&(256>>i))stamp(x+i*s,y+(j-6)*s,s,s,c);
 }
}
static void tally(void){
 int s=grid(),cx=W/2,cy=small()?18:28;
 int left=killsNeeded(),count=(int)clamp(downed,0,99);
 // Allow space over the portrait camera. At the lowest adaptive resolution
 // keep the entire line away from the pause bars.
 int gap=(W<252?9:H>W?15:11)*s;
 // The kill first counts on contact. The second animation accent and
 // the release never advance it. Motion freezes with the animation clock.
 float age=victim&&people[victim].dead?action-beat.contact:1;
 float pulse=1-ease(age,.055f,.39f);
 int jump=(int)(2.5f*(1-ease(age,.025f,.21f)));
 U number=blend(PAPER,GOLD,pulse);
 U words=0xeadfc9;
 for(int shadow=1;shadow>=0;shadow--){
  int x=cx+shadow*s,y=cy+shadow*2*s;
  U ink=shadow?INK:words;
  int start=x-gap-63*s;
  tallyWord(start,y,s,"KILLS",ink);
  figure(x-gap-21*s,y-s*(count%10==0?jump:0),s,count/10,shadow?INK:number);
  figure(x-gap-9*s,y-s*jump,s,count%10,shadow?INK:number);
  int right=x+gap;
  U signal=shadow?INK:blend(GOLD,0xffffff,pulse);
  if(mark)tallyWord(right,y,s,left?"DIRECTOR":"CLEAR",signal);
  else if(!left)tallyWord(right,y,s,"LIFT READY",signal);
  else{
   figure(right,y-s*jump,s,left,signal);
   tallyWord(right+16*s,y,s,"TO LIFT",ink);
  }
 }
}

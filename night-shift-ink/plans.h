// Independent floor plans. The two shafts share physical coordinates.
// Gaps in wall runs lead to open passages. Framed openings have swinging leaves.
static void hwall(float z,float a,float b){wall(0,z,a,b,1.32f,0);}
static void vwall(float x,float a,float b){wall(1,x,a,b,1.42f,0);}
static void hdoor(float z,float a,float b,float x){partition(0,z,a,b,x,1.54f);}
static void vdoor(float x,float a,float b,float z){partition(1,x,a,b,z,1.56f);}
static void office(float x,float z,int pc){
 desk(x,z,2.34f,pc);
 seat(x+.31f,z+1.05f,.72f,0x434844,-1);
}
static void deck(void){
 // Two weather corridors around a communications building. The long
 // parapet walk branches at both ends of the generator bank.
 hwall(11.72,17.1,21.7);hwall(11.72,23.9,26);
 vwall(17.1,6.4,11.72);hdoor(6.4,17.1,26,20);
 motor(24.12,8.37,1.57,2.54);antenna(18.12,7.52);
 crate(24.76,15.62,1.21,1.35,.86,0);crate(23.61,16.9,1.42,.64,.95,1);
 crate(18.39,16.27,1.56,1.1,1.1,1);
 motor(14.1,15.24,2.05,3.19);motor(10.88,15.24,2.05,3.19);
 vwall(15.65,0,3.58);vwall(15.65,5.78,10);hwall(10,12.44,15.65);
 antenna(24.76,1.04);motor(18.32,2.14,2.68,1.63);
 motor(12.61,2.12,2.01,2.88);
 vdoor(9.4,0,10,7.89);hwall(10,6.76,10.17);
 hdoor(5.82,0,9.4,3.12);vdoor(5.9,0,5.82,3.64);
 rack(4.63,.91,1);rack(6.83,.91,2);shelf(8.33,5.03,2,0);
 desk(1.94,9.05,2.28,1);crate(5.12,7.41,1.24,1.12,1.21,1);
 hwall(12,0,2.03);hwall(12,4.29,8.13);vwall(8.13,12,15.14);
 drums(5.11,13,3);antenna(1.1,16.66);pipes(0,17.59,2.1,10.3);
 for(int j=0;j<15;j++)box(9.6+j*.84,.006,12.8,.54,.01,.052,0xc8ab66);
}
static void offices(void){
 // North and south office suites feed a divided gallery. The centre
 // checkpoint can be bypassed through either the records room or the lounge.
 hdoor(6.3,0,6.4,3.28);vdoor(6.4,0,6.3,3.62);
 hdoor(6.3,6.4,12.6,10.32);vdoor(12.6,0,6.3,2.04);
 hwall(6.3,12.6,17.92);vwall(17.92,3.05,6.3);
 hdoor(6.3,17.92,23,20.46);vdoor(23,0,6.3,4.23);
 hwall(6.3,23,26);hwall(6.3,28.6,32);
 vwall(28.58,0,3.1);office(30.38,1.11,1);
 vwall(15.44,6.3,8.14);vwall(16.83,8.01,9.75);
 hdoor(9.75,0,7.1,4.92);vwall(7.1,9.75,13.68);
 hdoor(9.75,7.1,12.5,10.13);vdoor(12.5,9.75,16,12.27);
 hwall(9.75,12.5,17.12);hdoor(9.75,17.12,23.4,19.42);
 vwall(23.4,12,16);hdoor(9.75,23.4,32,28.8);
 office(4.98,1.29,1);plant(.81,1.28,.69,0);
 office(8.54,1.15,1);shelf(8.17,5.56,3,2);
 shelf(14.96,.76,4,0);shelf(15.4,4.95,4,1);
 seat(19.17,4.73,1.84,0x73423b,-1);plant(22.12,1.05,.76,0);
 rug(20.51,3.3,4,4.1);office(30.08,11.12,1);
 seat(3.45,15.14,4.46,0x573e33,-1);rug(3.74,12.63,5.2,3.61);
 office(2.18,10.87,1);shelf(9.64,15.34,5,2);
 desk(15.56,10.9,2.74,1);seat(16.37,15,3.29,0x695047,-1);
 desk(21.25,14.3,2.63,2);shelf(25.86,15.28,4,1);
 shelf(30,5.58,3,0);plant(31,14.82,.87,0);
 for(int j=0;j<15;j++)box(j*2+1,.005,8.18,1.98,.003,1.98,0x554539);
}
static void freight(void){
 // West dispatch office and three storerooms. A narrow covered north
 // passage bypasses the centre cages. The loading dock has two slip lanes.
 vwall(6.5,0,4.59);vwall(6.5,6.83,11.52);
 hdoor(7.92,0,6.5,3.09);hdoor(11.52,0,6.5,4.87);
 office(4.72,1.09,1);shelf(1.34,7.17,2,2);desk(2.12,9.32,2.3,1);
 vwall(10.22,3.59,14.25);hdoor(3.59,10.22,17.66,13.59);
 vwall(17.66,0,7.18);vdoor(17.66,7.18,14.25,11.28);
 hwall(14.25,10.22,13.02);hwall(14.25,15.29,17.66);
 vdoor(22.14,0,10.25,4.37);vwall(22.14,12.48,16.52);
 hdoor(9.08,22.14,28,24.6);hwall(16.52,22.14,25.2);
 for(int i=0;i<4;i++){
  crate(11.59,5.02+1.71*i,1.58,1.66,i%2?1.27:1.56,0);
  crate(15.75,7.17+1.71*i,1.62,1.66,1.54,1);
  crate(8.94,7.91+1.37*i,1.11,1.34,1.36,0);
 }
 motor(26.71,6.21,1.47,3.61);drums(23.27,15.39,3);
 motor(20.3,1.22,2.42,1.4);shelf(12.66,.72,5,0);
 crate(26.49,11.91,1.72,2.68,1.68,1);
 for(int i=0;i<3;i++){
  crate(4+i*6.65,18.7,4.05,1.83,1.46,0);
  drums(3+i*6.65,20.79,3);
 }
 crate(2.39,14.81,3.26,2.6,1.74,1);
 desk(25.62,20.17,2.91,1);rack(21.84,20.99,2);
 for(int j=0;j<21;j++)for(int k=0;k<2;k++){
  box(18.64+k*2.39,.005,.58+j,.097,.01,.53,0xb59048);
  box(j+1,.005,15.03+k*2.26,.56,.01,.091,0xb59048);
 }
}
static void pumps(void){
 // An eastern pipe chase and western service stair wrap the pump hall.
 // Two cross passages, one north, one south, link the longitudinal lanes.
 vwall(5.56,0,7.8);vwall(5.56,10.12,16.02);
 vwall(10.44,4.4,13.21);vwall(10.44,15.71,19.62);
 hdoor(4.4,5.56,10.44,8.21);hdoor(10.12,5.56,10.44,7.47);
 hwall(6.04,10.44,14.71);hwall(6.04,17.14,21.6);
 vdoor(21.6,0,9.37,3.48);vwall(21.6,9.37,16.02);
 hdoor(11.77,21.6,28,25.01);hdoor(6.9,21.6,28,24.16);
 vdoor(15.76,8.9,18.11,12.68);
 hwall(18.11,15.76,18.49);hwall(18.11,20.87,25.12);
 hdoor(16.02,0,5.56,3.29);
 pipes(1,.43,4.6,15.7);pipes(1,27.52,1.2,18);pipes(0,21.61,1.1,26);
 tank(4.08,6,1.03);tank(1.87,12.4,1.04);motor(2.2,19.7,2.72,1.7);
 tank(6.99,6.61,.87);tank(9.28,11.57,.75);desk(8.45,1.42,2.64,1);
 tank(12.85,10.02,1.1);tank(12.85,16.84,1.19);tank(12.85,2.07,1.17);
 tank(17.86,10.19,1.26);tank(17.86,15.34,1.28);motor(18.08,1.65,2.46,1.74);
 tank(26.14,9.13,1.03);rack(22.52,5.96,2);crate(26.47,16.69,1.29,1.87,1,1);
 rack(6.68,20.72,3);drums(22.61,20.48,4);
 for(int j=0;j<86;j++)box(13.10,.006,13.53+.023*j,4.31,.025,.016,0x33373b);
}
static void command(void){
 // Staggered security vestibules, back offices, and a double entry
 // to the director's map room. The rack aisles connect at both ends.
 vdoor(9,0,6.79,3.67);hdoor(6.79,0,9,5.11);
 vwall(12,2.67,9.46);hwall(9.46,8.21,12);
 hdoor(5.6,12,18.63,14.53);vwall(18.63,0,5.6);
 vdoor(21.34,0,8.52,4.08);hwall(8.52,21.34,24.44);hwall(8.52,26.93,30);
 vwall(27.53,0,4.1);office(28.76,1.44,1);
 vdoor(18.63,8,18,14.79);hwall(8,14.17,18.63);
 hdoor(11.77,18.63,25,21.47);vwall(25,11.77,15.54);
 hdoor(11.77,0,7.49,3.21);vdoor(7.49,11.77,18,14.74);
 rack(1.16,10.47,4);rack(9.25,12.08,5);rack(9.25,16.91,5);
 rack(13.55,9.4,5);rack(19.61,17.02,4);rack(25.97,12.42,4);
 rack(22.62,7.68,2);rack(14.29,.93,4);
 shelf(3.14,17.23,6,2);office(5.55,12.93,1);
 desk(28.61,6.52,2.04,1);desk(26.78,16.99,2.47,1);
 office(16.14,13.71,2);desk(3.21,1.03,3.12,1);desk(6.41,1.03,3.12,1);
 rug(4.58,3.83,6.61,4.3);
 block(4.91,4.47,2.21,1.37,0);drum(4.91,0,4.47,.56,.9,IRON);
 box(4.91,.88,4.47,2.23,.162,1.39,0x757a79);box(4.91,1.042,4.47,2.08,.019,1.24,0x355155);
 for(int j=0;j<25;j++)box(ran(4.01,5.79),1.063,ran(4,4.92),.123,ran(.06,.23),.091,0x8a9694);
 exitPt=P(3.36f,2.57f);
}
static void build(int floor){
 static const int sizes[][2]={{26,18},{32,16},{28,22},{28,22},{30,18}};
 spanX=sizes[floor][0];spanZ=sizes[floor][1];
 level=floor;baking=1;stride=MW;rows=MH;scale=SC;ox=MX;oy=MY;nr=countDoors=0;
 rng=43053+floor;
 memset(roof,0,sizeof roof);memset(scene,0,sizeof scene);memset(alt,0,sizeof alt);
 materialFloor(floor);
 underlay();
 cabinX[0]=floor?(floor%2?2.55f:25.45f):-90;
 cabinX[1]=floor==LAST?-90:floor%2?25.45f:2.55f;
 if(floor)cabin(cabinX[0]);if(floor!=LAST)cabin(cabinX[1]);
 entryPoint=P(cabinX[0],3.31f);exitPt=P(cabinX[1],3.28f);
 spawn=floor?entryPoint:P(21.3f,16.86f);
 switch(floor){case 0:deck();break;case 1:offices();break;case 2:freight();break;case 3:pumps();break;default:command();}
 illuminate();baking=0;
}

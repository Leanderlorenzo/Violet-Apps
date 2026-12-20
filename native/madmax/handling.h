/* Native translation of original mad-max/game.js drivePlayer(), sand.js level/
 * surface(), fleet.js trailer(), and play-mode camera follow. Initial vehicle
 * spec is original lineup[0] War Rig: mass3.11, L4.03,W1.483, cruise22.73,pull8.13.
 * Flights, collisions, snaring, damage and weather events are not implemented.
 */
typedef struct {float progress,gap,yawRate,flinch,locktime,x,y,z,dx,dz,v,a,tow,slope,cross,rearx,reary,rearz,rearslope,rearcross,steer,dir,heading,camA,elevation,horizon,speed,distance,time,charge,boost,cooldown,swing,kick;} Driving;
static Driving car;
static int paused,held;
static float wrap(float x){return atan2f(sinf(x),cosf(x));}
static float limitf(float v,float a,float b){return fminf(b,fmaxf(a,v));}
static float ease(float a,float b,float k,float dt){return a+(b-a)*(1-expf(-k*dt));}
static float sm(float a,float b,float x){float t=limitf((x-a)/(b-a),0,1);return t*t*(3-2*t);}
static float level(float x,float z){
 float t=limitf((hypotf(x,z)-28)/59,0,1);
 float a=.034f*x-.041f*z+.65f*sinf(.026f*x+.015f*z);
 float b=.025f*x+.031f*z+.75f*cosf(.019f*x-.018f*z);
 return t*t*(3-2*t)*(5.55f*sinf(a-1.72f)+1.07f*sinf(2*a-2.11f)+3.8f*cosf(b-.3f)+1.31f*sinf(.049f*x+.014f*z))+.52f*sinf(.106f*x+.087f*z)+.39f*cosf(.146f*z-.049f*x)+.18f*sinf(.209f*x-.135f*z);
}
static void surface(float x,float z,float a,float L,float width,float*y,float*slope,float*cross){
 float dx=sinf(a),dz=-cosf(a),axle=L*.72f;
 float fore=level(x+dx*axle,z+dz*axle),aft=level(x-dx*axle,z-dz*axle);
 *slope=atan2f(fore-aft,2*axle);
 float lateral=(level(x-dz*width,z+dx*width)-level(x+dz*width,z-dx*width))/(2*width);
 *cross=atan2f(lateral*cosf(*slope),1);*y=(fore+aft)*.5f+.012f;
}
static void begin_drive(void){
 memset(&car,0,sizeof car);car.speed=car.v=14.5f;car.dz=-14.5f;
 surface(0,0,0,4.03f,1.483f,&car.y,&car.slope,&car.cross);
 car.rearz=2.24f+4.274f+.18f;
 surface(car.rearx,car.rearz,0,4.274f,1.395f,&car.reary,&car.rearslope,&car.rearcross);
 car.elevation=car.y;
}
static void press_drive(float dir){held=1;car.dir=dir;car.locktime=car.speed<4?.45f:.185f;}
static void release_drive(void){held=0;if(car.locktime<=0)car.dir=0;}
static void step_drive(float dt){
 if(paused)return;car.time+=dt;car.locktime-=dt;if(!held&&car.locktime<=0)car.dir=0;
 float heavy=1; /* clamp((3.11-1)/2) */
 car.steer=ease(car.steer,car.dir,car.dir?7.71f:6.13f,dt);
 float turn=(1.228f-.31f*heavy)*car.steer*(1.13f-.14f*limitf(car.speed/20,0,1));
 car.boost=fmaxf(0,car.boost-dt);car.cooldown=fmaxf(0,car.cooldown-dt);
 if(car.dir&&car.swing&&car.swing!=car.dir)car.charge=0;
 if(car.dir)car.swing=car.dir;
 if(!car.cooldown&&car.speed>9&&car.dir&&fabsf(car.steer)>.37f)car.charge=fminf(1,car.charge+dt*2.86f);
 if(!car.dir&&car.charge>=1&&fabsf(car.steer)<.52f&&!car.cooldown){
  car.gap=fmaxf(car.gap,.94f);car.boost=1.83f;car.cooldown=3.22f;car.charge=0;
  if(car.v>4){car.dx+=sinf(car.heading)*4.32f;car.dz-=cosf(car.heading)*4.32f;}
 }
 if((!car.dir&&car.charge<1)||car.speed<5)car.charge=0;
 if(fabsf(car.steer)>.62f&&car.dir)car.boost=fmaxf(0,car.boost-dt*1.6f);
 float boosting=sm(0,.63f,car.boost);
 car.kick=ease(car.kick,.62f*boosting,boosting?14.8f:3.75f,dt);
 car.heading+=turn*dt;car.flinch=ease(car.flinch,0,5.5f,dt)+car.yawRate*dt;car.yawRate*=expf(-dt*7.1f);
 car.a=car.heading+(.238f+.059f*heavy)*car.steer*limitf(car.speed/14,0,1)+limitf(car.flinch,-.17f,.17f);
 float sn=sinf(car.heading),cs=cosf(car.heading),forward=car.dx*sn-car.dz*cs,side=car.dx*cs+car.dz*sn;
 float pressure=1+(car.distance>138)+(car.distance>338)+(car.distance>693)+(car.distance>1142);
 float top=22.73f+pressure*.44f-fabsf(car.steer)*7.33f+12.9f*boosting;
 forward-=14.4f*sinf(car.slope)*dt;
 forward+=limitf((top-forward)*1.88f,-12,8.13f+14.2f*boosting)*dt;
 side*=expf(-dt*(4.75f-fabsf(car.steer)*1.79f));
 car.dx=forward*sn+side*cs;car.dz=-forward*cs+side*sn;
 car.x+=dt*car.dx;car.z+=dt*car.dz;car.v=hypotf(car.dx,car.dz);
 car.tow=car.a+limitf(wrap(car.tow-car.a)*expf(-dt*car.v/(4.274f+1.65f)),-.984f,.984f);
 car.rearx=car.x-sinf(car.a)*2.24f-sinf(car.tow)*(4.274f+.18f);
 car.rearz=car.z+cosf(car.a)*2.24f+cosf(car.tow)*(4.274f+.18f);
 surface(car.x,car.z,car.a,4.03f,1.483f,&car.y,&car.slope,&car.cross);
 surface(car.rearx,car.rearz,car.tow,4.274f,1.395f,&car.reary,&car.rearslope,&car.rearcross);
 car.camA+=wrap(car.heading-car.camA)*(1-expf(-dt*6.4f));
 car.elevation=ease(car.elevation,car.y+.083f*car.v*sinf(car.slope),9.8f,dt);
 float grade=(level(car.x+sn*13,car.z-cs*13)-level(car.x-sn*5,car.z+cs*5))/18;
 car.horizon=ease(car.horizon,limitf(grade,-.32f,.32f),4.4f,dt);
 car.speed=car.v;car.progress=fmaxf(0,car.dx*sn-car.dz*cs);car.distance+=car.progress*dt;
}

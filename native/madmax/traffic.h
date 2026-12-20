/* First-wave pursuit and hull contact translated from original game.js/clash.js.
 * No substitute vehicles: traffic.inc carries the five original chase models.
 */
typedef struct{
 float x,y,z,a,dx,dz,v,width,L,height,mass,spike,limit,scars,dead,yawRate,spin,bank,lift,rise,angular,landed;
 float slope,cross,age,heading,lane,phase,next,pace,attack,exiting,hurt,stun,budget;
 int rank,active,passed,left,cut,stage,player;
} Pursuer;
static Pursuer pursuers[5],player_hull;
static unsigned hits,rams,wrecks;static float integrity=1,impact_peak,impact_until;static uint32_t chase_random=2718;
static int chase_started;
static float chase_rand(void){chase_random=1664525u*chase_random+1013904223u;return chase_random/4294967296.f;}
static void clear_chase(void){memset(pursuers,0,sizeof pursuers);chase_started=0;integrity=1;impact_peak=impact_until=0;hits=rams=wrecks=0;chase_random=2718;}
static void spawn_pursuer(int i,float side,float front,float rate){
 Pursuer*c=&pursuers[i];memset(c,0,sizeof *c);
 const float*s=traffic_specs[i];c->width=s[0];c->L=s[1];c->height=s[2];c->mass=s[3];c->spike=s[4];c->limit=s[5];
 c->rank=i;c->active=1;c->lane=side<0?-1:1;c->phase=i*2.4173f;c->next=.96f+(i%4)*.46f;c->pace=30.68f+1.24f*(i%4)-.59f*c->mass;
 c->x=car.x+cosf(car.heading)*side+sinf(car.heading)*front;c->z=car.z+sinf(car.heading)*side-cosf(car.heading)*front;
 c->a=c->heading=car.heading;c->dx=sinf(car.heading)*rate;c->dz=-cosf(car.heading)*rate;c->v=rate;
 surface(c->x,c->z,c->a,c->L,c->width,&c->y,&c->slope,&c->cross);
}
static void launch_chase(void){
 float start=13.6f+2.24f+4.274f*2+12*fabsf(wrap(car.heading-car.camA));
 spawn_pursuer(0,4.73f,-start,31);spawn_pursuer(1,-5.95f,-start-2.98f,32);
 spawn_pursuer(2,10.75f,-start-10.26f,31);spawn_pursuer(3,-9.64f,-start-14.21f,31);spawn_pursuer(4,13.37f,-start-24.1f,32);chase_started=1;
}
static int clear_of_shot(Pursuer*c){return(c->z-car.z)*cosf(car.camA)-(c->x-car.x)*sinf(car.camA)>2.24f+4.274f*2+11+c->L;}
static void move_pursuer(Pursuer*c,float dt){c->v=hypotf(c->dx,c->dz);c->x+=c->dx*dt;c->z+=c->dz*dt;surface(c->x,c->z,c->a,c->L,c->width,&c->y,&c->slope,&c->cross);}
static void hunt(Pursuer*c,float dt){
 if(!c->active)return;
 c->hurt=fmaxf(0,c->hurt-dt);c->stun=fmaxf(0,c->stun-dt);
 if(c->dead){
  c->dead=fmaxf(.00001f,c->dead-dt);c->a+=c->spin*dt;c->spin*=expf(-dt*.46f);c->dx*=expf(-dt*.68f);c->dz*=expf(-dt*.68f);
  move_pursuer(c,dt);if(hypotf(c->x-car.x,c->z-car.z)>225)c->active=0;return;
 }
 float cs=cosf(car.heading),sn=sinf(car.heading),x=c->x-car.x,z=c->z-car.z;
 float front=x*sn-z*cs,side=x*cs+z*sn,flank=1.483f+c->width+2.18f;
 float pressure=1+(car.distance>138)+(car.distance>338)+(car.distance>693)+(car.distance>1142);
 c->age+=dt;c->yawRate*=expf(-dt*(c->stun?2.07f:4.33f));c->a+=c->yawRate*dt;
 c->heading+=wrap(car.heading-c->heading)*(1-expf(-dt*(c->mass>2?2.35f:3.92f)));
 if(!c->passed&&front>-12)c->passed=1;
 if(!c->left&&c->passed&&c->age>1.66f&&front<4.65f&&(fabsf(wrap(car.heading-c->heading))>.235f+(c->rank%3)*.056f||(car.boost>1&&front<-.5f&&c->rank%3!=1))){
  c->left=1;c->exiting=1.36f+chase_rand()*.84f;c->attack=0;
 }
 if(c->left){
  c->exiting-=dt;if((front< -32||(front< -13&&fabsf(side)>24))&&clear_of_shot(c)){c->active=0;return;}
  if(c->exiting<0){c->left=0;c->next=c->age+1.64f;}
  c->dx*=expf(-dt*.33f);c->dz*=expf(-dt*.33f);move_pursuer(c,dt);return;
 }
 if((front< -92||(front< -43&&c->passed))&&clear_of_shot(c)){c->active=0;return;}
 if(fabsf(side)>3.6f)c->lane=side<0?-1:1;
 float gap=car.gap;
 if(c->age>=c->next&&fabsf(front)<10&&!c->attack&&!gap){
  c->attack=1.61f+pressure*.089f;c->next=c->age+3.33f+chase_rand()*2.2f;c->cut=c->rank%3==0||chase_rand()>.67f;
 }
 float desired=flank+(c->rank%3)*1.485f,ahead=(c->rank%3)*4.96f-3.1f+sinf(car.time*.821f+c->phase)*1.98f;
 if(c->attack){c->attack=fmaxf(0,c->attack-dt);if(c->cut){ahead=4.03f+c->L+.54f;if(front>4.03f+c->L-1.18f)desired=.24f;}else{ahead=c->rank%2==0?-1.52f:1.55f;if(fabsf(front)<6.5f)desired=-1;}}
 if(gap){desired=flank+(c->rank%4)*1.56f+1.35f;ahead=-9.3f;}
 if(front< -7.1f)desired=fmaxf(desired,flank-.35f);
 float target=c->lane*(desired+.54f*sinf(c->age*2.46f+c->phase));
 int blocking=c->attack&&c->cut&&front>3.85f&&front<4.03f+c->L+2.19f&&fabsf(side)<2.38f;
 float chase=limitf(car.speed+(ahead-front)*1.13f,7,c->pace+.58f*pressure);
 float v=blocking?fmaxf(1,car.speed-15.2f):fminf(chase,36.5f);
 float lateral=limitf((target-side)*1.527f,-10.3f,10.3f),tx=sn*v+cs*lateral,tz=-cs*v+sn*lateral;
 float pull=(2.05f-.148f*c->mass)*(c->stun?.21f:1);
 c->dx=ease(c->dx,tx,pull,dt);c->dz=ease(c->dz,tz,pull,dt);
 c->a+=wrap(atan2f(c->dx,-c->dz)-c->a)*(1-expf(-dt*(c->stun?.94f:5.6f)));move_pursuer(c,dt);
}
typedef struct{float x,z,a,width,L,spike,y;Pursuer*owner;int tail;} Hull;
typedef struct{float nx,nz,depth,x,z;int side,exists;} Contact;
static float extent(float u,float t,float c,float s,float Wd,float Ld){return fabsf(u*c+t*s)*Wd+fabsf(u*s-t*c)*Ld;}
static Contact overlap_hulls(Hull a,Hull b){
 float x=b.x-a.x,z=b.z-a.z,lim=a.L+b.L+a.width+b.width+a.spike+b.spike;Contact q={0};
 if(fabsf(x)>lim||fabsf(z)>lim)return q;
 float ca=cosf(a.a),sa=sinf(a.a),cb=cosf(b.a),sb=sinf(b.a),f=fabsf(ca*cb+sa*sb),g=fabsf(ca*sb-sa*cb),w=a.width+a.spike*.67f,v=b.width+b.spike*.67f;
 float axes[4][3]={{ca,sa,w+v*f+b.L*g},{sa,-ca,a.L+b.L*f+v*g},{cb,sb,v+w*f+a.L*g},{sb,-cb,b.L+a.L*f+w*g}};
 q.depth=100;
 for(int i=0;i<4;i++){float d=axes[i][0]*x+axes[i][1]*z,pen=axes[i][2]-fabsf(d);if(pen<=0){q.exists=0;return q;}if(pen<q.depth){q.depth=pen;q.nx=d<0?-axes[i][0]:axes[i][0];q.nz=d<0?-axes[i][1]:axes[i][1];}}
 q.side=fabsf(q.nx*ca+q.nz*sa)>.71f&&fabsf(q.nx*cb+q.nz*sb)>.67f;
 float tx=-q.nz,tz=q.nx,aw=extent(tx,tz,ca,sa,w,a.L),bw=extent(tx,tz,cb,sb,v,b.L),t=x*tx+z*tz;
 float offset=(fmaxf(-aw,t-bw)+fminf(aw,t+bw))*.5f,along=extent(q.nx,q.nz,ca,sa,w,a.L)-q.depth*.5f;
 q.x=a.x+q.nx*along+tx*offset;q.z=a.z+q.nz*along+tz*offset;q.exists=1;return q;
}
static float collision_mass(Pursuer*c){return c->mass*(c->dead?.68f:c->player?1.49f+.61f*sm(0,.63f,car.boost):1);}
static void separate_hulls(Hull a,Hull b,Contact q){
 Pursuer*A=a.owner,*B=b.owner;float wa=1/collision_mass(A),wb=1/collision_mass(B),push=fmaxf(0,q.depth-.001f)/(wa+wb),u=fminf(A->budget,push*wa),v=fminf(B->budget,push*wb);
 A->budget-=u;B->budget-=v;A->x-=q.nx*u;A->z-=q.nz*u;B->x+=q.nx*v;B->z+=q.nz*v;
}
static void damage_pursuer(Pursuer*c,float amount,float side){
 if(c->dead)return;c->scars+=amount;c->stage=c->scars>=c->limit*.63f?2:c->scars>=c->limit*.27f?1:0;
 if(amount>3)c->stun=.28f;
 if(c->scars>=c->limit){c->dead=3.6f;c->spin=(side<0?1:-1)*(1.17f+chase_rand()*2.27f+limitf(amount/14,0,1)*2.49f)/sqrtf(c->mass);wrecks++;}
}
static void player_impact(Hull a,Pursuer*B,float nx,float nz,float closing,float slide){
 if(closing<=3.35f)return;Pursuer*A=a.owner;
 float across=nx*cosf(a.a)+nz*sinf(a.a),nose=nx*sinf(a.a)-nz*cosf(a.a),oncoming=nz*cosf(B->a)-nx*sinf(B->a);
 float flank=limitf((fabsf(across)-.49f)/.42f,0,1);if(nose>.72f&&oncoming<.45f)return;
 int cross=flank>.65f&&oncoming>.8f&&closing>5.5f;
 float square=cross?1:limitf((1.56f-slide/closing)/.74f,0,1);if(!square)return;
 float punch=limitf((closing-3.35f)/10.65f,0,1),weight=limitf(sqrtf(B->mass/A->mass),.8f,1.25f),exposure=(a.tail?.66f:1)*(1-.55f*sm(0,.63f,car.boost));
 float loss=(.0195f+.0715f*punch)*limitf(punch*7.5f,0,1)*(.43f+.57f*flank)*weight*square*exposure*.72f;
 if(car.time>=impact_until){impact_peak=0;impact_until=car.time+.43f;}float cost=fmaxf(0,loss-impact_peak);impact_peak+=cost;integrity=fmaxf(0,integrity-cost);
}
static void collide_hulls(Hull a,Hull b,Contact q){
 Pursuer*A=a.owner,*B=b.owner;float ma=collision_mass(A),mb=collision_mass(B),ra=(q.z-a.z)*q.nx-(q.x-a.x)*q.nz,rb=(q.z-b.z)*q.nx-(q.x-b.x)*q.nz;
 float ia=2.62f/(ma*(a.width*a.width+a.L*a.L)),ib=2.62f/(mb*(b.width*b.width+b.L*b.L)),wa=1/ma,wb=1/mb,inv=wa+wb,normal=inv+.42f*(ra*ra*ia+rb*rb*ib);
 float dx=A->dx-B->dx,dz=A->dz-B->dz,approach=dx*q.nx+dz*q.nz,along=dx*q.nz-dz*q.nx,friction=fabsf(along);
 separate_hulls(a,b,q);int fresh=B->hurt<=0&&(approach>1.26f||(q.side&&friction>2.1f)||q.depth>.11f);
 float restitution=approach<1.5f?0:q.side?.23f:.113f,force=fmaxf(0,approach)*(1+restitution)/normal,drag=limitf(along/inv,-force*.181f,force*.181f);
 float severity=limitf(.08f+fmaxf(0,approach)*.084f+friction*(q.side?.037f:.009f),0,1),lr=(q.nx*cosf(A->a)+q.nz*sinf(A->a))<0?-1:1,boosting=sm(0,.63f,car.boost);
 if(fresh&&A->player){
  hits++;B->hurt=.282f;B->stun=.18f+.394f*severity;
  float thorns=1+a.spike,scale=limitf(sqrtf(A->mass/B->mass),.76f,1.71f),amount=(.86f+severity*6.73f)*(q.side?thorns:1)*scale*(1+.87f*boosting);
  float push=(q.side?1.4f+severity*2.95f:severity*.93f)*(1+.68f*boosting);force+=push/inv;
  damage_pursuer(B,amount,lr);rams++;if(!B->dead)player_impact(a,B,q.nx,q.nz,approach,friction);
 }else if(!A->player&&fresh&&approach>6.5f){
  B->hurt=.31f;B->stun=.24f;float amount=fminf(10,approach*.51f);damage_pursuer(B,amount,lr);
  if(A->hurt<=0){A->hurt=.33f;damage_pursuer(A,amount*.72f,-lr);}
 }
 float fx=q.nx*force+q.nz*drag,fz=q.nz*force-q.nx*drag;
 A->dx-=fx*wa;A->dz-=fz*wa;B->dx+=fx*wb;B->dz+=fz*wb;
 A->yawRate=limitf(A->yawRate+ra*force*ia*(A->player?.17f:.64f),-2.85f,2.85f);B->yawRate=limitf(B->yawRate-rb*force*ib*.73f,-4.76f,4.76f);
}
static Hull make_hull(Pursuer*c,int tail){
 if(tail){float shiftx=c->x-car.x,shiftz=c->z-car.z;return(Hull){car.rearx+shiftx,car.rearz+shiftz,car.tow,1.395f,4.274f,.305f,car.reary,c,1};}
 return(Hull){c->x,c->z,c->a,c->width,c->L,c->spike,c->y,c,0};
}
static void solve_chase(void){
 player_hull=(Pursuer){.x=car.x,.y=car.y,.z=car.z,.a=car.a,.dx=car.dx,.dz=car.dz,.mass=3.11f,.width=1.483f,.L=4.03f,.spike=.457f,.player=1,.active=1,.yawRate=car.yawRate};
 Pursuer*owners[6]={&player_hull,&pursuers[0],&pursuers[1],&pursuers[2],&pursuers[3],&pursuers[4]};
 for(int j=0;j<6;j++)owners[j]->budget=.84f;
 for(int pass=0;pass<18;pass++){
  float worst=0;
  for(int j=0;j<7;j++)for(int k=j+1;k<7;k++){
   int ai=j<2?0:j-1,bi=k<2?0:k-1;if(ai==bi||!owners[ai]->active||!owners[bi]->active)continue;
   Hull a=make_hull(owners[ai],j==1),b=make_hull(owners[bi],k==1);Contact q=overlap_hulls(a,b);if(!q.exists)continue;
   worst=fmaxf(worst,q.depth);
   if(pass||a.owner->dead||b.owner->dead)separate_hulls(a,b,q);else collide_hulls(a,b,q);
  }
  if(!worst||(pass&&worst<.003f))break;
 }
 car.rearx+=player_hull.x-car.x;car.rearz+=player_hull.z-car.z;
 car.x=player_hull.x;car.z=player_hull.z;car.dx=player_hull.dx;car.dz=player_hull.dz;car.yawRate=player_hull.yawRate;
 car.speed=car.v=hypotf(car.dx,car.dz);
}
static void step_chase(float dt){
 if(paused)return;car.gap=fmaxf(0,car.gap-dt);if(car.time>=2&&!chase_started)launch_chase();if(!chase_started)return;
 for(int i=0;i<5;i++)hunt(&pursuers[i],dt);solve_chase();
 car.distance+=(fmaxf(0,car.dx*sinf(car.heading)-car.dz*cosf(car.heading))-car.progress)*dt;
}

enum {STARTBELL=1,GO,GOOD,SHATTER,CRASH,BOOST,PASS,WRECK,DRAG,READY,FLOWER,CHIME};
enum {ROCK,STEEL,SPARK,SMOKE,FLASH,PETAL,CRYSTAL,PORT,STARBOARD,TURBINE,BEAK};
typedef struct {
 V p,v,angles,spin;
 float age,life,r;
 int type,hops;
 U id;
} Part;
static Part debris[388];
static int headPart;
static float deathTime,impactSpeed,hitSide;
static void shed(V p,V motion,float size,float life,int kind){
 Part*d=&debris[headPart++%COUNT(debris)];
 *d=(Part){p,motion,{rnd()*3,rnd()*2,rnd()*5},
   {(rnd()-.5f)*23,(rnd()-.5f)*15,(rnd()-.5f)*27},0,life,size,kind,0,++seed};
 if(kind>=PORT){d->angles=v(0,0,0);d->spin=mul(d->spin,.68f);}
}
static void scatter(V p,float vx,float speed,int kind,int count){
 loop(i,count){
  float a=rnd()*TAU,m=7+sq(rnd())*(kind==SPARK?85:39);
  V u=v(vx+m*sn(a),4+rnd()*m*.73f,speed*(.31f+.56f*rnd())+m*cs(a));
  float s=kind==SPARK?.033f:kind==ROCK?.14f+sq(rnd())*.94f:.09f+sq(rnd())*.49f;
  if(kind==SMOKE||kind==FLASH){s=(kind==FLASH?.64f:1.35f)*(.38f+rnd());u=mul(u,.59f);u.z=-absf(u.z)-3;s*=1.31f;}
  shed(p,u,s,(kind==SPARK?.16f:kind==FLASH?.23f:.88f)*(.72f+1.42f*rnd()),kind);
 }
}
static void stepParts(float dt){
 loop(i,COUNT(debris)){
  Part*d=&debris[i];if(d->age>=d->life)continue;
  d->age+=dt;
  int air=d->type==SMOKE||d->type==FLASH;
  float wind=air?3:d->type==PETAL?2.2f:d->type==SPARK?1.55f:.81f;
  if(d->type==PETAL){
   d->v.y+=dt*(34+17*sn(d->age*18+d->id));d->v.x+=dt*24*cs(d->age*10+d->id);
  }
  d->v=mul(d->v,1-wind*dt);d->v.y+=dt*(air?5:-46);
  d->p=along(d->p,d->v,dt);d->angles=along(d->angles,d->spin,dt);
  if(air)continue;
  if(d->type>=PORT&&d->hops>0)d->spin=mul(d->spin,1-2*dt);
  // Transfer normal momentum back into the canyon and lose spin
  // against the face just as on a ground strike.
  for(int side0=-1;side0<=1;side0+=2){
   float edge=wall(d->p.z,side0)-side0*d->r;
   if((d->p.x-edge)*side0>0){
    d->p.x=edge;
    if(side0*d->v.x>0){d->v.x*=-.51f;d->v.z*=.76f;d->spin=mul(d->spin,-.68f);}
   }
  }
  float floor=terrain(d->p.x,d->p.z)+d->r*.45f;
  if(d->p.y<floor&&d->v.y<0){
   d->p.y=floor;d->hops++;
   d->v.y*=-.49f;d->v.z*=.78f;d->v.x*=.73f;
   d->spin=mul(d->spin,.65f);d->spin.x+=.037f*d->v.z;
   if(d->hops>3||d->type==SPARK)d->life=d->age;
  }
 }
}
static void saveTrace(Racer*r){
 r->trail=(r->trail+1)%TRACE;
 r->trace[r->trail]=(Crumb){r->p,r->yaw,r->pitch,r->bank};
}
static Crumb behind(Racer*r,int steps){return r->trace[(r->trail+TRACE-steps)%TRACE];}
static void spawn(int j,float x,float z,float speed){
 Racer*r=&team[j];*r=(Racer){0};
 r->p=along(ground(x,z),up,2.5f);r->speed=speed;
 r->pace=162+5*j;r->closest=-1;
 loop(i,TRACE){saveTrace(r);Crumb*c=&r->trace[r->trail];c->p.z-=(TRACE-1-i)*speed*STEP;c->p.y=terrain(c->p.x,c->p.z)+2.45f;}
}
static int place,wingLost;
static float placePulse;
static void standings(void){
 int next=1;
 for(int j=1;j<N;j++)if(!team[j].dead&&team[j].p.z>ship.p.z)next++;
 if(next!=place){placePulse=calm?0:.32f;place=next;}
}
static void grid(int menu){
 stageTime=raceTime=elapsed=shake=kick=jet=checkT=hitT=slip=white=deathTime=hitSide=0;
 stick=pull=pointer=keys=dragX=dragY=high=pressed=hot=peak=smashes=0;
 panCam=bankCam=velCam=0;seed=311;headPart=0;
 loop(i,COUNT(smashed))smashed[i]=-1;
 loop(i,COUNT(debris))debris[i].life=0;
 loop(j,N)spawn(j,!j?0:(j%2?1:-1)*(j<3?8:17),menu?-43800:((j+1)/2)*16,menu?73:53);
 trackY=ship.p.y;camSlope=0;
 standings();placePulse=0;wingLost=0;
}
static void startRace(void){grid(0);mode=COUNTDOWN;cue(STARTBELL);}
static void die(int j,float side0){
 Racer*r=&team[j];
 if(r->dead)return;
 r->dead=1;r->respawn=2.6f+rnd()*4;
 V p=r->p;
 if(!j){
  impactSpeed=r->speed;hitSide=side0;mode=COAST;stageTime=0;deathTime=0;
  shake=1.15f;white=1;checkT=hitT=0;
  r->done=max(0,p.z);high=r->done>file.record;
  if(high)file.record=r->done;
  cue(WRECK);
 }
 if(!j||absf(p.z-ship.p.z)<160){
  float z=r->speed*.24f,x=.34f*r->vx+side0*13;
  // The frame bursts back from the rock face. Loose hot flecks carry on.
  if(!j){
   z=-min(22,r->speed*.12f);p.z-=1.3f;
   if(absf(p.x-wall(p.z,-side0))<6)x=side0*(16+.15f*absf(r->vx));
  }
  if(j&&absf(p.z-ship.p.z)<80)cue(SHATTER);
  for(int k=-1;k<=1;k+=2)if(!(r->broken&(k<0?1:2))){
   shed(along(p,v(k,0,0),1.7f),v(x+k*22,8+rnd()*13,z*.82f),1.35f,2.4f,k<0?PORT:STARBOARD);
  }
  shed(p,v(x,10,z*.81f),1.3f,3,TURBINE);
  shed(p,v(x-9,18,z*.6f),.9f,2,BEAK);
  scatter(p,x,z,STEEL,j?9:32);scatter(along(p,v(0,1,-2),1.1f),x,z,SMOKE,j?6:15);
  scatter(along(p,v(0,1,-2),2),x,-29,FLASH,j?7:23);scatter(p,x,z,SPARK,j?16:66);
  r->vx=x*.68f;r->speed=z*.51f;r->vy=8;
 }
}
static void strike(int j,float sign,float impulse,int solid){
 Racer*r=&team[j];
 if(r->dead)return;
 int wing=sign>0?1:2;
 // A shallow graze sheds sparks. Give the player room to correct
 // before another contact with the same wall can count as a hit.
 if(solid&&(impulse>(j?77:93)||(r->broken&wing&&impulse>(j?36:53)))){die(j,sign);return;}
 if(r->bump>0)return;
 int graze=!j&&solid&&impulse<26;
 r->bump=j?.46f:.63f;r->slow=graze?.14f:.36f;r->speed*=graze?.94f:.80f;
 r->vx=sign*(26+.4f*impulse);r->vy+=5;
 r->dodge-=sign*4.5f;r->shock=sign*36;r->scrape++;
 V p=along(r->p,side(dir(r->yaw)),-sign*2.35f);
 int lost=!(r->broken&wing)&&solid&&!graze;
 if(!j)wingLost=lost;
 if(lost){
  r->broken|=wing;
  shed(p,v(-14*sign,11,r->speed*.65f),1.51f,1.86f,wing==1?PORT:STARBOARD);
 }
 scatter(p,r->vx,r->speed,SPARK,22);scatter(p,r->vx,r->speed,STEEL,6);
 if(!j){shake=.8f;kick=-.65f;hitT=.7f;cue(CRASH);}
}
static void obstacles(int j,V old){
 Racer*r=&team[j];V p=r->p;
 for(int sign=-1;sign<=1;sign+=2){
  float bank=wall(p.z,sign),gap=sign*(bank-p.x);
  if(gap<2.8f){
   float slope=(wall(p.z+1,sign)-wall(p.z-1,sign))*.5f;
   float vn=sign*(r->vx-slope*r->speed)/root(1+slope*slope);
   if(vn>2&&r->bump<=0)strike(j,-sign,vn,1);
   if(r->dead)return;
   r->p.x=bank-sign*2.86f;
   if(vn>0)r->vx=slope*r->speed-sign*min(53,11+.45f*vn);
   r->shock=-sign*29;
  }
 }
 int row=fl((p.z-516)/187);
 for(int i=max(0,(row-1)*3);i<(row+2)*3;i++){
  if(!presentSpire(i))continue;
  Spire s=spike(i);if(absf(s.z-p.z)>s.r+12)continue;
  float dx=p.x-s.x-s.tilt*max(0,p.y-terrain(s.x,s.z)),dz=p.z-s.z;
  // Swept nose and wing test, including the section travelled this tick.
  float scale=min(1,3.6f/max(.01f,len(sub(p,old))));
  V sweep=sub(p,old);
  int kind=species(i);
  if(kind==ROLLER)sweep.x-=rollOffset(i,raceTime)-rollOffset(i,raceTime-STEP);
  float q=bounded(-(dx*sweep.x+dz*sweep.z)/(sq(sweep.x)+sq(sweep.z)+.00001f),-1,scale);
  float xx=dx+sweep.x*q,zz=dz+sweep.z*q,gap=root(xx*xx+zz*zz)-s.r;
  float sign=xx>0?1:-1;
  float wing=(r->broken&(sign>0?1:2))?1.32f:3.05f;
  if(gap<wing){
   if(s.fragile){
    smashed[i%COUNT(smashed)]=i;
    if(kind==SEEDPOD){
     // A soft husk opens in the bow wave and gives way without braking.
     loop(k,26){
      float a=k*2.4f;
      V u=v(sn(a),cs(a),0);
      V o=along(v(s.x,p.y+1,s.z),u,s.r*.8f);
      shed(o,v(u.x*(9+22*rnd()),10+15*u.y,r->speed*(.43f+.56f*rnd())),
           .28f+.84f*rnd(),.78f+.59f*rnd(),PETAL);
     }
     if(!j){smashes++;kick=.11f;cue(FLOWER);}
    }else{
     int glass=kind==GLASS;
     scatter(v(s.x,p.y,s.z),.24f*r->vx,.36f*r->speed,glass?CRYSTAL:ROCK,glass?25:17);
     scatter(p,.42f*r->vx,r->speed*.76f,SMOKE,glass?3:7);
     r->speed*=r->thrust>.4f?.97f:glass?.9f:.83f;
     if(!j){smashes++;shake=glass?.31f:.52f;kick=.24f;cue(glass?CHIME:SHATTER);}
    }
    continue;
   }
   float vn=-(xx*r->vx+zz*r->speed)/max(1,s.r+gap);
   if(gap<.62f||absf(xx)<s.r+.34f){
    // A fresh outer wing can glance off the lip of a trunk. Deflect
    // beyond the hull radius so the next physics tick clears that rock.
    if(j||absf(xx)<s.r*.77f||(r->broken&(sign>0?1:2))||r->bump>0){
     die(j,sign);return;
    }
    strike(j,sign,48,1);
    float edge=s.x+s.tilt*max(0,p.y-terrain(s.x,s.z))+sign*(s.r+1.48f);
    r->p.x=bounded(edge,wall(p.z,-1)+2.86f,wall(p.z,1)-2.86f);
    return;
   }
   if(vn>0&&r->bump<=0)strike(j,sign,min(70,vn*.52f),1);
   if(r->dead)return;
  }else if(!j&&old.z<s.z&&p.z>=s.z&&gap<wing+6&&!s.fragile&&r->bump<=0){
   r->passes++;r->charge=.74f;checkT=.65f;cue(GOOD);kick=.55f;
  }
 }
}
// Other pilots pick a gap with enough room for a banking wing.
static float aiTarget(int j,float z){
 float dest=channel(z)+(j%2?1:-1)*(j<3?11:21);
 int row=fl((z-516)/187);
 for(int i=max(0,(row-1)*3);i<3*(row+2);i++){
  if(!presentSpire(i))continue;
  Spire s=spike(i);if(s.fragile)continue;
  // Aim for the gap at the predicted crossing time.
  if(species(i)==ROLLER)s=spikeAt(i,raceTime+max(0,s.z-team[j].p.z)/max(70,team[j].speed));
  float dx=dest-s.x;
  float push=(s.r+8-absf(dx))*ramp(153,30,absf(s.z-z));
  if(push>0)dest+=(dx<0?-push:push);
 }
 return dest;
}
static void stepRacer(int j,float dt){
 Racer*r=&team[j];V p=r->p;
 if(r->dead){
  if(j&&(r->respawn-=dt)<0){
   float z=ship.p.z-60;
   spawn(j,channel(z)+(j%2?16:-16),z,ship.speed*1.2f);
  }return;
 }
 int ai=j>0,rolling=mode==COUNTDOWN,menu=mode==TITLE;
 float t=stageTime,progress=ramp(0,19800,p.z);
 float steering=bounded(((keys&RIGHT)!=0)-((keys&LEFT)!=0)+stick,-1,1);
 float boost=0,brake=0;
 if(menu){steering=0;r->speed=62;}
 else if(rolling){
  r->speed=mix(54,140,ramp(0,1.6f,t));
  steering=mobile&&!ai?stick*mix(.16f,1,ramp(.42f,1.56f,t)):0;
  // The pack fans out before the player can catch it.
  if(ai)steering=(j%2?1:-1)*(j<3?.069f:.117f)*sn(PI*t/1.56f);
 }
 else if(ai){
  float z=p.z+96;
  float dest=aiTarget(j,z);
  if(p.z<440){
   float open=(j%2?1:-1)*(j<3?17:32);
   dest=mix(open,dest,ramp(270,440,p.z));
  }
  steering=bounded((dest-p.x)*.021f-.0021f*r->vx,-1,1);
  boost=ramp(.31f,.93f,sn(t*.95f+j*2.38f));
 }else{
  brake=(keys&BRAKE)||pull<-.48f;
  boost=!brake&&((keys&POWER)||pull>.30f);
  if(boost&&r->thrust<.14f&&r->boost==0){kick=1;cue(BOOST);}
 }
 if(!rolling&&!menu){
  float top=ai?r->pace+boost*63+52*progress+bounded(.15f*(ship.p.z-p.z),-36,133):
      176+progress*62+boost*(119+progress*17)+11*slip+27*r->charge-brake*87;
  if(ai&&absf(ship.p.z-p.z)>740){r->dead=1;r->respawn=2+rnd()*6;return;}
  top-=absf(r->steer)*4;
  r->speed=mix(r->speed,top,inert(r->slow>0?.52f:brake?3.85f:boost?3.1f:1.7f,dt));
  if(!j)peak=max(peak,ri(3.6f*r->speed));
 }
 r->boost=boost;r->thrust=mix(r->thrust,boost,inert(boost?12:6,dt));
 r->charge=max(0,r->charge-dt);r->bump=max(0,r->bump-dt);r->slow=max(0,r->slow-dt);
 // Catch the bank as soon as a thumb centres or reverses. Leave the
 // impact impulse intact and keep the ship's roll on its own spring.
 int thumb=mobile&&!ai;
 int centre=thumb&&(absf(steering)<.01f||steering*r->steer<0);
 r->steer=mix(r->steer,steering,inert(centre?35:thumb?19:13,dt));
 float wish=r->steer*(brake?74:103+25*r->thrust+14*progress);
 float response=7.25f;
 if(thumb&&r->bump<=0){
  if(centre||r->vx*steering<0)response=18;
  else if(absf(wish)<absf(r->vx))response=13;
  else response=9;
 }
 r->vx=mix(r->vx,wish+r->shock,inert(response,dt));
 r->shock*=1-6*dt;
 r->yaw=mix(r->yaw,.60f*arc(r->vx,r->speed)+.135f*r->steer,inert(11,dt));
 float turn=-r->steer*.88f+.22f*r->vx/100;
 if(menu){r->vx=cs(t*.79f)*5;r->yaw=.065f*sn(t*.82f);turn=.18f*sn(t*.91f+.7f);}
 r->dodge+=((turn-r->bank)*126-18*r->dodge)*dt;r->bank+=r->dodge*dt;
 p.x+=r->vx*dt;p.z+=r->speed*dt;
 float groundY=terrain(p.x,p.z);
 float slope=(terrain(p.x+r->vx*.045f,p.z+r->speed*.045f)-groundY)/max(1,r->speed*.045f);
 float want=groundY+2.34f+.16f*sn(t*3.7f+j)+.20f*r->thrust+.37f*absf(r->bank);
 r->vy+=(128*(want-p.y)+18*(r->speed*slope-r->vy))*dt;
 p.y=max(groundY+1.58f,p.y+r->vy*dt);
 r->pitch=mix(r->pitch,bounded(.015f+slope*.62f+.002f*r->vy+.025f*r->thrust,-.22f,.24f),inert(9,dt));
 V old=r->p;r->p=p;
 if(mode==RUN)obstacles(j,old);
 saveTrace(r);
}
static void run(float dt){
 elapsed+=dt;
 if(mode==TITLE&&ship.p.z> -1800){ship.p.z=-43800;trackY=ship.p.y=terrain(ship.p.x,ship.p.z)+2.4f;}
 if(mode==COAST){
  stageTime+=dt;
  float d=dt*(calm?.62f:mix(.32f,.72f,ramp(.55f,1.73f,stageTime)));
  deathTime+=d;stepParts(d);
  ship.p.x+=d*ship.vx;ship.p.z+=d*ship.speed;ship.speed*=1-2.8f*d;ship.vx*=1-2.55f*d;
  ship.p.x=bounded(ship.p.x,wall(ship.p.z,-1)+2.7f,wall(ship.p.z,1)-2.7f);
  ship.p.y=mix(ship.p.y,terrain(ship.p.x,ship.p.z)+1.4f,inert(3,d));
  shake*=1-4.7f*dt;white*=1-13*dt;
  if(stageTime>1.87f){mode=RESULT;pointer=keys=0;}
  return;
 }
 stageTime+=dt;

 if(mode==COUNTDOWN&&stageTime>=1.56f){mode=RUN;cue(GO);kick=1;jet=1;stageTime=0;ship.speed=156;}
 if(mode==RUN)raceTime+=dt;
 loop(i,mode==TITLE?1:N){stepRacer(i,dt);if(mode==COAST)return;}
 float draft=0;
 if(mode==RUN)for(int j=1;j<N;j++){
  Racer*r=&team[j];if(r->dead)continue;
  V d=sub(r->p,ship.p);
  draft=max(draft,ramp(13,3,absf(d.x))*ramp(90,30,d.z)*ramp(1,9,d.z));
  if(absf(d.z)<4.2f&&absf(d.x)<4.25f&&absf(d.y)<2&&ship.bump<=0&&r->bump<=0){
   float side0=d.x>0?-1:1;
   strike(0,side0,24,0);strike(j,-side0,24,0);
   if(absf(d.x)<1.5f&&ship.thrust>.66f&&ship.speed-r->speed>56)die(j,-side0);
  }
 }
 placePulse=max(0,placePulse-dt);
 if(mode==RUN)standings();
 stepParts(dt);
 slip=mix(slip,draft,inert(5,dt));
 checkT=max(0,checkT-dt);hitT=max(0,hitT-dt);
 jet=max(0,jet-dt);white=max(0,white-2*dt);shake*=1-5*dt;kick*=1-4.9f*dt;
 panCam=mix(panCam,ship.yaw,inert(8,dt));velCam=mix(velCam,ship.vx/104,inert(7,dt));
 bankCam=mix(bankCam,ship.bank,inert(7,dt));
 float followY=terrain(ship.p.x,ship.p.z)+2.34f;
 trackY=mix(trackY,followY,inert(11,dt));
 camSlope=mix(camSlope,(terrain(ship.p.x+ship.vx*.24f,ship.p.z+39)-followY+2.34f)/39,inert(5,dt));
}

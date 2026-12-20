// Retarget the two locomotion cycles to the proportions of each performer.
static Vec recorded(int type,int n,int i){
 const int16_t *q=motion[type][n&31][i];
 return Q(q[0]/8192.f,q[1]/8192.f,q[2]/8192.f);
}
static Vec samplePose(float t,int i,float run){
 int k=t;
 Vec a=vmix(recorded(0,k,i),recorded(0,k+1,i),t-k);
 Vec b=vmix(recorded(1,k,i),recorded(1,k+1,i),t-k);
 return norm(vmix(a,b,run));
}
typedef struct{
 Joint joints[13];
 Vec hand,lampDir;
 float run,hold,draw,land,kick;
} Performance;
static Performance poses[12];
// Contacts live on the suit, in the partner's moving frame. For a sideways
// meeting the nearer shoulder changes with the direction of the turn.
static Vec jacketPoint(Joint partner){
 if(meeting==FACING)return map(partner,Q(.152f,.242f,.111f));
 if(meeting==SIDE)return map(partner,Q(.171f*turnSide,.242f,-.058f*turnSide));
 return map(partner,Q(-.164f,.244f,-.037f));
}
static void perform(Actor*g,int id){
 V pos=g->p;
 int kind=g->kind,player=!id,guard=kind==1,held=victim&&id==victim,attack=victim&&player;

 float f=g->fall,t=action,phase=g->gait*16;
 float hold=0,draw=0,yank=0,release=0;
 PoseKey key={0};
 if(held||attack){
  float c=beat.contact;
  hold=interval(t,0,GRIP_AT,beat.letGo+.029f,beat.end-.01f);
  draw=interval(t,beat.wind,beat.finish,beat.letGo,beat.end-.041f);
  yank=pullWeight(t);
  release=interval(t,c-.011f,beat.finish+.025f,beat.letGo+.084f,beat.end-.011f);
  key=keyAt(t);
 }
 const Blocking *move=blockPose+variation;
 float recoil=held||attack?resistAt(t):0;
 float liftOff=held||attack?interval(t,.052f,GRIP_AT+.088f,beat.wind,beat.contact):0;
 float weight=held||attack?interval(t,beat.wind-.112f,beat.contact+.04f,beat.letGo,beat.end):0;
 float exitPose=attack?interval(t,beat.contact+.055f,beat.finish+.072f,beat.end-.207f,beat.end-.001f):0;
 float hurt=player&&!attack?hit:0,kick=ease(hurt,.44f,.401f)*ease(hurt,.202f,.348f);
 float recoilSide=player?dot(stagger,perp(dir(g->ang))):0;
 float braceSide=hurt>0?hitStep:sideSign;
 float recover=ease(hurt,.363f,.249f)*ease(hurt,0,.249f);
 float knees=ease(f,.014f,.595f),land=ease(f,.225f,.798f),rebound=sn(sat((f-.774f)*4.42f)*PI);
 if(g->dead&&!player){
  // Each release has its own weight. A low collapse settles on one knee.
  // An upright release takes longer to buckle and tips back first.
  if(g->motion==DIP||g->motion==SWEEP){
   knees=ease(f,.019f,.445f);
   land=ease(f,.343f,.821f);
  }else if(g->motion==BRACE||g->motion==RUSH){
   knees=ease(f,.106f,.68f);
   land=ease(f,.138f,.775f);
  }else if(g->motion==CROSS||g->motion==TURN){
   knees=ease(f,.044f,.532f);
   land=ease(f,.213f,.842f);
  }
 }
 float lock=attack||held?ease(t,0,.151f):0;
 // Carry the incoming stride into the first planted frame. Paired root
 // motion and recoil move the body without changing the source walk cycle.
 float speed=attack||held?approach[held]:g->pace;
 if(hurt>.30f&&!attack)speed=mix(speed,hitPace,ease(hurt,.30f,.384f));
 float pace=sat(speed/.85f)*(1-max(lock,max(knees,kick)));
 float sprint=sm((speed-1.58f)*.62f),run=sprint*pace;
 float breath=sn(g->idle*2.64f)*.0057f;
 float turn=clamp(g->lean,-1,1)*(1-lock)*(.34f+.66f*pace);
 V fw=dir(g->ang),right=perp(fw),fall=dir(g->tilt);
 Vec ahead=lift(fw,0),side=lift(right,0),up=Q(0,1,0);
 Joint localDir={Q(0,0,0),side,up,ahead};
 Vec motionPose[13];
 for(int i=0;i<13;i++)motionPose[i]=transform(localDir,samplePose(phase,i,sprint));
 float yaw=turn*.087f+.245f*recoilSide*(kick-.43f*recover)+(attack?key.twist*hold:held?sideSign*(-.103f*yank+.203f*release):0);
 float pitch=(player?.022f:.007f)+.028f*pace+.186f*recover+.26f*knees*(1-land);
 if(attack){
  pitch+=key.pitch*hold-.133f*recoil;
  yaw+=sideSign*.131f*recoil;
  if(variation==DIP||variation==SWEEP)pitch+=.082f*exitPose-.112f*weight;
  if(variation==RISE||variation==REBOUND)pitch-=.109f*exitPose;
  if(variation==CROSS||variation==TURN)yaw+=move->wheel*.45f*exitPose;
 }

 if(held){
  pitch+=move->bend*yank-.088f*release+.127f*ease(t,beat.letGo,beat.end);
  pitch+=.175f*recoil;
  yaw+=move->wheel*.39f*sideSign*weight+.22f*recoil*turnSide;
  if(variation==DIP)pitch+=.236f*weight;
  if(variation==BRACE)pitch-=.208f*release;
  if(variation==RUSH)pitch-=.129f*liftOff;
 }
 Vec ax=norm(vmix(side,motionPose[0],pace*.91f));
 Vec shoulders=norm(vmix(side,motionPose[1],pace*(guard?.36f:1)));
 // Strip the capture's fixed lateral bias. Counterbalance each passing step.
 float sway=.017f*pace*sn(PI*g->gait+.23f);
 float lead=clamp(vd(motionPose[2],ahead),-.046f,.292f)*pace*.65f;
 if(held||attack){
  sway+=sideSign*move->step*(held?-1.09f:.83f)*weight;
  if(variation==TURN||variation==CROSS)sway+=sideSign*(held?.129f:-.091f)*liftOff;
 }
 Vec torso=va(up,va(vm(ahead,pitch+lead),vm(side,sway+.048f*turn-(held?.041f:.039f)*hold*sideSign)));
 // Hit direction is horizontal. Apply it only for the duration of this actor's recoil.
 if(player&&hurt>0){
  // Let the shoulders finish their kick before the catch step folds in.
  torso=va(torso,lift(mul(stagger,.241f*kick-.049f*recover),0));
  float sideTravel=root(sq(torso.x)+sq(torso.z));
  if(sideTravel>.299f){torso.x*=.299f/sideTravel;torso.z*=.299f/sideTravel;}
 }
 torso=norm(torso);
 Vec down=lift(fall,.04f+.097f*rebound);
 torso=norm(vmix(torso,down,land));
 // Keep the fall on the same side as the released pose. Facing pairs
 // can land looking up without twisting the entire rig through half a turn.
 Vec lieSide=lift(mul(perp(fall),g->back?-1:1),0);
 // Travel on an arc even if facing directly away from the landing.
 V swivel=dir(g->ang+wrap(g->tilt+(g->back?PI:0)-g->ang)*land);
 Vec across=lift(perp(swivel),0);
 shoulders=norm(off(across,vs(shoulders,side),1-land));
 ax=norm(off(across,vs(ax,side),1-land));
 Vec beltUp=norm(vmix(vmix(up,torso,.31f),down,land));
 V pelvis=add(pos,add(mul(right,(.0035f*sn(g->idle))*(1-pace)+.019f*sn(PI*g->gait)*pace),mul(fall,.318f*knees)));
 Vec origin=lift(pelvis,0);
 Joint hips=orient(origin,ax,beltUp);
 Vec hip[2],knee[2],foot[2],toe[2];
 float height=0;
 for(int k=0;k<2;k++){
  int i=3+5*k,j=k?1:-1;
  hip[k]=map(hips,Q(.108f*j,-.005f,-.01f));
  Vec femur=norm(vmix(transform(localDir,Q(j*.012f,-1,.118f+j*.104f)),motionPose[i],pace));
  Vec calf=norm(vmix(transform(localDir,Q(-.015f*j,-1,-.124f+j*.126f)),motionPose[i+1],pace));
  knee[k]=off(hip[k],femur,.442f);foot[k]=off(knee[k],calf,.452f);
  toe[k]=norm(vmix(va(ahead,vm(side,j*.135f)),motionPose[i+2],pace));
  // Keep the foot pointed forward at toe-off, including through walk / run blends.
  float point=vd(toe[k],ahead);
  if(point<.31f)toe[k]=norm(off(toe[k],ahead,.31f-point));
  float touch=.078f+max(-.159f*toe[k].y,.037f*toe[k].y)-.055f*sq(toe[k].y);
  height=max(height,touch-foot[k].y);
 }
 height=min(1.002f,mix(height,.92f+.039f*cs(phase*PI/8+2.48f),run*.58f));
 height+=breath-.054f*kick-.118f*recover-(held?move->sink*yank+.031f*release:attack?key.lower*hold:0);
 if(attack||held)height-=.047f*recoil;
 if(attack&&(variation==SWEEP||variation==DIP))height-=.101f*exitPose;
 height=mix(height,.442f,knees)-land*.285f+.037f*rebound;
 hips.p.y=height; bones[0]=hips;
 Vec rib=map(hips,Q(0,.227f,-.03f));
 Joint chest=orient(rib,off(vm(shoulders,cs(yaw)),cross(torso,shoulders),-sn(yaw)),torso);
 bones[1]=chest;
 base=hips.p;AX=chest.x;AY=chest.y;AZ=chest.z;
 float headTurn=.49f*turn+.127f*sn(g->idle*1.52f)+(held?.31f*yank:attack?-.18f*hold+.24f*draw:0)*sideSign;
 float nod=.031f+.049f*pace-pitch*.6f+(attack?.152f*hold:0)-(held?.218f*yank+.112f*release:0)-.145f*kick+.193f*recover+.1f*land;
 float roll=.038f*turn+sideSign*(held?.132f:0)*yank-.152f*recoilSide*kick;
 if(held){
  if(meeting==FACING){headTurn-=.25f*sideSign*yank;nod+=.159f*recoil;}
  if(meeting==SIDE)headTurn+=.536f*turnSide*liftOff;
  if(variation==DIP||variation==CROSS)nod+=.431f*weight;
  roll+=move->wheel*.23f*release;
 }
 Vec headX=transform(chest,Q(cs(headTurn),sn(roll),-sn(headTurn)));
 Vec headY=transform(chest,Q(-sn(roll),cs(nod),sn(nod)));
 bones[2]=orient(map(chest,Q(0,.357f,.041f)),headX,headY);
 for(int k=0;k<2;k++){
  int i=3+5*k,j=k?1:-1;
  Vec hipP=off(hip[k],up,height),kneeP=off(knee[k],up,height),heel=off(foot[k],up,height);
  float brace=max(max(hold,release),max(kick,recover));
  if(brace>0){
   float lunge=attack?key.lower*.57f:0;
   Vec planted=map(localDir,Q((.127f+lunge*.45f)*j+.015f,.078f,j*(held?.129f:-.138f-lunge)*braceSide));
   if(held||attack){
    // Feet lag the moving hips. Settle the rear foot first, then the lead.
    float slip=ease(t,GRIP_AT+(j<0?.019f:.156f),beat.wind+(j<0?0:.16f));
    float drag=(yank-slip*(1-ease(t,beat.letGo,beat.end)));
    Vec travel=lift(dir(pairAngle),0);
    planted=off(planted,travel,(held?.219f:.075f)*drag);
    // Offset the toe lift on each foot during the pivot.
    float liftT=ease(t,GRIP_AT+(j<0?0:.119f),beat.finish-(j<0?.142f:0));
    float step=sn(PI*liftT);
    planted.y+=step*(.019f+.067f*absf(move->wheel));
    planted=off(planted,side,step*move->wheel*.133f*j);
    if(meeting==FACING)planted=off(planted,ahead,-.065f*recoil*j);
   }
   heel=vmix(heel,va(lift(pos,0),planted),brace);
   kneeP=vmix(kneeP,polePoint(hipP,heel,va(ahead,vm(side,.16f*j)),.443f,.451f),brace);
  }
  float spread=blockPose[g->motion].spread;
  V rest=add(pos,add(mul(fall,-.477f+(g->motion==RETURN?-.132f:.061f)*j),mul(perp(fall),(g->back?-spread:spread)*j)));
  Vec tail=lift(rest,.073f);
  heel=vmix(heel,tail,knees);
  float kneelLead=(g->motion==DIP||g->motion==SWEEP)?.103f*j:0;
  Vec kneel=off(off(hipP,ahead,.209f+kneelLead),up,-.368f);
  Vec grounded=off(vmix(hipP,tail,.52f),lieSide,j*(j<0?.051f:.217f));
  grounded.y=.087f;
  kneeP=vmix(kneeP,vmix(kneel,grounded,land),knees);
  kneeP.y=max(kneeP.y,.071f);
  float floor=.077f+max(-.173f*toe[k].y,.041f*toe[k].y)-.061f*sq(toe[k].y);
  heel.y=max(heel.y,mix(floor,.062f,knees));
  Vec later=across;
  bones[i]=orient(hipP,later,vs(hipP,kneeP));
  bones[i+1]=orient(kneeP,later,vs(kneeP,heel));
  Vec shoe=norm(vmix(toe[k],va(vm(lieSide,.8f*j),vm(up,-.2f)),land));
  Vec sole=norm(cross(later,shoe));
  bones[i+2]=orient(heel,cross(shoe,sole),sole);
  Vec shoulder=map(chest,Q(j*.192f,.249f,.045f));
  Vec arm=norm(vmix(transform(chest,Q(j*.212f,-1,-.18f)),motionPose[i+3],pace));
  Vec fore=norm(vmix(transform(chest,Q(j*.012f,-1,player&&k?.679f:.35f)),motionPose[i+4],pace));
  if(player&&k){
   // Keep the carried hand clear of the hip through the backswing.
   arm=norm(off(arm,side,.06f+.093f*pace));
   fore=norm(off(fore,up,-.381f*run));
  }
  // A compact flinch followed by a lower guard. Rotate, then reconstruct
  // each segment at its rest length so the cuff and hand stay attached.
  if(hurt>0){
   float near=sat(.5f-j*recoilSide*.48f);
   arm=norm(vmix(arm,transform(chest,Q(j*(.39f+.18f*near),-.88f,-.32f)),kick));
   fore=norm(vmix(fore,transform(chest,Q(.167f*j,-.31f+.47f*near,.93f)),kick));
   arm=norm(vmix(arm,transform(chest,Q(.30f*j,-.955f,k?-.19f:.066f)),recover));
   fore=norm(vmix(fore,transform(chest,k?Q(.11f,-.78f,.68f):Q(.54f,.12f,.887f)),recover));
  }
  Vec elbow=off(shoulder,arm,.302f),hand=off(elbow,fore,.271f);
  Vec pole=transform(chest,Q(.66f*j,-.747f,-.92f));
  float ik=0,attach=0;
  if(guard){
   float fire=sat((g->hit-.092f)*11);
   hand=local(j*.023f,.294f+.095f*fire+.016f*cs(PI*g->gait)*pace,.382f+.051f*j-.097f*fire);
   pole=transform(chest,Q(.43f*j,-1,-.16f));
   if(held){
    Vec catchHand=k?local(.328f,.157f,.304f):local(-.151f,.401f,.218f);
    Vec staggerHand=local(.321f*j,.29f+.134f*j,.208f);
    if(variation==RISE)staggerHand=local(.389f*j,.312f+.18f*j,.114f);
    if(variation==SWEEP)staggerHand=local(.207f*j,.142f-.086f*j,.228f);
    if(variation==RETURN)staggerHand=local((.34f-.083f*j)*j,.327f-.189f*j,.176f);
    if(meeting==SIDE){
     catchHand=local(.32f*j,.33f+.113f*j*turnSide,.22f);
     staggerHand=variation==TURN?local(.468f*j,.298f+.235f*j,.079f):local(.294f*j,-.059f,.286f);
    }else if(meeting==FACING){
     catchHand=k?local(.354f,.218f,.284f):local(-.231f,.471f,.225f);
     if(variation==BRACE)staggerHand=local(.485f*j,.504f+.074f*j,.102f);
     if(variation==REBOUND)staggerHand=local(.279f*j,.148f-.245f*j,.206f);
     if(variation==CROSS)staggerHand=local(.406f*j,.34f-.211f*j,.083f);
     if(variation==RUSH)staggerHand=local(.403f*j,.074f,.018f);
    }
    hand=vmix(hand,catchHand,ease(t,.084f,beat.wind-.022f));
    if(noticed){
     Vec flinch=k?local(.288f,.388f,.202f):local(-.179f,.603f,.236f);
     if(variation==REBOUND)flinch=local(.354f*j,.497f-.194f*j,.18f);
     hand=vmix(hand,flinch,sat(recoil));
    }
    hand=vmix(hand,staggerHand,ease(t,beat.contact-.026f,beat.finish+.046f));
   }
   ik=1;
  }else if(attack){
   Joint partner=poses[victim].joints[1];
   // Solve all the way to the palm. Both sleeves follow the partner's
   // pose on this exact frame, including the first part of the release.
   Vec target=jacketPoint(partner);
   if(k){
    if(meeting==BEHIND)target=map(partner,key.carry);
    else target=va(partner.p,transform(localDir,key.carry));
   }
   attach=k?interval(t,.038f,GRIP_AT+.041f,beat.letGo+.039f,beat.end-.022f):gripWeight(t);
   if(k){
    float part=ease(t,beat.letGo-.039f,beat.letGo+.153f);
    // Continue the arm's existing arc before returning to the walk cycle.
    Vec rest=Q(.364f,.129f,.227f);
    if(variation==SWEEP||variation==DIP)rest=Q(.333f,-.171f,.189f);
    if(variation==RISE||variation==REBOUND)rest=Q(.52f,.275f,.272f);
    if(variation==RETURN||variation==TURN)rest=Q(.144f,.166f,.326f);
    if(variation==BRACE)rest=Q(.145f,.073f,.316f);
    if(variation==CROSS||variation==RUSH)rest=Q(.489f,.151f,.18f);
    Vec end=map(chest,rest);
    target=vmix(target,end,part);
   }
   hand=vmix(hand,target,attach);
   // The hand clears the jacket on a shallow outward arc. A straight
   // blend through the shoulder can otherwise flip a folded elbow.
   if(!k)hand=off(hand,ahead,.126f*sn(PI*attach));
   Vec swing=transform(localDir,k?Q(.98f,-.667f-.112f*draw,-.321f):Q(-.89f,-.503f,.126f));
   pole=vmix(pole,swing,attach);ik=attach;
  }
  Vec hanging=local(j*.46f,.111f+.25f*j,.14f);
  if(g->back)hanging=local(j*.489f,.279f-.089f*j,.239f);
  else if(g->motion==DIP||g->motion==SWEEP)hanging=local(j*.312f,-.143f,.355f);
  hand=vmix(hand,hanging,knees);
  hand=vmix(hand,local(j*(.415f+.137f*j),.385f+.269f*j,.07f),land);hand.y=max(.078f,hand.y);
  Vec reachHand=vs(hand,shoulder);
  float armLimit=.572f+.066f*attach;
  if(vd(reachHand,reachHand)>sq(armLimit))hand=off(shoulder,norm(reachHand),armLimit);
  elbow=vmix(elbow,polePoint(shoulder,hand,pole,.302f,.271f+.066f*attach),max(ik,knees));
  elbow=vmix(elbow,local(j*.364f,.273f+.116f*j,.057f),land);elbow.y=max(elbow.y,.072f);
  Vec armDir=norm(vs(shoulder,elbow));
  Vec foreDir=norm(vs(elbow,hand));
  elbow=off(shoulder,armDir,-.302f);
  bones[i+3]=sleeve(chest,shoulder,armDir);
  bones[i+4]=sleeve(bones[i+3],elbow,foreDir);
 }
 Performance *q=poses+id;
 memcpy(q->joints,bones,sizeof(bones));
 q->run=run;q->hold=hold;q->draw=draw;q->land=land;q->kick=kick;
 q->hand=off(bones[12].p,bones[12].y,-.337f);
 if(guard){
  float drift=torchDrift(g);
  Vec axis=norm(va(ahead,va(vm(side,drift),vm(up,-.14f+drift+.115f*sat((g->hit-.075f)*10)))));
  if(held){
   float loose=.247f*yank+.79f*ease(t,beat.contact-.017f,beat.finish);
   axis=va(axis,va(vm(AX,move->wheel*liftOff+.58f*turnSide*recoil),
                   vm(AY,(variation==DIP?-.75f:.11f)*liftOff-.41f*recoil)));
   axis=norm(va(axis,va(vm(AX,.61f*loose*sideSign),vm(AY,-1.16f*loose))));
  }
  q->lampDir=norm(vmix(axis,AX,land));
  lampsAt[id]=off(off(q->hand,AY,.033f),q->lampDir,.22f);
 }
}
static void drawPerformer(Actor*g,int id){
 V pos=g->p;float x=px(pos),y=py(pos,1);
 if(x<-zoom*2||x>W+zoom*2||y<-zoom*2||y>H+zoom*2)return;
 sampleW=W;sampleH=H;occluded=!g->dead&&mode!=UP;who=id;
 int kind=g->kind,player=!id,guard=kind==1,held=victim&&id==victim,attack=victim&&player;
 Performance *q=poses+id;
 memcpy(bones,q->joints,sizeof(bones));
 Joint chest=bones[1],hips=bones[0];
 AX=chest.x;AY=chest.y;AZ=chest.z;base=hips.p;
 Vec ahead=lift(dir(g->ang),0),side=lift(perp(dir(g->ang)),0),up=Q(0,1,0);
 float hold=q->hold,draw=q->draw,kick=q->kick,land=q->land,run=q->run;
 pigment[0]=player?0xb4b2ac:guard?(id%2?0x8a8870:0x7a8084):0xd6b788;
 pigment[1]=kind==2?0xdaa882:guard?0xd29873:0xf8b284;
 pigment[2]=kind==2?0x9a8b76:guard?0x32271f:0x37271c;
 pigment[3]=kind==2?0xb78464:0x28221e;
 pigment[4]=0x39312b;
 pigment[5]=player?0x818190:guard?0x575546:0x665443;
 pigment[6]=guard?0x424034:0xffefda;
 pigment[7]=guard?0x38332b:0xf52f19;
 pigment[8]=guard?0x524f43:kind==2?0xb49469:0x736676;
 lightActor(g,id,land);
 flashRed=player?kick*.48f:held?.57f*sat(g->hit*7):0;
 if(guard&&g->awake)flashRed=.044f+.31f*sat((g->hit-.075f)*10);
 castShadows(g);
 if(guard){SKIN(uniform);}else{SKIN(jacket);}
 SKIN(face);SKIN(hands);SKIN(hair);SKIN(shoes);
 gloss=6;
 if(guard){
  Joint head=bones[2];
  oval(map(head,Q(0,.188f,.029f)),head.y,head.x,.105f,.094f,.128f,0x434436);
  oval(map(head,Q(0,.174f,.151f)),head.y,head.x,.021f,.019f,.006f,0xbb985b);
  oval(map(head,Q(0,.158f,.142f)),head.y,head.x,.098f,.012f,.093f,0x4a4434);
  // Webbing follows the chest while the utility belt follows the pelvis.
  Ring belt[]={{map(hips,Q(0,.055f,.011f)),.185f,.131f,0x1e1915},
   {map(hips,Q(0,.067f,.011f)),.19f,.134f,0x363128},
   {map(hips,Q(0,.113f,.009f)),.187f,.133f,0x312e27}};
  LOFT(belt,hips.x,14);
  oval(map(hips,Q(0,.088f,.139f)),hips.y,hips.x,.042f,.029f,.011f,0x967b52);
  for(int j=-1;j<=1;j+=2){
   oval(map(chest,Q(j*.143f,.306f,.023f)),chest.y,chest.x,.057f,.02f,.063f,0x4a4331);
   oval(map(chest,Q(j*.088f,.141f,.169f)),chest.y,chest.x,.055f,.057f,.021f,0x504c3d);
   taper(map(chest,Q(j*.129f,.318f,.026f)),map(chest,Q(j*.131f,.17f,-.083f)),.022f,.028f,0x2a281e);
   taper(map(chest,Q(j*.129f,.318f,.026f)),map(chest,Q(j*.113f,.152f,.155f)),.025f,.032f,0x3d392b);
   oval(map(hips,Q(j*.162f,.102f,0)),hips.y,hips.x,.056f,.079f,.068f,0x232020);
  }
 }
 int j=1;
 Vec knuckle=vm(bones[12].y,-1),hand=off(bones[12].p,knuckle,.337f);
  if(player&&j==1){
   Vec grip=off(hand,knuckle,.003f);
   Vec point=norm(va(ahead,va(vm(AX,.142f),vm(up,-.78f+.57f*run))));
   if(attack){
    float a=keyAt(action).arc;
    float lateral=variation==RETURN?-.92f+.81f*draw:-.86f+.67f*draw;
    float along=.53f+.537f*draw-.624f*sn(PI*draw);
    Vec d=norm(va(vm(side,lateral),va(vm(ahead,along*cs(a)),vm(up,sn(a)))));
    point=norm(vmix(point,d,hold));
   }
   Vec normal=norm(cross(point,up)),spine=cross(normal,point);
   Vec tip=off(grip,point,.322f),hilt=off(grip,point,.058f);
   taper(off(grip,point,-.096f),hilt,.019f,.017f,0x131619);
   tipAt=tip;Vec e=off(hilt,spine,.028f),h=off(hilt,spine,-.029f);
   Vec edge=off(off(hilt,point,.19f),spine,-.024f);
   float edgeLight=sat(.16f+under*.47f+keyPower*.5f);
   float streak=attack?beatAccent(action):0;
   U silver=blend(tone(0x909496,edgeLight),0xffeed7,streak);
   // Bevel catches a short highlight even when the broad face is edge-on.
   taper(hilt,tip,.012f,.004f,LIT|silver);
   Vertex a=vertex(e,up,LIT|tone(0x617075,edgeLight)),b=vertex(h,up,LIT|silver),c=vertex(tip,up,LIT|silver);
   tri(a,b,c);tri(b,c,vertex(edge,up,LIT|silver));
  }else if(guard&&j==1){
   Vec h=off(hand,AY,.033f),v=q->lampDir;
   taper(off(h,v,-.167f),off(h,v,.169f),.044f,.036f,0x191c1e);
   taper(off(h,v,.146f),off(h,v,.214f),.032f,.049f,0x28292a);
   if(!g->dead||(held&&action<beat.contact+.082f))oval(off(h,v,.218f),v,AY,.044f,.014f,.046f,LIT|0xfff5d8);
  }else if(kind==2&&j>0){
   Vec bag=off(hand,AY,-.223f);
   Ring caseMesh[]={{off(bag,AY,-.142f),.049f,.207f,0x291c15},{bag,.071f,.221f,0x4f3726},
    {off(bag,AY,.147f),.068f,.214f,0x493227},{off(bag,AY,.164f),.039f,.177f,0x2b2119}};
   LOFT(caseMesh,AX,10);
   taper(off(hand,AY,-.112f),hand,.013f,.013f,0x322622);
  }
}
#ifdef POSE_CHECK
static void rig(Actor*g,int id){perform(g,id);drawPerformer(g,id);}
#endif

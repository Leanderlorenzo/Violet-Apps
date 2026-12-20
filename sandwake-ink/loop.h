static float accumulator,camY,tracking,swoop,clearanceTime,clearanceSlope;
void size(int x,int y){
 int w=W,h=H;
 W=(int)clamp(x,240,MAXW);H=(int)clamp(y,212,minf(MAXH,PIXEL_CAP/W));
 if(held){
  // A live quality change must not move the joystick under the thumb.
  float sx=(float)W/w,sy=(float)H/h;
  downX*=sx;stickX*=sx;downY*=sy;stickY*=sy;
 }
}
void insets(int l,int t,int r,int b,int app){
 padL=clamp(l,0,W/5);padR=clamp(r,0,W/5);
 padT=clamp(t,0,H/7);padB=clamp(b,0,H/7);embedded=app;}
void boot(int world,int stage,int silence){clearanceSlope=clearanceTime=0;typeAge=0;typeMode=TITLE;muted=silence;bake(world);atmosphere();initSound();start(0);region=stage>=0&&stage<LAST?stage:0;mode=TITLE;draped=0;for(int i=0;i<84;i++)drape(1.f/90);setSun(0);camY=hero.p.y;}
void advance(float dt){
 tickLetters(dt);
 accumulator+=clamp(dt,0,.116f);
 float tick=1.f/90;
 while(accumulator>=tick){
  step(tick);accumulator-=tick;
  if(mode==PAUSE)continue;
  float action=beast.state==LOCK||beast.state==BREACH;
  if(beast.state==SEEK)action=ss(.33f,1.8f,beast.age)*.52f;
  if(beast.state==SINK&&!retreat)action=ss(1.26f,0,beast.age);
  if(beast.state==RIDE)action=ss(1.19f,.71f,beast.age);
  if((beast.state==LOCK&&!locationKnown())||(inStorm()&&beast.state==SEEK))action*=.42f;
  float distance=(beast.state==SEEK?beast.tgt.z:impact.z);
  focusDist=mix(focusDist,action>0?clamp(hero.p.z-distance,0,23):0,tick*5);
  // For a rear strike, arc out to the flank. Latch the side once so
  // crossing the thumper line cannot flip the camera during a fall.
  float aim=0;
  if((beast.state==LOCK||beast.state==BREACH)&&mode!=DEAD){
   float x=impact.x-hero.p.x,behind=hero.p.z-impact.z;
   if(!orbitSide&&behind>1.1f)orbitSide=x<0?-1:1;
   float rear=ss(.37f,.939f,behind/maxf(1,dist(hero.p,impact)));
   float near=ss(17,5,behind);
   aim=orbitSide*rear*(.35f+.56f*near);
   if(beast.state==LOCK)aim*=!locationKnown()?0:ss(0,.82f,beast.age);
   if(beast.state==BREACH)aim*=1-.23f*ss(1.22f,1.87f,beast.age);
  }
  // Look through the turn so the waypoint moves across the rider's
  // heading as the worm banks. Unwind on the glide down to stone.
  if(beast.state==RIDE){
   // Keep the side angle just until the leap clears the jaw.
   float follow=ss(.56f,1.56f,beast.age)*rideYaw*(1+.20f*rideYaw*rideYaw);
   aim=mix(orbit,follow,ss(.26f,.51f,beast.age));
  }
  // Keep the flank until the arch is submerged. Unwinding on
  // impact moves the camera straight through the descending body.
  if(beast.state==SINK&&!retreat&&beast.age<.48f)aim=orbit;
  orbit=mix(orbit,aim,(beast.state==RIDE?4.9f:aim==0?2.72f:6.9f)*tick);
  if(absf(orbit)<.001f)orbit=0;
  swoop=mix(swoop,action,4*tick);
  camY=mix(camY,hero.p.y+.54f*footLift,(release>0?15:hero.ride>0?6:10)*tick);
  if(absf(camY-hero.p.y)>8||time-bootTime<.015f)camY=hero.p.y;
  tracking=mix(tracking,hero.vel.x*.114f+hero.ride*hero.fwd.x*.24f,4*tick);
 }
}
U *pixels(void){
 for(int i=0;i<W*H;i++){dep[i]=999;pix[i]=0x37251b;kind[i]=AIR;}
 float tall=portraitMix();
 float intro=mode==TITLE?1:ss(1.22f,0,time-bootTime);
 float aboard=beast.state==RIDE?1-boarding:hero.ride;
 float catchUp=beast.state==RIDE?ss(1.31f,.58f,beast.age):0;
 float fold=plantingPose();
 float crane=swoop*maxf(1-aboard,catchUp)*(1-fold*.86f);
 float boom=shockPower*(beast.state==BREACH?ss(0,.18f,beast.age)*ss(.72f,.34f,beast.age):0);
 crane*=1-.932f*fallZoom;float reach=focusDist*crane;
 aboard*=1-catchUp;
 ca=cs(orbit);sa=sine(orbit);
 F=H*(1.1f-.045f*hero.pace-.07f*intro);mid=W*.50f;
 // A tall screen reveals more foreground. Widen the field of view at a
 // breach so a sidelong dodge and the point of impact stay in frame.
 F=minf(F,W*(1.34f-.22f*intro-.337f*crane-.21f*aboard));
 if(crane>0&&!(beast.state==LOCK&&!locationKnown())&&beast.state>=LOCK&&!retreat&&mode!=DEAD){
  float push=clamp(((impact.x-hero.p.x)*ca-(impact.z-hero.p.z)*sa)*1.12f,-8,8);
  mid-=crane*minf(H,W*.77f)*(.025f*push);
 }
 hor=H*(.455f-.013f*intro-.096f*crane-.069f*aboard-.043f*catchUp*(1-boarding));
 hor+=tall*H*(.045f+.06f*crane+.06f*aboard);
 V p=hero.p;
 float zoom=2.44f*sine(PI*release)+5.60f-1.45f*intro-.93f*fold-.45f*fallZoom+12.7f*crane+4.4f*aboard+reach*.91f;
 // Keep the far jaw in view as it rolls down the lee slope. Only
 // retreat when it would otherwise pass the near edge of the lens.
 float arc=beast.state==BREACH?ss(.31f,1.83f,beast.age):
           beast.state==SINK&&!retreat?ss(.91f,.08f,beast.age)*ss(.31f,1.83f,ridePhase):
           beast.state==RIDE?ss(.64f,0,beast.age)*ss(.31f,1.83f,ridePhase):0;
 float dolly=arc*ss(1,10,focusDist)*crane;
 zoom+=dolly*(9.8f+4.62f*tall)+.66f*intro;
 float jitter=shake*(.61f+.39f*sine(31*time));
 float vibration=(shake+.38f*stumble)*H;
 mid+=vibration*(.007f*cs(time*52)+.0036f*cs(time*85));
 hor+=vibration*(.0098f*sine(time*62)+.004f*cs(time*92));
 hor-=H*(.062f*fold+.143f*fallZoom);
 hor-=H*.119f*boom;
 cam=v(p.x+.446f*(1-tall)*(1-intro)*(1-crane)*(1-aboard)+intro*(1.04f-.49f*tall)+tracking*(1-.28f*tall)+.32f*fold*handSide+.056f*jitter*cs(46*time),camY+2.045f+dolly*2.63f+zoom*.142f*boom+fallZoom*.56f-.174f*intro-.16f*fold+6.51f*crane+2.07f*aboard+reach*.067f+.057f*jitter*sine(time*74)+.006f*hero.moving*(1-load)*sine(hero.stride*2),p.z-zoom);
 if(orbit!=0){
  float x=cam.x-p.x;
  cam.x=p.x+x*ca-zoom*sa;
  cam.z=p.z-x*sa-zoom*ca;
 }
 if(mode==DEAD){ca=1;sa=0;cam.y=field(impact.x,impact.z)+4.65f;cam.z=impact.z-10;cam.x=impact.x;hor=H*.44f;zoom=10;}
 for(int i=1;i<7&&mode!=DEAD;i++){
  float x=cam.x+(p.x-cam.x)*i/7,z=mix(cam.z,p.z,i/7.f);
  cam.y=maxf(cam.y,field(x,z)+.43f+.245f*i);
 }
 // When a steep near crest crosses the sightline, raise the level
 // camera only enough to clear it. Keep the horizon on screen.
 float extra=0;
 if((mode==WALK||mode==PAUSE)&&beast.state!=RIDE&&!release&&!knocked){
  // From across a lure, the breaking bank can pass between the
  // camera and the runner. Clear that ridge with the same level lens.
  float across=locationKnown()&&thumped?ss(hitRadius+1,hitRadius+3,dist(impact,p)):0;
  for(int i=1;i<24;i++){
   float t=i/25.f;
   V q=lerp(p,cam,t);
   float d=field(q.x,q.z)-q.y+.16f-.46f*(1-t);
   if(across>0&&t>.14f){
    float crest=swell(q.x,q.z);
    d+=across*maxf(0,crest-.14f);
   }
   extra=maxf(extra,d/(t*zoom));
  }
 }
 float dt=clamp(time-clearanceTime,0,.12f);clearanceTime=time;
 if(mode==TITLE||mode==DEAD||time-bootTime<.045f)clearanceSlope=0;
 if(mode!=PAUSE)clearanceSlope=maxf(minf(.65f,extra),clearanceSlope*(1-4.3f*dt));
 if(clearanceSlope>.002f&&mode!=DEAD){
  float climb=clearanceSlope*zoom;
  cam.y+=climb;hor=maxf(H*.218f,hor-clearanceSlope*F);
  F=minf(F,zoom*(H*.862f-hor)/maxf(1,cam.y-p.y));
 }
 if(mode==WALK&&(release>0||knocked)){
  // Stay centred through the descent, even over a steep slip face.
  float feet=hor+F*(cam.y-p.y-footLift)/zoom;
  hor-=clamp(feet-H*.795f,0,H*.36f);
 }else if(mode==WALK&&crane<.4f&&aboard<.01f){
  float feet=hor+F*(cam.y-p.y)/zoom;
  hor-=clamp(feet-H*.884f,0,H*.114f);
 }
 // Fit the approaching mouth and the feet together. This move is
 // gated by the reveal to avoid giving the strike away inside a storm.
 if(mode!=DEAD&&!retreat&&((beast.state==LOCK&&locationKnown())||beast.state==BREACH||beast.state==RIDE||beast.state==SINK)){
  float action=beast.state==LOCK?ss(0,.69f,beast.age-lockSpan+warningSpan):
   beast.state==RIDE?ss(.95f,.12f,beast.age):
   beast.state==SINK?ss(.96f,.04f,beast.age):1;
  action*=1-fallZoom;
  V dir=beast.state==LOCK?breachAxis():strikeDir;
  float length=beast.state==BREACH?clamp(beast.age,.72f,1.79f):beast.state==RIDE?ridePhase:beast.state==SINK?minf(ridePhase,1.79f):.72f;
  V head=add(impact,mul(dir,8.76f*length));
  float z=depthOf(head);
  if(action>0){
   z=maxf(z,4.4f);
   float center=lateral(hero.p)/maxf(1,depthOf(hero.p));
   float diff=lateral(head)/z-center;
   float radius=4.25f/z;
   float fit=minf(F,maxf(.557f*W,W*.71f/(absf(diff)+radius)));
   float change=ss(.24f,.49f,F*(absf(diff)+radius)/W);
   float bias=clamp(-diff*.46f*fit,-.245f*W,.245f*W);
   mid=mix(mid,W*.50f+bias-center*fit,action*change);
   F=mix(F,fit,action*change);
  }
 }
 // Reserve space for the nearest edge of the real strike zone above
 // the action prompt. Leave the horizon level, including on a sprint.
 if(locationKnown()){
  float t=beast.age-(lockSpan-warningSpan);
  float blend=ss(0,.21f,t)*ss(0,.24f,lockSpan-beast.age);
  float bottom=hor,lo=mid,hi=mid;
  for(int j=0;j<24;j++){
   float a=TAU*j/24;
   S s=project(strikeBed(impact.x+hitRadius*cs(a),impact.z+hitRadius*sine(a)));
   if(s.z<.5f)continue;
   bottom=maxf(bottom,s.y);lo=minf(lo,s.x);hi=maxf(hi,s.x);
  }
  float available=promptY()-units()*16-hor;
  if(available>0&&bottom>hor+available){
   float f=mix(1,maxf(.80f,available/(bottom-hor)),blend);
   F*=f;lo=mid+(lo-mid)*f;hi=mid+(hi-mid)*f;
  }
  float shift=maxf(0,W*.065f-lo)-maxf(0,hi-W*.935f);
  mid+=clamp(shift,-.14f*W,.14f*W)*blend;
 }
 if(tall>0&&mode!=DEAD){
  // Follow the player through a rear strike and the arc onto the back.
  float eye=project(add(hero.p,v(0,footLift,0))).x;
  mid+=clamp(eye,W*.245f,W*.755f)-eye;
 }
 U simulationSeed=seed;
 light();pigments();sky();ground();pebbles();
 paint=CRAG;stones();
 int mounted=beast.state==RIDE&&boarding<.06f;
 if(!mounted)figureLight();
 paint=CHIP;tracks();paint=HIDE;worm();
 if(mounted)figureLight();
 inkContours();motes();squall();ui();
 seed=simulationSeed;
 for(int k=0;k<W*H;k++){
 U a=pix[k];
 if(flash>.01f&&mode==WALK)a=tint(a,sun,flash*.13f);
#ifdef PHONE
 pix[k]=a|0xff000000;
#else
 pix[k]=0xff000000|rgb(BL(a),G(a),R(a));
#endif
 }
 return pix;
}
int status(int k){
 switch(k){
  case 0:return mode;case 1:return region==LAST?0:region;case 2:return muted;
  case 3:return routeSeed;case 4:return beast.state;case 5:return (int)distance;
  case 6:return canRide();case 7:return (int)(hero.noise*100);
  case 8:return (int)(hero.p.x*100);case 9:return (int)(hero.p.z*100);
  case 10:return safe;case 11:return rideCount;case 12:return steps;
  case 13:return (int)(storm*100);case 14:return knocked;case 15:return (int)(plantTime*1000);
  case 16:return shockCount;case 17:return castMiss;case 18:return throws;
  case 19:return (int)(100*gripLeft);case 20:return (int)(100*rideYaw);
  case 21:return beast.state==RIDE&&autoRide;case 22:return (int)(100*rein);case 23:return (int)(100*bank);
  case 24:return locationKnown();case 25:return (int)(100*equipment);case 26:return exitRequested;case 27:return held;case 28:return typeAge<1.30f;
  default:return 0;
 }
}
void touchMode(int v){touchUI=v;}

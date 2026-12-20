// The simulation ticks at 90 Hz. Count whole ticks to avoid drift across
// repeated days. A retry or a new crossing does not change the hour.
enum { WHITE_HAZE, RED_DUNES, AMBER, DAY_TICKS=90*90 };
static int solarTick, firstLight, secondLight;
static float progress, skyTime;
static void setSun(int tick){
 solarTick=tick%DAY_TICKS;
 skyTime=solarTick*(1.f/90);
 if(skyTime<46){
  firstLight=WHITE_HAZE;secondLight=RED_DUNES;
  progress=ss(10,26,skyTime);
 }else if(skyTime<75){
  firstLight=RED_DUNES;secondLight=AMBER;
  progress=ss(46,60,skyTime);
 }else{
  firstLight=AMBER;secondLight=WHITE_HAZE;
  progress=ss(75,90,skyTime);
 }
 // Sound, footfall propagation and the sky all use the same clock.
 amberLight=mix(firstLight==AMBER,secondLight==AMBER,progress);
}

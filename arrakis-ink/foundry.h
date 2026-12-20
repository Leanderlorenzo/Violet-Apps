// The crawler carries its own material axes through tilt, roll and pitch.
// Resolve wind wear on high plates, dark streaks under the deck and sand
// packed into the lower hull in that frame, even during a feeding shot.
static V rigOrigin,rigX,rigY,rigZ;
static float machineryDetail;
static inline U weather(U col,V p){
 V off=sub(p,rigOrigin);
 float x=dot(off,rigX),y=dot(off,rigY),z=dot(off,rigZ);
 float s=x+z*.735f;
 float f=field(s*24.7f,23*y+z*6.1f);
 float stain=field(73*s+f*.17f,17*y+z*27);
 float iron=sat((stain+f*.74f-13)*.041f);
 float silicate=ramp(.89f,.04f,y+.0039f*stain);
 float lower=sq(sat(1-absf(y-1.706f)*5.7f))+.76f*sq(sat(1-absf(y-1.027f)*7.1f));
 float rub=field(s*153+f*.42f,117*y-z*64);
 float chips=sat((rub-22+stain*.51f)*.079f);
 float edge=sat(1-absf(y-1.743f+.0012f*rub)*55);
 float k=materialGain*machineryDetail;
 float lift=.208f*stain+.187f*f+.143f*rub+14*edge+22*chips;
 V c=pigment(col);
 c=mul(c,1-((.24f*lower+.12f*iron)*machineryDetail));
 c=along(c,v(1,.83f,.52f),k*(lift*(.46f+.0054f*c.y)-iron*8));
 c=along(c,v(1,.66f,.34f),k*(9*iron+24*silicate*(.73f+.014f*f)));
 return tone(c);
}

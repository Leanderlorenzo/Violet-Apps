// Coordinate helpers. Local axes are lateral, up, forward.
static inline Vec va(Vec a,Vec b){return Q(a.x+b.x,a.y+b.y,a.z+b.z);}
static inline Vec vs(Vec a,Vec b){return Q(a.x-b.x,a.y-b.y,a.z-b.z);}
static inline Vec vm(Vec a,float m){return Q(a.x*m,a.y*m,a.z*m);}
static inline float vd(Vec a,Vec b){return a.x*b.x+a.y*b.y+a.z*b.z;}
static inline Vec norm(Vec v){return vm(v,1/root(max(vd(v,v),.00001f)));}
static inline Vec cross(Vec a,Vec b){return Q(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x);}

static inline Vec vmix(Vec a,Vec b,float t){return va(a,vm(vs(b,a),t));}
static inline Vec lift(V a,float y){return Q(a.x,y,a.z);}
static inline V flat(Vec a){return P(a.x,a.z);}
static inline V lerp2(V a,V b,float t){return add(a,mul(sub(b,a),t));}
static inline float ease(float t,float a,float b){return sm((t-a)/(b-a));}

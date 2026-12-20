// Use reciprocal-depth interpolation on the mesh itself. Circumferential
// coordinate U wraps at the seam, V follows the length of the moving animal.
// The third component is smooth irradiance over a joint.
static V skinX,skinY,skinCenter;
static void skinFace(V a,V b,V c,V ta,V tb,V tc,U colour){
 if(a.z<0||b.z<0||c.z<0)return;
 V i=sub(b,a),j=sub(c,a);
 float area=i.x*j.y-i.y*j.x;
 if(absf(area)<.085f){tri(a,b,c,colour);return;}
 V start=mul(ta,a.z),s=sub(mul(tb,b.z),start),t=sub(mul(tc,c.z),start);
 skinX=mul(sub(mul(s,j.y),mul(t,i.y)),1/area);
 skinY=mul(sub(mul(t,i.x),mul(s,j.x)),1/area);
 skinCenter=along(along(start,skinX,-a.x),skinY,-a.y);
 int saved=material;material=HIDE;
 tri(a,b,c,colour);
 material=saved;
}
static void shellPatch(V a,V b,V c,V d,U colour,int i,int n,float r0,float r1,
                       float la,float lb,float lc,float ld){
 // Ink uses broad facets and the actual ring boundaries in the depth buffer.
 quad(a,b,c,d,colour);
}
static inline U chitin(U base,int x,int y,float dist){
 V st=mul(along(along(skinCenter,skinX,x),skinY,y),dist);
 float u=bounded(st.x,-15,1550),t=bounded(st.y,-300,3800);
 float age=field(u*.5f,t*.29f);
 float pleat=field(u+age*.14f,t*.135f+age*.061f);
 float fracture=field(u*2+pleat*.28f,t*.71f+age*.09f);
 float groove=sq(sat(1-absf(pleat+6)*.097f));
 float rim=sat(1-absf(pleat-6)*.14f);
 float vein=ramp(-24,21,age)*sat(1-absf(fracture-13)*.15f);
 float k=st.z+materialGain*((age*.206f+pleat*.27f+fracture*.178f)
                           -31*groove+17*rim-19*vein);
 V c=pigment(base);
 k*=sat(.12f+c.x*.0076f);
 V tint=k>0?v(1,.843f,.57f):v(.98f,.82f,.70f);
 return tone(along(c,tint,k));
}
// Side light from the sky and the thin reflection of the sun on worn edges.
static float lamella(V n,V p){
 V eyeDir=norm(sub(cam,p));
 float facing=sat(dot(n,eyeDir));
 float diffuse=dot(n,v(-.73f,.63f,.319f));
 float glint=sat(dot(n,norm(add(eyeDir,v(-.81f,.42f,.37f)))));
 float edge=sq(1-facing);
 return materialGain*(diffuse*48+sq(sq(sq(glint)))*37+edge*(33+37*diffuse)-9);
}

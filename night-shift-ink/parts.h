static Vec AX,AY,AZ,base;
static float fill,red;
static inline Vec local(float x,float y,float z){return va(base,va(vm(AX,x),va(vm(AY,y),vm(AZ,z))));}
static void part(Vec mid,Vec x,Vec y,Vec z,U c){
 Vec view=Q(SQ*EV,EL,SQ*EV);
 if(vd(x,view)<0)x=vm(x,-1);if(vd(y,view)<0)y=vm(y,-1);if(vd(z,view)<0)z=vm(z,-1);
 Vec p=va(mid,vm(va(va(x,y),z),.5f));
 Screen q=project(p),a=delta(project(vs(p,x)),q),b=delta(project(vs(p,y)),q),d=delta(project(vs(p,z)),q);
 U col=plus(tone(c,fill),red*94,red*26,red*12);
 if(c&LIT)col=c&0xffffff;
 quad(q,a,d,tone(col,1.06f));quad(q,a,b,tone(col,.71f+.15f*norm(z).x));quad(q,d,b,tone(col,.62f+.12f*norm(x).x));
}
static void cube(float x,float y,float z,float w,float h,float d,U color){
 part(local(x,y,z),vm(AX,w),vm(AY,h),vm(AZ,d),color);
}

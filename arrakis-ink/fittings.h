// Replace uninterrupted faces with inspection covers, braces and inset slats.
// Use the hull frame so every weld follows suspension travel.
static void fittings(Frame a,int big,int heavy,float detail,U plate,U hull){
 if(casting||detail<9)return;
 float y=big?2.13f:1.97f,z=big?-1.05f:.207f;
 U trim=heavy?0x998979:0xc39c73,shadow=0x332b23;
 for(int m=-1;m<=1;m+=2){
  // A raised guard across the sloping bridge, shadowed along the lower side.
  block(a,m*.909f,1.865f,-.43f,.032f,.037f,.944f,shadow);
  block(a,m*.91f,1.914f,-.43f,.021f,.017f,.945f,trim);
  loop(i,4)block(a,m*.91f,1.838f,.41f-.566f*i,.037f,.086f,.043f,plate);
  block(a,m*.653f,y+.115f,z,.043f,.054f,.217f,0x342c22);
  if(big){
   // Vented shoulders beside the spice collectors.
   loop(i,4){
    float q=-1.72f+i*.74f;
    block(a,m*1.765f,1.301f,q,.049f,.096f,.319f,shadow);
    loop(j,3)block(a,m*1.816f,1.259f+.055f*j,q,.027f,.010f,.312f,trim);
    block(a,m*1.865f,1.177f,q+.27f,.046f,.127f,.032f,plate);
   }
   for(int i=0;i<3;i++){
    float q=(i-1)*1.98f;
    block(a,m*1.64f,.974f,q,.29f,.038f,.214f,0x4c392a);
    block(a,m*1.64f,1.021f,q,.242f,.016f,.152f,hull);
    block(a,m*1.64f,1.05f,q,.056f,.031f,.064f,shadow);
    for(int j=-1;j<2;j+=2){
     block(a,m*2.046f,.838f,q+.453f*j,.024f,.106f,.057f,plate);
     if(detail>33)block(a,m*2.074f,.866f,q+.453f*j,.019f,.027f,.026f,trim);
    }
   }
   for(int i=0;i<5;i++){
    float q=-1.17f+.441f*i;
    V l=at(a,1.47f*m,1.748f,q),r=at(a,1.67f*m,1.364f,q+.09f);
    line3(l,r,max(.95f,.018f*detail),0x382415);
    l=along(l,a.z,.025f);r=along(r,a.z,.025f);
    line3(l,r,max(.62f,.008f*detail),0xf1cc95);
   }
   for(int i=0;i<4;i++){
    float q=1.23f+.112f*i;
    block(a,m*.61f,q,-2.78f+.52f*(q-1.23f),.49f,.038f,.063f,plate);
   }
   block(a,m*1.083f,.976f,-2.956f,.126f,.092f,.091f,shadow);
   block(a,m*1.083f,.993f,-3.043f,.097f,.034f,.032f,0xf2743e);
   // Sand-stained support girders over the trailing radiator.
   for(int i=0;i<6;i++){
    V l=at(a,(.084f+.181f*i)*m,1.747f,-2.512f);
    V r=at(a,(.084f+.181f*i)*m,1.338f,-2.865f);
    line3(l,r,max(.92f,.018f*detail),0x57422e);
    if(detail>37)line3(along(l,a.x,.021f),along(r,a.x,.021f),detail*.01f,0xf9d9a1);
   }
   // Light catches the lips of the twin exhausts.
   loop(i,3)lathe(a,m*.977f,1.91f+i*.16f,-1.88f,.157f,.025f,.181f,.98f,11,i==2?trim:shadow);
  }
  float where=big?2.177f:1.936f;
  for(int i=0;i<4;i++)block(a,m*(.153f+.283f*i),big?1.553f:1.8f,where,.012f,.128f,.039f,plate);
  block(a,m*.91f,1.3f,big?2.373f:1.98f,.18f,.046f,.14f,trim);
  if(detail>32){
   float along0=big?2.13f:1.894f;
   for(int i=0;i<7;i++){
    float x=(.067f+.147f*i)*m;
    line3(at(a,x,1.678f,along0),at(a,x,1.689f,along0+.112f),unit*1.42f,0x201918);
   }
  }
 }
}

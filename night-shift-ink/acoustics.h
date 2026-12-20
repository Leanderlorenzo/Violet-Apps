// Audio surface tags follow the same pieces used to build the floor.
// Ten samples per metre resolve the water patches and metal thresholds.
enum SurfaceSound { DECK, WATER, BOARDS, TILE, FREIGHT, PUMP, PANEL, CARPET, SILL, MATERIAL_COUNT };
static uint8_t floorTags[220][320];
static void tagFloor(float x,float z,float w,float d,int type){
 int x0=max(0,(int)((x-.5f*w)*10)),x1=min(319,(int)((x+.5f*w)*10));
 int z0=max(0,(int)((z-.5f*d)*10)),z1=min(219,(int)((z+.5f*d)*10));
 for(int j=z0;j<=z1;j++)for(int i=x0;i<=x1;i++)floorTags[j][i]=(uint8_t)type;
}
static int footing(V p){
 return floorTags[(int)clamp(10*p.z,0,219)][(int)clamp(10*p.x,0,319)];
}
static void materialFloor(int floor){
 static const uint8_t baseType[]={DECK,TILE,FREIGHT,PUMP,PANEL};
 memset(floorTags,baseType[floor],sizeof floorTags);
 if(floor==1)tagFloor(4.25f,5.f,8.5f,10.f,BOARDS);
}

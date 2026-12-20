import {V} from './scene.js'

// Draw the uniforms directly on the torso and head surfaces. The cut of
// each garment follows the wearer's build, including the larger waist.
// Matching lines of suiting, shirts and ties by floor. The first
// number is the fabric, the second chooses a collar and silk pairing.
const fabrics=[
 0x313332,0x202b32,0x3a4447,0x0d223b,0x50534e,0x48433e,
 0x252529,0x454e45,0x232733,0x725737,0x384151,0x766d5f,0x556b63,0x814838,0x757574
]
const silk=[0x432129,0x213c46,0x4a4543,0x63353b,0x212635,0x526371,0x3c3030]
const shirting=[0xc5c6c0,0x96a5a8,0xadaaa1,0xc2c4c1,0x9fa7a7,0xadb5b8,0xd8d6c6]
const crews=[
 ['0 0 double','3 3 stripe double clip','12 6 bun hood audio','2 1 roll pen dev specs'],
 ['1 6 double','5 2 specs','9 0','6 5 stripe'],
 ['7 0','14 5 hood specs','2 4 stripe','8 2'],
 ['0 4 specs','2 2 stripe','4 1'],
 ['2 0 double specs','5 1','1 2 specs stripe','7 3 roll','9 0'],
 ['13 6 knit specs','14 3 hood audio','0 5 double','10 0 knit specs','3 3 stripe double'],
 ['5 1 specs','1 4 stripe','11 3 roll pen dev','0 0 specs','4 2'],
 ['9 2 specs','8 1','1 5 stripe','0 4 double'],
 ['0 0 double','7 2','1 1 comms','10 6 stripe comms','5 2 specs'],
 ['1 2 comms','0 0 comms','7 3 specs','3 1 double stripe','6 5 roll'],
 ['2 6 roll dev specs','5 4 double','9 2','8 3 stripe','0 1 specs'],
 ['2 1 double','5 3','0 4 stripe'],
 ['7 2 pearls','6 1 stripe','2 0 specs','5 6','1 4 double'],
 ['1 2 specs','0 5 double','4 1','8 3 stripe','7 6 pearls'],
 ['0 0 double','3 3 stripe double clip','1 4 stripe double','5 2 specs','4 5 double']
]
const trim=0x202333,linen=0xc9c4b0
export function uniform(zone,slot){
 const [bolt,lining,...opts]=crews[zone][slot].split(' ')
 const has=n=>opts.includes(n)
 const casual=has('dev')||has('hood')||has('knit')
 const cut=has('hood')||has('knit')?'jersey':has('roll')?'shirt':'blazer'
 const shirt=cut==='shirt'?shirting[lining]:fabrics[bolt],accent=silk[lining]
 return {cut,has,casual,shirt,accent,linen:shirting[lining]}
}
export function dress(b,h,outfit,fem,{at,panel}){
 const {has,shirt}=outfit
 const start=h.p.length
 const face=y=>at(.113,y,.011)
 if(outfit.casual){
  const hood=has('hood'),knit=has('knit')
  const seam=0x272c30,tee=0xbbb7aa
  if(hood||knit){
   // Ribbed waistband and a soft neckline, independent of the head.
   const width=at(0,.02)>.18?.248:.21
   b.lathe(shirt,[[-.057,width,.158,.011],[-.009,width+.012,.166,.008],[.039,width,.151,.009]],12)
   b.lathe(tee,[[.538,.114,.098,.022],[.572,.096,.091,.02],[.592,.082,.086,.019]],12)
   b.lathe(shirt,[[.52,.143,.103,.019],[.55,.128,.109,.022],[.574,.097,.097,.019]],12)
  }
  if(hood){
   // Collapsed hood behind the neck with turned-over lips, zipper,
   // drawstrings and two hand pockets.
   b.lathe(shirt,[[.245,.041,.031,-.144],[.365,.152,.072,-.127],[.51,.191,.118,-.097],[.585,.169,.125,-.052],[.618,.114,.111,-.024]],12)
   b.lathe(seam,[[.607,.104,.093,-.026],[.618,.115,.109,-.021],[.619,.098,.09,-.02]],12)
   panel(tee,[[.365,-.004,.004,.02],[.493,-.073,.073,.023],[.556,-.081,.081,.032]])
   for(const i of [-1,1]){
    b.cord(shirt,[[.11*i,.585,-.109,.065],[.137*i,.559,.052,.064],[.088*i,.54,at(.088,.54,.023),.048],[.026*i,.409,at(.026,.409,.017),.016]],.87,7)
    const seamLine=(col,d,pts)=>b.cord(col,pts.map(([x,y])=>[x*i,y,at(x*i,y,.032),d]))
    seamLine(seam,.006,[[.069,.534],[.043,.452],[.004,.365],[.005,.282],[.005,.178],[.005,.05],[.005,.011]])
    seamLine(tee,.004,[[.101,.532],[.097,.487],[.103,.407],[.091,.334+.04*i]])
    seamLine(seam,.005,[[.088,.217],[.15,.088]])
   }
   b.box(0xaaa58f,0,.353,at(0,.353,.042),.013,.044,.008)
  }else{
   // Woven badge strap with an inset photo and a clip.
   for(const i of [-1,1])b.cord(0x152434,[[.081*i,.58,.11,.01],[.087*i,.511,at(.087,.511,.038),.012],[.053*i,.383,at(.053,.383,.028),.011],[0,.249,at(0,.249,.033),.01]])
   const z=at(0,.195,.038)
   b.box(0x292d31,0,.194,z,.127,.092,.014)
   b.box(0xd0cec0,0,.194,z+.008,.115,.079,.006)
   b.box(0x476979,-.033,.195,z+.012,.036,.046,.004)
   b.box(0x5e5652,.019,.2,z+.012,.052,.009,.004)
   b.box(0x98978c,0,.243,z+.008,.024,.025,.015)
  }
 }
 if(has('pen')){
  let z=face(.331)-.018
  b.box(0x737875,.111,.306,z,.106,.112,.023,.302)
  b.box(shirt,.111,.313,z+.009,.1,.098,.023,.302)
  for(let i=0;i<2;i++)b.box(i?0xad2330:0x1a3254,.098+.027*i,.376,z+.022,.016,.089,.015,.3)
 }
 if(has('pearls')&&fem){
  const points=[]
  for(let i=-6;i<=6;i++){
   const x=i*.018,y=.398+.0043*i*i,z=at(x,y,.042)
   b.oval(linen,x,y,z,.024,.026,.023)
   points.push([x,y,z,.003])
  }
  b.cord(0xb59f7d,points)
 }
 if(has('audio')){
  for(let i=0;i<10;i++){
   const headband=a=>V(.143*Math.cos(a),.018+.191*Math.sin(a),-.033)
   h.bar(0x191a1d,headband(i*Math.PI/10),headband((i+1)*Math.PI/10),.021,.042)
  }
  for(const i of [-1,1]){
   h.oval(0x181a1f,i*.134,-.009,-.016,.076,.143,.126)
   h.oval(0x56595a,i*.164,-.009,-.016,.031,.093,.091)
   h.oval(0x272a2d,i*.174,-.011,-.016,.022,.075,.073)
  }
 }
 if(has('comms')){
  const r=.141
  for(let i=0;i<12;i++){
   const at=t=>V(r*Math.cos(t),.012+(.181)*Math.sin(t),-.017)
   h.bar(trim,at(i*Math.PI/12),at((i+1)*Math.PI/12),.02,.029)
  }
  for(const i of [-1,1]){
   h.oval(0x171d25,i*(r-.022),-.01,0,.073,.117,.1)
   h.oval(0x426181,i*(r+.012),-.01,0,.061,.077,.074)
   h.bar(trim,V(i*r,-.018,.03),V(i*.061,-.083,.157),.015).oval(trim,i*.062,-.082,.155,.047,.034,.025)
  }
 }
 for(let j=start;j<h.p.length;j+=3){
  h.p[j]*=.698;h.p[j+1]*=.749;h.p[j+2]=h.p[j+2]*.753-.007
 }
}

import {T,TAU} from './scene.js'

const black=0x13161b,gold=0xa58d62
const shade=(color,f)=>new T.Color(color).multiplyScalar(f)

// All layers use the same chest stations as the shell. The left roll
// extends past the centre button on the double-breasted cut.
export function tailor(b,{at,panel},cloth,linen,skin,{double,fem,hero,full}){
 const seam=shade(cloth,.31),flap=shade(cloth,hero?1.12:1.43),roll=shade(cloth,hero?1.24:1.83)
 const edge=double?.071:.003,button=double?.139:.174
 const low=fem?.227:.206
 const points=(color,xy,r=.003)=>b.cord(color,xy.map(([x,y,z])=>[x,y,at(x,y,z),r]),.64,4)
 // Shirt inset ends underneath the overlapping lapels.
 panel(shade(linen,.594),[[low,-.005,.006],[.334,-.057,.057],[.448,-.081,.081],[.54,-.102,.102,.024],[.574,-.08,.08,.034],[.599,-.054,.054,.017]])
 b.lathe(shade(linen,.79),[[.528,.106,.094,.019],[.573,.088,.094,.011],[.606,.074,.081,.011]],10)
 if(fem){
  panel(skin,[[.458,-.001,.001,.032],[.55,-.052,.052,.042],[.579,-.047,.047,.049],[.604,-.04,.04,.012]])
  panel(shade(linen,.44),[[.26,-.002,.003,.024],[.456,-.002,.003,.034]])
  for(const y of [.304,.378,.439])b.oval(0x6e6b60,0,y,at(0,y,.035),.011,.011,.006)
 }
 for(const side of [-1,1]){
  const back=side===1&&double
  const x=back?.002:-edge
  const lift=back?.017:.029
  const a=fem?.177:.204
  const edgeY=hero?.53:.522
  panel(seam,[[button,x,x+.003,lift],[.287,.002,.078,lift],[.382,.046,.14,lift],[.482,.074,a+.004,lift]],side)
  panel(flap,[[button,x,x+.005,lift+.004],[.288,.006,.074,lift+.006],[.381,.049,.136,lift+.004],[.472,.083,a,lift+.008],[edgeY,.096, double?a+.008:a-.023,lift+.008]],side)
  // Notch, folded gorge and the raised outside seam.
  panel(roll,[[.465,.096,.106,.044],[.511,.081,.159,.039],[.56,.067,.116,.026],[.586,.067,.083,.017]],side)
  points(seam,[[.111*side,.473,.054],[.164*side,.512,.048]],.0029)
  points(shade(cloth,hero?1.36:1.88),[[x*side,button,lift+.012],[.006*side,.288,lift+.018],[.049*side,.381,lift+.018],[.083*side,.472,lift+.016],[.078*side,.546,.044]],.0034)
  // Spread shirt collar. Keep the tie knot between the two leaves.
  panel(shade(linen,.417),[[.454,.052,.056,.041],[.537,.009,.096,.042],[.589,.032,.082,.035]],side)
  panel(shade(linen,.94),[[.467,.057,.059,.057],[.522,fem?.039:.021,.094,.054],[.557,.026,.09,.052],[.599,.029,.069,.042]],side)
  panel(seam,[[.013,.088,.186],[.031,.081,.19],[.047,.088,.186]],side)
  panel(flap,[[.019,.089,.186,.019],[.044,.083,.19,.018],[.051,.091,.181,.017]],side)
  if(double||side===1)for(let i=0;i<(double?3:2);i++){
   const y=button-.092*i,X=side*(edge+.017+(double?.012-i*.006:0))
   const z=at(X,y,.037)
   b.oval(seam,X,y,z,.024,.023,.011)
   b.oval(hero?0x624221:0x191b1c,X,y,z+.005,.017,.017,.008)
  }
 }
 points(seam,[[edge+.009,button,.025],[edge+.007,.068,.021],[edge+.009,-.086,.015]],.0038)
 if(!fem){
  const x=full?.106:.113
  panel(seam,[[.338,x,x+.084,.035],[.354,x,x+.09,.031]])
  panel(hero?0x802a37:shade(linen,1.11),[[.355,x+.007,x+.084,.037],[.373,x+.031,x+.071,.04],[.391,x+.054,x+.057,.044]])
  panel(flap,[[.343,x,x+.088,.044],[.356,x,x+.089,.045]])
 }
}
// Black acetate, a narrow gold brow bar and the temples behind the lenses.
export function styleHead(frames,clear=false){
 const start=frames.p.length
 // Compound curvature, a rolled acetate edge, recessed lenses and thin
 // metal temples are modelled together so they also move on a knockout.
 for(const i of [-1,1]){
  const rim=[]
  const at=(j,r)=>{
   const a=TAU*j/12,s=Math.sin(a),c=Math.cos(a)
   const x=.054+r*.046*Math.sign(c)*Math.abs(c)**.568
   const y=-.009+r*.021*Math.sign(s)*Math.abs(s)**.622+(x-.05)*.106
   return [i*x,y,.132-.031*(x/.1)**2+.051*y+.004*(1-r)]
  }
  const g=new T.BufferGeometry(),verts=[],index=[]
  for(let r=0;r<3;r++)for(let j=0;j<12;j++){
   const pt=at(j,r*.5),a=j+12*r,b=(j+1)%12+12*r
   verts.push(...pt)
   if(r)index.push(...(i>0?[a-12,a,b,b,b-12,a-12]:[a-12,b,a,b,a-12,b-12]))
   if(r===2)rim.push([...pt,.0045])
  }
  g.setAttribute('position',new T.Float32BufferAttribute(verts,3));g.setIndex(index);g.computeVertexNormals()
  if(!clear)frames.add(g,0x121419,0,0,0)
  frames.cord(0x19171b,[...rim,rim[0]].map(([x,y,z,r])=>[x,y,z,clear?.002:r]))
  if(!clear)frames.cord(gold,rim.slice(1,6).map(([x,y,z])=>[x,y+.003,z+.003,.0023]))
  frames.cord(black,[[i*.096,.006,.104,.008],[i*.109,.005,.086,.008],[i*.115,.006,.021,.006],[i*.112,-.01,-.019,.003]])
  frames.cord(gold,[[i*.103,.006,.099,.0035],[i*.115,.006,.066,.0035]])
 }
 frames.cord(gold,[[-.014,.008,.136,.004],[0,.011,.14,.004],[.014,.008,.136,.004]])
 for(let k=start;k<frames.p.length;k+=3){
  frames.p[k]*=.704;frames.p[k+1]=frames.p[k+1]*.694+.004
  frames.p[k+2]=frames.p[k+2]*.816-.011
 }
}

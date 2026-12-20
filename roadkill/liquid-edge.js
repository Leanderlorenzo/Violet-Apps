// Work in the display's own coordinate space. Each half has three cubic
// segments, from the tangent at the glass to the nose. The two halves
// share a vertical tangent at the nose, even during an off-centre pour.
const mix=(a,b,t)=>a+(b-a)*t
const smooth=(start,end,t)=>{
 const u=Math.min(1,Math.max(0,(t-start)/(end-start)))
 return u*u*(3-2*u)
}
export function edgeOutline({reach,mid},t=0){
 const open=smooth(0,.96,t),bend=smooth(0,.69,t)
 const w=mix(reach+1,524,open)
 const center=mix(mid,400,smooth(.15,.99,t))
 // Stretch down the bezel before the front rolls over the opposite edge.
 // Extra travel above and below the screen lets the last corner drain out.
 function half(sign){
  const up=sign<0
  const spread=up?smooth(.05,.97,t):smooth(0,.99,t)
  const h=mix(33,(up?center:800-center)+320,spread)
  const knee=mix(13,.23*w,bend)
  const cheek=mix(reach-21,.73*w,bend)
  const y=mix(22,.88*h,bend),z=mix(22,.62*h,bend)
  const dx=mix(8,.14*w,bend),dy=.052*h*bend
  const ex=mix(12.15,.16*w,bend),ey=.14*h*bend
  const p=(x,a)=>(361-x).toFixed(2)+' '+(center+sign*a).toFixed(2)
  return [p(0,h),p(0,mix(26.62,.93*h,bend)),p(knee-dx,y+dy),p(knee,y),
   p(knee+dx,y-dy),p(cheek-ex,z+ey),p(cheek,z),
   p(cheek+ex,z-ey),p(w,mix(9.85,.36*h,bend)),p(w,0)]
 }
 const a=half(-1),b=half(1).reverse()
 return 'M'+a[0]+' C'+a.slice(1).concat(b.slice(1)).join(' ')+' Z'
}

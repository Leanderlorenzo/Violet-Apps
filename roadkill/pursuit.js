// Distances here use the same lane origin and clock as player collisions.
// A deputy commits to a single footfall. The next check happens on landing.
const clamp=(v,a,b)=>Math.max(a,Math.min(b,v))
const gap=(r,x,time)=>{
 const n=x-r.offset-r.speed*time+r.delay
 return n-Math.round(n/r.gap)*r.gap
}
export function support(r,x,time){
 return Math.abs(gap(r,x,time))<=r.length/2-.12
}
function clear(r,x,time,from,to){
 // Sweep the axle interval. A fast engine can pass across a whole square
 // between takeoff and landing even if both endpoints look clear.
 const middle=(from+to)/2
 return Math.abs(gap(r,x,time+middle))>r.length/2+.17+Math.abs(r.speed)*(to-from)/2
}
function next(c,rows,x,y,now,best,patrol){
 const here=rows.get(c.y)
 if(!here)return
 const dx=x-c.x,dy=y-c.y,dir=Math.sign(dy)
 const afloat=here.type==='river'
 const hurry=clamp((Math.abs(dy)-3.6)/6+best*.012,0,1)
 const stride=(1.29-.9*hurry)*(1+c.partner%3*.055)
 const flank=[-.75,.79,.13,-1.33,1.26][c.partner%5]
 const aim=clamp(x+flank*clamp((Math.abs(dy)-1)/3,0,1),-3,3)
 const risk=here.type==='road'||here.type==='train'
 const plan=(X,Y,d,jump)=>{
  c.move={x:c.x,y:c.y,X,Y,d,start:now,jump}
  c.wait=0
 }
 if(!dir&&Math.abs(dx)<.38)return
 const dest=rows.get(c.y+dir)
 if(!dest)return
 const water=dest.type==='river',jump=afloat||water
 const duration=jump?.405-.094*hurry:risk||dest.type!=='grass'?.48-.14*hurry:stride
 let target=null,low=Infinity
 // First find a reachable place on the next row. Include the predicted
 // motion of the deck and leave enough time to step out of traffic.
 if(dir||!afloat){
  const center=Math.round(c.x)
  for(let i=center-1;i<=center+1;i++){
   let X=i
   if(water){
    const off=gap(dest,X,now+duration)
    X+=clamp(off,-.81,.81)-off
   }
   if(Math.abs(X)>3.1||Math.abs(X-c.x)>(jump?1.55:1.39))continue
   if(dest.type==='grass'&&dest.trees.includes(i))continue
   if(water&&!support(dest,X,now+duration))continue
   if(dest.type==='road'||dest.type==='train'){
    if(!clear(dest,X,now,duration*.43,duration+.31))continue
   }
   const score=Math.abs(X-aim)+.15*Math.abs(X-c.x)+
    (Math.abs(dy)>1&&patrol.some(p=>p!==c&&(p.move?.Y??p.y)===dest.id&&Math.abs((p.move?.X??p.x)-X)<.77)?.95:0)
   if(score<low){low=score;target=X}
  }
 }
 if(target!==null){
  plan(target,dest.id,duration,jump)
  return
 }
 if(afloat){
  // Walk back along the moving log before it leaves the bank.
  const off=gap(here,c.x,now)
  const X=clamp(aim,c.x-.93,c.x+.93)
  const deck=c.x-off+here.speed*.34
  const landing=clamp(X,deck-.96,deck+.96)
  if(Math.abs(landing-c.x)>.48&&Math.abs(landing)<3.55)plan(landing,c.y,.34,true)
 }else if(dir&&here.type==='grass'&&Math.abs(dx)>.95){
  const X=c.x+Math.sign(dx)
  if(!here.trees.includes(X)&&Math.abs(X)<=3)plan(X,c.y,.50,false)
 }
 if(!c.move)c.wait=now+.09
}
export function follow(c,world){
 const {time,dt,x,y,rows,best,patrol,stamp,land}=world
 c.spawn=c.joined==null?10:time-c.joined
 c.face=clamp((x-c.x)*.76,-1,1)
 if(c.spawn<.48)return
 const base=rows.get(c.y)
 // Only discard units that have actually left the play area.
 if(!c.move&&(!base||Math.abs(c.x)>4.75)){c.gone=true;return}
 if(!c.move&&base.type==='river')c.x+=base.speed*dt
 if(!c.move&&time>=(c.wait||0))next(c,rows,x,y,time,best,patrol)
 const m=c.move
 if(m){
  const u=clamp((time-m.start)/m.d,0,1)
  c.x=m.x+(m.X-m.x)*u
  c.y=m.y+(m.Y-m.y)*u
  c.arc=m.jump?Math.sin(u*Math.PI):0
  if(!m.jump){
   c.stride=(c.stride||0)+dt*clamp(2.4/m.d,2.7,4.35)
   const foot=Math.floor(c.stride)
   if(foot!==c.foot){c.foot=foot;stamp(c.x,c.y-.1,foot%2?1:-1)}
  }
  if(u>=1){
   c.x=m.X;c.y=m.Y;c.move=null;c.arc=0
   const to=rows.get(c.y)
   if(!to){c.gone=true;return}
   if(to.type==='grass')c.wait=time+clamp(.23-best*.013,0,.23)
   if(to.type==='river'){
    if(!support(to,c.x,time)){c.gone=true;return}
    land(to,c.x);c.wait=time+.175
   }
   if(m.jump){c.bent=time;stamp(c.x,c.y,1)}
  }
 }
 // An officer who gets cut off cannot walk through a vehicle or arrest
 // the player across the gap. The passing body occludes the exit.
 if(c.spawn>1.06&&!c.arc){
  const r=rows.get(Math.round(c.y))
  if(r&&(r.type==='road'||r.type==='train')&&Math.abs(c.y-r.id)<.36&&
     Math.abs(gap(r,c.x,time))<r.length/2-.1){c.gone=true;return}
 }
 c.squash=c.bent==null?0:Math.max(0,1-(time-c.bent)*6)
 return !c.arc&&c.spawn>1.05&&Math.hypot(x-c.x,y-c.y)<.46
}

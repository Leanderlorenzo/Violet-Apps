// Field coordinates are boot contacts. All of the fixed shapes, including the
// gravestones used for cover, are shared by rendering, steering and collision.
const GRAVES:[(V,f32,u8);5]=[
    (V(-327.,-248.),11.,1),(V(-244.,-205.),10.,0),(V(-341.,-149.),12.,3),
    (V(375.,432.),9.,2),(V(493.,466.),13.,1)
];
fn repel(p:&mut V,c:V,d:f32){
    let rel=*p-c;
    if rel.0.abs()>=d||rel.1.abs()>=d{return}
    let r=rel.len();
    if r<d{*p=c+if r<0.0001{V(d,0.)}else{rel*(d/r)}}
}
fn separate(p:&mut V,velocity:&mut V,center:V,limit:f32)->bool{
    if (*p-center).len()>=limit{return false}
    repel(p,center,limit);
    let n=(*p-center).unit();
    let into=(velocity.0*n.0+velocity.1*n.1).min(0.);
    *velocity=*velocity-n*into;
    true
}
fn avoid(p:&mut V,r:f32){
    repel(p,near_post(*p),5.5+r);
    for &(at,rad,_) in &GRAVES{repel(p,at,rad+r)}
}
fn obstruction(a:V,b:V,pad:f32)->f32{
    let (i,j)=grid((a+b)*0.5);
    let mut t=2f32;
    // Long sightlines can graze a second pole row at the edge of a cell.
    for v in -1..=1{t=t.min(ray(a,b,mast_pos(i,j+v),5.5+pad));}
    for &(at,r,_) in &GRAVES{
        if (a.0-at.0).abs()<(a.0-b.0).abs()+r+pad && (a.1-at.1).abs()<(a.1-b.1).abs()+r+pad {
            t=t.min(ray(a,b,at,r+pad));
        }
    }
    t
}
fn clear_path(a:V,b:V)->bool{obstruction(a,b,0.)>1.}
fn skirt(p:V,goal:V,r:f32)->V{
    let v=goal-p;
    let front=v.unit();
    let mut out=front;
    let mut first=95f32;
    let mut bend=|at:V,size:f32|{
        let u=at-p;
        let along=front.0*u.0+front.1*u.1;
        let across=front.0*u.1-front.1*u.0;
        let w=r+size+2.;
        if along<0.||along>first||along>v.len()||across.abs()>=w{return}
        first=along;
        let sign=if across>0.{-1.}else{1.};
        let toward=(w-across.abs()+3.).min(44.);
        out=(front*(along-w*0.86).max(2.)+front.normal()*(sign*toward)).unit();
    };
    bend(near_post(p),5.5);
    for &(at,size,_) in &GRAVES{bend(at,size)}
    out
}
thread_local! {
    static MARKERS:Vec<f32>=GRAVES.iter().flat_map(|(p,r,k)|[p.0,p.1,*r,*k as f32]).collect();
}
#[no_mangle]
pub fn markers()->*const f32{MARKERS.with(|m|m.as_ptr())}
#[no_mangle]
pub fn count_markers()->usize{GRAVES.len()}

// A post beside a headstone can make a V-shaped pocket. Local steering alone
// can never back out of it. Search for a route with room for the whole torso,
// then return a visible waypoint so the feet still follow smooth curves.
fn route(start:V,goal:V,r:f32)->Option<V>{
    use std::collections::BinaryHeap;
    use std::cmp::Reverse;
    const SIDE:usize=41;
    const N:usize=SIDE*SIDE;
    const ROOT:usize=N/2;
    let at=|n:usize|start+V((n%SIDE) as f32-20.,(n/SIDE) as f32-20.)*14.;
    let mut circles=Vec::with_capacity(12);
    let (i,j)=grid(start);
    for u in i-1..=i+1{for v in j-1..=j+1{
        let p=mast_pos(u,v);
        if (p-start).len()<450.{circles.push((p,5.5+r-0.02))}
    }}
    for &(p,s,_) in &GRAVES{
        if (p-start).len()<450.{circles.push((p,s+r-0.02))}
    }
    let free=|a:V,b:V|circles.iter().all(|&(p,s)|ray(a,b,p,s)>1.);
    let mut prev=[N;N];
    let mut cost=[u16::MAX;N];
    let mut open=BinaryHeap::new();
    let mut best=ROOT;
    cost[ROOT]=0;
    open.push(Reverse((0u32,0u16,ROOT)));
    while let Some(Reverse((_,dist,id)))=open.pop(){
        if dist>cost[id]{continue}
        let p=at(id);
        let rem=(p-goal).len();
        if rem<(at(best)-goal).len(){best=id}
        if rem<r+13. && clear_path(p,goal){best=id;break}
        for y in (id/SIDE).saturating_sub(1)..=(id/SIDE+1).min(SIDE-1){
            for x in (id%SIDE).saturating_sub(1)..=(id%SIDE+1).min(SIDE-1){
                let k=y*SIDE+x;
                let d=dist+if x==id%SIDE||y==id/SIDE{14}else{20};
                if cost[k]<=d{continue}
                let q=at(k);
                if !free(p,q){continue}
                cost[k]=d;prev[k]=id;
                open.push(Reverse((d as u32+(goal-q).len() as u32,d,k)));
            }
        }
    }
    while best!=ROOT {
        let q=at(best);
        if (q-start).len()<100. && free(start,q){return Some(q)}
        best=prev[best];
    }
    None
}

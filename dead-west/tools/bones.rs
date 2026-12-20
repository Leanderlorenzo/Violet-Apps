// Draw into world-aligned sheets once, using the actual last pose of the fall.
// Store the pose independently of the living slots, which are recycled constantly.
struct BonePile { at:V, born:f32, actor:tread::Figure, push:P, crit:bool, charred:bool }
const SOOT:u32=0xff242328;
const CHALK:u32=0xffe3e0d4;

fn splint(q:&mut Pen,a:V,b:V,w:f32){
    draw_bone(q,a,b,w,false)
}
fn draw_bone(q:&mut Pen,a:V,b:V,w:f32,monster:bool){
    let d=b-a;
    if d.len()<1. {return}
    let v=d.unit();
    let l=a+v*w.min(d.len()*0.19);
    let r=b-v*w.min(d.len()*0.19);
    let m=l+(r-l)*0.4+v.normal()*(w*0.19);
    if monster{
        // Two unequal tapers, broad knuckles and a broken graphite ridge.
        let side=v.normal()*w;
        let fan=[a-side*0.83,l+side*0.66,m+side*0.46,r+side*0.68,b-side*0.56,m-side*0.43];
        q.poly(&fan.map(|p|(p.0,p.1)),INK,w*0.31,INK);
        for e in [l,r]{
            q.dot(e.0,e.1,w*0.86,INK);
            let d=e-side*0.54;
            q.dot(d.0,d.1,w*0.58,INK);
        }
        let z=m+(r-m)*0.65;
        q.l(m.0,m.1,z.0,z.1,w*0.22,0xff525054);
        return
    }
    for (k,col) in [(1.94,SOOT),(0.88,CHALK)]{
        q.l(l.0,l.1,m.0,m.1,w*k,col);
        q.l(m.0,m.1,r.0,r.1,w*k*0.88,col);
        for e in [l,r]{
            q.dot(e.0,e.1,w*(0.41+k*0.45),col);
        }
    }
}
fn ribcage(q:&mut Pen,back:V,front:V,skull:Option<V>,s:f32){
    let axis=(front-back).unit();
    let wing=axis.normal();
    splint(q,back,front,s*2.32);
    let count=4;
    for j in 0..count{
        let t=j as f32/(count-1) as f32;
        let root=back+(front-back)*(0.21+t*0.77);
        let span=(0.61+0.46*(t*2.8).sin())*s*7.8;
        for d in [-1.,1.]{
            let bend=root+wing*(d*span*0.76)+axis*(1.55*s);
            let tip=root+wing*(d*span)-axis*(span*0.42);
            for (k,col) in [(3.4,SOOT),(1.66,CHALK)]{
                q.l(root.0,root.1,bend.0,bend.1,s*k,col);
                q.l(bend.0,bend.1,tip.0,tip.1,s*k*0.79,col);
            }
        }
    }
    if let Some(head)=skull{
        splint(q,front,head,s*2.);
        let mut p=q.pose(head.0,head.1,s,s,axis.angle()+1.34);
        p.poly(&[(-7.,0.),(-7.5,-4.),(-4.,-7.),(2.,-7.4),(6.,-5.),(7.5,-1.),(6.,3.),(4.,4.),(3.,7.),(-3.,6.8),(-4.,4.),(-6.,3.7)],CHALK,1.95,SOOT);
        for d in [-1.,1.]{
            p.oval(d*3.35,0.,1.98,2.32,SOOT,0.,SOOT);
            p.l(d*1.4,5.4,d*1.45,7.3,1.,SOOT);
        }
        p.dot(0.,2.8,1.18,SOOT);
        p.l(0.6,-6.7,-1.4,-4.3,0.9,SOOT);
    }
}
// Like the whale fall on the original trail. Follow the collapsed pose,
// with an uneven arch to the two sides and several snapped rib ends.
fn carapace(q:&mut Pen,back:V,front:V,head:V,s:f32){
    let mut axis=front-back;
    if axis.len()<2.{axis=head-back;}
    if axis.len()<1.{axis=V(1.,0.);}
    let length=(axis.len()/s).max(18.);
    let mut p=q.pose(front.0,front.1,s,s,axis.angle());
    let n=(length*0.26).round().clamp(6.,10.) as i32;
    let span=length+7.;
    let dx=span/n as f32;
    for j in 0..n {
        let u=j as f32/n as f32;
        let x=(u-1.)*span;
        let lift=(u*3.14).sin();
        let y=1.6*lift;
        draw_bone(&mut p,V(x,y),V(x+dx,y+0.38),2.1,true);
        p.l(x,y-2.2,x+0.86,y+2.1,1.55,INK);
        for d in [-1.,1.]{
            let reach=d*(6.1+8.1*lift)*(1.+d*0.14);
            let sweep=2.7+(j as f32*4.2+d).sin()*1.09;
            let crest=(x-1.15,y+reach);
            p.quad((x,y),(x+2.3,y+reach*0.81),crest,1.78,INK);
            if (j==2&&d>0.)||(j==n-2&&d<0.){continue}
            let tip=(x-sweep,y+reach*0.71);
            p.quad(crest,(x-sweep,y+reach*1.09),tip,1.16,INK);
            p.l(tip.0,tip.1,x-sweep+0.51,y+reach*0.45,0.73,INK);
        }
    }
    p.l(-span,0.,-span-7.,-1.7,2.2,INK);
    p.l(-span-6.,-1.7,-span-11.,0.8,1.1,INK);
    draw_bone(q,front,head,2.95*s,true);
    let a=if (head-front).len()>2.{(head-front).angle()}else{axis.angle()};
    let mut jaw=q.pose(head.0,head.1,s,s,a);
    jaw.poly(&[(-7.,-3.),(-4.,-6.),(2.,-5.),(7.,-2.),(5.,1.),(6.,3.),(-1.,5.),(-6.,4.)],INK,1.7,INK);
    for d in [-1.,1.]{
        jaw.quad((-1.,d*4.),(7.,d*10.),(13.,d*2.),1.7,INK);
        jaw.l(12.,d*3.,12.6,d*0.33,0.73,INK);
        jaw.l(-2.,d*3.,2.,d*1.9,1.22,0xff575658);
    }
    jaw.l(3.,-1.,8.,0.,0.85,0xff656467);
}

fn hunter_bones(p:&mut Pen,body:&rig::Body,scale:f32){
    let mut q=p.at(0.,0.,scale);
    let s=if body.k>=7{1.23}else{1.};
    for l in &body.limbs[..stride::contacts(body.k)]{
        let [a,b,c,d]=[l.base,l.elbow,l.wrist,l.tip].map(|pt|pt.project(ZERO));
        for (u,v) in [(a,b),(b,c),(c,d)]{
            let drop=V(-1.1,1.75)*s;
            let lo=u+drop;
            let hi=v+drop;
            q.l(lo.0,lo.1,hi.0,hi.1,2.4*s,0x35151515);
        }
        draw_bone(&mut q,a,b,s*2.65,true);
        draw_bone(&mut q,b,c,s*1.85,true);
        draw_bone(&mut q,c,d,s*1.33,true);
    }
    carapace(&mut q,body.hip.project(ZERO),body.chest.project(ZERO),body.head.project(ZERO),s);
}
fn runner_bones(p:&mut Pen,b:&tread::Figure){
    let mut q=p.pose(0.,0.,boots::SIZE*b.side,boots::SIZE,0.);
    let hip=b.hip.project(ZERO);
    let front=b.chest.project(ZERO);
    for i in 0..2 {
        if b.wound&4==0{
            let knee=b.knee[i].project(ZERO);
            splint(&mut q,hip,knee,2.14);
            splint(&mut q,knee,b.ankle[i].project(ZERO),1.97);
        }
        if b.wound&(1<<i)==0{
            let joint=b.elbows[i].project(ZERO);
            splint(&mut q,front,joint,1.9);
            splint(&mut q,joint,b.wrists[i].project(ZERO),1.74);
        }
    }
    ribcage(&mut q,hip,front,(b.wound&8==0).then(||b.head.project(ZERO)),1.);
}
#[no_mangle]
pub fn bones(i:usize)->*const u32{
    RUN.with(|g|with(|r|{
        let ride=g.borrow();
        let b=&ride.piles[i];
        r.people.capture(ZERO,|p|runner_bones(p,&b.actor.fall(2.6,b.push)))
    }))
}
#[no_mangle]
pub fn settled(i:usize)->*const u32{
    RUN.with(|g|with(|r|{
        let ride=g.borrow();
        let b=&ride.piles[i];
        r.people.capture(ZERO,|p|{
            b.actor.fall(2.6,b.push).shadow(p,ZERO,r.f.ground,0.);
            b.actor.paint(p,ZERO,Some((2.6,b.push,b.crit)),0.);
            if b.charred{coal_body(p,ZERO,&b.actor.fall(2.6,b.push),2.6);}
        })
    }))
}
#[no_mangle]
pub fn fossil(i:usize)->*const u32{
    let rem=RUN.with(|g|g.borrow().husks[i]);
    with(|r|r.beast.get_or_insert_with(hunter_sheet).capture(ZERO,|p|hunter_bones(p,&rem.sample(rem.age),rem.scale)))
}

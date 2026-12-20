// Detached parts start at the live projected joint. Their landing point stays
// in the field, independent of the victim's next step and the camera.
struct Remnant{
    part:u8,role:u8,age:f32,flight:f32,start:V,end:V,angle:f32,spin:f32,bend:f32
}
fn sever(id:usize,at:V,dir:V,part:u8,parts:&mut Vec<Remnant>){
    with(|r|{
        let e=&mut r.f.foes[id];
        let a=tread::Figure::live(e,r.f.time);
        let joint=|p:P|{
            let v=p.project(ZERO);
            at+V(v.0*a.side,v.1)*(boots::SIZE/UNIT)
        };
        let mut split=|root:P,mid:P,tip:P,side:f32|{
            let start=joint(root);
            let angle=(joint(mid)-start).angle();
            let bend=stride::turn(angle,(joint(tip)-joint(mid)).angle());
            let top=part==8;
            let k=ink::rnd(e.id+41+if side>0.{3}else{0});
            let mut end=at+dir*(if top{52.}else{26.}+k*19.)+dir.normal()*(side*(13.+11.*k));
            avoid(&mut end,3.);
            parts.push(Remnant{part,role:a.role,age:0.,flight:if top{0.54}else{0.325+k*0.11},
                start,end,angle:if top{a.tilt}else{angle},spin:side*(3.5+3.8*k),bend});
        };
        if part==8{split(a.head,a.chest,a.hip,a.side)}
        else if part==4 {
            for i in 0..2{split(a.hip,a.knee[i],a.ankle[i],if i==0{-1.}else{1.})}
            e.wind=0.;e.dash=0.;e.wait=0.55;e.pull=0.;
        }else{
            let i=(part-1) as usize;
            split(a.chest,a.elbows[i],a.wrists[i],if i==0{-1.}else{1.});
        }
        e.wound|=part;
        if part!=8{e.wounded_at=r.f.time;}
    })
}
fn crawl(id:usize,mut at:V,dt:f32,pace:f32){
    with(|r|{
        let f=&mut r.f;
        let e=&mut f.foes[id];
        let to=(f.hero+BOOTS)*(1./UNIT)-at;
        let mut hit=false;
        let mut sound=false;
        let prior=at;
        e.hit=(e.hit-2.65*dt).max(0.);
        e.flare=(e.flare-dt).max(0.);
        e.stagger=(e.stagger-dt).max(0.);
        e.wait=(e.wait-dt).max(0.);
        let visible=clear_path(at,at+to);
        if f.time-e.wounded_at>0.36&&e.stagger<0.09{
            if e.dash>0. {
                e.dash=(e.dash-dt).max(0.);
                at=at+e.dir*(dt*117.*(e.dash*10.83).sin());
                hit=e.dash<=0.131&&e.dash+dt>0.131&&to.len()<30.&&visible;
            }else if e.wind>0.{
                e.wind=(e.wind-dt).max(0.);
                if e.wind==0.{e.dash=0.29;e.wait=1.16;}
            }else{
                let aim=if visible{to.unit()}else{skirt(at,at+to,8.)};
                let old=e.dir.angle();
                e.dir=V::dir(old+stride::turn(old,aim.angle()).clamp(-8.*dt,8.*dt));
                if e.dir.0.abs()>0.08{e.side=e.dir.side()}
                if to.len()<36.&&visible&&e.wait<=0.{e.wind=0.37;sound=true;}
                else if to.len()>22.||!visible {
                    let speed=if e.wound&3==3{18.}else if to.len()>160.{38.}else{22.};
                    at=at+e.dir*(speed*pace*dt*(1.-0.34*(e.pull*0.2618).cos()));
                }
            }
        }
        avoid(&mut at,8.);
        let cycle=e.pull;
        e.pull+=(at-prior).len()*UNIT/boots::SIZE;
        e.p=at*UNIT-BOOTS;
        r.result=[at.0,at.1,e.dir.angle(),sound as u8 as f32,hit as u8 as f32,
            ((cycle/24.) as i32!=(e.pull/24.) as i32) as u8 as f32];
    })
}


// An unsteady run after losing the head. Keep the planted foot and turn
// slowly toward the rider while the attack is disabled.
fn reel(id:usize,mut pos:V,dt:f32,age:f32){
    with(|r|{
        let f=&mut r.f;
        let e=&mut f.foes[id];
        e.wind=0.;e.dash=0.;
        e.flare=(e.flare-dt).max(0.);
        e.hit=(e.hit-dt*1.6).max(0.);
        let sway=(age*6.4).sin()*0.39;
        e.stagger=(e.stagger-dt).max(0.);
        let goal=f.hero+BOOTS-pos*UNIT;
        let turn=stride::turn(e.dir.angle(),goal.angle()).clamp(-dt*1.9,dt*1.9);
        e.dir=V::dir(e.dir.angle()+turn);
        if e.dir.0.abs()>0.12{e.side=e.dir.side()}
        let step=(e.dir+e.dir.normal()*sway)*((0.63+0.36*(age*14.).cos())*dt*69.);
        pos=pos+step;
        avoid(&mut pos,9.);
        e.vel=step*(UNIT/dt);e.p=pos*UNIT-BOOTS;
        e.step=0.64;e.cycle+=step.len()*0.17;
        let sound=tread::step(e,dt,&mut f.traces);
        r.result=[pos.0,pos.1,e.dir.angle(),0.,0.,sound as u8 as f32];
    })
}

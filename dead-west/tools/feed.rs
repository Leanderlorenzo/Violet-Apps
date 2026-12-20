// Screen-space joints are sampled from the planted figure at contact, before
// either actor is hidden. Jaw, front legs and ink use one set of bite times.
fn feeding_pose(e:&range::Enemy,f:&Fight)->rig::Body {
    let mut b=rig::live(e,f.time);
    if f.meal.is_none() && e.hp>0.{
        let rage=e.fury;
        let wrench=P::ground(e.impulse)*e.hit*12.;
        let spine=P(0.,0.,16.*rage+e.hit*4.);
        let dip=P(0.,0.,-9.*rage+3.*rage*(f.time*12.1).sin()+10.*e.hit);
        b.hip=b.hip+spine*0.32+wrench*0.24;
        b.chest=b.chest+spine*0.74+wrench*0.72;
        b.head=b.head+b.f*rage*9.+dip+wrench;
        b.open=(b.open+rage*0.6+e.hit*0.38).min(1.);
        for (j,l) in b.limbs[..stride::contacts(b.k)].iter_mut().enumerate(){
            let bend=if j<2{0.72}else{0.34};
            l.base=l.base+spine*bend+wrench*bend;
            l.elbow=l.elbow+spine*(1.28-bend)+wrench*0.42;
            l.wrist=l.wrist+spine*0.17;
        }
    }
    b.eyes*=ease(-0.28,0.25,b.gaze.1);
    if let Some(m)=f.meal{
        let t=m.age;
        let seize=fall::bump(t,0.,0.21,0.49);
        let lift=ease(0.21,0.46,t)*(1.-ease(0.94,1.22,t));
        let bite=m.bite();
        let gulp=fall::bump(t,0.98,1.09,1.22);
        // Brace, yank back, then swallow. The recoil reaches the hips last.
        let wrench=fall::bump(t,0.413,0.518,0.674)-fall::bump(t,0.68,0.771,0.913);
        let tilt=(t*10.1).sin()*lift+1.7*wrench;
        let brace=ease(0.,0.14,t)*(1.-ease(0.96,1.22,t));
        let haul=b.f*(18.*seize-13.*bite-8.*lift-5.*wrench.abs())+P(0.,0.,-25.*seize+19.*lift+9.*bite+12.*gulp);
        b.head=b.head+haul+b.s*(tilt*4.);
        b.chest=b.chest+haul*0.43;
        b.hip=b.hip+haul*0.13-P(0.,0.,7.*brace);
        b.gaze=(b.gaze+P(0.,0.,0.33*lift-0.23*seize)+b.s*(wrench*0.24)).unit();
        for j in 0..2{
            let l=&mut b.limbs[j];
            let v=if j==0{-1.}else{1.};
            l.base=l.base+haul*0.38;
            l.elbow=l.elbow+haul*0.51+b.s*(v*(seize*9.-bite*5.));
            let hook=b.head+b.s*v*(13.+9.*(1.-bite))+b.f*(9.+6.*wrench)-P(0.,0.,9.);
            let weight=brace*ease(0.02+0.04*j as f32,0.31,t);
            l.wrist=l.wrist.mix(hook+b.s*v*11.-b.f*6.+P(0.,0.,5.),weight);
            l.tip=l.tip.mix(hook,weight);
            l.elbow=l.elbow.mix(l.base+b.s*v*(41.+6.*lift)+b.f*19.+P(0.,0.,16.),weight*0.68);
        }
        b.open=(1.-bite)*ease(0.,0.17,t)*(1.-ease(0.97,1.2,t));
    }
    b
}

fn meal_cel(p:&mut Pen,f:&Fight,m:hunger::Meal,head:V,gaze:P,scale:f32){
    let t=m.age;
    let fatal=m.fatal;
    let victim=f.foes.iter().find(|e|e.id==m.prey&&e.outlaw>=4);
    let fig=victim.map(|e|tread::Figure::live(e,f.time));
    let at=victim.map_or(f.hero,|e|e.p)+BOOTS;
    let side=m.grip_side();
    let original=|v:P|{
        let a=v.project(ZERO);
        at+V(a.0*fig.map_or(1.,|u|u.side),a.1)*boots::SIZE
    };
    let skull=fig.map_or(at+V(2.,-111.),|a|original(a.head));
    let chest=fig.map_or(at+V(0.,-92.),|a|original(a.chest));
    let hips=fig.map_or(at+V(-2.,-52.),|a|original(a.hip));
    let bite=m.bite();
    let grab=ease(0.,0.16,t);
    let lift=ease(0.15,0.435,t);
    // Project the bite along the tracked head axis. The tongue, teeth and
    // interior narrow in profile and disappear behind the skull in rear view.
    let visible=ease(0.035,0.72,gaze.1);
    let mouth=head+gaze.flat()*(scale*8.4)+V(0.,6.-bite*2.);
    let pull=0.215*ease(0.419,0.518,t)+0.07*ease(0.53,0.65,t)
        +0.292*ease(0.702,0.792,t)+0.043*ease(0.82,0.9,t)+0.38*ease(0.958,1.148,t);
    let snap=fall::bump(t,0.42,0.52,0.65)-fall::bump(t,0.68,0.78,0.91);
    let struggle=(1.-ease(0.77,1.08,t))*ease(0.18,0.35,t);
    let turn=side*(-0.8*lift-0.62*ease(0.27,0.62,t)+0.24*bite+0.23*snap+0.13*(t*16.).sin()*lift);
    let mix=|a:V,b:V,k:f32| a+(b-a)*k;
    let joint=|from:V,lateral:f32,length:f32,delay:f32|{
        let free=length-pull*122.;
        let bend=turn+side*0.002*length*struggle*(16.*t-delay*19.).sin();
        let offset=V::dir(bend)*(lateral*ease(0.,24.,free))+V::dir(bend+1.571)*free.max(0.);
        let dest=mouth+offset*ease(-1.,5.,free);
        let rise=ease(0.15+delay*0.51,0.41+delay*0.75,t);
        mix(from,dest,rise)+V(0.,-18.*(std::f32::consts::PI*rise).sin())
    };
    let neck=joint(skull,0.,1.,0.006);
    let ribs=joint(chest,1.,20.,0.);
    let hip=joint(hips,4.*side*(17.*t).sin(),59.,0.044);
    let open=grab*(1.-ease(1.,1.22,t));
    let jaw=V(0.,(18.+1.4*(t*15.).sin())*open*(1.-0.85*bite));
    let line=|p:&mut Pen,a:V,b:V,w:f32,col:u32|{if (a-b).len()>0.32{p.l(a.0,a.1,b.0,b.1,w,col)}};
    let arm=|p:&mut Pen,d:f32|{
        let a=mouth+V(-side*16.,13.*d);
        let clasp=mix(ribs,hip,ease(0.20,0.64,t));
        let hold=mix(clasp,mouth,ease(0.56,0.95,t))+V(3.*side,6.*d);
        let wrist=mix(a,hold,grab);
        let elbow=mix(a,wrist,0.54)+V(12.*side,(23.-7.*bite)*d)*open;
        line(p,a,elbow,8.*open,ink::K);
        line(p,elbow,wrist,5.3*open,ink::K);
        for i in -1..=1{
            let k=i as f32;
            let knuckle=wrist+V(9.*side,k*5.-2.*d)*open;
            line(p,wrist,knuckle,2.9*open,ink::K);
            line(p,knuckle,knuckle+V((4.-8.*grab)*side,-d*6.)*open,1.8*open,ink::K)
        }
    };
    let ink=0xff0b090e;
    arm(p,-1.);
    if visible>0.01 && open>0.01{
        p.oval(mouth.0,mouth.1,23.*open*visible,(jaw.1+3.)*visible.sqrt(),ink,0.,0);
        p.oval(mouth.0,mouth.1,15.*open*visible,jaw.1*0.78*visible.sqrt(),0xff400e18,0.,0);
    }
    if t>=0.15 {
        let limb=|p:&mut Pen,a:V,b:V,w:f32|{
            let rim=V(-1.12,-0.7);
            line(p,a+rim,b+rim,w+1.3,0xffdad9d6);
            line(p,a,b,w,ink)
        };
        limb(p,neck,ribs,3.6);limb(p,ribs,hip,3.9);
        for i in 0..2{
            let d=i as f32*2.-1.;
            let kick=(t*26.+d*1.59+(t*9.).sin()).sin()*struggle;
            let shin=(t*26.-1.23+d*1.59+(t*9.).sin()).sin()*struggle;
            let struggle=(t*21.+d*1.86).cos()*struggle;
            let ankle=fig.map_or(f.boots.feet[i],|a|original(a.ankle[i]));
            let knee=joint(fig.map_or(mix(hips,ankle,0.48),|a|original(a.knee[i])),
                d*13.+17.*kick,81.-9.*kick,0.065);
            let boot=joint(ankle,d*17.+24.*shin,109.-9.*kick,0.096);
            let elbow=joint(fig.map_or(chest+V(d*19.,14.),|a|original(a.elbows[i])),
                d*19.+8.*struggle,32.-11.*struggle,0.026);
            let wrist=joint(fig.map_or(chest+V(d*29.,17.),|a|original(a.wrists[i])),
                d*35.+12.*struggle,33.+21.*(t*23.-0.6+d*1.86).sin(),0.04);
            let wound=fig.map_or(0,|a|a.wound);
            if wound&4==0{limb(p,hip,knee,3.6);limb(p,knee,boot,3.15);}
            if wound&(1<<i)!=0{continue}
            limb(p,ribs,elbow,3.3);limb(p,elbow,wrist,3.08);
        }
        let face=1.-ease(0.425,0.486,t);
        if face>0.02{
            let mut q=p.pose(neck.0,neck.1,1.34*face,1.34*face,turn);
            if let Some(a)=fig{revenant::face(&mut q,a.role,0.95,0.7,0.)}
            else {cast::expression(&mut q,false,0.65,0.,0.,0.,1,255)}
        }
        let u=ease(0.15,1.16,t).sqrt();
        let drop=V(side*(101.*u),at.1-skull.1-4.);
        let hat=skull+V(drop.0,drop.1*u-369.*u*(1.-u));
        let z=1.34*(1.-ease(1.03,1.21,t));
        if z>0.01{
            let mut q=p.pose(hat.0,hat.1,z,z,u*7.41*side);
            if fatal{cast::sheriff(&mut q,false)}else if let Some(a)=fig{revenant::hat(&mut q,a.role)}
        }
    }
    if visible<0.04{arm(p,1.);return}
    // Strings stretch and snap where the jaws reopen between pulls.
    for i in 0..5{
        let v=i as f32;
        let delay=v*0.018;
        for beat in [0.438,0.706,0.963]{
            let dt=(t-beat-delay)*5.6;
            if !(0.0..1.0).contains(&dt){continue}
            let root=mouth+V(side*(8.+v*2.),4.);
            let end=mix(root,hip,0.24+v*0.11)+V(side*dt*(6.+v),dt*dt*(18.+4.*v));
            let mid=mix(root,end,0.54)+V(0.,dt*13.);
            line(p,root,mid,(1.-dt)*2.1,0xff651325);
            line(p,mid,end,(1.-dt)*1.35,0xff5a1223);
            p.dot(end.0,end.1,1.9*(1.-dt*0.6),0xff711229);
        }
    }
    arm(p,1.);
    let mut q=p.pose(mouth.0,mouth.1,side*visible,visible.sqrt(),-0.23*gaze.0);
    if open>0.04{
        for d in [-1.,1.]{
            for j in -4..=4{
                let a=j as f32*0.23;
                let x=a*open*21.;
                let y=d*(1.-a*a*0.52)*jaw.1;
                let tooth=open*(3.+ink::rnd((j+5) as u32)*4.)*(1.-0.64*bite);
                q.l(x-3.,y+d*3.,x+3.,y+d*3.,7.,ink);
                if j==4||j== -4{
                    q.poly(&[(x-4.,y),(x+5.,y),(x*0.58,y-1.7*d*tooth)],0xffb9b8ae,0.,0);
                }
                q.poly(&[(x-2.4,y),(x+2.,y),(x+0.7,y-d*tooth)],0xffe3e3dd,0.,0);
            }
        }
    }
    hunger::shed(&mut q,ZERO,t,m.hunter);
}

// Fire advances on the 120 Hz world clock, independent of render quality.
#[derive(Clone,Copy,Default)]
struct Scorch { left:f32,next:f32 }
impl Scorch{
    fn heat(&mut self)->bool{
        let fresh=self.left<=0.;
        if fresh{self.next=0.27;}
        self.left=1.76;
        fresh
    }
    fn tick(&mut self,dt:f32)->bool{
        if self.left<=0.{return false}
        self.left=(self.left-dt).max(0.);
        self.next-=dt;
        if self.next>0.{return false}
        self.next+=0.34;
        true
    }
}
#[derive(Clone,Copy)]
struct Stubble { x:f32,y:f32,width:f32,start:f32,origin:f32 }
impl Stubble{
    fn age(self,x:f32,t:f32)->f32{t-self.start-(x-self.origin).abs()/128.}
    fn hot(self,p:V,t:f32)->bool{
        (p.1-self.y).abs()<17. && p.0>self.x-3. && p.0<self.x+self.width+3.
         && (0.07..3.45).contains(&self.age(p.0,t))
    }
}
#[derive(Default)]
struct PrairieFire{
    ash:std::collections::BTreeMap<(i32,i32,usize),Stubble>,
    smoke:Vec<Stubble>,crackle:f32,check:f32
}
impl PrairieFire{
    // Index by the field's original patch and row. Embers can only travel
    // between touching rows in the same stand, never across a clearing.
    fn light(&mut self,p:V,ray:V,t:f32){
        let i=(p.0/536.).floor() as i32;
        let j=(p.1/284.).round() as i32;
        let len=ray.len();
        if len<1.{return}
        let axis=ray*(1./len);
        let rows_across=if len>215.{2}else{1};
        for a in i-1..=i+1{for b in j-rows_across..=j+rows_across{
            let rows=field_rows(a,b);
            let mut first=None;
            let mut best=len+24.;
            for (k,&[x,y,w]) in rows.iter().enumerate(){
                if w==0. || self.ash.contains_key(&(a,b,k)){continue}
                for m in 0..7 {
                    let pos=V(x+20.*w*m as f32,y);
                    let v=pos-p;
                    let d=v.0*axis.0+v.1*axis.1;
                    if d>7.&&d<best&&d<len+6.&&(v-axis*d).len()<11.+0.105*d&&clear_path(p,pos){
                        best=d;first=Some((k,pos.0));
                    }
                }
            }
            let Some((root,origin))=first else{continue};
            for (k,&[x,y,w]) in rows.iter().enumerate(){
                if w==0. || rows[root.min(k)..=root.max(k)].iter().any(|r|r[2]==0.){continue}
                let start=t+best/640.+k.abs_diff(root) as f32*0.34;
                let key=(a,b,k);
                if self.ash.get(&key).is_some_and(|r|r.start<=start){continue}
                let row=Stubble{x,y,width:w*120.,start,origin:origin.clamp(x,x+120.*w)};
                self.ash.insert(key,row);
                self.smoke.retain(|r|r.x!=x||r.y!=y);
                self.smoke.push(row);
            }
        }}
    }
    fn pack(&self,p:&mut Vec<f32>,cam:V){
        let size=p.len();p.push(0.);
        for (&(i,j,k),r) in &self.ash{
            if (r.x-cam.0).abs()>520.||(r.y-cam.1).abs()>565.{continue}
            p.extend([i as f32,j as f32,k as f32,r.x,r.y,r.width,r.start,r.origin]);
            p[size]+=1.;
        }
    }
}
impl Trail{
    fn flame_front(&self)->V{
        let reach=GUNS[7].6*if self.has(7){1.25}else{1.};
        let ray=V::dir(self.aim)*reach;
        ray*obstruction(self.p,self.p+ray,0.).min(1.)
    }
    fn sweep(&mut self,nozzle:V,power:f32){
        let ray=self.flame_front();
        self.jet=Some((self.p+nozzle,self.p+ray-V(0.,28.),self.clock));
        self.fireline.light(self.p,ray,self.clock);
        let dir=V::dir(self.aim);
        let centre=self.p;
        let inside=|at:V,r:f32|{
            let v=at-centre;
            let d=v.0*dir.0+v.1*dir.1;
            d>0.&&d<ray.len()+r&&(v-dir*d).len()<r+5.+0.143*d&&clear_path(centre,at)
        };
        let hit=Round{slot:7,hot:true,burst:self.burst,dir,power,..Default::default()};
        if let Some(mut h)=self.hunter.take(){
            if h.dead==0.&&inside(h.pos,h.radius()*0.82){
                if h.burn.heat(){self.cue(55,0.86,h.pos,if h.kind>=7{0.83}else{1.02});h.cry=1.2;h.voice=1.2;}
                h.struck(self,hit,false);
            }
            self.hunter=Some(h);
        }
        for i in 0..self.men.len(){
            let e=self.men[i];
            if e.dead>0.||self.frozen(e.id)||!inside(e.pos,12.){continue}
            if self.men[i].burn.heat(){self.cue(54,0.69,e.pos,1.);}
            self.hit_man(i,hit,false);
        }
    }
    fn smoulder(&mut self,dt:f32){
        let t=self.clock;
        let f=&mut self.fireline;
        f.smoke.retain(|r|t-r.start<3.45+r.width/128.);
        f.crackle-=dt;f.check-=dt;
        let scan=f.check<=0.&&!f.smoke.is_empty();
        if scan{f.check=0.078;}
        if f.crackle<=0.{
            if let Some(row)=f.smoke.iter().find(|r|(0.0..2.75).contains(&(t-r.start))&&(V(r.x,r.y)-self.p).len()<375.){
                let at=V(row.origin,row.y);
                f.crackle=0.33+0.16*ink::rnd((t*100.) as u32);
                self.cue(56,0.41,at,1.);
            }
        }
        let mut hit=Round{slot:7,hot:true,power:0.34,burst:u32::MAX,..Default::default()};
        // Use the same propagating front as the stalks. Overlapping rows
        // share the rider's normal recovery window, even on horseback.
        if scan && self.safe<=0. && self.down<=0. {
            if let Some(row)=self.fireline.smoke.iter().find(|r|r.hot(self.p,t)){
                let v=self.p-V(row.origin,row.y);
                self.damage(if v.len()<1. {V(0.,1.)}else{v.unit()},false);
            }
        }
        // The same heat timer runs on contact with the plume or a live row.
        // Passing through several burning stalks cannot stack damage ticks.
        if let Some(mut h)=self.hunter.take(){
            if h.dead==0. {
                if scan&&self.fireline.smoke.iter().any(|r|r.hot(h.pos,t))&&h.burn.heat(){
                    self.cue(55,0.84,h.pos,0.87);h.cry=1.2;h.voice=1.2;
                }
                if h.burn.tick(dt){
                    let dir=(h.pos-self.p).unit();
                    h.struck(self,Round{dir,power:0.48,..hit},false);
                }
            }
            self.hunter=Some(h);
        }
        for i in 0..self.men.len(){
            let m=self.men[i];
            if scan&&m.dead==0.&&self.fireline.smoke.iter().any(|r|r.hot(m.pos,t))&&self.men[i].burn.heat(){
                self.cue(54,0.72,m.pos,1.);
            }
            if m.dead==0.&&!self.frozen(m.id)&&self.men[i].burn.tick(dt){
                hit.dir=(m.pos-self.p).unit();
                self.hit_man(i,hit,false)
            }
        }
    }
}

// Draw in joint space so the fire banks with the rib cage and folds as the
// body falls. The far tongues sit under the original skin and the near ones
// expose short broken seams on its surface.
fn coal_tip(q:&mut Pen,root:V,height:f32,t:f32,key:u32,heat:f32){
    if heat<0.025{return}
    let seed=ink::rnd(key)*6.28;
    let clock=(t*19.).floor()/19.;
    let flick=(clock*14.+seed*5.).sin();
    let h=height*heat.sqrt()*(0.87+0.19*flick+0.18*(clock*8.+seed).cos());
    let alpha=(heat*255.) as u32;
    let white=(alpha<<24)|0xfafaf9;
    let dark=(alpha<<24)|0x19191c;
    let mut edge=[(0.,0.);18];
    for i in 0..18 {
        let u=i.min(17-i) as f32/8.;
        let w=h*(1.-u)*(0.095+0.087*(u*3.14).sin())*(1.+0.26*(u*14.+seed-clock*16.).sin());
        let bend=h*u*(0.21*u+0.133*(u*7.-clock*9.+seed).sin());
        edge[i]=(root.0+bend+if i<9{-w}else{w},root.1-h*u);
    }
    q.poly(&edge,white,0.65,dark);
    // A second pennant peels away from the white core on the windward edge.
    if h>17.{
        let j=if flick>0.{1}else{16};
        let (x,y)=edge[j];
        let side=if j==1{-1.}else{1.};
        let dx=h*side*0.14;
        q.poly(&[(x-dx*0.47,y+1.),(x+dx*0.48,y-h*0.22),
            (x+dx*0.65+flick*1.9,y-h*0.54),(x+dx*0.91,y-h*0.27),
            (x+dx*0.84,y-h*0.12),(x+dx*0.19,y)],white,0.45,dark);
        q.quad((root.0,root.1),(x+dx*0.16,y-h*0.15),edge[4],0.9,dark);
    }
    let fly=(clock*1.54+seed).fract();
    let lift=root+V(h*(0.12+0.26*fly)+flick,-h*(0.65+fly*0.88));
    q.l(lift.0,lift.1,lift.0+1.,lift.1-4.*(1.-fly),0.91,white);
}
fn brand(p:&mut Pen,b:&rig::Body,at:V,scale:f32,lean:V,heat:f32,t:f32,near:bool){
    let mut q=p.at(at.0,at.1,scale);
    let strength=ease(0.,0.67,heat);
    let count=stride::contacts(b.k);
    for i in 0..count{
        let l=b.limbs[i];
        let key=b.id+113*i as u32;
        let knee=l.elbow.mix(l.wrist,0.19+0.69*ink::rnd(key+11));
        let front=knee.1>b.chest.1;
        if front!=near{continue}
        let root=knee.project(lean);
        coal_tip(&mut q,root,18.+11.*ink::rnd(key+4),t,key,strength);
        let v=l.base.mix(l.elbow,0.56).project(lean);
        coal_tip(&mut q,v,19.,t,key+1,strength*0.83);
    }
    // Project each shoulder before sorting. A turn swaps which row occludes the back.
    let toward=if b.s.1>=0.{1.}else{-1.};
    for i in 0..if near{6}else{10}{
        let k=i*47+b.id;
        let u=(i as f32+0.5)/if near{6.}else{10.};
        let root=b.hip.mix(b.chest,u)+b.s*(toward*if near{8.}else{-9.})+P(0.,0.,if near{4.}else{11.});
        let h=if near{17.+15.*ink::rnd(k+1)}else{35.+24.*ink::rnd(k+18)};
        coal_tip(&mut q,root.project(lean),h,t,k,strength);
    }
}

// Preserve the actual final pose and missing limbs when the moving body
// is handed to the cached ground sheet. Grain lives on each segment.
fn coal_body(p:&mut Pen,at:V,b:&tread::Figure,age:f32){
    let mut q=p.pose(at.0,at.1,boots::SIZE*b.side,boots::SIZE,0.);
    let a=ease(0.035,0.38,age);
    let fire=1.-ease(0.18,1.35,age);
    let black=(((a*255.) as u32)<<24)|0x0e0e10;
    let ash=(((a*238.) as u32)<<24)|0x858589;
    let mut limb=|start:P,end:P,w:f32,seed:u32|{
        let s=start.project(ZERO);
        let d=end.project(ZERO)-s;
        let n=d.unit().normal();
        dusk::stroke(&mut q,(s.0,s.1),(s.0+d.0,s.1+d.1),w,w*0.48,black);
        for j in 0..15{
            let k=seed+j*379+b.id;
            let root=s+d*ink::rnd(k)+n*(w*(ink::rnd(k+25)-0.5));
            let tip=root+n*(ink::rnd(k+46)-0.5)*w*0.92+d*0.13;
            q.l(root.0,root.1,tip.0,tip.1,0.52+ink::rnd(k+55)*1.14,if j%4==0{ash}else{black});
        }
        coal_tip(&mut q,s+d*0.42,12.+w,age,seed+b.id,fire);
    };
    limb(b.hip,b.chest,10.,60);
    for i in 0..2 {
        if b.wound&4==0{
            limb(b.hip,b.knee[i],5.6,74+i as u32);
            limb(b.knee[i],b.ankle[i],4.2,94+i as u32);
        }
        if b.wound&(1<<i)==0{
            limb(b.chest,b.elbows[i],4.4,15+i as u32);
            limb(b.elbows[i],b.wrists[i],4.,32+i as u32);
        }
    }
    if b.wound&8==0{
        limb(b.chest,b.head,6.,88);
        let h=b.head.project(ZERO);
        q.oval(h.0,h.1,13.7,13.,black,0.,0);
        for i in 0..46{
            let v=V::dir(i as f32*2.4);
            let s=h+v*(ink::rnd(i*23+b.id).sqrt()*13.);
            q.l(s.0,s.1,s.0+v.0*2.9,s.1+v.1*2.9,0.54+ink::rnd(i)*1.17,if i%4==1{ash}else{black});
        }
    }
}

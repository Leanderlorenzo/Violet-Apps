// Shared by VioletOS and the interactive phone. Anchor the predator to its feet.
// Its lifted prey belongs to the jaw pose from the moment the claws take hold.
fn monster_art(p:&mut Pen,f:&Fight,e:&range::Enemy,fall:Option<fall::Fall>,age:f32,heat:f32){
    let at=stride::foot_origin(e);
    let lean=(at-f.camera)*0.000073;
    if let Some(mut remnant)=fall{
        remnant.age=age;
        let cooling=heat.min(1.-ease(0.,0.91,age));
        if cooling>0. {brand(p,&remnant.sample(age),remnant.at,remnant.scale,ZERO,cooling,f.time,false);}
        husk_art(p,&remnant);
        if cooling>0. {brand(p,&remnant.sample(age),remnant.at,remnant.scale,ZERO,cooling,f.time,true);}
        return;
    }
    let b=feeding_pose(e,f);
    let mesh=rig::skin(&b,lean);
    // During a turn the neck can lead the planted body. Keep the teeth
    // occluded until the head and the actual bite both face the viewer.
    let view=if f.meal.is_some(){b.gaze.1.min(e.dir.1).min(b.f.1+0.12)}else{b.gaze.1};
    let jaw_view=P(b.gaze.0,view,b.gaze.2);
    let rear=view<0.;
    let head=at+b.head.project(mesh.lean)*e.scale();
    if let Some(m)=f.meal.filter(|_|rear){meal_cel(p,f,m,head,jaw_view,e.scale());}
    let mut q=p.at(at.0,at.1,e.scale());

    fall::grounded(&mut q,&b,f.ground,0.);
    let chest=b.chest.project(mesh.lean);
    let hip=b.hip.project(mesh.lean);
    let jaw=b.head.project(mesh.lean);
    let axis=(chest-hip).unit();
    let rage=e.fury;
    // The hackles are rooted in the bent spine with individually delayed tips.
    for j in 0..76u32{
        let seed=j*337+b.id;
        let d=if j%2==0{1.}else{-1.};
        let u=ink::rnd(seed);
        let root=hip+(chest-hip)*u;
        let shiver=(f.time*(12.+rage*12.)+u*7.+d).sin();
        let length=(14.+ink::rnd(seed+71)*15.)*(1.+rage*0.64+0.16*e.hit);
        let tip=root+axis.normal()*(d*length)-axis*(10.+u*11.+shiver*(1.+3.*rage));
        dusk::stroke(&mut q,(root.0,root.1),(tip.0,tip.1),2.6+rage*1.7,0.12,INK);
    }
    if heat>0.{brand(p,&b,at,e.scale(),mesh.lean,heat,f.time,false);}
    action::foe(p,e,&b,&mesh,f.style);
    if heat>0.{brand(p,&b,at,e.scale(),mesh.lean,heat,f.time,true);}
    let mut q=p.at(at.0,at.1,e.scale());
    if e.flare<0.04 && view>0. && f.meal.is_none(){
        for side in [-1.,1.]{
            let x=jaw.0+side*4.*view+5.*b.gaze.0;
            let y=jaw.1+3.;
            let gap=(3.+rage*3.+b.open*4.)*view;
            q.quad((x,y),(x+gap*side,y+6.),(x-side*0.6,y+11.+3.*rage),2.55,INK);
        }
    }
    if let Some(m)=f.meal.filter(|_|!rear){meal_cel(p,f,m,head,jaw_view,e.scale());}
}
#[derive(Clone,Copy)]
struct Hunter {
    burn:Scorch,id:usize,kind:usize,pos:V,vel:V,life:f32,max:f32,wait:f32,wind:f32,dash:f32,
    via:Option<V>,repath:f32,lock:V,feast:Option<usize>,age:f32,full:f32,dead:f32,land:f32,foot:f32,voice:f32,trail:V,rage:f32,shove:V,cry:f32
}
const RIDER:usize=usize::MAX;
const HUNTER_PACE:f32=0.88;
impl Hunter {
    fn new(pos:V,kind:usize,wave:usize)->Self{
        let id=with(|r|{
            let f=&mut r.f;
            f.spawn(kind);r.falls.push(None);
            let i=f.foes.len()-1;
            let e=&mut f.foes[i];
            e.p=pos*UNIT-V(0.,range::FEET*e.scale());
            e.dir=(f.hero-e.p).unit();
            e.side=e.dir.side();
            e.motion.begin(pos*UNIT,e.scale(),e.dir,kind,e.id);
            i
        });
        // Twice as many hunts. Split the former damage budget between them.
        let level=wave as f32;
        let hp=if kind<7{4.4+(level*0.4).min(11.)}
            else{10.+(level*0.8).min(32.)};
        with(|r|r.fallen=None);
        Self{burn:Scorch::default(),id,kind,pos,vel:ZERO,life:hp,max:hp,wait:0.4,wind:0.,dash:0.,via:None,repath:0.,lock:ZERO,
            feast:None,age:0.,full:0.,dead:0.,land:0.,foot:0.,voice:0.,trail:ZERO,rage:0.,shove:ZERO,cry:0.}
    }
    fn radius(&self)->f32{if self.kind>=7{39.}else{26.}}
    // Use the same projected chest boundary for rider, mount and pursuit.
    fn clearance(&self)->f32{self.radius()+if self.kind>=7{9.}else{4.}}
    fn grab(&mut self,s:&mut Trail,prey:usize){
        self.feast=Some(prey);self.age=0.;self.vel=ZERO;self.dash=0.;self.wind=0.;
        with(|r|{
            let f=&mut r.f;
            let victim=if prey==RIDER{None}else{Some(f.foes[prey])};
            f.meal=Some(hunger::Meal::grab(&f.foes[self.id],victim,f.hero));
        });
        s.cue(18,0.82,self.pos,0.91);
    }
    fn struck(&mut self,s:&mut Trail,b:Round,crit:bool){
        self.life-=b.power*if crit{2.}else{1.};
        let died=self.life<=0.;
        if b.burst!=0 && (b.burst!=u32::MAX||died){s.contact_sound(b.slot,self.pos,died,true);}
        if !died{
            let old=self.rage;
            self.rage=(self.rage+if b.hot{0.18}else if crit{0.68}else{0.39}).min(1.);
            if !b.hot{
                self.shove=b.dir*(if self.kind>=7{72.}else{109.})*if crit{1.5}else{1.};
            }
            if old<0.72&&self.rage>=0.72&&self.cry<=0.{
                self.cry=2.55;
                s.cue(57,0.8,self.pos,0.91+0.14*self.rage);
            }
        }
        with(|r|{
            let f=&mut r.f;
            let e=&mut f.foes[self.id];
            if died{
                let fall=fall::Fall::start(e,b.dir,f.time,f.ground);
                self.land=fall.contact();r.fallen=Some(fall);
                f.meal=None;e.hp=0.;
            }else{
                e.hp=e.max*self.life/self.max;
                e.hit=if b.hot{0.55}else{1.};e.flare=if b.hot{0.025}else if crit{0.19}else{0.122};e.critical=crit;
                e.impulse=b.dir;e.fury=1.;
            }
        });
        let first=s.ink.len();
        if !b.hot{
            s.spray(self.pos,b.dir.angle(),if died{if self.kind>=7{69}else{46}}else{12},died);
        }
        if died{
            if let Some(prey)=self.feast.take(){
                if self.age>=0.438 {s.consume(prey,self.pos)}
            }
            // Only the fatal blow sends ink airborne. Contact leaves a pool.
            let scale=if self.kind>=7{1.}else{0.74};
            s.stain(self.pos,29.*scale);
            for j in 0..10 {
                let a=b.dir.angle()+(s.rand()-0.5)*2.1;
                let reach=(26.+s.rand()*72.)*scale;
                let size=(3.+s.rand()*5.)*scale;
                let d=V(a.cos(),a.sin()*0.59)*reach;
                s.stains.push(Mark{at:self.pos+d,size,t:0.,a});
                if j%2==0{s.stain(self.pos+d*0.52,1.23*size);}
            }
            s.arrival=s.wave+1;
            s.cue(22,0.85,self.pos,0.95);s.earned+=18;s.kills+=1;self.dead=0.001;
            s.chill=0.05;
        }else{
            if !b.hot{
                s.accents(first,5);
            }
            if self.voice<=0.{
                let pain=1.-self.life/self.max;
                s.cue(20,0.87,self.pos,0.88+0.3*pain);
                self.voice=1.28+0.55*ink::rnd(self.id as u32+self.life as u32);
            }
        }
    }
    fn tick(&mut self,s:&mut Trail,dt:f32){
        if self.dead>0.{
            self.burn.left=(self.burn.left-dt).max(0.);
            if self.dead<self.land && self.dead+dt>=self.land{
                s.cue(23,0.75,self.pos,0.94);
                s.stain(self.pos,if self.kind>=7{32.}else{19.});
                s.kick=s.kick.max(0.31);
            }
            self.dead+=dt;return
        }
        let rel=s.p-self.pos;
        let d=rel.len();
        let old=self.pos;
        let mut facing=rel.unit();
        self.cry-=dt;
        self.rage=(self.rage-dt*0.205).max(0.);
        self.voice-=dt;self.repath-=dt;
        self.wait-=dt;
        self.full-=dt;
        if let Some(j)=self.feast{
            let ds=dt*if j==RIDER{0.47}else{0.586};
            self.age+=ds;
            let target=if j==RIDER{s.p}else{s.men.iter().find(|e|e.id==j).unwrap().pos};
            facing=(target-self.pos).unit();
            // The hind feet brace through each bite. Only the forebody pulls.
            self.vel=ZERO;
            for (i,b) in [0.438,0.706,0.963].into_iter().enumerate(){
                if self.age>=b && self.age-ds<b {
                    let jaw=with(|r|{
                        let f=&mut r.f;
                        if let Some(m)=&mut f.meal{m.age=self.age;}
                        let e=&f.foes[self.id];
                        let b=feeding_pose(e,f);
                        let at=stride::foot_origin(e);
                        (at+b.head.project((at-f.camera)*0.000073)*e.scale())*(1./UNIT)
                    });
                    let start=s.ink.len();
                    s.spray(V(jaw.0,self.pos.1),facing.angle()+if i==1{2.6}else{0.},13,true);
                    for drop in &mut s.ink[start..]{drop.z=(self.pos.1-jaw.1).max(9.);}
                    let jaw=V(jaw.0,self.pos.1);
                    s.stain(jaw,10.+4.*i as f32);
                    s.cue(21,0.69,jaw,1.04-i as f32*0.087);
                    s.kick=if j==RIDER{0.48}else{0.16};
                }
            }
            if self.age>=1.22{
                self.feast=None;self.full=2.8;self.trail=self.pos;self.wait=0.51;
                if j==RIDER{s.eaten=true;}else{s.consume(j,self.pos);}
                with(|r|r.f.meal=None);
            }
        }else if s.down==0.{
            if self.wind>0.{
                facing=self.lock;
                self.wind=(self.wind-dt).max(0.);
                if self.wind==0.{self.dash=0.34;self.wait=1.28;}
            }else if self.dash>0.{
                facing=self.lock;
                // Stretch the same lunge over more frames without changing its reach.
                let stride=dt*HUNTER_PACE;
                self.dash=(self.dash-stride).max(0.);
                self.pos=self.pos+facing*((self.dash*9.24).sin()*stride*414.);
                let expected=self.pos;
                let radius=self.radius();avoid(&mut self.pos,radius);
                if (self.pos-expected).len()>0.05{self.dash=0.;self.vel=ZERO;self.wait=0.63;}
                if (s.mount_contact(self.pos)-self.pos).len()<self.clearance()+19. && s.safe<=0. && clear_path(self.pos,s.p){
                    s.damage(facing,true);self.dash=0.;self.wait=1.05;
                    if s.hp==0{self.grab(s,RIDER)}
                }
            }else{
                // Short opportunistic detours. A survivor can shoot the hunter
                // before its first bite to free a grabbed runner.
                let other=if self.full<=0. && d>58. && d<270.{
                    s.men.iter().filter(|a|a.dead==0. && a.wound&8==0 && (a.pos-self.pos).len()<134. &&
                        (a.pos-s.cam).0.abs()<s.width*0.38 && (a.pos-s.cam).1.abs()<340.
                        && clear_path(self.pos,a.pos))
                        .min_by(|a,b|(a.pos-self.pos).len().total_cmp(&(b.pos-self.pos).len()))
                        .map(|a|(a.id,a.pos))
                }else{None};
                let to=other.map_or(rel,|(_,p)|p-self.pos);
                let gap=to.len();
                facing=to.unit();
                if let Some((id,_))=other.filter(|_|gap<self.radius()+26. && (self.pos-s.cam).0.abs()<s.width*0.38){
                    self.grab(s,id)
                }else if other.is_none() && d<105. && self.wait<=0. && clear_path(self.pos,s.p) {
                    self.wind=if self.kind==8 {0.51}else{0.43};
                    self.lock=facing;
                    s.cue(18,0.89,self.pos,if self.kind==8{0.88}else{1.06});
                }else{
                    let r=self.radius();
                    let dest=self.pos+to;
                    let cluster=GRAVES.iter().any(|&(p,_,_)|(p-self.pos).len()<160.);
                    if !cluster || obstruction(self.pos,dest,r-0.03)>1. {
                        self.via=None;self.repath=0.;
                    }else if self.repath<=0. || self.via.is_some_and(|p|(p-self.pos).len()<6.) {
                        self.via=route(self.pos,dest,r);
                        self.repath=0.49;
                    }
                    let path=if let Some(v)=self.via{(v-self.pos).unit()}else{skirt(self.pos,dest,r)};
                    let speed=if d>202.{246.}else if other.is_some(){177.}else if self.wait>0. && d<95.{26.}else{(if self.kind<7{129.}else{101.})+31.*(1.-self.life/self.max)+(s.wave as f32).min(18.)*1.17};
                    self.vel=self.vel+(path*(speed*HUNTER_PACE)-self.vel)*(dt*11.);
                    self.pos=self.pos+self.vel*dt;
                }
            }
        }
        if self.feast.is_none(){self.pos=self.pos+self.shove*dt;}
        self.shove=self.shove*(-11.5*dt).exp();
        // Feed marks are deposited on the path, never emitted from the jaw.
        if self.full>0. && (self.pos-self.trail).len()>10. {
            let drift=self.pos-self.trail;
            let side=drift.unit().normal()*(3.3*(self.full*10.).sin());
            s.stain(self.trail+side,2.1+self.full*1.2);
            self.trail=self.pos;
        }
        let radius=self.radius();
        let gap=self.clearance()+if s.pony{15.}else{12.};
        for _ in 0..4{
            avoid(&mut self.pos,radius);
            let point=s.mount_contact(self.pos);
            repel(&mut self.pos,point,gap);
        }
        let candidate=self.pos;
        avoid(&mut self.pos,radius);
        if (self.pos-s.mount_contact(self.pos)).len()<gap-0.06 || (candidate-self.pos).len()>0.1 {
            self.pos=old;self.vel=ZERO;
        }
        let dist=(self.pos-old).len();
        self.foot-=dist;
        if self.foot<0. && d<330.{
            s.cue(17,0.285*(1.-d/405.),self.pos,if self.kind==8{0.91}else{1.1});
            self.foot=26.+5.*(s.clock*3.8).sin();
        }
        with(|r|{
            let f=&mut r.f;
            if let Some(m)=f.meal.as_mut(){m.age=self.age;}
            let e=&mut f.foes[self.id];
            e.vel=(self.pos-old)*(UNIT/dt);
            e.p=self.pos*UNIT-V(0.,range::FEET*e.scale());
            e.dir=facing;e.side=e.dir.side();
            e.step=(dist/dt/100.).min(1.);
            e.cycle+=dist*0.129+dt*1.4;
            e.charge=if self.kind==8{0.51}else{0.43};
            e.wind=self.wind;e.dash=self.dash;e.travel=0.;
            e.hit=(e.hit-dt*3.5).max(0.);e.flare=(e.flare-dt).max(0.);e.fury=self.rage;
            stride::advance(e,dt,&mut f.traces,&f.terrain);
        });
    }
}


// Use the same skin on the last falling frame and the settled body.
fn husk_art(p:&mut Pen,h:&fall::Fall){
    let body=h.sample(h.age);
    let mesh=rig::skin(&body,ZERO);
    let mut q=p.at(h.at.0,h.at.1,h.scale);
    mesh.draw(&mut q,body.id,body.t,h.age<0.116,0.);
}
#[no_mangle]
pub fn husk(i:usize)->*const u32{
    let rem=RUN.with(|g|g.borrow().husks[i]);
    with(|r|r.beast.get_or_insert_with(hunter_sheet).capture(rem.at,|p|husk_art(p,&rem)))
}

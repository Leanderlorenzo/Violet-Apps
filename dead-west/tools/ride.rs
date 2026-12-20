// One deterministic clock and one set of rules for the device and phone preview.
// Coordinates here are the soles in a field 800 units high.
// Speed up only the hand-off, retaining the sticky aim and short settle.
const TRANSFER:f32=1.44;
const FIRST_HUNT:f32=5.50;
const WAVE_HEAD_START:f32=2.50;
const WAVES:[usize;10]=[6,7,8,9,10,10,11,12,13,14];
const ROCKET:usize=8;
const GUNS:[(&str,&str,i32,f32,f32,f32,f32);9]=[
    ("MAGNUM","HEAVY SINGLE",6,0.308,0.98,1.,160.),
    ("TOMMY GUN","RAPID FIRE",20,0.107,1.45,0.63,163.),
    ("R5","LONG REACH",15,0.159,1.29,0.84,211.),
    ("BLUNDERBUSS","WIDE SPREAD",2,0.44,1.18,1.,133.),
    ("BAR","HEAVY BURST",10,0.25,1.41,1.55,221.),
    ("TWIN REVOLVERS","ALTERNATING",12,0.186,1.39,1.,156.),
    ("MINIGUN","SLOW TO MOVE",32,0.078,2.13,0.57,158.),
    ("FLAMETHROWER","SWEEPING FIRE",15,0.088,2.18,0.61,246.),
    ("ROCKET LAUNCHER","BLAST RADIUS",1,0.46,1.34,5.8,265.)];
const BONUSES:[(&str,&str);12]=[
    ("FAST RELOAD","40% SHORTER RELOADS"),("MORE DAMAGE","26% MORE DAMAGE"),("HORSE","RIDE UNTIL HIT"),
    ("RAPID FIRE","25% LESS SHOT DELAY"),("PIERCE","HIT A SECOND FOE"),("HEAL","RESTORE TWO LIVES"),
    ("DOUBLE SHOT","FIRE TWO AT ONCE"),("LONG REACH","25% MORE RANGE"),("QUICK FEET","RUN 18% FASTER"),
    ("EXTRA LIFE","SURVIVE A FATAL HIT"),("HEAVY HITS","42% MORE DAMAGE"),("EXTRA AMMO","HOLD 50% MORE")];
const PICKS:[usize;4]=[1,3,6,9];
const TITLE:u8=0;const PLAY:u8=1;const PAUSE:u8=2;const RACK:u8=3;const PICK:u8=4;const LOST:u8=5;const WON:u8=6;
fn mast_pos(i:i32,j:i32)->V{
    let (a,b)=(i as f32,j as f32);
    V(a*536.-121.+(b*1.37+a*4.).sin()*39.+(b*0.49+a).sin()*21.,
      b*284.-55.+(a*2.7).sin()*33.+(a*0.72+b*2.38).sin()*39.)
}
fn grid(p:V)->(i32,i32){(((p.0+121.)/536.).round() as i32,((p.1+55.)/284.).round() as i32)}
fn near_post(p:V)->V{let (a,b)=grid(p);mast_pos(a,b)}
fn ray(a:V,b:V,c:V,r:f32)->f32{
    let d=b-a;let v=c-a;
    let t=((v.0*d.0+v.1*d.1)/(d.0*d.0+d.1*d.1).max(0.0001)).clamp(0.,1.);
    if (v-d*t).len()<=r{t}else{2.}
}
#[derive(Clone,Copy)]
struct Runner{burn:Scorch,away:f32,first:u32,last:u32,strikes:u8,wound:u8,since:f32,next_drag:f32,id:usize,role:u8,pos:V,vel:V,hp:f32,max:f32,pace:f32,dead:f32,land:f32}
#[derive(Clone,Copy,Default)]
struct Round{slot:usize,burst:u32,pos:V,dir:V,muzzle:V,height:f32,age:f32,speed:f32,range:f32,hits:u8,prev:usize,power:f32,hot:bool}
#[derive(Clone,Copy)]
struct DropInk{accent:bool,at:V,z:f32,vel:V,dz:f32,size:f32}
#[derive(Clone,Copy)]
struct Mark{at:V,size:f32,t:f32,a:f32}
#[derive(Clone,Copy)]
struct Note(usize,f32,f32,f32);
#[derive(Default)]
struct Trail{
    glints:Vec<Glint>,
    flares:Vec<(V,f32,f32)>,fireline:PrairieFire,meadow:Meadow,jet:Option<(V,V,f32)>,
    back_to:u8,state:u8,clock:f32,crossing:f32,width:f32,night:bool,nightmare:bool,dark:f32,seed:u32,cam:V,p:V,vel:V,aim:f32,dir:f32,stride:f32,
    hp:i32,hurt:f32,safe:f32,pony:bool,down:f32,eaten:bool,kick:f32,chill:f32,
    focus:Option<usize>,settle:f32,turn_rate:f32,hunts:usize,burst:u32,slot:usize,ammo:i32,load:f32,total:f32,start_ammo:i32,cool:f32,
    wave:usize,hunt_at:f32,issued:usize,timer:f32,rest:f32,flank_cd:f32,unopposed:f32,perks:Vec<usize>,rescued:bool,earned:i32,kills:usize,
    step:f32,crowd:f32,grid:Option<(i32,i32)>,husks:Vec<fall::Fall>,buried:Vec<f32>,piles:Vec<BonePile>,cast_pool:[u16;3],last_cast:[usize;3],men:Vec<Runner>,rounds:Vec<Round>,ink:Vec<DropInk>,
    remains:Vec<Remnant>,stains:Vec<Mark>,prints:Vec<Mark>,sounds:Vec<Note>,flock:Vec<(V,V)>,hunter:Option<Hunter>,arrival:usize,taken:usize
}
impl Trail{
    // Automatic Nightmare is a property of this run, never the next title selection.
    fn nightmare_active(&self)->bool{self.nightmare||self.wave>=20}
    fn dread(&self)->f32{
        if self.nightmare{1.}else if self.wave<20{0.}else{graphite::smooth(0.,2.3,self.clock-self.crossing)}
    }
    fn start(seed:u32,night:bool,nightmare:bool)->Self{
        begin(seed);
        let mut s=Self{seed,state:PLAY,night,nightmare,width:360.,dark:if night{1.}else{0.12},cam:V(0.,-10.),dir:0.25,aim:0.25,
            hp:5,ammo:6,cool:0.06,wave:1,hunt_at:FIRST_HUNT,timer:0.18,..Default::default()};
        s.arrival=1;
        s.meadow.salt=seed;
        s.meadow.scan(s.p);
        s
    }
    fn rand(&mut self)->f32{self.seed=self.seed.wrapping_mul(1664525).wrapping_add(1013904223);(self.seed>>8) as f32/16777216.}
    fn cue(&mut self,n:usize,vol:f32,pos:V,pitch:f32){
        self.sounds.push(Note(n,vol,((pos.0-self.p.0)/255.).clamp(-0.85,0.85),pitch));
    }
    // Carry the originating slot across the audio bridge, even after a swap.
    fn contact_sound(&mut self,slot:usize,at:V,died:bool,beast:bool){
        if slot==ROCKET{return} // One sound for the whole splash.
        let group=if beast{2}else{died as usize};
        self.cue(58+group*8+slot,if died{0.97}else{0.81},at,1.);
    }
    fn has(&self,i:usize)->bool{self.perks.contains(&i)}
    fn cap(&self)->i32{let n=GUNS[self.slot].2;if self.has(11){n+(n+1)/2}else{n}}
    fn equip(&mut self,slot:usize){
        if self.slot==slot||slot>=GUNS.len(){return}
        self.slot=slot;self.jet=None;
        with(|r|{
            let f=&mut r.f;
            f.t.gun=book::RACK[slot];f.g=f.t.stat();f.recoil=0.;f.flash_age=9.;
            f.acting=Default::default();f.acting.weapon=f.t.gun;
        });
        self.cool=0.;self.load=0.;self.ammo=0;
        self.reload();
    }
    fn reload(&mut self){
        if self.meadow.rush>0.{self.load=0.;self.ammo=self.cap();return}
        if self.load>0.||self.ammo>=self.cap()||self.down>0.{return}
        self.start_ammo=self.ammo;
        self.total=GUNS[self.slot].4*if self.has(0){0.6}else{1.};
        self.load=self.total;
        self.cue(if self.slot==ROCKET{83}else{32+self.slot},0.55,self.p,if self.has(0){1.19}else{1.});
    }
    fn fill(&self)->f32{if self.load>0.{1.-self.load/self.total}else{0.}}
    fn shown(&self)->i32{
        if self.load>0.{self.start_ammo+((self.cap()-self.start_ammo) as f32*self.fill()) as i32}else{self.ammo}
    }
    fn next(&mut self){
        // Only live references and settling bodies cross the wave boundary.
        // Keep the original pose IDs on the figures and remap storage slots.
        self.rounds.clear();self.focus=None;self.turn_rate=0.;
        with(|r|{
            let all=std::mem::take(&mut r.f.foes);
            let falls=std::mem::take(&mut r.falls);
            let mut keep=|id:&mut usize|{
                let old=*id;*id=r.f.foes.len();
                r.f.foes.push(all[old]);r.falls.push(falls[old]);
            };
            for e in &mut self.men{keep(&mut e.id)}
            if let Some(h)=&mut self.hunter{keep(&mut h.id)}
        });
        self.wave+=1; if self.wave==20{self.crossing=self.clock;}
        // Start the delay when play resumes, after any upgrade or victory screen.
        self.hunt_at=self.clock+WAVE_HEAD_START;
        self.issued=0;self.timer=0.15;self.flank_cd=0.;self.unopposed=0.;self.rest=0.;self.state=PLAY;
        self.ammo=self.cap();self.load=0.;
    }
    fn choice(&self)->usize{PICKS.iter().position(|&w|self.wave==w).unwrap_or(0)*3}
    fn choose(&mut self,i:usize){
        if self.state!=PICK||i>=3{return}
        let id=self.choice()+i;self.perks.push(id);
        if id==2{self.pony=true;self.cue(13,0.64,self.p,1.)}
        if id==5{self.hp=(self.hp+2).min(5)}
        self.cue(11,0.57,self.p,1.);self.next();
    }
    fn budget(&self)->usize{
        // Each standard wave reserves one encounter for a hunter.
        WAVES[self.wave.min(10)-1]-1+(self.wave.saturating_sub(10)/2).min(12)
    }
    // Intersect a ray with the *actual* camera rectangle, leaving room for
    // heads, hats and shadows. Moving players meet the next group up ahead.
    fn entry(&mut self,flank:bool)->V{
        let lead=self.vel.len()>45. && (flank || self.issued%3!=2);
        let mut pos=ZERO;
        for attempt in 0..5{
            let a=if lead {
                self.vel.angle()+(self.rand()-0.5)*1.24
            }else{
                self.issued as f32*2.4+self.wave as f32*1.2+self.rand()*1.25+attempt as f32*1.4
            };
            let dir=V::dir(a);
            let dist=((self.width*0.5+58.)/dir.0.abs()).min(488./dir.1.abs());
            pos=self.cam+dir*dist;
            avoid(&mut pos,10.);
            if !self.men.iter().any(|m|m.dead==0.&&(pos-m.pos).len()<47.){break}
        }
        pos
    }
    // Cycle the same living actor, never the body, reward or spawn credit.
    // This keeps a long ride bounded even if the rider never stops to fight.
    fn regroup(&mut self,e:&mut Runner,dt:f32){
        let d=e.pos-self.cam;
        // Wait until the whole 90-unit render overscan has also scrolled
        // away. Even a delayed frame must not draw both ends of this move.
        if d.0.abs()<=self.width*0.5+104. && d.1.abs()<=504.{
            e.away=0.;
            return
        }
        e.away+=dt;
        if self.flank_cd>0. || e.away<0.36 || e.wound&8!=0{return}
        let behind=self.vel.len()>45. && d.0*self.vel.0+d.1*self.vel.1 < -30.*self.vel.len();
        if !behind && d.len()<680. && e.away<2.8{return}
        e.pos=self.entry(true);
        e.away=0.;e.vel=ZERO;
        self.flank_cd=0.52+self.rand()*0.22;
        with(|r|{
            let u=&mut r.f.foes[e.id];
            u.p=e.pos*UNIT-BOOTS;u.vel=ZERO;
            u.dir=(r.f.hero-u.p).unit();u.side=u.dir.side();
            u.wind=0.;u.dash=0.;u.detour=None;u.path_cooldown=0.;
            u.soles=Default::default();
            u.soles.advance(u.p+BOOTS,range::STEP,e.role,u.id,u.dir);
        });
    }
    fn reinforcement(&mut self,dt:f32,walking:bool)->bool{
        // If the hunter has eaten the crowd or the rider has left the last
        // wounded straggler behind, bring help from ahead. Fighting in place
        // and a cleared wave must never generate an endless trickle.
        if !walking || self.rest>0. || self.issued<self.budget(){self.unopposed=0.;return false}
        let active=self.men.iter().filter(|m|m.dead==0.).count();
        let spare=active<3 && (active>0 || self.hunter.is_some_and(|h|h.dead==0.));
        if !spare
            || self.men.iter().any(|m|m.dead==0.&&(m.pos-self.p).len()<150.) {
            self.unopposed=0.;
            return false
        }
        self.unopposed+=dt;
        self.unopposed>=1.5
    }
    // Draw without replacement in each class. Boss spacing remains unchanged.
    fn rotate_cast(&mut self,group:usize,first:usize,count:usize,draw:usize)->usize{
        let full=(1u16<<count)-1;
        let fresh=self.cast_pool[group]==0;
        if fresh{self.cast_pool[group]=full}
        let mut choice=draw%count;
        while self.cast_pool[group]&(1<<choice)==0 ||
            (fresh && self.last_cast[group]==first+choice){
            choice=(choice+1)%count;
        }
        self.cast_pool[group]&=!(1<<choice);
        self.last_cast[group]=first+choice;
        first+choice
    }
    fn spawn(&mut self,extra:bool){
        let wave=self.wave as f32;
        let pos=self.entry(extra);
        let draw=(self.rand()*5.) as usize;
        let role=self.rotate_cast(0,4,5,draw) as u8;
        let hp=if role==5||role==7{3.}else{3.72}+((wave-6.).max(0.)*0.067).min(1.7);
        let mut id=enter(pos.0,pos.1,role);
        // Reuse retired pose slots on long hunts without shifting any live
        // actor or a body that is still settling.
        if let Some(free)=(0..id).find(|&j|!self.men.iter().any(|m|m.id==j)
            && !self.hunter.is_some_and(|h|h.id==j)) {
            with(|r|{
                r.f.foes.swap_remove(free);
                r.falls.swap_remove(free);
            });
            id=free;
        }
        let pace=0.84+self.rand()*0.19+(wave*0.039).min(0.94);
        self.men.push(Runner{burn:Scorch::default(),away:0.,first:0,last:0,strikes:0,wound:0,since:0.,next_drag:0.,id,pos,role,hp,max:hp,vel:ZERO,pace,dead:0.,land:0.});
        self.unopposed=0.;
        if !extra{self.issued+=1;}
        self.timer=if self.issued%4==0{0.77}else{0.17}+(0.59-wave*0.052).max(0.04)+self.rand()*0.12;
    }
    fn prowl(&mut self){
        if self.clock<self.hunt_at{return}
        if self.hunter.is_some() || self.wave<self.arrival || self.issued<2{return}
        let side=if self.men.iter().filter(|m|m.dead==0.).any(|m|m.pos.0<self.p.0){-1.}else{1.};
        let mut at=self.cam+V(side*(self.width*0.5+119.),self.rand()*140.-70.);
        avoid(&mut at,39.);
        let major=self.wave%2==0;
        let kind=if major {
                let draw=(self.rand()*3.) as usize;
                self.rotate_cast(1,7,3,draw)
            }else{
                self.rotate_cast(2,3,4,[0,2,3,1][(self.hunts+self.seed as usize)%4])
            };
        let major=kind>=7;
        self.hunter=Some(Hunter::new(at,kind,self.wave));
        self.hunts+=1;
        self.cue(16,if major{0.68}else{0.49},at,if major{0.94}else{1.13});
    }
    fn spray(&mut self,at:V,a:f32,n:usize,big:bool){
        for i in 0..n{
            let b=a+(self.rand()-0.5)*if i%5==0{5.6}else if i%3==0{2.2}else{0.92};
            let s=(39.+self.rand()*149.)*if big{1.22}else{0.63};
            let d=DropInk{accent:false,at,z:12.+self.rand()*16.,vel:V(b.cos()*s,b.sin()*s*0.63),dz:8.+self.rand()*61.,size:0.65+self.rand()*if big{2.63}else{1.44}};
            self.ink.push(d);
        }
    }
    // Fine secondary streaks split off the nonfatal fan only. No extra rolls
    // from the encounter RNG, including when this ink lands.
    fn accents(&mut self,start:usize,count:usize){
        let n=self.ink.len()-start;
        for j in 0..count{
            let mut d=self.ink[start+(j*3+1)%n];
            let dir=d.vel.unit();
            d.vel=dir*(d.vel.len()+48.)+dir.normal()*(23.-j as f32*17.);
            d.size=if j==0{1.79}else{1.12};
            d.dz+=8.+j as f32*4.;
            d.accent=true;
            self.ink.push(d);
        }
    }
    fn stain(&mut self,at:V,size:f32){
        let a=self.rand()*0.96-0.48;
        self.stains.push(Mark{at,size,t:0.,a});
        if self.stains.len()>315{self.stains.remove(0);}
    }
    fn consume(&mut self,id:usize,at:V){
        if id==RIDER{return}
        self.men.retain(|m|m.id!=id);self.taken+=1;self.stain(at,19.);
        with(|r|{let e=&mut r.f.foes[id];e.outlaw=0;e.hp=0.;});
    }
    fn hit_man(&mut self,i:usize,b:Round,crit:bool){
        let mult=if crit{1.48}else{1.};
        let m=&mut self.men[i];
        // Multiple pellets and a critical in the opening volley count as
        // one attack. Only burning and the splash attack bypass this grace.
        if m.first==0{m.first=b.burst;}
        if m.last!=b.burst{m.last=b.burst;m.strikes=m.strikes.saturating_add(1);}
        m.hp-=mult*b.power;
        if m.first==b.burst && !b.hot && b.slot!=ROCKET {m.hp=m.hp.max(0.18);}
        let a=b.dir.angle();let at=m.pos;
        let dead=m.hp<=0.;
        let roll=m.id.wrapping_mul(71).wrapping_add(self.seed as usize>>12)%100;
        // Choose an injury once. The rarer crawler loses both arms as well
        // as its legs. Do not drop the same limb twice on a finishing hit.
        let wound=if b.hot||m.wound&8!=0 {0}
            else if dead && (crit||roll<27) {8}
            else if !dead&&m.wound==0 && (m.strikes==2 || (m.strikes==1 && (54..83).contains(&roll))){
                match roll{0..=22=>4,23..=36=>7,37..=48=>1,49..=59=>2,60..=86=>8,_=>0}
            }else{0};
        if wound!=0 {
            m.wound|=wound;
            if wound!=8||!dead{m.since=self.clock;}
            for part in [1,2,4,8]{
                if wound&part!=0{sever(m.id,at,b.dir,part,&mut self.remains);}
            }
        }
        let height=if m.wound&4!=0{8.+17.*(1.-ease(0.,0.3,self.clock-m.since))}else if wound==8{39.}else{28.};
        m.land=strike(m.id,a,crit,m.hp/m.max);
        if dead{m.dead=0.001;self.kills+=1;self.earned+=if crit{2}else{1};self.chill=0.047;}
        else if !b.hot{self.chill=self.chill.max(if crit{0.035}else if self.slot==6||self.slot==7{0.009}else{0.018});m.vel=m.vel+b.dir*if wound&4!=0{152.}else if m.wound&4!=0{75.}else{192.};}
        if b.burst!=u32::MAX||dead{self.contact_sound(b.slot,at,dead,false);}
        if b.hot{
            if dead{self.stain(at,6.);}
            return
        }
        let from=self.ink.len();
        self.spray(at,a,if dead{14}else if wound!=0{12}else{8},dead);
        if !dead{self.accents(from,if wound!=0{5}else{4})}
        for d in &mut self.ink[from..]{d.z=height+(d.z-20.)*0.56;}
        if wound&4!=0{self.stain(at,10.);}
        // Keep one close impact per strike, including when a limb comes free.
        if crit {self.cue(15,0.38,at,1.06);}
        if self.rand()<if dead{0.15}else{0.32}{self.cue(5,0.27,at,0.89);}
    }
    fn damage(&mut self,a:V,monster:bool){
        if self.safe>0.||self.down>0.{return}
        self.hurt=0.4;self.safe=1.44;self.kick=1.;
        if self.pony{self.pony=false;self.cue(13,0.63,self.p,1.);}
        else if self.hp==1 && self.has(9)&&!self.rescued{self.rescued=true;self.safe=2.6;}
        else {self.hp-=1;}
        self.vel=self.vel+a*204.;
        if monster{with(|r|{r.f.hurt=1.;r.f.wounds+=1;r.f.impact=a;});}
        self.cue(9,0.93,self.p,1.);self.spray(self.p,a.angle(),11,false);
        if self.hp<=0{self.down=0.001;if !monster{self.cue(12,0.63,self.p,1.);}}
    }
    fn frozen(&self,id:usize)->bool{self.hunter.is_some_and(|h|h.feast==Some(id))}
    fn people(&mut self,dt:f32){
        self.flank_cd=(self.flank_cd-dt).max(0.);
        for i in 0..self.men.len(){
            let mut e=self.men[i];
            if e.dead>0.{
                if e.dead<e.land && e.dead+dt>=e.land{
                    if e.burn.left<=0.{self.stain(e.pos,18.);}self.cue(3,0.53,e.pos,1.);
                    if let Some((actor,push,crit))=with(|r|r.falls[e.id]){
                        self.piles.push(BonePile{at:e.pos,born:self.clock-e.dead-dt,actor,push,crit,charred:e.burn.left>0.});
                    }
                }
                e.dead+=dt;
            }else if !self.frozen(e.id) && self.down==0.{
                self.regroup(&mut e,dt);
                let rel=e.pos-self.p;
                // A catch-up multiplier on a retreating target can lock a
                // pursuer permanently just outside the pool of light.
                let trailing=self.vel.len()>64. && rel.0*self.vel.0+rel.1*self.vel.1<0.;
                let rush=if trailing {
                    1.-0.46*graphite::smooth(138.,245.,rel.len())
                }else{1.+((rel.len()-205.)/172.).clamp(0.,1.)*0.77};
                let at=e.pos+e.vel*dt;
                if e.wound&8!=0{
                    let age=self.clock-e.since;
                    if age>3.1+0.36*(e.id%4) as f32{
                        e.dead=0.001;e.hp=0.;
                        e.land=strike(e.id,rel.angle(),false,0.);
                        self.kills+=1;self.earned+=1;
                        self.cue(2,0.51,at,0.87);
                        self.men[i]=e;
                        continue
                    }
                    reel(e.id,at,dt,age);
                    if self.clock>e.next_drag{
                        self.stain(at,2.6);e.next_drag=self.clock+0.25;
                    }
                }else if e.wound&4!=0{
                    crawl(e.id,at,dt,e.pace*rush);
                    if self.clock>=e.next_drag && self.clock-e.since>0.24{
                        self.stain(at,3.7);
                        e.next_drag=self.clock+0.32;
                    }
                }else{chase(e.id,at.0,at.1,dt,e.pace*rush*if e.wound&3!=0{0.82}else{1.});}
                let [x,y,a,alert,hit,tread]=with(|r|r.result);
                e.pos=V(x,y);e.vel=e.vel*(-10.*dt).exp();
                if let Some(h)=self.hunter.filter(|h|h.dead==0.){
                    // Project both the foot and the velocity onto the tangent.
                    // A trapped runner must not slip through a feeding hunter.
                    for _ in 0..4{
                        avoid(&mut e.pos,9.);
                        separate(&mut e.pos,&mut e.vel,h.pos,h.clearance()+9.);
                    }
                    with(|r|r.f.foes[e.id].p=e.pos*UNIT-BOOTS);
                }
                if alert>0.{self.cue(5,0.24,e.pos,1.);}
                if hit>0.{self.damage(V::dir(a),false);}
                if tread>0. && rel.len()<193. && self.crowd<=0.{
                    self.cue(4,0.19,e.pos,1.);self.crowd=0.18+self.rand()*0.08;
                }
            }
            self.men[i]=e;
        }
        self.men.retain(|e|e.dead<3.1);
    }

    fn targets(&mut self)->[Option<V>;2]{
        let mut ret=[None,None];
        let reach=GUNS[self.slot].6*if self.has(7){1.25}else{1.};
        let mut d=[reach+50.;2];
        let mut current=None;
        let mut check=|v:V,id:usize,low:bool|{
            let raw=(v-self.p).len();
            if raw>reach{return}
            // Don't oscillate as two walking targets trade places.
            let r=raw-if self.focus==Some(id){27.}else{0.}+if low{48.}else{0.};
            if r>=d[1] || (v-self.cam).0.abs()>self.width*0.5+5. || !clear_path(self.p,v){return}
            let k=if r<d[0]{current=Some(id);d[1]=d[0];ret[1]=ret[0];0}else{1};
            d[k]=r;ret[k]=Some(v);
        };
        for e in &self.men{if e.dead==0.&&!self.frozen(e.id){check(e.pos,e.id,e.wound&12!=0)}}
        if let Some(h)=self.hunter.filter(|h|h.dead==0.){check(h.pos,h.id,false)}
        if current!=self.focus{
            if self.focus.is_some(){self.settle=(if self.slot==6{0.165}else{0.095})/TRANSFER}
            self.focus=current;
        }
        ret
    }
    fn shoot(&mut self,v:V,second:Option<V>){
        let slot=self.slot;let gun=GUNS[slot];self.burst+=1;
        let rhythm=if self.has(3){0.8}else{1.};
        self.cool=gun.3*rhythm*if self.meadow.rush>0.{0.435}else{1.};
        self.throw_find(v);
        // Recoil moves the rider inside the normal collision solver. A single
        // impulse decays against foot friction. The rotary one builds under fire.
        let impulse=[64.,22.,17.,49.,32.,36.,61.,0.,99.][slot];
        self.vel=self.vel-V::dir(self.aim)*(impulse*if self.pony{0.45}else{1.});
        if self.meadow.rush<=0.{self.ammo-=1;}
        fire(self.cool);
        let [x,y,..]=with(|r|r.result);
        if slot==ROCKET{self.cue(82,0.82,self.p,1.);}
        else{self.cue(24+slot,[0.82,0.62,0.62,0.74,0.67,0.74,0.53,0.45][slot],self.p,1.);}
        self.flock.push((self.p,V(x,y)));
        if slot==7{
            let power=gun.5*if self.has(10){1.42}else{1.}*if self.has(1){1.26}else{1.}*if self.has(6){1.35}else{1.};
            self.sweep(V(x,y),power);
            return
        }
        let n=if slot==3{5}else{1};
        for j in 0..n+usize::from(self.has(6)){
            let extra=j==n;
            let to=if extra{second.unwrap_or(v)}else{v}-self.p;
            let offset=if extra&&second.is_none(){0.13}else if !extra&&n==5{(j as f32-2.)*0.148}else{0.};
            let a=to.angle()+offset;
            let height=self.men.iter().find(|m|(m.pos-self.p-to).len()<0.15&&m.wound&4!=0)
                .map_or(28.,|m|28.-19.*ease(0.08,0.4,self.clock-m.since));
            if !extra && slot==6{
                let dir=V::dir(a);
                let end=to.len()*obstruction(self.p,self.p+to,0.).min(1.);
                self.jet=Some((self.p+V(x,y),self.p+dir*end-V(0.,height),self.clock));
            }
            self.rounds.push(Round{slot,height,burst:self.burst,pos:self.p,dir:V::dir(a),muzzle:V(x,y),age:0.,range:to.len().max(1.),
                speed:[810.,670.,925.,632.,855.,760.,1210.,470.,412.][slot],hits:1+self.has(4) as u8+u8::from(slot>=6),prev:RIDER,power:gun.5*if self.has(10){1.42}else{1.}*if self.has(1){1.26}else{1.},hot:false});
        }
    }
    // Each burst owns its animation, even if two land during the same tick
    // or the player switches slots before the projectile arrives.
    fn starburst(&mut self,at:V,b:Round){
        let radius=if self.has(4){92.}else{73.};
        self.flares.push((at,self.clock,radius));
        self.cue(52,0.7,at,1.14);
        let splash=|v:V|{
            let delta=v-at;
            let t=(delta.len()/radius).min(1.);
            Round{dir:if delta.len()>0.01{delta.unit()}else{b.dir},power:b.power*(1.-0.66*t*t),..b}
        };
        if let Some(mut h)=self.hunter.take(){
            if h.dead==0. && (h.pos-at).len()<radius {
                h.struck(self,splash(h.pos),false);
            }
            self.hunter=Some(h);
        }
        for i in 0..self.men.len(){
            let m=self.men[i];
            if m.dead==0. && (m.pos-at).len()<radius && !self.frozen(m.id){
                self.hit_man(i,splash(m.pos),false);
            }
        }
        self.chill=self.chill.max(0.04);
        self.kick=self.kick.max(0.3);
    }
    fn shots(&mut self,dt:f32){
        self.flares.retain(|&(_,t,_)|self.clock-t<0.8);
        let mut rounds=std::mem::take(&mut self.rounds);
        rounds.retain_mut(|b|{
            let limit=GUNS[b.slot].6*if self.has(7){1.25}else{1.};
            let limit=if b.slot==ROCKET{b.range.min(limit)}else{limit};
            let remaining=limit-b.speed*b.age;
            if remaining<=0.{return false}
            let end=b.pos+b.dir*(b.speed*dt).min(remaining);
            let mut d=obstruction(b.pos,end,0.);
            let mut who=None;
            for (i,e) in self.men.iter().enumerate(){
                if e.dead>0.||self.frozen(e.id)||e.id==b.prev{continue}
                let r=ray(b.pos,end,e.pos,13.);
                if r<d{d=r;who=Some(i);}
            }
            if let Some(h)=self.hunter.filter(|h|h.id!=b.prev&&h.dead==0.){
                let t=ray(b.pos,end,h.pos,h.radius());
                if t<d{d=t;who=Some(RIDER);}
            }
            if outage(self.clock)>0.{
                let travel=(end-b.pos)*d.min(1.);
                let u=((b.age*b.speed+travel.len())/b.range).min(1.);
                let at=b.pos+travel+b.muzzle*(1.-u)-V(0.,b.height*u);
                self.glints.push(Glint{at,born:self.clock,radius:if b.slot==ROCKET{76.}else{54.}});
            }
            if b.slot==ROCKET && (d<=1.||remaining<=b.speed*dt){
                self.starburst(b.pos+(end-b.pos)*d.min(1.),*b);
                return false;
            }
            if let Some(i)=who{
                let crit=self.rand()<0.16;
                if i==RIDER{
                    let mut h=self.hunter.take().unwrap();b.prev=h.id;
                    let impact=*b;

                    h.struck(self,impact,crit);self.hunter=Some(h);
                }else{
                    b.prev=self.men[i].id;self.hit_man(i,*b,crit);
                }
                b.hits-=1;
            }else if d<=1.{return false}
            b.pos=end;b.age+=dt;
            b.hits>0&&b.age*b.speed<limit
        });
        self.rounds=rounds;
    }
    fn effects(&mut self,dt:f32){
        self.glints.retain(|g|self.clock-g.born<0.225);
        let now=self.clock;self.piles.retain(|b|now-b.born<16.);
        let mut parts=std::mem::take(&mut self.remains);
        parts.retain_mut(|v|{
            v.age+=dt;
            if v.age>=v.flight&&v.age-dt<v.flight{
                self.stain(v.end,if v.part==8{7.}else{3.});
            }
            v.age<4.7
        });
        self.remains=parts;
        let mut ink=std::mem::take(&mut self.ink);
        ink.retain_mut(|d|{
            d.at=d.at+d.vel*dt;d.z+=d.dz*dt;d.dz-=1170.*dt;
            if d.z<=0.{
                if d.accent {
                    self.stains.push(Mark{at:d.at,size:d.size,t:0.,a:d.vel.angle()});
                    if self.stains.len()>315{self.stains.remove(0);}
                }else{
                    self.stain(d.at,d.size);
                    self.stains.last_mut().unwrap().a=d.vel.angle();
                }
            }
            d.z>0.
        });
        self.ink=ink;
        self.prints.retain_mut(|m|{m.t+=dt;m.t<4.6});
        self.stains.retain_mut(|m|{m.t+=dt;m.t<8.2});
    }
    fn offset(&self)->V{
        let t=self.clock;
        V((t*117.).sin()*5.2+(t*43.).sin()*1.7,(t*94.).cos()*4.1)*self.kick
    }
    fn mount_contact(&self,target:V)->V{
        if !self.pony{return self.p}
        // Use the horse's actual heading, independent of the rider's aim.
        let axis=with(|r|r.f.horse.along());
        let delta=target-self.p;
        let u=(delta.0*axis.0+delta.1*axis.1)/(axis.0*axis.0+axis.1*axis.1);
        self.p+axis*u.clamp(-21.,29.)
    }
    fn walk(&mut self,input:V,dt:f32){
        let speed=if self.pony{184.}else{144.}*if self.slot==6{0.83}else{1.}*if self.has(8){1.18}else{1.};
        self.vel=self.vel+(input.unit()*speed-self.vel)*(1.-(-15.*dt).exp());
        let old=self.p;
        self.p=self.p+self.vel*dt;
        let r=if self.pony{15.}else{12.};
        for _ in 0..5{
            avoid(&mut self.p,9.);
            let Some(h)=self.hunter.filter(|h|h.dead==0.) else{break};
            let offset=self.mount_contact(h.pos)-self.p;
            if !separate(&mut self.p,&mut self.vel,h.pos-offset,h.clearance()+r){break}
        }
        let moved=(self.p-old).len();
        self.stride+=moved/if self.pony{11.}else{7.4};
        if input!=ZERO{self.dir+=stride::turn(self.dir,input.angle())*(dt*16.).min(1.);}
        self.step-=moved;
        if self.step<=0.&&moved>0.01{
            let pos=self.p-V::dir(self.dir).normal()*(self.stride.cos()*4.);
            self.prints.push(Mark{at:pos,t:0.,size:4.,a:self.dir});
            self.step=if self.pony{27.}else{19.};
            self.cue(if self.pony{14}else{4},if self.pony{0.32}else{0.125},pos,1.);
        }
        self.cam=self.cam+(self.p-V(0.,8.)-self.cam)*(dt*7.5).min(1.);
        let (a,b)=grid(self.p);
        if self.grid!=Some((a,b)){
            self.grid=Some((a,b));reset_posts();
            with(|r|for &(pos,radius,_) in &GRAVES{
                if (pos-self.p).len()<1240.{r.f.terrain.solid(pos*UNIT-BOOTS,radius*UNIT)}
            });
            for i in -1..=1{for j in -3..=3{let v=mast_pos(a+i,b+j);post(v.0,v.1);}}
        }
    }
    fn tick(&mut self,input:V){
        if self.state!=PLAY{return}
        let mut dt=range::STEP;
        if self.chill>0.{self.chill-=dt;dt*=0.21;}
        self.clock+=dt;self.crowd-=dt;
        self.dark=if self.night{1.}else{0.12+0.88*graphite::smooth(4.,17.,self.clock)};
        self.hurt=(self.hurt-dt).max(0.);self.kick=(self.kick-3.4*dt).max(0.);
        self.effects(dt);
        if self.down>0.{
            self.down+=dt;self.rounds.clear();self.meadow.toss=None;
            if self.eaten || self.frozen(RIDER){
                if let Some(mut h)=self.hunter.take(){
                    if !self.eaten {h.tick(self,dt);}
                    self.hunter=Some(h);
                }
                if self.down>3.19{self.state=LOST;}
            }else{
                if self.down>=0.64 && self.down-dt<0.64{self.stain(self.p,18.);self.cue(3,0.7,self.p,0.92);}
                if self.down>1.48{self.state=LOST;}
            }
            return;
        }
        let walking=input.len()>0.04;
        self.walk(if walking{input}else{ZERO},dt);
        self.forage(dt,walking);
        self.detonate();
        if self.down>0.{return}
        self.smoulder(dt);
        if self.down>0.{return}
        self.safe=(self.safe-dt).max(0.);self.cool=(self.cool-dt).max(0.);
        if self.load>0.{
            let before=self.fill();
            self.load=(self.load-dt).max(0.);
            if self.slot==ROCKET && before<cast::CATCH && self.fill()>=cast::CATCH {
                self.cue(84,0.84,self.p,1.);
            }
            if self.load==0.{
                self.ammo=self.cap();
                if self.slot!=ROCKET{self.cue(40+self.slot,0.47,self.p,1.);}
            }
        }
        if ((walking && self.ammo*3<=self.cap()*2)||self.ammo==0)&&self.cool<=0.{self.reload();}
        self.timer-=dt;
        let extra=self.reinforcement(dt,walking);
        if self.timer<=0. && (self.issued<self.budget() || extra) && self.men.len()<22{
            self.spawn(extra);
        }
        self.prowl();
        let targets=self.targets();
        let goal=if walking{self.dir}else{targets[0].map_or(self.aim,|v|(v-self.p).angle())};
        let firing=self.slot==7&&!walking&&targets[0].is_some()&&self.load==0.;
        let sweep=if firing{
            let t=self.clock;
            0.208*(7.4*t+0.43*(3.6*t).sin()).sin()+0.052*(13.2*t).cos()
        }else{0.};
        let delta=stride::turn(self.aim,goal+sweep);
        let heavy=self.slot==6;
        self.settle=(self.settle-dt).max(0.);
        let cap=if walking{11.}else if firing{5.8}else if heavy{6.55}else{9.65};
        let rate=if !walking&&targets[0].is_some(){TRANSFER}else{1.};
        let wanted=rate*(delta*if heavy{13.}else{19.}).clamp(-cap,cap);
        self.turn_rate+=(wanted-self.turn_rate)*(1.-(-dt*rate*if heavy{19.}else{26.}).exp());
        self.aim+=(self.turn_rate*dt).clamp(delta.min(0.),delta.max(0.));
        ride(self.p.0,self.p.1,self.aim,dt,self.clock,self.fill(),self.pony,walking,self.safe);
        let sweeping=firing&&self.jet.is_some_and(|(_,_,t)|self.clock-t<0.128);
        if sweeping{
            let root=self.p+with(|r|projected_tip(&r.f));
            self.jet=Some((root,self.p+self.flame_front()-V(0.,28.),self.jet.unwrap().2));
        }
        if let Some(mut h)=self.hunter.take(){
            h.tick(self,dt);
            if h.dead>=1.54 {
                if let Some(mut rem)=with(|r|r.fallen.take()){
                    rem.age=1.54;
                    self.husks.push(rem);self.buried.push(self.clock);
                }
            }else if h.dead<3.1 {self.hunter=Some(h);}
        }
        self.people(dt);
        if self.down>0.{return}
        if self.meadow.sip<=0. && !walking&&self.ammo>0&&self.cool==0.&&self.load==0.&&
            (sweeping||(self.settle==0.&&delta.abs()<if firing{0.26}else{0.19})){
            if let Some(v)=targets[0]{self.shoot(v,targets[1]);}
        }
        self.shots(dt);
        if self.arrival>self.wave&&self.meadow.toss.is_none()&&self.issued>=self.budget()&&!self.men.iter().any(|e|e.dead==0.)&&!self.hunter.is_some_and(|h|h.dead==0.){
            if self.rest==0.{self.cue(10,0.4,self.p,1.)}
            self.rest+=dt;
            if self.rest>0.88 && self.hunter.is_none(){
                if self.wave==WAVES.len(){self.state=WON}
                else if PICKS.contains(&self.wave){self.state=PICK}else{self.next()}
            }
        }
    }
}

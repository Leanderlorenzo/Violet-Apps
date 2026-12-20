// A shared touch layout for the home-screen app and VioletOS.
const START_RIDE:u8=1;
const FREEZE:u8=2;
const LEAVE:u8=3;
const ARMS:u8=4;
const NIGHT:u8=5;
const SOUND:u8=6;
const REFILL:u8=7;
const BACK:u8=8;
const RESUME:u8=9;
const PICK0:u8=10;
const WEAPON0:u8=20;
const INK:u32=0xff0b0b0b;
const WHITE:u32=0xfff6f6f6;
const SILVER:u32=0xffbcbcbc;
fn label(p:&mut Pen,x:f32,y:f32,h:f32,max:f32,line:&str,c:u32){
    p.text(x,y,h,max,line,c,0.,1.31)
}
fn keycap(p:&mut Pen,y:f32,text:&str,down:bool){
    let mut q=p.at(360.,y,if down{0.95}else{1.});
    etching::button(&mut q,518.,102.);
    q.text(0.,1.,41.,380.,text,INK,0.,1.72);
}
impl Trail{
    fn touch(&self,x:f32,y:f32)->u8{
        if y<87. && x>295. {return if self.state==PLAY{FREEZE}else{SOUND}}
        let middle=(x-180.).abs()<143.;
        match self.state{
            TITLE if middle && (y-675.).abs()<40.=>START_RIDE,
            TITLE if (y-564.).abs()<39.=>if x<128.{13}else if x<223.{14}else{15},
            PLAY if (x-180.).abs()<61. && y<84.=>ARMS,
            PLAY if (x-180.).abs()<99. && y>712.=>REFILL,
            PAUSE if middle && (y-330.).abs()<39.=>ARMS,
            PAUSE if middle && (y-611.).abs()<38.=>RESUME,
            PAUSE if middle && (y-695.).abs()<34.=>LEAVE,
            RACK if (185.0..641.0).contains(&y) => WEAPON0+2*((y-185.)/114.) as u8+(x>=180.) as u8,
            RACK if (641.0..712.0).contains(&y) && middle => WEAPON0+8,
            RACK if (y-748.).abs()<34.=>BACK,
            PICK if middle && (207.0..627.0).contains(&y)=>PICK0+((y-207.)/140.) as u8,
            LOST|WON if middle && (y-472.).abs()<42.=>START_RIDE,
            LOST|WON if middle && (y-552.).abs()<35.=>LEAVE,
            _=>0,
        }
    }
    fn command(&mut self,k:u8,seed:u32){
        match k{
            START_RIDE if self.state==WON=>{self.next();self.cue(8,0.61,self.p,1.);}
            START_RIDE if matches!(self.state,TITLE|LOST)=>{
                *self=Self::start(seed,self.night,self.nightmare);
                self.cue(8,0.71,self.p,1.);
            }
            NIGHT|13..=15 if self.state==TITLE=>{
                let x=if k!=NIGHT{k-13}else if self.nightmare{0}else if self.night{2}else{1};
                self.night=x!=0; self.nightmare=x==2; self.cue(8,0.46,self.p,0.84);
            }
            FREEZE|RESUME if self.state==PAUSE=>self.state=PLAY,
            FREEZE if self.state==PLAY=>self.state=PAUSE,
            ARMS if matches!(self.state,PLAY|PAUSE)&&self.down==0.=>{self.back_to=self.state;self.state=RACK;},
            BACK|FREEZE if self.state==RACK=>self.state=self.back_to,
            20..=28 if matches!(self.state,PLAY|RACK) && self.down==0.=>{self.equip((k-WEAPON0) as usize);self.state=PLAY;}
            10..=12 if self.state==PICK=>self.choose((k-PICK0) as usize),
            LEAVE if matches!(self.state,PAUSE|LOST|WON)=>*self=Self{night:self.night,nightmare:self.nightmare,..Default::default()},
            REFILL if self.state==PLAY=>self.reload(),
            _=>()
        }
    }
    fn panel(&self,c:&mut Canvas,pressed:u8,time:f32,best:i32,on:bool){
        if self.state==TITLE{
            cover(time,pressed==START_RIDE);
            COVER.with(|v|c.px.copy_from_slice(&v.borrow().as_ref().unwrap().1.px));
        }else{
            c.px.fill(INK);
            for (i,row) in c.px.chunks_mut(720).enumerate(){
                let v=(12.+9.*(1.-((i as f32-750.)/790.).abs())) as u32;
                row.fill(0xff000000+v*0x010101);
            }
        }
        let mut q=Pen::new(c);let p=&mut q;p.script=true;
        match self.state{
            TITLE=>{
                if best>0{label(p,360.,109.,22.,236.,&format!("BEST WAVE {best}"),SILVER);}
                let selected=if self.nightmare{2}else if self.night{1}else{0};
                for (j,(x,name,width)) in [(164.,"DUSK",135.),(345.,"NIGHT",140.),(548.,"NIGHTMARE",219.)].into_iter().enumerate(){
                    let here=selected==j;
                    label(p,x,1129.,32.,width,name,if here{WHITE}else{SILVER});
                    if here{
                        let dx=width*0.4;
                        p.l(x-dx,1162.,x+dx+4.,1158.,3.6,WHITE);
                        p.l(x-dx-8.,1161.,x+dx-14.,1165.,1.4,WHITE);
                    }
                }
                label(p,360.,1473.,24.,615.,"DRAG TO RUN  /  RELEASE TO FIRE",WHITE);
            }
            PAUSE=>{
                p.etch=1;label(p,360.,305.,100.,508.,"PAUSED",WHITE);p.etch=0;
                label(p,360.,427.,29.,543.,&format!("{} DOWN    /    {} GOLD",self.kills,self.earned),SILVER);
                label(p,360.,565.,27.,366.,GUNS[self.slot].0,SILVER);
                keycap(p,660.,"CHANGE GUN",pressed==ARMS);
                label(p,360.,813.,25.,465.,"PERKS",SILVER);
                if self.perks.is_empty(){label(p,360.,909.,27.,570.,"FIRST CHOICE AFTER THIS FIGHT",WHITE);}
                for (i,&a) in self.perks.iter().enumerate(){
                    label(p,360.,896.+i as f32*57.,33.,509.,BONUSES[a].0,WHITE);
                }
                keycap(p,1222.,"RESUME",pressed==RESUME);
                label(p,360.,1390.,30.,375.,"END RIDE",SILVER);
            }
            RACK=>{
                p.etch=2;label(p,360.,213.,84.,580.,"CHANGE GUN",WHITE);p.etch=0;
                label(p,360.,319.,25.,620.,"TAP TO EQUIP AND RESUME",SILVER);
                for (i,gun) in GUNS.iter().enumerate(){
                    let x=if i==ROCKET{360.}else{192.+336.*(i%2) as f32};
                    let y=464.+228.*(i/2) as f32;
                    let chosen=i==self.slot;
                    label(p,x-132.,y-67.,22.,28.,&format!("{}",i+1),SILVER);
                    let scale=if i==5{0.39}else if pressed==WEAPON0+i as u8{0.46}else{0.52};
                    camp::exhibit(&mut p.at(x,y-21.,scale),book::RACK[i]);
                    label(p,x,y+73.,31.,293.,gun.0,WHITE);
                    label(p,x,y+114.,21.,270.,if chosen{"EQUIPPED"}else{gun.1},if chosen{WHITE}else{SILVER});
                    if chosen{p.l(x-67.,y+143.,x+64.,y+140.,3.,WHITE);}
                }
                label(p,360.,1532.,34.,310.,if self.back_to==PLAY{"RESUME"}else{"BACK"},WHITE);
            }
            PICK=>{
                p.etch=1;label(p,360.,239.,92.,570.,"PICK ONE",WHITE);p.etch=0;
                label(p,360.,337.,25.,520.,"RIDE UPGRADE",SILVER);
                for i in 0..3{
                    let id=self.choice()+i;
                    let (title,copy)=BONUSES[id];
                    let y=548.+i as f32*280.;
                    let held=pressed==PICK0+i as u8;
                    let mut row=p.at(360.,y,if held{0.962}else{1.});
                    let fg=if held{INK}else{WHITE};
                    if held{etching::button(&mut row,610.,199.);}
                    let q=&mut row.at(-210.,0.,1.23);
                    perk_art(q,id,fg);
                    row.text(-109.,-23.,41.,338.,title,fg,-1.,1.61);
                    row.text(-108.,39.,27.,350.,copy,if held{INK}else{SILVER},-1.,1.29);
                    row.stroke("269 -13 285 0 268 15",3.4,fg);
                    row.l(-296.,122.,299.,119.,1.65,0xff525252);
                    row.l(-262.,124.,-114.,123.,1.,0xff303030);
                }
            }
            _=>{
                let clear=self.state==WON;
                p.etch=2;
                label(p,360.,191.,85.,580.,if clear{"DAWN"}else{"FALLEN"},WHITE);
                p.etch=0;
                label(p,360.,286.,27.,570.,&format!("{} DOWN   /   {} GOLD",self.kills,self.earned),SILVER);
                label(p,360.,409.,54.,580.,&format!("YOUR WAVE   {}",self.wave),WHITE);
                label(p,360.,484.,28.,560.,&format!("HIGH SCORE   /   WAVE {}",best.max(30)),SILVER);
                p.l(86.,546.,634.,542.,1.6,SILVER);
                let mut board=[("LEANDER LORENZO",30),("WANDA DOG",27),("YOUR BEST",best)];
                board.sort_by(|a,b|b.1.cmp(&a.1));
                for (i,(name,wave)) in board.into_iter().enumerate(){
                    let y=603.+i as f32*75.;
                    let tone=if name=="YOUR BEST"{WHITE}else{SILVER};
                    label(p,98.,y,23.,40.,&format!("0{}",i+1),SILVER);
                    label(p,298.,y,31.,332.,name,tone);
                    label(p,565.,y,30.,147.,&format!("WAVE {wave}"),tone);
                }
                p.l(86.,817.,634.,819.,1.4,SILVER);
                label(p,360.,1267.,22.,610.,"TWO HOUSE SCORES   /   YOUR BEST ON THIS DEVICE",SILVER);
                keycap(p,944.,if clear{"RIDE ON"}else{"RIDE AGAIN"},pressed==START_RIDE);
                label(p,360.,1104.,33.,370.,"TITLE",WHITE);
            }
        }
        let mut a=p.at(658.,98.,1.);
        a.stroke("-23 -7 -12 -7 1 -18 1 18 -12 7 -23 7 -23 -7",3.5,WHITE);
        a.stroke(if on{"9 -11 Q 19 0 9 11 M 16 -17 Q 32 0 16 17"}else{"10 -7 23 8 M 23 -7 10 8"},3.,WHITE);
    }
}

thread_local!{
    static RUN:RefCell<Trail>=RefCell::new(Trail{night:true,dark:1.,..Default::default()});
    static WINDOW:RefCell<Canvas>=RefCell::new(Canvas::new(720,1600));
    static PACKET:RefCell<Vec<f32>>=RefCell::new(Vec::with_capacity(4096));
}
#[no_mangle]
pub fn point(x:f32,y:f32)->u8{RUN.with(|s|s.borrow().touch(x,y))}
#[no_mangle]
pub fn command(k:u8,seed:u32)->u8{RUN.with(|s|{let mut g=s.borrow_mut();g.command(k,seed);g.state})}
#[no_mangle]
pub fn panel(pressed:u8,time:f32,best:i32,on:bool)->*const u32{
    WINDOW.with(|w|{
        let mut out=w.borrow_mut();
        RUN.with(|s|s.borrow().panel(&mut out,pressed,time,best,on));
        out.px.as_ptr()
    })
}
#[no_mangle]
pub fn advance(x:f32,y:f32,w:f32,steps:u8)->u8{
    RUN.with(|s|{
        let mut g=s.borrow_mut();g.width=w;
        for _ in 0..steps{g.tick(V(x,y));}
        g.state
    })
}
#[no_mangle]
pub fn packet()->*const f32{
    RUN.with(|s|PACKET.with(|buf|{
        let mut g=s.borrow_mut();let mut p=buf.borrow_mut();
        p.clear();
        let v=g.offset();
        p.extend([g.state as f32,g.clock,g.wave as f32,g.p.0,g.p.1,g.cam.0,g.cam.1,g.hp as f32,
            g.hurt,g.down,g.pony as u8 as f32,g.slot as f32,g.ammo as f32,g.shown() as f32,g.cap() as f32,
            g.fill(),g.dark,v.0,v.1,g.earned as f32,g.kills as f32,g.taken as f32,g.issued as f32,
            g.night as u8 as f32,g.eaten as u8 as f32,g.arrival as f32,g.nightmare_active() as u8 as f32,g.rest,g.aim]);
        let mut hide=RIDER;
        if let Some(h)=g.hunter.filter(|h|h.dead<3.1){
            let prey=h.feast.map_or(-3.,|j|if j==RIDER{-1.}else{j as f32});
            if h.age>=0.15{hide=h.feast.unwrap_or(RIDER);}
            p.extend([1.,h.pos.0,h.pos.1,h.kind as f32,h.life/h.max,h.dead,prey,h.age,h.wind,h.burn.left,h.full.max(0.),h.rage]);
            // Projected spine anchor for the actor snapshot.
            let centre=with(|r|{
                let f=&r.f;
                let e=&f.foes[h.id];
                let b=feeding_pose(e,f);
                let at=stride::foot_origin(e);
                let lift=b.hip*0.54+b.chest*0.46;
                (at+lift.project((at-f.camera)*0.000073)*e.scale())*(1./UNIT)
            });
            p.extend([centre.0,centre.1]);
        }else{p.push(0.);}
        p.push(g.husks.len() as f32);
        for (h,born) in g.husks.iter().zip(&g.buried){p.extend([h.at.0/UNIT,h.at.1/UNIT,*born]);}
        p.push(g.piles.len() as f32);
        for b in &g.piles{p.extend([b.at.0,b.at.1,b.born,b.charred as u8 as f32]);}
        p.push(g.men.len() as f32);
        for e in &g.men{p.extend([e.id as f32,e.role as f32,e.pos.0,e.pos.1,e.dead,(e.id==hide) as u8 as f32,e.wound as f32,e.strikes as f32,g.clock-e.since,e.burn.left]);}
        p.push(g.remains.len() as f32);
        for v in &g.remains{
            p.extend([v.part as f32,v.role as f32,v.age,v.flight,v.start.0,v.start.1,v.end.0,v.end.1,v.angle,v.spin,v.bend]);
        }
        p.push(g.rounds.len() as f32);
        for b in &g.rounds{p.extend([b.pos.0,b.pos.1,b.dir.0,b.dir.1,b.muzzle.0,b.muzzle.1,b.age,b.range,b.speed,b.hot as u8 as f32,b.height,b.slot as f32,b.burst as f32]);}
        if let Some((a,b,t))=g.jet.filter(|(_,_,t)|g.clock-t<(if g.slot==7{0.79}else{0.24})&&g.down==0.){
            p.extend([1.,a.0,a.1,b.0,b.1,g.clock-t]);
        }else{p.push(0.);}
        for list in [&g.stains,&g.prints]{
            p.push(list.len() as f32);
            for m in list{p.extend([m.at.0,m.at.1,m.size,m.t,m.a]);}
        }
        p.push(g.ink.len() as f32);
        for d in &g.ink{p.extend([d.at.0,d.at.1,d.z,d.vel.0,d.vel.1,d.dz,d.size]);}
        g.fireline.pack(&mut p,g.cam);
        g.meadow.pack(&mut p,g.clock);
        p.push(g.flares.len() as f32);
        for &(v,t,radius) in &g.flares {p.extend([v.0,v.1,g.clock-t,radius]);}
        p.push(g.sounds.len() as f32);
        for Note(n,v,pan,rate) in g.sounds.drain(..){p.extend([n as f32,v,pan,rate]);}
        p.push(g.flock.len() as f32);
        for (v,u) in g.flock.drain(..){p.extend([v.0,v.1,u.0,u.1]);}
        p.as_ptr()
    }))
}


// Draw a small pictogram alongside each upgrade, with the same ink as
// the field guide. The click target covers the whole row, including the art.
fn perk_art(p:&mut Pen,id:usize,c:u32){
    p.cel=2;
    match id {
        0=>{
            p.stroke("31 -13 C 16 -51 -39 -36 -35 5 Q -33 32 -5 37 Q 21 38 33 16",5.2,c);
            p.solid("9 -16 34 -5 36 -34 30 -19 Z",c);
            p.stroke("-10 19 -9 -8 Q -3 -25 2 -21 Q 11 -14 9 -6 9 19 -10 19 M -8 11 10 10 M -8 -6 9 -7",3.4,c)
        }
        1|10=>{
            p.solid("-43 3 -16 -7 -29 -30 -6 -17 6 -46 10 -17 36 -31 21 -6 44 4 17 10 25 36 4 21 -12 44 -14 15 -38 28 -23 10 Z",c);
            let k=if c==INK{WHITE}else{INK};
            if id==1{p.stroke("-10 2 10 1 M 0 -9 0 12",5.,k)}
            else{p.solid("5 -18 -12 3 -2 3 -7 22 14 -5 3 -4 Z",k)}
        }
        2=>{
            p.stroke("-35 29 Q -16 10 -19 -8 -30 -39 -12 -27 -2 -42 4 -27 Q 21 -20 23 -6 38 12 Q 37 29 23 25 8 13 Q 2 33 -18 37 M 0 -26 Q -32 -17 -35 15 M -9 37 4 27",4.,c);
            p.dot(8.,-9.,3.7,c);p.dot(30.,13.,2.6,c)
        }
        3=>p.solid("-31 0 7 -43 -2 -11 31 -18 -10 42 -4 5 Z",c),
        4=>p.stroke("-42 1 42 0 M 24 -12 42 0 24 11 M -15 -34 -16 29 M 6 -34 4 34",5.,c),
        5|9=>{
            p.stroke("0 31 C -79 -24 -17 -52 1 -18 C 17 -54 74 -23 0 31 Z",4.6,c);
            if id==5 {p.stroke("-10 -2 11 -2 M 0 -12 0 9",4.7,c)}
            else{p.stroke("-23 -44 -30 -52 M -5 -41 -5 -57 M 18 -41 30 -54",3.7,c)}
        }
        6=>p.stroke("-37 26 20 -32 M 0 -32 21 -33 21 -13 M -5 32 37 -8 15 -9 M 37 -8 36 11",5.,c),
        7=>{
            p.ring(0.,0.,30.,3.8,c);p.dot(0.,0.,4.,c);
            p.stroke("-43 1 -16 0 M 44 -1 15 0 M 0 41 0 17 M 1 -43 1 -16",4.,c)
        }
        8=>p.stroke("-15 -24 9 -31 4 3 Q 17 13 29 9 Q 42 7 40 22 5 28 -26 24 -25 9 -15 4 -15 -24 M -28 17 39 17 M -44 -15 -22 -16 M -39 -3 -28 -4",4.,c),
        _=>for j in -1..=1{
            let mut bullet=p.pose(j as f32*23.,(j*j) as f32*11.,1.,1.,0.12);
            bullet.stroke("-8 22 -9 -13 Q -7 -23 0 -32 Q 9 -26 8 -13 8 22 -8 22 M -8 -11 9 -12 M -8 15 8 15",3.7,c)
        }
    }
}

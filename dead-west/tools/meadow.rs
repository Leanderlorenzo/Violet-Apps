// Pickups are tucked between neighbouring planted rows, independent of the spawn stream.
// Re-entering the same clearing never rerolls its contents during a ride.
#[derive(Clone,Copy)]
struct Find{cell:(i32,i32),at:V,kind:u8}
#[derive(Clone,Copy)]
struct Toss{from:V,to:V,born:f32,flight:f32}
#[derive(Default)]
struct Meadow{
    salt:u32,region:Option<(i32,i32)>,patches:Vec<Find>,
    picked:std::collections::HashSet<(i32,i32)>,
    armed:bool,rush:f32,haze:f32,last:u8,notice:f32,sip:f32,healed:f32,
    toss:Option<Toss>,blast:Option<(V,f32)>
}
const BLAST_SIZE:f32=114.;
impl Meadow{
    fn patch(&self,i:i32,j:i32)->Option<Find>{
        let cell=(i,j);
        if self.picked.contains(&cell){return None}
        let mut h=self.salt ^ (i as u32).wrapping_mul(374761393) ^ (j as u32).wrapping_mul(668265263);
        h=(h^(h>>16)).wrapping_mul(0x7feb352d);
        h=(h^(h>>15)).wrapping_mul(0x846ca68b);
        h^=h>>16;
        if h%5==0 && i!=0{return None}
        let rows=field_rows(i,j);
        // Look for two neighbouring rows with enough planted ground on both sides.
        let start=((h>>8)%9) as usize;
        let mut at=None;
        for offset in 0..9{
            let row=(start+offset)%9;
            let [x,y,w]=rows[row];
            let [a,b,v]=rows[row+1];
            if w==0.||v==0.{continue}
            let lo=x.max(a)+26.;
            let hi=(x+w*115.).min(a+v*115.)-22.;
            if hi<=lo{continue}
            let p=V(lo+(hi-lo)*((h>>16)&255) as f32/255.,(y+b)*0.5+3.);
            if (near_post(p)-p).len()>35.{at=Some(p);break}
        }
        let at=at?;
        let k=if i==0{(self.salt%3) as i32+j}else{(h>>24) as i32};
        Some(Find{cell,at,kind:1+k.rem_euclid(3) as u8})
    }
    fn scan(&mut self,p:V){
        let a=(p.0/536.).round() as i32;
        let b=(p.1/284.).round() as i32;
        if self.region==Some((a,b)){return}
        self.region=Some((a,b));self.patches.clear();
        for i in a-2..=a+2{for j in b-2..=b+2{
            if let Some(f)=self.patch(i,j){self.patches.push(f)}
        }}
    }
    fn pack(&self,out:&mut Vec<f32>,t:f32){
        out.extend([self.armed as u8 as f32,self.rush,self.haze,self.last as f32,self.notice,BLAST_SIZE,self.sip,self.healed]);
        out.push(self.patches.len() as f32);
        for f in &self.patches{out.extend([f.at.0,f.at.1,f.kind as f32]);}
        if let Some(a)=self.toss{out.extend([1.,a.from.0,a.from.1,a.to.0,a.to.1,((t-a.born)/a.flight).min(1.),(t-a.born-a.flight).max(0.)]);}
        else{out.push(0.)}
        if let Some((p,start))=self.blast{out.extend([1.,p.0,p.1,t-start]);}else{out.push(0.)}
    }
}
impl Trail{
    fn forage(&mut self,dt:f32,walking:bool){
        let m=&mut self.meadow;
        m.scan(self.p);
        m.healed=(m.healed-dt).max(0.);
        let before=m.sip;
        m.sip=(m.sip-dt).max(0.);
        let gulp=before>0.43 && m.sip<=0.43;
        m.rush=(m.rush-dt).max(0.);
        m.haze=(m.haze-dt).max(0.);
        m.notice=(m.notice-dt).max(0.);
        if m.blast.is_some_and(|(_,t)|self.clock-t>0.87){m.blast=None}
        if gulp{
            if self.hp<5{self.hp+=1;m.healed=0.88;}
            m.haze=5.;
            self.cue(53,0.58,self.p,1.);
            return
        }
        if !walking||m.sip>0.{return}
        let Some(i)=m.patches.iter().position(|f|
            (f.at-self.p).len()<=if self.pony{20.}else{17.}
            && !(f.kind==1 && (m.armed||m.toss.is_some()))
        )else{return};
        let f=m.patches.swap_remove(i);
        m.picked.insert(f.cell);
        m.last=f.kind;m.notice=1.66;
        match f.kind{
            1=>m.armed=true,
            2=>{m.rush=8.;self.load=0.;self.ammo=self.cap();},
            _=>m.sip=1.08,
        }
        self.cue(47+f.kind as usize,0.6,f.at,1.);
    }
    fn throw_find(&mut self,target:V){
        if !self.meadow.armed{return}
        self.meadow.armed=false;
        self.meadow.toss=Some(Toss{from:self.p-V(0.,if self.pony{48.}else{28.}),
            to:target,born:self.clock,flight:0.24+(target-self.p).len()*0.00075});
        if self.meadow.last==1{self.meadow.notice=0.;}
        self.cue(51,0.66,self.p,1.);
    }
    fn detonate(&mut self){
        let Some(arc)=self.meadow.toss else{return};
        let rest=self.clock-arc.born-arc.flight;
        if rest<2.{return}
        let at=arc.to;
        self.meadow.toss=None;
        self.meadow.blast=Some((at,self.clock));
        self.cue(52,0.84,at,1.);
        // Resolve a grab first. A hunter can remove its prey from the list.
        if let Some(mut h)=self.hunter.take(){
            if h.dead==0. && (h.pos-at).len()<=BLAST_SIZE{
                let away=h.pos-at;
                let dir=if away.len()>0.01{away.unit()}else{V::dir(self.aim)};
                let hit=Round{dir,power:h.life,..Default::default()};
                h.struck(self,hit,false);
            }
            self.hunter=Some(h);
        }
        for i in 0..self.men.len(){
            let m=self.men[i];
            let delta=m.pos-at;
            if m.dead>0. || delta.len()>BLAST_SIZE {continue}
            if let Some(h)=self.hunter.as_mut().filter(|h|h.feast==Some(m.id)){
                h.feast=None;h.wait=0.66;
                with(|r|r.f.meal=None);
            }
            let away=if delta.len()<1.{V::dir(self.aim)}else{delta.unit()};
            for part in [1,2,4,8]{
                if m.wound&part!=0{continue}
                let angle=away.angle()+match part{1=>-1.12,2=>1.23,4=>2.64,_=>0.};
                sever(m.id,m.pos,V::dir(angle),part,&mut self.remains)
            }
            let land=strike(m.id,away.angle(),true,0.);
            let e=&mut self.men[i];
            e.land=land;e.hp=0.;e.dead=0.001;e.wound=15;
            self.earned+=1;self.kills+=1;
            self.spray(m.pos,away.angle(),14,true);
        }
        // Use the same footprint as the rest of the cast, with regular player hurt rules.
        let away=self.p-at;
        if away.len()<=BLAST_SIZE{
            self.damage(if away.len()>0.01{away.unit()}else{V(0.,1.)},false);
        }
        self.stain(at,23.);
        self.chill=self.chill.max(0.065);
        self.kick=self.kick.max(0.46);
    }
}

// Small cutouts for the quick-switch buttons. Uses the same drawings as the rack.
#[no_mangle]
pub fn quick_art(slot:usize)->*const u32{
    with(|r|r.people.capture(ZERO,|p|{
        let scale=if slot==5{0.53}else{0.63};
        camp::exhibit(&mut p.at(0.,0.,scale),book::RACK[slot]);
    }))
}

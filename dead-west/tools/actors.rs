
// Browser bridge. The original actor code stays in the Outlands modules.
// One WebAssembly instance owns one ride. Browser coordinates are boot contacts.
use crate::{range::{Fight,V,ZERO,ZOOM}, graphite::P, plant::BOOTS, ink::Pen};
use std::cell::RefCell;
use violet::Canvas;
const UNIT:f32=2./ZOOM;
fn foot(x:f32,y:f32)->V { V(x,y)*UNIT }
// Extra headroom for extended hunters. Keep 269px below the feet.
fn hunter_sheet() -> Sheet { Sheet::new(664, 928, 659.) }
struct Sheet { black:Canvas, anchor:V }
impl Sheet {
    fn new(w:usize,h:usize,base:f32)->Self {
        Self{black:Canvas::new(w,h),anchor:V(w as f32/2.,base)}
    }
    // Rasterize once in premultiplied ink, unpremultiply just the covered pixels.
    fn capture(&mut self, at:V, draw:impl FnOnce(&mut Pen)) -> *const u32 {
        self.capture_ink(at,None,draw)
    }
    fn capture_ink(&mut self, at:V, mut eyes:Option<&mut Vec<u32>>, draw:impl FnOnce(&mut Pen)) -> *const u32 {
        let v=self.anchor-at*ZOOM;
        self.black.px.fill(0);
        draw(&mut Pen::new(&mut self.black).at(v.0,v.1,ZOOM));
        for (index,col) in self.black.px.iter_mut().enumerate() {
            let b=*col;
            if b==0{continue}
            // Graphite's LAMP ink, before conversion to grayscale. Only
            // visible eye pixels survive the rig's own depth and blink tests.
            if b==0xfffffae5 {
                if let Some(mask)=eyes.as_mut(){mask.push(index as u32);}
            }
            let alpha=b>>24;
            if alpha==0{*col=0;continue}
            let channel=|shift:u32| ((((b>>shift)&255)*255+alpha/2)/alpha).min(255);
            let (r,g,b)=(channel(16),channel(8),channel(0));
            let l=(r+2*g+b)>>2;
            *col=if r>g+38 {r|(g<<8)|(b<<16)|(alpha<<24)}
                else{l*0x10101|(alpha<<24)};
        }
        self.black.px.as_ptr()
    }
}
struct Ride {
    f:Fight,
    eyes:Vec<u32>,beast:Option<Sheet>, fallen:Option<fall::Fall>, people:Sheet, kid:Sheet, row:Sheet, mast:Sheet, tile:Canvas,
    result:[f32;6],
    falls:Vec<Option<(tread::Figure,P,bool)>>,
}
thread_local!{ static RIDE:RefCell<Option<Ride>>=const {RefCell::new(None)}; }
fn with<T>(call:impl FnOnce(&mut Ride)->T)->T{
    RIDE.with(|v| call(v.borrow_mut().as_mut().unwrap()))
}
#[no_mangle]
pub fn begin(seed:u32){
    let mut ticket=book::Save::default().fresh(seed);
    ticket.gun=book::RACK[0];
    let mut f=Fight::new(ticket);
    f.hero=ZERO-BOOTS;
    f.camera=f.hero;
    f.flash_age=9.;
    f.ground=1;
    f.aim=V::dir(0.25);
    f.boots.step(ZERO,range::STEP);
    RIDE.with(|v|*v.borrow_mut()=Some(Ride{
        f, eyes:Vec::new(), beast:None, fallen:None, people:Sheet::new(272,288,171.),kid:Sheet::new(432,404,261.),
        row:Sheet::new(392,208,179.), mast:Sheet::new(208,448,412.),
        tile:Canvas::new(384,384),result:[0.;6], falls:vec![],
    }));
}
#[no_mangle]
pub fn reset_posts(){with(|r|r.f.terrain.reset_posts())}
#[no_mangle]
pub fn post(x:f32,y:f32){with(|r|r.f.terrain.post(foot(x,y)-BOOTS))}
#[no_mangle]
pub fn enter(x:f32,y:f32,role:u8)->usize {
    with(|r|{
        let f=&mut r.f;
        f.turned(role);
        let i=f.foes.len()-1;
        let e=&mut f.foes[i];
        e.p=foot(x,y)-BOOTS;
        e.dir=(f.hero-e.p).unit();
        e.side=e.dir.side();
        e.soles.advance(e.p+BOOTS,range::STEP,role,e.id,e.dir);
        r.falls.push(None);
        i
    })
}
#[no_mangle]
pub fn ride(x:f32,y:f32,angle:f32,dt:f32,t:f32,spin:f32,mounted:bool,walking:bool,safe:f32){
    with(|r|{
        let f=&mut r.f;
        let at=foot(x,y);
        let delta=at-BOOTS-f.hero;
        f.time=t; f.velocity=delta*(1./dt); f.hero=at-BOOTS; f.camera=f.hero;
        f.aim=V::dir(angle); f.grip=f.hand();
        f.run=(f.run+if walking {14.*dt} else {-19.*dt}).clamp(0.,1.);
        f.gait+=delta.len()*0.081;
        f.safe=safe; f.t.hp=5;
        f.recoil=(f.recoil-6.9*dt).max(0.);
        f.hurt=(f.hurt-1.88*dt).max(0.);
        f.reload=if spin>0. {(1.-spin)*f.g.reload}else{0.};
        f.flash_age+=dt;
        f.acting.advance(dt,f.aim.1);
        let close=f.foes.iter().any(|e|e.outlaw==0&&e.hp>0.&&(e.p-f.hero).len()<136.*UNIT);
        f.acting.dread=(f.acting.dread+if close{dt*4.5}else{-dt*1.8}).clamp(0.,1.);
        f.acting.sprint=f.run;
        f.boots.step(at,dt);
        if mounted {
            if !f.horse.mounted { f.horse=horse::Horse::new(at); f.horse.mounted=true; }
            f.horse.high=(f.horse.high+dt*3.9).min(1.);
            f.horse.advance(at,dt,&mut f.cues,false);
        } else {f.horse.high=0.; f.horse.mounted=false;}
        f.traces.clear(); f.cues.clear(); f.fx.clear();
        f.boot_wait=(f.boot_wait-dt).max(0.);
    })
}
fn projected_tip(f:&Fight)->V{
        let side=f.hand();
        let v=f.aim;
        let a=v.1.atan2(v.0*side);
        let (x,y)=cast::grasp(f.t.gun,a);
        let (sx,sy)=cast::socket(f.t.gun,a);
        let lift=if f.horse.aboard(){f.horse.rider_offset()}else{ZERO};
        let chest=if f.t.gun==17&&!f.horse.aboard(){V(side*4.65,3.1)}else{ZERO};
        (lift-BOOTS+(chest+V(side*(x+1.),y-16.)+v*(sx+3.)+v.normal()*(side*(sy-3.)))*boots::SIZE)*(1.11/UNIT)
}
#[no_mangle]
pub fn fire(gap:f32)->*const f32{
    with(|r|{
        let f=&mut r.f;
        f.fired+=1;
        f.acting.weapon=f.t.gun;
        f.acting.fire(f.rider,gap);
        f.acting.offhand=f.fired%2==0;
        f.recoil=1.; f.flash_age=0.;
        let tip=projected_tip(f);
        r.result[0]=tip.0; r.result[1]=tip.1;
        r.result.as_ptr()
    })
}
#[no_mangle]
pub fn chase(i:usize,x:f32,y:f32,dt:f32,pace:f32)->*const f32{
    with(|r|{
        let f=&mut r.f;
        let mut e=f.foes[i];
        e.p=foot(x,y)-BOOTS;
        e.hit=(e.hit-dt*2.65).max(0.);
        e.flare=(e.flare-dt).max(0.);
        e.stagger=(e.stagger-dt).max(0.);
        let wind=e.wind;
        let hp=f.t.hp;
        let n=f.traces.len();
        let step=if e.stagger>0.{dt*0.25}else{dt};
        f.shamble(&mut e,dt,step,pace);
        f.foes[i]=e;
        let to=(e.p+BOOTS)*(1./UNIT);
        r.result=[to.0,to.1, e.dir.angle(), (wind==0. && e.wind>0.) as u8 as f32,
                  (f.t.hp<hp) as u8 as f32,(n<f.traces.len()) as u8 as f32];
        r.result.as_ptr()
    })
}
#[no_mangle]
pub fn strike(i:usize,a:f32,crit:bool,life:f32)->f32{
    with(|r|{
        let e=&mut r.f.foes[i];
        if life<=0. {
            let fig=tread::Figure::live(e,r.f.time);
            let mut push=P::ground(V::dir(a)).unit();
            if push.0.abs()<0.4 {
                push=(push+P(if e.id%2==0{-0.51}else{0.51},0.,0.)).unit();
            }
            r.falls[i]=Some((fig,push,crit));
            e.outlaw=0; // Ignore the grounded pose in shamble separation.
            e.hp=0.;
            return fig.contact();
        }
        e.hp=e.max*life;
        e.flare=if crit{0.226}else{0.153};
        e.hit=1.;
        e.critical=crit;
        e.stagger=0.14;
        0.
    })
}
#[no_mangle]
pub fn eye_count()->usize {with(|r|r.eyes.len())}
#[no_mangle]
pub fn eye_pixels()->*const u32 {with(|r|r.eyes.as_ptr())}
#[no_mangle]
pub fn frame(i:i32,age:f32)->*const u32 {
    with(|r|{
        let f=&mut r.f;
        if i<=-10{
            // The two tracks in the prairie use settled poses from the same
            // skeleton as the living cast, without affecting the spawn pool.
            return r.people.capture(ZERO,|p|{
                if i<=-20 {
                    let mut q=p.at(0.,0.,boots::SIZE);
                    revenant::face(&mut q,(-i-20) as u8,0.41,0.,1.);
                }else{
                    let a=tread::Figure{role:if i== -10{6}else{5},side:1.,id:if i== -10{77}else{35},
                        hip:P(0.,0.,43.),chest:P(0.,0.,77.),head:P(0.,0.,94.),
                        knee:[P(-7.,3.,26.),P(10.,2.,22.)],ankle:[P(-20.,5.,0.),P(17.,-6.,0.)],
                        tilt:0.07,clock:3.,jaw:0.5,wound:if i== -10{2}else{4},..Default::default()};
                    let push=if i== -10{P(-0.91,0.41,0.)}else{P(0.69,-0.72,0.)};
                    let pos=V(-23.*push.0,0.);
                    a.fall(2.,push).shadow(p,pos,f.ground,0.);
                    a.paint(p,pos,Some((2.,push,false)),0.);
                }
            })
        }
        if i == -2 {
            let e=f.foes.iter().rev().find(|e|e.outlaw==0 && e.k>1).unwrap();
            let pos=stride::foot_origin(e);
            let sheet=r.beast.get_or_insert_with(hunter_sheet);
            let heat=RUN.with(|s|s.borrow().hunter.map_or(0.,|h|h.burn.left));
            r.eyes.clear();
            let mask=if age==0. && outage(f.time)>0.{Some(&mut r.eyes)}else{None};
            return sheet.capture_ink(pos,mask,|p|monster_art(p,f,e,r.fallen,age,heat));
        }
        if i<0 {
            f.dead=age;
            return r.kid.capture(f.hero+BOOTS,|p|{
                if f.horse.aboard(){f.horse.paint(p,f.time);}

                if age>0. {boots::down(p,f)}else{
                    let (sip,rush)=RUN.with(|s|{let g=s.borrow();(g.meadow.sip,g.meadow.rush)});
                    action::trail_hero(p,f,sip,rush)
                }
            });
        }
        let e=&f.foes[i as usize];
        let at=e.p+BOOTS;
        if let Some((a,push,crit))=r.falls[i as usize] {
            let fallen=a.fall(age,push);
            let burned=RUN.with(|g|g.borrow().men.iter().any(|m|m.id==i as usize&&m.burn.left>0.));
            r.people.capture(at,|p|{
                fallen.shadow(p,at,f.ground,0.);
                a.paint(p,at,Some((age,push,crit)),0.);
                if burned{coal_body(p,at,&fallen,age);}
            })
        }else{
            let a=tread::Figure::live(e,f.time);
            r.people.capture(at,|p|{

                posse::draw(p,e,&a);
            })
        }
    })
}


// Keep the title plate separate from the live charcoal and the Kid.
thread_local! {static COVER:RefCell<Option<(Canvas,Canvas)>>=const {RefCell::new(None)};}
#[no_mangle]
pub fn cover(time:f32,down:bool)->*const u32{
    COVER.with(|slot|{
        let mut state=slot.borrow_mut();
        let (bg,out)=state.get_or_insert_with(||{
            let mut c=Canvas::new(720,1600);
            dusk::plate(&mut c,0);


            (c,Canvas::new(720,1600))
        });
        out.px.copy_from_slice(&bg.px);
        let mut q=Pen::new(out);
        q.script=true; q.etch=2;
        for n in [0.,1.] {
            cinder::title(&mut q,360.+1.6*n,230.-0.5*n,580.,101.,"HIGH MOON",etching::PAPER,0.22*n);
        }
        dusk::still(&mut q,time);
        let mut b=q.at(360.,1350.,if down{0.955}else{1.});
        etching::button(&mut b,570.,116.);
        cinder::title(&mut b,0.,0.,325.,52.,"RIDE OUT",etching::BLACK,0.);
        for v in out.px.iter_mut() {
            let l=(((*v>>16)&255)+2*((*v>>8)&255)+(*v&255))>>2;
            *v=0xff000000 | l*0x10101;
        }
        out.px.as_ptr()
    })
}

#[no_mangle]
pub fn dirt_tile(i:i32,j:i32)->*const u32 {
    with(|r|{
        let ox=i*384;
        let oy=j*384;
        let dread=RUN.with(|s|s.borrow().nightmare_active());
        let seed=r.f.t.seed^31337;
        let c=&mut r.tile;
        land::tone(c,r.f.ground,ox,oy,seed);
        let mut p=Pen::new(c);
        land::relief(&mut p.at(-ox as f32,-oy as f32,1.),r.f.ground,ox,oy,seed);
        for v in c.px.iter_mut(){
            let l=(((*v>>16)&255)+2*((*v>>8)&255)+(*v&255))>>2;
            // Silver ink from the Outlands night grade. Keep the relief.
            let l=if l<90{l}else if dread{(233+(l as i32-168)).clamp(0,255) as u32}else{(193+(l as i32-168)*89/100).clamp(0,247) as u32};
            *v=0xff000000|l*0x10101+if dread{0}else{0x040000};
        }
        c.px.as_ptr()
    })
}
#[no_mangle]
pub fn corn(x:f32,y:f32,seed:u32,age:f32,origin:f32,wide:f32)->*const u32 {
    with(|r|{
        let a=foot(x,y);
        let f=&r.f;
        r.row.capture(a+V(147.,0.),|p|homestead::wild::fire_row(p,f,a,1.,seed,age,origin,wide/UNIT))
    })
}
#[no_mangle]
pub fn mast(x:f32,y:f32,height:f32,bend:f32)->*const u32 {
    with(|r|{
        let at=foot(x,y);
        r.mast.capture(at,|p|homestead::standing(p,at,r.f.camera,height,bend))
    })
}

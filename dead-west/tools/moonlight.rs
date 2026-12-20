// Sample the original game’s light field at the same 8-device-pixel pitch.
// Align samples to the prairie. Camera motion doesn't slide the brush grain.
use graphite::smooth as ease;
thread_local! { static LIGHT_MAP:RefCell<Vec<u32>>=const{RefCell::new(Vec::new())}; }
// The whole line cuts out for five seconds. Keep this on the simulation
// clock so the blackout and afterimages freeze with the pause menu.
#[no_mangle]
pub fn outage(time:f32)->f32{
    let t=time%32.;
    ease(7.68,8.,t)*(1.-ease(13.,13.68,t))
}

// A short exposure on the ground, registered to the same projected position
// as exposure.js. Preserve the last marks even if a shot ends between frames.
struct Glint { at:V, born:f32, radius:f32 }
impl Glint {
    fn reveal(&self, map:&mut [u32], origin:V, nx:usize, pitch:f32, now:f32, dim:f32){
        let age=now-self.born;
        let strength=dim*(1.-ease(0.,0.225,age));
        if strength<=0. {return}
        let r=self.radius*(1.+age*0.86);
        let V(x,y)=(self.at-origin)*(1./pitch);
        let reach=r/pitch;
        let end_x=((x+reach+1.) as usize).min(nx);
        let end_y=((y+reach+1.) as usize).min(map.len()/nx);
        for j in (y-reach) as usize..end_y{
            let v=(j as f32-y)/reach;
            for i in (x-reach) as usize..end_x{
                let u=(i as f32-x)/reach;
                let q=1.-u*u-v*v;
                if q<=0. {continue}
                // Strongest exposure wins. Overlapping trails never bleach
                // the paper, even under continuous fire.
                let limit=(255.-204.*strength*q*q) as u32;
                let pixel=&mut map[j*nx+i];
                if *pixel>>24>limit {*pixel=(*pixel&0xffffff)|(limit<<24);}
            }
        }
    }
}

// One clock for the bulb, its halo and the light hitting the ground.
// The pole coordinates also fix the phase when it leaves and re-enters view.
#[no_mangle]
pub fn lamp_power(i:i32,j:i32,time:f32)->f32{
    let n=(i as u32).wrapping_mul(0x9e3779b9)^(j as u32).wrapping_mul(0x85ebca6b);
    let period=14.7+((n>>8)&63) as f32*0.13;
    let t=(time+period-5.2+(n&255) as f32*period/256.)%period;
    let end=1.45+((n>>16)&15) as f32*0.07;
    let live=1.-ease(period-0.16,period,t);
    let jitter=(0.95+0.03*(17.3*t).sin()+0.02*(31.4*t).cos()).min(1.);
    let dip=|center:f32,width:f32|1.-ease(0.,width,(t-center).abs());
    (1.-outage(time))*live*ease(end,end+0.34,t)*jitter*(1.-0.8*dip(period-0.66,0.21)-0.57*dip(period-0.31,0.12)
        -0.62*dip(end+0.51,0.13)-0.52*dip(period*0.53,0.16))
}
#[no_mangle]
pub fn lightmap(x0:f32,y0:f32,nx:usize,ny:usize,spacing:f32)->*const u32{
    RUN.with(|game|LIGHT_MAP.with(|l|{
        let s=game.borrow();
        let mut out=l.borrow_mut();
        out.resize(nx*ny,0);
        let source=s.p+V(0.,-16.)+s.vel*0.081;
        let dread=s.dread();
        let dim=outage(s.clock);
        let sky=s.dark+(1.-s.dark)*dim;
        let darkness=sky*ease(0.08,0.56,sky);
        let radius=(148.-31.*dread+(1.-sky)*246.)*(1.-0.59*dim);
        let ambient=(0.105-0.035*dread)*(1.-0.93*dim);
        let hot=s.p+V::dir(s.aim)*54.-V(0.,24.);
        let flash=with(|r|1.-ease(0.01,0.164,r.f.flash_age));
        let mut lamps=Vec::with_capacity(10);
        let (u,v)=grid(s.cam);
        for i in u-1..=u+1{for j in v-2..=v+2{
            let p=mast_pos(i,j)+V(23.,0.);
            if (p.0-s.cam.0).abs()<s.width*0.5+164. {
                let power=lamp_power(i,j,s.clock);
                if power>0. {
                    lamps.push((p,151.-39.*dread,power*(0.76-0.26*dread)));
                    lamps.push((p-V(0.,90.),84.,power*(0.48-0.18*dread)));
                }
            }
        }}
        for &(p,_,kind) in &GRAVES{
            if kind==3 && (p-s.cam).len()<615.{lamps.push((p+V(18.,-4.),80.,0.47+0.05*(s.clock*3.4).sin()));}
        }
        // Cluster burning stalks by row instead of lighting each particle.
        for r in &s.fireline.smoke{
            let a=s.clock-r.start;
            if a>=0. && a<3.1 && (r.x-s.cam.0).abs()<s.width*0.5+195.{
                let k=ease(0.,0.26,a)*(1.-ease(1.65,3.1,a));
                lamps.push((V(r.origin,r.y-18.),100.,k*(0.51+0.06*(a*18.).sin())));
            }
        }
        for m in s.men.iter().filter(|e|e.burn.left>0.&&e.dead==0.){
            let power=(m.burn.left*1.6).min(1.);
            lamps.push((m.pos-V(0.,21.),71.,power*(0.55+0.04*(s.clock*15.).sin())));
        }
        if let Some(h)=s.hunter.filter(|h|h.burn.left>0.){
            let heat=(h.burn.left*1.8).min(1.)*(1.-ease(0.08,0.83,h.dead));
            lamps.push((h.pos-V(0.,h.radius()*1.38),105.+h.radius(),heat*(0.7+0.07*(s.clock*14.).sin())));
        }
        if let Some((from,to,stamp))=s.jet.filter(|(_,_,t)|s.slot==7&&s.clock-t<0.42){
            let fire=1.-ease(0.11,0.42,s.clock-stamp);
            lamps.push((to,88.,0.87*fire));
            if dim>0.{
                for j in 1..=4{
                    let p=from+(to-from)*(j as f32*0.2);
                    lamps.push((p,66.,0.64*fire*dim));
                }
            }
        }
        for y in 0..ny{
            let py=y0+y as f32*spacing;
            for x in 0..nx{
                let v=V(x0+x as f32*spacing,py);
                let d=(v-source)*(1./radius);
                // Where moonlight catches bare paper, several dilute washes overlap.
                // Anchor the tooth to the prairie, so a passing lamp can break the edge.
                let bank=land::value(v.0/135.,v.1/68.,37);
                let tufts=land::value(v.0/57.,v.1/24.,112);
                let rag=0.065*bank+0.027*tufts+0.017*land::value(v.0/17.,v.1/6.,24);
                let dx=d.0+0.089*d.1+0.032*bank;
                let dy=d.1+0.04*tufts;
                let r=(dx*dx*(0.56-0.11*dy.clamp(-1.,1.))+dy*dy*0.699).sqrt()+rag;
                let edge=r+0.057*bank;
                let mut light=0.018+0.188*(1.-ease(0.17,1.64,r))
                    +0.21*(1.-ease(0.55,1.21,edge))
                    +0.31*(1.-ease(0.825,0.973,r))
                    +0.155*(1.-ease(0.94,1.13,edge))
                    +0.115*(1.-ease(0.945,0.98,r+0.6*rag));
                light+=0.038*bank+0.014*tufts;
                if (0.72..1.17).contains(&r){
                    light-=0.072*(1.-ease(0.,0.033,(edge+rag-0.963).abs()));
                }
                // Keep just enough light for the rider's silhouette. The
                // distinct pools from fire and shots are added afterwards.
                light*=1.-dim*(0.65+0.21*ease(0.34,1.1,r));
                for &(bulb,r,k) in &lamps{
                    let q=v-bulb;
                    if q.0.abs()<r+15. && q.1.abs()<r+15. {
                        let pool=k*(1.-ease(9.,r,V(q.0,q.1*0.95).len()+rag*104.));
                        light+=pool*(1.03-light).max(0.);
                    }
                }
                if let Some((at,born))=s.meadow.blast{
                    let strength=1.-ease(0.,0.34,s.clock-born);
                    if strength>0.{
                        light+=strength*(1.-ease(12.,BLAST_SIZE*1.78,(v-at).len()))*(1.26-light);
                    }
                }
                if flash>0.{
                    light+=flash*(1.-ease(5.,98.,(v-hot).len()))*(1.15-light*0.91);
                }
                let paper=((0.84+0.31*dread)*light-0.047-0.058*dread+flash*0.11*(1.-dread)*(1.-dim)).clamp(0.,1.);
                let shadow=1.-paper;
                let a=((shadow-ambient*shadow.powi(3))*darkness*(245.+7.*dread+dim*(8.-7.*dread))) as u32;
                let wash=|c:f32|(4.+c*(1.-dread)*(1.-dim)).round() as u32;
                out[y*nx+x]=((wash(15.)<<16)|(wash(10.)<<8)|wash(8.))|(a<<24);
            }
        }
        if dim>0. && nx>0 && spacing>0. {
            for dot in &s.glints{
                dot.reveal(&mut out,V(x0,y0),nx,spacing,s.clock,dim);
            }
        }
        out.as_ptr()
    }))
}

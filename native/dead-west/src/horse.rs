//! Bracken. World-space hoof strikes and an articulated ink drawing.
use crate::{graphite::smooth, ink::*, plant::BOOTS, range::*};
use std::f32::consts::{PI, TAU};
// Journal keys above the district and tunnel slots persist through ranch saves.
pub const LOST: (i32, i32, u8) = (0, 0, 201);
const ASH: u32 = 0xff2e2d30;
const EBONY: u32 = 0xff0d0c10;
const MOON: u32 = 0xffedecea;
const HIDE: u32 = 0xff48474b;
const GREY: u32 = 0xff95959a;
fn mix(a: V, b: V, t: f32) -> V {
    a + (b - a) * t
}
fn bump(t: f32, start: f32, peak: f32, end: f32) -> f32 {
    smooth(start, peak, t) * (1. - smooth(peak, end, t))
}

#[derive(Default, Clone, Copy, Debug)]
struct Hoof {
    ground: V,
    lift: f32,
    fold: f32,
    planted: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Horse {
    pub at: V,
    pub mounted: bool,
    pub high: f32,
    pub coming: bool,
    pub away: f32,
    pub energy: f32,
    pub bolt: f32,
    pub lost: f32,
    pub throw: f32,
    pub threat: f32,
    pub spin: f32,
    pub flee: V,
    pub grave: V,
    pub killer: u32,
    pub spent: bool,
    heading: f32,
    phase: f32,
    pace: f32,
    beat: f32,
    panic: f32,
    rest: f32,
    hooves: [Hoof; 4],
    side: f32,
    delay: f32,
}
impl Horse {
    pub fn new(at: V) -> Self {
        let mut h = Self {
            at,
            mounted: false,
            high: 0.,
            energy: 1.,
            bolt: 0.,
            lost: 0.,
            throw: 0.,
            threat: 0.,
            spin: 0.,
            flee: ZERO,
            grave: ZERO,
            killer: 0,
            spent: false,
            heading: 0.09,
            phase: 0.,
            pace: 0.,
            beat: 0.,
            panic: 0.,
            rest: 0.,
            hooves: Default::default(),
            away: 0.,
            side: 1.,
            coming: false,
            delay: 0.,
        };
        for i in 0..4 {
            h.hooves[i].ground = h.resting(i)
        }
        h
    }
    pub fn lean(&self) -> f32 {
        -self.side
            * (self.rear() * 0.19 - self.pace * (0.12 + self.bounce() * 0.008)
                + 0.17 * (PI * self.high).sin())
    }
    pub(crate) fn along(&self) -> V {
        V(self.heading.cos(), self.heading.sin() * 0.61)
    }
    fn across(&self) -> V {
        V(-self.heading.sin(), self.heading.cos() * 0.61)
    }
    fn offset(&self, x: f32, z: f32, h: f32) -> V {
        self.along() * x + self.across() * z - V(0., h)
    }
    fn resting(&self, i: usize) -> V {
        self.at
            + self.offset(
                [-50., -37., 38., 49.][i],
                if i % 2 == 0 { -16. } else { 16. },
                0.,
            )
    }
    pub fn aboard(&self) -> bool {
        self.mounted || self.high > 0.
    }
    pub fn visible(&self, f: &Fight) -> bool {
        !f.below
            && (!f.bag.opened.contains(&LOST) || self.lost > 0.)
            && self.at.on_screen(f.camera, 245.)
    }
    pub fn command(&self, f: &Fight) -> &'static str {
        if self.bolt > 0. {
            "BOLTED"
        } else if self.mounted {
            "DISMOUNT"
        } else if self.coming {
            "COMING"
        } else if (self.at - f.hero - BOOTS).len() > 258. {
            "CALL HORSE"
        } else {
            "MOUNT"
        }
    }
    pub fn rear(&self) -> f32 {
        let u = 1. - self.panic;
        bump(u, 0.08, 0.396, 0.86) - 0.11 * bump(u, 0., 0.09, 0.21) - 0.075 * bump(u, 0.78, 0.885, 1.)
    }
    pub fn startle(&mut self) -> bool {
        if self.rest > 0. {
            return false;
        }
        self.rest = 3.45;
        self.panic = 1.;
        true
    }
    pub fn rate(&self) -> f32 {
        let charge = if self.spent {
            0.
        } else {
            smooth(0., 0.28, self.energy)
        };
        let k = self.high;
        1. + k * ((0.83 + charge * 0.50) * (1. - self.rear().max(0.) * 0.83) - 1.)
    }
    pub fn gait(&self) -> f32 {
        self.phase * TAU
    }
    fn bounce(&self) -> f32 {
        let trot = (self.gait() * 2. - 1.).cos() * 4.;
        let big = (self.gait() - 0.38).sin() * 7. + (self.gait() * 2.).sin() * 1.9;
        self.pace * (trot + (big - trot) * self.beat)*0.86
    }
    fn seat(&self) -> V {
        self.offset(
            -3. - self.rear() * 13.,
            0.,
            106. + self.bounce() + self.rear() * 35.,
        )
    }
    pub fn handhold(&self, side: f32) -> Pt {
        let dir = self.along();
        (side * (dir.0 * 14. - self.lean() * 28.), 14. + dir.1 * 14.)
    }
    pub fn rider_offset(&self) -> V {
        (self.seat() + V(0., 39. * crate::boots::SIZE - 5.)) * smooth(0., 1., self.high)
            + V(-8. * self.side, -21.) * (self.high * PI).sin()
    }
    pub(crate) fn advance(&mut self, goal: V, d: f32, cues: &mut Vec<Cue>, audible: bool) {
        let delta = goal - self.at;
        let speed = (delta.len() / d).min(630.);
        let local = V(delta.0, delta.1 / 0.61);
        self.pace += ((speed / 228.).min(1.) - self.pace) * (d * 15.).min(1.);
        self.beat += (smooth(235., 450., speed) - self.beat) * (d * 8.).min(1.);
        if speed > 9. {
            let turn = (local.angle() - self.heading + PI).rem_euclid(TAU) - PI;
            let turn = if turn.abs() > 2.86 && self.spin.abs() > 0.26 {
                turn.abs().copysign(self.spin)
            } else {
                turn
            };
            self.spin += ((turn * 7.6).clamp(-5.65, 5.65) - self.spin) * (d * 15.).min(1.);
            self.heading += self.spin * d;
            if self.heading.cos().abs() > 0.12 {
                self.side = self.heading.cos().signum()
            }
        }
        if speed <= 9. {
            self.spin *= 1. - d * 14.;
        }
        let stride = 159. + 52. * self.beat;
        let step = (0.36 * local.len() + 0.64 * delta.len()).min(d * 660.) / stride;
        self.phase = (self.phase + step).fract();
        self.at = goal;
        for i in 0..4 {
            // Four independent beats become three as the diagonal pair comes together.
            let shift = [0., 0.5, 0.75, 0.25][i] + [0., -0.23, -0.23, 0.48][i] * self.beat;
            let u = (self.phase - shift).rem_euclid(1.);
            let stance = 0.51 - 0.17 * self.beat;
            let swing = ((u - stance) / (1. - stance)).clamp(0., 1.);
            let norm = self.resting(i);
            let toe = norm + self.along() * (self.pace * stance * stride * 0.5);
            let h = &mut self.hooves[i];
            let contact = u < stance;
            if contact && !h.planted && speed > 82. && audible {
                cues.push(Cue::Hoof(i as u8));
            }
            if !contact {
                let a = smooth(stance, 1., u - step);
                let b = smooth(stance, 1., u);
                h.ground = mix(
                    h.ground,
                    toe,
                    ((b - a) / (1. - a).max(0.00001)).clamp(0., 1.),
                );
            }
            if contact && !h.planted && self.pace > 0.36 {
                h.ground = toe
            }
            h.planted = contact;
            let stretch = (norm - h.ground).len();
            if stretch > 50. {
                h.ground = mix(norm, h.ground, 50. / stretch)
            }
            if speed < 42. {
                h.ground = mix(h.ground, norm, (d * 13.).min(1.))
            }
            h.fold = self.pace * bump(swing, 0., 0.33, 0.95);
            h.lift = self.pace
                * bump(swing, 0., if i < 2 { 0.47 } else { 0.36 }, 1.)
                * (15. + 10. * self.beat);
        }
    }
}
impl Fight {
    pub fn stable(&mut self) {
        let h = self.horse;
        self.horse = Horse::new(self.horse_spot(192.) + BOOTS);
        self.horse.energy = h.energy;
        self.horse.bolt = h.bolt;
        self.horse.spent = h.spent;
    }
    fn horse_spot(&self, d: f32) -> V {
        let mut best = self.hero;
        let mut error = f32::MAX;
        for angle in [3.04f32, 0.05, 2.47, 0.76, -0.91, 1.56, -2.5, 0.] {
            let goal = self.hero + V::dir(angle) * d;
            let at = self.terrain.slide(goal, 68.);
            let cost = (at - goal).len()
                + if self.terrain.trace(self.hero, at, 15.).is_some() {
                    500.
                } else {
                    0.
                };
            if cost < error {
                best = at;
                error = cost
            }
            if cost < 0.1 {
                break;
            }
        }
        best
    }
    pub fn horse_ready(&self) -> bool {
        !self.bag.opened.contains(&LOST)
            && !self.below
            && self.dead <= 0.
            && self.done <= 0.
            && self.caught.is_none()
    }
    pub fn saddle(&mut self) {
        if !self.horse_ready() || self.horse.bolt > 0. || self.horse.coming || self.horse.delay > 0. {
            return;
        }
        if self.horse.mounted {
            self.horse.mounted = false;
            self.horse.away = 1.37;
            self.horse.delay = 0.65;
            self.cues.push(Cue::Rustle);
        } else {
            let dist = (self.horse.at - self.hero - BOOTS).len();
            if dist > 940.
                || self
                    .terrain
                    .trace(self.horse.at - BOOTS, self.hero, 9.)
                    .is_some()
            {
                let h = self.horse;
                self.horse = Horse::new(self.horse_spot(685.) + BOOTS);
                self.horse.energy = h.energy;
                self.horse.spent = h.spent;
            }
            self.horse.away = 0.;
            self.horse.coming = true;
            self.cues.push(Cue::Nicker)
        }
    }
    pub fn unseat(&mut self, at: V, killer: u32, lost: bool) {
        let h = &mut self.horse;
        let dir = (h.at - at).unit();
        h.flee = if dir.len() < 0.4 { V(-1., 0.) } else { dir };
        h.mounted = false;
        h.high = 0.;
        h.coming = false;
        h.away = 0.;
        h.throw = 0.6;
        self.velocity = ZERO;
        self.push = h.flee * 660.;
        self.safe = self.safe.max(1.4);
        self.cool = self.cool.max(0.45);
        if lost {
            self.bag.opened.insert(LOST);
            h.lost = 2.55;
            h.grave = at;
            h.killer = killer;
            h.panic = 0.;
            self.cues.push(Cue::Snare);
        } else {
            h.bolt = 8.;
        }
        self.cues.push(Cue::Nicker);
    }
    pub(crate) fn mount_step(&mut self, d: f32) {
        if self.below {
            return;
        }
        self.horse.throw = (self.horse.throw - d).max(0.);
        if self.bag.opened.contains(&LOST) {
            let h = &mut self.horse;
            if h.lost > 0. {
                for cut in [2.17, 1.66, 1.13, 0.68] {
                    if h.lost > cut && h.lost - d <= cut {
                        self.cues.push(Cue::Gulp);
                        self.cues
                            .push(Cue::Rupture(false, (h.at - self.hero).bearing()));
                    }
                }
                h.lost = (h.lost - d).max(0.);
                let step = (h.grave - h.at) * (4. * d).min(1.);
                h.at = h.at + step;
                for shoe in &mut h.hooves {
                    shoe.ground = shoe.ground + step;
                }
            }
            return;
        }
        let target = self.hero + BOOTS;
        let mut nearest = (f32::MAX, ZERO, 0, 0);
        if (self.horse.at - target).len() < 670. {
            for e in &self.foes {
                if !e.active() || e.lurk > 0. || e.outlaw != 0 {
                    continue;
                }
                let v = e.p + BOOTS;
                let gap = (v - self.horse.at).len() - e.radius() * 0.5;
                if gap > 268. || self.terrain.trace(self.horse.at - BOOTS, e.p, 4.).is_some() {
                    continue;
                }
                if gap < 107. {
                    nearest.3 += 1;
                }
                if gap < nearest.0 {
                    nearest = (gap, v, e.id, nearest.3);
                }
            }
        }
        let (dist, at_risk, id, count) = nearest;
        if dist < 245. && self.horse.startle() {
            self.cues.push(Cue::Nicker);
        }
        if self.horse.mounted {
            let close = dist < 106.;
            self.horse.threat = (self.horse.threat + d * if close { 1. } else { -1.65 }).max(0.);
            if close && (count >= 2 || dist < 42. && self.horse.pace > 0.46) {
                self.unseat(at_risk, id, true);
                return;
            }
            if close && (self.horse.threat > 0.19 || dist < 66.) {
                self.unseat(at_risk, id, false);
                return;
            }
        } else {
            self.horse.threat = 0.;
        }

        let horse = &mut self.horse;
        horse.delay = (horse.delay - d).max(0.);
        horse.rest = (horse.rest - d).max(0.);
        horse.panic = (horse.panic - d).max(0.);
        let mut at = horse.at;
        if horse.bolt > 0. {
            horse.bolt = (horse.bolt - d).max(0.);
            if horse.bolt > 5.65 {
                let go = horse.flee
                    * (396. * d * smooth(5.65, 6.22, horse.bolt) * smooth(0., 0.41, 8. - horse.bolt));
                at = self.terrain.rider(at + go - BOOTS) + BOOTS;
                if (at - horse.at).len() < go.len() * 0.2 {
                    horse.flee = horse.flee.normal()
                }
            }
        }
        if horse.coming {
            let delta = target - at;
            let reach = (delta.len() * 4.5).clamp(155., 592.) * d;
            if delta.len() < 9. {
                horse.mounted = true;
                horse.coming = false;
                self.cues.push(Cue::Rustle);
            } else {
                at = self.terrain.rider(at - BOOTS + delta.unit() * reach) + BOOTS;
                if (at - horse.at).len() < reach * 0.08 || delta.len() > 980. {
                    horse.coming = false;
                }
            }
        }
        if horse.mounted {
            at = target;
            horse.high = (horse.high + d * 1.81).min(1.);
        } else {
            horse.high = (horse.high - d * 2.5).max(0.);
            if horse.away > 0. && horse.high == 0. {
                let speed = 148. * smooth(0., 0.35, horse.away);
                at = self.terrain.rider(at - BOOTS + horse.along() * speed * d) + BOOTS;
                horse.away -= d;
            }
        }
        let noise = (target - at).len() < 635.;
        let drain = horse.mounted && self.velocity.len() > 262. && !horse.spent;
        horse.energy = (horse.energy
            + d * if drain {
                -0.137
            } else if horse.mounted && self.velocity.len() > 100. {
                0.066
            } else {
                0.216
            })
        .clamp(0., 1.);
        if horse.energy <= 0.001 {
            horse.spent = true
        }
        if horse.energy >= 0.66 {
            horse.spent = false
        }
        horse.advance(at, d, &mut self.cues, noise);
        if horse.mounted && horse.pace > 0.64 && self.t.clock % 13 == 0 {
            let hoof = horse.hooves[(self.t.clock as usize / 13) % 4].ground;
            self.fx(Art::Dust, hoof, self.velocity.unit() * (-25.), 0.38)
        }
    }
}
fn pt(v: V) -> Pt {
    (v.0, v.1)
}
fn at<'p>(p: &'p mut Pen, a: V) -> Pen<'p> {
    p.at(a.0, a.1, 1.)
}
fn bar(q: &mut Pen, a: V, b: V, r: f32, s: f32, c: u32) {
    let n = (b - a).unit().normal();
    q.poly(
        &[pt(a + n * r), pt(b + n * s), pt(b - n * s), pt(a - n * r)],
        c,
        0.,
        c,
    );
    q.dot(a.0, a.1, r, c);
    q.dot(b.0, b.1, s, c)
}
fn tufts(q: &mut Pen, a: V, b: V, c: V, w: f32, tone: u32) {
    let mut prev = a;
    for i in 1..=7 {
        let u = i as f32 / 7.;
        let n = mix(mix(a, b, u), mix(b, c, u), u);
        bar(q, prev, n, w * (1.1 - u), w * (1. - u) + 0.19, tone);
        prev = n;
    }
}
impl Horse {
    pub fn shadow(&self, p: &mut Pen) {
        if self.lost > 0. {
            return;
        }
        let mut q = p.at(self.at.0, self.at.1, 1.);
        let body = self.along();
        for i in 0..15u32 {
            let w = i as f32 - 7.;
            let d = V(19., 5.) + self.across() * w * 3.15;
            let body = body * (1. - w * w * 0.009) + V(0.04, -0.025 + rnd(i + 458) * 0.058);
            q.line(
                pt(d - body * (49. + rnd(i) * 19.)),
                pt(d + body * (52. + rnd(i + 44) * 30.)),
                1.15 + rnd(i + 82) * 2.,
                if i % 3 == 0 { 0xff505052 } else { 0xff737376 },
            );
        }
        for (i, h) in self.hooves.iter().enumerate() {
            let toe = h.ground - self.at;
            if h.lift < 5. && (i < 2 || self.rear() < 0.02) {
                q.l(toe.0 - 6., toe.1, toe.0 + 10., toe.1 - 1., 3.2, 0xff454349);
            }
        }
    }
    pub fn paint(&self, p: &mut Pen, t: f32) {
        if self.lost <= 0. {
            self.sketch(p, t);
            return;
        }
        let u = 2.55 - self.lost;
        let fall = smooth(0., 0.65, u);
        let mut down = *self;
        down.pace = 0.38 * (1. - fall);
        for (j, h) in down.hooves.iter_mut().enumerate() {
            // Falling is drawn in grave space. Preserve local stance on the first frame.
            h.ground = mix(h.ground - self.at, self.resting(j) - self.at, fall);
            let flail = (u * 19. + j as f32 * 2.).sin() * (1. - smooth(0.65, 1.56, u));
            h.lift = h.lift * (1. - fall) + fall * (66. + flail * 24.);
            h.fold = fall * (0.86 + flail * 0.2)
        }
        let at = self.at;
        let mut q = p.at(at.0, at.1, 1.);
        let sink = smooth(1.25, 2.55, u);
        q.oval(0., -4., 7. + fall * 86., 6. + fall * 16., 0xff460815, 0., 0);
        let k = 1. - 0.84 * sink;
        let r = -self.side * (fall * 0.51 + 0.054 * (u * 21.).sin());
        down.at = ZERO;
        down.sketch(&mut q.pose(0., fall * 49. + sink * 22., k, k, r), t);
        for d in [-1., 1.] {
            for j in 0..6 {
                let reach = fall * (0.6 + 0.4 * (u * 7. + j as f32).sin().abs());
                let a = V(d * (61. + j as f32 * 4.), 0.);
                let b = V(d * (72. + j as f32 * 7.), -66. * reach);
                let c = V(d * (21. + j as f32 * 4.), -44. * reach);
                tufts(&mut q, a, b, c, 10., K);
                q.l(c.0, c.1, c.0 - 4. * d, c.1 + 5., 2., W)
            }
        }
        crate::hunger::shed(&mut q, V(0., -21.), u * 0.57, self.killer);
    }
    // Project one continuous mass. Withers, cheek, pasterns and moving locks
    // share a depth buffer, including during turns across the view axis.
    fn sketch(&self, p:&mut Pen, t:f32) {
        use crate::graphite::{Model,P,DEPTH,UP,SOOT,REED,RIDGE,BONE,HOLE};
        let q=&mut p.at(self.at.0,self.at.1,1.);
        let xyz=|x:f32,y:f32,h:f32|{
            let ground=self.offset(x,y,0.);
            P(ground.0,ground.1/DEPTH,h/UP)
        };
        let mut m=Model::new();
        let (g,k)=(self.gait(),self.pace);
        let b=self.bounce()*0.78;
        let pulse=(t*2.48).sin()*(1.-k);
        let pitch=2.2*k*g.sin();
        let bank=self.spin*0.92*k;
        let rump=xyz(-44.,0.,84.+b*0.68-pitch);
        let chest=xyz(38.,bank,83.+b+pitch+pulse);
        let loin=rump.mix(chest,0.36)+xyz(0.,0.,-1.);
        let ribs=rump.mix(chest,0.7)+xyz(0.,0.,-4.);
        m.link(&[(rump,25.),(loin,21.),(ribs,28.),(chest,25.)],REED);
        m.brush(rump+xyz(0.,0.,5.),loin+xyz(0.,0.,1.),chest+xyz(-6.,0.,10.),19.,15.,18.,RIDGE);
        // A sloped, bowed neck and a long, chisel-shaped muzzle.
        let nod=(g-0.51).sin()*k;
        let yaw=bank*1.64+1.7*(t*2.).sin();
        let poll=chest+xyz(27.+9.*k,yaw,57.+5.*nod+2.*pulse);
        let crest=chest.mix(poll,0.59)+xyz(-8.,1.,7.);
        let jowl=poll+xyz(3.,0.,-12.);
        let nose=poll+xyz(24.+4.*k,0.,-36.+4.*nod);
        m.brush(chest+xyz(-6.,0.,2.),crest+xyz(-1.,0.,7.),poll,25.,19.,11.,REED);
        m.brush(chest+xyz(9.,0.,-1.),crest+xyz(13.,0.,-12.),jowl,16.,12.,9.,RIDGE);
        m.rod(poll,jowl,12.,14.,REED);
        m.rod(poll+xyz(7.,0.,-4.),nose,11.8,8.4,REED);
        m.rod(jowl,nose+xyz(-3.,0.,-3.),11.,6.5,RIDGE);
        m.rod(nose,nose+xyz(0.,0.,-4.),8.3,6.6,SOOT);
        m.brush(poll+xyz(14.,0.,-3.),poll+xyz(20.+2.*k,0.,-12.),nose+xyz(6.,0.,6.),3.8,2.,0.5,BONE);
        for d in [-1.,1.] {
            let ear=poll+xyz(-3.,d*5.,7.);
            m.brush(ear,ear+xyz(-4.,d*3.,8.),ear+xyz(-3.+4.*(t*2.+d).sin(),d*4.,18.),4.4,3.6,0.14,RIDGE);
            let eye=poll+xyz(8.,d*11.,-6.);
            m.ball(eye,2.9,HOLE);
            m.ball(eye+xyz(1.,d*2.3,1.),1.12,BONE);
            m.ball(nose+xyz(5.,6.*d,3.),2.2,HOLE);
            let shoulder=chest+xyz(-8.,d*19.,9.);
            m.brush(shoulder,shoulder+xyz(22.,1.*d,-14.),chest+xyz(0.,d*13.,-22.),6.,10.,6.,REED);
            let bit=nose+xyz(-5.,d*8.,1.);
            m.rod(poll+xyz(-4.,d*12.,2.),bit,1.1,1.36,SOOT);
            m.ball(bit,1.6,BONE);
            let grip=xyz(14.,d*7.,117.+b);
            m.brush(bit,bit.mix(grip,0.46)+xyz(-2.,d*14.,-26.+k*7.),grip,1.,1.3,0.8,SOOT);
        }
        // Planted feet drive the elbows and hocks. Blend upper legs into
        // the flanks, taper from cannon bone to fetlock and a single hoof.
        for (i,h) in self.hooves.iter().enumerate() {
            let d=if i%2==0{-1.}else{1.};
            let front=i>=2;
            let root=if front{chest}else{rump};
            let socket=root+xyz(if front {1.}else{-2.},d*13.,0.);
            let foot=P::ground(h.ground-self.at)+xyz(0.,0.,h.lift+3.);
            let curl=h.fold;
            let fetlock=foot+xyz(-4.+7.*curl,0.,10.);
            let knee=socket.mix(fetlock,0.61)+xyz(if front{2.+22.*curl}else{-13.-6.*curl},0.,curl*6.);
            let elbow=socket.mix(knee,0.56)+xyz(if front{-6.}else{17.+5.*curl},0.,-1.);
            let tone=if d*self.heading.cos() >= 0.{REED}else{RIDGE};
            m.brush(socket+xyz(-5.,0.,6.),socket+xyz(if front{7.}else{-6.},0.,-5.),elbow,12.,14.,8.2,tone);
            m.rod(socket,elbow,if front{12.}else{16.},8.4,tone);
            m.rod(elbow,knee,9.,4.4,tone);
            m.rod(knee,fetlock,4.38,2.8,tone);
            m.rod(fetlock,foot,3.8,3.35,tone);
            m.rod(foot+xyz(-1.,0.,1.),foot+xyz(4.,0.,0.),4.2,3.9,SOOT);
            if i==1||i==2{m.rod(fetlock,foot+xyz(-1.,0.,4.),3.49,3.9,BONE);}
        }
        for i in 0..20 {
            let u=i as f32/20.;
            let root=crate::graphite::arc(chest,crest+xyz(-9.,0.,16.),poll,u);
            let flick=(g*1.3-4.*u).sin()*k+(t*3.-3.*u).sin()*(1.-k);
            m.brush(root,root+xyz(-15.,4.,13.),root+xyz(-20.-rnd(i)*16.-k*8.,flick*6.+2.,5.*flick-13.+rnd(i+72)*13.),7.5,6.,0.16,SOOT);
        }
        for i in 0..11 {
            let sway=(t*3.17-i as f32*0.09).sin()*10.;
            let root=rump+xyz(-17.,0.,9.);
            let end=root+xyz(-26.-46.*k+20.*rnd(i),sway+9.*rnd(94+i),-88.+k*35.+12.*nod+28.*rnd(i+84));
            let mid=root+xyz(-29.-k*10.,sway*0.7,2.-rnd(i+23)*21.);
            m.brush(root,mid,end,6.3,4.7,0.15,if i%4==3{RIDGE}else{SOOT});
        }
        m.rod(xyz(-20.,0.,106.+b),xyz(13.,0.,105.+b),5.3,6.5,SOOT);
        q.wash=7;
        m.draw(q,421,t,false,0.);
        q.wash=0;


        if self.aboard() {
            let hip = self.rider_offset() - V(0., 39. * crate::boots::SIZE);
            for d in [1., -1.] {
                if d < 0. && self.heading.cos().abs() > 0.59 && self.high > 0.69 {
                    continue;
                }
                let hip = hip + self.across() * (d * self.side * 7. * self.high);
                let lean = if d > 0. {
                    self.high
                } else {
                    smooth(0.15, 0.90, self.high)
                };
                let tuck = if d > 0. {
                    bump(lean, 0., 0.26, 0.82)
                } else {
                    bump(lean, 0.25, 0.65, 0.90)
                };
                let knee = mix(
                    hip + V(d * 13., 26.),
                    hip + self.offset(18., d * self.side * 9., -17.)
                        + V(0., self.pace * 2. * self.gait().sin()),
                    lean,
                ) + self.offset(5. * tuck, 0., 10. * tuck);
                let boot = mix(
                    hip + V(24. * d, 51.),
                    knee + self.offset(-11. + self.pace * 4., d * self.side * 5., -22.),
                    lean,
                ) + self.offset(-13. * tuck, 0., 14. * tuck);
                for (w, col) in [(5.9, MOON), (3.7, K)] {
                    q.line(pt(hip), pt(knee), w, col);
                    q.line(pt(knee), pt(boot), w, col);
                }
                bar(q, boot, boot + self.along() * 8., 2.8, 2.2, EBONY);
            }
        }
    }
}

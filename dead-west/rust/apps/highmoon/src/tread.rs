//! Foot contacts are stored on the map. The unweighted leg passes the
//! supporting knee, turns heel-first, and only then takes the weight.
use crate::{
    boots::SIZE,
    cast,
    fall::bump,
    graphite::{smooth, DEPTH, P, UP, Z},
    ink::*,
    plant::BOOTS,
    range::*,
    stride::Trace,
};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, Default)]
pub struct Gait {
    pub feet: [V; 2],
    pub lift: [f32; 2],
    roll: [f32; 2],
    pub swing: usize,
    pub phase: f32,
    prev: V,
    from: V,
    landing: V,
    heading: V,
    ready: bool,
    pub weight: f32,
    pub lean: f32,
    pub load: f32,
    pub dip: f32,
    pub swing_arm: f32,
    rest: bool,
    span: f32,
}
fn sign(i: usize) -> f32 {
    i as f32 * 2. - 1.
}
fn metric(v: V) -> f32 {
    V(v.0, v.1 / DEPTH).len()
}
fn stance(axis: V, i: usize, spread: f32) -> V {
    V(-axis.1, axis.0 * DEPTH) * sign(i) * spread
}
impl Gait {
    // Support, push-off and recovery affect the root's actual travel. The
    // weak ankle accepts little weight, so the next step starts early.
    pub fn drive(&self, role: u8, id: u32) -> f32 {
        if !self.ready || self.rest {
            return 1.;
        }
        let u = self.phase;
        let transfer = (u * PI).sin();
        let lame = [0., 0., 0., 0., 0.36, 0.23, 0.43, 0.3, 0.49][role as usize];
        let tired = if self.swing == id as usize % 2 {
            1.
        } else {
            -1.
        };
        1. + self.weight * (0.062 * (transfer - 0.63) + tired * lame * transfer * 0.31)
    }

    // One cycle consists of two uneven steps. The weak leg trails the
    // strong one, but its heel still belongs to the ground under it.
    pub fn advance(&mut self, at: V, dt: f32, role: u8, seed: u32, dir: V) -> Option<V> {
        let limp = [0., 0., 0., 0., 0.68, 0.32, 0.85, 0.49, 0.94][role as usize];
        let weak = seed as usize % 2;
        let delta = at - self.prev;
        if !self.ready || delta.len() > 84. {
            let axis = P::ground(dir).unit().flat();
            let axis = if axis.len() < 0.1 { V(1., 0.) } else { axis };
            *self = Self {
                prev: at,
                heading: axis,
                ready: true,
                swing: weak,
                ..Default::default()
            };
            for i in 0..2 {
                self.feet[i] = at + stance(axis, i, 12.) + axis * (if i == weak { -17. } else { 17. });
            }
            return None;
        }
        self.prev = at;
        let travel = metric(delta);
        let speed = travel / dt.max(0.0001);
        let going = speed > 5.;
        if going {
            let a = delta * (1. / travel);
            let u = 1. - (-dt * 15. - travel * 0.063).exp();
            let blended = self.heading * (1. - u) + a * u;
            self.heading = if blended.0 * a.0 + blended.1 * a.1 < -0.3 {
                a
            } else {
                blended * (1. / metric(blended).max(0.23))
            };
        }
        self.weight += ((speed / 78.).min(1.) - self.weight) * (1. - (-dt * 14.).exp());
        let mut contact = None;
        let i = self.swing;
        let bad = i == weak;
        let axis = self.heading;
        let gap = if bad { -limp } else { limp };
        let stride = (26.5 + (speed * 0.077).min(22.) + 3.7 * rnd(seed ^ 148)) * (1. + gap * 0.115);
        // Aim halfway into the next support phase. A trailing limb must
        // land further forward if the next (healthy) step will be long.
        let lead = stride / (1. + gap * 0.115) * (1. - gap * 0.115) * 0.52;
        let spread = if role >= 4 { 9. + 1.9 * limp } else { 7.5 };
        if self.span == 0. {
            let relaxed = at + stance(axis, i, spread + 3.) + axis * (sign(i) * 12.);
            if going {
                self.rest = false;
                self.span = stride;
            } else if metric(relaxed - self.feet[i]) > 4. {
                self.span = 25.;
                self.landing = relaxed;
                self.rest = true;
            } else {
                self.swing = 1 - i;
                self.dip *= (-dt * 12.).exp();
                self.lean *= (-dt * 16.).exp();
                self.load *= (-dt * 18.).exp();
                self.swing_arm *= (-dt * 12.).exp();
                return None;
            }
            self.phase = 0.;
            self.from = self.feet[i];
            if !self.rest {
                self.landing = at + axis * (stride + lead) + stance(axis, i, spread);
            }
        }
        let advance = if going { travel / self.span } else { dt * 6.4 };
        // Reversals and sprints shorten the landing, never translate
        // a loaded foot. Release before the support knee straightens.
        let reach = metric(self.feet[1 - i] - at);
        let early = if going { smooth(32., 44., reach) } else { 0. };
        self.phase = (self.phase + advance).max(early).min(1.);
        let u = self.phase;
        if going && self.rest {
            self.span = stride;
            self.rest = false;
        }
        if !self.rest {
            let forward = if going {
                self.span * (1. - u) + lead
            } else {
                sign(i) * 12.
            };
            let goal = at + axis * forward + stance(axis, i, spread);
            let steer = if going { 15. } else { 26. };
            self.landing = self.landing
                + (goal - self.landing) * ((1. - (-dt * steer).exp()) * (1. - smooth(0.63, 0.995, u)));
        }
        let drag = if bad { limp } else { 0. };
        let swing = smooth(0.026 + 0.057 * drag, 0.993, u);
        let arc = (u * PI).sin().max(0.) * (1. + (0.16 - drag * 0.19) * (u * PI).cos());
        let high = if self.rest {
            4.
        } else {
            (6.8 + (speed * 0.038).min(8.)) * (1. - drag * 0.64)
        };
        self.lift[i] = arc * high;
        self.roll[i] =
            (bump(u, 0., 0.28, 0.6) * 0.87 - bump(u, 0.52, 0.84, 1.) * 0.40) * (1. - drag * 0.41);
        self.feet[i] = self.from + (self.landing - self.from) * swing + stance(axis, i, 1.65 * arc);
        // When a sprint turns through a right angle, the previous
        // landing point can end up behind the pelvis. Re-route the
        // airborne foot inside the reachable arc before it plants.
        let reach = metric(self.feet[i] - at);
        if reach > 34. {
            let arc = 34. + 7. * ((reach - 34.) / 7.).tanh();
            self.feet[i] = at + (self.feet[i] - at) * (arc / reach);
        }
        let supported = 1 - i;
        let weight = (PI * u).sin().max(0.) * self.weight;
        let catch = bump(u, 0., 0.16, 0.48);
        self.load +=
            (weight * sign(supported) * (1. + gap * 0.28) - self.load) * (1. - (-dt * 23.).exp());
        self.lean += ((0.75 * catch - 0.62 * arc) * self.weight - self.lean) * (1. - (-dt * 28.).exp());
        let sink = 1.68 * catch - 2.25 * arc
            + if !bad {
                limp * 3.2 * arc
            } else {
                -limp * 1.4 * arc
            };
        self.dip += (sink * self.weight - self.dip) * (1. - (-dt * 23.).exp());
        self.swing_arm +=
            ((PI * u).cos() * sign(i) * self.weight - self.swing_arm) * (1. - (-dt * 27.).exp());
        if u >= 1. {
            if going && !self.rest {
                contact = Some(self.feet[i]);
            }
            self.span = 0.;
            self.swing = supported;
            self.phase = 0.;
        }
        contact
    }
}
pub fn step(e: &mut Enemy, dt: f32, traces: &mut Vec<Trace>) -> bool {
    if let Some(foot) = e.soles.advance(e.p + BOOTS, dt, e.outlaw, e.id, e.dir) {
        if traces.len() < 108 {
            traces.push(Trace {
                foot,
                dir: e.soles.heading.unit(),
                age: 0.,
                seed: e.id.wrapping_mul(731).wrapping_add(e.cycle as u32),
                weight: if e.outlaw >= 4 { 0.86 } else { 0.69 },
            });
        }
        return true;
    }
    false
}
fn place(x: f32, y: f32) -> P {
    P(x, 0., -y / UP)
}
fn xy(a: P) -> Pt {
    let v = a.project(ZERO);
    (v.0, v.1)
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Figure {
    pub wound:u8,
    pub role: u8,
    pub badge: u8,
    pub warning: bool,
    pub id: u32,
    pub side: f32,
    pub hip: P,
    pub chest: P,
    pub head: P,
    pub knee: [P; 2],
    pub ankle: [P; 2],
    pub toe: [P; 2],
    pub elbows: [P; 2],
    pub wrists: [P; 2],
    pub tilt: f32,
    pub air: f32,
    pub pain: f32,
    pub jaw: f32,
    pub clock: f32,
    pub tool: P,
    pub angle: f32,
    pub recoil: f32,
    pub load: f32,
    pub flash: f32,
    pub negative: bool,
    pub rear: bool,
}
impl Figure {
    pub fn stance(e: &Enemy, clock: f32, right: f32, hip: Pt, thorax: Pt) -> Self {
        let g = &e.soles;
        let axis = if g.ready {
            P::ground(g.heading).unit()
        } else {
            P::ground(e.dir).unit()
        };
        let across = P(-axis.1 * right, axis.0, 0.);
        let axis = P(axis.0 * right, axis.1, 0.);
        let transfer = across * (g.load * if e.outlaw >= 4 { 5.5 } else { 4. }) + axis * (g.lean * 3.8);

        let mut a = Figure {
            role: e.outlaw,
            badge: e.badge,
            wound:e.wound,
            warning: e.wind > 0. || e.recoil > 0.,
            id: e.id,
            side: right,
            hip: place(hip.0, hip.1) + transfer,
            chest: place(thorax.0, thorax.1) + transfer * 0.53 + axis * (g.lean * 3.),
            clock,
            pain: e.hit,
            flash: e.flare,
            negative: e.critical,
            ..Default::default()
        };
        for i in 0..2 {
            let pos = if g.ready {
                (g.feet[i] - (e.p + BOOTS)) * (1. / SIZE)
            } else {
                V(sign(i) * 17., 0.)
            };
            let point = P::ground(V(pos.0 * right, pos.1));
            let bound = point.length();
            let point = if bound > 35. {
                point * ((35. + 3. * ((bound - 35.) / 3.).tanh()) / bound)
            } else {
                point
            };
            let ankle = point + Z * (g.lift[i] / SIZE);
            let lame = e.outlaw >= 4 && i == e.id as usize % 2;
            let mut pole = axis + P(-axis.1, axis.0, 0.) * sign(i) * if lame { 0.56 } else { 0.22 };
            if lame {
                pole = pole * 0.57 + P(0.04, 0.48, 0.);
            }
            let knee = crate::rig::ik(a.hip, ankle, pole, 26., 25.);
            let knee = knee + axis * (g.roll[i].max(0.) * if lame { 1.5 } else { 4.8 });
            a.knee[i] = a
                .hip
                .mix(ankle, 0.5)
                .mix(knee, if lame { 0.70 } else { 0.52 + 0.3 * g.weight });
            a.ankle[i] = ankle;
            a.toe[i] =
                (ankle + axis * (if lame { 5.2 } else { 6.3 }) - Z * (g.roll[i] * 6.4)).floor(0.);
        }
        a
    }
    pub fn arm(&mut self, i: usize, elbow: V, wrist: V) {
        self.elbows[i] = self.chest + place(elbow.0, elbow.1);
        self.wrists[i] = self.chest + place(wrist.0, wrist.1);
    }
    pub fn look(&mut self, neck: Pt, tilt: f32, air: f32, jaw: f32) {
        self.head = self.chest + place(neck.0, neck.1);
        self.tilt = tilt;
        self.air = air;
        self.jaw = jaw;
    }
    pub fn live(e: &Enemy, t: f32) -> Self {
        if e.outlaw >= 4 {
            let mut a=crate::revenant::pose(e,t);
            if e.wound&4!=0{a.drag(e,t);}
            a.react(e,t);
            return a;
        }
        let role = e.outlaw as usize - 1;
        let id = crate::posse::ARMS[role];
        let right = if e.dir.0.abs() < 0.025 {
            if e.soles.heading.0 < 0. {
                -1.
            } else {
                1.
            }
        } else {
            e.dir.side()
        };
        let g = e.soles;
        let run = g.weight;
        let swing = g.swing_arm * right;
        let aim = e.dir.local_angle();
        let view = e.dir.1;
        let brace = cast::impulse(e.recoil);
        let rise = e.aim();
        let pain = bump(1. - e.hit, 0., 0.145, 0.86);
        let hip = (
            -1.8 + 1.85 * swing * view.abs(),
            -39.5 + g.dip + 2.5 * rise + 0.47 * (3.8 * t + e.id as f32).sin(),
        );
        let chest = (
            hip.0 + 3. + run * (4.5 * e.dir.0.abs()) - 7. * pain - brace * 2.4 + 1.8 * swing,
            hip.1 - 30. + 0.5 * g.dip - 2.5 * pain,
        );
        let mut a = Self::stance(e, t, right, hip, chest);
        a.rear = view < -0.5 && e.hit < 0.12;
        a.look(
            (
                0.6 - 3. * view.min(0.).abs() - 6. * pain - 1.2 * swing,
                -14. - 7. * pain - brace + 0.6 * g.dip,
            ),
            run * 0.105 + 0.084 * swing + view * 0.11 - 0.5 * pain - brace * 0.088,
            crate::revenant::hat_lift(e.hit),
            0.,
        );
        let reloading = if e.pattern == 0 || (role == 0 && e.pattern % 2 == 1) || e.wind > 0. {
            0.
        } else {
            (([1.31, 1.72, 2.03][role] - e.wait - 0.16) / 0.73).clamp(0., 1.)
        };
        let load = bump(reloading, 0.03, 0.41, 0.93);
        let carry = run * (1. - smooth(0., 0.62, rise)) * (1. - e.recoil);
        let angle = aim * (1. - carry) + carry * (0.48 + 0.21 * swing + view * 0.37);
        let (hx, hy) = cast::grasp(id, angle);
        a.angle = angle - 0.26 * brace - 0.63 * pain + load * 0.61;
        let barrel = V::dir(a.angle);
        let grip = V(
            hx - 7. * load - 4.2 * brace,
            hy + carry * 4. + 8. * load - 10. * pain,
        );
        a.arm(
            1,
            V(grip.0 * 0.47 - 2., grip.1 * 0.53 + 6. + brace * 4.),
            grip,
        );
        if role == 0 {
            a.arm(
                0,
                V(-8. - swing * 9. + load * 12., 14. - pain * 9.),
                V(
                    -12. - swing * 20. + load * 34.,
                    28. - load * 16. - pain * 18. - swing.abs() * 6.,
                ),
            );
        } else {
            let grip = grip + barrel * 10.;
            a.arm(0, V(grip.0 * 0.42, grip.1 * 0.45 + 12. + swing * 2.), grip);
        }
        let tip = grip + barrel * 3. - barrel.normal() * 3.;
        a.tool = a.chest + place(tip.0, tip.1);
        a.load = reloading;
        a.recoil = e.recoil;
        a
    }
}

fn drop(u: f32) -> f32 {
    let x = u.clamp(0., 1.);
    x * x * (1.34 + 1.32 * x - 1.66 * x * x)
}
fn spring(t: f32) -> f32 {
    if t < 0. {
        0.
    } else {
        (t * 29.).sin().max(0.) * (-t * 14.).exp()
    }
}
impl Figure {
    pub fn contact(&self) -> f32 {
        if self.wound&4!=0{return 0.22}
        [0., 0.343, 0.386, 0.365, 0.332, 0.305, 0.399, 0.358, 0.414][self.role as usize]
            + rnd(self.id) * 0.023
    }
    // Resolve the striking vector in character space. Keep the entire
    // chain continuous across the last running frame and first recoil.
    pub fn fall(&self, t: f32, push: P) -> Self {
        let mut a = *self;
        let hit = self.contact();
        if self.wound&4!=0 {
            let u=smooth(0.,hit,t);
            let slide=P(push.0*self.side,push.1,0.)*(10.*(1.-(-9.*t).exp()));
            let crush=|p:P,h:f32|p.mix(P(p.0,p.1,h),u)+slide;
            a.hip=crush(a.hip,3.);
            a.chest=crush(a.chest,4.);
            a.head=crush(a.head,9.)+Z*(3.*spring(t-hit));
            a.tilt+=0.83*u;
            for i in 0..2{
                a.elbows[i]=crush(a.elbows[i],2.);
                a.wrists[i]=crush(a.wrists[i],1.)+P(2.,8.*sign(i),0.)*u
            }
            return a
        }
        let u = t / hit;
        let zed = self.role >= 4;
        let signum = if push.0 * self.side < 0. { -1. } else { 1. };
        let out = P(push.0 * self.side + 0.35 * signum, push.1 * 0.76, 0.).unit();
        let across = P(-out.1, out.0, 0.) * if self.id % 2 == 0 { 1. } else { -1. };
        let roll = (if zed { 1. } else { 0.72 }) * (0.81 + 0.37 * rnd(self.id + 25));
        let carry = if zed { 18. } else { 24. } + rnd(self.id + 21) * 6.;
        let curl = signum * (0.51 + 0.78 * rnd(self.id + 18));
        let recoil = (1. - (-u * 18.).exp()) * (-u * 4.8).exp();
        let skid = out * (carry * (1. - (-2.6 * u).exp()) + smooth(0.78, 1.52, u) * 6.)
            + across * (roll * 4. * smooth(0., 1., u));
        let tip = (u * 1.2).min(1.);
        let pitch = drop(tip);
        let pelvis = skid
            + out * (recoil * 6.)
            + self.hip.mix(Z * 4.2, pitch)
            + Z * (spring(t - hit * 0.84) * 7.);
        a.hip = pelvis;
        // Rotate the spine over the hip. The head lags then hits after the ribs.
        let turn = 1.47 * drop(u) + 0.24 * recoil - 0.115 * spring(t - hit);
        let spine = self.chest - self.hip;
        let drift = (spine - Z * spine.2) * (1. - pitch);
        a.chest = pelvis
            + drift
            + Z * (spine.2 * turn.cos() - 2. * pitch)
            + out * (36. * turn.sin())
            + across * (7. * roll * bump(u, 0., 0.54, 1.35));
        let neck = self.head - self.chest;
        let swing = 1.14 * drop((u - 0.055) / 1.04) + 0.28 * recoil;
        a.head = a.chest
            + (neck - Z * neck.2) * (1. - smooth(0., 1.06, u))
            + Z * (neck.2 * swing.cos() + spring(t - hit * 1.09) * 7.)
            + out * (19. * swing.sin());
        a.tilt = self.tilt * (1. - pitch)
            + curl * (0.68 * recoil + 1.53 * drop(u / 1.1) - 0.14 * spring(t - hit));
        for i in 0..2 {
            let s = sign(i);
            let late = if self.ankle[i].2 > 1. { 0.02 } else { 0.16 };
            let lag = 0.08 * (1. + s) + late;
            let slide = smooth(lag, 1.12 + lag, u);
            let follow = smooth(0.49, 1.48, u);
            let rest = across * (s * 13.) - out * (22. + s * 7.) + skid * 0.44;
            let foot = (self.ankle[i].mix(rest, slide)
                + Z * (bump(u, late, 0.46 + lag, 1.12 + lag) * (6. + s * 4.)
                    + spring(t - hit * (1. + lag)) * 5.))
                .floor(0.);
            let knee = self.knee[i]
                + out * (9. * bump(u, 0., 0.43, 1.))
                + across * (s * 6. * bump(u, late, 0.47, 1.));
            a.knee[i] = (knee.mix(
                pelvis.mix(foot, 0.57) + Z * 4. + across * (s * 9.),
                drop((u - late * 0.5) / 0.94),
            ) + Z * spring(t - hit) * 5.)
                .floor(1.);
            a.ankle[i] = foot;
            a.toe[i] = (foot + (self.toe[i] - self.ankle[i]).mix(across * (s * 4.) - out * 3., follow))
                .floor(0.);
            let shoulder = a.chest;
            let sweep = bump(u, 0., 0.36 + lag, 1.16 + lag);
            let el = shoulder + (self.elbows[i] - self.chest) + Z * (sweep * 12.) - out * (recoil * 9.);
            let hand = el + (self.wrists[i] - self.elbows[i]) + Z * (sweep * 10.) - out * (sweep * 10.);
            let spread = if zed { 1.16 } else { 0.94 };
            let end = shoulder + across * (s * spread * 18.) - out * (7. - s * 10.);
            let land = hit * (0.97 + lag);
            a.elbows[i] = el
                .mix(
                    P(end.0, end.1, 2. + spring(t - land) * 7.),
                    smooth(0.12, 0.97 + lag, u),
                )
                .floor(1.);
            let rest = end + across * (s * 16.) - out * (8. - s * 16.);
            a.wrists[i] = hand
                .mix(
                    P(rest.0, rest.1, 1. + spring(t - land - 0.038) * 7.),
                    smooth(0.14, 1.11 + lag, u),
                )
                .floor(0.);
        }
        // A loose prop falls in front of the legs while the hat sails
        // past the shoulder. Give each object its own contact and slide.
        let flight = hit * 1.08;
        let toss = (t / flight).min(1.);
        let glide = 1. - (1. - toss).powf(1.32);
        let skid = smooth(0.7, 1.41, u);
        a.tool = self.tool.mix(P(8. * signum, 58. + push.1 * 15., 2.), glide)
            + P(
                7. * signum * skid,
                3. * skid,
                (self.tool.2 - 2.) * (glide - toss * toss)
                    + 47. * toss * (1. - toss)
                    + spring(t - flight) * 13.,
            );
        a.angle +=
            (signum * 3.06 - self.angle) * glide + signum * (spring(t - flight) * 0.35 + skid * 0.16);
        a.recoil = 0.;
        a.flash = 0.;
        a
    }
    fn shade(&self, p: &mut Pen, fade: f32, ground: usize) {
        let ink = |val: i32| {
            crate::land::tint(
                crate::land::PAPER[ground],
                -((val as f32 * (1. - fade)) as i32),
            )
        };
        let at = |pt: P| {
            let v = pt.flat() + V(0.396 * self.side, -0.17) * pt.2;
            (v.0, v.1)
        };
        let mut brush = |a: P, b: P, w: f32| {
            let start = at(a);
            let end = at(b);
            p.line(start, end, w, ink(69));
            for j in -2..=2 {
                let offset = j as f32 * w * 0.33;
                let s = if j & 1 == 0 { 2.8 } else { -2.2 };
                p.l(
                    start.0 + s,
                    start.1 + offset,
                    end.0 - s,
                    end.1 + offset * 0.79,
                    0.72,
                    ink(101),
                );
            }
        };
        for i in 0..2 {
            if self.wound&4==0 {
                brush(self.ankle[i], self.knee[i], 2.8);
            brush(self.knee[i], self.hip, 3.4);
            }
            if self.wound&(1<<i)!=0{continue}
            brush(self.chest, self.elbows[i], 2.35);
            brush(self.elbows[i], self.wrists[i], 1.95);
        }
        brush(self.hip, if self.wound&8!=0{self.chest}else{self.head}, 9.);
        if self.wound&8!=0{return}
        let (x, y) = at(self.head);
        for j in -3..=3 {
            let d = j as f32 * 1.5;
            let w = 10. - 0.25 * d * d;
            p.l(x - w, y + d + 2., x + w, y + d - 3., 2.2, ink(82));
        }
        for i in 0..2 {
            if self.wound&4!=0{break}
            let a = self.ankle[i].flat();
            let b = self.toe[i].flat();
            let pressure = 1. - smooth(0.15, 10., self.ankle[i].2);
            if pressure > 0.01 {
                p.l(
                    a.0 - 2.,
                    a.1 + 0.6,
                    b.0 + 2.,
                    b.1 + 0.3,
                    1.3 + 1.5 * pressure,
                    ink((123. * pressure) as i32),
                );
                p.l(
                    a.0 - 4.,
                    a.1 + 1.7,
                    b.0 + 4.,
                    b.1 + 1.,
                    0.7,
                    ink((96. * pressure) as i32),
                );
            }
        }
    }
    pub fn shadow(&self, p: &mut Pen, at: V, ground: usize, fade: f32) {
        self.shade(
            &mut p.pose(at.0, at.1, SIZE * self.side, SIZE, 0.),
            fade,
            ground,
        );
    }
    pub fn paint(&self, p: &mut Pen, at: V, death: Option<(f32, P, bool)>, fade: f32) {
        let mut q = p.pose(at.0, at.1, SIZE * self.side, SIZE, 0.);
        let p = &mut q;
        let mut t = 0.;
        let mut flash = self.flash;
        let mut turn = 0.;
        let zed = self.role >= 4;
        let a = if let Some((age, push, crit)) = death {
            t = age;
            flash = if crit { 0.212 } else { 0.138 } - age;
            turn = if push.0 * self.side > 0. { 1. } else { -1. };
            self.fall(t, push)
        } else {
            *self
        };
        let h = 1. - fade;
        if h < 0.018 {
            return;
        }
        p.cel = 1 + (self.id % 3) as u8;
        if flash > 0. && !death.map_or(self.negative, |(_, _, fatal)| fatal) {
            let k = smooth(0., 0.075, flash);
            let (x, y) = xy(a.chest);
            crate::action::glow(p, x, y, 46., 0.77 * k);
            // A white contact cel on the moving skeleton. Retain the ink face on the tail.
            for i in 0..2 {
                for (j,(u, v)) in [
                    (a.chest, a.elbows[i]),
                    (a.elbows[i], a.wrists[i]),
                    (a.hip, a.knee[i]),
                    (a.knee[i], a.ankle[i]),
                    (a.chest, a.hip),
                ].into_iter().enumerate() {
                    if j<2&&a.wound&(1<<i)!=0 || (2..4).contains(&j)&&a.wound&4!=0 {continue}
                    p.line(xy(u), xy(v), 7.2 * k, W);
                }
            }
            if flash > 0.066 {
                p.wash = 4;
            }
        } else if flash > 0.01 {
            crate::action::glow(p, xy(a.chest).0, xy(a.chest).1, 48., 0.56);
            p.wash = 4;
        }
        for i in 0..2 {
            if a.wound&4!=0 {
                let end=a.hip+(a.hip-a.chest)*0.22+P(0.,sign(i)*6.,0.);
                p.line(xy(a.hip),xy(end),3.2*h,K);
                p.dot(xy(end).0,xy(end).1,2.84*h,0xff791328);
                continue
            }
            // The lifted leg breaks contact with the heel mark.
            let depth = if a.ankle[i].1 < a.ankle[1 - i].1 {
                0.86
            } else {
                1.
            };
            p.line(xy(a.hip), xy(a.knee[i]), 2.68 * h * depth, K);
            p.line(xy(a.knee[i]), xy(a.ankle[i]), 2.53 * h * depth, K);
            p.line(xy(a.ankle[i]), xy(a.toe[i]), 3.01 * h * depth, K);
        }
        let waist = xy(a.hip.mix(a.chest, 0.52));
        let bare=a.wound&7==7;
        let bend=if bare{(self.clock*9.).sin()*5.}else if zed{-6.3}else{-1.05};
        if bare{
            // Marks follow the body all the way into the death pose.
            for j in 1..7{
                let v=j as f32/7.;
                let (x,y)=xy(a.hip.mix(a.chest,v));
                let u=x+2.*bend*v*(1.-v)*(1.-smooth(0.,0.32,t));
                p.dot(u,y,2.35*h,K);
                if j>3{p.line((u-2.5,y-1.),(u+2.7,y+1.),1.25*h,K);}
            }
        }
        p.quad(
            xy(a.hip),
            (waist.0 + bend * (1. - smooth(0., 0.32, t)), waist.1),
            xy(a.chest),
            2.8 * h,
            K,
        );
        if !zed {
            let (x, y) = xy(a.chest);
            crate::posse::collar(
                &mut p.pose(x, y, h, h, turn * smooth(0., 0.4, t)),
                a.role,
                self.clock,
                0.,
                0.,
            );
        }
        for i in 0..2 {
            if a.wound&(1<<i)!=0{
                let tip=a.chest.mix(a.elbows[i],0.29);
                p.line(xy(a.chest),xy(tip),2.65*h,K);
                p.dot(xy(tip).0,xy(tip).1,2.7*h,0xff791328);
                continue
            }
            p.line(xy(a.chest), xy(a.elbows[i]), 2.54 * h, K);
            p.line(xy(a.elbows[i]), xy(a.wrists[i]), 2.47 * h, K);
        }
        if a.wound&8!=0{
            let neck=a.chest.mix(a.head,0.32);
            p.line(xy(a.chest),xy(neck),3.4*h,K);
            p.dot(xy(neck).0,xy(neck).1,4.*h,0xff721525);
            return
        }
        p.line(xy(a.chest), xy(a.head), 2.65 * h, K);
        let (x, y) = xy(a.head);
        let mut face = p.pose(x, y, h, h, a.tilt);
        if zed {
            crate::revenant::face(
                &mut face,
                a.role,
                a.jaw,
                if t > 0. {
                    (1. - t * 4.).max(0.)
                } else {
                    a.pain
                },
                smooth(0., 0.25, t),
            )
        } else if a.rear && t < 0.11 {
            face.shape(
                "-13 0 C -13 -18 13 -19 13 0 Q 12 13 0 13 Q -13 13 -13 0 Z",
                W,
                2.35,
            );
            face.solid("-13 -3 13 -5 11 3 7 0 5 5 1 2 -6 5 -12 1 Z", K)
        } else {
            let mut look = crate::acting::Acting::default();
            look.weapon = if a.badge > 0 {
                [2, 5, 18][a.badge as usize - 1]
            } else {
                crate::posse::ARMS[a.role as usize - 1]
            };
            // Give each outlaw an expression held through the entire wind-up and release.
            look.look = (a.id % 3) as u8;
            look.focus = if a.warning || a.recoil > 0.02 { 1. } else { 0. };
            if look.focus == 0. && !a.rear {
                let glancing = (a.clock * 0.54 + rnd(a.id) * 3.).fract() < 0.29;
                if glancing || (a.id + a.role as u32) % 3 == 1 {
                    look.focus = 1.;
                    look.weapon = if glancing { 3 } else { 6 };
                }
            }
            let lid = if (a.clock + 0.31 * a.id as f32) % 3.7 < 0.072 {
                1.
            } else {
                0.
            };
            cast::portrait(
                &mut face,
                lid,
                if t > 0. {
                    (1. - t * 4.).max(0.)
                } else {
                    a.pain * 0.56
                },
                a.recoil,
                0.,
                smooth(0., 0.32, t),
                a.id,
                255,
                look,
                if a.load < 0.92 { a.load } else { 0. },
            );
        }
        let mut hatpos = self.head + place(-13. * self.air, -31. * self.air);
        let mut tilt = self.tilt - 0.65 * self.air;
        if let Some((_, push, _)) = death {
            let flight = 0.48 + 0.17 * rnd(a.id + 3) + self.air * 0.057;
            let u = (t / flight).min(1.);
            let hop = spring(t - flight);
            let ground = P(turn * (126. + 6. * rnd(a.id)), 49. * push.1 - 43., 4.);
            let drift = 1. - (1. - u).powf(1.4);
            let arc = hatpos.2 * (1. - u * u) + 102. * u * (1. - u);
            hatpos = hatpos.mix(ground, drift)
                + P(11. * turn * smooth(flight * 0.9, flight + 0.18, t), 0., 0.);
            hatpos.2 = arc + hop * 14. + 4. * u;
            tilt += (3.50 * u + 0.44 * hop) * turn;
        }
        if death.is_some() {
            for (prop, wide) in [(hatpos, 13.), (a.tool, 9.)] {
                if wide == 9. && zed {
                    continue;
                }
                let v = prop.flat();
                let press = (1. - smooth(2., 33., prop.2)) * h;
                if press <= 0.01 {
                    continue;
                }
                for j in 0..4 {
                    let u = j as f32;
                    let x = v.0 + 3.4 * u - 4.;
                    p.l(
                        x - wide * press,
                        v.1 + 1.8 * u + 2.,
                        x + wide * press,
                        v.1 + 1.8 * u - 2.,
                        0.95 * press,
                        0xff535255,
                    );
                }
            }
        }
        let (hx, hy) = xy(hatpos);
        let mut hat = p.pose(hx, hy, h, h, tilt);
        if zed {
            crate::revenant::hat(&mut hat, a.role);
        } else {
            crate::posse::hat(&mut hat, a.role, a.badge);
            let (x, y) = xy(a.tool);
            let idx = a.role as usize - 1;
            cast::held(
                if death.is_some() { 0. } else { a.angle },
                &mut p.pose(x, y, h, h, a.angle),
                crate::posse::ARMS[idx],
                a.load,
                0,
                a.recoil,
                crate::posse::FIRE[idx],
                1,
                if death.is_some() {
                    10.
                } else {
                    (1. - a.recoil) / 5.8
                },
                a.id.wrapping_add((a.clock * 1.3) as u32),
            );
        }
    }
}

// A pull is measured in distance travelled. During the weight-bearing
// half of the cycle the wrist travels backwards as far as the ribs advance.
impl Figure {
    fn drag(&mut self,e:&Enemy,t:f32){
        let elapsed=t-e.wounded_at;
        let drop=smooth(0.025,0.345,elapsed);
        let brace=smooth(0.055,0.235,elapsed);
        let cycle=e.pull/48.;
        let forward=P::ground(V(e.dir.0*self.side,e.dir.1)).unit();
        let across=P(-forward.1,forward.0,0.);
        let tug=(cycle*4.*PI).sin();
        let reach=bump(e.dash,0.,0.14,0.29);
        let gather=(e.wind/0.37).clamp(0.,1.);
        let height=4.5*spring(elapsed-0.335);
        let bare=e.wound&3==3;
        let hips=forward*(-13.+if bare{6.1*tug}else{2.3*tug})+Z*(3.6+height+if bare{3.2*(tug+1.)}else{0.});
        let ribs=forward*(15.+2.6*tug+6.*reach-4.*gather)
            +across*(cycle*2.*PI).sin()*4.+Z*(if bare{5.8}else{12.}+2.3*tug+5.*gather+height);
        self.hip=self.hip.mix(hips,drop);
        self.chest=self.chest.mix(ribs,smooth(0.105,0.358,elapsed));
        self.head=self.head.mix(ribs+forward*(14.+5.*reach)+Z*(12.+3.*gather-3.*reach),smooth(0.116,0.388,elapsed));
        self.tilt+=drop*(0.39+0.13*tug+0.4*reach);
        self.jaw=(self.jaw+0.6*reach).min(1.);
        for i in 0..2 {
            let phase=(cycle+0.5*i as f32).fract();
            let step=if phase<0.55{1.-phase/0.55}else{smooth(0.55,1.,phase)};
            let lift=bump(phase,0.55,0.755,1.);
            let wrist=forward*(16.+step*26.4+reach*13.)+across*sign(i)*19.+Z*(1.+lift*8.);
            let elbow=ribs.mix(wrist,0.56)+across*(sign(i)*(14.-9.*step))+Z*(5.+5.*lift);
            self.elbows[i]=self.elbows[i].mix(elbow,drop);
            self.wrists[i]=self.wrists[i].mix(wrist,brace);
        }
    }
    fn react(&mut self,e:&Enemy,t:f32){
        let amount=bump(t-e.wounded_at,0.,0.107,0.43);
        if e.wound&3==0||amount==0.{return}
        let roll=if e.wound&1!=0{1.}else{-1.};
        self.tilt+=amount*roll*0.63;
        self.chest=self.chest+P(roll*7.,0.,-6.)*amount;
        self.head=self.head+P(roll*10.,0.,-4.)*amount;
        let free=if e.wound&1!=0{1}else{0};
        self.elbows[free]=self.elbows[free].mix(self.chest+P(12.,0.,-16.),amount);
        self.wrists[free]=self.wrists[free].mix(self.chest+P(-4.,0.,-2.),amount);
    }
}

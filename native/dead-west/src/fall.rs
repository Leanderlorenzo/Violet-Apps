//! The last live joint positions are the first exposure of the fall.
//! Separate contact times for the hip, chest, jaw and each extremity let
//! weight transfer from one support to the next without squashing a drawing.
use crate::{
    graphite::*,
    ink::{rnd, Pen},
    range::*,
    rig::*,
    stride::{foot_origin, Trace},
};
use std::f32::consts::{PI, TAU};
#[derive(Clone, Copy)]
pub struct Fall {
    pub man: Option<crate::tread::Figure>,
    pub ink: InkLoad,
    pub claimed: bool,
    pub critical: bool,
    pub at: V,
    pub scale: f32,
    pub initial: Body,
    pub push: P,
    pub age: f32,
    pub ground: usize,
}
pub fn bump(t: f32, a: f32, c: f32, b: f32) -> f32 {
    smooth(a, c, t) * (1. - smooth(c, b, t))
}
fn land(t: f32, begin: f32, end: f32) -> f32 {
    let u = ((t - begin) / (end - begin)).clamp(0., 1.);
    u * u * (1.34 + u * (1.32 - 1.66 * u))
}
fn impact(t: f32, d: f32) -> f32 {
    let k = (t - d).max(0.);
    (k * 21.).sin().powi(2) * (-k * 12.).exp()
}
impl Fall {
    pub fn start(e: &Enemy, push: V, clock: f32, ground: usize) -> Self {
        let mut b = live(e, clock);
        b.hit = 0.;
        b.eyes = 1.;
        let mut f = Self::new(foot_origin(e), e.scale(), b, push, ground);
        if e.outlaw != 0 {
            f.ink = InkLoad::Person(1);
            f.man = Some(crate::tread::Figure::live(e, clock))
        }
        f
    }
    pub fn new(at: V, scale: f32, b: Body, push: V, ground: usize) -> Self {
        let mut v = P::ground(push).unit();
        if v.length() < 0.2 {
            v = b.f * (-1.)
        }
        // Keep a slight roll across the camera even on perfectly vertical hits.
        if v.0.abs() < 0.4 {
            v = (v + P(if b.id % 2 == 0 { -0.51 } else { 0.51 }, 0., 0.)).unit()
        }
        Self {
            initial: b,
            at,
            scale,
            age: 0.,
            man: None,
            ink: InkLoad::Creature,
            claimed: false,
            critical: false,
            push: v,
            ground,
        }
    }
    pub fn duration(&self) -> f32 {
        if let Some(a) = self.man {
            return a.contact() + 0.23;
        }
        [1., 0.91, 0.78, 0.88, 1.13, 1., 0.93, 1.46, 1.37, 1.52][self.initial.k] * 0.65
    }
    pub fn large(&self) -> bool {
        self.scale >= 1.78 || self.initial.k >= 7 || self.initial.breed == Breed::Matron
    }
    pub fn contact(&self) -> f32 {
        if let Some(a) = self.man {
            return a.contact();
        }
        self.duration() * [0.57, 0.54, 0.5, 0.66, 0.8, 0.58, 0.58, 0.78, 0.48, 0.66][self.initial.k]
    }
    pub fn claim_until(&self) -> f32 {
        self.duration() + 0.99
    }
    pub fn life(&self) -> f32 {
        // Only hold the grounded pose. Contact, collapse and pickup timing stay fixed.
        self.claim_until() + if self.man.is_some() { 0.52 } else { 0. }
    }
    pub fn fade(&self) -> f32 {
        smooth(self.life() - 0.67, self.life(), self.age)
    }
    pub fn sample(&self, time: f32) -> Body {
        // Brief recoil travels up the spine before the near-side joints give.
        let t = (time / self.duration()).clamp(0., 1.7);
        let mut b = self.initial;
        let k = b.k;
        let push = self.push;
        let d = if b.id % 2 == 0 { -1. } else { 1. };
        let sideway = P(-push.1 * d, push.0 * d, 0.);
        let rest = |x: f32, y: f32, h: f32| push * x + sideway * y + Z * h;
        let kick = (1. - (-time * 55.).exp()) * (-time * 10.).exp() * 1.42;
        let release = smooth(0.03, 0.25, t);
        let mut hip = b.hip + push * (kick * 6.);
        let mut shoulder = b.chest + push * (kick * 17.) + Z * (kick * 3.);
        let mut head = b.head + push * (kick * 21.) + Z * (kick * 10.);
        let (hp, sp, h, elapse) = match k {
            // Raker loses its knees first. A late sideways neck whip
            // drags the long fingers through the dust.
            1 => (
                rest(12., 2., 8.),
                rest(45., 9., 11.),
                rest(65., 14., 6.),
                [0.44, 0.68, 0.77],
            ),
            // Hound tumbles over a planted wrist, back feet airborne.
            2 => {
                hip = hip + rest(16., -8., 34.) * bump(t, 0.07, 0.31, 0.66);
                head = head - Z * (bump(t, 0.09, 0.36, 0.49) * 20.);
                (
                    rest(52., -4., 9.),
                    rest(18., -4., 15.),
                    rest(6., -18., 7.),
                    [0.69, 0.5, 0.41],
                )
            }
            // The hook turns inside out. Opposing arms cross above the head.
            3 => {
                let spin = smooth(0.07, 0.76, t) * PI * d;
                b.f = P(
                    b.f.0 * spin.cos() - b.f.1 * spin.sin(),
                    b.f.1 * spin.cos() + b.f.0 * spin.sin(),
                    0.,
                );
                b.s = P(b.f.1, -b.f.0, 0.);
                shoulder = shoulder + sideway * (24. * bump(t, 0.1, 0.33, 0.65));
                (
                    rest(26., -4., 9.),
                    rest(21., 32., 12.),
                    rest(20., 52., 6.),
                    [0.59, 0.66, 0.74],
                )
            }
            // The ossuary folds its cage before its front ranks collapse.
            4 => {
                let hold = smooth(0.12, 0.37, t);
                shoulder = shoulder.mix(rest(9., 0., 49.), hold);
                head = head.mix(rest(4., -6., 42.), hold);
                (
                    rest(6., -6., 14.),
                    rest(-19., 6., 21.),
                    rest(-39., 12., 8.),
                    [0.51, 0.8, 0.86],
                )
            }
            // The low face strikes first, then the arch buckles in two.
            5 => {
                hip = hip + sideway * (17. * bump(t, 0.21, 0.53, 0.78));
                (
                    rest(29., 5., 12.),
                    rest(10., 3., 11.),
                    rest(-16., 0., 5.),
                    [0.78, 0.58, 0.34],
                )
            }
            // Carrion cartwheels on the near wing. Eclipse folds its
            // three pairs around the core like a closing iris.
            6 => {
                let climb = bump(t, 0., 0.21, 0.68);
                hip = hip + rest(17., -16., 15.) * climb;
                shoulder = shoulder + rest(20., 0., 19.) * climb;
                (
                    rest(61., -12., 8.),
                    rest(39., -4., 11.),
                    rest(22., 6., 6.),
                    [0.64, 0.58, 0.67],
                )
            }
            // Undertaker stays on one knee until the coat settles.
            7 => {
                shoulder = shoulder.mix(rest(9., 0., 65.), smooth(0.14, 0.36, t));
                head = head.mix(rest(-1., -4., 75.), smooth(0.17, 0.41, t));
                (
                    rest(18., 0., 9.),
                    rest(12., -37., 12.),
                    rest(15., -57., 8.),
                    [0.55, 0.78, 0.86],
                )
            }
            8 => {
                hip = hip + Z * (23. * bump(t, 0.12, 0.34, 0.58));
                (
                    rest(37., -5., 24.),
                    rest(7., 4., 15.),
                    rest(-13., 12., 11.),
                    [0.64, 0.48, 0.43],
                )
            }
            _ => {
                let climb = bump(t, 0., 0.23, 0.66);
                hip = hip + Z * (30. * climb);
                shoulder = shoulder + Z * (35. * climb);
                head = head + Z * (38. * climb);
                (
                    rest(28., 8., 10.),
                    rest(13., 8., 15.),
                    rest(5., -8., 10.),
                    [0.69, 0.66, 0.74],
                )
            }
        };
        let [a, c, j] = elapse;
        // One supporting side folds first. The skull whips independently of
        // the pelvis, and the unloaded side kicks out into the air.
        let tipover = bump(t, 0.015, 0.44, c + 0.13);
        let sling = bump(t, 0.11, 0.56, j + 0.19);
        shoulder = shoulder + sideway * (tipover * 18.);
        head = head + sideway * (sling * 28. - tipover * 6.);
        hip = hip - sideway * (tipover * 7.);
        let fall = |t0: f32, end: f32| land(t, t0, end);
        b.hip = hip.mix(hp, fall(0., a)) + Z * (impact(t, a) * 9.);
        b.chest = shoulder.mix(sp, fall(if k == 7 || k == 4 { 0.30 } else { 0.033 }, c))
            + Z * (impact(t, c) * if k == 4 { 4. } else { 9. });
        b.head = head.mix(h, fall(if k == 7 || k == 4 { 0.33 } else { 0.054 }, j))
            + Z * (impact(t, j) * 14.);
        b.gaze = b.gaze.mix(sideway, 0.87 * smooth(0.29, j, t)).unit();
        b.hit = (1. - smooth(0., 0.41, t)).max(0.);
        b.eyes = 1. - smooth(0.13, j - 0.06, t);
        b.open += kick * 0.96;

        b.curl = smooth(0.49, 0.97, t);
        b.wind *= 1. - release;
        b.drive *= 1. - release;
        b.t += t.min(1.12);
        b.beat += smooth(0., 0.67, t) * 1.38;
        let count = crate::stride::contacts(k);
        for i in 0..count {
            let mut l = self.initial.limbs[i];
            let sign = side(i);
            let near = if sign * d > 0. { 0. } else { 0.10 };
            let lag = near + 0.093 * rnd(b.id * 63 + i as u32);
            let twitch = bump(t, 0.78 + lag, 0.88 + lag, 1. + lag);
            let target;
            let finish: f32;
            {
                let n = i / 2;
                let reach = [0., 1.15, 0.77, 1.07, 1., 1., 1.12, 1.33, 1.26, 1.2][k];
                // Keep the planted leg on its own side as the mass turns.
                let foot = P(l.tip.0, l.tip.1, 0.).unit();
                let radial = (foot * 0.87
                    + (sideway * sign + push * ((n as f32 - 1.31) * 0.92)).unit() * 0.34)
                    .unit();
                let orig = self
                    .initial
                    .hip
                    .mix(self.initial.chest, 0.26 + n as f32 * 0.235);
                let start = b.hip.mix(b.chest, 0.26 + n as f32 * 0.235);
                l.base = l.base + start - orig;
                finish = 0.61 + 0.068 * n as f32 + lag;
                let flex = bump(t, 0.12 + lag, 0.42 + 0.07 * n as f32, finish);
                l.wrist = l.wrist + radial * (flex * 14.) + Z * (flex * 20.);
                l.tip = l.tip + Z * (flex * [0., 32., 12., 39., 28., 18., 47., 20., 54., 62.][k]);
                // Eight hooked shins curl toward the abdomen in sequence.
                let kick = if k == 8 { twitch * 14. } else { twitch * 8. };
                let centre = hp.mix(sp, 0.65);
                target = Limb {
                    base: l.base,
                    elbow: centre + radial * (23. * reach) + Z * (7. - n as f32 * 2.),
                    wrist: centre + radial * (45. * reach) - Z * 6. + Z * kick,
                    tip: if k == 8 {
                        centre + radial * 32. + Z * (12. + kick * 1.2)
                    } else {
                        centre + radial * 68. - Z * 9. + Z * kick
                    },
                };
            }
            let start = (finish - 0.61).max(0.046);
            // The upper arm takes the weight before the loose fingers follow.
            let mut end = l.mix(target, land(t, start, finish));
            end.elbow = l
                .elbow
                .mix(target.elbow, smooth(start - 0.045, finish - 0.065, t))
                .floor(2.9);
            end.tip = (l.tip.mix(target.tip, land(t, start + 0.06, finish + 0.045))
                + Z * (impact(t, finish + 0.045) * 8.))
                .floor(0.45);
            end.wrist = (end.wrist + Z * (impact(t, finish) * 8.)).floor(1.);
            let sweep = bump(t, start, finish - 0.136, finish + 0.08);
            let drag = (l.tip - target.tip) * 0.19 * sweep;
            end.tip = end.tip + P(drag.0, drag.1, 0.);
            end.wrist = end.wrist + sideway * (sweep * sign * 9.);
            end.elbow = end.elbow + push * (sweep * 7.);
            let ankle = bump(t, 0.052 + lag, 0.31 + lag, finish);
            let slip = if sign * d > 0. { 1. } else { -1. };
            // A braced toe stays planted while the joint above it folds.
            let lift = if slip > 0. { 0.17 } else { 1. };
            end.elbow =
                (end.elbow + sideway * (slip * ankle * 15.) - Z * (slip * ankle * 12.)).floor(2.);
            end.wrist = end.wrist + (target.wrist - hp).unit() * (ankle * 14.);
            if slip > 0. {
                end.tip = self.initial.limbs[i]
                    .tip
                    .mix(end.tip, smooth(0.13, 0.47, t));
            }
            end.tip = end.tip + Z * (ankle * lift * 9.);
            b.limbs[i] = end;
        }
        // Continuous sideways roll and residual slide shared by the torso
        // and planted legs. This is momentum left over after ground contact.
        let slide = push * (14. * smooth(0., 0.55, t) + 8. * smooth(0.42, 1.04, t))
            + sideway * (6. * bump(t, 0.13, 0.62, 1.));
        b.hip = b.hip + slide;
        b.chest = b.chest + slide;
        b.head = b.head + slide;
        for l in &mut b.limbs[..count] {
            l.base = l.base + slide;
            l.elbow = l.elbow + slide;
            l.wrist = l.wrist + slide * smooth(0.09, 0.59, t);
            l.tip = l.tip + slide * smooth(0.25, 0.91, t);
        }
        b
    }
}

// A single calligraphic exposure between the two extremal joints. The broad
// stroke tears into hairs at its trailing end. No translated duplicate actor.
pub fn sweep(p: &mut Pen, from: P, to: P, width: f32, seed: u32) {
    let a = from.project(ZERO);
    let b = to.project(ZERO);
    let delta = b - a;
    let distance = delta.len();
    if distance < 7. {
        return;
    }
    let n = delta.normal().unit();
    let bend = (rnd(seed) * 2. - 1.) * 0.14 * distance;
    let draw = |p: &mut Pen, offset: f32, length: f32, w: f32, c: u32| {
        let point = |x: f32, y: f32| {
            let v = b - delta * x + n * (offset + y + bend * 4. * x * (1. - x));
            (v.0, v.1)
        };
        p.poly(
            &[
                point(0., -w),
                point(length * 0.36, -w * 0.73),
                point(length * 0.74, -w * 0.32),
                point(length, 0.),
                point(length * 0.74, w * 0.22),
                point(length * 0.36, w * 0.49),
                point(0., w),
            ],
            c,
            0.,
            0,
        );
    };
    let r = width * (distance / 22.).min(1.);
    draw(p, 0., 0.8, r * 0.84, 0xff171619);
    for j in 0..9 {
        let n = seed.wrapping_add(j * 37);
        draw(
            p,
            (2. * rnd(n) - 1.) * r * 1.4,
            0.42 + rnd(n + 1) * 0.78,
            0.18 + 0.57 * rnd(n + 2),
            if j % 3 == 1 { 0xff524e4c } else { 0xff151314 },
        );
    }
}
pub fn stepping(p: &mut Pen, t: &Trace, ground: usize) {
    let fade = 1. - smooth(0.33, 1.58, t.age);
    let mut q = p.pose(t.foot.0, t.foot.1, t.weight, t.weight, t.dir.angle());
    let paper = crate::land::PAPER[ground];
    let c = crate::land::tint(paper, (-76. * fade) as i32);
    for j in 0..4 {
        let r = t.seed + j * 11;
        let off = (j as f32 - 1.5) * 1.87;
        let x = (rnd(r) - 0.5) * 5.;
        q.l(
            x - 6. * fade,
            off,
            x + 9. * fade,
            off * 1.36,
            fade * 1.66,
            c,
        );
    }
    if t.age < 0.27 {
        let u = t.age / 0.27;
        for j in 0..6 {
            let n = t.seed + j * 99;
            let v = V::dir(rnd(n) * TAU) * (u * (11. + rnd(n + 3) * 19.));
            let y = v.1 - t.dir.0 * 11. * (u * PI).sin();
            q.l(
                v.0,
                y,
                v.0 + 4. * (1. - u),
                y - 1.,
                1.93 * (1. - u),
                0xff5a5652,
            );
        }
    }
}
pub fn grounded(p: &mut Pen, b: &Body, ground: usize, fade: f32) {
    let col = crate::land::tint(crate::land::PAPER[ground], -121);
    for (i, l) in b.limbs[..crate::stride::contacts(b.k)].iter().enumerate() {
        let v = l.tip;
        let weight = (1. - smooth(2., 10., v.2)) * (1. - fade);
        if weight < 0.036 {
            continue;
        }
        let pos = v.flat();
        let mut r = p.pose(pos.0, pos.1, weight, weight, -0.31);
        let length = if b.k == 4 { 10. } else { 6. };
        for j in 0..8 {
            let n = b.id * 137 + i as u32 * 28 + j;
            let y = rnd(n) * 5. - 2.5;
            let x = rnd(n + 15) * length;
            r.l(
                -x - 1.,
                y,
                x + 5.,
                y - 0.3,
                0.8,
                if j % 4 == 0 { 0xff211f21 } else { col },
            );
        }
    }
}
pub struct Remnant {
    body: Body,
    mesh: Model,
}
impl Fall {
    // Project the shadow onto the field first. Reuse the very same
    // geometry when the body is drawn between the other actors.
    pub fn prepare(&self, p: &mut Pen, axis: V, lean: V) -> (f32, Option<Remnant>) {
        if let Some(a) = self.man {
            let landed = a.fall(self.age, self.push);
            landed.shadow(p, self.at, self.ground, self.fade());
            return (
                landed.hip.flat().1 * self.scale * smooth(0., 0.23, self.age),
                None,
            );
        }
        let body = self.sample(self.age);
        let mesh = skin(&body, lean);
        let mut q = p.at(self.at.0, self.at.1, self.scale);
        mesh.shadow_axis(&mut q, body.id, self.fade(), axis);
        grounded(&mut q, &body, self.ground, self.fade());
        let delta = body.chest.mix(body.hip, 0.45).flat().1 * self.scale * smooth(0., 0.32, self.age);
        (delta, Some(Remnant { body, mesh }))
    }
    pub fn paint_body(&self, p: &mut Pen, style: u8, prep: Option<&Remnant>) {
        let age = self.age;
        let fade = self.fade();
        if fade >= 1. {
            return;
        }
        if let Some(a) = self.man {
            a.paint(p, self.at, Some((age, self.push, self.critical)), fade);
        } else if let Some(r) = prep {
            let mut q = p.at(self.at.0, self.at.1, self.scale);
            crate::action::exposure(
                &mut q,
                &r.body,
                &r.mesh,
                style,
                if self.critical {
                    0.204 - age
                } else {
                    0.134 - age
                },
                self.critical,
                fade,
                self.push.flat().unit(),
            );
        }
    }
    #[allow(dead_code)]
    pub fn paint(&self, p: &mut Pen, style: u8, lean: V) {
        let (_, prep) = self.prepare(p, V(0.48, -0.199), lean);
        self.paint_body(p, style, prep.as_ref());
    }
}

// A thin second impression remains on the field after the body has
// dispersed. Its footprint follows the impulse and the landing position.
pub const DRY: f32 = 10.8;
#[derive(Clone, Copy)]
pub struct Stain {
    pub at: V,
    pub age: f32,
    seed: u32,
    dir: V,
    pub(crate) size: f32,
    dry_after: f32,
}
impl Fall {
    pub fn pool(&self) -> Stain {
        let offset = if let Some(a) = self.man {
            let b = a.fall(self.contact(), self.push);
            let pos = b.chest.mix(b.hip, 0.46).flat();
            V(pos.0 * a.side, pos.1)
        } else {
            let b = self.sample(self.contact());
            b.chest.mix(b.hip, 0.46).flat()
        };
        Stain {
            at: self.at + offset * self.scale,
            age: 0.,
            seed: self.initial.id * 41,
            dir: self.push.flat().unit(),
            dry_after: if self.man.is_some() { 16. } else { DRY },
            size: self.scale * self.ink.spread().sqrt() * if self.large() { 1.16 } else { 0.96 },
        }
    }
}
impl Stain {
    // Same footprint as the low, trailing end of the airborne sheet.
    pub fn transfer(z: &Fx, heavy: bool) -> Self {
        let seed = z.salt & 65535;
        let dir = z.d.unit();
        let ink = z.ink_load();
        Self {
            at: z.p + dir * ((27. + rnd(seed) * 21.) * ink.spread()) + V(0., 13.),
            age: 0.,
            dir,
            seed,
            dry_after: if ink == InkLoad::Creature {
                DRY / 2.9
            } else {
                6.
            },
            size: ink.spread().sqrt()
                * if heavy {
                    0.44
                } else {
                    0.27 + rnd(seed + 18) * 0.08
                },
        }
    }
    pub fn advance(&mut self, dt: f32) -> bool {
        self.age += dt;
        self.age < self.dry_after
    }

    pub fn paint(&self, p: &mut Pen, dye: u8) {
        // Spread into the paper at the usual rate, then hold the dark centre before fading.
        let a = self.age * if self.dry_after < DRY { 2.9 } else { 1. };
        let hold = if self.dry_after > DRY {
            4.8
        } else {
            self.dry_after * (1.85 / DRY)
        };
        let opacity = (1. - smooth(hold, self.dry_after, self.age)) * smooth(0., 0.12, a);
        if opacity < 0.004 {
            return;
        }
        let spread = 0.46 + 0.50 * smooth(0., 0.81, a) + 0.31 * smooth(0.56, 5.2, a);
        let slope = V(self.dir.0, self.dir.1 * 0.46);
        let (cx, cy) = p.pt(self.at.0, self.at.1);
        let z = self.size * p.z;
        // A connected tide mark, with fibre channels that grow at different
        // rates. Distances stay local to the original footprint as we pan.
        let w = z * 36. * spread;
        let h = w * 0.48;
        if w < 0.3 {
            return;
        }
        let phase = 6.28 * rnd(self.seed + 14);
        let wet = 1. - smooth(0.06, 1.26, a);
        let (base, sheen) = crate::pulse::PIGMENT[dye as usize];
        let col = if dye == 0 { 0xff07070a } else { base };
        let advance = smooth(0.03, 2.7, a);
        let grain = self.seed.wrapping_mul(1009);
        for j in ((cy - h * 1.3) as i32).max(0)..((cy + h * 1.3 + 1.) as i32).min(p.c.h as i32) {
            let y = (j as f32 - cy) / h;
            let yy = y * y;
            let fringe = (phase + 6. * y).sin() * 0.097 + (phase - 13. * y).cos() * 0.061;
            let skew = 0.17 * (phase + 3.7 * y).cos() + slope.0 * 0.17;
            let key = crate::ink::noise(grain ^ (y * h).round() as i32 as u32);
            let row = &mut p.c.px[j as usize * p.c.w..][..p.c.w];
            let center = cx + w * skew;
            let extent = w * (1.3 + advance * 0.19 - yy + fringe).max(0.).sqrt();
            for k in
                ((center - extent) as i32).max(0)..((center + extent + 1.) as i32).min(row.len() as i32)
            {
                let x = (k as f32 - center) / w;
                let salt = crate::ink::noise(key ^ (k as f32 - cx).round() as i32 as u32);
                let pore = (salt & 255) as f32 * 0.00098;
                let d = yy + x * x - fringe + pore;
                let edge = (1.23 + advance * 0.19 - d).clamp(0., 1.);
                let dark = ((0.96 - d) * 3.25).clamp(0., 1.);
                let amt = opacity * (0.62 * dark + 0.38 * edge);
                if amt < 0.01 {
                    continue;
                }
                let shade = if wet > 0. && d > 0.53 && d < 0.61 && y < -0.29 && pore < 0.15 * wet {
                    sheen
                } else {
                    col
                };
                let px = &mut row[k as usize];
                let b = (amt * 251.) as u32;
                let mix = |mask: u32| (((*px & mask) * (256 - b) + (shade & mask) * b) >> 8) & mask;
                *px = 0xff000000u32 | mix(0xff00ff) | mix(0xff00);
            }
        }
        let small = self.size < 0.48;
        for i in 0..if small { 9 } else { 26 } {
            let n = self.seed + i * 79;
            let along = rnd(n + 4) * 2. - 0.68;
            let seep = smooth(0., 0.46 + 1.6 * rnd(n + 31), a);
            let centre = (slope * (along * (43. + 12. * seep))
                + V::dir(TAU * rnd(n + 3)) * rnd(n + 8).powi(2) * (44. + 15. * seep))
                * spread;
            let x = cx + centre.0 * z;
            let y = cy + centre.1 * z * 0.65;
            let r =
                z * (if i < 4 {
                    17.
                } else {
                    2.1 + 14. * rnd(n + 5).powi(3)
                }) * spread;
            let h = r * (0.24 + rnd(n + 6) * 0.38);
            let w = r * 1.38;
            let seed = (self.seed + i * 67).wrapping_mul(3557);
            let wet = opacity * (0.58 + 0.31 * rnd(n + 7));
            for j in ((y - h - 1.) as i32).max(0)..((y + h + 2.) as i32).min(p.c.h as i32) {
                let d = ((j as f32 - y) / h).powi(2);
                let row = (j as f32 - cy).round() as i32;
                let key = crate::ink::noise((row as u32).wrapping_mul(1787) ^ seed);
                for k in ((x - w - 1.) as i32).max(0)..((x + w + 2.) as i32).min(p.c.w as i32) {
                    let d = d + ((k as f32 - x) / w).powi(2);
                    let salt = crate::ink::noise(key ^ (k as f32 - cx).round() as i32 as u32);
                    let m = wet * (1.13 - d * 0.96 - (salt & 255) as f32 * 0.0013).clamp(0., 1.);
                    if m <= 0. {
                        continue;
                    }
                    let px = &mut p.c.px[j as usize * p.c.w + k as usize];
                    let b = 256 - (m * 249.) as u32;
                    if dye != 0 {
                        let shade = crate::pulse::PIGMENT[dye as usize].0;
                        let mix = |shift: u32| {
                            ((((*px >> shift) & 255) * b + ((shade >> shift) & 255) * (256 - b)) >> 8)
                                << shift
                        };
                        *px = 0xff000000 | mix(16) | mix(8) | mix(0);
                        continue;
                    }
                    *px = 0xff000000
                        | (((*px & 0xff00ff) * b >> 8) & 0xff00ff)
                        | (((*px & 0xff00) * b >> 8) & 0xff00);
                }
            }
        }
    }
}

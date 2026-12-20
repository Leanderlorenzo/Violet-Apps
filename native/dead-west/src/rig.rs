//! Articulated bodies. The resting model is specified in shoulder, pelvis
//! and head space. Skin, connecting brush hairs and shadow share these joints.
use crate::{
    cast::Actor,
    graphite::*,
    ink::{rnd, Pen},
    range::*,
    stride::*,
};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Default, Debug)]
pub struct Limb {
    pub base: P,
    pub elbow: P,
    pub wrist: P,
    pub tip: P,
}
impl Limb {
    pub fn mix(self, b: Limb, u: f32) -> Self {
        Self {
            base: self.base.mix(b.base, u),
            elbow: self.elbow.mix(b.elbow, u),
            wrist: self.wrist.mix(b.wrist, u),
            tip: self.tip.mix(b.tip, u),
        }
    }
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Body {
    pub breed: Breed,
    pub hip: P,
    pub chest: P,
    pub head: P,
    pub f: P,
    pub s: P,
    pub gaze: P,
    pub limbs: [Limb; 8],
    pub k: usize,
    pub id: u32,
    pub t: f32,
    pub open: f32,
    pub wind: f32,
    pub drive: f32,
    pub hit: f32,
    pub eyes: f32,
    pub curl: f32,
    pub beat: f32,
    pub air: f32,
}
pub fn side(i: usize) -> f32 {
    if i & 1 == 0 {
        -1.
    } else {
        1.
    }
}
// Two rigid segments meet on a circle. The pole chooses which side the
// joint bends toward. Ease the solution into extension rather than snapping.
pub fn ik(a: P, b: P, pole: P, upper: f32, lower: f32) -> P {
    let v = b - a;
    let len = v.length().max(0.01);
    let axis = v * (1. / len);
    let pole = (pole - axis * pole.dot(axis)).unit();
    let along = ((len * len + upper * upper - lower * lower) / (2. * len)).clamp(0., len);
    let reach = (upper * upper - along * along).max(0.);
    let bend = (reach + 5.).sqrt();
    a + axis * along + pole * bend.min(upper * 0.91)
}
fn pulse(t: f32, begin: f32, peak: f32, end: f32) -> f32 {
    smooth(begin, peak, t) * (1. - smooth(peak, end, t))
}
pub fn live(e: &Enemy, time: f32) -> Body {
    let dash = if e.dash > 0. {
        (1. - e.dash / e.span()).max(0.0001)
    } else {
        0.
    };
    let a = Actor {
        kind: e.k,
        variation: e.id,
        time: time + e.id as f32 * 0.719,
        cycle: e.cycle,
        run: e.step,
        angle: heading(e.dir),
        atk: e.aim(),
        lunge: dash,
        recoil: e.recoil,
        hit: e.hit,
        ..Default::default()
    };
    let mut b = pose(&a, Some(e));
    if e.injured != 0 {
        let count = contacts(e.k);
        let n = e.wounds().max(1);
        let settle = smooth(0., 0.19, 0.33 - e.stagger);
        let fold = (e.stagger / 0.33 * PI).sin().max(0.);
        let bias = if e.injured == 1 { -1. } else { 1. };
        let roll = b.s * bias * (n as f32 * 2.9 + fold * 3.);
        let depth = match n {
            1 => 0.13,
            2 => 0.36,
            _ => 0.62,
        };
        let rock = (e.cycle * 2.).cos();
        let drop = Z * (b.chest.2 * depth * (0.72 + settle * 0.28) + 8. * fold + rock * 3.5);
        b.chest = (b.chest - drop + roll).floor(9.);
        b.hip = (b.hip - drop * 0.72 + roll * 0.35).floor(8.);
        b.head = (b.head - drop * 0.89 + roll * 1.22 + b.f * rock * 3.).floor(5.);
        let mut folded = [false; 8];
        // Lose a rear support first. The healthy claws still rake when cornered.
        for j in 0..n {
            let index = [count - 2, 2, count - 1][j] ^ (e.injured - 1);
            folded[index] = true;
        }
        for (i, l) in b.limbs[..count].iter_mut().enumerate() {
            l.base = (l.base - drop * 0.83 + roll * 0.75).floor(4.);
            if folded[i] {
                let outward = b.s * side(i);
                let loose = smooth(0., 0.1, 0.33 - e.stagger);
                let u = (0.58 + 0.42 * loose).min(1.);
                l.elbow = l
                    .elbow
                    .mix(
                        l.base + outward * 13. - b.f * 13. + Z * (rock * 4. - 15.),
                        u,
                    )
                    .floor(3.);
                l.wrist = l
                    .wrist
                    .mix(
                        l.elbow + outward * 16. - b.f * (17. + fold * 12.) - Z * 35.,
                        u,
                    )
                    .floor(1.5);
                l.tip = l
                    .tip
                    .mix(l.wrist - b.f * (14. + 6. * rock) - Z * 28., u)
                    .floor(0.5);
            } else {
                l.elbow = (l.elbow - drop * 0.48).floor(5.);
                l.wrist = (l.wrist - drop * 0.28).floor(2.);
            }
        }
    }
    // The feet stay in ground coordinates. Upper joints fold first, the
    // distal joints follow, and the thorax overshoots on recovery.
    if e.hit > 0. && e.impulse.len() > 0. {
        let age = 1. - e.hit;
        let brake = pulse(age, -0.048, 0.119, 0.51);
        let follow = pulse(age, 0.23, 0.51, 0.93);
        let v = P::ground(e.impulse).unit();
        let weight = (if e.k >= 7 { 0.54 } else { 1. }) * (if e.critical { 1.25 } else { 1. });
        let (drive, z, roll) = match e.response {
            0 => (-5. * brake, -25. * brake + 4. * follow, 7. * brake),
            1 => (
                4. * brake + 12. * follow,
                5. * brake - 14. * follow,
                9. * brake - 9. * follow,
            ),
            _ => (
                15. * brake - 4. * follow,
                11. * brake - 4. * follow,
                8. * brake,
            ),
        };
        let side = if e.id % 2 == 0 { 1. } else { -1. };
        let force = (v * drive + Z * z + b.s * (roll * side)) * weight;
        b.chest = (b.chest + force).floor(5.);
        b.hip = (b.hip + force * 0.28 - Z * (brake * 4.)).floor(5.);
        b.head = (b.head + force * 1.22 + v * (brake * 3.)).floor(4.);
        b.open += brake * 0.62;
        for (n, l) in b.limbs[..contacts(e.k)].iter_mut().enumerate() {
            let limb = if n < 2 {
                1.
            } else if n < 4 {
                0.73
            } else {
                0.36
            };
            let out = b.s * (if n % 2 == 0 { -1. } else { 1. });
            l.base = (l.base + force * limb).floor(4.);
            l.elbow = (l.elbow + (force * 0.63 + out * (brake * 10.)) * limb).floor(3.);
            l.wrist = (l.wrist + (out * (follow * 7.) + force * 0.24) * limb).floor(1.);
            if n < 2 && e.response != 0 {
                l.tip = l.tip + Z * (brake * 8. * weight)
            }
        }
    }
    b.open += e.fury * 0.4;
    b
}
pub fn pose(a: &Actor, e: Option<&Enemy>) -> Body {
    let k = a.kind;
    let (t, phase, walk) = (a.time, a.cycle, a.run);
    let moving = e.filter(|v| v.motion.ready);
    let yaw = moving.map_or(a.angle, |v| v.motion.yaw);
    let (f, s) = axes(yaw);
    let u = a.lunge;
    let wind = if u > 0. {
        1. - smooth(0., 0.27, u)
    } else {
        smooth(0., 1., a.atk)
    };
    let drive = match k {
        2 => pulse(u, 0.032, 0.37, 0.87),
        3 | 6 => pulse(u, 0.12, 0.43, 0.84),
        4 => pulse(u, 0.12, 0.61, 0.96),
        5 => pulse(u, 0., 0.18, 0.4) * 0.74 + pulse(u, 0.41, 0.65, 0.96),
        8 => pulse(u, 0.06, 0.34, 0.92),
        _ => pulse(u, 0.055, 0.43, 0.9),
    };
    let sweep = e.is_some_and(|v| v.k >= 7 && v.pattern % 3 == 2 && v.dash > 0.);
    let twist = if sweep {
        0.77 * (TAU * smooth(0.08, 0.83, u)).sin()
    } else {
        0.
    };

    let tick = if a.hit > 0. { 1. - a.hit } else { 1. };
    let shock = (tick * 13.).sin() * (-tick * 5.5).exp() * 1.64 * (1. - smooth(0.68, 1., tick));
    let force = if let Some(en) = e.filter(|v| v.impulse.len() > 0.1) {
        P::ground(en.impulse).unit()
    } else {
        f * (-1.)
    };
    let breath = (2.25 * t + (t * 0.72).cos()).sin();
    let sway = moving.map_or(phase.sin() * walk, |v| v.motion.sway);
    let bob = moving.map_or((2. * phase).sin() * walk * 0.38, |v| v.motion.bob);
    let heave = bob * 5. + 1.38 * breath;
    let mut feet = [P::default(); 8];
    for i in 0..contacts(k) {
        let (lat, z) = stance(k, i);
        feet[i] = if let Some(en) = moving {
            let c = en.motion.feet[i];
            P::ground((c.spot - foot_origin(en)) * (1. / en.scale())) + Z * c.z
        } else {
            let stride = phase + (i + i / 2) as f32 * PI;
            s * lat + f * (z + stride.cos() * walk * 12.) + Z * (stride.sin().max(0.) * walk * 10.)
        };
    }
    let gaze =
        axes(moving.map_or(yaw, |v| v.motion.head) + 0.09 * (2.3 * t).sin() + 0.26 * shock + twist).0;
    let mut b = Body {
        k,
        id: a.variation,
        t,
        hit: a.hit,
        wind,
        drive,
        f,
        s,
        gaze,
        eyes: 1. - 0.67 * a.hit,
        open: 0.12 + 0.56 * wind + 0.71 * drive,
        beat: phase,
        ..Default::default()
    };
    let lean = force * (shock * if k >= 7 { 6.5 } else { 13. })
        + f * (drive * 10. - wind * 6. - a.recoil * 2.6);
    let shudder = (t * 19.).sin() * wind;
    let skull =
        force * (shock * if k >= 7 { 6. } else { 12. }) + Z * (shock * 6. + shudder) + gaze * 1.8;
    crawl(&mut b, &feet, heave, sway, lean, skull, u, walk);
    b.breed = e.map(|v| v.breed).unwrap_or(match (k, a.variation) {
        (4, 91) => Breed::Matron,
        (6, 92) => Breed::Hopper,
        (5, 93) => Breed::Shade,
        (2, 94) => Breed::Weaver,
        _ => Breed::Common,
    });
    if e.map_or(b.breed == Breed::Hopper, |v| v.travel > 0.) {
        let lift = (PI * smooth(0.09, 0.49, u)).sin().max(0.);
        let landing = (PI * smooth(0.48, 0.76, u)).sin().max(0.);
        let sink = wind * 0.7 + landing;
        let arch = Z * (lift * 50. - sink * 21.);
        b.chest = b.chest + arch;
        b.hip = b.hip + arch * 0.69;
        b.head = b.head + arch + Z * (lift * 6. - sink * 5.);
        for l in &mut b.limbs[..contacts(k)] {
            l.base = l.base + arch;
            l.elbow = l.elbow + arch * 0.68 + Z * lift * 16.;
            l.wrist = l.wrist.mix(l.base, 0.29 * lift) + Z * (lift * 28. - sink * 7.);
            l.tip = l.tip.mix(l.base - f * 29., 0.55 * lift) + Z * lift * 19.;
        }
    }
    let count = contacts(k);
    for l in &mut b.limbs[..count] {
        l.elbow = l.elbow.floor(2.9);
        l.wrist = l.wrist.floor(1.);
        l.tip = l.tip.floor(0.45);
    }
    b
}

include!("crawl.rs");
pub fn specimen(p: &mut Pen, a: &Actor) {
    let b = pose(a, None);
    let model = skin(&b, ZERO);
    if a.hit > 0. && a.style == 1 {
        model.draw(
            &mut p.at(-14. * a.hit, -5. * a.hit, 1.),
            b.id,
            b.t,
            true,
            1. - a.hit,
        );
    }
    model.draw(p, b.id, b.t, a.hit > 0.75 && a.style == 2, 0.);
}

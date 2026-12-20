//! Articulated paper actors. Feet are the anchor. All poses face right in model space.
use crate::ink::*;
use std::f32::consts::{PI, TAU};
// A small solid brush silhouette at game scale. Only the workbench carries etching.
pub fn gun(p: &mut Pen, id: usize, load: f32, _mods: u16) {
    crate::india::held(p, id, SOCKET[id]);
    if load > 0. && id == 0 {
        p.l(1., -4., 7., -4. + (load * PI).sin() * 6., 1.4, W)
    }
}
#[cfg(test)]
pub fn plate(p: &mut Pen, id: usize) {
    crate::india::plate(p, id, 0.)
}
pub fn shell(p: &mut Pen, id: usize, full: bool) {
    if id == 23 {
        p.shape(
            "-2 1 0 -11 2 1 1 3 1 9 -1 9 -1 3 Z",
            if full { K } else { W },
            1.2,
        );
        return;
    }
    let id = crate::arsenal::family(id);
    let c = if full { K } else { G };
    let f = if full { K } else { W };
    let (body, tip) = match id {
        13 => ("-3 5 -3 -4 3 -4 3 5 Z", "-3 -4 Q 0 -11 3 -4 Z"),
        14 => ("-3 8 -3 -3 -2 -6 2 -6 3 -3 3 8 Z", "-2 -6 0 -12 2 -6 Z"),
        15 => ("-4 6 -4 -2 -2 -4 2 -4 4 -2 4 6 Z", "-2 -4 0 -9 2 -4 Z"),
        7 => ("-4 6 -4 -4 4 -4 4 6 Z", "-4 -4 -2 -9 0 -4 2 -9 4 -4 Z"),
        8 => ("-4 5 -6 -4 6 -4 4 5 Z", "-5 -4 Q 0 -13 5 -4 Z"),
        9 => ("-2 7 -2 -3 2 -3 2 7 Z", "-2 -3 0 -13 2 -3 Z"),
        10 => ("0 -9 -5 -2 -3 5 3 5 5 -2 Z", "0 -5 -2 -1 0 3 2 -1 Z"),
        11 => ("-4 5 -4 -5 4 -5 4 5 Z", "-4 -5 4 -5 4 -2 -4 -2 Z"),
        12 => ("0 7 Q -9 -2 1 -9 Q 9 -1 0 7 Z", "0 4 -1 -2 3 -3 Z"),
        0 => ("-4 6 -4 -3 4 -3 4 6 Z", "-4 -3 Q 0 -11 4 -3 Z"),
        1 => ("-5 7 -5 -8 5 -8 5 7 Z", "-5 2 5 2 5 6 -5 6 Z"),
        2 => ("-3 5 -3 -2 3 -2 3 5 Z", "-3 -2 Q 0 -9 3 -2 Z"),
        3 => ("-3 8 -3 -3 -2 -5 2 -5 3 -3 3 8 Z", "-2 -5 0 -10 2 -5 Z"),
        5 => ("-3 6 -3 -6 3 -6 3 6 Z", "-3 -5 0 -8 3 -5 Z"),
        6 => ("-5 5 -4 -4 3 -4 5 5 Z", "-4 -4 0 -10 3 -4 Z"),
        _ => ("0 -9 5 -3 3 6 0 9 -3 6 -5 -3 Z", "0 -6 2 -1 0 5 -2 -1 Z"),
    };
    p.path(body, f, 1.5, c);
    p.path(tip, W, 1.3, c);
    if id != 4 {
        p.l(-3., 4., 3., 4., 1.2, W);
        p.l(-4., 7., 4., 7., 1.8, c)
    }
    if full && id < 4 {
        p.l(-1.6, -1., -1.6, 2., 0.9, W)
    }
}
// The brim sits on a single stroke. The larger version appears in the perk illustrations.
pub fn hat(p: &mut Pen, white: bool) {
    let (c, band) = if white { (W, K) } else { (K, W) };
    p.shape(
        "-21 -9 C -20 -24 -16 -36 -11 -35 Q -8 -36 -3 -28 C 2 -21 6 -37 12 -36 Q 20 -36 21 -9 Z",
        c,
        3.,
    );
    p.path(
        "-20 -16 Q 1 -15 20 -17 20 -10 Q 4 -8 -20 -10 Z",
        band,
        1.,
        K,
    );
    p.ink("-39 -17 Q -38 -8 -22 -9 Q 7 -8 21 -10 Q 37 -9 38 -18", 3.);
}
const WHITE: u32 = 0xffffffff;
pub fn sheriff(p: &mut Pen, black: bool) {
    p.shape(
        "-12.5 -6 C -13 -12 -10 -23 -6 -23.4 Q -4 -24 0 -22 Q 1 -21 6 -23.7 C 10 -25 13 -16 13 -7 Z",
        if black { K } else { WHITE },
        2.25,
    );
    p.path(
        "-12 -11 Q 0 -11 12 -11 12 -6 -12 -6 Z",
        if black { W } else { K },
        0.,
        0,
    );
    p.ink("-25 -12 Q -16 -5 -1 -5.5 Q 16 -4 25 -12", 2.45);
    let c = if black { W } else { K };
    p.stroke(
        "-1 -20 3 -17 7 -19 4 -15 6 -13 2 -15 0 -13 1 -16 -1 -18 3 -18 3 -20",
        1.14,
        c,
    )
}
pub fn head(p: &mut Pen, kind: usize, blink: bool, hurt: bool, wind: f32) {
    if kind == 0 {
        expression(p, blink, if hurt { 0.7 } else { 0. }, 0., wind, 0., 0, 0)
    } else {
        crate::shade::skull(&mut p.at(0., 0., 1.4), true, hurt as u8 as f32, 0., blink)
    }
}
// Sequence starting at impact. Neck stretch peaks before the brim is airborne.
// The second settling pose compresses the shoulders before the eyes open.
const NECK: [f32; 11] = [2., 8., 11., 10., 7., 3., 0., -2., -0.5, 0., 0.];
const BRIM: [f32; 11] = [0., 1., 5., 12., 17., 18., 15., 9., 1., -1., 0.];
const TURN: [f32; 11] = [
    -0.17, -0.49, -0.65, -0.54, -0.33, -0.17, 0.04, 0.17, 0.11, -0.04, 0.,
];
fn index(h: f32) -> usize {
    (((1. - h) * 11.) as usize).min(10)
}
fn settle(keys: &[f32; 11], hurt: f32) -> f32 {
    let phase = (1. - hurt).clamp(0., 1.) * 11.;
    let i = index(hurt);
    let x = phase.fract();
    let [a, b, c, d] = [i.saturating_sub(1), i, i + 1, i + 2].map(|j| keys[j.min(10)]);
    b + 0.5 * x * (c - a + x * (2. * a - 5. * b + 4. * c - d + x * (3. * (b - c) + d - a)))
}
pub(crate) fn expression(
    p: &mut Pen,
    blink: bool,
    h: f32,
    kick: f32,
    wind: f32,
    dead: f32,
    variant: u32,
    costume: u8,
) {
    portrait(
        p,
        if blink { 1. } else { 0. },
        h,
        kick,
        wind,
        dead,
        variant,
        costume,
        Default::default(),
        0.,
    );
}
fn locks(p: &mut Pen, costume: u8, wind: f32, lag: f32) {
    let wind = wind - 1.7 * lag;
    if costume == 4 {
        let mut plait = p.pose(-11., -6., 1., 1., 0.07 * wind);
        plait.solid(
            "1 -4 Q -9 -3 -6 6 Q -10 12 -6 15 -8 20 -5 24 -3 17 -1 15 -3 11 0 7 5 4 Z",
            K,
        );
        plait.stroke(
            "-5 4 -2 6 M -6 8 -3 10 M -7 11 -5 13 M -7 16 -4 16",
            1.07,
            W,
        );
    } else if costume == 5 {
        p.solid("-13 -8 Q -16 -2 -12 6 -10 1 -8 3 -9 -6 Z", K);
        p.stroke("-12 -3 -12 0", 0.81, W);
    } else if costume == 6 {
        p.solid(
            "-11 -7 Q -15 -2 -17 3 -14 1 -13 6 -9 2 -10 0 -6 2 -8 -4 -3 -3 0 -7 Z",
            K,
        );
        p.ink("-11 -6 Q -15 2 -19 1", 1.09);
    } else if costume == 7 {
        let mut hair = p.pose(-10., -7., 1., 1., wind * 0.089);
        hair.solid(
            "-2 -4 Q -19 1 -10 12 Q -16 19 -8 30 -9 17 -3 21 Q 0 12 0 4 5 7 9 -2 Z",
            K,
        );
        hair.stroke("-5 0 Q -11 7 -7 13 M -9 16 -8 21", 1.2, W)
    } else if costume == 8 {
        p.solid(
            "-12 -9 -14 1 -11 6 -10 0 -7 3 -8 -5 1 -3 7 -8 10 -4 11 -10 Z",
            K,
        );
        p.ink("-12 2 -16 7 M -11 5 -13 9", 1.5);
    }
}
pub(crate) fn portrait(
    p: &mut Pen,
    lid: f32,
    h: f32,
    kick: f32,
    wind: f32,
    dead: f32,
    variant: u32,
    costume: u8,
    acting: crate::acting::Acting,
    load: f32,
) {
    let i = index(h);
    let gasp = h > 0. && (2..6).contains(&i);
    let pain = h > 0. && (i < 2 || (6..9).contains(&i));
    let jaw = if gasp {
        4.
    } else if pain {
        1.5
    } else {
        0.
    };
    let mut q = p.pose(0., -0.3, 1., 1. + jaw * 0.062, 0.);
    q.shape(
        "-13 -1 C -13 -11 -8 -14 2 -14 Q 14 -13 13 1 C 13 10 9 13 0 13 Q -13 13 -13 -1 Z",
        WHITE,
        2.35,
    );
    locks(p, costume, wind, acting.brace);
    if dead > 0.24 {
        p.ink(
            "-4 -2 0 3 M 0 -2 -4 3 M 5 -2 10 3 M 6 3 10 -2 M 1 9 Q 4 6 8 9",
            1.96,
        )
    } else {
        if gasp && variant % 3 == 2 {
            p.ink("-6 -1 -2 1 -5 3 M 10 -2 6 1 11 2", 2.);
            p.shape("-5 9 Q 0 6 9 8 8 13 Q 0 10 -4 13 Z", W, 1.7);
            p.ink("-1 9 0 11 M 4 8 4 11 M -17 -2 -21 -9", 1.);
        } else if gasp && variant % 3 == 0 {
            p.ink("-7 -1 -2 2 -6 3 M 5 -4 10 -5", 1.74);
            p.oval(7., 0., 2.64, 3.41, W, 1.18, K);
            p.dot(8., 0., 1.23, K);
            p.oval(-0.5, 10., 3.1, 3.7, K, 0., K);
        } else if gasp {
            for x in [-2., 7.] {
                p.oval(x, 0., 3.1, 3.83, WHITE, 1.31, K);
                p.dot(x + 0.43, -1.03, 1.08, K)
            }
            p.oval(3.6, 10., 4., 4.7, K, 0., 0);
            p.stroke("1 8 Q 4 7 6 8 M 3 13 5 12", 1., W);
            p.ink("-19 6 -24 6 M -18 1 -23 -2 M 16 6 20 8", 1.04)
        } else {
            if pain {
                p.ink("-5 -2 1 0 -4 2 M 10 -2 5 0 9 2", 2.04);
                p.shape("-1 9 Q 2 6 9 8 9 11 0 11 Z", WHITE, 1.27);
                p.ink("2 9 2 11 M 6 8 6 10", 0.93)
            } else if h > 0. {
                p.oval(4., 9., 2., 1.75, K, 0., 0)
            } else {
                crate::acting::features(p, costume, acting, lid, load);
            }
        }

        if h > 0.25 {
            let x = -17. - i as f32 * 1.62;
            p.oval(x, -4. - i as f32, 1.8, 1.13, W, 1., K);
            p.l(x + 1., -7., x + 6., -5., 1., K)
        }
    }
    let lift = if h > 0. {
        settle(&BRIM, h)
    } else {
        kick * if matches!(acting.weapon, 1 | 3 | 8 | 12 | 19 | 22 | 25 | 27) {
            4.05
        } else {
            1.38
        } + wind.abs() * 0.22
    };
    let mut hat = p.pose(
        -lift * 0.27,
        -lift,
        1.,
        1.,
        wind * 0.036 - lift * 0.023 + dead * 0.51,
    );
    if costume != 255 {
        crate::posse::brim(&mut hat, costume);
    }
}

pub fn fallen_face(p: &mut Pen, t: f32, costume: u8) {
    expression(
        p,
        false,
        (1. - t * 3.8).max(0.),
        0.,
        0.,
        (t * 3.7).min(1.),
        0,
        costume,
    );
}
pub struct Actor {
    pub acting: Option<crate::acting::Acting>,
    pub costume: u8,
    pub boots: Option<[crate::graphite::P; 2]>,
    pub style: u8,
    pub hold: u8,
    pub flash_age: f32,
    pub kind: usize,
    pub time: f32,
    pub cycle: f32,
    pub run: f32,
    pub atk: f32,
    pub angle: f32,
    pub recoil: f32,
    pub reload: f32,
    pub hit: f32,
    pub dead: f32,
    pub lunge: f32,
    pub variation: u32,
    pub seat: bool,
    pub rein: Option<Pt>,
    pub weapon: usize,
    pub mods: u16,
}
impl Default for Actor {
    fn default() -> Self {
        Self {
            acting: None,
            style: 0,
            hold: 0,
            flash_age: 10.,
            costume: 0,
            boots: None,
            kind: 0,
            time: 0.,
            cycle: 0.,
            run: 0.,
            atk: 0.,
            angle: -0.44,
            recoil: 0.,
            reload: 0.,
            hit: 0.,
            dead: 0.,
            lunge: 0.,
            variation: 0,
            seat: false,
            rein: None,
            weapon: 0,
            mods: 0,
        }
    }
}
// One clock for the whole pose, including fast reloads. The hips absorb the
// weight first, the brim follows a few frames later. The boots stay planted.
pub const CATCH: f32 = 0.64;
#[derive(Default)]
struct Heft {
    pull: f32,
    dip: f32,
    catch: f32,
    settle: f32,
    nod: f32,
}
impl Heft {
    fn at(t: f32) -> Self {
        use crate::fall::bump;
        use crate::graphite::smooth;
        Self {
            pull: smooth(0., 0.32, t) * (1. - smooth(0.77, 1., t)),
            dip: bump(t, 0., 0.14, 0.33),
            catch: bump(t, CATCH, 0.687, 0.795),
            settle: bump(t, 0.78, 0.9, 1.),
            nod: bump(t, 0.035, 0.2, 0.43) + bump(t, 0.65, 0.72, 0.86),
        }
    }

    // The far wrist and its ink silhouette share a pivot. Use an arcing
    // reach, a brief held pose, then a much faster stroke into the catch.
    fn far_arm(&self, p: &mut Pen, t: f32, hand: Pt, angle: f32, view: f32) {
        use crate::fall::bump;
        use crate::graphite::smooth;
        let (sn, cs) = angle.sin_cos();
        let free = smooth(0.055, 0.31, t) * (1. - smooth(0.73, 0.94, t));
        let arc = bump(t, 0.06, 0.2, 0.33) + bump(t, 0.73, 0.82, 0.94);
        let sweep = smooth(0.29, 0.49, t);
        let strike = smooth(0.525, CATCH, t);
        let across = -17. - 14. * sweep + 30. * strike;
        let height = 24. - 4. * sweep - strike;
        let rest = (hand.0 + 10. * cs, hand.1 + 10. * sn);
        let wrist = (
            rest.0 + (across - rest.0) * free + self.catch * 3.,
            rest.1 + (height - rest.1) * free + 12. * arc - self.catch * 3.,
        );
        let elbow = (
            wrist.0 * 0.38 - 12. * view.abs() * (1. - free) - free * (8. + 2. * sweep),
            wrist.1 * 0.5 + 12. - 14. * free + 7. * strike * free,
        );
        for (w, col) in [(3.9, W), (2.48, K)] {
            p.line((0., 0.), elbow, w, col);
            p.line(elbow, wrist, w, col);
        }
        if (0.27..0.69).contains(&t) {
            // Turn the painted prop edge-on as it leaves the hip. Let the
            // near silhouette occlude it, instead of fading out in midair.
            let width = smooth(0.27, 0.36, t) * (1. - smooth(0.61, 0.69, t));
            let mut cel = p.pose(wrist.0, wrist.1, width, 1., -1.1 + 1.14*sweep - 0.42*strike);
            let dart = "-10 -5 -4 -3 5 -4 13 0 5 4 -4 3 -10 5 -8 0 Z";
            cel.path(dart, K, 3.3, W);
            cel.path(dart, K, 1.4, K);
            cel.stroke("4 -3 4 3 M 7 -2 10 0 7 2", 1.55, W);
        }
        if free > 0.01 {
            p.dot(wrist.0, wrist.1, free * 3.2, W);
            p.dot(wrist.0, wrist.1, free * 2.23, K);
        }
    }
}

pub fn actor(p: &mut Pen, a: &Actor) {
    let k = a.kind;
    if k != 0 {
        crate::rig::specimen(p, a);
        return;
    }
    let t = a.time;
    p.cel = 1 + ((t * 10.) as u32 % 3) as u8;
    let run = a.run;
    let view = a.angle.sin();
    let stride_scale = 1. - view.abs() * 0.64; // Contact, compression, passing and extension drawn twice, one for each foot.
    let u = a.cycle.rem_euclid(TAU) * 12. / TAU;
    let frame = u as usize % 12;
    let sample = |table: [f32; 12]| {
        let x = u.fract();
        let [a, b, c, d] = [11, 0, 1, 2].map(|i| table[(frame + i) % 12]);
        b + 0.5 * x * (c - a + x * (2. * a - 5. * b + 4. * c - d + x * (3. * (b - c) + d - a)))
    };
    let s = sample([
        0.86, 1., 0.77, 0.38, -0.09, -0.59, -0.86, -1., -0.77, -0.38, 0.09, 0.59,
    ]);
    let lift: f32 = sample([
        0.32, 0., -0.2, -0.74, -1., -0.83, -0.32, 0., 0.20, 0.74, 1., 0.83,
    ]);
    let kick = a.acting.map_or_else(|| impulse(a.recoil), |m| m.kick)
        * [
            0.63, 0.94, 0.66, 0.71, 1.23, 0.24, 0.44, 0.58, 1.14, 0.74, 0.53, 0.28, 0.46, 0.22, 0.74,
            0.28, 1.01, 1.02, 0.23, 1.08, 0.50, 0.51, 0.91, 0.22, 0.65, 0.99, 0.27, 0.73, 0.86, 0.46,
            0.74, 0.52,
        ][a.weapon];
    let hurt = a.hit;
    let atk = a.atk;
    let fall = a.dead;
    let snap = settle(&NECK, hurt);
    let heavy = a.weapon == 15 && a.reload > 0. && fall == 0.;
    let heft = if heavy { Heft::at(a.reload) } else { Heft::default() };
    let sink = 4.2 * heft.dip + 2.7 * heft.pull + 3.6 * heft.catch - 1.8 * heft.settle;
    let bob = run * (-2.5 * lift.abs() + 1.5) + (t * 3.).sin() * 0.9 + atk * 3.
        + if a.seat { 0. } else { sink };
    let weight=if a.weapon==17 && !a.seat {1.-fall}else{0.};
    let tilt = if a.weapon == 17 { 0.155 + 0.14*run } else { 0. } + run * 0.18 * stride_scale
        - hurt * 0.12
        - snap * 0.018
        - kick * 0.134 * a.angle.cos()
        - fall * 0.61
        + 0.15 * heft.dip - 0.085 * heft.pull + 0.14 * heft.catch + 0.07 * heft.settle;
    let brace = impulse((a.recoil + 0.13).min(1.)) * (a.recoil * 8.).min(1.);
    let brace = a.acting.map_or(brace, |m| m.brace);
    let hip = (-2. - brace * 0.51-weight*3., -39. + weight*(2.+run*2.) + bob - snap * 0.33 + brace * 1.47);
    let chest = (
        1. + tilt * 30.,
        -69. + weight*(3.1+run*4.1) + bob + fall * 7. + brace * 1.49 - kick * view * 2.48
            + sink * if a.seat { 0.75 } else { 0.36 },
    );
    if a.seat { /* legs are depth sorted around the saddle */
    } else if let Some(feet) = a.boots {
        crate::boots::legs(p, hip, feet, run, view, sink.max(0.));
    } else {
        for d in [-1., 1.] {
            // Contact, passing, and flight. Feet hit the ground before the body settles.
            let stride = run * s * d;
            let up = (lift * d).max(0.) * run;
            let foot = (
                hip.0
                    + d * (21. - run * 18.)
                    + stride * 30. * stride_scale
                    + d * view.abs() * run * 8.
                    + fall * d * 19.,
                -0.8 + view * stride * 10. - up * 17. - fall * 11. - snap * (0.45 + 0.3 * d),
            );
            let knee = (
                (foot.0 + hip.0) * 0.5 + 1. + d * 4. * (1. - run) + up * 12. * stride_scale + atk * 6.,
                (hip.1 + foot.1) * 0.5 - up * 4.,
            );
            p.line(hip, knee, 2.55, K);
            p.line(knee, foot, 2.4, K);
        }
    }
    let waist = (hip.0 + tilt * 11. + 0.3 - weight*(1.7+2.2*run), (hip.1 + chest.1) * 0.5);
    p.line(hip, waist, 2.65, K);
    p.line(waist, chest, 2.63, K);
    if a.seat {
        p.line(hip, waist, 4.1, W);
        p.line(waist, chest, 4.1, W);
        p.line(hip, waist, 2.65, K);
        p.line(waist, chest, 2.63, K);
    }
    let mut q = p.at(chest.0, chest.1, 1.);
    let gunner = fall == 0.;
    let swing = run * s * 14. * stride_scale;
    // Draw in, hold the hand close for two quick beats, then snap back out.
    let ease = |t: f32| {
        let v = t.clamp(0., 1.);
        v * v * (3. - 2. * v)
    };
    let load = if heavy { heft.pull } else {
        ease((a.reload - 0.06) / 0.25) * (1. - ease((a.reload - 0.72) / 0.27))
    };
    let flick = load * (a.reload * TAU * 2.).sin();
    // Individual reload silhouettes: flip, rack, drum drop, long lever, pulse swell.
    let lift = match a.weapon {
        15 => -1.21 * load + 0.42 * heft.dip - 0.23 * heft.catch + 0.22 * heft.settle,
        17 => -load*0.91+0.085*flick,
        4 | 16 => -load * 0.72 + flick * 0.15,
        0 => -load * 1.13 + flick * 0.27,
        1 => -load * 0.67,
        2 => -load * 1.03,
        3 => -load * 1.38,
        _ => load * (a.reload * TAU).cos() * 0.61,
    };
    if gunner {
        let elbow = (
            -11. - swing * 0.54 + load * 20. - snap * 0.82 + 6. * kick,
            14. - load * 2. - snap * 0.9,
        );
        let hand = (
            -15. + load * 34. - swing * (1. - load) - snap * 1.28,
            27. - load * 13. - snap * 1.74 + flick * 3. - kick * 9.,
        );
        if a.seat && a.weapon == 4 {
            let end = a.rein.unwrap_or((15., 14.));
            let bend = (end.0 * 0.42 - 6., 16. + s * run);
            for (width, col) in [(3.5, W), (2.38, K)] {
                q.line((0., 0.), bend, width, col);
                q.line(bend, end, width, col);
            }
        } else if matches!(a.weapon, 0 | 4) && view > -0.41 {
            q.line((0., 0.), elbow, 2.45, K);
            q.line(elbow, hand, 2.42, K)
        }
    } else {
        q.ink("0 0 16 9 29 7 M 1 0 -13 12 -18 27", 2.34)
    }
    let clock = (t + 1.23).rem_euclid(4.67);
    let mut acting = a.acting.unwrap_or_default();
    if a.acting.is_none() {
        acting.focus = (atk * 2.).max(a.recoil * 2.5).min(1.);
        acting.look = a.costume % 3;
        acting.rear = view < -0.46;
    }
    acting.weapon = a.weapon;
    let blink = crate::fall::bump(clock, 0., 0.066, 0.173) * (1. - 0.71 * acting.focus);
    let head = (
        tilt * 9. + 1. + weight*run*2. - (-a.angle).clamp(0., 1.) * 3.,
        -14. - kick * 1.5 - snap,
    );
    q.line((0., 2.), head, 2.58, K);
    let draw_head = |q: &mut Pen| {
        let mut h = q.pose(
            head.0,
            head.1,
            1.,
            1.,
            tilt * 0.61 + run * s * 0.07 + view * 0.155 - kick * 0.052 + settle(&TURN, hurt)
                + 0.22 * heft.nod + 0.1 * heft.pull,
        );
        if acting.rear && hurt < 0.12 {
            h.shape(
                "-13 0 C -13 -18 13 -19 13 0 Q 12 13 0 13 Q -13 13 -13 0 Z",
                WHITE,
                2.35,
            );
            h.solid("-13 0 Q -6 -9 13 -4 9 2 7 -2 4 5 2 2 -5 7 -4 4 -11 6 Z", K);
            locks(&mut h, a.costume, (t * 5.).sin() + run, acting.brace);
            if a.costume > 0 {
                crate::posse::brim(&mut h, a.costume)
            } else {
                h.shape(
                    "-13 -7 Q -10 -25 -5 -23 -1 -21 5 -24 Q 12 -24 13 -7 Z",
                    WHITE,
                    2.37,
                );
                h.solid("-12 -11 12 -11 13 -6 -12 -5 Z", K);
                h.ink("-24 -12 Q -14 -4 0 -6 Q 19 -5 25 -12", 2.5);
            }
            let glance = crate::graphite::smooth(-0.96, -0.75, view);
            if glance > 0.04 {
                h.dot(10., 2., 1.32 * glance, K);
                h.ink("10 7 13 6", 1.45 * glance)
            }
            h.ink("-12 1 -10 6 -6 4 M -4 3 -3 6", 1.6);
            h.stroke("-8 -17 Q -7 -21 -4 -20", 1.1, G);
        } else {
            portrait(
                &mut h,
                blink,
                hurt,
                kick,
                (t * 5.).sin() + run,
                fall,
                a.variation,
                a.costume,
                acting,
                load,
            );
        }
    };
    // On the far three exposures, tuck the arms under the brim.
    let away = acting.rear && hurt < 0.12;
    if gunner && a.weapon == 18 {
        crate::india::pack(&mut q, away, run);
    }
    if !away {
        draw_head(&mut q)
    }
    if (1..=3).contains(&a.costume) {
        crate::posse::collar(&mut q, a.costume, t, s, run);
    }
    if gunner {
        q.cel = 1 + ((a.variation.wrapping_mul(7)) % 3) as u8;
        let id = a.weapon;
        let carry_weight = if a.seat {
            (1. - crate::graphite::smooth(0., 0.67, acting.focus)).max(run)
        } else {
            run
        };
        let arm_run = carry_weight * (1. - crate::graphite::smooth(0.12, 0.69, a.recoil));
        let revolver = matches!(id, 4 | 16);
        let carry_angle = if revolver {
            if a.seat && view >= -0.48 {
                -0.57 + 0.088 * s
            } else if view < -0.48 {
                -1.12 + 0.08 * s
            } else {
                0.94 + 0.085 * s + view * 0.22
            }
        } else if id == 17 {
            0.115 + 0.028*s + view*0.42
        } else if view < -0.46 {
            -1.02 + 0.032 * s + 0.18 * a.angle.cos()
        } else if view > 0.6 {
            1.18 + 0.19 * s
        } else {
            0.52 + s * 0.16 + view * 0.36
        };
        let aim = (a.angle * (1. - arm_run) + arm_run * carry_angle) * (1. - load);
        let off = id == 16 && a.acting.map_or(a.variation % 2 == 0, |m| m.offhand);
        let lead = if off { 0.17 * kick } else { kick };
        let carry = aim - hurt * 0.92 + load * 0.83 + lift;
        // Anticipation, two wrist-centred turns, then a small settling overshoot.
        // The other hand starts later. Arm positions never use a spinning basis.
        let twirl = |u: f32| {
            let phase = (u - 0.129) / 0.634;
            -2. * TAU * ease(phase) + 0.39 * crate::fall::bump(u, 0.03, 0.145, 0.25)
                - 0.25 * crate::fall::bump(u, 0.65, 0.78, 0.94)
        };
        let turn = if revolver { twirl(a.reload) } else { 0. };
        let pitch = a.angle.cos().abs().max(0.12);
        let ang = if id == 23 {
            carry - 0.72 * load + 0.56 * lead
        } else {
            carry - lead * (match id {4=>0.60,16=>0.47,17=>0.123,2=>0.30,20=>0.24,_=>0.277}) * pitch
        };
        let (sn, cs) = ang.sin_cos();
        let high = (-aim.sin()).max(0.);
        let (hx, hy) = grasp(id, aim);
        let hand = if heavy {
            (
                hx - 7. * load + 4. * heft.catch - 3. * heft.dip,
                hy + 13. * load + 5. * heft.dip - 4. * heft.catch
                    + arm_run * 2. - 5. * heft.settle,
            )
        } else if id==17 {
            (hx-3.8*load-6.1*lead*cs,hy-4.*load-lead*sn*5.5+arm_run*(s*1.15-2.))
        }else if revolver {
            let home = if id == 16 { 33. } else { 29. };
            let pull = if id == 16 { 8.1 } else { 6.9 };
            (
                (hx - lead * cs * pull) * (1. - load) + home * load,
                (hy - lead * sn * pull + arm_run * 2.) * (1. - load) + load * (10. + 5. * flick),
            )
        } else {
            (
                hx - load * 9. - lead * cs * 6.3,
                hy + load * 7. - lead * sn * 6.3 + arm_run * 2.,
            )
        };
        if id == 18 {
            let mut hose = |w, c| {
                q.quad(
                    (-9., 22.),
                    (hand.0 * 0.14, hand.1 + 36.),
                    (hand.0 - 2., hand.1 - 4.),
                    w,
                    c,
                )
            };
            hose(4.1, W);
            hose(2.42, K);
        }
        let elbow = (
            hand.0 * 0.47 - 2. - weight*6. + 11. * high + 5. * view.abs(),
            (hand.1 + 4.) * 0.5 + 4. + lead * 4.8 + high * 2. + 6. * heft.pull,
        );
        q.line((0., 0.), elbow, 2.55, K);
        q.line(elbow, hand, 2.49, K);
        if heavy {
            heft.far_arm(&mut q, a.reload, hand, ang, view);
        } else if id == 16 {
            // Separate wrists, one shoulder girdle. Keep the other pistol
            // on its sight line instead of mirroring every firing pose.
            let trail = if off { kick } else { 0.13 * kick };
            let other = carry - trail * 0.49 * pitch;
            let (s2, c2) = other.sin_cos();
            let turn2 = -twirl((a.reload - 0.077).max(0.) * 1.06);
            let (dx, dy) = twin_wrist(aim);
            let pt = (
                (hx + dx - 8.2 * trail * c2) * (1. - load) - load * 31.,
                (hy + dy - 8.2 * trail * s2 + arm_run * 2.) * (1. - load) + load * (10. - 4. * flick),
            );
            let joint = (pt.0 * 0.37 - 7., pt.1 * 0.48 + 9. + trail * 4.);
            q.line((0., 0.), joint, 2.42, K);
            q.line(joint, pt, 2.35, K);
            held(
                other,
                &mut q.pose(
                    pt.0 + 3. * c2 + 3. * s2,
                    pt.1 + 3. * s2 - 3. * c2,
                    1.,
                    1.,
                    other + turn2,
                ),
                id,
                a.reload,
                a.mods,
                if off { a.recoil } else { 0. },
                a.style,
                a.hold,
                if off { a.flash_age } else { 9. },
                a.variation,
            );
        } else if !matches!(id, 0 | 4) || (view <= -0.41 && !a.seat) {
            let d = if id == 17 {
                19.
            } else if matches!(id, 0 | 4) {
                2.
            } else {
                10.
            };
            let support = if id == 17 {
                (hand.0 + 8. * cs + 14. * sn, hand.1 + 8. * sn - 14. * cs)
            } else {
                (hand.0 + d * cs, hand.1 + d * sn)
            };
            let bend = (
                support.0 * 0.38 - 12. * view.abs(),
                support.1 * 0.5 + 12. - load * 9.,
            );
            q.line((0., 0.), bend, 2.4, K);
            q.line(bend, support, 2.42, K)
        }
        held(
            ang,
            &mut q.pose(
                hand.0 + 3. * cs + 3. * sn,
                hand.1 + 3. * sn - 3. * cs,
                1.,
                1.,
                ang + turn,
            ),
            id,
            a.reload,
            a.mods,
            if off { 0. } else { a.recoil },
            a.style,
            a.hold,
            if off { 9. } else { a.flash_age },
            a.variation,
        );
        if heavy {
            let u = crate::fall::bump(a.reload, CATCH, 0.67, 0.745);
            if u > 0. {
                let mut cel = q.pose(hand.0, hand.1, 1., 1., ang);
                cel.stroke("-9 -11 23 -11", 2.6 * u, W);
                cel.ink("-19 4 -23 9 M -23 -7 -29 -9 M -21 -2 -30 1", 1.8 * u);
            }
        } else if revolver && (0.22..0.69).contains(&a.reload) {
            let mut arc = q.pose(hand.0, hand.1, 1., 1., ang + turn);
            arc.ink("25 6 Q 23 18 10 23 M 25 12 Q 22 22 15 24", 1.);
        } else if !revolver && load > 0.2 {
            let u = (a.reload - 0.08).max(0.);
            let mut guide = q.pose(hand.0 + 2., hand.1, 1., 1., ang);
            if u < 0.37 {
                guide.stroke("9 5 Q 17 6 20 2 M 16 8 20 6", 0.94, K)
            } else if u > 0.59 {
                guide.ink("5 6 9 10 M 9 4 15 6", 1.)
            }
        }
        if !heavy && !revolver && a.reload > 0.13 && a.reload < 0.8 {
            let frame = (((a.reload - 0.13) / 0.67) * if id == 0 { 2. } else { 1. }).fract() * 7.;
            let poses = [
                (-15., 19.),
                (-10., 18.),
                (-6., 14.),
                (-1., 10.),
                (1., 8.),
                (4., 5.),
                (3., 2.),
            ];
            let i = (frame as usize).min(6);
            let j = (i + 1).min(6);
            let f = frame.fract();
            let pos = (
                poses[i].0 + (poses[j].0 - poses[i].0) * f,
                poses[i].1 + (poses[j].1 - poses[i].1) * f,
            );
            let sc = 0.59
                * crate::graphite::smooth(0., 0.54, frame)
                * (1. - crate::graphite::smooth(5.3, 7., frame));
            shell(
                &mut q.pose(
                    hand.0 + pos.0,
                    hand.1 + pos.1,
                    sc,
                    sc,
                    ang + frame as f32 * 0.28,
                ),
                id,
                true,
            )
        }
    }
    if away {
        draw_head(&mut q)
    }
}

// All muzzle art is in the local space of the held drawing. The first
// exposure is on the aim line. The second snaps up, the last one settles.
pub const SOCKET: [Pt; 32] = [
    (28., -3.),
    (35., -4.),
    (31., -1.),
    (43., -1.),
    (30., -2.),
    (39., -3.),
    (32., -4.),
    (24., -4.),
    (34., -3.),
    (48., -3.),
    (31., -4.),
    (40., -4.),
    (36., -2.),
    (35., -3.5),
    (44., -4.5),
    (46., -4.),
    (26., -4.),
    (47., -5.),
    (39., -5.),
    (33., -5.),
    (40., -4.),
    (44., -4.),
    (48., -4.),
    (26., 0.),
    (36., -6.),
    (33., -5.),
    (39., -4.),
    (31., -2.),
    (38., -4.),
    (39., -4.),
    (33., -6.),
    (41., -4.),
];
pub fn grasp(id: usize, a: f32) -> Pt {
    let depth = a.sin().abs();
    if id == 17 {
        return (8. + depth * 7., 34. + a.sin() * 4.);
    }
    let reach = if id == 4 {
        30.
    } else if id == 17 {
        9.
    } else if matches!(id, 0 | 4 | 16 | 19 | 23 | 24 | 28 | 30) {
        27.
    } else {
        19.5
    };
    let high = (-a.sin()).max(0.);
    (
        reach * a.cos() + 2. + depth.powi(4) * (14. + 11. * high),
        6. - 3. * depth * depth
            + if id == 17 {
                14.
            } else if id == 18 {
                8.
            } else {
                0.
            }
            + a.sin() * (reach - 4. * high),
    )
}
/// In profile the far arm sits lower. Looking along the trail the wrists
/// separate to opposite sides of the body. Share this pose with the effects.
pub fn twin_wrist(angle: f32) -> Pt {
    let (s, c) = angle.sin_cos();
    let front = crate::graphite::smooth(0.55, 0.96, s.abs());
    let (x, y) = (-8. * c - 12. * s, -8. * s + 12. * c);
    let spread = (2. * grasp(16, angle).0).clamp(34., 52.);
    (x - (spread + x) * front, y + (4. - y) * front)
}

pub fn impulse(r: f32) -> f32 {
    let u = (1. - r).clamp(0., 1.) * 8.;
    let k = u.min(7.) as usize;
    let a = [0., 0.24, 0.91, 1., 0.61, 0.18, -0.097, -0.032, 0.];
    a[k] + (a[k + 1] - a[k]) * (u - k as f32)
}
pub const FLAMES: [&str; 12] = [
    "BLOOM", "FORK", "CROWN", "EMBER", "SNAP", "FAN", "HALO", "WRAITH", "RIFT", "BY GUN", "TORCH",
    "NOVA",
];
#[cfg(test)]
pub fn firing(p: &mut Pen, id: usize, load: f32, mods: u16, flash: f32, kind: u8, hold: u8, age: f32) {
    held(0., p, id, load, mods, flash, kind, hold, age, 0)
}
// Standing, three-quarter and end-on cels share exactly the same projected
// tip with the tracer. The front view has an open end, the rear a long ridge.
pub fn socket(id: usize, theta: f32) -> Pt {
    let depth = theta.sin().abs();
    let (x, y) = SOCKET[id];
    let scale = 1. - if matches!(id, 4 | 16) { 0.19 } else { 0.27 } * depth * depth;
    (x * scale, y)
}
pub fn held(
    theta: f32,
    p: &mut Pen,
    id: usize,
    load: f32,
    mods: u16,
    flash: f32,
    kind: u8,
    hold: u8,
    age: f32,
    take: u32,
) {
    let (x, y) = socket(id, theta);
    let scale = x / SOCKET[id].0;
    if id == 23 {
        if age > 0.16 || load > 0. {
            gun(&mut p.at(0., 0., scale), id, load, mods)
        }
        return;
    }
    if matches!(id, 4 | 16) {
        let straighten =
            crate::graphite::smooth(0., 0.22, load) * (1. - crate::graphite::smooth(0.76, 1., load));
        let sx = scale + (1. - scale) * straighten;
        gun(&mut p.pose(0., 0., sx, 1., 0.), id, load, mods)
    } else {
        gun(&mut p.pose(0., 0., scale, 1., 0.), id, load, mods);
    }
    if id == 27 {
        return;
    }
    let age = if age > 1. && flash > 0. {
        (1. - flash) / 6.9
    } else {
        age
    };
    if kind == 9 && crate::book::RACK.contains(&id) {
        field_flash(&mut p.at(x,y,1.),id,age,take);
        return;
    }
    let duration = [0.093, 0.155, 0.236][hold as usize];
    if age >= duration {
        return;
    }
    let k = if kind == 9 {
        [
            5, 2, 3, 8, 7, 4, 1, 1, 6, 8, 2, 3, 7, 10, 11, 5, 0, 5, 10, 11, 1, 3, 8, 0, 5, 2, 6, 0, 9,
            10, 7, 4,
        ][id]
    } else {
        kind
    };
    let u = age / duration;
    let weight = [
        1.04, 1.27, 0.90, 1.21, 1.13, 0.85, 0.98, 1.12, 1.27, 1.05, 0.96, 0.91, 1.11, 0.76, 1.0, 0.86,
        1., 1.08, 1.19, 1.37, 0.93, 1.08, 1.24, 0., 1., 1.26, 0.78, 0., 1.11, 1.21, 1.02, 1.09,
    ][id];
    let stretch = if hold == 2 { 1.29 } else { 1. };
    let cell = (u * 7.).floor() as u32;
    let key = (crate::ink::noise(take) % 65521) + id as u32 * 57;
    let k = if kind == 9 {
        let take = key % 3;
        match (id, take) {
            (_, 0) => k,
            (17, 1) => 3,
            (17, _) => 8,
            (18, _) => 10,
            (8, 1) => 2,
            (8, _) => 11,
            (4 | 16, 1) => 4,
            (4 | 16, _) => 0,
            (2, 1) => 1,
            (2, _) => 5,
            (_, 1) => 7,
            _ => 6,
        }
    } else {
        k
    };
    let flip = if rnd(key + 1) < 0.5 { -1. } else { 1. };
    let mut q = p.pose(
        x,
        y,
        stretch * weight * (0.85 + 0.28 * rnd(key + cell)),
        flip * weight * (0.9 + 0.22 * rnd(key + 43 + cell)),
        0.048 * (rnd(key + cell * 7) - 0.5),
    );
    q.cel = 1 + (key + cell) as u8 % 3;
    // Loose sheets break away from the core at successive exposures.
    if u < 0.75 {
        let mut s = q.at(0., 0., (1. - u) * 0.93);
        let brush = [
            "1 -2 Q 12 -14 22 -19 17 -10 39 -13 21 -5 47 2 1 2 Z",
            "1 -3 14 -6 57 -26 33 -11 82 -15 28 -3 17 6 Z",
            "3 0 Q 22 -12 39 -10 26 -6 49 -3 18 5 Z M 27 9 58 11 39 15 Z",
            "8 0 24 -9 65 -3 24 -4 41 4 Z M 48 -8 99 -11 69 -6 Z",
        ];
        s.solid(brush[((cell + key) % 4) as usize], WHITE);
    }
    // Keep the ignition fast. The exposure control only stretches the burn.
    let decay = if u < 0.12 {
        u * 1.57
    } else {
        0.1884 + (u - 0.12) * 0.922
    };
    let life = [
        0.079, 0.068, 0.073, 0.082, 0.049, 0.108, 0.126, 0.129, 0.097, 0.1, 0.1, 0.1,
    ][k as usize];
    flame(
        &mut q.at(0., 0., if k < 5 { 1.36 } else { 1. }),
        k,
        decay * life,
    );
    crate::pulse::jet(&mut q, id, 0.088 * decay);
}
// Draw each shape in barrel space. A two-frame filament leaves the lip.
// The rest of the exposure blooms, tears and curls in place.
pub fn flame(p: &mut Pen, kind: u8, t: f32) {
    if kind == 10 || kind == 11 {
        if !(0.0..0.1).contains(&t) {
            return;
        }
        let u = t * 10.;
        let cel = (u * 10.) as u32;
        let alive = 1. - crate::graphite::smooth(0.38, 1., u);
        let mut q = p.at(0., 0., alive * (0.8 + 0.25 * (u * 6.).sin()));
        q.cel = 1 + (cel % 3) as u8;
        crate::action::glow(&mut q, 24., 0., 98., 0.56);
        let w = 0xffffffff;
        if kind == 10 {
            let mut v = q.pose(0., 0., 1.04 + 0.18 * (u * 14.).sin(), 1., 0.);
            v.solid("0 -3 Q 15 -8 21 -26 Q 23 -19 21 -11 Q 38 -26 73 -21 Q 58 -18 52 -10 112 -4 77 1 Q 90 2 101 8 48 8 Q 56 18 74 20 Q 41 23 25 12 27 26 13 14 0 3 Z",w);
            v.stroke("20 -12 Q 32 -34 64 -27 M 27 14 Q 59 35 88 19", 2.4, w);
            v.stroke("23 6 Q 48 1 57 5 M 30 -7 60 -10", 1.7, 0xffceced2);
        } else {
            let mut v = q.pose(23., 0., 1., 0.85, u * 0.64);
            for i in 0..14 {
                let r = 0.43 + 0.57 * rnd(i + cel * 11);
                let mut ray = v.pose(0., 0., r, 1., i as f32 * 0.449);
                ray.solid("4 -6 22 -6 69 -1 30 3 15 6 4 5 Z", w);
            }
            v.dot(0., 0., 23., w);
            v.ring(0., 0., 31. + u * 38., 2.7, w)
        }
        return;
    }
    if kind >= 5 {
        flourish(p, kind, t);
        return;
    }
    let i = kind as usize;
    let life = [0.079, 0.068, 0.073, 0.082, 0.049][i];
    if t < 0. || t >= life {
        return;
    }
    let u = t / life;
    let fire = 0xffffffff;
    let core = (1. - u * u).max(0.);
    let k = if u < 0.22 {
        0.78 + u
    } else {
        1. - (u - 0.22) * 0.96
    };
    let stretch = 1. + 0.18 * (u * 5.).sin();
    crate::action::glow(p, 8., 0., [44., 39., 58., 36., 29.][i] * k, 0.65 * core);
    if t < 0.034 {
        let span = [65., 76., 53., 46., 83.][i] * (1. - (t / 0.034).powi(2));
        let mut h = p.pose(0., 0., span / 70., 1., 0.);
        h.solid("0 -0.82 27 -1.2 70 0 36 0.65 0 0.97 Z", fire)
    }
    let mut q = p.pose(0., 0., k * stretch, k * (1. + 0.19 * (u * 7.).sin()), 0.);
    match i {
        0 => {
            q.solid("0 -2 Q 6 -2 9 -7 8 -13 16 -7 Q 20 -7 27 -12 24 -5 Q 31 -2 36 0 25 3 29 8 Q 18 5 17 7 11 14 10 8 Q 7 4 0 2 Z",fire);
            q.solid("3 -4 1 -10 6 -6 Z M 21 8 26 14 21 12 Z", fire);
        }
        1 => {
            q.solid("0 -1.65 Q 10 -4 12 -11 16 -6 Q 21 -11 33 -13 Q 23 -7 19 -2 12 0 Q 22 1 28 6 39 12 Q 22 9 13 6 11 10 6 4 0 1.6 Z",fire);
            q.stroke("22 -2 Q 28 -1 35 -5 M 7 6 9 13", 1.32, fire);
        }
        2 => {
            q.solid("0 -2 7 -5 3 -14 12 -9 16 -21 19 -9 32 -16 24 -5 40 -3 30 1 38 8 21 5 27 17 15 9 12 20 10 8 1 13 6 4 0 2 Z",fire);
            q.solid("4 -19 8 -16 8 -12 Z M 27 9 36 16 30 14 Z", fire);
        }
        3 => {
            q.solid(
                "0 -1.6 Q 10 -5 8 -9 Q 14 -5 16 -6 Q 25 -4 22 0 Q 24 7 15 6 10 10 Q 10 4 0 2 Z",
                fire,
            );
            for n in 0..10 {
                let a = (rnd(115 + n) - 0.5) * 1.5;
                let dist = 18. + rnd(n + 21) * 14. + u * 25.;
                let mut d = q.pose(dist * a.cos(), dist * a.sin(), 1., 1., a);
                d.solid("-5 0 1 -1.4 3 0 0 1 Z", fire);
            }
        }
        _ => {
            q.solid(
                "0 -1.8 6 -3 3 -14 11 -4 25 -8 17 -1 32 1 14 3 11 11 8 4 0 1.8 Z",
                fire,
            );
        }
    }
    if u > 0.42 && i != 4 {
        let mut d = p.pose(7. + 14. * u, -4. - 9. * u, core, core, -0.45);
        d.stroke("0 0 Q 3 -6 9 -3 Q 14 0 17 -5", 1.35, 0xffeeedf1)
    }
}

// Four distinct sets of marks. The base is pinned even when the blast lifts.
fn flourish(p: &mut Pen, kind: u8, t: f32) {
    let life = match kind {
        5 => 0.108,
        6 => 0.126,
        7 => 0.129,
        _ => 0.097,
    };
    if t < 0. || t >= life {
        return;
    }
    let u = t / life;
    let snap = (1. - (u * 2.7).min(1.)).powi(2);
    let flare = (0.87 + 0.21 * (u * 6.).sin()) * (1. - crate::graphite::smooth(0.42, 1., u));
    let w = 0xffffffff;
    let a = 0xffb2b2b9;
    crate::action::glow(p, 15., 0., (88. + 26. * u) * flare, 0.79 * (1. - u * u));
    if snap > 0.01 {
        p.solid("0 -2 23 -2 73 0 12 1 Z", w)
    }
    let mut q = p.at(0., 0., flare.max(0.016));
    match kind {
        5 => {
            // A broad white palm opening into torn brush tips.
            q.solid("0 -3 Q 14 -6 8 -30 21 -16 21 -41 34 -17 59 -34 42 -10 72 -7 53 2 65 17 37 11 42 32 22 17 13 29 9 10 0 3 Z",w);
            for j in 0..9 {
                let angle = (j as f32 - 4.) * (0.234 + 0.12 * u);
                let r = 23. + rnd(j + 67) * 24. + u * 54.;
                let mut k = q.pose(r * angle.cos(), r * angle.sin(), 1., 1., angle);
                k.solid("-6 0 2 -2 16 -1 5 2 Z", w);
            }
            q.stroke(
                "25 -19 20 -8 M 34 7 47 11 M 35 -9 48 -21 M 18 12 24 19",
                1.47,
                0xffadadb4,
            );
        }
        6 => {
            // A rolling, hollow shock front. The outer half breaks away first.
            q.solid("0 -3 13 -5 21 -20 20 -6 52 0 22 5 23 17 14 6 0 3 Z", w);
            for j in 0..2 {
                let mut k = p.pose(18. + u * 39. - j as f32 * 13., 0., 0.52, 1., -0.053);
                let r = 13. + (1. - (1. - u).powi(3)) * 36. - j as f32 * 9.;
                crate::action::arc(
                    &mut k,
                    r,
                    -2.24 + u,
                    4.52 - 1.8 * u,
                    (9. - 4. * j as f32) * flare,
                    w,
                );
                crate::action::arc(&mut k, r + 6., -1.48 + u, 1.62, 2. * flare, w);
                crate::action::arc(&mut k, r, 2.84, 0.95, 3. * flare, w);
            }
        }
        7 => {
            // A broad smoke tongue. A white coil peels off the top.
            let mut k = q.pose(0., 0., 1., 1., -u * 0.51);
            k.solid("0 -3 C 19 0 8 -27 34 -24 Q 26 -20 23 -9 C 45 -9 35 -37 63 -37 Q 48 -26 57 -18 Q 71 -4 76 -19 Q 77 6 56 3 C 33 4 39 29 14 22 Q 26 15 19 11 Q 13 5 0 3 Z",w);
            k.stroke(
                "9 0 C 33 10 42 -10 49 -17 M 33 10 Q 37 4 50 1",
                2.3,
                0xffb4b4c0,
            );
            let mut s = p.pose(46. + 23. * u, -21. - 37. * u, flare, flare, -u * 3.);
            s.stroke("-17 5 C 2 20 16 -18 -3 -15 C -20 -15 -10 5 0 -4", 3.5, w);
            s.dot(17., -9., 3., w);
        }
        _ => {
            // A black ink print with a paper-white lightning fracture.
            q.solid("1 -2 14 -11 9 -33 25 -17 45 -47 38 -18 76 -27 51 -5 69 15 44 10 51 29 29 13 16 39 16 13 1 3 Z",a);
            q.solid(
                "-2 -3 19 -4 31 -22 28 -6 57 -14 40 -1 58 9 31 4 21 23 22 5 0 3 Z",
                w,
            );
            q.stroke("0 0 19 0 33 -10 30 -3 59 -9 M 20 4 32 15", 1.64, w);
            q.solid(
                "39 15 49 36 42 30 Z M 30 -29 36 -47 31 -40 Z M 59 -15 85 -25 64 -13 Z",
                a,
            );
        }
    }
}

// Each drawing stays locked to the moving wrist. Adjacent frames reveal
// different sheets of ink, then let the thin ends hang for one exposure.
fn field_flash(p:&mut Pen,id:usize,age:f32,take:u32) {
    let (duration,core,tear,flare)=match id{
        // Wide white flower with a separate, broken rim.
        4=>(0.147,"-2 -3 Q 12 -6 20 -23 20 -10 48 -17 35 -7 70 -3 43 3 49 13 27 10 28 21 Q 16 9 0 4 Z",
           "9 -12 Q 29 -30 44 -25 M 28 21 Q 46 24 54 13 M 56 4 82 1",77.),
        // A pair of short, ragged tongues.
        2=>(0.068,"-1 -2 13 -6 39 -11 25 -2 46 4 20 4 24 10 0 3 Z",
           "18 -10 30 -16 M 35 10 48 11",41.),
        20=>(0.081,"-1 -1 20 -4 36 -10 31 -4 82 -1 35 2 41 8 16 4 0 2 Z",
           "30 -6 57 -9 M 55 3 93 2",49.),
        // A rolling fan.
        8=>(0.172,"0 -4 Q 9 -19 14 -25 16 -16 37 -35 31 -14 60 -22 42 -5 69 1 38 8 52 21 24 16 34 31 12 17 0 5 Z",
           "10 -27 19 -38 M 35 -21 53 -32 M 42 16 66 26 M 22 29 38 39",91.),
        14=>(0.116,"0 -4 26 -7 49 -19 44 -9 74 -12 60 -5 86 0 50 7 53 13 25 9 1 3 Z",
           "26 -11 58 -22 M 42 16 71 13 M 70 -6 92 -6",68.),
        16=>(0.097,"-1 -2 17 -5 19 -17 24 -5 54 0 24 3 20 14 16 5 0 2 Z",
           "18 -20 20 -25 M 32 6 51 8",50.),
        // Strobing forks on a sustained core.
        17=>(0.071,"0 -5 23 -5 57 -13 35 -3 79 1 35 3 56 12 23 6 0 4 Z",
           "21 -10 45 -17 M 38 12 66 14 M 56 -3 89 -1",60.),
        // The long connected plume is drawn in world space.
        _=>(0.119,"-3 -2 Q 8 -10 19 -4 Q 26 -1 31 -7 Q 26 6 12 5 0 2 Z",
            "6 -6 Q 13 -11 23 -7",41.)
    };
    if age>=duration{return}
    let u=age/duration;
    let frame=((u*5.) as usize).min(4);
    let key=crate::ink::noise(take.wrapping_add(id as u32*7))%64327;
    let width=[0.63,1.,0.88,0.64,0.28][frame]*(0.88+0.22*rnd(key));
    let height=[0.58,0.96,1.07,0.66,0.31][frame]*(0.8+0.41*rnd(key+1));
    let side=if key%2==0{1.}else{-1.};
    crate::action::glow(p,12.,0.,flare*(1.-u*0.42),0.76*(1.-u*u));
    let mut q=p.pose(0.,0.,width,height*side,(rnd(key+frame as u32)-0.5)*0.127);
    q.cel=1+(key as u8).wrapping_add(frame as u8)%3;
    q.solid(core,WHITE);
    if frame>0 && frame<4{
        q.stroke(tear,if id==4||id==8{2.35}else{1.62},WHITE);
    }
    if frame>=2{
        for k in 0..3{
            let x=19.+rnd(key+k*5)*27.+u*24.;
            let y=(rnd(key+k*7+1)-0.5)*flare*0.55;
            p.line((x,y),(x+3.+rnd(key+k)*10.,y*1.1),1.45,WHITE);
        }
    }
}

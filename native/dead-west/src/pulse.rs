//! Flight and contact cels. Sample the path in simulation time, including
//! homing turns. A ricochet starts a new stroke at the wall.
use crate::{action::glow, graphite::smooth, ink::*, range::*};
const MILK: u32 = 0xffffffff;
const BLACK: u32 = 0xff07070a;
#[derive(Clone, Debug)]
pub struct Track {
    points: [V; 19],
    len: usize,
}
impl Default for Track {
    fn default() -> Self {
        Self {
            points: [ZERO; 19],
            len: 0,
        }
    }
}
impl Track {
    pub fn push(&mut self, p: V) {
        self.points.rotate_right(1);
        self.points[0] = p;
        self.len = (self.len + 1).min(self.points.len());
    }
    pub fn clear(&mut self) {
        self.len = 0
    }
}
// Seven ink families, with the nib, stroke length and cadence set per drawing.
const NIB: [f32; 32] = [
    4.4, 2.2, 3.1, 4.1, 6.6, 2.7, 3.5, 3., 5.7, 3.8, 4.5, 2.6, 3.5, 2.95, 4.9, 3.26, 3.3, 3.95, 6.5,
    5.85, 3.16, 4.24, 5.11, 2.4, 4.67, 3.24, 3.77, 6.95, 5.08, 5.41, 3.82, 4.73,
];
pub fn flight(p: &mut Pen, f: &Fight) {
    let id = f.t.gun;
    for s in &f.shots {
        let dist = (s.p - s.origin).len();
        if dist < 1. {
            continue;
        }
        if id == 23 || id == 27 {
            // The thin silver wake follows recorded positions, including
            // around a deflection. Track::clear clips it at a rebound.
            let mut last = s.p;
            let count = s.track.len.min(7);
            for j in 0..count {
                let pt = s.track.points[j];
                let u = 1. - j as f32 / count as f32;
                let width = if id == 23 { 1.4 } else { 2.6 };
                let normal = (pt - last).unit().normal() * (u * 2.);
                p.l(last.0, last.1, pt.0, pt.1, width * u + 0.42, MILK);
                if id == 27 {
                    p.l(
                        last.0 + normal.0,
                        last.1 + normal.1,
                        pt.0 + normal.0,
                        pt.1 + normal.1,
                        u + 0.3,
                        0xffbbbbbb,
                    );
                }
                last = pt;
            }
            let mut pen = p.pose(s.p.0, s.p.1, 1., 1., s.v.angle());
            let spin = dist * 0.042;
            if id == 23 {
                pen.l(-21., 0., 0., 0., 1.5, MILK);
                let mut knife = pen.pose(0., 0., 1., 1., spin);
                knife.shape(
                    "-14 -1 -5 -1 -4 -4 -2 -2 9 -2 17 0 9 2 -2 2 -4 4 -5 1 -14 1 Z",
                    W,
                    1.,
                );
                knife.ink("-11 0 -4 0", 1.6);
            } else {
                let mut wheel = pen.pose(0., 0., 1., 1., spin);
                wheel.star(0., 0., 15., 12, 0.68, 0., W, 1.);
                wheel.oval(0., 0., 8., 8., K, 0., 0);
                wheel.ring(0., 0., 4., 1.5, W);
                wheel.dot(0., 0., 1.7, W);
            }
            continue;
        }
        if id == 18 {
            let mut end = s.p;
            for j in 0..s.track.len {
                let at = s.track.points[j];
                let t = 1. - j as f32 / s.track.len as f32;
                let bend =
                    (at - end).unit().normal() * (t * (f.time * 28. + j as f32 * 1.53).sin() * 3.);
                let spot = at + bend;
                p.l(end.0, end.1, spot.0, spot.1, 13. * t + 1., 0xffceced1);
                p.l(end.0, end.1, spot.0, spot.1, 7. * t + 1., MILK);
                end = spot;
            }
            let u = (dist / 324.).min(1.);
            let a = (dist * 0.04 + f.time * 27.).sin();
            let mut q = p.pose(s.p.0, s.p.1, 1., 1., s.v.angle());
            glow(&mut q, 0., 0., 33., (1. - u * u) * 0.49);
            let mut r = q.pose(0., 0., 0.5 + 1.3 * u, 0.49 + u * 1.55, 0.24 * a);
            r.solid("-55 1 Q -13 -2 -23 -13 C -16 -8 0 -18 5 -8 Q 15 -9 11 0 Q 16 9 1 11 Q -4 18 -18 8 Q -8 6 -55 1 Z",0xffb2aca5);
            r.solid(
                "-47 0 Q -15 0 -13 -9 Q -6 -3 -2 -7 C 11 -9 9 7 0 6 -15 9 -11 4 Z",
                MILK,
            );
            continue;
        }
        let tail = match (f.print.trail, id) {
            (0, 13) => 7,
            (0, 14) => 5,
            (0, 15) => 6,
            (choice, _) => choice,
        };
        let strength = f.print.power as usize;
        let factor = [0.64, 1., 1.4][strength];
        let w = NIB[id]
            * (if s.crit { 1.48 } else { 1.21 })
            * factor
            * [1., 1.34, 0.98, 1.11, 1.04, 0.92, 1.15, 0.79][tail as usize];
        let len = match tail {
            1 => 18,
            2 => 12,
            3 => 15,
            4 => 7,
            5 => 16,
            6 => 13,
            7 => 11,
            _ => [
                10, 5, 7, 13, 9, 6, 9, 8, 8, 13, 7, 5, 12, 8, 14, 11, 8, 10, 6, 9, 7, 10, 15, 3, 12, 5,
                7, 4, 9, 6, 8, 11,
            ][id],
        };
        let count = s.track.len.min(match strength {
            0 => (len * 3 / 5).max(4),
            2 => len + 4,
            _ => len,
        });
        let tick = (f.time * 28.) as u32;
        let phase = 0.53 * tick as f32 + 0.02 * s.origin.1;
        let mut last = s.p;
        for j in 0..count {
            let t = (j + 1) as f32 / count as f32;
            let a = 1. - t * 0.96;
            let b = s.track.points[j];
            let n = (last - b).unit().normal();
            let wob = (t * 11. - phase).sin()
                * t
                * match id {
                    4 | 12 => 5.,
                    7 | 10 => 2.1,
                    _ => 0.9,
                };
            let pt = b + n * match tail {
                1 => wob * 0.4,
                2 => t * (phase + t * 8.).sin() * 5.1,
                3 => t * (phase * 2. + t * 23.).sin() * 2.5,
                _ => wob,
            };
            let line = |p: &mut Pen, offset: f32, w: f32, c: u32| {
                let v = last + n * offset;
                let z = pt + n * offset;
                p.l(v.0, v.1, z.0, z.1, w, c)
            };
            // A silver under-stroke keeps a white path visible on the bleached field.
            let silver = 0xffb7bac3;
            if j % 5 != 4 {
                line(p, 1.35 + w * a * 0.32, w * a * 0.61 + 0.85, silver)
            }
            if strength == 2 && j < 4 {
                line(p, -w * 0.3, w * (1. - t) + 1., MILK);
            }
            let shape = tail;
            if shape != 0 {
                let u = j as f32 / count as f32;
                match shape {
                    1 => {
                        line(p, 0., (w * a * a * 1.36).max(1.), MILK);
                        if j % 4 != 0 {
                            line(p, -3. - u * 3., 1. + a, MILK)
                        }
                    }
                    2 => {
                        line(p, -3.7 - u * 3., (w * a * 0.65).max(0.65), MILK);
                        line(p, 3.3 + u * 4., (w * a * 0.73).max(0.6), MILK);
                    }
                    3 => {
                        line(p, 0., (a * w * 0.78).max(0.6), MILK);
                        let q = (j as u32) * 131 + tick % 5;
                        for i in 0..2 {
                            let d = (rnd(q + i * 31) - 0.5) * u * 26.;
                            if rnd(q + 17 * i) > 0.27 {
                                line(p, d, 0.6 + 1.6 * a, MILK)
                            }
                        }
                    }
                    5 => {
                        // Two woven curves pinch together at each half period.
                        let braid = |j: usize| {
                            let x = j as f32 / count as f32;
                            x * (1. - x) * 29. * (x * 11.3 - phase * 0.7).sin() * factor
                        };
                        for side in [-1., 1.] {
                            let from = last + n * (side * braid(j));
                            let to = pt + n * (side * braid(j + 1));
                            p.l(from.0, from.1, to.0, to.1, w * a * 0.66 + 0.77, MILK);
                        }
                    }
                    6 => {
                        // A train of hollow pressure rings.
                        line(p, 0., 0.74 + a, MILK);
                        if j % 3 == 1 {
                            let mut ring = p.pose(pt.0, pt.1, 1., 1., (last - pt).angle());
                            ring.oval(
                                0.,
                                0.,
                                1.1 + a * w * 0.38,
                                1.4 + a * w * 1.84,
                                0,
                                1.29 * factor,
                                MILK,
                            );
                        }
                    }
                    7 => {
                        // The afterimage splinters into small calligraphic blades.
                        line(p, 0., a * w * 0.77 + 0.62, MILK);
                        let b = last
                            + n * ((if j % 2 == 0 { 1. } else { -1. })
                                * (3. + j as f32 * 0.63)
                                * factor);
                        let tip = pt + (pt - last) * 0.45;
                        p.poly(&[(b.0, b.1), (last.0, last.1), (tip.0, tip.1)], MILK, 0., 0)
                    }
                    _ => {
                        if j < 2 || j % 3 != 2 {
                            line(p, 0., (w * a * 1.47).max(1.), MILK)
                        }
                    }
                }
                last = pt;
                continue;
            }
            let ring = (j as u32 + tick) % 4;
            if !matches!(id, 2 | 5 | 11) || ring != 2 {
                line(p, 0., (a * w * 1.09).max(0.76), MILK)
            }
            match id {
                0 | 3 | 9 => {
                    if (j + 1) % 5 != 0 {
                        line(p, -3.2 - t * 2., 1.44 * a + 0.5, MILK)
                    }
                }
                1 | 6 | 7 => {
                    if ring == 0 {
                        line(p, 4.3, 1.25, MILK)
                    }
                }
                4 | 8 => {
                    if ring == 0 {
                        p.oval(pt.0, pt.1, w * a * 1.6, w * a * 1.6, 0, 1.2, MILK)
                    }
                }
                10 => {
                    if ring == 2 {
                        p.star(pt.0, pt.1, 4. * a, 4, 0.31, t, MILK, 0.)
                    }
                }
                12 => line(p, (t * 8. - phase).cos() * 6., 2.4 * a + 0.4, MILK),
                _ => (),
            }
            last = pt;
        }
        let mut q = p.pose(s.p.0, s.p.1, w / 4., w / 4., s.v.angle());
        glow(&mut q, 0., 0., if s.crit { 43. } else { 27. }, 0.54);
        let cel = 1. + 0.095 * (phase * 3.).cos();
        let mut q = q.pose(0., 0., cel, 1., 0.);
        let tip = match id {
            4 | 8 | 12 => "-20 0 Q -6 -9 3 -6 Q 12 -1 5 4 Q 1 9 -8 5 Z",
            3 | 9 => "-37 0 -8 -4 13 0 -8 4 Z",
            7 | 10 => "-17 0 -3 -5 9 0 -1 5 Z",
            _ => "-24 -1 -7 -5 Q 8 -7 8 0 Q 6 6 -7 5 Z",
        };
        q.solid(tip, MILK);
        q.quad((-15., -3.), (-3., -8.), (6., -4.), 1.21, MILK);
        if s.crit {
            q.star(0., 0., 12., 4, 0.22, phase, MILK, 0.)
        }
    }
}
// Let an arriving stroke catch up with its leading point for a few frames.
pub fn wick(p: &mut Pen, z: &Fx, u: f32, id: usize, crit: bool) {
    let l = z.d.len().min(112.) * (1. - smooth(0., 0.81, u));
    if l < 1. {
        return;
    }
    let mut q = p.pose(0., 0., 1., 1., z.d.angle());
    let w = NIB[id] * (1. - u) * if crit { 0.91 } else { 0.61 };
    q.poly(
        &[(-l, 0.), (-9f32.min(l), -w), (0., 0.), (-17f32.min(l), w)],
        MILK,
        0.,
        0,
    )
}
// The bright part of the jet is caught between the lip and first frames
// of travel. Dry strokes curl apart before the hand finishes its return.
pub fn jet(p: &mut Pen, id: usize, t: f32) {
    if matches!(id, 23 | 27) || !(0.0..0.088).contains(&t) {
        return;
    }
    let u = t / 0.088;
    let frame = (u * 7.).min(6.99) as usize;
    let len = [
        61., 39., 57., 90., 40., 56., 66., 54., 45., 94., 48., 43., 59., 49., 88., 64., 52., 76., 41.,
        72., 52., 61., 89., 0., 63., 52., 69., 0., 71., 54., 57., 69.,
    ][id]
        * [0.51, 0.9, 1., 0.85, 0.64, 0.42, 0.23][frame];
    let w = [
        4.6, 9., 3.9, 3., 7., 3.6, 5., 5.3, 8., 2.6, 6., 3., 7., 3.5, 5.1, 4.7, 4., 4.7, 8.5, 6., 3.6,
        4.2, 3.7, 0., 4.3, 8., 3., 0., 6., 7., 5., 4.,
    ][id]
        * (1. - u).sqrt();
    let mut q = p.pose(0., 0., len / 64., w / 5., 0.);
    q.cel = 1 + (frame % 3) as u8;
    q.solid(
        "0 -1 13 -6 20 -3 46 -4 34 -2 65 -1 43 1 51 3 23 2 17 5 0 1 Z",
        MILK,
    );
    for j in 0..if matches!(id, 1 | 7 | 8 | 12) { 4 } else { 2 } {
        let sign = if j % 2 == 0 { -1. } else { 1. };
        let start = (j * 3) as f32 + t * 57.;
        let end = len * (0.65 + 0.46 * rnd(frame as u32 + j * 43));
        let curl = (3. + w * (1. + j as f32 * 0.26)) * sign;
        p.quad(
            (start, 0.),
            (0.36 * end, curl * (1.1 + u)),
            (end, curl * (0.3 + u)),
            1.68 * (1. - u) + 0.4,
            MILK,
        );
    }
}
pub const MARKERS: [&str; 11] = [
    "INK", "RIPPLE", "TEAR", "FANG", "BITE", "HUSH", "WASH", "LASH", "SPLIT", "MIST", "SURGE",
];
// A white contact on the animal, then carbon breaking out the far side.
// Artist settings alter only this shape. Body response is selected separately.
pub fn contact(q: &mut Pen, z: &Fx, marker: u8, crit: bool) {
    if crate::carmine::red(marker) {
        // Only lift the local paper for one exposure. Ink comes from the wound.
        let hot = 1. - smooth(0., if crit { 0.113 } else { 0.075 }, z.time);
        if hot > 0. {
            glow(
                q,
                0.,
                0.,
                if crit { 55. } else { 33. },
                hot * if crit { 0.64 } else { 0.31 },
            );
        }
        return;
    }
    let u = (z.time / if crit { 0.239 } else { 0.196 }).min(1.);
    if u >= 1. {
        return;
    }
    let m = if crit { 1.49 } else { 1.12 };
    let mut p = q.pose(0., 0., m, m, z.d.angle());
    let a = 1. - u;
    let r = 10. + 42. * (1. - a * a);
    glow(&mut p, 0., 0., 42. + r, 0.65 * a * a);
    match marker {
        1 => {
            for j in 0..2 {
                let radius = r * (1. + j as f32 * 0.45);
                for i in 0..3 {
                    let mut arc = p.pose(0., 0., 1., 0.83, i as f32 * 2.094 + u + j as f32);
                    crate::action::arc(
                        &mut arc,
                        radius,
                        0.1,
                        1.35,
                        4.6 * a,
                        if j == 1 { K } else { MILK },
                    )
                }
            }
        }
        2 => {
            for j in [-1., 1.] {
                let mut rip = p.pose(0., j * r * 0.48, a, a, j * 0.17);
                rip.solid("-39 0 -8 -2 9 -5 54 -3 16 0 21 2 -2 3 Z", BLACK);
                rip.stroke("-31 -3 9 -6 45 -4", 1.8, MILK)
            }
        }
        3 => {
            for i in 0..4 {
                let mut claw = p.pose(0., 0., 1., 1., 0.83 + 1.57 * i as f32);
                let mut tooth = claw.at(r, 0., a * 1.36);
                tooth.path("-15 0 7 -6 19 -5 5 -2 0 4 Z", BLACK, 1.4, MILK)
            }
        }
        4 => {
            // Two uneven, concave brushstrokes. The second breaks free
            // a beat later and the white centre closes behind it.
            for side in [-1., 1.] {
                let t = smooth(if side < 0. { 0. } else { 0.072 }, 0.96, u);
                let mut cheek = p.pose(
                    6. + t * 20.,
                    side * (3. + t * 14.),
                    (1. - t) * 1.13,
                    side * (1. - t) * 1.26,
                    side * 0.23,
                );
                cheek.solid(
                    "-23 -4 C -12 12 3 20 25 4 Q 12 17 7 19 Q 12 20 21 18 C -5 29 -21 12 -23 -4 Z",
                    BLACK,
                );
                cheek.solid("-21 -4 Q -3 13 26 2 Q -2 23 -21 -4 Z", MILK);
            }
            let w = (1. - smooth(0.04, 0.57, u)) * 10.;
            if w > 0.2 {
                p.oval(0., 0., w * 1.37, w, MILK, 0., 0);
            }
        }
        5 => {
            // No reticle. A soft paper burn surrounded only by the
            // target's own ink. A critical leaves a second exposure.
            let flash = 1. - smooth(0.07, 0.72, u);
            let echo = if crit {
                crate::fall::bump(u, 0.26, 0.51, 1.)
            } else {
                0.
            };
            glow(&mut p, 9. * u, 0., 30. + 30. * u, flash + echo * 0.67);
            let w = 11. * flash + 6. * echo;
            if w > 0.1 {
                p.oval(5. * u, 0., w * 1.3, w, MILK, 0., 0);
            }
        }
        _ => {
            // A dense wet nib with a white cutout survives the white body flash.
            let mut x = p.at(0., 0., a * (1. + 0.27 * (u * 5.).sin()));
            x.solid(
                "-16 3 -8 -3 -16 -12 -3 -9 3 -14 6 -8 27 -16 13 -2 24 6 7 8 1 16 -5 10 -19 11 Z",
                BLACK,
            );
            x.solid("-13 0 -4 -3 -1 -9 2 -3 16 -3 4 2 1 9 -3 3 Z", MILK);
            x.dot(-12., -16., 2.9, BLACK);
            x.dot(17., 12., 2.4, BLACK);
        }
    }
    if crit && marker != 5 {
        let echo = crate::fall::bump(u, 0.08, 0.31, 0.96);
        if echo > 0.02 {
            let mut halo = p.pose(6., 0., 0.62, 0.66, -0.16);
            for start in [-1.06, 2.12] {
                crate::action::arc(&mut halo, r * 0.96, start, 1.23, 4.3 * echo, MILK);
            }
        }
    }
}
// Two inks per print. The leading rim stays saturated as the belly darkens.
pub const PIGMENT: [(u32, u32); 4] = [
    (0xff070709, 0xff29292c),
    (0xff530818, 0xffa0152a),
    (0xff961321, 0xffe03638),
    (0xff43134f, 0xff983480),
];
pub fn pigment(c: u32) -> bool {
    ((c >> 16) & 255) > ((c >> 8) & 255) + 27 && ((c >> 8) & 255) < 150
}

// A fluid fan anchored to the wound. The membrane first opens between
// neighboring jets, then its thin sections retract into curved ribbons.
// All moving control points retain the same seed from contact to breakup.
pub fn spray(p: &mut Pen, z: &Fx, kill: bool, big: bool, dye: u8) {
    spill(p, z, kill, big, dye, 0)
}
pub fn spill(p: &mut Pen, z: &Fx, kill: bool, big: bool, dye: u8, marker: u8) {
    let flowing = crate::carmine::red(marker);
    let style = if kill || flowing { 0 } else { dye / 4 };
    let dye = crate::carmine::dye(marker, dye % 4);
    let mut flow = crate::carmine::flow(marker);
    if kill {
        // Preserve the original broad fatal splash. Carry a little of the
        // hit's weight and direction into the much larger release.
        flow.size = 1. + 0.32 * (flow.size - 1.);
        flow.time = 1.;
        flow.split *= 0.46;
        flow.branch *= 0.4;
        flow.width = 1. + 0.32 * (flow.width - 1.);
        flow.lift = 1. + 0.22 * (flow.lift - 1.);
        flow.start = 0.15;
        flow.stop = 0.41;
    }
    let (black, wet) = PIGMENT[(dye % 4) as usize];
    let seed = z.salt & 65535;
    let size = flow.size
        * z.ink_load().spread()
        * [1., 1.24, 0.94][style as usize]
        * match (kill, big) {
            (true, true) => 1.38,
            (true, false) => 1.,
            (false, true) => 0.68,
            _ => 0.49,
        };
    let t = (z.time
        / (if kill {
            if big {
                0.80
            } else {
                0.67
            }
        } else {
            0.405 * flow.time
        }))
    .min(1.);
    if t >= 1. {
        return;
    }
    let axis = z.d.unit();
    let bearing = axis.angle();
    let lift = V(0., size * (flow.lift * 266. * t * t - 90. * t));
    let open = 1. - (1. - (t * 1.94 + 0.027).min(1.)).powi(3);
    let r = size * (10. + 126. * open);
    let falloff = 1. - smooth(0.18, 0.96, t);
    let n = if kill {
        10
    } else {
        [flow.trails, 5, 11][style as usize]
    };
    let reach = if kill {
        2.23
    } else {
        [flow.spread, 0.84, 4.56][style as usize]
    };
    let wobble = (rnd(seed + 18) - 0.5) * 0.39;
    let mut last = (ZERO, ZERO, ZERO);
    for j in 0..n {
        let k = seed + 357 * j;
        let a = j as f32 / (n - 1) as f32 - 0.5;
        let angle = bearing + wobble + a * reach + a.signum() * flow.split + (rnd(k + 22) - 0.5) * 0.16;
        let dir = V::dir(angle);
        let bend = dir.normal() * (r * flow.bend * (0.29 + 0.23 * t) * (rnd(k + 30) * 2. - 1.));
        let len = r
            * (1. + flow.branch * (1. - 2. * a.abs()).powi(3))
            * (0.28 + 0.68 * rnd(k + 7) + 0.33 * (1. - a.abs() * 2.));
        let w = [flow.width, 0.87, 0.46][style as usize]
            * (5. + 14. * rnd(k + 12))
            * size
            * falloff
            * (1. - smooth(0.43 + 0.17 * rnd(k + 9), 0.71 + 0.19 * rnd(k + 12), t));
        let curl = dir.normal() * (r * (rnd(k + 38) - 0.5) * 0.27);
        let pos = |u: f32| {
            dir * (u * len)
                + bend * (u * u)
                + curl * (u * 6.6).sin() * u
                + lift * (0.24 + u * u * (0.67 + rnd(k + 19) * 0.6))
        };
        let rip = smooth(0.11 + 0.12 * rnd(k), 0.73 + 0.15 * rnd(k + 15), t);
        let root = pos(rip * 0.91);
        let mid = pos(0.39 + 0.56 * rip);
        let edge = pos(0.79 + 0.19 * rip);
        let tip = pos(1.);
        if style != 2 && j > 0 && t < 0.57 {
            let tear = 1. - smooth(flow.start, flow.stop + 0.15 * rnd(k + 45), t);
            // Web the interior while the surge is still connected.
            if tear > 0.01 {
                let (ar, am, ae) = last;
                let point = |v: V| (v.0, v.1);
                let arc = am + (ae - am) * tear * 0.75;
                let b = mid + (edge - mid) * tear * 0.92;
                let notch = (am + mid) * (0.15 + 0.52 * rnd(k + 8));
                let anchor = (root + ar) * 0.5;
                let mut web = [point(anchor); 10];
                for i in 0..9 {
                    let u = i as f32 / 8.;
                    let edge = arc * ((1. - u) * (1. - u)) + notch * (2. * u * (1. - u)) + b * (u * u);
                    web[i + 1] = point(anchor + (edge - anchor) * tear);
                }
                p.poly(&web, black, 0., 0);
                if j % 2 == 1 && tear > 0.24 {
                    // Surface tension pulls the scalloped edge back into a thread.
                    let a = am + (ae - am) * 0.86;
                    let b = mid + (edge - mid) * 0.94;
                    let thread = (1. - tear) * tear * size;
                    p.quad(
                        point(a),
                        point(notch + (arc - b).normal() * thread),
                        point(b),
                        thread * 7. + 0.43,
                        black,
                    );
                }
            }
        }
        last = (root, mid, edge);
        if w > 0.35 {
            let normal = (tip - mid).unit().normal() * w;
            let point = |v: V| (v.0, v.1);
            let shade = if j % 5 == 2 { wet } else { black };
            // A wide base draws into a fine throat behind a bead of fluid.
            // Sample densely at the tip so the free edge bends back on itself.
            let mut rim = [(0., 0.); 40];
            let crown = 0.21 + 0.43 * rnd(k + 77);
            let ripple = rnd(k + 6) * 6.;
            let end = pos(1.) - pos(0.968);
            for i in 0..20 {
                let s = 1. - (1. - i as f32 / 19.).powi(2);
                let k0 = rip * 0.88;
                let at = k0 + (1. - k0) * s;
                let d = pos(at);
                let tangent = (pos(at + 0.006) - d).unit().normal();
                let channels =
                    ((s * 18. + ripple).sin() * 0.23 + (s * 46. + ripple * 3.).sin() * 0.11) * s;
                let width = ((1. - s).powi(2) * 1.21 + 0.11 + channels).max(0.07);
                let swell = crate::fall::bump(s, 0.77, 0.946, 1.07) * crown;
                let radius = w * (width + swell) * (1. - s.powi(19)).sqrt();
                rim[i] = point(d + tangent * (radius * (1.05 + 0.28 * (s * 28.).cos())));
                rim[39 - i] = point(d - tangent * radius);
            }
            p.poly(&rim, shade, 0., 0);
            if flowing && w > 0.86 && j % 2 == 0 {
                // This thin raised lip is sampled from the same moving
                // membrane. It travels with the broken edges through hit stop.
                let stop = if marker == 10 { 17 } else { 13 };
                for i in 4..stop {
                    let t = (i - 4) as f32 / (stop - 4) as f32;
                    p.line(rim[i], rim[i + 1], (0.34 + w * 0.08) * (1. - t * t), wet);
                }
            }
            if w > 1. {
                let tip = pos(0.977);
                p.dot(tip.0, tip.1, w * crown * 0.49, shade);
                if j % 3 != 0 {
                    let h = pos(0.56);
                    let out = dir.normal() * w * (if j % 2 == 1 { 1. } else { -1. });
                    let break_up = smooth(0.08, 0.57, t);
                    let b = pos(0.80) + out * (1.13 + break_up * 0.96) + lift * break_up * 0.18;
                    let a = h + (b - h) * break_up;
                    let c = pos(0.82) + out * 0.41;
                    p.quad(
                        point(a),
                        point(c + (b - c) * break_up),
                        point(b),
                        w * 0.136,
                        shade,
                    );
                    p.dot(b.0, b.1, w * 0.235, shade);
                }
                if kill && j % 2 == 0 {
                    let q = pos(0.62);
                    let q2 = pos(0.86);
                    p.quad(point(q), point(q2), point(tip + end * 0.98), 0.74, wet);
                }
            }
            // A hair-thin run separates from every third folded lip.
            if j % 3 == 1 && t < 0.61 {
                p.quad(
                    point(mid + normal * 0.34),
                    point(edge + normal * 1.7),
                    point(tip + dir * (w * 1.37)),
                    w * 0.135,
                    black,
                )
            }
        }
    }
    // The short backward kick bridges the contact point to the exit fan.
    let press = (1. - smooth(0.10, 0.48, t)) * size * flow.back;
    if press > 0.014 {
        let mut q = p.pose(
            lift.0 * 0.25,
            lift.1 * 0.25,
            press * (0.71 + 0.55 * open),
            press,
            bearing + wobble,
        );
        q.solid("-35 -7 Q -16 -5 -23 -17 Q -26 -27 -12 -19 Q -2 -10 1 -33 Q 6 -45 11 -27 Q 12 -14 32 -23 Q 57 -26 47 -16 Q 44 -9 65 -7 Q 86 -2 61 11 Q 39 6 27 21 Q 20 35 13 26 Q 6 15 0 31 Q -10 45 -8 28 Q -6 8 -22 18 Q -36 24 -26 13 Q -19 8 -35 6 Q -50 2 -35 -7 Z",black);
        q.solid(
            "-66 17 Q -59 8 -44 13 Q -29 15 -16 3 Q -23 19 -41 16 Q -55 13 -66 17 Z",
            black,
        );
        q.solid("-10 -4 2 -11 18 -8 9 -6 13 1 1 -4 Z", wet);
    }
    // The detached parts are narrow, irregular slivers, never a cloud of dots.
    let shreds = if kill { 28 } else { flow.shreds };
    let count = (shreds as f32 * z.ink_load().spread()).round() as u32;
    for i in 0..count {
        let k = seed + 91 * i;
        let u = t / (0.47 + 0.5 * rnd(k + 43));
        if u >= 1. {
            continue;
        }
        let angle = bearing + (rnd(k + 23) - 0.5) * if i % 4 == 0 { 6.28 } else { 3.7 };
        let dir = V::dir(angle);
        let d = size * (0.08 + u * (2. - u)) * (58. + 146. * rnd(k + 2));
        let pt = dir * d + V(0., size * u * (u * 203. - 74.));
        let w = size * (0.6 + 2.9 * rnd(k + 54)) * (1. - smooth(0.43, 1., u));
        if w < 0.45 {
            continue;
        }
        let mut q = p.pose(pt.0, pt.1, w * (1.9 - u), w, angle + u * 1.3);
        q.solid(
            "-4 0 -1 -0.41 0 -1 1.42 -0.6 1.73 0 1 0.94 -0.4 0.72 Z",
            if i % 6 == 0 { wet } else { black },
        );
    }
}

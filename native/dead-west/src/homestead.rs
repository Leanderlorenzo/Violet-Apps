//! Farm and wire. Axis 0 runs across the porch, 1 into the field, 2 is height.
//! Every timber, pane, vane and wire shares the same camera and ground anchor.
use crate::{ink::*, prairie::RANCH, range::*};
type XYZ = (f32, f32, f32);
const TAR: u32 = 0xff101013;
const COAL: u32 = 0xff27272b;
const LEAD: u32 = 0xff515156;
const LIME: u32 = 0xffc9c9ce;
struct View {
    base: V,
    eye: V,
    turn: f32,
    bend: f32,
    sketch: bool,
}
impl View {
    fn pt(&self, (x, y, z): XYZ) -> Pt {
        // Warp the timbers in local coordinates, so grains and nails share
        // their surface as the camera passes the facade.
        let rough = if self.sketch {
            (z / 63.).clamp(0., 1.)
        } else {
            0.
        };
        let x = x + rough * (2.8 * (z * 0.028 + x * 0.016).sin() + 0.9 * (y * 0.092 + z * 0.14).sin());
        let z = z + rough
            * (2.9 * (x * 0.033 + y * 0.021).sin() + 0.82 * (x * 0.156).sin()
                - 3. * (1. - (x / 143.).abs()).max(0.));
        let u = x - y * self.turn;
        let v = y * 0.76 + x * self.turn * 0.41;
        let h = z * 0.00021;
        (
            self.base.0 + u + (self.base.0 + u - self.eye.0) * h + self.bend * (z / 400.).powi(2),
            self.base.1 + v - z * 0.94 + (self.base.1 + v - self.eye.1) * h,
        )
    }
    fn line(&self, p: &mut Pen, a: XYZ, b: XYZ, w: f32, c: u32) {
        let (x, y) = self.pt(a);
        let (u, v) = self.pt(b);
        let (dx, dy) = (u - x, v - y);
        if dx.abs() + dy.abs() < 37. {
            p.line((x, y), (u, v), w, c);
            return;
        }
        let ink = (a.0 * 0.32 + a.2 * 0.63 + b.1 * 0.51 + b.0 * 0.17).sin();
        let sag = ink * 0.014;
        p.quad(
            (x, y),
            ((u + x) * 0.5 - dy * sag, (v + y) * 0.5 + dx * sag),
            (u, v),
            w,
            c,
        );
        if ink > 0.39 {
            p.l(
                x + dx * 0.41 - 1.,
                y + dy * 0.41 + 1.,
                u + dx * 0.057 + 1.4,
                v + dy * 0.057 - 2.,
                1.1,
                c,
            );
        }
    }
    fn face<const N: usize>(&self, p: &mut Pen, v: [XYZ; N], c: u32, w: f32) {
        let pts = v.map(|v| self.pt(v));
        p.poly(&pts, c, w, TAR);
        if !self.sketch {
            return;
        }
        for i in 0..N {
            let (x, y) = pts[i];
            let (u, v) = pts[(i + 1) % N];
            let (dx, dy) = (u - x, v - y);
            if dx.abs() + dy.abs() < 71. {
                continue;
            }
            let over = 0.029 + 0.024 * (i as f32 * 0.61 + N as f32 * 0.67).sin();
            p.l(
                x - 2. - dx * over,
                y + 1.9 - dy * over,
                u + 1. + dx * over,
                v - 1. + dy * over,
                1.57,
                TAR,
            );
            p.l(
                x + 3.,
                y - 2.,
                x + dx * 0.59 + 2.,
                y + dy * 0.59 + 0.5,
                1.1,
                if c == TAR { LEAD } else { COAL },
            )
        }
    }
    fn wood(&self, p: &mut Pen, (x, y, z): XYZ, (a, b, h): XYZ, c: u32) {
        self.face(p, [(a, y, z), (a, b, z), (a, b, h), (a, y, h)], TAR, 1.6);
        self.face(p, [(x, b, z), (a, b, z), (a, b, h), (x, b, h)], c, 1.4);
        self.face(p, [(x, y, h), (a, y, h), (a, b, h), (x, b, h)], LEAD, 1.3)
    }
}
fn graphite(p: &mut Pen, _f: &Fight, at: V, width: f32, len: f32, seed: u32) {
    let axis = V(1., -0.41);
    let cross = axis.normal() * 4.;
    for j in 0..(width * 0.89 + 13.) as u32 {
        let n = j * 67 + seed;
        let x = (rnd(n) - 0.5) * width;
        let l = len * (0.48 + 0.64 * rnd(n + 5));
        let y = rnd(n + 8) * 13. - 6.;
        p.l(
            at.0 + x - 6.,
            at.1 + y,
            at.0 + x + l * axis.0 + cross.0 * (rnd(n + 7) - 0.5),
            at.1 + y + l * axis.1 + cross.1 * (rnd(n + 7) - 0.5),
            1. + 1.94 * rnd(n + 2),
            [LEAD, COAL, 0xff717175, 0xff4a4a4f][j as usize % 4],
        );
    }
}
pub const SPAN: f32 = 1032.;
pub fn post(i: i32, j: i32) -> V {
    let mut x = i as f32 * SPAN - 94.;
    // Widen a span where the wires cross the east-west riding trail.
    let dy = 515. + j as f32 * 2180. + (x - START.0) * 0.19;
    if dy.abs() < 100. {
        x += (dy.signum() * 106. - dy) / 0.19;
    }
    V(x, START.1 + 515. + j as f32 * 2180. + (x - START.0) * 0.19)
}
pub fn poles(center: V, mut emit: impl FnMut(i32, i32)) {
    let row = ((center.1 - START.1 - 515. - (center.0 - START.0) * 0.19) / 2180.).round() as i32;
    let col = ((center.0 + 94.) / SPAN).round() as i32;
    for j in row - 1..=row + 1 {
        for i in col - 2..=col + 2 {
            emit(i, j)
        }
    }
}
pub fn solids(i: i32, j: i32, mut put: impl FnMut(V, f32, f32)) {
    wild::solids(i, j, &mut put);
    shale(i, j, |at, r, _| put(at, r * 0.83, r * 0.5));
    let center = START + V(i as f32 * 1710., j as f32 * 2050.);
    poles(center, |k, r| {
        let v = post(k, r);
        let tile = v - START;
        if (tile.0 / 1710.).round() as i32 == i && (tile.1 / 2050.).round() as i32 == j {
            put(v, 12., 14.)
        }
    });
    if let Some(id) = town(i, j) {
        for lot in lots(id) {
            let w = if lot.kind == 2 { 76. } else { 123. };
            put(lot.at - V(0., 56.), w, 57.);
        }
    }
    for v in RANCH {
        let tile = v - START;
        if (tile.0 / 1710.).round() as i32 == i && (tile.1 / 2050.).round() as i32 == j {
            put(v - V(0., 78.), 178., 69.);
            put(v + V(262., -34.), 34., 31.);
            for (pt, _) in pens(v) {
                put(pt, 102., 8.)
            }
        }
    }
}
fn mast(f: &Fight, i: i32, j: i32) -> View {
    let a = post(i, j);
    let mut bend = 6. * (i as f32 * 7.1).cos() + (f.time * 2.04 + a.0 * 0.003).sin() * 2.25;
    // Impulse response of a damped cantilever. The base remains pinned.
    for z in &f.fx {
        if matches!(z.a, Art::Chip) && (z.p - a).len() < 38. {
            bend -= z.d.0 * (z.time * 39.).sin() * (-z.time * 12.).exp() * 28.;
        }
    }
    View {
        base: a,
        eye: f.camera,
        turn: 0.42,
        bend,
        sketch: false,
    }
}
pub fn flock(i: i32, j: i32) -> bool {
    (i + 2 * j).rem_euclid(3) != 1
}
fn rook(p: &mut Pen, at: Pt, time: f32, n: usize, age: f32) {
    let seed = n as f32;
    let air = (age - seed * 0.055).max(0.);
    if air > 4. && age < 22. {
        return;
    }
    let a = if age > 22. { 24. - age } else { air };
    let side = if n == 5 { -1. } else { 1. };
    let x = at.0 + a * (56. + seed * 21.) * side;
    let y = at.1 - 5. - a * (201. + seed * 15.) + (a * 9.).sin() * 6.;
    let look = if a == 0. && (time * 1.7 + seed).sin() > 0.53 {
        -side
    } else {
        side
    };
    p.line(
        (x - side * 6., y + 2.),
        (x + side * 1.6, y - 0.9),
        3.6,
        COAL,
    );
    p.dot(x, y, 4.7, COAL);
    p.dot(x + look * 3.4, y - 3.4, 3.2, COAL);
    p.line((x + look * 4., y - 3.4), (x + look * 9., y - 2.), 1.8, COAL);
    if a > 0. {
        let beat = (time * 27. + seed * 5.).sin();
        for sign in [-1., 1.] {
            let bend = (x + sign * 8., y - 5. + beat * 6.);
            p.line((x, y), bend, 4., COAL);
            p.line(bend, (x + sign * 16., y + beat * 15.), 2.4, COAL);
        }
    } else {
        p.line((x, y), (x - look * 9., y + 4.), 2.3, COAL);
    }
}
pub fn pole(p: &mut Pen, f: &Fight, i: i32, j: i32) {
    let age = f
        .rooks
        .iter()
        .find(|r| (r.0, r.1) == (i, j))
        .map_or(0., |r| f.time - r.2);
    let occupied = flock(i, j);
    let v = mast(f, i, j);
    let next = mast(f, i + 1, j);
    let h = 405. + (i as f32 * 1.54).sin() * 11.;
    let top = h - 24.;
    for (k, t) in [(-47., 0.), (42., 0.), (28., -40.)] {
        let a = v.pt((k, -6., top + t + 10.));
        let b = next.pt((k, -6., 391. + ((i + 1) as f32 * 1.54).sin() * 11. + t));
        let mut last = a;
        let phase = 0.8 * f.time + i as f32 * 0.7 + k;
        for j in 1..=26 {
            let u = j as f32 / 26.;
            let weight = 4. * u * (1. - u);
            let d = (
                a.0 + (b.0 - a.0) * u + weight * 6. * phase.sin(),
                a.1 + (b.1 - a.1) * u
                    + weight * (79. + k * 0.32 + 5. * phase.cos() + 3. * (u * 9. + 3. * f.time).sin()),
            );
            if f.caught.is_none() {
                p.line(last, d, if k < 0. { 1.94 } else { 1.35 }, COAL)
            }
            if occupied && k < 0. && matches!(j, 3 | 5 | 7) {
                rook(p, d, f.time, j, age);
            }
            last = d;
        }
    }
    if !v.base.on_screen(f.camera, 540.) {
        return;
    }
    for j in 0..8 {
        let pos = |u: usize, r: f32, z: f32| {
            let t = std::f32::consts::FRAC_PI_4 * u as f32;
            (t.cos() * r, t.sin() * r, z)
        };
        let i = [5, 6, 4, 7, 3, 0, 2, 1][j];
        v.face(
            p,
            [
                pos(i, 12., 0.),
                pos(i + 1, 12., 0.),
                pos(i + 1, 8., h),
                pos(i, 8., h),
            ],
            [TAR, TAR, COAL, TAR, LEAD, TAR, 0xff646468, COAL][j],
            1.1,
        )
    }
    for j in 0..37 {
        let x = rnd(j * 3) * 14. - 8.;
        let z = 43. + rnd(j) * 241.;
        v.line(
            p,
            (x, 10., z),
            (x + 1., 9., z + 9. + 28. * rnd(j * 51)),
            0.99,
            if j % 3 == 0 { LIME } else { TAR },
        );
    }
    for z in [top - 40., top] {
        for s in [-1., 1.] {
            v.line(p, (0., 7., z - 43.), (s * 39., 9., z), 3.7, TAR);
            for d in [27., 46.] {
                let x = s * d;
                v.wood(p, (x - 3., 4., z), (x + 3., 11., z + 14.), TAR);
                v.line(
                    p,
                    (x - 4., 13., z + 11.),
                    (x + 3., 13., z + 11.),
                    1.92,
                    LIME,
                );
            }
        }
        v.wood(p, (-61., 3., z - 8.), (61., 14., z + 2.), COAL);
        v.line(p, (-58., 16., z - 2.), (57., 16., z - 1.), 1.3, 0xff88888a);
    }
}
fn windmill(p: &mut Pen, f: &Fight, base: V) {
    let v = View {
        base,
        eye: f.camera,
        turn: 0.36,
        bend: 0.,
        sketch: true,
    };
    for d in [-1., 1.] {
        for s in [-1., 1.] {
            v.line(p, (36. * s, d * 26., 0.), (5. * s, 4. * d, 312.), 4.6, TAR);
            for k in 0..4 {
                let z = k as f32 * 72.;
                let x = 35. - z * 0.098;
                v.line(
                    p,
                    (s * x, d * x, z),
                    (s * (6. - x), d * x, z + 72.),
                    1.8,
                    COAL,
                );
                v.line(p, (x, d * x, z), (-x, d * x, z), 3., TAR);
            }
        }
    }
    v.wood(p, (-21., -9., 285.), (18., 16., 296.), TAR);
    let a = f.time * 0.71 + (f.time * 0.68).sin() * 0.42;
    let pt = |phase: f32, d: f32| {
        (
            (phase + a).cos() * d,
            12. + (phase + a).cos() * d * 0.24,
            319. + (phase + a).sin() * d,
        )
    };
    for j in 0..15 {
        let r = j as f32 * std::f32::consts::TAU / 15.;
        v.line(p, (0., 12., 319.), pt(r, 77.), 1.8, TAR);
        v.line(p, pt(r, 47.), pt(r + 0.419, 47.), 1.9, TAR);
        if j == 3 || j == 9 {
            continue;
        }
        v.face(
            p,
            [
                pt(r, 31.),
                pt(r - 0.14, 79.),
                pt(r + 0.193, 83.),
                pt(r + 0.158, 33.),
            ],
            if j % 3 == 1 { LEAD } else { COAL },
            2.1,
        );
        v.line(p, pt(r, 39.), pt(r - 0.106, 78.), 1.33, LIME)
    }
    let h = v.pt((0., 12., 319.));
    p.dot(h.0, h.1, 7., TAR)
}
fn pens(a: V) -> [(V, f32); 4] {
    {
        let last = if a == RANCH[1] { -328. } else { 432. };
        [
            (a + V(-412., 194.), -1.),
            (a + V(395., 196.), 1.),
            (a + V(-342., last - 8.), 1.),
            (a + V(356., last + 7.), -1.),
        ]
    }
}
pub fn fence(p: &mut Pen, f: &Fight, a: V, side: f32) {
    let v = View {
        base: a,
        eye: f.camera,
        turn: side * 0.24,
        bend: 0.,
        sketch: true,
    };
    for j in -2..=2 {
        let x = j as f32 * 47.;
        v.wood(
            p,
            (x - 4., -4., 0.),
            (x + 4., 5., 61. + (x * 0.4).cos() * 5.),
            COAL,
        )
    }
    for z in [20., 45.] {
        v.wood(p, (-101., 5., z), (101., 11., z + 8.), COAL);
        v.line(p, (-86., 12., z + 7.), (98., 11., z + 6.), 1.2, 0xff88888b)
    }
    v.line(p, (-94., 12., 47.), (-47., 12., 16.), 4., COAL)
}
pub fn fields(p: &mut Pen, f: &Fight) {
    streets(p, f);
    poles(f.camera, |i, j| {
        let pos = post(i, j);
        if pos.on_screen(f.camera, 300.) {
            graphite(p, f, pos, 21., 184., 417);
            p.l(
                pos.0 + 167.,
                pos.1 - 69.,
                pos.0 + 195.,
                pos.1 - 63.,
                4.,
                LEAD,
            )
        }
    });
    for at in RANCH {
        if !at.on_screen(f.camera, 920.) {
            continue;
        }
        for side in [-1., 1.] {
            for band in 0..9 {
                let x = at.0 + side * (257. + band as f32 * 31.);
                let y = at.1 + 210.;
                for j in 0..46 {
                    let n = j * 59 + band * 879;
                    let b = j as f32 * 10.;
                    let s = x + side * (b * 0.44 + 3. * (b * 0.024).sin());
                    if at == RANCH[1] && s > at.0 + 449. {
                        continue;
                    }
                    if !V(s, y + b).on_screen(f.camera, 30.) {
                        continue;
                    }
                    p.l(
                        s - 2.,
                        y + b,
                        s + side * 6.,
                        y + b + 13.,
                        rnd(n + 5) * 5.,
                        0xff88888c,
                    );
                    if j % 2 == 1 {
                        continue;
                    }
                    for k in 0..3 {
                        let v = rnd(n + 41 * k) * 17. + 12.;
                        let tip =
                            s + (k as f32 - 1.) * 11. + (f.time * 2.3 + b * 0.02 + x * 0.03).sin() * 9.;
                        p.quad(
                            (s, y + b),
                            (s, y + b - v * 0.85),
                            (tip, y + b - v),
                            1.87,
                            LEAD,
                        );
                        p.l(
                            tip,
                            y + b - v,
                            tip + (tip - s) * 0.18,
                            y + b - v - 6.,
                            3.2,
                            COAL,
                        )
                    }
                }
            }
        }
        for i in 0..63 {
            let n = i * 317 + 19;
            let y = rnd(n) * 543.;
            let x = (rnd(n + 7) - 0.5) * (72. + y * 0.31);
            p.l(
                at.0 + x,
                at.1 + y,
                at.0 + x + 5.,
                at.1 + y + 12. + rnd(n + 88) * 11.,
                1.7,
                0xff818183,
            )
        }
        for (a, _) in pens(at) {
            graphite(p, f, a, 190., 36., 10)
        }
        graphite(p, f, at - V(0., 43.), 366., 200., 832);
        graphite(p, f, at + V(262., -34.), 52., 173., 96)
    }
}
pub fn yard(id: usize) -> [(V, f32); 4] {
    pens(RANCH[id])
}
pub fn pump(p: &mut Pen, f: &Fight, id: usize) {
    windmill(p, f, RANCH[id] + V(262., -34.))
}

pub fn cabin(p: &mut Pen, f: &Fight, id: usize) {
    let at = RANCH[id];
    through(p, f, at, 245., |ink| house(ink, at, f.camera, f.time, id))
}
pub fn house(p: &mut Pen, at: V, cam: V, t: f32, id: usize) {
    if (cam.0 - at.0).abs() > HALF_X + 335.
        || at.1 - cam.1 > HALF_Y + 494.
        || cam.1 - at.1 > HALF_Y + 130.
    {
        return;
    }
    let mut jitter = p.at(0., 0., 1.);
    jitter.cel = 1 + ((t * 6.7) as u32 % 3) as u8;
    let p = &mut jitter;

    let v = View {
        base: at,
        eye: cam,
        turn: 0.49,
        bend: 0.,
        sketch: true,
    };
    let height = 206. + id as f32 * 14.;
    let roof = height + 69.;
    let ridge = -102.;
    let night = 0xffeeeeef;
    // Clapboard end wall and porch face. Cross-hatching follows the grain.
    v.face(
        p,
        [
            (159., -184., 0.),
            (159., -26., 0.),
            (159., -26., height),
            (159., ridge, roof),
            (159., -184., height),
        ],
        LEAD,
        3.7,
    );
    for j in 0..55 {
        let y = -181. + j as f32 * 2.83;
        let z = height + 64. - (ridge - y).abs() * 0.94;
        v.line(
            p,
            (160., y, 4.),
            (160., y, z),
            1.3 + 1.5 * rnd(j * 117),
            if j % 6 == 2 { 0xff77777b } else { COAL },
        );
        if j % 3 == 0 {
            v.line(p, (161., y, z - 22.), (161., y, z - 4.), 1.5, TAR)
        }
    }
    v.wood(p, (-162., -33., 0.), (161., -26., height), COAL);
    for j in 0..82 {
        let x = -161. + j as f32 * 3.97;
        let z = height - 10. - rnd(j + 71) * 20.;
        v.line(
            p,
            (x, -25., 1.),
            (x + rnd(j) * 1.3, -25., z),
            1.3 + rnd(j * 41) * 1.5,
            if j % 4 == 0 { LEAD } else { TAR },
        );
        v.line(
            p,
            (x - 1., -25., 4.),
            (x, -25., rnd(311 + j) * 72.),
            0.9,
            LEAD,
        )
    }
    for x in [-106., 103.] {
        v.wood(p, (x - 22., -25., 47.), (x + 22., -19., 113.), TAR);
        for j in 0..4 {
            let a = x - 17. + (j % 2) as f32 * 19.;
            let z = 55. + (j / 2) as f32 * 26.;
            v.face(
                p,
                [
                    (a, -18., z),
                    (a + 14., -18., z),
                    (a + 14., -18., z + 22.),
                    (a, -18., z + 22.),
                ],
                if j == id && x < 0. { LEAD } else { night },
                1.,
            );
            for k in 0..5 {
                v.line(
                    p,
                    (a, -17., z + k as f32 * 3.),
                    (a + 4., -17., z + k as f32 * 3. + 8.),
                    1.,
                    LEAD,
                )
            }
        }
        v.wood(p, (x - 26., -21., 44.), (x + 26., -14., 48.), LEAD);
        v.line(p, (x - 19., -16., 45.), (x + 24., -16., 49.), 1., LIME)
    }
    // A moving rectangle of light on the threshold, under the open door.
    v.wood(p, (-37., -21., 4.), (33., -16., 118.), TAR);
    v.face(
        p,
        [
            (-27., -15., 6.),
            (22., -15., 6.),
            (22., -15., 111.),
            (-27., -15., 111.),
        ],
        night,
        2.,
    );
    let swing = 22. + 3. * (t * 1.4).sin();
    v.face(
        p,
        [
            (-29., -16., 5.),
            (-12., swing, 6.),
            (-12., swing, 112.),
            (-29., -16., 114.),
        ],
        COAL,
        2.,
    );
    v.line(p, (-12., swing, 5.), (-12., swing, 112.), 1.97, LIME);
    v.wood(p, (-174., -11., 0.), (170., 37., 12.), COAL);
    for j in 0..22 {
        let x = j as f32 * 15. - 165.;
        v.line(p, (x, -11., 12.), (x, 37., 12.), 1., TAR)
    }
    for j in 0..3 {
        let z = 11. - j as f32 * 3.;
        let y = 37. + j as f32 * 11.;
        v.wood(p, (-41., y, 0.), (41., y + 11., z), LEAD);
    }
    v.face(
        p,
        [
            (-11., -10., 14.),
            (20., -10., 14.),
            (56., 69., 6.),
            (8., 69., 6.),
        ],
        LIME,
        0.,
    );
    for j in 0..3 {
        let y = 49. + j as f32 * 10.;
        v.line(p, (0., y, 8.), (58., y, 8.), 2., TAR)
    }
    for x in [-164., -51., 55., 164.] {
        v.wood(p, (x - 4., 24., 10.), (x + 5., 33., 129.), COAL);
        v.line(p, (x + 2., 34., 15.), (x + 2., 34., 127.), 1.1, 0xff8d8d93);
        for s in [-1., 1.] {
            v.line(p, (x, 28., 96.), (x + s * 18., 28., 122.), 3., TAR)
        }
    }
    for s in [-1., 1.] {
        for j in 0..14 {
            let x = s * (50. + 8. * j as f32);
            v.line(p, (x, 30., 11.), (x, 30., 57.), 2.8, TAR)
        }
        v.line(p, (51. * s, 31., 55.), (169. * s, 31., 55.), 6., TAR);
    }
    // Tin awning, high pitched roof and a broken line of ridge caps.
    for (y, z, yy, zz, w) in [
        (-26., 154., 48., 125., 184.),
        (-204., height - 7., ridge, roof, 178.),
        (ridge, roof, -8., height - 10., 184.),
    ] {
        v.face(
            p,
            [(-w, y, z), (w, y, z), (w, yy, zz), (-w, yy, zz)],
            TAR,
            3.,
        );
        for j in 0..42 {
            let n = j * 17 + 7;
            let a = rnd(n);
            let b = (a + 0.13 + rnd(n + 4) * 0.23).min(1.);
            let xx = rnd(n + 1) * 2. * w - w;
            v.line(
                p,
                (xx, y + (yy - y) * a, z + (zz - z) * a),
                (
                    xx - 13. - rnd(n + 2) * 12.,
                    y + (yy - y) * b,
                    z + (zz - z) * b,
                ),
                1.5,
                LEAD,
            );
        }
        for j in 0..58 {
            let x = j as f32 * w / 29. - w;
            v.line(
                p,
                (x, y, z + 2.),
                (x + 1., yy, zz + 2.),
                if j % 4 == 0 { 2.1 } else { 1.7 },
                if j % 4 == 0 { LEAD } else { COAL },
            );
            if j % 2 == 0 {
                let h = rnd(j + 84) * 0.43;
                v.line(
                    p,
                    (x + 1., y + (yy - y) * h, z + (zz - z) * h),
                    (x + 1., y, z),
                    0.94,
                    0xff98989a,
                )
            }
        }
        // Broken, receding courses of shingles and a line of snow on the eaves.
        for row in 1..6 {
            let u = row as f32 / 6.;
            let h = z + (zz - z) * u;
            let a = y + (yy - y) * u;
            for j in 0..11 {
                let n = row * 61 + j;
                let x = j as f32 * 31. - 175. + rnd(n * 11) * 8.;
                if n % 3 == 0 {
                    v.line(p, (x, a, h), (x + 22., a, h - 1.3), 1.25, LEAD)
                } else {
                    v.line(p, (x, a, h), (x + 32., a, h + 1.), 1.83, 0xff161618)
                }
            }
        }
        v.line(p, (-w, yy, zz), (w, yy, zz), 5.8, TAR);
        v.line(p, (-w, yy, zz + 2.), (w, yy, zz + 3.), 1.22, LIME);
    }
    // Dormer projects out through the near pitch, with a fine cross of light.
    let x = [22., -63., -8., 44., -21., -78.][id];
    let h = height + 39.;
    v.wood(p, (x - 30., -94., h - 21.), (x + 29., -39., h + 21.), COAL);
    v.face(
        p,
        [
            (x - 36., -36., h + 16.),
            (x, -37., h + 45.),
            (x + 36., -36., h + 16.),
        ],
        COAL,
        2.9,
    );
    v.face(
        p,
        [
            (x, -37., h + 45.),
            (x, -106., h + 45.),
            (x + 36., -92., h + 16.),
            (x + 36., -36., h + 16.),
        ],
        TAR,
        1.6,
    );
    v.line(p, (x, -37., h + 45.), (x, -106., h + 45.), 1.2, LIME);
    v.line(p, (x, -37., h + 45.), (x - 37., -38., h + 15.), 2.4, LIME);
    v.wood(p, (x - 14., -38., h - 15.), (x + 13., -34., h + 14.), LIME);
    v.line(p, (x, -32., h - 18.), (x, -32., h + 16.), 3.7, TAR);
    v.line(p, (x - 18., -32., h), (x + 18., -32., h), 3.7, TAR);
    let x = [-119., 72., 116., -87., 103., -68.][id];
    v.wood(p, (x, -93., roof - 27.), (x + 22., -79., roof + 51.), COAL);
    v.wood(
        p,
        (x - 4., -98., roof + 44.),
        (x + 26., -76., roof + 53.),
        TAR,
    );
    for i in 0..13 {
        let h = (t * 0.26 + i as f32 * 0.077).fract();
        let tip = |u: f32| {
            v.pt((
                x + 9. + u * u * 92. + 6. * (8. * u - t * 2.8).sin(),
                -90.,
                roof + 55. + u * 106.,
            ))
        };
        p.line(
            tip(h),
            tip(h + 0.052),
            1.4 + 2.2 * h,
            crate::land::tint(LEAD, (h * 71.) as i32),
        )
    }
}
#[test]
fn post_pivots_without_moving_the_anchor() {
    let mut f = Fight::new(crate::book::Save::default().fresh(42));
    let base = post(0, 0);
    let old = mast(&f, 0, 0);
    f.fx.push(Fx {
        p: base,
        d: V(1., 0.),
        a: Art::Chip,
        time: 0.04,
        life: 0.29,
        salt: 0,
    });
    let new = mast(&f, 0, 0);
    assert_eq!(old.pt((0., 0., 0.)), new.pt((0., 0., 0.)));
    assert!((old.pt((0., 0., 400.)).0 - new.pt((0., 0., 400.)).0).abs() > 12.);
}

// The street and the two back lanes stay open, even for a brood mother.
// Building positions are the front sills, shared by projection, shadow and collision.
pub const TOWNS: [(i32, i32, &str); 9] = [
    (3, 0, "CINDER"),
    (0, -3, "LOW BELL"),
    (-2, 2, "SALT CREEK"),
    (-3, -1, "RATTLE END"),
    (1, 2, "VEIL"),
    (-3, 0, "LAST PSALM"),
    (2, -1, "BLACK PIT"),
    (2, 1, "DEAD AIR"),
    (0, -2, "MERCY"),
];
pub fn town(i: i32, j: i32) -> Option<usize> {
    TOWNS.iter().position(|&(x, y, _)| x == i && y == j)
}
pub fn centre(id: usize) -> V {
    let (i, j, _) = TOWNS[id];
    START + V(i as f32 * 1710., j as f32 * 2050.) + if id == 0 { V(218., 0.) } else { ZERO }
}
#[derive(Clone, Copy)]
pub struct Lot {
    pub at: V,
    pub kind: usize,
    district: usize,
}
fn lots(id: usize) -> [Lot; 5] {
    let plan = match id {
        0 => [
            (-183, -171, 0),
            (249, -205, 2),
            (-289, 520, 4),
            (284, 406, 3),
            (126, -709, 1),
        ],
        1 => [
            (-255, -212, 1),
            (204, -171, 0),
            (-254, 314, 3),
            (250, 447, 4),
            (-144, -724, 2),
        ],
        3 => [
            (-251, -175, 0),
            (244, -229, 4),
            (-319, 481, 2),
            (224, 406, 3),
            (-116, -691, 1),
        ],
        4 => [
            (-270, -198, 4),
            (186, -160, 0),
            (-232, 362, 1),
            (273, 502, 2),
            (212, -748, 3),
        ],
        5 => [
            (-280, -246, 3),
            (162, -192, 1),
            (-198, 492, 0),
            (322, 412, 4),
            (-185, -749, 2),
        ],
        6 => [
            (-189, -164, 0),
            (275, -271, 2),
            (-302, 408, 4),
            (236, 450, 3),
            (41, -758, 1),
        ],
        7 => [
            (187, -169, 0),
            (-253, -191, 4),
            (254, 421, 2),
            (-239, 542, 1),
            (-210, -731, 3),
        ],
        8 => [
            (-176, -157, 0),
            (289, -214, 1),
            (226, 388, 4),
            (-303, 412, 3),
            (247, -708, 2),
        ],
        _ => [
            (-246, -153, 2),
            (193, -206, 0),
            (-294, 522, 1),
            (264, 424, 4),
            (-158, -687, 3),
        ],
    };
    plan.map(|(x, y, kind)| Lot {
        at: centre(id) + V(x as f32, y as f32),
        kind,
        district: id,
    })
}
pub fn visible(cam: V, mut emit: impl FnMut(Lot)) {
    for i in 0..TOWNS.len() {
        if !centre(i).on_screen(cam, 1290.) {
            continue;
        }
        for l in lots(i) {
            if l.at.on_screen(cam, 510.) {
                emit(l)
            }
        }
    }
}
// The roof is in front of the far lane. Lift its ink as the rider goes
// behind it. Keep the sill and the porch opaque so the footprint stays clear.
thread_local! {static LIFT:std::cell::RefCell<Vec<u32>>=const {std::cell::RefCell::new(Vec::new())};}
fn through(p: &mut Pen, f: &Fight, at: V, width: f32, draw: impl FnOnce(&mut Pen)) {
    use crate::graphite::smooth;
    let feet = f.hero + crate::plant::BOOTS;
    let d = feet - at;
    let weight = (1. - smooth(width - 32., width + 42., (d.0 - 24.).abs()))
        * smooth(1., 68., -d.1)
        * (1. - smooth(397., 491., -d.1));
    if weight <= 0.001 {
        return draw(p);
    }
    let (x, y) = p.pt(at.0, at.1);
    let feet_y = p.pt(feet.0, feet.1).1;
    let clip = p.c.clip();
    let z = p.z;
    let x0 = ((x - z * (width + 64.)) as i32).max(clip.x0);
    let x1 = ((x + z * (width + 99.)) as i32).min(clip.x1);
    let y0 = ((y - z * 552.) as i32).max(clip.y0);
    let y1 = ((feet_y + 106. * z) as i32).min(clip.y1);
    if x1 <= x0 || y1 <= y0 {
        return draw(p);
    }
    let w = p.c.w;
    LIFT.with(|page| {
        let mut saved = page.borrow_mut();
        saved.clear();
        let n = (x1 - x0) as usize;
        for j in y0..y1 {
            let i = j as usize * w + x0 as usize;
            saved.extend_from_slice(&p.c.px[i..i + n]);
        }
        draw(p);
        for (row, orig) in saved.chunks_exact(n).enumerate() {
            let j = y0 + row as i32;
            let i = j as usize * w + x0 as usize;
            let edge = (j as f32 - feet_y) / z;
            let amount = (207. + f.dark() * 23.) * weight * (1. - smooth(16., 105., edge));
            let blend = (amount + weight * (rnd(row as u32 * 17) - 0.5) * 11.).clamp(0., 250.) as u32;
            for (new, &old) in p.c.px[i..i + n].iter_mut().zip(orig) {
                if *new == old {
                    continue;
                }
                let grey = (((*new >> 8) & 255) * (256 - blend) + ((old >> 8) & 255) * blend) >> 8;
                *new = 0xff000000 + 0x010101 * grey;
            }
        }
    });
}
fn streets(p: &mut Pen, f: &Fight) {
    visible(f.camera, |l| {
        if l.kind == 2 {
            for s in [-1., 1.] {
                graphite(p, f, l.at + V(58. * s, 0.), 28., 134., 68)
            }
        } else {
            graphite(p, f, l.at, 242., 162., 71 + l.kind as u32 * 107)
        }
    });
    for id in 0..TOWNS.len() {
        let a = centre(id);
        if !a.on_screen(f.camera, 922.) {
            continue;
        }
        // The ore tram ran below the headframe. In Dead Air a wire snakes
        // across the street, in Mercy the procession still leads to the door.
        if id == 6 {
            for n in -19..20 {
                let x = a.0 + n as f32 * 27.;
                let y = a.1 + 70. + (x * 0.018).sin() * 3.;
                p.l(x, y - 22., x - 3., y + 20., 5., 0xff828285);
                for d in [-14., 14.] {
                    p.l(
                        x,
                        y + d,
                        x + 27.,
                        y + d + ((x + 27.) * 0.018).sin() * 3. - (x * 0.018).sin() * 3.,
                        2.3,
                        TAR,
                    )
                }
            }
        } else if id == 7 {
            let mut last = a + V(-310., -139.);
            for i in 1..115 {
                let r = i as f32 * 0.18;
                let b = a + V(
                    -310. + i as f32 * 5. + 44. * r.sin(),
                    -139. + (r * 0.149).sin() * 246. + 21. * r.cos(),
                );
                p.l(last.0, last.1, b.0, b.1, 1.8, LEAD);
                last = b;
            }
        } else if id == 8 {
            for j in 0..19 {
                let x = a.0 - 166. + j as f32 * 18.;
                let y = a.1 - 159. + j as f32 * 18. + if j % 2 == 1 { 10. } else { -10. };
                let mut q = p.pose(x, y, 1., 1., -0.71 + 0.2 * rnd(j));
                q.l(0., 0., 0., 8., 4., 0xff76767a);
                q.l(0., 13., 0., 15., 3., 0xff85858a);
            }
        }
        for i in 0..231 {
            let n = i * 103 + id as u32 * 997;
            let x = (rnd(n) - 0.5) * 1491.;
            let y = 19. * (x / 167.).sin() + rnd(n + 5) * 16. + if i % 2 == 0 { 46. } else { -46. };
            let z = 12. + rnd(n + 8) * 69.;
            let d = if id == 1 { V(y, x) } else { V(x, y) };
            let mut h = if id == 1 {
                V(0.13 * (x / 167.).cos(), 1.)
            } else {
                V(1., 0.13 * (x / 167.).cos())
            };
            if id == 2 {
                h = h + V(0., 0.041)
            }
            let b = a + d;
            if b.on_screen(f.camera, 87.) {
                p.l(
                    b.0,
                    b.1,
                    b.0 + z * h.0,
                    b.1 + z * h.1,
                    1. + rnd(n + 1) * 1.2,
                    [0xff919196, 0xffa5a5a8, 0xff79797c][i as usize % 3],
                )
            }
        }
    }
}
fn tank(p: &mut Pen, v: &View) {
    use std::f32::consts::TAU;
    for y in [-109., -4.] {
        for s in [-1., 1.] {
            v.line(p, (s * 66., y, 0.), (s * 55., y, 198.), 13., TAR);
            v.line(p, (s * 66. + 3., y, 9.), (s * 55. + 3., y, 189.), 2., LEAD);
            for z in [14., 100.] {
                v.line(p, (s * 59., y, z), (-54. * s, y, z + 86.), 7., COAL)
            }
        }
    }
    v.wood(p, (-92., -147., 188.), (91., 35., 200.), COAL);
    let at = |i: i32, r: f32, h: f32| {
        let a = i as f32 * TAU / 28.;
        (r * a.cos(), -53. + r * a.sin(), h)
    };
    for i in -2..13 {
        v.face(
            p,
            [
                at(i, 81., 201.),
                at(i + 1, 81., 201.),
                at(i + 1, 81., 332.),
                at(i, 81., 332.),
            ],
            if i < 5 { COAL } else { 0xff67676b },
            2.,
        );
        for j in 0..4 {
            let mut b = at(i, 82., 208. + j as f32 * 26.);
            b.0 -= 4.;
            v.line(p, b, (b.0 - 1., b.1, b.2 + 12. + j as f32 * 3.), 1.7, TAR)
        }
        for h in [217., 261., 319.] {
            v.line(p, at(i, 83., h), at(i + 1, 83., h), 5., TAR)
        }
        v.face(
            p,
            [at(i, 95., 330.), at(i + 1, 95., 330.), (0., -52., 391.)],
            if i % 3 == 1 { COAL } else { TAR },
            2.,
        );
    }
    for x in [37., 61.] {
        v.line(p, (x, 44., 0.), (x, 37., 346.), 4., TAR)
    }
    for j in 0..18 {
        let h = 9. + j as f32 * 19.;
        v.line(p, (34., 40., h), (63., 40., h + 1.), 3.5, TAR)
    }
}
pub fn building(p: &mut Pen, f: &Fight, l: Lot) {
    through(p, f, l.at, 198., |ink| elevation(ink, f, l))
}
fn elevation(p: &mut Pen, f: &Fight, l: Lot) {
    let mut sketch = p.at(0., 0., 1.);
    sketch.cel = 1 + ((f.time * 6.7) as u32 % 3) as u8;
    let p = &mut sketch;
    let v = View {
        base: l.at,
        eye: f.camera,
        turn: 0.35 + (l.kind as f32) * 0.045,
        bend: -5.,
        sketch: true,
    };
    if l.kind == 2 {
        tank(p, &v);
        return;
    }
    let h = [202., 224., 0., 157., 185.][l.kind];
    let high = h + if l.kind == 1 { 94. } else { 55. };
    let board = [0xff828286, 0xff9d9da1, TAR, LEAD, 0xff68686d][l.kind];
    v.face(
        p,
        [
            (118., -158., 0.),
            (118., 0., 0.),
            (118., 0., h),
            (118., -158., h),
        ],
        COAL,
        4.,
    );
    for j in 0..25 {
        let x = j as f32 * 6.2;
        v.line(
            p,
            (119., -x, 2.),
            (119., -x, h),
            1.93,
            if j % 4 == 0 { LEAD } else { TAR },
        )
    }
    v.face(
        p,
        [
            (-118., 0., 0.),
            (118., 0., 0.),
            (118., 0., h),
            (-5., 0., high),
            (-118., 0., h),
        ],
        board,
        4.,
    );
    for j in 0..21 {
        let z = h * (j as f32 / 21.);
        v.line(p, (-117., 1., z), (119., 1., z + 0.9), 1.8, COAL);
        let a = -111. + rnd(j * 53 + 7) * 162.;
        v.line(p, (a, 1., z + 4.), (a + 38., 1., z + 5.), 1.4, LEAD);
    }
    for s in [-1., 1.] {
        v.face(
            p,
            [
                (-5., -177., high),
                (-5., 16., high),
                (s * 135., 16., h - 6.),
                (s * 135., -177., h - 6.),
            ],
            TAR,
            3.,
        );
        for j in 0..32 {
            let y = 15. - j as f32 * 5.9 + rnd(j + 22) * 3.;
            v.line(
                p,
                (-5., y, high + 1.),
                (135. * s, y - 1., h - 6.),
                1.6,
                if j % 5 == 0 { LEAD } else { COAL },
            )
        }
        for j in 0..84 {
            let n = 33 * j + 167 * l.kind as u32;
            let a = rnd(n);
            let b = (a + 0.025 + 0.23 * rnd(n + 2)).min(1.);
            let y = 14. - rnd(n + 8) * 182.;
            let point = |t: f32, off: f32| {
                (
                    -5. + (135. * s + 5.) * t,
                    y + off,
                    high + (h - 6. - high) * t,
                )
            };
            v.line(
                p,
                point(a, 0.),
                point(b, -4. - rnd(n + 19) * 9.),
                0.9 + rnd(n + 42),
                if j % 5 == 0 { 0xff79797b } else { LEAD },
            )
        }
        let x = s * 78.;
        v.wood(p, (x - 22., 0., 46.), (x + 22., 7., 130.), TAR);
        for i in 0..2 {
            for j in 0..3 {
                if l.kind == 3 && (j == 2 || (i == 1 && s > 0.)) {
                    continue;
                }
                let xx = x - 17. + i as f32 * 19.;
                let y = 52. + j as f32 * 24.;
                let color = if j == 1 && i == 0 && s < 0. {
                    0xffb5b5ba
                } else {
                    LEAD
                };
                v.face(
                    p,
                    [
                        (xx, 8., y),
                        (xx + 14., 8., y),
                        (xx + 14., 8., y + 20.),
                        (xx, 8., y + 20.),
                    ],
                    color,
                    1.,
                );
            }
        }
        if l.kind == 3 || (s > 0. && l.kind == 4) {
            v.line(p, (x - 29., 12., 64.), (x + 30., 12., 95.), 9., TAR)
        }
        for j in 0..23 {
            let n = j * 65 + 11;
            let xx = s * (27. + rnd(n) * 87.);
            v.line(
                p,
                (xx, 2., 8.),
                (xx - 10., 2., 13. + rnd(n + 2) * 27.),
                1.4,
                COAL,
            )
        }
    }
    v.wood(p, (-30., 1., 0.), (27., 8., 123.), TAR);
    for j in 0..6 {
        let a = -25. + j as f32 * 9.;
        v.line(p, (a, 10., 3.), (a + 1., 10., 119.), 1.4, COAL)
    }
    v.wood(p, (-42., 8., 0.), (44., 37., 12.), LEAD);
    v.wood(p, (-39., 8., 11.), (41., 24., 22.), COAL);
    if l.kind == 0 {
        // Each storefront has its own roofline. A bent flue, a watch
        // clock or a torn flag is visible above the sign from the lane.
        let top = high + 10.;
        match l.district {
            0 => {
                for x in [48., 79.] {
                    v.line(
                        p,
                        (x, -89., top - 18.),
                        (x + 2., -85., top + 61. + x * 0.42),
                        14.,
                        TAR,
                    );
                    v.line(
                        p,
                        (x - 7., -85., top + 58. + x * 0.42),
                        (x + 11., -85., top + 58. + x * 0.42),
                        5.,
                        COAL,
                    );
                    v.line(
                        p,
                        (x - 3., -85., top - 8.),
                        (x - 2., -85., top + 53. + x * 0.42),
                        1.8,
                        LEAD,
                    )
                }
            }
            1 => {
                let c = v.pt((2., 0., top + 23.));
                p.oval(c.0, c.1, 31., 30., LIME, 7., TAR);
                for j in 0..12 {
                    let d = V::dir(j as f32 * 0.5236);
                    p.l(
                        c.0 + d.0 * 21.,
                        c.1 + d.1 * 21.,
                        c.0 + d.0 * 25.,
                        c.1 + d.1 * 25.,
                        2.3,
                        TAR,
                    );
                }
                p.l(c.0, c.1, c.0 + 13., c.1 - 7., 4., TAR);
                p.l(c.0, c.1, c.0 - 4., c.1 - 22., 2.9, TAR);
            }
            _ => {
                v.line(
                    p,
                    (-41., -26., high - 11.),
                    (-48., -26., top + 87.),
                    5.,
                    TAR,
                );
                let c = v.pt((-47., -26., top + 81.));
                let t = (f.time * 4.).sin();
                let mut q = p.pose(c.0, c.1, 1. + 0.07 * t, 1., 0.13 + 0.08 * t);
                q.path(
                    "0 0 Q 20 -8 42 0 Q 56 5 83 -6 63 10 71 12 46 18 73 21 Q 31 30 0 24 Z",
                    COAL,
                    2.,
                    TAR,
                );
                q.stroke("6 5 Q 15 0 40 6 M 9 12 24 9", 1.5, LEAD);
            }
        }
    }
    if l.kind == 1 {
        // The broken bell and its short hanging tongue.
        v.face(
            p,
            [
                (-35., -21., high - 40.),
                (29., -21., high - 40.),
                (29., -21., high + 49.),
                (-35., -21., high + 49.),
            ],
            board,
            3.,
        );
        v.face(
            p,
            [
                (29., -21., high - 40.),
                (29., -71., high - 40.),
                (29., -71., high + 49.),
                (29., -21., high + 49.),
            ],
            COAL,
            3.,
        );
        v.face(
            p,
            [
                (-44., -11., high + 48.),
                (42., -11., high + 48.),
                (41., -66., high + 48.),
                (-8., -45., high + 122.),
            ],
            TAR,
            3.,
        );
        let b = v.pt((-2., -19., high + 10.));
        let mut q = p.at(b.0, b.1, 1.);
        q.solid("-21 33 -20 0 Q -19 -32 0 -32 Q 20 -32 20 0 20 33 Z", TAR);
        q.solid(
            "-15 5 Q -11 2 -10 -9 Q -10 -22 0 -22 Q 10 -22 10 -9 14 5 Z",
            LEAD,
        );
        q.dot(0., 11., 4., LIME);
    } else {
        let front = l.kind == 0;
        let z = if front {
            high + 14.
        } else {
            (h + 44.).max(225.)
        };
        v.face(
            p,
            [
                (-123., 15., h - 42.),
                (-123., 15., z - 16.),
                (-71., 15., z - 15.),
                (-61., 15., z),
                (69., 15., z),
                (76., 15., z - 13.),
                (122., 15., z - 14.),
                (122., 15., h - 42.),
            ],
            board,
            3.6,
        );
        for j in 0..33 {
            let x = j as f32 * 7.4 - 118.;
            v.line(p, (x, 16., h - 41.), (x, 16., z - 17.), 1.7, COAL)
        }
        v.wood(p, (-115., 16., z - 66.), (115., 20., z - 20.), TAR);
        let a = v.pt((0., 22., z - 43.));
        let mut q = p.pose(a.0, a.1, 1., 1., 0.143 + l.kind as f32 * 0.018);
        let name = if front {
            TOWNS[l.district].2
        } else if l.kind == 3 {
            "LIVERY"
        } else {
            [
                "FREIGHT",
                "IRON WORKS",
                "DRUGS",
                "MORTUARY",
                "WOOL MILL",
                "CHAPEL",
                "COAL YARD",
                "RELAY",
                "INFIRMARY",
            ][l.district]
        };
        q.word(0., 0., 23., 203., name, LIME);
        q.l(-107., 18., 102., 17., 1.4, LEAD);
        for s in [-1., 1.] {
            v.line(p, (107. * s, 53., 0.), (105. * s, 52., 124.), 9., TAR);
            v.line(p, (107. * s, 53., 88.), (70. * s, 52., 122.), 5., TAR);
        }
        v.face(
            p,
            [
                (-129., 17., 143.),
                (127., 17., 143.),
                (133., 59., 121.),
                (-132., 59., 121.),
            ],
            TAR,
            4.,
        );
        for i in 0..26 {
            let x = i as f32 * 10. - 125.;
            v.line(p, (x, 18., 142.), (x + 1., 59., 122.), 1.75, LEAD)
        }
    }
    // Loose seams and a broken shutter break up the ruled lines.
    if l.kind == 3 || l.kind == 4 {
        let mut q = p.at(0., 0., 1.);
        v.wood(
            &mut q,
            (-88., -127., high - 33.),
            (-62., -96., high + 54.),
            COAL,
        );
        v.wood(
            &mut q,
            (-93., -132., high + 46.),
            (-57., -91., high + 57.),
            LEAD,
        );
        for n in 0..8 {
            let z = high - 28. + n as f32 * 9.;
            v.line(&mut q, (-86., -96., z), (-59., -96., z + 1.3), 1.8, TAR)
        }
    }
    if l.district >= 3 {
        haunt(p, &v, l, f.time, high);
    }
    let lamp = v.pt((36., 12., 99.));
    let mut q = p.pose(lamp.0, lamp.1, 1., 1., (f.time * 2.5 + l.at.0).sin() * 0.13);
    q.path("-6 0 -4 -10 Q 0 -21 5 -10 7 0 6 12 -6 12 Z", TAR, 2., TAR);
    q.solid("-4 1 4 1 3 10 -3 10 Z", 0xffe3e3e6);
}

// Slate outcrops live in the same districts as collision. The anchor is
// the ground centre, and the smaller flakes are deliberately walkable.
fn shale(i: i32, j: i32, mut emit: impl FnMut(V, f32, u32)) {
    if town(i, j).is_some() {
        return;
    }
    let base = START + V(i as f32 * 1710., j as f32 * 2050.);
    let key = noise((i as u32).wrapping_mul(397) ^ (j as u32).wrapping_mul(1799)) & 65535;
    let mut stop = None;
    crate::perch::scatter(i, j, |a| {
        if a.kind >= 64 {
            stop = Some((a.at, crate::perch::width(a.kind)));
        }
    });
    for n in 0..3 {
        let seed = key + n * 1295;
        let d = if i == 0 && j == 0 {
            [V(-392., 176.), V(363., -624.), V(-282., -784.)][n as usize]
        } else {
            [V(-453., -748.), V(443., -503.), V(-474., 872.)][n as usize]
                + V((rnd(seed + 4) - 0.5) * 172., (rnd(seed + 8) - 0.5) * 163.)
        };
        let at = base + d;
        let r = 21. + 18. * rnd(seed + 2);
        // Leave room to approach all sides of a stop, even for a matron.
        if stop.is_some_and(|(p, w)| (at.0 - p.0).abs() < w + r + 118. && (at.1 - p.1).abs() < 174.) {
            continue;
        }
        if RANCH.iter().all(|&a| (a - at).len() > 495.) {
            emit(at, r, seed)
        }
    }
}
pub fn outcrops(cam: V, mut emit: impl FnMut(V, f32, u32)) {
    let near = cam - START;
    let x = (near.0 / 1710.).round() as i32;
    let y = (near.1 / 2050.).round() as i32;
    for j in y - 1..=y + 1 {
        for i in x - 1..=x + 1 {
            shale(i, j, |at, r, n| {
                if at.on_screen(cam, 152.) {
                    emit(at, r, n)
                }
            })
        }
    }
}
pub fn boulder(p: &mut Pen, f: &Fight, at: V, r: f32, n: u32) {
    graphite(p, f, at, r * 1.37, r * 0.85, n);
    let v = View {
        base: at,
        eye: f.camera,
        turn: 0.23,
        bend: 0.,
        sketch: true,
    };
    let z = r * (0.49 + 0.61 * rnd(n + 31));
    let ring = |i: u32, d: f32| {
        let k = i % 8;
        let angle = k as f32 * 0.785398 + 0.21 * rnd(n + k);
        let a = r * (0.95 + 0.11 * rnd(n + k * 13)) * (1. - d * (0.43 + 0.23 * rnd(n + 62 + k)));
        (
            a * angle.cos() - d * r * 0.17,
            a * angle.sin() * 0.77,
            d * z * (0.75 + 0.29 * rnd(n + k * 3)),
        )
    };
    for i in [5, 6, 7, 4, 0, 1, 2, 3] {
        let (a, b, c, d) = (ring(i, 0.), ring(i + 1, 0.), ring(i + 1, 1.), ring(i, 1.));
        v.face(
            p,
            [a, b, c, d],
            if i < 2 {
                TAR
            } else if i == 2 {
                COAL
            } else {
                LEAD
            },
            1.6,
        );
        for j in 0..5 {
            let t = rnd(n + i * 115 + j);
            v.line(
                p,
                (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, 0.),
                (d.0 + (c.0 - d.0) * t, d.1 + (c.1 - d.1) * t, d.2 * 0.77),
                0.9,
                if i > 1 { TAR } else { LEAD },
            );
        }
    }
    v.face(
        p,
        std::array::from_fn::<_, 8, _>(|k| ring(k as u32, 1.)),
        0xff858589,
        1.6,
    );
    v.line(p, ring(3, 1.), ring(5, 1.), 1.51, LIME);
    for k in 0..12 {
        let seed = n + k * 88;
        let w = 2. + rnd(seed) * 4.;
        let a = at + V::dir(rnd(seed + 4) * 6.28) * (r + 7. + rnd(seed + 3) * 24.);
        let mut q = p.pose(a.0, at.1 + (a.1 - at.1) * 0.64, w, w, -0.21);
        q.solid("-1 0 0 -0.7 1 -0.4 1 0.4 -1 0.3 Z", COAL)
    }
}
// Stalks are depth sorted in staggered rows. The wake of a passing rider
// parts the leaves without moving the roots or their graphite marks.
pub fn maize(cam: V, mut emit: impl FnMut(V, f32, u32)) {
    wild::fields(cam, &mut emit);
    crate::trail::near(cam, |a| {
        if a.kind >= 64 && a.kind % 8 == 3 {
            for d in [-1., 1.] {
                for j in 0..(7 + (a.kind as u32 / 8) % 5) {
                    let loc = a.at + V(d * (145. + j as f32 * 13.), j as f32 * 43. - 71.);
                    if loc.on_screen(cam, 369.) {
                        emit(loc, d, j * 1261 + a.kind as u32 * 73);
                    }
                }
            }
        }
    });
    for (i, at) in RANCH.into_iter().enumerate() {
        if !at.on_screen(cam, 1265.) {
            continue;
        }
        for s in [-1., 1.] {
            if (at == RANCH[1] || i == 4) && s > 0. || i == 2 && s < 0. {
                continue;
            }
            for j in 0..if i >= 3 { 11 } else { 7 } {
                let y = j as f32 * 39. + if i >= 3 { 237. } else { 358. };
                let x = if i >= 3 {
                    296. + y * 0.21
                } else {
                    308. + y * 0.29
                };
                let a = at + V(x * s, y);
                if a.on_screen(cam, 401.) {
                    emit(
                        a,
                        s,
                        709 * i as u32 + j * 1291 + if s > 0. { 29 } else { 9 },
                    )
                }
            }
        }
    }
}
pub fn row(p: &mut Pen, f: &Fight, at: V, s: f32, seed: u32) {
    wild::stalks(p, f, at, s, seed)
}
pub mod wild;
fn haunt(p: &mut Pen, v: &View, l: Lot, t: f32, high: f32) {
    let id = l.district;
    if l.kind == 0 && id == 6 {
        for y in [-84., -21.] {
            for side in [-1., 1.] {
                v.line(
                    p,
                    (side * 78., y, high - 7.),
                    (side * 29., y, high + 134.),
                    10.,
                    TAR,
                );
                v.line(
                    p,
                    (side * 56., y, high + 52.),
                    (-side * 36., y, high + 109.),
                    4.,
                    COAL,
                );
            }
            v.wood(p, (-47., y - 7., high + 119.), (46., y, high + 128.), TAR);
        }
        let (x, y) = v.pt((1., -14., high + 133.));
        let mut ring = p.pose(x, y, 1., 0.92, 0.0);
        ring.oval(0., 0., 24., 24., COAL, 3., TAR);
        for i in 0..4 {
            let mut spoke = ring.pose(0., 0., 1., 1., i as f32 * 0.785 + (t * 1.2).sin() * 1.41);
            spoke.l(-21., 0., 21., 0., 2.4, LEAD)
        }
        let h = high + 48. + 32. * (t * 1.2).sin();
        v.line(p, (23., -12., high + 134.), (23., -12., h), 2., TAR);
        v.wood(p, (6., -27., h - 12.), (41., -4., h + 6.), COAL);
    } else if l.kind == 0 && id == 7 {
        for d in [-1., 1.] {
            v.line(p, (16. * d, -42., high), (0., -42., high + 183.), 6., TAR);
            let mut last = (0., -42., high + 142.);
            for j in 1..17 {
                let frac = j as f32 / 16.;
                let point = (
                    99. * d * frac,
                    -42.,
                    high + 142. - frac * 133. - (3.14159 * frac).sin() * (27. + (t * 2.).sin() * 3.),
                );
                v.line(p, last, point, 1.6, COAL);
                last = point;
            }
        }
        for i in 0..5 {
            let b = (49 - i * 6) as f32;
            let z = high + 57. + 23. * i as f32;
            v.line(p, (-b, -42., z), (b, -42., z + 2.), 5., TAR);
        }
        let (x, y) = v.pt((0., -42., high + 181.));
        p.oval(
            x,
            y,
            5.,
            6.,
            if (t * 4.).sin() > 0.64 { LIME } else { LEAD },
            2.,
            TAR,
        )
    } else if l.kind == 0 && id == 8 {
        for d in [-1., 1.] {
            v.line(
                p,
                (38. * d, -29., high),
                (38. * d, -29., high + 99.),
                5.,
                TAR,
            );
        }
        v.line(
            p,
            (-49., -29., high + 98.),
            (49., -29., high + 98.),
            7.,
            TAR,
        );
        let (x, y) = v.pt((0., -29., high + 96.));
        let mut q = p.pose(x, y, 1., 1., 0.085 + (t * 2.).sin() * 0.087);
        q.ink("-22 0 -21 18 M 23 0 24 18", 3.);
        q.path("-35 15 35 16 36 78 -36 80 Z", LIME, 3., TAR);
        q.ink("-24 46 23 47 M 0 24 0 68", 14.);
        q.ink("-36 69 -23 79 M 15 15 36 31 M -30 63 -18 72", 1.6);
    } else if l.kind == 0 && id == 3 {
        // The last train left its station clock at twelve.
        let (x, y) = v.pt((12., -43., high + 47.));
        v.wood(p, (-4., -44., high - 30.), (19., -29., high + 43.), COAL);
        let mut q = p.pose(x, y, 0.89, 1., 0.13);
        q.oval(0., 0., 41., 40., TAR, 3., COAL);
        q.oval(0., 0., 34., 34., LIME, 2., TAR);
        for i in 0..12 {
            let mut tick = q.pose(0., 0., 1., 1., i as f32 * 0.523599);
            tick.ink("0 -31 0 -24", 2.)
        }
        q.ink(
            "-2 -21 0 0 1 -28 M -21 -25 -8 -20 -15 -16 -3 -11 M 19 29 15 15 19 17 16 9",
            2.5,
        )
    } else if l.kind == 0 && id == 4 {
        let (x, y) = v.pt((-11., -48., high + 25.));
        v.wood(p, (-23., -63., high - 48.), (4., -31., high + 23.), TAR);
        for i in 0..4 {
            let mut q = p.pose(x, y, 1., 1., i as f32 * 1.570796 + t * 0.23);
            q.ink("0 0 0 -111", 5.);
            let h = if i == 1 { 57. } else { 103. };
            q.poly(
                &[(0., -27.), (-23., -38.), (-17., -h), (0., -h - 3.)],
                LEAD,
                2.,
                TAR,
            );
            for j in 0..5 {
                let z = -39. - (h - 41.) * j as f32 / 5.;
                q.l(-16., z, 0., z - 4., 1.5, TAR)
            }
        }
        p.dot(x, y, 12., TAR)
    } else if l.kind == 1 && id == 5 {
        v.wood(p, (-32., -92., high - 27.), (32., -18., high + 69.), COAL);
        v.face(
            p,
            [
                (-42., -11., high + 61.),
                (44., -11., high + 62.),
                (-7., -43., high + 148.),
            ],
            TAR,
            2.,
        );
        v.line(
            p,
            (-7., -43., high + 138.),
            (-13., -43., high + 182.),
            5.,
            TAR,
        );
        v.line(
            p,
            (-26., -43., high + 166.),
            (3., -43., high + 165.),
            4.,
            TAR,
        );
        v.wood(p, (-12., -20., high + 10.), (13., -13., high + 51.), TAR)
    }
    for s in [-1., 1.] {
        let x = 78. * s;
        if s > 0. {
            v.wood(p, (x - 18., 7., 48.), (x + 18., 10., 124.), TAR);
            let r = (t * 1.2 + l.at.0).sin();
            let (u, y) = v.pt((x + 8. * r, 12., 80. + 3. * r));
            let mut q = p.pose(u, y, 1., 1., r * 0.13);
            let c = if r > 0.47 { 0xffb3b3bb } else { 0xff696972 };
            q.solid(
                "-11 27 Q -8 14 -9 3 C -10 -21 10 -22 8 0 Q 8 13 12 25 4 18 -2 26 -5 19 Z",
                c,
            );
            q.oval(-4., -4., 2.1, 3.7, TAR, 0., 0);
            q.oval(3., -5., 1.62, 4.21, TAR, 0., 0);
        }
        for j in 0..if s < 0. { 3 } else { 1 } {
            let h = 53. + j as f32 * 24.;
            let z = if j % 2 == 1 { h - 19. } else { h + 18. };
            v.line(p, (x - 28., 15., h), (x + 27., 16., z), 9., TAR);
            v.line(p, (x - 28., 17., h + 2.), (x + 27., 17., z + 2.), 1.1, LEAD);
        }
    }
    for j in 0..16 {
        let x = (rnd(j * 13 + 27) - 0.5) * 202.;
        let h = 25. + rnd(j + 36) * 39.;
        v.line(p, (x, 29., 2.), (x - 8., 30., h), 1.7, TAR);
        v.line(
            p,
            (x - 6., 30., h * 0.66),
            (x - 15., 31., h * 0.86),
            1.3,
            COAL,
        )
    }
}

// Perch trail stops share the projection, occlusion, grain and ground contact
// of the ranch timbers. The four editions of each have different rooflines.
pub fn outpost(p: &mut Pen, f: &Fight, a: crate::trail::Place) {
    let base = a.at;
    let k = a.kind % 8;
    let edition = ((a.kind - 64) / 8) as usize;
    let w = crate::perch::width(a.kind);
    let seed = noise(a.at.0.to_bits() ^ a.at.1.to_bits()) & 65535;
    let v = View {
        base,
        eye: f.camera,
        turn: if k == 0 {
            0.43
        } else {
            0.16 + 0.29 * rnd(seed)
        },
        bend: if k == 4 { 12. } else { -3. },
        sketch: true,
    };
    graphite(p, f, base, w * 1.7, if k == 1 { 60. } else { 136. }, seed);
    through(p, f, base, w + 37., |p| {
        let mut sketch = p.at(0., 0., 1.);
        sketch.cel = 1 + ((f.time * 5.) as u32 % 3) as u8;
        let p = &mut sketch;
        let u = edition as f32;
        let h = [141., 98., 116., 151., 214., 132., 177., 93.][k as usize] + u * 8.;
        let post = |p: &mut Pen, x, z| v.wood(p, (x - 5., -12., 0.), (x + 5., 0., z), COAL);
        let plank = |p: &mut Pen, x: f32, y: f32, z: f32, len: f32| {
            v.wood(p, (x, y - 8., z), (x + len, y, z + 12.), LEAD);
            v.line(
                p,
                (x + 2., y, z + 9.),
                (x + len * 0.86, y, z + 8.),
                0.9,
                LIME,
            );
        };
        match k {
            0 => {
                // boarded platform, waiting bench, corrugated lean-to
                v.wood(p, (-w, -106., 0.), (w, 19., 17.), COAL);
                for i in 0..23 {
                    let x = -w + 14. * i as f32;
                    v.line(p, (x, 17., 17.), (x, -106., 17.), 1.3, TAR)
                }
                for x in [-w + 15., -58., w - 10.] {
                    post(p, x, h)
                }
                for j in 0..8 {
                    plank(p, -w, -71., 22. + 13. * j as f32, 131.)
                }
                for x in [21., 119.] {
                    post(p, x, 53.)
                }
                plank(p, 7., 1., 47., 128.);
                plank(p, 6., -17., 76., 130.);
                v.face(
                    p,
                    [
                        (-w - 12., -112., h + 33.),
                        (w + 14., -112., h + 33.),
                        (w + 14., 21., h),
                        (-w - 12., 21., h),
                    ],
                    COAL,
                    3.,
                );
                for i in 0..27 {
                    let x = -w + 12. * i as f32;
                    v.line(p, (x, -111., h + 33.), (x, 18., h), 1., LEAD);
                }
                v.line(p, (w - 7., 0., h - 10.), (w - 9., -1., h + 84.), 5., TAR);
                v.line(
                    p,
                    (w - 7., 0., h + 62.),
                    (w + 45., 2., h + 76. - u * 21.),
                    11.,
                    TAR,
                );
                if edition == 3 {
                    v.wood(p, (-102., -61., h + 26.), (-78., -23., h + 106.), TAR)
                }
                let (x, y) = v.pt((-3., 14., h - 7.));
                let mut q = p.pose(x, y, 1., 1., 0.155);
                q.shape("-76 -19 76 -20 74 19 -74 18 Z", LIME, 3.);
                q.word(
                    0.,
                    0.,
                    23.,
                    129.,
                    ["PERCH", "RED FLAG", "NIGHT", "NO. 4"][edition],
                    K,
                );
            }
            1 => {
                v.wood(p, (-w + 6., -44., 0.), (w - 4., 0., h), COAL);
                v.wood(p, (-w + 2., -44., h - 13.), (w - 1., 5., h + 5.), LEAD);
                let (x, y) = v.pt((0., 0., h * 0.53));
                let mut q = p.pose(x, y, 1., 1., v.turn * 0.38);
                q.shape("-34 -21 33 -22 33 19 -35 19 Z", LIME, 2.5);
                for j in [-1., 0., 1.] {
                    q.l(j * 21. - 9., -19., j * 21. - 9., 19., 1.6, TAR);
                    q.star(j * 21., 0., 8., 4 + edition, 0.49, 0.2 * j, K, 0.);
                }
                q.stroke("-17 32 17 31", 4., LIME);
                q.ink("35 13 48 6 51 -27", 5.);
                q.dot(51., -27., 8., K);
                q.dot(49., -29., 2., W);
                q.shape("-28 -57 Q -2 -93 25 -58 Z", TAR, 2.);
                q.word(0., -62., 12., 35., "777", LIME);
            }
            2 if edition == 3 => tank(p, &v),
            2 => {
                for x in [-64., 64.] {
                    post(p, x, h);
                }
                for i in 0..3 {
                    v.wood(
                        p,
                        (-w, -86., i as f32 * 14.),
                        (w, 6., i as f32 * 14. + 13.),
                        if i == 1 { LEAD } else { COAL },
                    );
                }
                v.face(
                    p,
                    [
                        (-61., -71., 43.),
                        (61., -71., 43.),
                        (61., -4., 43.),
                        (-61., -4., 43.),
                    ],
                    TAR,
                    1.,
                );
                plank(p, -81., 4., h - 8., 166.);
                let x = (f.time * 1.3).sin() * 4.;
                v.line(p, (0., 0., h), (x, 0., 60.), 2., TAR);
                v.wood(p, (x - 13., -8., 53.), (x + 13., 9., 74.), LEAD);
                if edition != 1 {
                    v.face(
                        p,
                        [
                            (-91., -56., h + 39.),
                            (92., -56., h + 39.),
                            (83., 17., h),
                            (-86., 17., h),
                        ],
                        COAL,
                        3.,
                    )
                }
            }
            3 | 5 | 6 => {
                let ruin = k == 5;
                for i in 0..18 {
                    let x = -w + 2. * w * i as f32 / 18.;
                    let broken = ruin && i > 3 && i < 16;
                    let top = if broken {
                        h * (0.24 + 0.55 * rnd(seed + i))
                    } else {
                        h
                    };
                    v.wood(
                        p,
                        (x, -84., 0.),
                        (x + 2. * w / 18., -4., top),
                        if i % 3 == 0 { LEAD } else { COAL },
                    );
                    v.line(p, (x + 2., -4., 2.), (x + 3., -4., top * 0.92), 1., TAR);
                    if i % 4 == 1 {
                        v.line(p, (x + 6., -3., 14.), (x + 4., -3., top * 0.76), 0.84, LIME)
                    }
                }
                for d in [-1., 1.] {
                    let x = d * w * 0.67;
                    v.wood(p, (x - 15., -3., 52.), (x + 15., 1., 93.), TAR);
                    v.line(p, (x - 20., 3., 57.), (x + 19., 3., 84.), 6., LEAD);
                    let z = if ruin {
                        h * (0.59 + rnd(seed + if d > 0. { 14 } else { 3 }) * 0.3)
                    } else {
                        h + 51.
                    };
                    v.face(
                        p,
                        [
                            (d * (w + 12.), -116., h),
                            (0., -116., z),
                            (0., 7., z),
                            (d * (w + 12.), 7., h),
                        ],
                        TAR,
                        2.,
                    );
                    if !ruin {
                        v.face(p, [(0., 0., h), (0., 0., z), (d * w, 0., h)], COAL, 1.7);
                    }
                    for j in 0..6 {
                        let y = -110. + 18. * j as f32;
                        v.line(p, (0., y, z), (d * w, y, h), 1., LEAD);
                    }
                }
                if ruin {
                    v.line(p, (-w, 3., h + 18.), (w * 0.91, 11., 17. + u * 8.), 8., TAR);
                    v.wood(p, (-w, -75., h - 4.), (-w + 22., -46., h + 68.), COAL)
                } else {
                    v.wood(p, (-24., -1., 0.), (24., 3., 109.), TAR);
                    if k == 6 {
                        let tower = h + 107. + u * 9.;
                        post(p, 0., tower);
                        v.line(p, (-22., 1., tower - 21.), (24., 0., tower - 21.), 7., TAR);
                        if edition == 3 {
                            v.wood(p, (-27., -5., h + 26.), (28., 8., h + 72.), LEAD);
                        }
                    } else {
                        for d in [-1., 1.] {
                            v.line(p, (d * 21., 6., 4.), (-d * 19., 5., 104.), 4., LEAD)
                        }
                        let x = w * 0.81;
                        v.line(p, (x, -3., h), (x, -3., h + 86.), 4., TAR);
                        let (x, y) = v.pt((x, -3., h + 58.));
                        let mut vane = p.pose(x, y, 1., 1., f.time * (0.5 + u * 0.21));
                        for j in 0..8 {
                            vane.pose(0., 0., 1., 1., j as f32 * 0.7854).shape(
                                "2 0 31 -7 36 4 Z",
                                LEAD,
                                1.2,
                            )
                        }
                    }
                }
            }
            4 => {
                post(p, -22., h);
                post(p, 22., h - 22.);
                for j in 0..(2 + edition) {
                    let z = h - j as f32 * 32.;
                    plank(p, -65., 2., z, 131.);
                    for x in [-53., -35., 35., 53.] {
                        v.line(p, (x, 1., z + 11.), (x, 1., z + 22.), 6., TAR);
                    }
                }
                for j in 0..3 {
                    let (x, y) = v.pt((50., -2., h - 31. * j as f32));
                    p.quad((x, y), (x + 97., y + 129.), (x + 126., base.1 + 6.), 1.7, K);
                }
                v.wood(p, (-39., -21., 0.), (41., 4., 71.), LEAD);
                v.line(p, (-33., 5., 62.), (36., 5., 11.), 4., TAR)
            }
            _ => {
                let tilt = if edition % 2 == 0 { 0.09 } else { -0.11 };
                for x in [-111., -69., 66., 110.] {
                    let (x, y) = v.pt((x, 0., 23. + x * tilt));
                    p.ring(x, y, 21., 7., TAR);
                    for j in 0..6 {
                        let a = V::dir(j as f32 * 1.047);
                        p.l(x, y, x + a.0 * 20., y + a.1 * 20., 2., K)
                    }
                }
                v.wood(p, (-w, -73., 40.), (w, 1., h), COAL);
                for j in 0..14 {
                    let x = -137. + j as f32 * 20.;
                    v.line(p, (x, 3., 41.), (x, 2., h), 2., TAR);
                }
                for x in [-w + 7., 0., w - 4.] {
                    post(p, x, h + 12.)
                }
                if edition != 2 {
                    v.wood(p, (-w, -73., h), (w, 0., h + 57.), LEAD);
                    for j in 0..7 {
                        let x = -131. + j as f32 * 39.;
                        v.wood(p, (x, 0., h + 7.), (x + 24., 3., h + 41.), TAR)
                    }
                    plank(p, -w - 12., 6., h + 52., 2. * w + 24.);
                }
                for d in [-1., 1.] {
                    v.line(p, (-w * d, 7., 44.), (0., 5., h), 6., TAR)
                }
            }
        }
        if !f.bag.opened.contains(&a.id) {
            let mut mark = p.pose(base.0 + 9., base.1 - 19., 1., 1., -0.13);
            if k == 1 {
                crate::action::coin(&mut mark);
            } else {
                mark.shape("-14 9 -13 -7 -9 -11 9 -12 14 -6 13 10 Z", K, 1.5);
                mark.stroke(
                    "-12 -6 -6 -4 12 -5 M -7 -10 -6 9 M 7 -10 6 9 M -1 -3 2 -3 2 1 -1 1 Z",
                    1.65,
                    W,
                );
            }
        }
    })
}

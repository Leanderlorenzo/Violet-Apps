//! Orthographic, software-rendered swept solids. Units are local to the model.
//! X and Y span the ground. Z is height. The same skeleton drives the drawing
//! and the ink cast on the paper. Scratch space is bounded by the screen.
use crate::{
    ink::{noise, Pen},
    range::V,
};
use std::{
    cell::RefCell,
    ops::{Add, Mul, Sub},
};

pub const DEPTH: f32 = 0.54;
pub const UP: f32 = 0.841665;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct P(pub f32, pub f32, pub f32);
impl Add for P {
    type Output = P;
    fn add(self, b: P) -> P {
        P(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for P {
    type Output = P;
    fn sub(self, b: P) -> P {
        P(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Mul<f32> for P {
    type Output = P;
    fn mul(self, k: f32) -> P {
        P(self.0 * k, self.1 * k, self.2 * k)
    }
}
pub const Z: P = P(0., 0., 1.);
impl P {
    pub fn dot(self, b: P) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> P {
        self * (1. / self.length().max(0.0001))
    }
    pub fn mix(self, b: P, t: f32) -> P {
        self + (b - self) * t
    }
    pub fn floor(self, z: f32) -> P {
        P(self.0, self.1, self.2.max(z))
    }
    pub fn flat(self) -> V {
        V(self.0, self.1 * DEPTH)
    }
    pub fn project(self, parallax: V) -> V {
        self.flat() + V(parallax.0, parallax.1 - UP) * self.2
    }
    pub fn ground(v: V) -> P {
        P(v.0, v.1 / DEPTH, 0.)
    }
}
pub fn smooth(a: f32, b: f32, t: f32) -> f32 {
    let u = ((t - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
pub fn arc(a: P, b: P, c: P, u: f32) -> P {
    a.mix(b, u).mix(b.mix(c, u), u)
}
// Materials describe how much of the paper a charcoal stroke leaves exposed.
pub const SOOT: u8 = 0;
pub const FUR: u8 = 1;
pub const RIDGE: u8 = 2;
pub const REED: u8 = 3;
pub const BONE: u8 = 4;
pub const LAMP: u8 = 5;
pub const HOLE: u8 = 6;
#[derive(Clone, Copy)]
struct Tube {
    a: P,
    b: P,
    r: f32,
    s: f32,
    m: u8,
}
#[derive(Default)]
pub struct Model {
    parts: Vec<Tube>,
    pub lean: V,
}
impl Model {
    pub fn new() -> Self {
        Self {
            parts: Vec::with_capacity(156),
            lean: V(0., 0.),
        }
    }
    pub fn rod(&mut self, a: P, b: P, r: f32, s: f32, m: u8) {
        self.parts.push(Tube { a, b, r, s, m });
    }
    pub fn ball(&mut self, a: P, r: f32, m: u8) {
        self.rod(a, a, r, r, m)
    }
    pub fn brush(&mut self, a: P, b: P, c: P, r: f32, s: f32, v: f32, m: u8) {
        let mut prev = a;
        let mut d = r;
        for i in 1..=4 {
            let u = i as f32 * 0.25;
            let next = arc(a, b, c, u);
            let f = r * (1. - u) * (1. - u) + 2. * s * u * (1. - u) + v * u * u;
            self.rod(prev, next, d, f, m);
            d = f;
            prev = next;
        }
    }
    pub fn link(&mut self, chain: &[(P, f32)], m: u8) {
        for pair in chain.windows(2) {
            self.rod(pair[0].0, pair[1].0, pair[0].1, pair[1].1, m)
        }
    }
    pub fn floor(&mut self) {
        for part in &mut self.parts {
            part.a = part.a.floor(part.r * 0.78);
            part.b = part.b.floor(part.s * 0.78);
        }
    }
    pub fn draw(&self, p: &mut Pen, seed: u32, t: f32, invert: bool, fade: f32) {
        self.paint(
            p,
            seed,
            t,
            if invert { Mode::Flash } else { Mode::Solid },
            fade,
            V(0., 0.),
        )
    }
    pub fn shadow(&self, p: &mut Pen, seed: u32, fade: f32) {
        self.shadow_axis(p, seed, fade, V(0.48, -0.199))
    }
    pub fn shadow_axis(&self, p: &mut Pen, seed: u32, fade: f32, axis: V) {
        self.paint(p, seed, 0., Mode::Shadow, fade, axis)
    }
    fn paint(&self, p: &mut Pen, seed: u32, time: f32, mode: Mode, fade: f32, axis: V) {
        if fade >= 0.9999 || self.parts.is_empty() {
            return;
        }
        let clip = p.c.clip();
        let z = p.z.max(0.01);
        let shadow = mode == Mode::Shadow;
        BOARD.with(|cell| {
            let transform = |v: P| {
                let q = if shadow {
                    v.flat() + axis * v.2
                } else {
                    v.project(self.lean)
                };
                let (x, y) = p.pt(q.0, q.1);
                P(
                    x,
                    y,
                    if shadow {
                        -v.2 * z
                    } else {
                        (v.1 * UP + v.2 * DEPTH) * z
                    },
                )
            };
            let mut sheet = cell.borrow_mut();
            sheet.lines.clear();
            let (mut l, mut r, mut top, mut bot) = (1e8f32, -1e8f32, 1e8f32, -1e8f32);
            for part in &self.parts {
                if shadow && (matches!(part.m, LAMP | BONE | HOLE | REED) || part.r.max(part.s) < 1.48)
                {
                    continue;
                }
                let a = transform(part.a);
                let b = transform(part.b);
                let w = if shadow { 0.87 } else { 1. };
                let cushion = if shadow { z * 0.86 } else { 0. };
                let (ra, rb) = (part.r * z * w + cushion, part.s * z * w + cushion);
                let edge = ra.max(rb) + 6.;
                if a.0.max(b.0) + edge < clip.x0 as f32
                    || a.1.max(b.1) + edge < clip.y0 as f32
                    || a.0.min(b.0) - edge > clip.x1 as f32
                    || a.1.min(b.1) - edge > clip.y1 as f32
                {
                    continue;
                }
                l = l.min((a.0 - ra).min(b.0 - rb));
                r = r.max((a.0 + ra).max(b.0 + rb));
                top = top.min((a.1 - ra).min(b.1 - rb));
                bot = bot.max((a.1 + ra).max(b.1 + rb));
                sheet.lines.push(Tube {
                    a,
                    b,
                    r: ra,
                    s: rb,
                    m: part.m,
                });
            }
            if sheet.lines.is_empty() {
                return;
            }
            let x0 = (l.floor() as i32 - 3).max(clip.x0 - 10);
            let y0 = (top.floor() as i32 - 3).max(clip.y0 - 10);
            let width = (r.ceil() as i32 + 3).min(clip.x1 + 10) - x0;
            let height = (bot.ceil() as i32 + 3).min(clip.y1 + 10) - y0;
            if width <= 0 || height <= 0 {
                return;
            }
            let w = width as usize;
            let h = height as usize;
            // Stamp the slanted hatch on the cast plane directly. There is no
            // need to shade and depth-test a complete second articulated body.
            if shadow {
                cast_hatching(p, &mut sheet, x0, y0, w, h, seed, fade, z);
                return;
            }
            if sheet.px.len() < w * h {
                sheet.px.resize(w * h, EMPTY)
            }
            sheet.px[..w * h].fill(EMPTY);
            let Board { lines, px, .. } = &mut *sheet;
            for t in lines.iter() {
                let base = P(x0 as f32 + 0.5, y0 as f32 + 0.5, 0.);
                let a = t.a - base;
                let b = t.b - base;
                let d = b - a;
                let (ra, rb) = (t.r, t.s);
                let left = ((a.0 - ra).min(b.0 - rb) - 1.).max(0.) as usize;
                let right = (((a.0 + ra).max(b.0 + rb) + 2.) as usize).min(w);
                let high = ((a.1 - ra).min(b.1 - rb) - 1.).max(0.) as usize;
                let low = (((a.1 + ra).max(b.1 + rb) + 2.) as usize).min(h);
                if right <= left || low <= high {
                    continue;
                }
                let len2 = d.0 * d.0 + d.1 * d.1;
                let inv = 1. / len2.max(0.0001);
                let cross = inv.sqrt();
                let dr = rb - ra;
                let lamp = if t.m == LAMP { z * 2.6 } else { 0. };
                let closest = a.2.max(b.2) + ra.max(rb) + lamp;
                // Conservative scanline interval around the oblique axis.
                let pad = ra.max(rb) + 1.;
                let slope = d.0 / d.1.abs().max(0.001) * d.1.signum();
                let span = pad * (1. + slope.abs());
                for y in high..low {
                    let dy = y as f32 - a.1;
                    let (mut x1, mut x2) = (left, right);
                    if d.1.abs() > pad * 1.8 {
                        let centre = a.0 + dy * slope;
                        x1 = x1.max((centre - span) as usize);
                        x2 = x2.min((centre + span + 1.) as usize);
                        if x1 >= x2 {
                            continue;
                        }
                    }
                    let row = &mut px[y * w..(y + 1) * w];
                    for x in x1..x2 {
                        let v = &mut row[x];
                        if v.alpha >= 1. && v.depth > closest {
                            continue;
                        }
                        let dx = x as f32 - a.0;
                        let u = ((dx * d.0 + dy * d.1) * inv).clamp(0., 1.);
                        let ax = dx - d.0 * u;
                        let ay = dy - d.1 * u;
                        let radius = ra + dr * u;
                        let dist = ax * ax + ay * ay;
                        if dist > (radius + 0.58).powi(2) {
                            continue;
                        }
                        let alpha = if radius > 0.42 && dist < (radius - 0.42).powi(2) {
                            1.
                        } else {
                            (radius + 0.58 - dist.sqrt()).min(1.)
                        };
                        let cap = (radius * radius - dist).max(0.).sqrt();
                        let depth = a.2 + d.2 * u + cap + lamp;
                        if alpha <= 0. {
                            continue;
                        }
                        if depth < v.depth && v.alpha > 0.55 {
                            v.alpha = v.alpha.max(alpha);
                            continue;
                        }
                        if v.alpha > alpha && depth < v.depth + 0.36 {
                            continue;
                        }
                        v.depth = depth;
                        v.alpha = alpha.max(v.alpha);
                        v.m = t.m;
                        {
                            let scale = 1. / radius.max(0.64);
                            let signed = (ax * d.1 - ay * d.0) * cross;
                            v.strand = (signed * 1.76 + u * 0.78).floor() as i16;
                            v.lit = ((-0.52 * ax - 0.82 * ay + 0.19 * cap) * scale).clamp(0., 1.);
                        }
                    }
                }
            }
            let (ox, oy) = p.pt(0., 0.);
            let frame = noise((time * 12.).max(0.) as u32 ^ seed);
            let ink = 0xff0b0a0c;
            let grain = z.clamp(0.88, 5.4);

            for y in 0..h {
                let yy = y0 + y as i32;
                let iy = yy - oy.round() as i32;
                let row = noise((iy as u32).wrapping_mul(2137) ^ seed);
                for x in 0..w {
                    let i = y * w + x;
                    let q = px[i];
                    if q.alpha < 0.01 {
                        continue;
                    }
                    let xx = x0 + x as i32;
                    let ix = xx - ox.round() as i32;
                    let n = noise(row.wrapping_add(ix as u32));
                    let dust = (n & 255) as f32 / 255.;
                    let mut cover = q.alpha;
                    if fade > 0. {
                        // Capillary breakup eats the charcoal in small islands.
                        let patch = noise(
                            (ix.div_euclid(5) as u32)
                                .wrapping_add((iy.div_euclid(4) as u32).wrapping_mul(8309))
                                ^ seed,
                        );
                        cover *=
                            1. - smooth(0., 0.42, fade - dust * 0.32 - (patch & 255) as f32 * 0.001);
                        if cover < 0.007 {
                            continue;
                        }
                    }
                    let edge = x == 0
                        || y == 0
                        || x + 1 == w
                        || y + 1 == h
                        || px[i - 1].alpha < 0.86
                        || px[i + 1].alpha < 0.86
                        || px[i + w].alpha < 0.86
                        || px[i - w].alpha < 0.86;
                    let ch = noise(n ^ frame);
                    let lit = q.lit + (dust - 0.5) * 0.46;
                    let ridge = if lit > 0.74 {
                        1.
                    } else if lit > 0.48 {
                        0.38
                    } else {
                        0.
                    };
                    let hatch = if q.strand.rem_euclid(5) == 0 && n & 3 != 1 {
                        1.
                    } else {
                        0.
                    };
                    let (base, value) = match q.m {
                        SOOT => (5., ridge * 15. + hatch * lit * 11.),
                        FUR => (6., ridge * 13. + hatch * lit * 19.),
                        RIDGE => (10., ridge * 34. + hatch * lit * 25.),
                        REED => (19., ridge * 61. + hatch * lit * 43.),
                        BONE => (168., lit * 67. - hatch * 30.),
                        LAMP => (238., dust * 12.),
                        _ => (2., dust * 1.5),
                    };
                    let grey = (base + value + if q.m == HOLE { 0. } else { dust * dust * 9. })
                        .clamp(0., 253.) as u32;
                    let mut col = if q.m == LAMP {
                        0xfffffae5
                    } else {
                        0xff000000 + grey * 0x10101 + if q.m == BONE { 0x020000 } else { 2 }
                    };
                    if p.wash==7 && q.m<=REED {
                        let tone=if edge{8.}else{base+value*1.22+6.*dust+lit*lit*24.};
                        col=0xff000000 + tone as u32*0x10101;
                    }
                    if p.wash == 6 && q.m <= REED {
                        // The field guide is chalk on bare black. Keep the underside in
                        // shadow and catch only the raised fur, paper tooth and silhouette.
                        let v = if edge {
                            171. + dust * 80.
                        } else {
                            22. + lit.max(0.) * 59. + hatch * 36. + dust * 13. + ridge * 45.
                        };
                        col = 0xff000000 + (v.min(255.) as u32) * 0x10101;
                    }
                    if mode == Mode::Flash {
                        col = if q.m == LAMP { ink } else { 0xfffbfdff }
                    }
                    if edge && q.m <= REED {
                        let rough = if p.wash==7{0.47}else if q.m == FUR { 1.73 } else { 1.21 };
                        cover *= 0.66 + 0.34 * dust;
                        // Broad tooth is body-relative. Only the outer grit changes cel.
                        for j in 0..(if p.wash==7 {3.}else{5. + grain * 2.64}) as u32 {
                            let salt = noise((if j < 5 { n } else { ch }).wrapping_add(j * 941));
                            let scale = grain
                                * rough
                                * (if j == 0 || j == 6 {
                                    2.68
                                } else if j % 3 == 1 {
                                    1.57
                                } else {
                                    0.84
                                })
                                / 128.;
                            let dx = ((salt & 255) as f32 - 128.) * scale;
                            let dy = (((salt >> 8) & 255) as f32 - 128.) * scale;
                            let alpha = if j == 0 {
                                0.17
                            } else {
                                0.21 + (salt >> 24) as f32 * 0.0017
                            };
                            p.c.blend(
                                xx + dx.round() as i32,
                                yy + dy.round() as i32,
                                ink,
                                alpha * cover,
                            );
                        }
                    }
                    if cover > 0.995 && xx >= clip.x0 && xx < clip.x1 && yy >= clip.y0 && yy < clip.y1 {
                        p.c.px[yy as usize * p.c.w + xx as usize] = col
                    } else {
                        p.c.blend(xx, yy, col, cover)
                    }
                }
            }
        });
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Solid,
    Shadow,
    Flash,
}
#[derive(Clone, Copy)]
struct Pixel {
    depth: f32,
    alpha: f32,
    lit: f32,
    strand: i16,
    m: u8,
}
const EMPTY: Pixel = Pixel {
    depth: -1e6,
    alpha: 0.,
    lit: 0.,
    strand: 0,
    m: 0,
};
#[derive(Default)]
struct Board {
    lines: Vec<Tube>,
    px: Vec<Pixel>,
    hatch: Vec<u8>,
}
thread_local! {static BOARD:RefCell<Board>=RefCell::new(Board::default());}

// Project each tapered tube onto a lattice aligned with the pencil nib.
// Overlaps share the maximum pressure instead of accumulating black knots.
fn cast_hatching(
    p: &mut Pen,
    sheet: &mut Board,
    x0: i32,
    y0: i32,
    w: usize,
    h: usize,
    seed: u32,
    fade: f32,
    z: f32,
) {
    let (ox, oy) = p.pt(0., 0.);
    let grain = (z * 0.37).clamp(0.58, 1.25);
    let step = 4. * grain;
    let slope = 0.39;
    // Keep the pencil lattice on the foot origin. A reaching claw can
    // change the bounds by dozens of pixels without shifting other strokes.
    let origin = oy - y0 as f32 + (ox - x0 as f32) * slope;
    let start = (origin / step).ceil() as i32;
    let phase = origin - start as f32 * step;
    let rows = ((h as f32 + slope * w as f32) / step).ceil() as usize + 2;
    let pitch = w + 14;
    let size = rows * pitch;
    if sheet.hatch.len() < size {
        sheet.hatch.resize(size, 0);
    }
    let ink = &mut sheet.hatch[..size];
    ink.fill(0);
    // Consecutive dabs follow the projected spine. The slight overlap seals the stroke.
    for rod in &sheet.lines {
        let d = rod.b - rod.a;
        let dist = (d.0 * d.0 + d.1 * d.1).sqrt();
        let n = (dist / (rod.r.min(rod.s) * 0.8).max(2.6)).ceil().max(1.) as usize;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let v = rod.a + d * t;
            let x = v.0 - x0 as f32;
            let y = v.1 - y0 as f32;
            let b = (y + slope * x - phase) / step;
            let width = (rod.r + (rod.s - rod.r) * t).max(1.8);
            let size = (width * 1.07 / step).max(0.57);
            let weight = (181. + 0.86 * v.2 / z).clamp(58., 184.) as u8;
            let lo = (b - size).ceil().max(0.) as usize;
            let hi = ((b + size) as usize).min(rows - 1);
            for j in lo..=hi {
                let u = j as f32 - b;
                let centre = x + u * step * 0.34 + 7.;
                let extent = width * (1. - u * u / (size * size)).max(0.).sqrt() + 1.8;
                let first = ((centre - extent) as usize).min(pitch);
                let end = ((centre + extent) as usize).min(pitch);
                for value in &mut ink[pitch * j + first..pitch * j + end] {
                    *value = (*value).max(weight)
                }
            }
        }
    }
    for (j, row) in ink.chunks_exact(pitch).enumerate() {
        let r = noise(((j as i32 - start) as u32).wrapping_add(seed));
        let y = phase + j as f32 * step + (r % 9) as f32 * 0.081;
        let base = 0.87 + (r % 17) as f32 * 0.009;
        for (x, &weight) in row.iter().enumerate() {
            if weight == 0 {
                continue;
            }
            let xx = x0 + x as i32 - 7;
            let dx = xx - ox.round() as i32;
            let yy = y - (x as f32 - 7.) * slope + dx as f32 * (((r >> 16) % 15) as f32 - 7.) * 0.0011;
            let val = y0 + yy.floor() as i32;
            let n = noise(r.wrapping_add(dx as u32));
            let dust = (n & 255) as f32 / 255.;
            let a = weight as f32 * (base + dust * 0.15) / 255. * (1. - fade);
            let f = yy - yy.floor();
            p.c.blend(xx, val, 0xff1b1920, a * (1. - 0.52 * f));
            p.c.blend(xx, val + 1, 0xff201f23, a * (0.34 + 0.58 * f));
            if n & 3 != 0 && step > 2.6 {
                p.c.blend(xx, val - 1, 0xff181519, a * 0.25 * (1. - f))
            }
            if row.get(x + 1).copied().unwrap_or(0) == 0 && dx.abs() > 2 {
                for l in 1..=(r % 13) as i32 {
                    p.c.blend(
                        xx + l,
                        val - (l as f32 * slope) as i32,
                        0xff221d20,
                        a * (0.62 - l as f32 * 0.044),
                    );
                }
            }
        }
    }
}

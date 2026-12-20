//! Stone hands in the salt grass. Rings swept along a three dimensional
//! spine form the palm, phalanges and broken stelae. The light casts a
//! second projection onto z=0, before any of the visible surfaces are drawn.
use crate::{ink::*, range::*};
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
struct Vertex {
    pos: Pt,
    shadow: Pt,
    depth: f32,
}
struct Mesh {
    camera: V,
    angle: f32,
    size: f32,
    cel: u32,
    corners: Vec<Vertex>,
    faces: Vec<([usize; 4], f32, usize, bool)>,
}
impl Mesh {
    fn add(&mut self, x: f32, y: f32, z: f32) {
        let (s, c) = self.angle.sin_cos();
        let n = self.corners.len() as u32 * 29;
        let u = (x * c - y * s) * self.size + (rnd(n + 14) - 0.5) * 3.;
        let v = (x * s + y * c) * self.size + (rnd(n + 76) - 0.5) * 2.;
        let h = z * self.size;
        let k = 10800. / (10800. - h);
        let dx = (rnd(n + self.cel) - 0.5) * 1.98;
        let dy = (rnd(n + 31 + self.cel) - 0.5) * 1.98;
        self.corners.push(Vertex {
            pos: (
                (u - self.camera.0) * k + self.camera.0 + dx,
                (v * 0.71 - self.camera.1 - h * 0.83) * k + self.camera.1 + dy,
            ),
            shadow: (u + h * 0.98, v * 0.71 - h * 0.46),
            depth: v + 0.68 * h,
        })
    }
    fn surface(&mut self, a: [usize; 4], light: usize, band: bool) {
        let d = a.iter().map(|&i| self.corners[i].depth).sum::<f32>();
        self.faces.push((a, d, light, band));
    }
    fn sweep(&mut self, spine: &[(f32, f32, f32, f32, f32)], bands: &[usize]) {
        const N: usize = 8;
        for (i, &(x, y, z, w, b)) in spine.iter().enumerate() {
            let st = self.corners.len();
            let prev = spine[i.saturating_sub(1)];
            let next = spine[(i + 1).min(spine.len() - 1)];
            let tilt = (next.1 - prev.1).atan2(next.2 - prev.2);
            for j in 0..N {
                let a = TAU * (j as f32 + 0.5) / N as f32;
                let v = b * a.sin();
                self.add(x + w * a.cos(), y + v * tilt.cos(), z - v * tilt.sin());
            }
            if i == 0 || i + 1 == spine.len() {
                for j in [1, 3, 5] {
                    let mut cap = [st, st + j, st + j + 1, st + j + 2];
                    if i == 0 {
                        cap.reverse()
                    }
                    self.surface(cap, if i == 0 { 4 } else { 1 }, false);
                }
            }
            if i == 0 {
                continue;
            }
            for j in 0..N {
                let a = st + j;
                let b = st + (j + 1) % N;
                let theta = TAU * (j as f32 + 1.) / N as f32 + self.angle;
                let lum = 1.8 - 1.85 * (theta - 2.94).cos() - 0.73 * tilt.sin();
                self.surface(
                    [a - N, b - N, b, a],
                    lum.round().clamp(0., 4.) as usize,
                    bands.contains(&i),
                )
            }
        }
    }
    // Rings of the arch run left to right, in the local YZ plane.
    // Share both edges of every joint, including the underside. Sweeping
    // this stone vertically used to invert its faces at the crown.
    fn lintel(&mut self) {
        let sections = [
            (-114., 177., 208., 30.),
            (-87., 184., 225., 37.),
            (-69., 195., 236., 36.),
            (-46., 211., 245., 33.),
            (-28., 217., 253., 34.),
            (-22., 211., 255., 39.),
            (3., 213., 253., 38.),
            (8., 219., 249., 34.),
            (34., 207., 239., 33.),
            (54., 190., 224., 36.),
            (75., 177., 212., 31.),
        ];
        for (i, (x, low, high, r)) in sections.into_iter().enumerate() {
            let start = self.corners.len();
            for (y, z) in [
                (r, low + 6.),
                (r, high - 8.),
                (r - 8., high),
                (9. - r, high - 2.),
                (-r, high - 9.),
                (-r, low + 8.),
                (6. - r, low),
                (r - 6., low),
            ] {
                self.add(x, y, z)
            }
            if i > 0 {
                for j in 0..8 {
                    let a = start + j;
                    let b = start + (j + 1) % 8;
                    let tint = [2usize, 1, 0, 1, 3, 4, 4, 3][j];
                    let seam = matches!(i, 2 | 4 | 5 | 6 | 8 | 10);
                    self.surface(
                        [a - 8, b - 8, b, a],
                        if i == 6 {
                            tint.saturating_sub(1usize)
                        } else {
                            tint
                        },
                        seam,
                    )
                }
            }
            if i == 0 || i == sections.len() - 1 {
                for j in [1, 3, 5] {
                    let mut quad = [start, start + j, start + j + 1, start + j + 2];
                    if i == 0 {
                        quad.reverse()
                    }
                    self.surface(quad, if i == 0 { 1 } else { 3 }, false)
                }
            }
        }
    }
    fn bell(&mut self) {
        self.sweep(
            &[
                (0., 0., 0., 77., 74.),
                (0., 0., 21., 77., 72.),
                (0., 0., 33., 64., 58.),
                (1., 0., 91., 47., 46.),
                (0., 0., 136., 41., 40.),
                (0., 0., 156., 19., 19.),
                (0., 0., 161., 7., 7.),
            ],
            &[1, 2, 4],
        );
        for d in [-1., 1.] {
            self.sweep(
                &[
                    (d * 15., 0., 146., 7., 9.),
                    (d * 21., 0., 171., 6., 6.),
                    (d * 16., 0., 189., 7., 7.),
                    (0., 0., 192., 7., 7.),
                ],
                &[2],
            );
        }
    }
    fn hand(&mut self, open: bool) {
        self.sweep(
            &[
                (0., 0., 0., 87., 39.),
                (-4., 0., 53., 109., 46.),
                (4., 3., 111., 115., 37.),
                (1., 5., 133., 92., 28.),
                (0., 4., 147., 1., 1.),
            ],
            &[],
        );
        for j in 0..4 {
            let x = j as f32 * 51. - 77.;
            let h = [112., 145., 136., 94.][j];
            let drift = x * if open { 0.37 } else { 0.06 };
            let tip = h * if open { 1.2 } else { 0.57 };
            let curl = if open {
                10. + j as f32 * 7.
            } else {
                92. - j as f32 * 5.
            };
            let z = 110. + tip;
            self.sweep(
                &[
                    (x, 1., 96., 29., 28.),
                    (x, 3., 132., 30., 32.),
                    (x + drift * 0.54, 6., 109. + tip * 0.59, 28., 27.),
                    (x + drift * 0.67, curl * 0.26, 116. + tip * 0.72, 25., 26.),
                    (x + drift * 0.86, curl * 0.61, z, 24., 25.),
                    (x + drift, curl, z + if open { 18. } else { -18. }, 23., 23.),
                    (
                        x + drift,
                        curl + 6.,
                        z + if open { 28. } else { -30. },
                        15.,
                        16.,
                    ),
                    (
                        x + drift,
                        curl + 8.,
                        z + if open { 31. } else { -36. },
                        1.,
                        1.,
                    ),
                ],
                &[3, 5],
            );
        }
        if open {
            self.sweep(
                &[
                    (-47., 19., 5., 42., 26.),
                    (-88., 42., 68., 39., 38.),
                    (-134., 37., 97., 30., 31.),
                    (-158., 52., 126., 27., 25.),
                    (-168., 59., 142., 1., 1.),
                ],
                &[3],
            );
        } else {
            self.sweep(
                &[
                    (-74., 14., 17., 40., 29.),
                    (-101., 47., 51., 39., 38.),
                    (-96., 76., 86., 32., 32.),
                    (-54., 91., 104., 32., 28.),
                    (-9., 97., 117., 27., 28.),
                    (12., 102., 131., 1., 1.),
                ],
                &[3],
            );
        }
    }
    fn spire(&mut self, x: f32, y: f32, h: f32, w: f32) {
        self.sweep(
            &[
                (x, y, 0., w * 1.1, w),
                (x + 6., y, h * 0.29, w, w),
                (x + 4., y, h * 0.31, w * 0.91, w * 0.92),
                (x - 5., y + 3., h * 0.68, w * 0.86, w * 0.92),
                (x - 8., y + 3., h * 0.71, w * 0.92, w * 0.88),
                (x - 16., y, h * 0.93, w * 0.83, w * 0.85),
                (x - 17., y, h * 0.98, w * 0.62, w * 0.58),
                (x - 17., y, h, 1., 1.),
            ],
            &[2, 4],
        );
    }
    fn reliquary(&mut self) {
        // Burial bell, half sunk in the turf. Two rings of skirt and a crown.
        self.sweep(
            &[
                (0., 0., 0., 130., 112.),
                (0., 0., 13., 134., 118.),
                (0., 0., 19., 127., 112.),
                (0., 0., 26., 128., 110.),
                (0., 0., 45., 101., 90.),
                (0., 0., 79., 82., 74.),
                (0., 0., 136., 74., 70.),
                (0., 0., 141., 78., 73.),
                (0., 0., 149., 77., 72.),
                (0., 0., 156., 72., 68.),
                (0., 0., 180., 61., 57.),
                (0., 0., 198., 35., 32.),
                (0., 0., 200., 24., 25.),
                (0., 0., 211., 25., 26.),
                (0., 0., 214., 1., 1.),
            ],
            &[1, 3, 5, 8, 10, 13],
        );
        for sign in [-1., 1.] {
            self.sweep(
                &[
                    (sign * 17., 0., 207., 9., 10.),
                    (sign * 25., 0., 232., 8., 10.),
                    (sign * 17., 0., 251., 8., 9.),
                    (0., 0., 258., 10., 10.),
                ],
                &[2],
            );
        }
    }
    fn tomb(&mut self) {
        // Broken wayside cross on a stepped plinth.
        self.sweep(
            &[
                (0., 0., 0., 104., 78.),
                (0., 0., 29., 99., 75.),
                (0., 0., 33., 71., 52.),
                (0., 0., 62., 71., 55.),
                (0., 0., 68., 47., 42.),
                (0., 0., 78., 2., 2.),
            ],
            &[2, 4],
        );
        self.sweep(
            &[
                (0., 0., 51., 38., 32.),
                (2., 0., 109., 30., 26.),
                (6., 0., 235., 28., 24.),
                (8., 0., 313., 31., 25.),
                (8., 0., 325., 35., 29.),
                (9., 0., 337., 34., 30.),
                (8., 0., 343., 1., 1.),
            ],
            &[1, 4, 5],
        );
        for d in [-1., 1.] {
            let x: f32 = 6. + if d > 0. { 93. } else { -110. };
            self.sweep(
                &[
                    (x, 0., 189., 3., 3.),
                    (x, 0., 195., 16., 28.),
                    (x, 0., 255., 18., 27.),
                    (x, 0., 260., 1., 1.),
                ],
                &[1, 3],
            );
            let b = (x - 6.).abs() * 0.5;
            self.sweep(
                &[
                    (6. + d * b, 0., 201., b + 6., 19.),
                    (6. + d * b, 0., 248., b + 6., 18.),
                    (6. + d * b, 0., 252., b, 2.),
                ],
                &[],
            );
        }
    }
    fn shadow(&self, p: &mut Pen, ground: usize) {
        let shade = crate::land::tint(crate::land::PAPER[ground], -71);
        let c = &self.corners;
        // Glaze with dry parallel strokes. Interpolate inside the actual projected facets.
        let charcoal = crate::land::tint(shade, -42);
        let chalk = crate::land::tint(shade, 29);
        for &(a, _, _, _) in &self.faces {
            let n = a[0] as u32 * 79;
            let [u, v, w, z] = a.map(|i| c[i].shadow);
            for j in 0..6 {
                let t = (j as f32 + rnd(n + j)) / 6.;
                let a = (u.0 + t * (v.0 - u.0), u.1 + t * (v.1 - u.1));
                let b = (z.0 + t * (w.0 - z.0), z.1 + t * (w.1 - z.1));
                let l = (b.0 - a.0).abs() * 0.5;
                if l > 2. && rnd(n + j + 7) > 0.24 {
                    let x = a.0 + (b.0 - a.0) * 0.5;
                    let y = a.1 + (b.1 - a.1) * 0.5;
                    let r = l.min(31.) * 1.17 + 3.;
                    if j % 2 == 0 {
                        p.l(
                            x + r,
                            y - r * 0.475,
                            x - r - 6.,
                            y + r * 0.475 + 4.,
                            1.15,
                            shade,
                        );
                    }
                    p.l(
                        x - r,
                        y + r * 0.475,
                        x + r,
                        y - r * 0.475,
                        0.56 + rnd(n + j + 4),
                        if j == 0 { chalk } else { charcoal },
                    );
                }
            }
        }
    }
    fn face(&self, p: &mut Pen) {
        let c = &self.corners;
        let line = 0xff101115;
        for &(a, _, k, band) in &self.faces {
            let s = a.map(|i| c[i].pos);
            let v = s[0];
            let w = s[1];
            let u = s[3];
            let cross = |v: Pt, w: Pt, u: Pt| (w.0 - v.0) * (u.1 - v.1) - (w.1 - v.1) * (u.0 - v.0);
            let near = cross(v, w, u) >= 0.;
            let far = cross(w, s[2], u) >= 0.;
            if !near && !far {
                continue;
            }
            let col = [0xff50535a, 0xff34363b, 0xff212226, 0xff18191c, 0xff0e0f11][k];
            if near != far {
                let tri = if near { [v, w, u] } else { [w, s[2], u] };
                p.poly(&tri, col, 1.4, col);
                continue;
            }
            p.poly(&s, col, 1.4, col);
            let n = a[0] as u32 * 71;
            let point = |f: f32, g: f32| {
                let lerp = |a: Pt, b: Pt, t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                lerp(lerp(s[0], s[1], f), lerp(s[3], s[2], f), g)
            };
            p.line(
                s[0],
                s[3],
                if k >= 3 { 1.65 } else { 0.97 },
                if k == 1 { 0xff414348 } else { line },
            );
            if k > 1 {
                for j in 0..6 {
                    let t = (j as f32 + 0.8) / 7.;
                    let a = point(0.05, t);
                    let b = point(0.43 + rnd(n + j) * 0.48, t - 0.14);
                    if (a.0 - b.0).abs() + (a.1 - b.1).abs() > 6. {
                        p.line(a, b, 0.94, if k > 3 { 0xff28292b } else { 0xff18191b });
                    }
                }
            }
            // Break straight edges with the dusty tip of a charcoal stick.
            for j in 0..19 {
                let seed = n + j * 83 + self.cel % 4;
                let t = rnd(n + j * 41);
                let (x, y) = point(0., t);
                let f = point(0., t + 0.083);
                let d = (rnd(seed) - 0.5) * 5.2;
                p.l(
                    x + d,
                    y - d * 0.64,
                    f.0 + d * 0.31,
                    f.1,
                    rnd(seed + 3) * 1.62 + 0.33,
                    if j % 6 == 0 && k < 2 {
                        0xff61636b
                    } else {
                        line
                    },
                );
            }
            if band || a[0] % 5 == 0 {
                p.line(s[0], point(0.88, 0.04), if band { 2.5 } else { 0.91 }, line)
            }
            if band {
                p.line(point(0.13, 0.2), point(0.67, 0.14), 1., line)
            }
            if n % 9 == 0 {
                p.line(point(0.0, 0.83), point(0.28, 0.65), 1.44, line);
                p.line(point(0.28, 0.65), point(0.21, 0.57), 1.16, line);
                p.line(point(0.21, 0.57), point(0.47, 0.25), 1., line);
            }
            for j in 0..if k >= 3 { 9 } else { 4 } {
                let x = 0.05 + 0.098 * j as f32;
                let y = 0.43 * rnd(n + j + 10);
                p.line(
                    point(x, y),
                    point(x + 0.14, y + rnd(n + j) * 0.37),
                    0.86,
                    line,
                );
            }
        }
    }
}
// Build a stable convex support polygon from the rest pose. The tiny boil
// in the drawing never shifts a collision plane under a planted foot.
const PLANES: usize = 24;
#[derive(Clone)]
struct Site {
    at: V,
    angle: f32,
    size: f32,
    kind: usize,
    plane: [(V, f32); PLANES],
}
pub fn site_seed(i: i32, j: i32, t: &crate::book::Ticket) -> u32 {
    noise(
        (i as u32).wrapping_mul(341293)
            ^ (j as u32).wrapping_mul(7187)
            ^ t.seed
            ^ ((t.wave - 1) / 10 + 1),
    ) & 0xfffff
}
impl Site {
    fn mesh(&self, camera: V, cel: u32) -> Mesh {
        let mut m = Mesh {
            camera,
            angle: self.angle,
            size: self.size,
            cel,
            corners: vec![],
            faces: vec![],
        };
        match self.kind {
            0 => m.hand(true),
            1 => m.hand(false),
            2 => {
                m.spire(0., 0., 352., 62.);
                m.spire(-96., 60., 87., 30.)
            }
            3 => {
                m.spire(0., 0., 281., 54.);
                m.spire(98., -54., 196., 38.);
                m.spire(-88., 31., 115., 35.)
            }
            4 => m.reliquary(),
            7 => m.bell(),
            8 => {
                m.spire(-74., 0., 212., 44.);
                m.spire(67., 0., 197., 40.);
                m.lintel();
            }
            _ => m.tomb(),
        }
        m
    }
    fn new(i: i32, j: i32, t: &crate::book::Ticket, ground: usize) -> Self {
        let n = site_seed(i, j, t);
        let sign = if n % 2 == 0 { 1. } else { -1. };
        let x = sign * (201. + rnd(n + 6) * 104.);
        let y = if n % 4 == 0 {
            705.
        } else {
            -289. - rnd(n + 64) * 177.
        };
        let y = if (i, j) == (0, 0) && y < -343. {
            -296.
        } else {
            y
        };
        // Keep the southern porch, pump and roof out of the rock cluster.
        let (x, y) = if (i, j) == (0, 0) && y > 600. {
            (415. + rnd(n + 6) * 18., 706.)
        } else {
            (x, y)
        };
        let at = START + V(1710. * i as f32 + x, 2050. * j as f32 + y);
        let mut s = Self {
            at,
            angle: rnd(n + 55) * 0.86 - 0.43,
            size: 0.91 + rnd(n + 9) * 0.29,
            kind: if i == 0 && j == 0 {
                [0, 1, 2, 3, 4, 5, 7, 8][ground % 8]
            } else {
                [0, 1, 2, 3, 4, 5, 7, 8][(n as usize / 7) % 8]
            },
            plane: [(ZERO, 0.); PLANES],
        };
        // The contact plane is at boot level. Individual rock spires
        // have individual supports. Air beneath a lintel stays traversable.
        if let Some(&(x, y, w)) = s.piers().first() {
            s.plane = s.pier(x, y, w);
        } else {
            let m = s.mesh(ZERO, 0);
            for (j, slot) in s.plane.iter_mut().enumerate() {
                let axis = V::dir(j as f32 * TAU / PLANES as f32);
                let edge = m
                    .corners
                    .iter()
                    .map(|v| dot(V(v.pos.0, v.pos.1), axis))
                    .fold(-1000., f32::max);
                *slot = (axis, edge + 2.);
            }
        }
        s
    }
    fn piers(&self) -> &'static [(f32, f32, f32)] {
        match self.kind {
            2 => &[(0., 0., 62.), (-96., 60., 30.)],
            3 => &[(0., 0., 54.), (98., -54., 38.), (-88., 31., 35.)],
            8 => &[(-74., 0., 44.), (67., 0., 40.)],
            _ => &[],
        }
    }
    fn pier(&self, x: f32, y: f32, w: f32) -> [(V, f32); PLANES] {
        let (s, c) = self.angle.sin_cos();
        let pos = V(x * c - y * s, 0.71 * (y * c + x * s)) * self.size - crate::plant::BOOTS;
        std::array::from_fn(|j| {
            let axis = V::dir(j as f32 * TAU / PLANES as f32);
            let radius = w * self.size * V(axis.0, axis.1 * 0.71).len();
            (axis, radius + dot(pos, axis))
        })
    }
    fn near(&self, p: V, margin: f32) -> bool {
        // Trail solids have axis-aligned support distances. Most rails and
        // stones in the nine resident districts can skip the convex test.
        if self.kind == 6 {
            return (p.0 - self.at.0).abs() <= self.plane[0].1 + margin + 0.1
                && (p.1 - self.at.1).abs() <= self.plane[PLANES / 4].1 + margin + 0.1;
        }
        (p.0 - self.at.0).abs() < 267. + margin && (p.1 - self.at.1 + 150.).abs() < 324. + margin
    }
    fn cast(&self, start: V, delta: V, pad: f32) -> Option<(f32, V)> {
        let (mut lo, mut hi, mut normal) = (0f32, 1f32, ZERO);
        for &(axis, dist) in &self.plane {
            let space = dist + pad - dot(start - self.at, axis);
            let speed = dot(delta, axis);
            if speed.abs() < 0.0001 {
                if space < 0. {
                    return None;
                }
            } else if speed > 0. {
                hi = hi.min(space / speed)
            } else if space / speed > lo {
                lo = space / speed;
                normal = axis
            }
            if lo > hi {
                return None;
            }
        }
        Some((lo, normal))
    }
}
fn dot(a: V, b: V) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
#[derive(Default)]
pub struct Terrain {
    pub below: bool,
    cell: Option<(i32, i32)>,
    sites: Vec<Site>,
}
impl Terrain {
    pub fn refresh(&mut self, p: V, t: &crate::book::Ticket, g: usize) {
        self.build(p, t, g, false)
    }
    pub fn build(&mut self, p: V, t: &crate::book::Ticket, g: usize, hunters: bool) {
        if self.below {
            return;
        }
        let d = p - START;
        let cell = ((d.0 / 1710.).round() as i32, (d.1 / 2050.).round() as i32);
        if self.cell == Some(cell) {
            return;
        }
        self.cell = Some(cell);
        self.sites.clear();
        for j in cell.1 - 1..=cell.1 + 1 {
            for i in cell.0 - 1..=cell.0 + 1 {
                if !crate::prairie::farmland(i, j)
                    && crate::homestead::town(i, j).is_none()
                    && ((i == 0 && j == 0) || site_seed(i, j, t) % 5 < 2)
                {
                    let site = Site::new(i, j, t, g);
                    let (sin, cos) = site.angle.sin_cos();
                    let first = self.sites.len();
                    for &(x, y, w) in site.piers().iter().skip(1) {
                        let at = site.at + V(x * cos - y * sin, 0.71 * (y * cos + x * sin)) * site.size
                            - crate::plant::BOOTS;
                        let plane = std::array::from_fn(|idx| {
                            let u = V::dir(idx as f32 * TAU / PLANES as f32);
                            (u, V(u.0, u.1 * 0.71).len() * w * site.size)
                        });
                        self.sites.push(Site {
                            at,
                            kind: 6,
                            angle: 0.,
                            size: 1.,
                            plane,
                        });
                    }
                    self.sites.insert(first, site);
                }
                crate::trail::solids(i, j, hunters, |at, rx, ry| {
                    let plane = std::array::from_fn(|ix| {
                        let axis = V::dir(ix as f32 * TAU / PLANES as f32);
                        (axis, V(axis.0 * rx, axis.1 * ry).len())
                    });
                    self.sites.push(Site {
                        at,
                        kind: 6,
                        angle: 0.,
                        size: 1.,
                        plane,
                    })
                });
            }
        }
    }
    /// Finite blockers for the lamp. Use the same footprint as movement.
    pub fn screens(&self, mut add: impl FnMut(V, f32, f32)) {
        for s in &self.sites {
            if s.kind == 6 {
                let width = s.plane[0].1;
                let depth = s.plane[PLANES / 4].1;
                if width > 75. && depth < 17. {
                    continue;
                }
                let h = if width < 17. {
                    240.
                } else if width > 129. {
                    290.
                } else {
                    84.
                };
                add(s.at, width * 0.91, h);
            } else {
                add(s.at, 79. * s.size, 238. * s.size)
            }
        }
    }
    pub fn corner(&self, hero: V) -> Option<V> {
        let mut nearest = 1100.;
        let mut place = None;
        crate::homestead::visible(hero, |lot| {
            let w = if lot.kind == 2 { 76. } else { 123. };
            let at = lot.at - V(0., 56.);
            for v in [
                V(w + 52., -36.),
                V(-w - 52., -36.),
                V(w * 0.79, 109.),
                V(-w * 0.79, 109.),
                V(w * 0.79, -109.),
                V(-w * 0.79, -109.),
            ] {
                let p = self.slide(at + v, 44.);
                let d = (p - hero).len();
                if d > 290. && d < nearest && self.trace(hero, p, 3.).is_some() {
                    place = Some(p);
                    nearest = d;
                }
            }
        });
        place
    }
    pub fn lair(&self, hero: V) -> Option<V> {
        self.sites
            .iter()
            .filter(|s| s.kind != 6)
            .map(|s| self.slide(s.at + V(154., -89.) * s.size, 43.))
            .filter(|v| (*v - hero).len() > 250. && (*v - hero).len() < 1100.)
            .min_by(|a, b| (*a - hero).len().total_cmp(&(*b - hero).len()))
    }
    pub fn slide(&self, p: V, pad: f32) -> V {
        self.separate(p, pad, 0.)
    }
    pub fn rider(&self, p: V) -> V {
        self.separate(p, 34., 39.)
    }
    fn separate(&self, mut p: V, pad: f32, half: f32) -> V {
        if self.below {
            return crate::basin::slide(p, pad, half);
        }
        for s in &self.sites {
            if !s.near(p, pad + half) {
                continue;
            }
            let mut least = 10000.;
            let mut normal = ZERO;
            for &(axis, dist) in &s.plane {
                let depth = dist + pad + half * axis.1.abs() - dot(p - s.at, axis);
                if depth < least {
                    least = depth;
                    normal = axis
                }
                if depth <= 0. {
                    break;
                }
            }
            if least > 0. {
                p = p + normal * (least + 0.05)
            }
        }
        p
    }
    pub fn trace(&self, a: V, b: V, pad: f32) -> Option<V> {
        if self.below {
            return crate::basin::trace(a, b, pad);
        }
        let d = b - a;
        let margin = pad + d.0.abs().max(d.1.abs()) * 0.5;
        self.sites
            .iter()
            .filter(|s| s.near(a + d * 0.5, margin))
            .filter_map(|s| s.cast(a, d, pad).map(|x| x.0))
            .min_by(f32::total_cmp)
            .map(|t| a + d * t)
    }
    // A bounded visibility search around adjacent obstacles. Solve only
    // on obstructed approaches. Compress a chain of cells to one clear
    // segment, then let the contact solver follow it at normal speed.
    pub fn waypoint(&self, p: V, goal: V, pad: f32) -> Option<V> {
        if self.below {
            return crate::basin::path(p, goal, pad);
        }
        use std::collections::VecDeque;
        const W: usize = 45;
        const H: usize = 65;
        const MID: usize = W * H / 2;
        let step = 46.;
        let at = |i: usize| p + V((i % W) as f32 - 22., (i / W) as f32 - 32.) * step;
        let mut parent = [usize::MAX; W * H];
        let mut frontier = VecDeque::from([MID]);
        parent[MID] = MID;
        let mut finish = MID;
        let mut best = (goal - p).len();
        let margin = pad - 0.6;
        while let Some(i) = frontier.pop_front() {
            let a = at(i);
            let distance = (goal - a).len();
            if distance < best {
                finish = i;
                best = distance;
            }
            if i != MID && self.trace(a, goal, margin).is_none() {
                finish = i;
                break;
            }
            let mut adj = [i.wrapping_sub(1), i + 1, i.wrapping_sub(W), i + W];
            if (goal - a).0 > 0. {
                adj.swap(0, 1);
            }
            if (goal - a).1 > 0. {
                adj.swap(2, 3);
            }
            for j in adj {
                if j >= W * H || parent[j] != usize::MAX || (j % W).abs_diff(i % W) > 1 {
                    continue;
                }
                if self.trace(a, at(j), margin).is_some() {
                    continue;
                }
                parent[j] = i;
                frontier.push_back(j);
            }
        }
        while finish != MID {
            if self.trace(p, at(finish), margin).is_none() {
                return Some(at(finish));
            }
            finish = parent[finish];
        }
        None
    }
    pub fn steer(&self, p: V, goal: V, pad: f32, side: f32) -> V {
        if self.below {
            return (crate::basin::path(p, goal, pad).unwrap_or(goal) - p).unit();
        }
        let d = goal - p;
        let margin = pad + d.0.abs().max(d.1.abs()) * 0.5;
        for s in &self.sites {
            if !s.near(p + d * 0.5, margin) {
                continue;
            }
            if let Some((t, n)) = s.cast(p, d, pad - 0.3) {
                let distance = t * d.len();
                if distance > 154. || n == ZERO {
                    continue;
                }
                let tangent = n.normal() * side;
                return (tangent * (1. - distance / 220.) + d.unit() * (distance / 158.) + n * 0.09)
                    .unit();
            }
        }
        d.unit()
    }
}
// Ground shadows are deposited before the actors. Opaque stone passes
// through the same depth ordering as rooted plants, the rider and live rigs.
pub struct Stone {
    pub at: V,
    mesh: Mesh,
}
impl Stone {
    pub fn surface(&self, p: &mut Pen) {
        let mut q = p.at(self.at.0, self.at.1, 1.);
        q.cel = self.mesh.cel as u8;
        self.mesh.face(&mut q)
    }
}
pub fn prepare(p: &mut Pen, f: &Fight, motion: bool) -> Vec<Stone> {
    let mut stones = Vec::with_capacity(3);
    for site in &f.terrain.sites {
        if site.kind == 6 {
            continue;
        }
        let cam = f.camera - site.at;
        if cam.0.abs() > HALF_X + 630. || cam.1.abs() > HALF_Y + 660. {
            continue;
        }
        let cel = if motion {
            1 + (f.time * 8.) as u32 % 3
        } else {
            0
        };
        let mut mesh = site.mesh(cam, cel);
        let mut q = p.at(site.at.0, site.at.1, 1.);
        q.cel = 0;
        mesh.shadow(&mut q, f.ground);
        mesh.faces.sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
        stones.push(Stone { at: site.at, mesh });
    }
    stones
}
#[cfg(test)]
pub fn draw(p: &mut Pen, f: &Fight, motion: bool) {
    for stone in prepare(p, f, motion) {
        stone.surface(p)
    }
}

#[cfg(test)]
mod regression {
    use super::*;
    fn arena(kind: usize) -> (Fight, V) {
        let mut f = Fight::new(crate::book::Save::default().fresh(18592 + kind as u32));
        let site = f
            .terrain
            .sites
            .iter()
            .find(|s| (s.at.0 - START.0).abs() < 440. && (s.at.1 - START.1).abs() < 800.)
            .unwrap();
        let centre = site.at + V(0., -66.);
        assert_eq!(site.kind, kind);
        // Exercise one monument in isolation from the adjacent burial sites.
        f.terrain.sites.retain(|s| s.kind < 6);
        f.hunt.sites.retain(|s| s.kind < 6);
        f.pending = 0;
        f.hero = centre + V(-293., 0.);
        f.camera = f.hero;
        f.spawn(1);
        let e = &mut f.foes[0];
        e.born = 0.;
        e.p = centre + V(251., 0.);
        e.side = 1.;
        (f, centre)
    }
    #[test]
    fn all_six_solids_stop_walk_and_push_and_allow_a_slide() {
        for k in 0..6 {
            let (mut f, c) = arena(k);
            f.foes.clear();
            f.pending = 1;
            f.next = 500.;
            f.push = V(416., 0.);
            for _ in 0..160 {
                f.update(V(1., 0.));
                assert_eq!(f.hero, f.terrain.rider(f.hero));
                assert!(f.hero.0 < c.0, "walked through {k}")
            }
            let y = f.hero.1;
            for _ in 0..112 {
                f.update(V(0., 1.))
            }
            assert!(f.hero.1 > y + 129., "stuck against {k}");
        }
    }
    #[test]
    fn even_a_one_tick_crossing_hits_stone_instead_of_the_enemy() {
        for k in 0..6 {
            let (mut f, c) = arena(k);
            f.hero = c + V(-199., 0.);
            f.camera = c;
            f.foes[0].p = c + V(201., 0.);
            let hp = f.foes[0].hp;
            let target = f.foes[0].p;
            assert!(f.terrain.trace(f.hero, target, 0.).is_some());
            f.shots.push(Shot {
                volley: 1,
                track: Default::default(),
                origin: f.hero,
                p: f.hero,
                v: (target - f.hero) * (1. / STEP),
                power: 1000.,
                crit: false,
                left: 7,
                bounce: 2,
                life: 1.,
                hits: vec![],
            });
            f.update(ZERO);
            assert!(f.shots.is_empty());
            assert!(f.fx.iter().any(|a| matches!(a.a, Art::Chip)));
            assert_eq!(f.foes[0].hp, hp);
            assert_eq!(f.fired, 0);
            f.spawn(1);
            f.foes[1].p = f.hero + V(0., 484.);
            f.foes[1].born = 0.;
            f.update(ZERO);
            assert_eq!(f.target, Some(f.foes[1].id));
        }
    }
    #[test]
    fn hunters_leave_cover_on_either_side() {
        for k in 0..6 {
            for side in [-1., 1.] {
                let (mut f, _) = arena(k);
                f.cool = 100.;
                f.foes[0].side = side;
                for _ in 0..2400 {
                    f.update(ZERO);
                    let e = &f.foes[0];
                    assert_eq!(e.p, f.terrain.slide(e.p, e.radius() + 7.));
                    if f.t.hp < 5 {
                        break;
                    }
                }
                assert!(
                    f.t.hp < 5,
                    "stalled near kind {k} side {side} at {:?}",
                    f.foes[0].p
                )
            }
        }
    }

    #[test]
    fn stone_covers_the_rear_silhouette_and_releases_the_front_one() {
        use violet::Canvas;
        // Stress the renderer with an intentional overlap. In ordinary play
        // the collision hull keeps the two body centres much farther apart.
        let (mut f, _) = arena(2);
        let site = f
            .terrain
            .sites
            .iter()
            .find(|s| s.kind == 2 && (s.at - START).len() < 900.)
            .unwrap();
        let at = site.at;
        f.camera = at;
        f.hero = at + V(325., 502.);
        f.patch.roots.clear();
        let mut e = f.foes.remove(0);
        e.k = 4;
        e.born = 0.;
        e.dir = V(0.56, 0.82);
        let mut c = Canvas::new(720, 1600);
        let mut frame = |f: &Fight| {
            c.px.fill(0xff352e30);
            let o = crate::dirt::offset(f, false);
            let mut p = Pen::new(&mut c);
            let stones = prepare(&mut p.at(o.0, o.1, ZOOM), f, false);
            crate::action::compose(&mut p, f, false, &stones);
            c.px.to_vec()
        };
        let before = frame(&f);
        e.p = at - V(0., e.scale() * FEET + 2.);
        f.foes.push(e);
        let back = frame(&f);
        f.foes[0].p.1 += 4.;
        let front = frame(&f);
        let mut hidden = 0;
        let mut showing = 0;
        for y in 637..792 {
            for x in 332..388 {
                let i = y * 720 + x;
                if before[i] != 0xff352e30 {
                    if before[i] != back[i] {
                        hidden += 1
                    }
                    if before[i] != front[i] {
                        showing += 1
                    }
                }
            }
        }
        assert!(
            showing > 500 && hidden < showing / 10,
            "rear {hidden} front {showing}"
        );
    }
}

#[cfg(feature = "proof")]
pub fn arch_proof(c: &mut violet::Canvas) {
    c.px.fill(0xffb7b7bb);
    let mut site = Site::new(0, 0, &crate::book::Save::default().fresh(50), 7);
    site.size = 1.;
    for row in 0..4 {
        for col in 0..2 {
            site.angle = -0.43 + (row * 2 + col) as f32 * 0.86 / 7.;
            let mut mesh = site.mesh(
                V((col as f32 - 0.5) * 540., (row as f32 - 1.5) * 320.),
                row as u32,
            );
            let mut pen = Pen::new(c);
            let mut q = pen.at(180. + 360. * col as f32, 322. + 390. * row as f32, 1.28);
            mesh.shadow(&mut q, 0);
            mesh.faces.sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
            mesh.face(&mut q);
        }
    }
}

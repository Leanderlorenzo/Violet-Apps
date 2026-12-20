// Perspective ink pass. The world, collision polygons and simulation clock
// are shared with Hurl. All elevations below are in maze units.
use crate::{game::*, math::*, world::*};
#[path = "air.rs"]
mod air;
#[path = "cast.rs"]
mod cast;
#[path = "terrain.rs"]
mod terrain;

pub const INK: u32 = 0x30202d;
const SLATE: u32 = 0x504153;
const WHITE: u32 = 0xfff5dc;
const RED: u32 = 0xe93523;
const GOLD: u32 = 0xf6ad49;
const HONEY: u32 = 0xffce87;
const DUST: u32 = 0xf6cc99;
const BODY: u32 = 0xe7ded6;
const SHADE: u32 = 0x817e96;
const DEEP: u32 = 0x291e2b;
const SUN: V = v(-0.92, 0.74);
const TAU: f32 = std::f32::consts::TAU;
#[inline]
fn paint(a: u32, b: u32, f: f32) -> u32 {
    let s = (f.clamp(0., 1.) * 256.) as u32;
    let t = 256 - s;
    const RB: u32 = 0xff00ff;
    0xff000000
        | (((a & RB) * t + (b & RB) * s) >> 8) & RB
        | (((a & 0xff00) * t + (b & 0xff00) * s) >> 8) & 0xff00
}
#[inline]
fn tone(c: u32, n: f32) -> u32 {
    let d = n as i32;
    let ch = |s: u32| (((c >> s & 255) as i32 + d).clamp(0, 255)) as u32;
    0xff000000 | ch(16) << 16 | ch(8) << 8 | ch(0)
}
#[inline]
fn random(x: i32, y: i32) -> u32 {
    let mut a = (x as u32)
        .wrapping_mul(569357)
        .wrapping_add((y as u32).wrapping_mul(789221))
        .wrapping_add(41063);
    a = (a ^ (a >> 16)).wrapping_mul(0x7feb352d);
    a = (a ^ (a >> 15)).wrapping_mul(0x846ca68b);
    a ^ (a >> 16)
}
#[inline]
fn unit(x: i32, y: i32) -> f32 {
    (random(x, y) >> 8) as f32 * (1. / 16777216.)
}
fn noise(x: f32, y: f32) -> f32 {
    let a = x.floor() as i32;
    let b = y.floor() as i32;
    let f = ease(x - a as f32);
    let g = ease(y - b as f32);
    let row = |q| unit(a, q) * (1. - f) + unit(a + 1, q) * f;
    row(b) * (1. - g) + row(b + 1) * g - 0.5
}
#[derive(Clone, Copy, Default)]
pub struct Lens {
    eye: V,
    front: V,
    depth: f32,
    elev: f32,
    f: f32,
    sky: f32,
    pub center: V,
    d: f32,
}
#[derive(Clone, Copy, Default, Debug)]
struct Pt {
    p: V,
    z: f32,
}
fn pt(p: V, z: f32) -> Pt {
    Pt { p, z }
}
impl Pt {
    fn to(self, b: Pt, t: f32) -> Self {
        pt(self.p.to(b.p, t), self.z + (b.z - self.z) * t)
    }
    fn shift(self, d: V, h: f32) -> Self {
        pt(self.p + d, self.z + h)
    }
    fn floor(self) -> Self {
        pt(self.p + SUN * self.z, 0.)
    }
}
#[derive(Clone, Copy, Default, Debug)]
struct Screen {
    q: V,
    w: f32,
}
impl Lens {
    pub fn new(g: &Game, h: f32, d: f32) -> Self {
        let c = &g.cam;
        let size = (h / 800.).powf(0.48);
        let sky = h * 0.251;
        let open = ease(g.time / 0.63);
        let depth = (274. + open * 55.) * size;
        let framing = 1. - open * 0.255;
        let scale = 1.72 * size * framing * (1. + c.zoom * 0.84);
        let elev = h * 0.459 / (1.72 * size * framing);
        let eye = g.player.p
            + v(c.bias.x * 0.62, c.bias.y * (0.62 - 0.26 * open))
            + c.shock * 0.78
            + c.jolt * 0.72;
        Self {
            eye,
            front: V::dir(-c.tilt * 0.84),
            depth,
            elev,
            f: scale * depth,
            sky,
            center: v(180., sky),
            d,
        }
    }
    fn dist(self, p: V) -> f32 {
        (p - self.eye).dot(self.front)
    }
    #[inline]
    fn map(self, at: Pt) -> Screen {
        let w = self.f / (self.depth + self.dist(at.p) - 0.225 * at.z).max(35.);
        Screen {
            q: (self.center + v((at.p - self.eye).dot(self.front.perp()), self.elev - at.z) * w)
                * self.d,
            w,
        }
    }
    pub fn screen(self, p: V, z: f32) -> V {
        self.map(pt(p, z)).q
    }
    pub fn plane(self, q: V, z: f32) -> V {
        let q = q * (1. / self.d) - self.center;
        let far = (self.f * (self.elev - z) / q.y.max(2.) - self.depth + 0.225 * z).min(525.);
        self.eye + v(far, q.x * ((self.depth + far - 0.225 * z) / self.f)).rot(self.front)
    }
    pub fn heading(self, p: V, q: V) -> V {
        let a = self.screen(p, 0.) * (1. / self.d);
        let delta = q - a;
        self.front * (-delta.y * 1.23) + self.front.perp() * delta.x
    }
    pub fn target(self, g: &Game, q: V) -> V {
        let player = &g.player;
        let test = |p, z, h: f32, r: f32| {
            let a = self.screen(p, z);
            let b = self.screen(p, z + h);
            (near_seg(q, a, b) - q).len() < r * self.map(pt(p, z)).w + 2.
        };
        let dz = if player.beast {
            player.leap.lift * 39.
        } else {
            0.
        };
        if test(player.p, dz + 5., if player.beast { 19. } else { 48. }, 12.) {
            return player.p;
        }
        for b in &g.guards {
            if b.state == State::Patrol && test(b.p, 4., 43., 10.) && g.world.clear(player.p, b.p) {
                return b.p;
            }
        }
        for r in &g.world.rocks {
            if r.live && r.fuel && test(r.p, 1., 27., r.radius) {
                return r.p;
            }
        }
        let floor = self.plane(q, 0.);
        if player.beast {
            // Intersect the face of a pillar as well as its footprint.
            let mut best = 10000.;
            let mut point = floor;
            for (idx, w) in g.world.walls.iter().enumerate() {
                if w.hi.x < self.eye.x - 198. || w.lo.x > self.eye.x + 540. {
                    continue;
                }
                let center = (w.lo + w.hi) * 0.5;
                let (_, peak, _) = terrain::summit(w, idx as u32);
                let pier = (w.hi - w.lo).len() < 170.;
                for step in 0..=29 {
                    let height = step as f32 * 6.;
                    if height > peak * 1.08 || height > self.elev - 9. {
                        break;
                    }
                    let spot = self.plane(q, height);
                    if w.push(spot, 1.0).len2() > 0.
                        && height <= peak * 1.05 * self.relief(spot, center, player.p, pier)
                    {
                        let depth = self.dist(spot);
                        if depth < best {
                            best = depth;
                            point = spot
                        }
                    }
                }
            }
            return point;
        }
        floor
    }
}
pub struct View {
    pub height: usize,
    pub density: usize,
    pub pixels: Vec<u32>,
    lens: Lens,
    n: usize,
    m: usize,
    d: f32,
    depth: Vec<f32>,
    pigment: Vec<i8>,
    shadows: bool,
    stage: u8,
    land: terrain::Land,
    trail: air::Trail,
    layer: u8,
    edges: Vec<u8>,
    bounds: [usize; 4],
    clock: f32,
}
impl View {
    pub fn new(height: usize) -> Self {
        let mut pigment = Vec::with_capacity(512 * 512);
        // Pigment density varies inside each material, sampled in object space.
        let mut rng = Rng(329475);
        let grid: Vec<_> = (0..512 * 512).map(|_| rng.f() - 0.5).collect();
        for j in 0..512 {
            for i in 0..512 {
                let dye = |k: usize| {
                    let x = i / k;
                    let y = j / k;
                    let size = 512 / k;
                    let u = ease((i % k) as f32 / k as f32);
                    let t = ease((j % k) as f32 / k as f32);
                    let r = |row: usize| {
                        let off = (row % size) * size;
                        grid[off + x] * (1. - u) + grid[off + (x + 1) % size] * u
                    };
                    r(y) * (1. - t) + r(y + 1) * t
                };
                pigment.push(
                    (dye(64) * 16. + dye(24) * 10. + dye(8) * 7. + dye(3) * 5. + dye(1) * 5.) as i8,
                );
            }
        }
        Self {
            height,
            density: 1,
            pixels: vec![],
            lens: Lens::default(),
            n: 0,
            m: 0,
            d: 1.,
            depth: vec![],
            pigment,
            shadows: false,
            stage: 255,
            land: Default::default(),
            trail: Default::default(),
            layer: 0,
            edges: vec![],
            bounds: [0; 4],
            clock: 0.,
        }
    }
    fn view(&self, a: Pt) -> Screen {
        self.lens.map(a)
    }
    fn inside(&self, p: V, r: f32) -> bool {
        let q = self.view(pt(p, 0.));
        let t = r * q.w * self.d;
        self.lens.dist(p) > -self.lens.depth + 36.
            && self.lens.dist(p) < 1050.
            && q.q.x >= -t
            && q.q.x < self.n as f32 + t
            && q.q.y < self.m as f32 + 2.2 * t
    }
    pub fn draw(&mut self, g: &Game) {
        self.d = self.density as f32;
        self.n = 360 * self.density;
        self.m = self.height * self.density;
        self.pixels.resize(self.n * self.m, 0);
        self.depth.resize(self.n * self.m, 0.);
        self.depth.fill(0.);
        self.edges.resize(self.n * self.m, 0);
        self.lens = Lens::new(g, self.height as f32, self.d);
        self.clock = g.clock;
        self.landscape(g);
        self.action(g);
        self.cues(g);
        self.hud(g);
        let red = (g.hurt / 0.136).powi(2) * 0.55;
        let dark = if g.death > 0. {
            ease((g.death - 0.44) / 0.34)
        } else if g.win > 0. {
            ease((g.win - 0.12) / 0.245)
        } else {
            0.
        };
        if red + dark > 0.001 {
            for c in &mut self.pixels {
                *c = paint(paint(*c, 0xd83727, red), 0x251a2b, dark)
            }
        }
    }
    // Antialiased nib anchored to the surface, with reciprocal-depth clipping.
    #[inline]
    fn stroke(&mut self, a: Screen, b: Screen, width: f32, c: u32, opacity: f32) {
        let a0 = a.q;
        let b0 = b.q;
        let delta = b0 - a0;
        let r = width * self.d * 0.5;
        let len = delta.len2();
        let inv = 1. / len.max(0.0001);
        let pad = r + 0.71;
        let lo = (a0.y.min(b0.y) - pad).max(0.) as usize;
        let hi = ((a0.y.max(b0.y) + pad + 1.) as usize).min(self.m);
        let (x0, x1) = (a0.x.min(b0.x) - pad, a0.x.max(b0.x) + pad);
        if x1 < 0. || x0 >= self.n as f32 {
            return;
        }
        let line = delta.y.abs() > 0.1;
        let slope = if line { delta.x / delta.y } else { 0. };
        let band = pad * (1. + slope.abs());
        for y in lo..hi {
            let py = y as f32 + 0.5 - a0.y;
            let at = a0.x + py * slope;
            let (u, vv) = if line {
                (x0.max(at - band), x1.min(at + band))
            } else {
                (x0, x1)
            };
            for x in u.max(0.) as usize..((vv + 1.) as usize).min(self.n) {
                let off = v(x as f32 + 0.5 - a0.x, py);
                let t = (off.dot(delta) * inv).clamp(0., 1.);
                let dd = (off - delta * t).len2();
                if dd > pad * pad {
                    continue;
                }
                let i = y * self.n + x;
                let z = a.w + (b.w - a.w) * t;
                if z + 0.012 * z * z + 0.0004 < self.depth[i] {
                    continue;
                }
                let cover = (0.53 + r - dd.sqrt()).clamp(0., 1.).min(r * 2.);
                self.pixels[i] = paint(self.pixels[i], c, cover * opacity);
            }
        }
    }
    fn pen(&mut self, a: Pt, b: Pt, width: f32, c: u32, op: f32) {
        self.stroke(self.view(a), self.view(b), width, c, op);
    }
    fn ui(&mut self, a: V, b: V, width: f32, c: u32, op: f32) {
        self.stroke(
            Screen {
                q: a * self.d,
                w: 40.,
            },
            Screen {
                q: b * self.d,
                w: 40.,
            },
            width,
            c,
            op,
        );
    }
    // A linearly interpolated wash on a triangular patch of rock, fabric or shadow.
    fn tri(
        &mut self,
        mut a: Screen,
        mut b: Screen,
        mut c: Screen,
        base: u32,
        dye: f32,
        wash: Option<(u32, f32, f32)>,
    ) {
        use std::mem::swap;
        if a.q.y > b.q.y {
            swap(&mut a, &mut b)
        }
        if b.q.y > c.q.y {
            swap(&mut b, &mut c)
        }
        if a.q.y > b.q.y {
            swap(&mut a, &mut b)
        }
        let h = c.q.y - a.q.y;
        if h < 0.001 || c.q.y <= 0. || a.q.y >= self.m as f32 {
            return;
        }
        let left = (b.q.x - a.q.x) * h < (c.q.x - a.q.x) * (b.q.y - a.q.y);
        let along = |i: Screen, j: Screen, y: f32| {
            let t = (y - i.q.y) / (j.q.y - i.q.y).max(0.00001);
            (i.q.x + (j.q.x - i.q.x) * t, i.w + (j.w - i.w) * t)
        };
        let f = self.lens.f;
        for y in (a.q.y + 0.5) as usize..((c.q.y + 0.5) as usize).min(self.m) {
            let row = y as f32 + 0.5;
            let l = along(a, c, row);
            let r = if row < b.q.y {
                along(a, b, row)
            } else {
                along(b, c, row)
            };
            let ((x0, w0), (x1, w1)) = if left { (r, l) } else { (l, r) };
            let dw = (w1 - w0) / (x1 - x0).max(0.001);
            let start = (x0 + 0.5) as usize;
            let end = ((x1 + 0.5) as usize).min(self.n);
            if start >= end {
                continue;
            }
            let mut w = w0 + (start as f32 + 0.5 - x0) * dw;
            let row0 = y * self.n;
            let pigment = if let Some((ink, src, delta)) = wash {
                paint(base, ink, ((row - src) * delta).clamp(0., 1.))
            } else {
                base
            };
            if self.shadows {
                for x in start..end {
                    let i = row0 + x;
                    if self.depth[i] == 0. || (dye > 0.4 && self.depth[i] == -1.) {
                        self.depth[i] = if dye > 0.4 { -2. } else { -1. };
                        self.pixels[i] = paint(self.pixels[i], base, dye);
                    }
                }
                continue;
            }
            let invw = 1. / w.max(0.05);
            let right = 1. / (w + dw * (end - start) as f32).max(0.05);
            let linear = |x: usize, s: f32| {
                let u = (x as f32 / self.d - 180.) * s + self.lens.eye.y;
                let z = self.lens.elev - (row / self.d - self.lens.sky) * s;
                let v = self.lens.eye.x + f * s - self.lens.depth + 0.225 * z;
                (u + 0.55 * v, v * 0.56 - z)
            };
            let (u0, v0) = linear(start, invw);
            let (u1, v1) = linear(end, right);
            let delta = 2.5 * 1024. / (end - start) as f32;
            let (du, dv) = (((u1 - u0) * delta) as i32, ((v1 - v0) * delta) as i32);
            let (mut tx, mut ty) = ((u0 * 2560.) as i32, (v0 * 2560.) as i32);
            for x in start..end {
                let i = row0 + x;
                if w > self.depth[i] {
                    let tooth = self.pigment
                        [((ty >> 1) as usize & 0x3fe00) | ((tx >> 10) as usize & 511)]
                        as f32;
                    self.depth[i] = w;
                    self.pixels[i] = tone(pigment, tooth * dye);
                }
                tx = tx.wrapping_add(du);
                ty = ty.wrapping_add(dv);
                w += dw;
            }
        }
    }
    fn facet(&mut self, a: Pt, b: Pt, c: Pt, color: u32, dye: f32) {
        self.tri(self.view(a), self.view(b), self.view(c), color, dye, None)
    }
    fn wash(&mut self, a: Pt, b: Pt, c: Pt, color: u32, dest: u32, _: usize) {
        let (a, b, c) = (self.view(a), self.view(b), self.view(c));
        let start = (a.q.y + b.q.y) * 0.5;
        let du = c.q.y - start;
        self.tri(
            a,
            b,
            c,
            color,
            1.48,
            Some((dest, start, if du.abs() > 1. { 1. / du } else { 0. })),
        )
    }
}

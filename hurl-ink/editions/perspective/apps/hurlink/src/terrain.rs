use super::*;

#[derive(Default)]
pub(super) struct Land {
    spurs: Vec<Mesa>,
    sky: Vec<u32>,
    sw: usize,
    sh: usize,
}
struct Mesa {
    rings: Vec<[Pt; 6]>,
    lo: V,
    hi: V,
    id: u32,
}
pub(super) fn summit(w: &Wall, id: u32) -> (Rng, f32, bool) {
    let mut rng = Rng(random(id as i32, 182) | 1);
    let extent = w.hi - w.lo;
    let pier = extent.x < 115. && extent.y < 118. && extent.x > 42. && extent.y > 42.;
    let mut high = if pier {
        rng.range(92., 161.)
    } else {
        rng.range(50., 85.)
    };
    if id == 0 && pier {
        high = 161.
    }
    if id == 1 && pier {
        high = 123.
    }

    (rng, high, pier)
}
impl Lens {
    // Picking and drawing use the same cutaway. A low ridge behind the
    // player must never intercept a touch meant for a tall distant spire.
    pub(super) fn relief(self, spot: V, center: V, player: V, pier: bool) -> f32 {
        let lens = self;
        let d = spot - player;
        let sidestep = ease((d.y.abs() - 20.) / 82.);
        let edge = ease((d.x + 8.) / 90.);
        // Cut away the near face of a ridge when the player runs behind it.
        let low = if pier {
            let mid = center - player;
            let visible = ease((mid.y.abs() - 17.) / 52.);
            let past = ease((mid.x + 5.) / 43.);
            0.092 + 0.908 * (visible + (1. - visible) * past) * ease((mid.x + 124.) / 101.)
        } else {
            0.035 + 0.965 * (edge + (1. - edge) * sidestep * ease((d.x + 103.) / 107.))
        };
        let distance = ease((lens.dist(spot) - 311.) / 630.);
        low * (1. - 0.69 * distance)
    }
}
impl Mesa {
    fn build(w: &Wall, id: u32) -> Self {
        let (mut rng, high, pier) = summit(w, id);
        let r = &mut rng;
        let mut rim = vec![];
        let center = (w.lo + w.hi) * 0.5;
        let tail = r.dir() * r.range(4., 14.);
        let mut edges = Vec::new();
        for j in 0..w.points.len() {
            let a = w.points[j];
            let b = w.points[(j + 1) % w.points.len()];
            let n = ((b - a).len() / if pier { 12. } else { 18. })
                .ceil()
                .max(1.) as usize;
            for i in 0..n {
                let p = a.to(
                    b,
                    (i as f32 + if i == 0 { 0. } else { r.range(-0.31, 0.31) }) / n as f32,
                );
                let normal = if i == 0 {
                    (w.normals[j] + w.normals[(j + w.normals.len() - 1) % w.normals.len()]).unit()
                } else {
                    w.normals[j]
                };
                edges.push((p, normal));
            }
        }
        for &(a, n) in &edges {
            let toward = if pier { (center - a) * 0.65 } else { -n * 11. };
            let flute = r.range(-4., 3.);
            let top = high * (1. + noise(a.x / 66., a.y / 61.) * 0.28 + r.range(-0.021, 0.018));
            let mut stack = [Pt::default(); 6];
            for (k, (dz, inset)) in [
                (0., 0.),
                (0.115, 0.21),
                (0.46, 0.4),
                (0.77, 0.57),
                (0.95, 0.76),
                (1., 1.),
            ]
            .into_iter()
            .enumerate()
            {
                let mut p =
                    a + toward * inset + n * (flute * (1. - inset * 0.5) + r.range(-1.4, 1.4));
                p += tail * (dz * dz);
                let z = if k == 0 {
                    0.
                } else {
                    top * (dz + r.range(-0.019, 0.019))
                };
                stack[k] = pt(p, z);
            }
            rim.push(stack);
        }
        if !pier {
            return Self {
                rings: rim,
                lo: w.lo,
                hi: w.hi,
                id,
            };
        }
        let mut rings = Vec::new();
        for i in 0..rim.len() {
            let a = rim[i];
            let b = rim[(i + 1) % rim.len()];
            for f in [0.21, 0.79] {
                let mut col = a;
                for j in 0..6 {
                    col[j] = a[j].to(b[j], f);
                }
                rings.push(col);
            }
        }
        Self {
            rings,
            lo: w.lo,
            hi: w.hi,
            id,
        }
    }
}

impl View {
    fn sky(&mut self) {
        let h = (self.lens.sky * self.d) as usize + 1;
        if self.land.sw != self.n || self.land.sh != h {
            let n = self.n;
            self.land.sw = n;
            self.land.sh = h;
            let scheme = match self.stage {
                0 => (0x7fa9ca, 0xf3e2d8, 0xf6bd8b),
                1 => (0xb6afd6, 0xfce3df, 0xff6666),
                _ => (0xe85146, 0xffab7e, 0xffefd5),
            };
            self.land.sky.clear();
            self.land.sky.reserve(h * n);
            let mut r = Rng(56731);
            for j in 0..h {
                let y = j as f32 / h as f32;
                for i in 0..n {
                    let x = i as f32 / n as f32;
                    let u = (x - 0.385) * 360.;
                    let v = y * self.lens.sky - self.lens.sky * 0.48;
                    let dst = (u * u + v * v).sqrt() / 19.;
                    let mist = noise(x * 2.6 + 2., y * 3.2)
                        + 0.51 * noise(x * 6. + 11., y * 6.6)
                        + 0.23 * noise(x * 19., y * 15.);
                    let mut c = paint(scheme.0, scheme.1, y * 0.88 + mist * 0.24);
                    let lint = noise(x * 4., y * 37. + mist * 2.) * 0.47 + mist;
                    c = paint(
                        c,
                        0xffedde,
                        ((lint - 0.16) * 1.8).max(0.) * ease((y - 0.24) * 1.8) * 0.52,
                    );
                    c = paint(c, 0xffd998, 0.31 / (0.68 + dst * dst * 0.29));
                    c = paint(c, scheme.2, ease((1.065 - dst) * 10.));
                    let grain = if dst < 0.99 { 1.8 } else { 6.5 };
                    self.land
                        .sky
                        .push(tone(c, (r.f() - 0.5) * grain + mist * 5.));
                }
            }
        }
        self.pixels[..h * self.n].copy_from_slice(&self.land.sky);
        let mut rng = Rng(137511);
        let offset = self.lens.eye.y * 0.006;
        for _ in 0..158 {
            let a = v(
                (rng.range(0., 360.) - offset).rem_euclid(360.),
                rng.range(0., self.lens.sky),
            );
            let s = rng.f().powi(4);
            if (a - v(138.6, self.lens.sky * 0.48)).len() < 20. {
                continue;
            }
            self.ui(
                a,
                a + v(0.27, 0.4) * s,
                0.41 + s * 0.59,
                0x5d323d,
                0.2 + rng.f() * 0.49,
            );
        }
        if self.stage == 2 {
            for (p, size) in [
                (v(116., 0.37 * self.lens.sky), 1.33),
                (v(109., 0.32 * self.lens.sky), 3.21),
                (v(102., 0.27 * self.lens.sky), 6.),
            ] {
                self.ui(p, p, size * 4., 0xffcca7, 0.11);
                self.ui(p, p, size * 2., 0xffffdc, 0.33);
            }
        }
    }
    fn sand(&mut self) {
        let lens = self.lens;
        let sky = lens.sky;
        let h = self.m;
        let shift = match self.stage {
            0 => 0xffcf82,
            1 => 0xeabca5,
            _ => 0xf7ca99,
        };
        let stride = 1. / self.d;
        for y in (sky * self.d) as usize..h {
            let row = y as f32 * stride;
            let sx = (row - sky).max(1.) / lens.elev;
            let z = lens.f / sx - lens.depth;
            let step = lens.front.perp() * (stride / sx);
            let origin = lens.eye + lens.front * z - step * (self.n as f32 * 0.5);
            let base = paint(0xffead1, shift, ease((row - sky) * 0.006 + 0.16));
            let base = paint(base, 0xe8a573, ease((row - sky - 330.) / 360.) * 0.44);
            let coord = |p: V| p * 1024.;
            let i = y * self.n;
            let mut a = (coord(origin).x * 4.) as i32;
            let mut b = (coord(origin).y * 4.) as i32;
            let da = coord(step).x as i32;
            let db = coord(step).y as i32;
            let strength = (sx * 1.35).clamp(0.06, 1.);
            let drift = 0.26 * (z + lens.eye.x);
            let wave = ((z + lens.eye.x) * 0.048).sin() * 4.;
            let mut u = (drift * 1024.) as i32;
            let mut t = ((origin.y * 0.35 + wave) * 1024.) as i32;
            for x in 0..self.n {
                let cloud =
                    self.pigment[((u >> 1) as usize & 0x3fe00) | ((t >> 10) as usize & 511)] as f32;
                let stain =
                    self.pigment[((a >> 1) as usize & 0x3fe00) | ((b >> 10) as usize & 511)] as f32;
                let mut c = base;
                if cloud < -2.8 {
                    c = paint(base, 0xb78b80, (-cloud - 2.8) * 0.018 * strength)
                }
                self.pixels[i + x] = tone(c, (stain * 0.91 + cloud * 0.65) * strength);
                a = a.wrapping_add(da * 4);
                b = b.wrapping_add(db * 4);
                t = t.wrapping_add(db / 3);
                u = u.wrapping_add(da / 3);
            }
        }
    }
    fn ridges(&mut self) {
        let sky = self.lens.sky;
        for k in 0..4 {
            let scale = [0.014, 0.008, 0.006, 0.004][k];
            let off = (self.lens.eye.y * 0.021 + self.lens.front.y * 42.) * (k as f32 + 1.);
            let crest = |x: f32| {
                let t = (x + off) * scale + 44. * k as f32;
                let slope = noise(t, 27.)
                    + 0.28 * noise(t * 3.4, 45.)
                    + 0.081 * noise(t * 9.1, 119.)
                    + 0.031 * noise(t * 23., 3.);
                let tall = [0.28, 0.19, 0.14, 0.124][k];
                sky * (0.858 + 0.081 * k as f32 - slope * tall)
            };
            let palette = [0xbe8b89, 0x987c88, 0xc49389, 0xf7bf88];
            let mut prev = 0.;
            for i in 0..self.n {
                let x = i as f32 / self.d;
                let y = crest(x);
                let grad = (crest(x + 7.) - crest(x - 6.)) / 13.;
                let v0 = y * self.d;
                let range = if k == 3 { 18. } else { sky * 0.46 };
                let color = if k == 3 {
                    0xffdbad
                } else {
                    paint(
                        palette[k],
                        if self.stage == 0 { 0x9fb7ca } else { 0xffc9a6 },
                        0.22,
                    )
                };
                let high = if k == 3 { 0xffe2b2 } else { 0xffd3b4 };
                for j in (v0 as usize)..(((y + range) * self.d) as usize).min(self.m) {
                    let d = j as f32 / self.d - y;
                    let tooth = self.pigment[((j & 511) << 9) + (i & 511)] as f32;
                    let idx = j * self.n + i;
                    let mut c = paint(color, high, (0.05 - grad * 0.46) * (1. - d / range));
                    c = paint(c, 0xffdec5, 0.56 * ease(d * 0.021));
                    c = tone(c, tooth * 0.66);
                    c = paint(c, self.pixels[idx], ease((d / range - 0.29) * 1.52));
                    self.pixels[idx] = c;
                }
                if i > 0 {
                    // Crest contour, breaking where the sun spills over the sand.
                    self.ui(
                        v(x - 1. / self.d, prev),
                        v(x, y),
                        0.39 + 0.17 * (grad.abs().min(1.)),
                        0x4d3440,
                        0.58,
                    );
                }
                prev = y;
            }
        }
    }
    fn scree(&mut self) {
        let eye = self.lens.eye;
        for i in (eye.x / 72.).floor() as i32 - 3..=(eye.x / 72.).floor() as i32 + 11 {
            for j in (eye.y / 72.).floor() as i32 - 8..=(eye.y / 72.).floor() as i32 + 8 {
                let mut r = Rng(random(i, j) | 1);
                let p = v(i as f32 + r.f(), j as f32 + r.f()) * 72.;
                if !self.inside(p, 57.) {
                    continue;
                }
                let span = r.range(11., 44.);
                let tint = if r.f() < 0.5 { 0xa37860 } else { 0xce8e64 };
                for _ in 0..(r.f() * 9.) as usize + 2 {
                    let a = p + r.dir() * r.range(0., span);
                    let s = r.range(0.23, 1.3).powi(3);
                    let d = v(r.range(-0.32, 0.32), 1.) * (s + 0.65);
                    self.pen(pt(a, 0.), pt(a + d, 0.), 0.36 + s * 0.06, INK, 0.64);
                    if s > 0.64 {
                        let top = pt(a + d * 0.57, 0.71 * s);
                        self.facet(pt(a, 0.), top, pt(a + d, 0.), tint, 1.);
                        self.pen(pt(a, 0.), top, 0.38, INK, 0.85);
                        self.pen(top, pt(a + d, 0.), 0.45, 0xffebc2, 1.);
                        self.pen(pt(a, 0.), pt(a + d * 1.32, 0.), 0.51, INK, 0.85);
                    }
                }
                if r.f() < 0.24 {
                    let foot = p - v(4., 17.);
                    let root = pt(foot, 0.);
                    let scale = r.range(0.43, 1.27);
                    for _ in 0..(6. + 9. * r.f()) as usize {
                        let d = r.dir();
                        let a = root.shift(d * r.range(0., 5.), 0.);
                        let b = a.shift(
                            v(-2., 1.3) * scale + d * r.range(0.4, 3.) * scale,
                            r.range(1.35, 6.) * scale,
                        );
                        self.pen(a, a.to(b, 0.56), 0.79, 0x754039, 0.91);
                        self.pen(a.to(b, 0.56), b.shift(O, scale * 0.68), 0.37, INK, 0.92);
                        self.pen(a, b.floor(), 0.43, 0x864539, 0.64);
                    }
                }
                if r.f() < 0.65 {
                    let mut q = p + v(10., 3.);
                    let d = v(r.range(-0.48, 0.48), 1.);
                    for k in 0..7 {
                        let end = q + d * r.range(2., 8.) + v(r.range(-0.8, 0.8), 0.);
                        if r.f() < 0.86 {
                            self.pen(pt(q, 0.), pt(end, 0.), 0.27 + 0.2 * r.f(), tint, 0.64);
                            if k < 4 {
                                self.pen(
                                    pt(q + v(1., 0.), 0.),
                                    pt(end + v(1., 0.), 0.),
                                    0.64,
                                    WHITE,
                                    0.68,
                                );
                            }
                        }
                        q = end;
                    }
                }
            }
        }
    }
    pub(super) fn landscape(&mut self, g: &Game) {
        if self.stage != g.stage {
            self.stage = g.stage;
            self.land.sw = 0;
            self.land.spurs = g
                .world
                .walls
                .iter()
                .enumerate()
                .map(|(index, w)| Mesa::build(w, index as u32))
                .collect();
        }
        self.sky();
        self.sand();
        self.ridges();
        let land = std::mem::take(&mut self.land);
        let lens = self.lens;
        let visible = |s: &&Mesa| {
            let radius = (s.hi.x - lens.eye.x + 340.).max(50.) * 0.46 + 120.;
            s.hi.x >= lens.eye.x - 199.
                && s.lo.x < lens.eye.x + 1010.
                && s.lo.y < lens.eye.y + radius
                && s.hi.y > lens.eye.y - radius
        };
        self.shadows = true;
        for s in land.spurs.iter().filter(visible) {
            self.mesa(s, g.player.p);
        }
        self.shadows = false;
        self.scree();
        self.ground_effects(g);
        for s in land.spurs.iter().filter(visible) {
            self.mesa(s, g.player.p);
        }
        self.land = land;
    }
}
impl View {
    fn mesa(&mut self, w: &Mesa, player: V) {
        let lens = self.lens;
        let n = w.rings.len();
        let pier = (w.hi - w.lo).len() < 170.;
        let center = (w.lo + w.hi) * 0.5;
        let span = w.hi - w.lo;
        let squeeze = |q: Pt| pt(q.p, q.z * lens.relief(q.p, center, player, pier));
        let mut sum = pt(O, 0.);
        for r in &w.rings {
            sum.p += r[5].p;
            sum.z += r[5].z;
        }
        let top = squeeze(pt(sum.p * (1. / n as f32), sum.z / n as f32 + 6.));
        for i in 0..n {
            let a = w.rings[i];
            let b = w.rings[(i + 1) % n];
            let d = lens.dist(a[0].p);
            let sep = a[0].p.y - lens.eye.y;
            if d < -220.
                || d > 1120.
                || (sep.abs() > 180. + (d + 260.) * 0.52 && span.x + span.y > 250.)
            {
                continue;
            }
            let fov = (lens.depth + d + 20.) * 187. / lens.f;
            if self.shadows && (sep > fov + 23. || sep < -fov - 143.) {
                continue;
            }
            let a = a.map(squeeze);
            let b = b.map(squeeze);
            if self.shadows {
                let p = a[0];
                let q = b[0];
                let r = a[4].floor();
                let t = b[4].floor();
                self.facet(p, q, t, 0x796078, 0.334);
                self.facet(p, r, t, 0x796078, 0.334);
                continue;
            }
            if sep.abs() > fov + 37. || d < -161. || d > 930. {
                if !pier && d >= -202. && d < 980. {
                    self.facet(a[5], b[5], top, 0xe0aa89, 1.17);
                }
                continue;
            }
            let mut rng = Rng(random(i as i32, w.id as i32 + 58) | 1);
            let haze = 0.94 * ease((d - 171.) / 730.);
            let mut base = if pier { 0x655974 } else { 0x7a6571 };
            if self.stage == 0 {
                base = 0x615b78
            }
            if self.stage == 1 {
                base = 0x73516a
            }
            let lit = if self.stage == 2 { 0xffc996 } else { 0xf5d1ad };
            let mid = if self.stage == 2 { 0xa37973 } else { 0x988690 };
            let fog = if self.stage == 0 { 0xd0cbd1 } else { 0xffc19b };
            let grain = rng.range(-3.5, 3.5);
            let stage = self.stage;
            let shade = |l: f32, level: usize| {
                let u = (l + 0.65) * 0.6;
                let mut s = paint(base, mid, u * 0.92);
                s = paint(s, lit, 0.9 * ease((u - 0.56) * 3.1));
                s = paint(
                    s,
                    if stage == 2 { 0xfa7655 } else { 0xe4a382 },
                    [0.83, 0.46, 0.08, 0., 0., 0.][level],
                );
                if level >= 4 {
                    s = paint(s, 0xffdfae, 0.28 + 0.17 * l);
                }
                // Expose a continuous, sunlit shoulder as the camera crosses a ridge.
                let reveal = ease((-d - 9.) / 38.);
                let cap = paint(
                    0xca8567,
                    0xf1be8e,
                    [0.02, 0.25, 0.76, 0.91, 1., 0.93][level],
                );
                paint(tone(paint(s, cap, reveal * 0.95), grain), fog, haze)
            };
            let ring_normal = |(s, t): (Pt, Pt)| {
                let e = t.p - s.p;
                v(e.y, -e.x).unit()
            };
            let smooth = ring_normal((a[1], b[1]));
            if d > 444. {
                let albedo = paint(0xab7e76, fog, haze);
                self.wash(a[0], b[0], a[5], albedo, paint(albedo, 0xffdbaa, 0.39), 0);
                self.wash(b[5], a[5], b[0], paint(albedo, 0xffdbaa, 0.39), albedo, 0);
                self.facet(a[5], b[5], top, paint(0xe3aa87, fog, haze), 0.76);
                self.pen(a[0], b[0], 0.38, INK, 0.55 * (1. - haze));
                self.pen(a[5], b[5], 0.41, INK, 0.6 * (1. - haze));
                continue;
            }
            let sun = v(0.14, -0.98);
            let quality = (1. - haze * 0.99).max(0.01);
            for j in 0..5 {
                let (x, y, m, f) = (a[j], b[j], a[j + 1], b[j + 1]);
                let normal = ring_normal((x, y));
                let taper = (x.p - m.p).dot(normal) / (m.z - x.z).max(0.8);
                let light =
                    normal.to(smooth, 0.43).dot(sun) * 0.92 + taper.clamp(-0.38, 0.5) * 0.41;
                let c = shade(light, j);
                let adj = shade(light * 0.74 + ring_normal((m, f)).dot(sun) * 0.26, j);
                let upper = shade(light, j + 1);
                self.wash(x, y, m, c, upper, 0);
                self.wash(f, m, y, upper, paint(c, adj, 0.4), 0);
            }
            self.facet(
                a[5],
                b[5],
                top,
                paint(tone(0xe3aa87, grain * 0.75), fog, haze),
                1.15,
            );
            // Dry edge of the cap. Retain parts of the intervening pen strokes.
            let edge = paint(INK, 0xae7263, haze);
            self.pen(a[0], b[0], 0.62 * quality, edge, 0.9);
            if rng.f() > 0.1 {
                self.pen(a[5], b[5], 0.82 * quality, edge, 0.84);
            }
            if rng.f() > 0.54 {
                self.pen(
                    a[4],
                    a[4].to(b[4], rng.range(0.29, 0.99)),
                    0.47 * quality,
                    edge,
                    0.75,
                );
            }
            let p = &w.rings[(i + n - 1) % n];
            let prev = ring_normal((p[2], w.rings[i][2]));
            let seam = prev.dot(smooth);
            let near = (a[2].p - center).len();
            let silhouette = prev.dot((a[2].p - lens.eye) + v(lens.depth, 0.))
                * smooth.dot((a[2].p - lens.eye) + v(lens.depth, 0.))
                < 0.;
            if seam < 0.85 || rng.f() < 0.25 || silhouette {
                for j in 0..5 {
                    if !silhouette && rng.f() < 0.42 {
                        continue;
                    }
                    let begin = a[j];
                    let end = a[j + 1];
                    let mut from = begin;
                    let reps = ((end.z - begin.z).abs() / 4.).ceil().clamp(1., 12.) as usize;
                    for l in 1..=reps {
                        let t = l as f32 / reps as f32;
                        let offset = if l == reps {
                            O
                        } else {
                            smooth.perp() * rng.range(-0.64, 0.64)
                        };
                        let nx = begin.to(end, t).shift(offset, 0.);
                        if silhouette || rng.f() > 0.12 {
                            self.pen(
                                from,
                                nx,
                                quality * rng.range(0.37, if silhouette { 1.13 } else { 0.83 }),
                                edge,
                                if silhouette { 0.95 } else { 0.71 },
                            );
                        }
                        from = nx;
                    }
                }
            }
            if !self.inside(a[0].p, 60.) || near < 1. || d > 397. {
                continue;
            }
            let sample = |s: f32, t: f32| {
                let j = (t * 5.).min(4.) as usize;
                a[j].to(b[j], s)
                    .to(a[j + 1].to(b[j + 1], s), t * 5. - j as f32)
            };
            for _ in 0..(1. + rng.f() * 6.) as usize {
                let u = rng.f();
                let t = rng.f() * 0.81;
                let at = sample(u, t);
                let end = at.shift(
                    smooth.perp() * rng.range(-0.65, 0.65),
                    rng.range(0.14, 0.86),
                );
                self.pen(at, end, rng.range(0.3, 0.83), edge, 0.68);
            }
            if rng.f() < 0.56 {
                let t = rng.range(0.04, 0.68);
                let u = rng.range(0.06, 0.55);
                let count = (rng.f() * 6.) as usize + 3;
                for k in 0..count {
                    let t = t + k as f32 * 0.013;
                    let p = sample(u + rng.range(-0.08, 0.06), t);
                    let q = sample(u + rng.range(0.17, 0.58), t + rng.range(0.014, 0.052));
                    self.pen(p, q, rng.range(0.24, 0.44), edge, rng.range(0.4, 0.95));
                }
            }
            if rng.f() < 0.31 {
                let mut p = sample(0.26, 0.28);
                for k in 0..6 {
                    let q = sample(0.3 + rng.range(-0.1, 0.17), 0.32 + k as f32 * 0.048);
                    self.pen(p, q, 0.49, edge, 0.74);
                    p = q;
                }
            }
        }
    }
}

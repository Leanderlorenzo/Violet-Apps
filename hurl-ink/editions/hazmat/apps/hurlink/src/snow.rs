use super::*;
pub(super) fn gray(v: u32) -> u32 {
    0xff000000 | v * 0x10101
}
#[derive(Default)]
pub(super) struct Snow {
    last: V,
    last_t: f32,
    stage: u8,
    stride: f32,
    tracks: Vec<Track>,
}
struct Track {
    p: V,
    angle: V,
    time: f32,
    side: f32,
    beast: bool,
    seed: u32,
}
impl View {
    // Footfalls are visual history only. They never feed the path finder,
    // contact solver, animation clock or the game's random stream.
    pub(super) fn stamps(&mut self, g: &Game) {
        let s = &mut self.winter;
        let p = &g.player;
        let hop = p.beast && p.leap.lift > 0.08;
        let distance = (p.p - s.last).len();
        if g.time == 0. || g.stage != s.stage || s.last_t > g.time || distance > 80. {
            s.tracks.clear();
            s.stage = g.stage;
            s.stride = p.stride;
            s.last = p.p;
        }
        s.last_t = g.time;
        // Use the identical phase crossings as the footstep and bound cues.
        let turn = std::f32::consts::TAU;
        let steps = if p.beast {
            [(0., -1.), (0.31, 1.)]
        } else {
            [(0.25, 1.), (0.75, -1.)]
        };
        if !hop && p.stride > s.stride && distance > 0.05 && g.death == 0. {
            for (phase, side) in steps {
                let cycle = (p.stride / turn - phase).floor();
                if cycle == (s.stride / turn - phase).floor() {
                    continue;
                }
                let f = (p.p - s.last).unit();
                let step = s.last.to(
                    p.p,
                    ((cycle + phase) * turn - s.stride) / (p.stride - s.stride),
                );
                let seed = (step.x.to_bits() ^ step.y.to_bits()) | 1;
                let mut rng = Rng(seed);
                let angle = f.rot(V::dir(side * rng.range(0.02, 0.24)));
                let mark = step + f * 4. + f.perp() * (side * if p.beast { 10. } else { 5.1 });
                s.tracks.push(Track {
                    p: mark,
                    angle,
                    time: g.time,
                    side,
                    beast: p.beast,
                    seed,
                });
            }
        }
        s.last = p.p;
        s.stride = p.stride;
        s.tracks.retain(|z| g.time - z.time < 7.2);
        let marks = std::mem::take(&mut s.tracks);
        for step in &marks {
            let ground = self.pos(step.p);
            if !self.on(ground, 15.) {
                continue;
            }
            let a = step.angle.rot(self.axis) * self.scale;
            let b = a.perp() * step.side;
            let life = ease((step.time + 7.2 - g.time) * 0.38);
            let col = gray((207. - life * 159.) as u32);
            if step.beast {
                for i in 0..4 {
                    let j = i as f32 - 1.5;
                    let center = ground + b * j * 1.87 + a * (1.5 - 0.37 * j * j);
                    self.volume(center, center + a * 3.8, 1.16, 0.12, col, 0.47);
                }
                self.volume(
                    ground - b * 1.34 - a * 1.71,
                    ground + b * 1.82 - a * 0.91,
                    2.23,
                    2.6,
                    col,
                    0.67,
                );
            } else {
                self.volume(
                    ground - a * 3.4,
                    ground + a * 3.2,
                    2.85,
                    3.07,
                    gray(183),
                    0.93,
                );
                self.volume(ground - a * 1.2, ground + a * 3.6, 1.87, 2.26, col, 0.61);
                self.volume(ground - a * 4., ground - a * 3.1, 1.79, 1.96, col, 0.66);
                for j in [0., 1.68, 3.36] {
                    let at = ground + a * j;
                    self.volume(at - b * 2., at + b * 1.4 + a, 0.41, 0.19, gray(184), 0.24);
                }
            }
            let mut rng = Rng(step.seed);
            for j in 0..9 {
                let q = ground + b * rng.range(-4., 4.) - a * rng.range(0., 9.);
                self.volume(
                    q,
                    q + a * rng.range(0.23, 2.6),
                    rng.range(0.31, 0.91),
                    0.22,
                    if j % 3 == 0 { gray(248) } else { col },
                    0.39,
                );
            }
        }
        self.winter.tracks = marks;
    }
    // Trace only the visible lips of the original wall polygons. Light is
    // sampled on the open side of each edge, never through the solid.
    pub(super) fn crags(&mut self, g: &Game) {
        let rate = self.detail as f32;
        let w = self.width * self.detail;
        let h = self.height * self.detail;
        let inv = v(self.axis.x, -self.axis.y) * (1. / self.scale);
        for wall in &g.world.walls {
            for (j, &point) in wall.points.iter().enumerate() {
                let normal = wall.normals[j].rot(self.axis);
                let origin = self.pos(point);
                if (self.eye - origin).dot(normal) <= 0. {
                    continue;
                }
                let end = self.pos(wall.points[(j + 1) % wall.points.len()]);
                let delta = end - origin;
                let tangent = delta.unit();
                let len = delta.len();
                let shadow = normal.dot(v(-12., 4.)).max(0.);
                let y0 = ((origin.y.min(end.y) - 14.) * rate).max(0.) as usize;
                let y1 = (((origin.y.max(end.y) + 14.) * rate) as usize).min(h);
                let x0 = ((origin.x.min(end.x) - 14.) * rate).max(0.) as usize;
                let x1 = (((origin.x.max(end.x) + 14.) * rate) as usize).min(w);
                if x1 <= x0 || y1 <= y0 {
                    continue;
                }
                // Restrict the scan to a narrow strip, even on long diagonals.
                let vertical = tangent.y.abs() > 0.08;
                let slope = if vertical { tangent.x / tangent.y } else { 0. };
                let half = 14. / tangent.y.abs().max(0.08);
                for y in y0..y1 {
                    let sy = (y as f32 + 0.5) / rate;
                    let cx = origin.x + slope * (sy - origin.y);
                    let (left, right) = if vertical {
                        (
                            x0.max(((cx - half) * rate) as usize),
                            x1.min(((cx + half) * rate) as usize),
                        )
                    } else {
                        (x0, x1)
                    };
                    for x in left..right {
                        let pos = v((x as f32 + 0.5) / rate, sy);
                        let along = (pos - origin).dot(tangent);
                        if along < 0. || along > len {
                            continue;
                        }
                        let d = (origin - pos).dot(normal);
                        let index = y * w + x;
                        if d <= 0. {
                            let c = self.pixels[index];
                            if -d < shadow + 2. && c > gray(0) && !wet(c) {
                                // Pressure varies along a cut, with a broken
                                // second line where ice lifts off the stone.
                                let q = point + (pos - origin).rot(inv);
                                let rough = self.stock.tooth(q.x * 0.49, q.y * 0.49);
                                let chip = self.stock.tooth(q.x * 0.16, q.y * 0.16);
                                let seam = -d - 0.54 * rough - 0.66 * chip;
                                let rim = (0.57 + (0.59 - seam) * rate).clamp(0., 1.);
                                let lip = (0.5 + (0.19 - (seam - 1.94).abs()) * rate).clamp(0., 1.);
                                let line =
                                    (q.x * 0.198 - q.y * 0.315 + 0.117 * rough).rem_euclid(1.);
                                let hatch = ease((0.21 - (line - 0.5).abs()) * 6.);
                                let penumbra = ease((shadow + seam.min(0.) + d + chip * 2.5) / 4.);
                                let pressure = (rim * 231.)
                                    .max(lip * ease(chip * 4.) * 179.)
                                    .max((42. + 116. * hatch) * penumbra);
                                self.pixels[index] = mix(c, gray(0), pressure as u32);
                            }
                            continue;
                        }
                        if d >= 8. || self.pixels[index] != BLACK {
                            continue;
                        }
                        let lit = pos + normal * (d + 2.);
                        if !self.on(lit, 0.)
                            || self.pixels[(lit.y * rate) as usize * w + (lit.x * rate) as usize]
                                == BLACK
                        {
                            continue;
                        }
                        let sx = lit.x as usize;
                        let sy = lit.y as usize;
                        let at = |x: usize, y: usize| self.visibility[y * self.width + x] as f32;
                        let next_x = (sx + 1).min(self.width - 1);
                        let next_y = (sy + 1).min(self.height - 1);
                        let value = |y| at(sx, y) + (at(next_x, y) - at(sx, y)) * lit.x.fract();
                        let incident = value(sy) + (value(next_y) - value(sy)) * lit.y.fract();
                        if incident < 1. {
                            continue;
                        }
                        let gain = incident * ease(1. - d / 9.) / 229.;
                        let q = point + (pos - origin).rot(inv);
                        let u = (q.x * 4096.) as i32;
                        let v = (q.y * 4096.) as i32;
                        let a = (u >> 12) as usize & (STRIDE - 1);
                        let b = (v >> 12) as usize & (ROWS - 1);
                        // Subpixel sampling keeps fractures still as the wall crosses a pixel.
                        let sample = |a: usize, b: usize| {
                            self.stock.pixels[AREA + (b & (ROWS - 1)) * STRIDE + (a & (STRIDE - 1))]
                                & 255
                        };
                        let fx = (u as u32 >> 4) & 255;
                        let fy = (v as u32 >> 4) & 255;
                        let ink = ((sample(a, b) * (256 - fx) + sample(a + 1, b) * fx)
                            * (256 - fy)
                            + (sample(a, b + 1) * (256 - fx) + sample(a + 1, b + 1) * fx) * fy)
                            >> 16;
                        let frost = |x: usize, y: usize| {
                            self.stock.frost[(x & (STRIDE - 1)) + (y & (ROWS - 1)) * STRIDE] as i32
                        };
                        let lerp = |i: i32, j: i32, t: u32| i * 256 + (j - i) * t as i32;
                        let drift = lerp(
                            lerp(frost(a, b), frost(a + 1, b), fx),
                            lerp(frost(a, b + 1), frost(a + 1, b + 1), fx),
                            fy,
                        ) as f32
                            / 65536.;
                        let d = d + 0.84 * self.stock.tooth(q.x * 0.54, q.y * 0.54);
                        let cap = d + 0.14 * drift;
                        let hatch = ((u * 2 - v * 3) >> 11) & 31;
                        let rock = ink as f32;
                        let grit = self.stock.rough[(a & 127) + (b & 127) * 128];
                        let tick = ((u * 9 + v * 4) >> 11) & 63;
                        let stone = if d <= 1.06 {
                            12.
                        } else if d < 1.72 {
                            66.
                        } else if cap < 3.8 {
                            114. + rock * 0.43
                        } else if rock > 202. {
                            209. + drift * 0.11
                        } else if tick < 8 && grit > 0.12 {
                            47.
                        } else {
                            (rock * 0.79 + 6. + drift * 0.23) * if hatch < 5 { 0.77 } else { 1. }
                        };
                        let level = (stone * gain).clamp(0., 255.) as usize;
                        self.pixels[index] = self.stock.wash.reflection(
                            self.stock.wash.slate[level],
                            level,
                            self.lux[sy * self.width + sx].alarm,
                        );
                    }
                }
            }
        }
        // All remaining zero-alpha samples are solid black.
        for c in &mut self.pixels {
            *c |= 0xff000000;
        }
    }
    // Each exposed patch of ground has its own low relief. Scatter small
    // fractures in families along a bed. As the camera turns the ridges,
    // their grazing shadows and the creases all move as one surface.
    pub(super) fn etch_floor(&mut self) {
        let step = 39.;
        let rx = ((self.height as f32 * 0.59 + 110.) / step).ceil() as i32;
        let ry = ((self.width as f32 * 0.53 + 120.) / step).ceil() as i32;
        let cx = (self.pivot.x / step).floor() as i32;
        let cy = (self.pivot.y / step).floor() as i32;
        for i in cx - rx..=cx + rx {
            for j in cy - ry..=cy + ry {
                let mut rng = Rng((i as u32).wrapping_mul(0x3bd43a39)
                    ^ (j as u32).wrapping_mul(0x8af39d71)
                    ^ 0x17c7f139);
                let center = self.pos(v((i as f32 + rng.f()) * step, (j as f32 + rng.f()) * step));
                if !self.on(center, 52.) {
                    continue;
                }
                let phi = rng.range(-0.38, 0.41);
                let along = V::dir(phi).perp().rot(self.axis);
                let across = along.perp();
                let size = rng.f();
                if size > 0.8 {
                    let length = rng.range(3.8, 17.5);
                    self.fault(center, along, length, rng.range(0.76, 2.65), rng.f() * 171.);
                }
                let count = if size < 0.17 {
                    2
                } else if size > 0.83 {
                    13
                } else {
                    7
                };
                for k in 0..count {
                    let center =
                        center + along * rng.range(-17., 17.) + across * rng.range(-12., 12.);
                    let spread = rng.f();
                    let tilt = along.rot(V::dir(rng.range(-0.78, 0.78)));
                    let r = if k == 0 && size > 0.53 {
                        rng.range(1.0, 2.8)
                    } else {
                        0.30 + spread.powi(3) * 0.94
                    };
                    let depth = rng.range(0.38, 0.9) * r;
                    self.shard(center, tilt, r, depth, rng.f());
                }
            }
        }
    }
    fn shard(&mut self, c: V, axis: V, length: f32, height: f32, seed: f32) {
        let k = self.detail as f32;
        let stride = self.width * self.detail;
        let side = axis.perp();
        let pad = length * 2.7 + 1.;
        if !self.on(c, pad) {
            return;
        }
        let r = length * self.scale;
        let h = height * self.scale;
        let aa = 0.83 / k;
        let mut edge = (0.42 + 0.25 * seed).min(h);
        if r < 0.72 {
            edge = h;
        }
        let skew = seed - 0.5;
        for y in ((c.y - pad) * k).max(0.) as usize
            ..(((c.y + pad) * k) as usize).min(self.height * self.detail)
        {
            let (left, right) = self.spans[y / self.detail];
            let lo = (((c.x - pad) * k) as usize).max(left * self.detail);
            let hi = (((c.x + pad) * k) as usize).min(right * self.detail);
            for x in lo..hi {
                let px = &mut self.pixels[y * stride + x];
                let old = luma(*px);
                if old < 9 || wet(*px) {
                    continue;
                }
                let q = v((x as f32 + 0.5) / k, (y as f32 + 0.5) / k) - c;
                let u = q.dot(axis) / r;
                let t = q.dot(side) / h + u * skew * 0.49;
                // A bevelled shard with an uneven ridge, a short dark face
                // and a shadow foot on its lee side.
                let dist = u.abs().max(t.abs()).max(u.abs() * 0.67 + t.abs() * 0.77);
                let rough = self.stock.tooth(u * 1.82 + seed * 87., t * 1.73 + 7.) * 0.19;
                let d = (dist - 0.96 + rough) * h;
                let coverage = (0.52 - d / aa).clamp(0., 1.);
                let shade =
                    ((1. - (u + 0.76).abs() * 0.61 - (t - 0.41).abs() * 1.26) * 3.).clamp(0., 1.);
                if coverage + shade == 0. {
                    continue;
                }
                let gain = self.visibility[(y / self.detail) * self.width + x / self.detail] as f32
                    * (1. / 256.);
                let crown = (0.5 - (d + edge) / aa).clamp(0., 1.);
                let cut = if t + skew * u > 0.19 {
                    90.
                } else if u < -0.32 + rough {
                    163.
                } else {
                    251.
                };
                let pigment = (14. + (cut - 14.) * crown) * gain;
                let ground = mix(*px, gray(0), (shade * (0.54 + 0.21 * seed) * 256.) as u32);
                let strength = coverage * (0.73 + 0.26 * seed);
                *px = mix(
                    ground,
                    self.stock.wash.slate[pigment as usize],
                    (strength * 256.) as u32,
                );
            }
        }
    }

    // A short wind-cut lip. Its normal selects a pale upper face, broken
    // ink at the fold, and the direction of the penumbra below it.
    fn fault(&mut self, c: V, axis: V, length: f32, height: f32, seed: f32) {
        if !self.on(c, length + 10.) {
            return;
        }
        let k = self.detail as f32;
        let stride = self.width * self.detail;
        let normal = axis.perp();
        let length = length * self.scale;
        let depth = height * self.scale;
        let pad = v(normal.x.abs(), normal.y.abs()) * (2.5 * depth + 3.)
            + v(axis.x.abs(), axis.y.abs()) * length;
        let aa = 0.65 / k + 0.12;
        for y in ((c.y - pad.y) * k).max(0.) as usize
            ..(((c.y + pad.y) * k) as usize).min(self.height * self.detail)
        {
            let (left, right) = self.spans[y / self.detail];
            let lo = (((c.x - pad.x) * k) as usize).max(left * self.detail);
            let hi = (((c.x + pad.x) * k) as usize).min(right * self.detail);
            for x in lo..hi {
                let px = &mut self.pixels[y * stride + x];
                let old = luma(*px);
                if old < 10 || wet(*px) {
                    continue;
                }
                let q = v((x as f32 + 0.5) / k, (y as f32 + 0.5) / k) - c;
                let u = q.dot(axis);
                let taper = 1. - (u / length).powi(2);
                if taper <= 0. {
                    continue;
                }
                let swell = self.stock.tooth(seed + u * 0.38, seed + 4.);
                let nib = self.stock.tooth(seed + u * 1.39, seed + 1.2);
                let z = q.dot(normal)
                    + (swell * 0.84 + nib * 0.23) * taper
                    + (seed.fract() - 0.4) * depth * 1.5 * taper;
                let h = depth * taper * (1. + 0.57 * swell);
                let seam = (0.5 + (0.34 + 0.19 * nib - z.abs()) / aa).clamp(0., 1.);
                let scratch = (0.53 + (0.16 - (z - h).abs()) / aa).clamp(0., 1.);
                let hatch = (u * 0.48 - z * 0.35 + nib * 0.06).rem_euclid(1.);
                let occlusion = if z > 0. && z < h {
                    if hatch < 0.19 {
                        0.78
                    } else {
                        0.32
                    }
                } else {
                    0.
                };
                let broken = ease((swell + nib * 0.67 + 0.36) * 2.6);
                let ink = (seam * 0.94 * broken)
                    .max(occlusion)
                    .max(scratch * 0.62 * (1. - broken));
                let top = ease(1. - (z + 0.89).abs()) * 0.34;
                let dark = mix(*px, gray(0), (ink * 256.) as u32);
                let lit = self.visibility[(y / self.detail) * self.width + x / self.detail] as u32;
                let face = mix(dark, mix(gray(0), 0xfff3efff, lit), (top * 256.) as u32);
                *px = mix(*px, face, (ease(2.1 * taper) * 256.) as u32);
            }
        }
    }
    // Small pieces fractured off the foot of a wall. Position and size are
    // a function of the rock itself, so the marks persist through recoil.
    pub(super) fn chips_of_ice(&mut self, g: &Game) {
        for (i, w) in g.world.walls.iter().enumerate() {
            if w.hi.x < self.pivot.x - 610.
                || w.lo.x > self.pivot.x + 610.
                || w.hi.y < self.pivot.y - 300.
                || w.lo.y > self.pivot.y + 300.
            {
                continue;
            }
            for j in 0..w.points.len() {
                let a = w.points[j];
                let b = w.points[(j + 1) % w.points.len()];
                let n = w.normals[j];
                let edge = (b - a).unit();
                let mut r = Rng(77813 + (i * 7919 + j * 1982) as u32);
                for _ in 0..((b - a).len() / 44.).ceil() as usize {
                    let q = a.to(b, r.f()) + n * r.range(2., 10.);
                    if !self.on(self.pos(q), 36.) {
                        continue;
                    }
                    let mut dust = Rng((q.x.to_bits().wrapping_mul(55511) ^ q.y.to_bits()) | 1);
                    let count = (dust.f() * 5.) as usize + 1;
                    for l in 0..count {
                        let p = q + edge * dust.range(-8., 8.) + n * dust.range(-2., 10.);
                        let size = if l == 0 {
                            dust.range(1.02, 3.16)
                        } else {
                            dust.range(0.36, 1.26)
                        };
                        let c = self.pos(p);
                        let d = dust.dir() * size;
                        let t = d.perp();
                        self.volume(
                            c,
                            c + v(-1.83, 0.8) * size,
                            size * 0.69,
                            0.27,
                            gray(152),
                            0.56,
                        );
                        self.volume(
                            c - d * 0.63,
                            c + d * 0.68,
                            size * 0.73,
                            size * 0.47,
                            gray(33),
                            0.62,
                        );
                        if size > 1.45 {
                            self.volume(
                                c - d * 0.52 + t * 0.15,
                                c + d * 0.46 + t * 0.17,
                                size * 0.46,
                                size * 0.22,
                                gray(190),
                                0.22,
                            );
                            self.volume(
                                c - d * 0.44,
                                c - d * 0.44 + t * 0.36,
                                size * 0.23,
                                size * 0.11,
                                gray(248),
                                0.16,
                            );
                        }
                    }
                }
            }
        }
    }
    pub(super) fn flurries(&mut self, g: &Game) {
        // Stagger heights and wind velocities. Far snow travels with the level,
        // closer crystals cross its outline slightly faster during a turn.
        let mut rng = Rng(166933);
        let t = g.clock;
        for i in 0..268 {
            let z = rng.f();
            let speed = 6. + z * z * 31.;
            let p = v(
                rng.range(0., 424.) - self.pivot.y * (1. + 0.17 * z) - t * speed * 0.62
                    + 4.1 * (t * 0.74 + i as f32).sin(),
                rng.range(0., 980.) + self.pivot.x * (1. + 0.17 * z) + t * speed,
            );
            let p = v(p.x.rem_euclid(424.) - 32., p.y.rem_euclid(980.) - 12.);
            if !self.on(p, 5.) {
                continue;
            }
            let r = 0.39 + z * z * 1.03;
            let end = p + v(-0.53, 0.83) * (r * 0.92);
            if i % 9 == 0 && z > 0.63 {
                self.volume(p, end, r * 1.4, r, gray(48), 0.49);
                self.volume(p - v(0.12, 0.37), end, r * 1.14, r * 0.68, gray(255), 0.36);
            } else {
                self.volume(p, end, r * 0.78, r * 0.54, gray(255), 0.65);
            }
        }
    }
}

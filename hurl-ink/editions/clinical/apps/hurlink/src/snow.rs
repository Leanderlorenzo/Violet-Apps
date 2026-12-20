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
            let col = gray((231. - life * 69.) as u32);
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
    pub(super) fn panels(&mut self, g: &Game) {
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
                let y0 = ((origin.y.min(end.y) - 22.) * rate).max(0.) as usize;
                let y1 = (((origin.y.max(end.y) + 22.) * rate) as usize).min(h);
                let x0 = ((origin.x.min(end.x) - 22.) * rate).max(0.) as usize;
                let x1 = (((origin.x.max(end.x) + 22.) * rate) as usize).min(w);
                if x1 <= x0 || y1 <= y0 {
                    continue;
                }
                // Restrict the scan to a narrow strip, even on long diagonals.
                let vertical = tangent.y.abs() > 0.08;
                let slope = if vertical { tangent.x / tangent.y } else { 0. };
                let half = 22. / tangent.y.abs().max(0.08);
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
                                // second line along the lip of the sill.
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
                        if d >= if g.stage < 3 { 11. } else { 21. } || self.pixels[index] != BLACK {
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
                        // Rolled steel sill, rubber gasket, hand-seamed panels,
                        // slotted air returns and a second rail high on the wall.
                        let q = point + (pos - origin).rot(inv);
                        let grit = self.stock.tooth(q.x * 1.4, q.y * 1.4);
                        let depth = d + grit * 0.41;
                        let u = along / self.scale;
                        let seam = (u + grit * 0.53).rem_euclid(52.);
                        let louvre = (u + grit * 0.24).rem_euclid(3.3);
                        let bank = (u + 0.8).rem_euclid(208.);
                        let vent = bank > 10. && bank < 44. && depth > 5. && depth < 14.;
                        let hatch = (u * 0.48 + depth * 0.36 + grit * 0.19).rem_euclid(1.);
                        let pin = (seam - 4.).powi(2) + (depth - 6.).powi(2);
                        let stone = if depth < 0.9 || seam < 0.74 {
                            14.
                        } else if depth < 2. || depth > 15. && depth < 15.72 {
                            231.
                        } else if depth < 3.8 || depth > 14. && depth < 15. {
                            48.
                        } else if vent {
                            if louvre < 1.8 {
                                26.
                            } else {
                                160.
                            }
                        } else if pin < 2.7 {
                            if pin < 0.53 {
                                252.
                            } else {
                                34.
                            }
                        } else if depth > 17. {
                            if bank > 95. && bank < 108. {
                                94.
                            } else {
                                32.
                            }
                        } else if hatch < 0.19 && (depth > 11. || seam < 3.) {
                            73.
                        } else {
                            199. + grit * 16. - depth * 2.3
                        };
                        let gain = (incident / 205.).min(1.) * ease((21. - d) / 7.);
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
}

// Light is collected in world space before the camera samples the lit floor.
// Keep reflected light separate from the white center of the moving beam.
use crate::{game::*, math::*, render::*, world::World};
#[derive(Clone, Copy, Default)]
pub struct Lux {
    pub direct: f32,
    pub spill: f32,
    pub heat: f32,
}
impl Lux {
    #[inline]
    pub fn filtered(field: &[Self], i: usize, width: usize) -> Self {
        let mut l = field[i];
        if i >= width && i < field.len() - width && i % width != 0 && i % width != width - 1 {
            let a = field[i - 1];
            let b = field[i + 1];
            let u = field[i - width];
            let d = field[i + width];
            l.direct = l.direct * 0.36 + (a.direct + b.direct + u.direct + d.direct) * 0.16;
            l.spill = l.spill * 0.36 + (a.spill + b.spill + u.spill + d.spill) * 0.16;
        }
        l
    }
}
#[derive(Clone, Copy)]
pub(crate) enum Emitter {
    Runner,
    Guard,
}
impl View {
    fn pool(&mut self, p: V, diameter: f32, power: f32) {
        self.radiate(p, diameter, power, false)
    }
    fn radiate(&mut self, p: V, diameter: f32, power: f32, warm: bool) {
        let r = diameter * self.scale;
        if !self.on(p, r) || power < 0.01 {
            return;
        }
        let inv = 1. / (r * r);
        let left = (p.x - r).max(0.) as usize;
        let right = ((p.x + r + 1.) as usize).min(self.width);
        for y in (p.y - r).max(0.) as usize..((p.y + r + 1.) as usize).min(self.height) {
            let dy = (y as f32 - p.y).powi(2);
            for x in left..right {
                let a = (1. - (dy + (x as f32 - p.x).powi(2)) * inv).max(0.);
                let l = &mut self.lux[y * self.width + x];
                if warm {
                    l.heat += power * a * a * a;
                } else {
                    l.spill += power * a * a * a;
                }
            }
        }
    }
    pub(crate) fn lamp(&mut self, world: &World, beam: Beam, kind: Emitter, power: f32) {
        let p = self.pos(beam.apex());
        let range = (beam.range + 8.) * self.scale;
        if !self.on(p, range) {
            return;
        }
        let dir = beam.face.rot(self.axis);
        // Keep the soft edge aligned with the gameplay cone.
        let slope = beam.slope * 0.98;
        let side = dir.perp() * slope;
        let a = p + (dir - side) * range;
        let b = p + (dir + side) * range;
        let x0 = p.x.min(a.x).min(b.x).max(0.) as usize;
        let y0 = p.y.min(a.y).min(b.y).max(0.) as usize;
        let x1 = ((p.x.max(a.x).max(b.x) + 1.) as usize).min(self.width);
        let y1 = ((p.y.max(a.y).max(b.y) + 1.) as usize).min(self.height);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        // Sample the instantaneous shadow boundary, including hinged doors.
        const N: usize = 256;
        let mut depths = [0.; N + 1];
        // Clip the beam frustum against the level once, then reuse only
        // local geometry for every ray in the penumbra.
        let source = beam.apex();
        let far = beam.range + 8.;
        let edge = beam.face.perp() * slope;
        let a = source + (beam.face - edge) * far;
        let b = source + (beam.face + edge) * far;
        let lo = v(source.x.min(a.x).min(b.x), source.y.min(a.y).min(b.y));
        let hi = v(source.x.max(a.x).max(b.x), source.y.max(a.y).max(b.y));
        let walls: Vec<_> = world
            .walls
            .iter()
            .filter(|w| w.hi.x >= lo.x && w.hi.y >= lo.y && w.lo.x <= hi.x && w.lo.y <= hi.y)
            .collect();
        let drums: Vec<_> = world
            .rocks
            .iter()
            .filter(|r| {
                r.live
                    && r.p.x + r.radius >= lo.x
                    && r.p.y + r.radius >= lo.y
                    && r.p.x - r.radius <= hi.x
                    && r.p.y - r.radius <= hi.y
            })
            .collect();
        let doors: Vec<_> = world
            .doors
            .iter()
            .filter(|d| (source - d.pivot).len2() < (far + d.len).powi(2))
            .map(|d| (d.pivot, d.end() - d.pivot))
            .collect();
        for (j, dist) in depths.iter_mut().enumerate() {
            let ray = (beam.face + edge * (2. * j as f32 / N as f32 - 1.)).unit();
            let mut length = far;
            for w in &walls {
                length = w.ray(source, ray, length);
            }
            for r in &drums {
                length = length.min(ray_circle(source, ray, r.p, r.radius));
            }
            for &(p, arm) in &doors {
                length = crate::world::door_ray(source, ray, length, p, arm);
            }
            *dist = length * self.scale;
        }
        for y in y0..y1 {
            let offset = y * self.width;
            let v0 = v(x0 as f32, y as f32) - p;
            let mut along = v0.dot(dir);
            let mut side = v0.dot(dir.perp());
            for x in x0..x1 {
                let t = along;
                // The hand lamp sits to the right of the crossed sleeves.
                // Merge the near field into the simulated cone by 48 units.
                let q = if matches!(kind, Emitter::Runner) && t < 48. {
                    side - 4.8 * self.scale * ease((48. - t) / 36.)
                } else {
                    side
                };
                along += dir.x;
                side -= dir.y;
                if t < 6. || t > range || q.abs() > t * slope {
                    continue;
                }
                let u = q / (t * slope);
                let sample = (0.5 + u * 0.5) * N as f32;
                let j = (sample as usize).min(N - 1);
                let radius = (t * t + q * q).sqrt();
                let delta = depths[j + 1] - depths[j];
                let reach = if delta.abs() > 8. + 0.17 * depths[j] {
                    depths[j + usize::from(sample - j as f32 >= 0.5)]
                } else {
                    depths[j] + delta * (sample - j as f32)
                };
                if radius > reach + 1.5 {
                    continue;
                }
                let penumbra = ease((1. - u.abs()) * (t * slope * 0.35).min(8.5));
                let edge = ease((reach - radius + 1.5) * 0.33);
                let taper = 1. - ease((radius / range - 0.595) * 2.68);
                let core = 1. - 0.81 * u * u;
                let glow = (0.40 + 0.60 * core * core + 0.6 * (1. - ease(radius / 75.)))
                    * penumbra
                    * edge
                    * taper
                    * (1. - 0.30 * radius / range);
                let lux = &mut self.lux[offset + x];
                match kind {
                    Emitter::Runner => lux.direct += glow * power,
                    Emitter::Guard => lux.spill += glow * power,
                }
            }
        }
    }
    // Project the short-lived amber bounce into the same light field as the
    // lamps. Trace a diamond around the source so rays stay equally spaced
    // in each quadrant without needing an angle lookup for every pixel.
    fn flash_light(&mut self, world: &World, t: &Trace) {
        let gain = t.incandescence();
        if gain < 0.001 {
            return;
        }
        let source = self.pos(t.start);
        let radius = 144. * self.scale;
        if !self.on(source, radius) {
            return;
        }
        let forward = (t.end - t.start).unit().rot(self.axis);
        let inv = v(self.axis.x, -self.axis.y);
        const N: usize = 48;
        let mut depth = [0.; 4 * N + 1];
        for (j, d) in depth[..4 * N].iter_mut().enumerate() {
            let u = (j % N) as f32 / N as f32;
            let dir = match j / N {
                0 => v(1. - u, u),
                1 => v(-u, 1. - u),
                2 => v(u - 1., -u),
                _ => v(u, u - 1.),
            };
            *d = world.ray(t.start, dir.unit().rot(inv), 144.).0 * self.scale;
        }
        depth[4 * N] = depth[0];
        for y in (source.y - radius) as usize..((source.y + radius) as usize).min(self.height) {
            for x in (source.x - radius) as usize..((source.x + radius) as usize).min(self.width) {
                let q = v(x as f32 + 0.5, y as f32 + 0.5) - source;
                let radial = 1. - q.len2() / (radius * radius);
                if radial <= 0. {
                    continue;
                }
                let f = q.y.abs() / (q.x.abs() + q.y.abs()).max(0.0001);
                let sector = match (q.x >= 0., q.y >= 0.) {
                    (true, true) => f,
                    (false, true) => 2. - f,
                    (false, false) => 2. + f,
                    _ => 4. - f,
                };
                let limit = depth[(sector * N as f32 + 0.5) as usize];
                let visibility = (limit - q.len() + 0.6).clamp(0., 1.);
                let lobe = 0.44 + 0.99 * ease(0.48 + q.dot(forward) / 80.);
                self.lux[y * self.width + x].heat += gain * lobe * visibility * radial.powi(3);
            }
        }
    }
    pub fn light_scene(&mut self, g: &Game) {
        self.lux.resize(self.pixels.len(), Lux::default());
        self.lux.fill(Lux::default());
        if g.death == 0. {
            if g.player.beast {
                self.pool(self.pos(g.player.p), 75., 0.036);
            } else {
                let lamp = g.player.lamp(&g.world);
                self.lamp(&g.world, lamp, Emitter::Runner, 0.70);
                self.pool(self.pos(g.player.p), 51., 0.034);
                self.pool(
                    self.pos(lamp.tip + lamp.face.perp() * 4.8 - lamp.face * 3.),
                    17.,
                    0.15,
                );
            }
        }
        for t in &g.traces {
            self.flash_light(&g.world, t);
        }
        for b in &g.guards {
            if b.state == State::Gone || !self.on(self.pos(b.p), 280.) {
                continue;
            }
            let lamp = b.lamp(&g.world);

            let focus = b.warning();
            let power = if g.player.beast {
                0.34 + focus * 0.70
            } else {
                0.31 + focus * 0.49
            };
            self.lamp(&g.world, lamp, Emitter::Guard, power);
            self.pool(self.pos(lamp.tip), 15. + focus * 11., 0.18 + focus * 0.63);
        }
        for shot in &g.incoming {
            self.radiate(
                self.pos(shot.p),
                if shot.fan { 14. } else { 20. },
                if shot.fan { 0.27 } else { 0.39 },
                true,
            );
        }
        for s in g.splashes.iter().chain(&g.player.blood) {
            if s.age < 0.20 {
                self.pool(self.pos(s.p), 58., 0.19 * ease(1. - s.age / 0.20));
            }
        }
        for f in &g.fires {
            self.radiate(self.pos(f.p), 188., 2.1 * ease(1. - f.age / 0.89), true);
        }
        // Integrate the small penumbra of each moving lamp before shading.
        // Occluding surfaces and figures remain sharp.
        let width = self.width;
        self.visibility.resize(self.lux.len(), 0);
        for (i, gain) in self.visibility.iter_mut().enumerate() {
            let l = self.lux[i];
            if l.direct + l.spill + l.heat == 0. {
                *gain = 0;
                continue;
            }
            let l = Lux::filtered(&self.lux, i, width);
            // No ambient pedestal. Keep the floor's own value range where
            // lights cross and leave room for a brief flash on impact.
            let light = l.direct * 1.10 + l.spill * 0.91;
            let key = (1.26 * light / (light + 0.48) + l.heat * 0.86).min(1.);
            *gain = (key * 256. + 0.5) as u16;
        }
        // A solid interrupts a ray at its foot. Carry incident light up
        // the visible face only, leaving the floor behind it in shadow.
        for r in g.world.rocks.iter().filter(|r| r.live) {
            let c = self.pos(r.p);
            let radius = r.radius * self.scale;
            if !self.on(c, radius + 22.) {
                continue;
            }
            let mut amount = 0.;
            let mut normal = O;
            for i in 0..32 {
                let n = V::dir(i as f32 * std::f32::consts::TAU / 32.);
                let light = self.exposure(c + n * (radius + 2.75));
                normal += n * light;
                amount = f32::max(amount, light);
            }
            if amount < 0.015 {
                continue;
            }
            let normal = normal.unit();
            let reach = radius + 0.5;
            let top = if r.fuel {
                (c - self.eye) * 0.026 + v(0., -8.7)
            } else {
                O
            };
            let pad = reach + top.len();
            let inv = 1. / top.len2().max(0.001);
            for y in (c.y - pad).max(0.) as usize..((c.y + pad + 1.) as usize).min(self.height) {
                for x in (c.x - pad).max(0.) as usize..((c.x + pad + 1.) as usize).min(width) {
                    let delta = v(x as f32, y as f32) - c;
                    let q = delta - top * (delta.dot(top) * inv).clamp(0., 1.);
                    if q.len2() > reach * reach {
                        continue;
                    }
                    let light = (0.5 + 0.43 * q.dot(normal) / reach) * amount;
                    let gain = &mut self.visibility[y * width + x];
                    *gain = (*gain).max((light * 256.) as u16);
                }
            }
        }
        // Skip the dark margins when shading and expanding the paper.
        // One sample of padding in each direction covers the linear filter.
        self.spans.clear();
        self.spans.resize(self.height, (width, 0));
        for (y, row) in self.visibility.chunks_exact(width).enumerate() {
            if let Some(first) = row.iter().position(|&g| g > 0) {
                let last = row.iter().rposition(|&g| g > 0).unwrap();
                for (lo, hi) in &mut self.spans[y.saturating_sub(1)..(y + 2).min(self.height)] {
                    *lo = (*lo).min(first.saturating_sub(1));
                    *hi = (*hi).max((last + 2).min(width));
                }
            }
        }
    }

    // Light the world before applying liquid. The original wet pigment
    // has its own light response and must not go through a second exposure.
    pub fn expose_paper(&mut self) {
        for (i, (px, &amount)) in self.pixels.iter_mut().zip(&self.visibility).enumerate() {
            let g = ((*px & 255) * amount as u32) >> 8;
            *px = if g == 0 {
                0xff000000
            } else {
                self.stock.wash.ceramic(g as usize, self.lux[i])
            };
        }
    }
    pub fn exposure(&self, p: V) -> f32 {
        if !self.on(p, 0.) {
            return 0.;
        }
        let l = self.lux[p.y as usize * self.width + p.x as usize];
        (l.direct * 1.5 + l.spill * 0.8 + l.heat * 0.96).min(1.)
    }
}

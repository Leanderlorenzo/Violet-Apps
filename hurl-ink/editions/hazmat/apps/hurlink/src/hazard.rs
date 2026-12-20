use super::*;
use crate::light::Emitter;

#[derive(Clone, Copy)]
pub(super) struct Station {
    mount: V,
    normal: V,
    phase: f32,
    vent: Option<V>,
}
impl Station {
    fn lens(self) -> V {
        self.mount + self.normal * 6.8
    }
    fn turn(self, t: f32) -> f32 {
        self.phase + t * 2.86
    }
    fn pulse(self, t: f32) -> f32 {
        0.16 + 0.84 * (self.turn(t).cos().powi(4))
    }
}
impl View {
    // Fixtures sit on actual exposed wall faces. Leave long sections of
    // each maze completely dark. A few of the stations also have a leak.
    pub(super) fn install_stations(&mut self, g: &Game) {
        if self.equipped == Some(g.stage) {
            return;
        }
        self.equipped = Some(g.stage);
        self.stations.clear();
        let mut install = |mount: V, normal: V, phase: f32, vent: Option<V>| {
            self.stations.push(Station {
                mount,
                normal,
                phase,
                vent,
            });
        };
        match g.stage {
            0 => {
                install(v(513., 164.), v(0., 1.), -0.23, Some(v(465., 257.)));
                install(v(827., 633.), v(0., -1.), 1.87, None);
                install(v(1340., 413.), v(0., -1.), 2.91, Some(v(1322., 369.)));
            }
            1 => {
                install(v(401., 97.), v(-1., 0.), 0.34, Some(v(333., 69.)));
                install(v(793., 244.), v(0., 1.), 1.4, None);
                install(v(865., 122.), v(-1., 0.), 3.51, Some(v(813., 140.)));
            }
            _ => {
                install(v(518., 275.), v(0., -1.), 0.3, Some(v(438., 127.)));
                install(v(975., 221.), v(0., -1.), 2.65, None);
            }
        }
        let start = [1750., 1060., 1100.][g.stage as usize];
        for w in &g.world.walls {
            for (i, &a) in w.points.iter().enumerate() {
                let b = w.points[(i + 1) % w.points.len()];
                if (b - a).len() < 100. {
                    continue;
                }
                let at = a.to(b, 0.42);
                if at.x < start
                    || self
                        .stations
                        .iter()
                        .any(|s| (s.mount - at).len2() < 534. * 534.)
                {
                    continue;
                }
                let n = w.normals[i];
                let source = at + n * 7.;
                if !g.world.clear(source, at + n * 89.)
                    || (g.world.resolve(source, 5.) - source).len2() > 0.2
                {
                    continue;
                }
                let k = self.stations.len();
                let vent = (k % 2 == 0).then_some(at + n * 36.);
                self.stations.push(Station {
                    mount: at,
                    normal: n,
                    phase: k as f32 * 2.36,
                    vent,
                });
            }
        }
    }

    pub(crate) fn alarm_lights(&mut self, g: &Game) {
        for i in 0..self.stations.len() {
            let st = self.stations[i];
            let source = st.lens();
            if !self.on(self.pos(source), 168.) {
                continue;
            }
            let phase = st.turn(g.clock);
            // A rotating reflector passes behind the housing. The glass
            // bleeds a small diffuse pool even between sweeps.
            let cast = |face: V, slope, range| Beam {
                tip: source + face * 8.,
                face,
                slope,
                range,
            };
            self.lamp(
                &g.world,
                cast(st.normal, 2.7, 41.),
                Emitter::Beacon,
                0.08 + st.pulse(g.clock) * 0.19,
            );
            let mut face = st.normal.rot(V::dir(phase));
            if face.dot(st.normal) < 0. {
                face = -face
            }
            let power = ease(face.dot(st.normal) * 1.7) * 0.44;
            if power > 0.005 {
                self.lamp(&g.world, cast(face, 0.59, 129.), Emitter::Beacon, power);
            }
        }
    }
    pub(super) fn beacons(&mut self, g: &Game) {
        for i in 0..self.stations.len() {
            let st = self.stations[i];
            let p = self.pos(st.lens());
            if !self.on(p, 32.) || self.hidden(&g.world, st.lens(), 10.) {
                continue;
            }
            let n = st.normal.rot(self.axis) * self.scale;
            let side = n.perp();
            let k = st.pulse(g.clock);
            let s = self.scale;
            let backing = p - n * 5.3;
            self.volume(
                backing - side * 7.5,
                backing + side * 7.5,
                3.5 * s,
                3.5 * s,
                0xff0a1018,
                0.44,
            );
            self.volume(
                backing - side * 6.9,
                backing + side * 6.9,
                2.7 * s,
                2.7 * s,
                0xff51505a,
                0.32,
            );
            for sign in [-1., 1.] {
                let bolt = backing + side * sign * 6.91;
                self.drop(bolt, 1.12 * s, 0xff17202a, 0.26);
                self.drop(bolt - side * 0.27, 0.47 * s, 0xffdfc8a3, 0.18);
            }
            // Depth shaded enamel base, ribbed Fresnel glass and the moving filament.
            self.drop(p, 6.35 * s, 0xff0c1018, 0.41);
            self.drop(p, 5.51 * s, 0xff91432d, 0.33);
            self.drop(p, 4.93 * s, 0xff361720, 0.26);
            self.drop(p, 4.31 * s, 0xffbf2119, 0.33);
            let h = p + side * (st.turn(g.clock).sin() * 2.);
            self.drop(
                h,
                2.81 * s,
                mix(0xfffa3d22, 0xffffc453, (k * 256.) as u32),
                0.37,
            );
            self.volume(
                h - n * 1.7,
                h + n * 1.36,
                0.94 * s,
                1.12 * s,
                0xffffecd2,
                0.22,
            );
            self.volume(
                p - side * 3.3 + n * 0.7,
                p - side * 2.9 - n * 1.6,
                0.45 * s,
                0.38 * s,
                0xffffd293,
                0.22,
            );
            for sign in [-1., 1.] {
                let rail = p + n * (sign * 2.6);
                self.volume(
                    rail - side * 4.8,
                    rail + side * 4.8,
                    0.43 * s,
                    0.45 * s,
                    0xff331b1c,
                    0.22,
                );
            }
            let d = self.density;
            let w = self.width * d;
            let range = (10. + k * 10.) * s;
            for y in ((p.y - range) * d as f32) as usize
                ..(((p.y + range) * d as f32) as usize).min(self.height * d)
            {
                for x in ((p.x - range) * d as f32) as usize
                    ..(((p.x + range) * d as f32) as usize).min(w)
                {
                    let q =
                        (v(x as f32 + 0.5, y as f32 + 0.5) * (1. / d as f32) - p) * (1. / range);
                    let a = (1. - q.len2()).max(0.).powi(3) * (0.21 + 0.6 * k);
                    let c = &mut self.pixels[y * w + x];
                    *c = rgb(
                        ((*c >> 16 & 255) + (a * 183.) as u32).min(255),
                        ((*c >> 8 & 255) + (a * 33.) as u32).min(255),
                        ((*c & 255) + (a * 9.) as u32).min(255),
                    );
                }
            }
        }
    }
    pub(super) fn vapour(&mut self, g: &Game) {
        for st in &self.stations {
            let Some(vent) = st.vent else { continue };
            let center = self.pos(vent);
            if !self.on(center, 145.) || self.hidden(&g.world, vent, 75.) {
                continue;
            }
            // Accumulate optical thickness through successive rising lobes.
            // Larger curls lag the small eddies at the vent.
            const R: usize = 88;
            const W: usize = R * 2;
            let pitch = self.width * self.density;
            self.cloud.resize(W * W, 0.);
            self.cloud.fill(0.);
            let flow = (st.normal + st.normal.perp() * 0.62).unit();
            let drift = if g.stage == 0 && vent.x < 600. {
                v(-0.64, -0.77)
            } else if g.stage == 2 && vent.x < 600. {
                v(0.57, 0.82)
            } else {
                flow
            };
            let t = g.clock;
            for j in 0..48 {
                let age = (j as f32 / 48. + t * 0.126 + st.phase).rem_euclid(1.);
                let seed = j as f32 * 2.399 + st.phase;
                let strand = (j % 3) as f32 - 1.;
                let curl = age * 14.8 - t * 0.94 + strand * 0.88;
                let sweep = (age * 8.6 - t * 0.67).sin();
                let side = drift.perp()
                    * ((strand * 9.4 + sweep * 10.5 + curl.cos() * 8.9) * age.sqrt()
                        + seed.sin() * 1.25);
                let lift = age * age * 7.;
                let at = drift * (age * 61. + curl.sin() * 6.7 * age.sqrt())
                    + side
                    + v(lift, 0.)
                    + v(R as f32, R as f32);
                let r = (3.2 + age * 12.7) * (0.9 + 0.32 * seed.cos());
                let a = ease(age * 12.) * ease((1. - age) * 3.1) * (0.54 + 0.23 * seed.sin());
                let inv = 1. / (r * r);
                for y in (at.y - r) as usize..((at.y + r + 1.) as usize).min(W) {
                    let dy = (y as f32 - at.y).powi(2);
                    for x in (at.x - r) as usize..((at.x + r + 1.) as usize).min(W) {
                        let field = (1. - (dy + (x as f32 - at.x).powi(2)) * inv).max(0.);
                        self.cloud[y * W + x] += a * field * field;
                    }
                }
            }
            let d = self.density;
            let inv = v(self.axis.x, -self.axis.y) * (1. / self.scale);
            let vortices = [
                (
                    drift * (22. + 4.2 * (t * 0.76).sin())
                        + drift.perp() * (6. + 6. * (t * 0.91).cos()),
                    1.77 + 0.67 * (t * 1.2).sin(),
                ),
                (
                    drift * (41. + 3. * (t * 0.84).cos())
                        - drift.perp() * (4.5 + 5.3 * (t * 0.62).sin()),
                    -2.05 + 0.47 * (t * 1.4).cos(),
                ),
            ];
            let pad = (R as f32 + 1.) * self.scale;
            for y in ((center.y - pad) * d as f32) as usize
                ..(((center.y + pad) * d as f32) as usize).min(self.height * d)
            {
                let (lo, hi) = self.spans[y / d];
                let left = (((center.x - pad) * d as f32) as usize).max(lo * d);
                let right = (((center.x + pad) * d as f32) as usize).min(hi * d);
                for x in left..right {
                    let i = (y / d) * self.width + x / d;
                    let gain = self.visibility[i] as f32 / 256.;
                    if gain < 0.036 {
                        continue;
                    }
                    let pt =
                        (v(x as f32 + 0.5, y as f32 + 0.5) * (1. / d as f32) - center).rot(inv);
                    // Curl the stream around two counter-rotating eddies.
                    // This deformation follows the gas in level coordinates.
                    let p = pt.dot(drift);
                    let h = pt.dot(drift.perp());
                    if !(-16.0..84.0).contains(&p) || h.abs() > 42. {
                        continue;
                    }
                    let mut uv = pt;
                    for &(axis, spin) in &vortices {
                        let delta = uv - axis;
                        let angle = spin * ease(1. - delta.len2() / 398.);
                        let half = angle * 0.5;
                        let factor = 2. * half / (1. + half * half);
                        uv += (delta.perp() - delta * half) * factor;
                    }
                    let q = uv + v(R as f32, R as f32);
                    let u = q.x as usize;
                    let z = q.y as usize;
                    if u + 1 >= W || z + 1 >= W {
                        continue;
                    }
                    let index = z * W + u;
                    let fx = q.x - u as f32;
                    let fy = q.y - z as f32;
                    let line = |j| self.cloud[j] * (1. - fx) + self.cloud[j + 1] * fx;
                    let raw = line(index) * (1. - fy) + line(index + W) * fy;
                    if raw < 0.027 {
                        continue;
                    }
                    let pigment = &mut self.pixels[y * pitch + x];
                    if wet(*pigment) {
                        continue;
                    }
                    let local = uv - drift * (t * 6.);
                    let tooth = self.stock.tooth(local.x * 0.13, local.y * 0.13);
                    let chalk = self.stock.tooth(local.x * 0.91, local.y * 0.91);
                    let density = raw * (1. + 0.62 * tooth + 0.138 * chalk);
                    let dx = |k| self.cloud[k + 1] - self.cloud[k];
                    let gx = dx(index) * (1. - fy) + dx(index + W) * fy;
                    let gy = line(index + W) - line(index);
                    let slope = gx * 0.64 - gy * 0.78;
                    let fringe = (gx.abs() + gy.abs()) * 0.54 / d as f32;
                    let roll = (slope * 4.8 + 0.44 + tooth * 0.37).clamp(0., 1.);
                    let rim =
                        |v: f32| ease(1. - (density - v).abs() / (0.016 + v * 0.105 + fringe));
                    let hatch = ((pt.x * 0.34 + pt.y * 0.21 + tooth * 0.28 + raw * 0.36)
                        .rem_euclid(1.)
                        - 0.5)
                        .abs();
                    let ink = (rim(0.156) + rim(0.58) * 0.68 + rim(1.04) * 0.51)
                        * (0.68 + 0.32 * tooth)
                        + ease((0.12 - hatch) * 12.) * ease(0.92 - roll) * 0.38;
                    let light = self.lux[i];
                    let sulphur = mix(0xffaeb566, 0xfffffbcb, (roll * 255.) as u32);
                    let gas = mix(sulphur, 0xff252d20, (ink * 284.).min(256.) as u32);
                    let gas = mix(gas, 0xffff9252, (light.alarm * 274.).min(210.) as u32);
                    let shade = mix(0xff000000, gas, (gain.sqrt() * 286.).min(256.) as u32);
                    let body = ease(density * 1.32) * 0.21 + 0.29 * ease(density * 7.);
                    *pigment = mix(
                        *pigment,
                        shade,
                        ((body + ink * 0.51)
                            * ease(density * 12.)
                            * 256.
                            * ease((gain - 0.036) * 6.))
                        .min(209.) as u32,
                    );
                }
            }
        }
    }
}

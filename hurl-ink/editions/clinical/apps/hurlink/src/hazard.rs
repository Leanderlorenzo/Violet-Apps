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
            2 => {
                install(v(518., 275.), v(0., -1.), 0.3, Some(v(438., 127.)));
                install(v(975., 221.), v(0., -1.), 2.65, None);
            }
            _ => {
                let (mount, normal) = match g.stage {
                    3 => (v(251., 119.), v(1., 0.)),
                    4 => (v(575., 125.), v(-1., 0.)),
                    _ => (v(251., 289.), v(1., 0.)),
                };
                install(
                    mount,
                    normal,
                    -0.44,
                    Some(match g.stage {
                        3 => v(471., 95.),
                        4 => v(419., 61.),
                        _ => v(528., 137.),
                    }),
                );
            }
        }
        let start = [1750., 1060., 1100., 830., 830., 830.][g.stage as usize];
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
        for i in 0..self.stations.len() {
            let st = self.stations[i];
            let Some(origin) = st.vent else { continue };
            if !self.on(self.pos(origin), 233.) || self.hidden(&g.world, origin, 94.) {
                continue;
            }
            let flow = if origin.x < 550. && g.stage == 0 {
                v(-0.36, -0.93)
            } else if g.stage >= 3 && origin.x < 550. {
                v(-0.43, 0.91)
            } else {
                st.normal
            };
            self.plume(origin, flow, g.clock, st.phase, 1., 1.);
        }
        for r in &g.world.rocks {
            if r.kind == Fixture::Still
                && r.cracked
                && self.on(self.pos(r.p), 166.)
                && !self.hidden(&g.world, r.p, 24.)
            {
                let age = (g.clock - r.cracked_at).max(0.);
                self.plume(
                    r.p,
                    v(0.32, -0.95),
                    g.clock,
                    (r.seed % 7) as f32,
                    0.3 + 0.54 * ease(age * 1.52),
                    ease(age * 3.),
                );
            }
        }
    }
    fn plume(&mut self, origin: V, flow: V, t: f32, phase: f32, size: f32, volume: f32) {
        // Each puff has an independent altitude. Integrate the length of light
        // through expanding spheres into three depth slices before scattering.
        const W: usize = 148;
        const AREA: usize = W * W;
        let rate = self.detail;
        let pitch = rate * self.width;
        let scale = size * self.scale;
        let center = self.pos(origin + flow * (54. * size)) + v(0., -34. * scale);
        let tick = t * 0.174;
        let jet = |age: f32, seed: f32, strand: f32| {
            let spin = age * 8.2 + seed + phase + t * 0.24;
            let wind = (age * 6.4 + phase - t * 0.64).sin();
            let side = age.sqrt() * (strand * 25. + wind * 17. + spin.sin() * 13.);
            let at = origin + (flow * (age * 112. + spin.cos() * 8.) + flow.perp() * side) * size;
            let z = size * (8. + age * 67. + age * 9. * spin.cos());
            (at, z)
        };
        self.cloud.resize(3 * AREA, 0.);
        self.cloud.fill(0.);
        for j in 0..74 {
            let seed = j as f32 * 2.39996;
            let age = (phase + tick + j as f32 / 74.).rem_euclid(1.);
            let (p, z) = jet(age, seed, (seed * 5.).cos());
            let screen = self.pos(p);
            let screen =
                screen + (screen - self.eye) * (z * 0.0022) + v(0., -0.64 * z * self.scale);
            let midpoint = (screen - center) * (0.5 / scale) + v(74., 74.);
            let r = (5. + age.sqrt() * 14.5) * (0.94 + 0.32 * seed.sin());
            let layer = (((seed.cos() + 1.) * 1.49) as usize).min(2);
            let strength =
                volume * ease(age * 9.) * ease((1. - age) * 3.25) * (0.28 + 0.091 * seed.cos());
            let inv = 1. / (r * r);
            for y in (midpoint.y - r) as usize..((midpoint.y + r + 1.) as usize).min(W) {
                let yy = (y as f32 - midpoint.y).powi(2);
                let row = layer * AREA + y * W;
                for x in (midpoint.x - r) as usize..((midpoint.x + r + 1.) as usize).min(W) {
                    let field = (1. - (yy + (x as f32 - midpoint.x).powi(2)) * inv).max(0.);
                    self.cloud[row + x] += strength * field * (0.22 + 0.78 * field);
                }
            }
        }
        let step = 0.5 / (rate as f32 * scale);
        let reach = 145. * scale;
        let k = rate as f32;
        for y in ((center.y - reach) * k) as usize
            ..(((center.y + reach) * k) as usize).min(self.height * rate)
        {
            let (a, b) = self.spans[y / rate];
            let left = a.max((center.x - reach) as usize) * rate;
            let right = b.min((center.x + reach) as usize) * rate;
            let v = (y as f32 + 0.5 - center.y * k) * step + 74.;
            let iy = v as usize;
            let fy = v - iy as f32;
            for x in left..right {
                let i = y / rate * self.width + x / rate;
                if self.visibility[i] < 4 {
                    continue;
                }
                let u = (x as f32 + 0.5 - center.x * k) * step + 74.;
                let ix = u as usize;
                let j = iy * W + ix;
                if self.cloud[j] + self.cloud[j + AREA] + self.cloud[j + 2 * AREA] < 0.002 {
                    continue;
                }
                let fx = u - ix as f32;
                let light = self.lux[i];
                let inc = (self.visibility[i] as f32 / 220.).min(1.);
                let fiber = self.stock.tooth(u * 0.42 - t * 1.8, v * 0.42 + t * 1.17);
                let grain = self.stock.tooth(u * 2.3 - t * 5.2, v * 2.3 + t * 3.1);
                let mut density = 0.;
                let mut scatter = 0.;
                let mut wisps = 0.;
                for z in 0..3 {
                    let r = j + z * AREA;
                    let a = self.cloud[r];
                    let dy = self.cloud[r + W] - a;
                    let dx = self.cloud[r + 1] - a;
                    let xy = self.cloud[r + W + 1] - a - dx - dy;
                    let amount = (a + fx * dx + fy * dy + fx * fy * xy)
                        * (1. + fiber * 0.22 + grain * 0.046);
                    let slope = (dy + fx * xy) * 10. - (dx + fy * xy) * 3.;
                    let w = amount * (1. + z as f32 * 0.27);
                    scatter += w * (0.54 + slope + fiber * 0.24).clamp(0., 1.);
                    density += w;
                    wisps += ease(1. - (amount - 0.186).abs() * 23.) * ease(-slope + fiber * 0.65);
                }
                let bright = (scatter / (density + 0.001)).min(1.);
                let shade = mix(0xff65705a, 0xfffff5c9, (bright * 256.) as u32);
                let shade = mix(shade, 0xffff9d67, (light.alarm * 360.).min(189.) as u32);
                let shade = tint(shade, (grain * 10. + fiber * 12. - wisps * 75.) as i32);
                let gas = mix(0xff000000, shade, (inc.sqrt() * 269.).min(256.) as u32);
                let opacity = density / (density + 0.54);
                let px = &mut self.pixels[y * pitch + x];
                if wet(*px) {
                    continue;
                }
                *px = mix(
                    *px,
                    gas,
                    ((opacity * 210. + wisps * 32.) * ease(inc * 6.)).min(178.) as u32,
                );
            }
        }
        // Fine airborne flecks travel faster than the rolling body of the fog.
        for j in 0..83 {
            let seed = j as f32 * 2.39996 + phase;
            let age = (j as f32 / 83. + tick * (1.24 + 0.32 * seed.sin())).rem_euclid(1.);
            let (p, z) = jet(age, seed, seed.cos() * 2.1);
            let q = self.pos(p);
            let q =
                q + (q - self.eye) * (z * 0.003) + v(0., -z * 0.91) + V::dir(t * 0.65 + seed) * 11.;
            if !self.on(q, 0.) {
                continue;
            }
            if wet(self.pixels[q.y as usize * rate * pitch + q.x as usize * rate]) {
                continue;
            }
            let l = self.exposure(q);
            let fade = volume * ease(l * 5.) * ease(age * 6.) * ease((1. - age) * 4.);
            if fade < 0.1 {
                continue;
            }
            let radius = (0.51 + 0.34 * seed.cos() + age * 0.36) * fade * scale;
            let tip = q + V::dir(seed + 0.88 * t) * radius;
            self.volume(q, tip, 1.13 * radius, 0.6 * radius, 0xff4d5141, 0.51);
            self.volume(
                q - v(0.17, 0.2),
                tip,
                0.77 * radius,
                0.4 * radius,
                0xfffffbd9,
                0.32,
            );
        }
    }
}

use super::*;
use crate::light::Emitter;

#[derive(Clone, Copy)]
pub(super) struct Station {
    mount: V,
    normal: V,
    phase: f32,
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
    // each maze completely dark.
    pub(super) fn install_stations(&mut self, g: &Game) {
        if self.equipped == Some(g.stage) {
            return;
        }
        self.equipped = Some(g.stage);
        self.stations.clear();
        let mut install = |mount: V, normal: V, phase: f32| {
            self.stations.push(Station {
                mount,
                normal,
                phase,
            });
        };
        match g.stage {
            0 => {
                install(v(513., 164.), v(0., 1.), -0.23);
                install(v(827., 633.), v(0., -1.), 1.87);
                install(v(1340., 413.), v(0., -1.), 2.91);
            }
            1 => {
                install(v(401., 97.), v(-1., 0.), 0.34);
                install(v(793., 244.), v(0., 1.), 1.4);
                install(v(865., 122.), v(-1., 0.), 3.51);
            }
            2 => {
                install(v(518., 275.), v(0., -1.), 0.3);
                install(v(975., 221.), v(0., -1.), 2.65);
            }
            _ => {
                let (mount, normal) = match g.stage {
                    3 => (v(251., 119.), v(1., 0.)),
                    4 => (v(575., 125.), v(-1., 0.)),
                    _ => (v(251., 289.), v(1., 0.)),
                };
                install(mount, normal, -0.44);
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
                self.stations.push(Station {
                    mount: at,
                    normal: n,
                    phase: k as f32 * 2.36,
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
}

//! Foot contacts are simulation state, never inferred from a screen-space sine.
//! Each support stays in the field until the other side has accepted the load.
use crate::{graphite::*, range::*};
use std::f32::consts::{PI, TAU};
#[derive(Clone, Copy, Default, Debug)]
pub struct Support {
    pub spot: V,
    pub z: f32,
    pub progress: f32,
    from: V,
    to: V,
    rate: f32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Stride {
    pub feet: [Support; 8],
    pub yaw: f32,
    pub head: f32,
    pub sway: f32,
    pub bob: f32,
    pub travel: f32,
    pub ready: bool,
    start: V,
    parity: usize,
    wait: f32,
}
pub fn contacts(k: usize) -> usize {
    match k {
        1 | 2 | 5 => 6,
        _ => 8,
    }
}
pub fn stance(k: usize, i: usize) -> (f32, f32) {
    let d = if i & 1 == 0 { -1. } else { 1. };
    let j = i / 2;
    let (x, y) = match k {
        1 => [(28., -38.), (55., -7.), (37., 38.)][j],
        2 => [(42., -29.), (49., 3.), (28., 29.)][j],
        4 => [(31., -56.), (52., -28.), (62., 9.), (34., 49.)][j],
        5 => [(36., -28.), (15., 8.), (45., 31.)][j],
        6 => [(24., -34.), (49., -14.), (56., 13.), (29., 43.)][j],
        7 => [(46., -53.), (66., -19.), (66., 13.), (40., 62.)][j],
        8 => [(44., -48.), (70., -21.), (74., 20.), (49., 52.)][j],
        9 => [(38., -51.), (68., -24.), (69., 26.), (36., 55.)][j],
        _ => [(31., -39.), (47., -15.), (56., 16.), (36., 42.)][j],
    };
    (d * x, y)
}
pub fn axes(yaw: f32) -> (P, P) {
    let (sn, cs) = yaw.sin_cos();
    (P(cs, sn, 0.), P(sn, -cs, 0.))
}
pub fn heading(dir: V) -> f32 {
    (dir.1 / DEPTH).atan2(dir.0)
}
pub fn turn(a: f32, b: f32) -> f32 {
    (b - a + PI).rem_euclid(TAU) - PI
}
pub fn foot_origin(e: &Enemy) -> V {
    e.p + V(0., FEET * e.scale())
}
#[derive(Clone, Copy)]
pub struct Trace {
    pub foot: V,
    pub dir: V,
    pub age: f32,
    pub seed: u32,
    pub weight: f32,
}
fn seat(root: V, scale: f32, yaw: f32, k: usize, i: usize) -> V {
    let (lat, d) = stance(k, i);
    let (f, s) = axes(yaw);
    root + (s * lat + f * d).flat() * scale
}
impl Stride {
    pub fn begin(&mut self, at: V, s: f32, dir: V, k: usize, id: u32) {
        self.ready = true;
        self.start = at;
        self.parity = (id & 1) as usize;
        self.yaw = heading(dir);
        self.head = self.yaw;
        for i in 0..contacts(k) {
            self.feet[i] = Support {
                spot: seat(at, s, self.yaw, k, i),
                ..Default::default()
            };
        }
    }
}
/// Updates positions in field units. A short plant/reach cycle, a tilt over
/// the support heel, and an independently led gaze survive stops and turns.
pub fn advance(e: &mut Enemy, dt: f32, traces: &mut Vec<Trace>, terrain: &crate::monument::Terrain) {
    let at = foot_origin(e);
    let k = e.k;
    let s = e.scale();
    let a = &mut e.motion;
    if !a.ready || (at - a.start).len() > 180. {
        *a = Stride::default();
        a.begin(at, s, e.dir, k, e.id);
    }
    let delta = at - a.start;
    a.start = at;
    let aim = heading(e.dir);
    a.yaw += turn(a.yaw, aim).clamp(-dt * 8.2, dt * 8.2) * (if e.wind > 0. { 1. } else { 0.76 });
    a.head += turn(a.head, aim) * (1. - (-dt * 18.).exp());
    let n = contacts(k);
    let span = [0., 23., 27., 26., 17., 24., 24., 23., 22., 21.][k];
    let speed = (P::ground(delta).length() / (s * dt)).min(210.);
    let push = if e.dash > 0. { 0.55 } else { 1. };
    let moving = speed * push;
    a.travel += (moving - a.travel) * (1. - (-dt * 13.).exp());
    e.step += ((a.travel / 52.).min(1.) - e.step) * (dt * 13.);
    e.cycle += if n == 0 {
        dt * (5.4 + e.step * 2.9)
    } else {
        dt * (moving * PI / span).min(13.)
    };
    a.wait = (a.wait - dt).max(0.);
    if n == 0 {
        return;
    }
    // The foundation stays in world space, including throughout an attack.
    // Forelegs take over in the pose solver. Their landing sites stay live.
    let heading = (P::ground(delta)).unit();
    let mut active = 0;
    let mut spring = 0f32;
    for i in 0..n {
        let foot = &mut a.feet[i];
        if foot.rate <= 0. {
            continue;
        }
        foot.progress = (foot.progress + dt * foot.rate).min(1.);
        let phase = foot.progress.max(0.);
        let u = smooth(0., 1., phase);
        let lift = (phase * PI).sin().max(0.);
        let (_, lat) = axes(a.yaw);
        let side = if i % 2 == 0 { -1. } else { 1. };
        let out = lat * (side * lift * if k == 8 { 5.3 } else { 2. });
        foot.spot = foot.from + (foot.to - foot.from) * u + out.flat() * s;
        foot.z = lift
            * (1. - 0.22 * phase)
            * match k {
                2 | 5 => 14.,
                4 => 7.,
                8 => 19.,
                _ => 11.,
            };
        spring += lift * (2. / n as f32);
        if phase >= 1. {
            foot.spot = foot.to;
            foot.rate = 0.;
            foot.z = 0.;
            if traces.len() < 130 && (i < 2 || k == 4 || k == 8) {
                traces.push(Trace {
                    foot: foot.spot,
                    dir: e.dir,
                    age: 0.,
                    seed: e.id * 89 + i as u32,
                    weight: if k == 4 || k >= 7 { 1.25 } else { 0.78 },
                })
            }
        } else {
            active += 1
        }
    }
    let spread = if n > 2 { 0.93 } else { 1. };
    let mut max_error = 0f32;
    let mut far = 0;
    for i in 0..n {
        let target = seat(at, s, a.yaw, k, i);
        let error = P::ground(target - a.feet[i].spot).length() / s;
        if error > max_error {
            max_error = error;
            far = i
        }
    }
    if active == 0
        && a.wait <= 0.
        && (max_error > span * 0.44 || (moving > 10. && max_error > span * 0.16))
    {
        if max_error > span * 1.75 || moving < 10. {
            a.parity = (far + far / 2) % 2;
        }
        let rate = (1.23 * a.travel / span).clamp(2.8, 8.5) * if e.dash > 0. { 1.78 } else { 1. };
        for i in 0..n {
            if (i + i / 2) % 2 != a.parity {
                continue;
            }
            let foot = &mut a.feet[i];
            let home = seat(at, s, a.yaw, k, i);
            let ahead = (moving / rate * 1.38).min(span * 1.47);
            let to = home + heading.flat() * (s * ahead * spread);
            let aligned = terrain.slide(to - V(0., s * FEET), 6.) + V(0., s * FEET);
            foot.from = foot.spot;
            foot.to = if (aligned - to).len() < 12. {
                aligned
            } else {
                to
            };
            // A wave travels down each flank. The opposite diagonal bears the load.
            let lag = if k == 4 {
                (i / 2) as f32 * 0.17
            } else {
                ((n - 1 - i) / 2) as f32 * 0.082
            };
            foot.rate = rate * (1. + 0.23 * lag);
            foot.progress = -lag;
        }
        a.wait = 1.055 / rate;
        a.parity = 1 - a.parity;
    }
    let shift = if a.parity == 1 { 1. } else { -1. };
    a.sway += (shift * spring - a.sway) * dt * 15.;
    a.bob += ((spring - 0.52) * e.step - a.bob) * dt * 24.;
}

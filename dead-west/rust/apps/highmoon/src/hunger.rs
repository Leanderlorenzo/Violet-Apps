//! Opportunistic feeding wherever a shadow meets a human. References survive swap_remove and
//! are resolved every tick. The pair stay in the ordinary damage system.
use crate::{graphite::smooth, ink::*, range::*};
#[derive(Clone, Copy, Debug)]
pub struct Meal {
    pub hunter: u32,
    pub prey: u32,
    pub age: f32,
    pub fatal: bool,
    start: V,
    target: V,
    badge: u8,
    role: u8,
    side: f32,
}
impl Fight {
    pub fn feed(&mut self, dt: f32) {
        self.chew_wait = (self.chew_wait - dt).max(0.);
        if let Some(mut m) = self.meal.take() {
            let hunter = self
                .foes
                .iter()
                .position(|e| e.id == m.hunter && e.active());
            let prey = self.foes.iter().position(|e| e.id == m.prey && e.active());
            self.chew_wait = 1.25;
            let (Some(i), Some(j)) = (hunter, prey) else {
                return;
            };
            if m.age < 0.23 && (self.foes[i].p - self.hero).len() < 109. {
                return;
            }
            let h = &mut self.foes[i];
            m.age += dt;
            let reach = m.target - m.start;
            let pull = smooth(0.07, 0.4, m.age);
            let next = self.terrain.slide(m.start + reach * (0.44 * pull), 25.);
            h.vel = (next - h.p) * (1. / dt.max(0.00001));
            h.cycle += (next - h.p).len() * 0.062;
            h.p = next;
            h.dir = reach.unit();
            h.step = 0.25 + 0.67 * (m.age * 20.).sin().abs();
            crate::stride::advance(h, dt, &mut self.traces, &self.terrain);
            let mouth = h.p;
            let victim = &mut self.foes[j];
            victim.p = m.target + (mouth - m.target) * smooth(0.15, 0.77, m.age);
            if m.age >= 0.15 {
                victim.soles = Default::default();
            }
            m.bites(self, mouth, dt);
            if m.age >= 1.22 {
                self.foes[i].wait = 0.36;
                self.foes[i].vel = ZERO;
                self.foes.swap_remove(j);
                self.cues.push(Cue::Gulp);
                self.chew_wait = 2.65;
            } else {
                self.meal = Some(m);
            }
            return;
        }
        if self.chew_wait > 0. {
            return;
        }
        for hunter in self.foes.iter().filter(|e| {
            e.outlaw == 0
                && e.active()
                && e.dash <= 0.
                && e.wind <= 0.
                && e.stagger <= 0.
                && e.lurk <= 0.
                && e.p.on_screen(self.camera, 6.)
                && (self.hero - e.p).len() > 92.
        }) {
            let gap = |e: &Enemy| (e.p - hunter.p).len();
            if let Some(prey) = self
                .foes
                .iter()
                .filter(|e| {
                    e.outlaw > 0
                        && e.active()
                        && e.saddle.is_none()
                        && gap(e) < 228.
                        && e.p.on_screen(self.camera, 14.)
                        && self.terrain.trace(hunter.p, e.p, 12.).is_none()
                })
                .min_by(|a, b| {
                    (gap(a) + if a.outlaw >= 4 { 60. } else { 0. })
                        .total_cmp(&(gap(b) + if b.outlaw >= 4 { 60. } else { 0. }))
                })
            {
                self.meal = Some(Meal {
                    hunter: hunter.id,
                    prey: prey.id,
                    age: 0.,
                    fatal: false,
                    start: hunter.p,
                    target: prey.p,
                    role: prey.outlaw,
                    badge: prey.badge,
                    side: (prey.p - hunter.p).side(),
                });
                self.cues
                    .push(Cue::Snarl((hunter.p - self.hero).bearing(), hunter.k));
                for e in &mut self.foes {
                    if self
                        .meal
                        .is_some_and(|m| e.id == m.prey || e.id == m.hunter)
                    {
                        e.wind = 0.;
                        e.recoil = 0.;
                        e.wait = 0.28;
                        e.vel = ZERO;
                    }
                }
                return;
            }
        }
    }
}
impl Meal {
    pub fn finish(f: &mut Fight) {
        f.meal = None;
        if f.last == 0 || f.last >= 10 {
            return;
        }
        if let Some(e) = f
            .foes
            .iter()
            .filter(|e| e.outlaw == 0 && e.active() && (e.p - f.hero).len() < 240.)
            .min_by(|a, b| (a.p - f.hero).len().total_cmp(&(b.p - f.hero).len()))
        {
            f.meal = Some(Self {
                hunter: e.id,
                prey: u32::MAX,
                age: 0.,
                fatal: true,
                start: e.p,
                target: f.hero,
                role: 1,
                badge: 0,
                side: (f.hero - e.p).side(),
            });
            f.horse.mounted = false;
            f.horse.high = 0.;
            f.horse.away = 1.;
        }
    }
    fn bites(self, f: &mut Fight, mouth: V, dt: f32) {
        for (j, b) in [0.438, 0.706, 0.963].into_iter().enumerate() {
            if self.age >= b && self.age - dt < b {
                f.cues.push(Cue::Gulp);
                f.fx(
                    Art::Spray(false, j == 1, InkLoad::Person(f.people_ink)),
                    mouth + V(0., -27.),
                    V(self.side * (if j == 1 { -1. } else { 1. }), -0.48),
                    0.52,
                );
            }
        }
    }
    pub fn last(&mut self, f: &mut Fight, dt: f32) {
        let d = dt * 0.52;
        self.age += d;
        if let Some(h) = f.foes.iter_mut().find(|e| e.id == self.hunter) {
            h.dir = (self.target - self.start).unit();
            h.p = self.start + (self.target - self.start) * (0.57 * smooth(0., 0.31, self.age));
            h.cycle += dt * 4.8;
            h.wind = 0.;
            h.dash = 0.;
            h.hit = 0.;
            let at = h.p;
            self.bites(f, at, d);
        }
    }
    pub fn bite(self) -> f32 {
        [0.438, 0.706, 0.963]
            .into_iter()
            .map(|a| crate::fall::bump(self.age, a - 0.085, a, a + 0.135))
            .sum()
    }
    pub fn paint(self, p: &mut Pen, head: V) {
        let t = self.age;
        if t >= 1.22 {
            return;
        }
        let clamp = self.bite();
        let lift = smooth(0.15, 0.456, t);
        let mouth = head + V(self.side * 7., 8. - clamp * 3.);
        let opening = smooth(0., 0.2, t) * (1. - smooth(1., 1.22, t));
        let tip = self.target + V(0., -29.);
        let reach = tip + (mouth - tip) * lift;
        let pull = 0.29 * smooth(0.39, 0.53, t)
            + 0.32 * smooth(0.675, 0.813, t)
            + 0.39 * smooth(0.91, 1.146, t);
        let turn = self.side
            * (-1.10 * lift - 0.43 * smooth(0.37, 0.53, t)
                + 0.25 * clamp
                + 0.18 * (t * 13.).sin() * lift);
        let flex = (t * 24.).sin();
        // A continuous skeleton passes between the jaws. Only joints that have
        // crossed the bite plane are clipped. The free shin remains full length.
        let point = |x: f32, y: f32| {
            let u = y - pull * 88.;
            let ang = turn + lift * y * 0.005 * flex;
            reach + (V::dir(ang) * x + V::dir(ang + 1.571) * u.max(0.)) * 1.34 * smooth(-3., 3., u)
        };
        let jaw = (22. + 3.2 * (13. * t).sin()) * opening;
        let aperture = jaw * (1. - 0.79 * clamp);
        let stroke = |p: &mut Pen, a: V, b: V, w: f32, c: u32| p.l(a.0, a.1, b.0, b.1, w, c);
        let claw = |p: &mut Pen, d: f32| {
            let base = mouth + V(d * 17., -7.);
            let wrist = point(d * 11., 23. + pull * 53.);
            let at = mouth + (wrist - mouth) * smooth(0., 0.18, t);
            let bend = base + (at - base) * 0.52 + V(d * 36., -31. + clamp * 14.) * opening;
            stroke(p, base, bend, 9. * opening, K);
            stroke(p, bend, at, 6. * opening, K);
            for j in -1..=1 {
                stroke(
                    p,
                    at,
                    at + V(11. * -d, 7. * j as f32 + 3.),
                    2.7 * opening,
                    K,
                );
            }
        };
        claw(p, -1.);
        p.oval(mouth.0, mouth.1, jaw * 1.22, aperture + 5., K, 0., 0);
        if t >= 0.15 {
            for d in [-1., 1.] {
                let struggle = (t * (28. + 3. * d) + d).sin();
                let hip = point(0., 39.);
                let knee = point(d * (10. + 8. * struggle), 58. - 4. * struggle);
                let boot = point(d * 20. + 12. * flex, 79. - 9. * struggle);
                let elbow = point(d * (14. + 5. * flex), 24. - struggle * 9.);
                for (a, b, w) in [
                    (point(0., 7.), hip, 4.1),
                    (hip, knee, 3.7),
                    (knee, boot, 3.3),
                    (point(0., 14.), elbow, 3.3),
                    (elbow, point(31. * d, 23. + 16. * struggle), 3.),
                ] {
                    if (a - b).len() > 0.1 {
                        // A broken paper edge keeps the struggling limbs legible on charcoal.
                        let rim = V(-1.3, -0.65);
                        stroke(p, a + rim, b + rim, w + 1.2, 0xffc8c6c0);
                        stroke(p, a, b, w, K)
                    }
                }
            }
            if pull < 0.18 {
                crate::cast::expression(
                    &mut p.pose(reach.0, reach.1, 1.34, 1.34, turn),
                    false,
                    0.95,
                    0.,
                    0.,
                    0.,
                    self.prey,
                    255,
                )
            }
            let u = ((t - 0.15) / 0.91).min(1.);
            let hat = tip + V(106. * self.side * u, 107. * u - 425. * u * (1. - u));
            let z = 1.26 * (1. - smooth(0.81, 1., u));
            if z > 0.02 {
                let mut q = p.pose(hat.0, hat.1, z, z, u * 7.7 * self.side);
                if self.fatal {
                    crate::cast::sheriff(&mut q, false)
                } else if self.role >= 4 {
                    crate::revenant::hat(&mut q, self.role)
                } else {
                    crate::posse::hat(&mut q, self.role, self.badge)
                }
            }
        }
        claw(p, 1.);
        let mut q = p.pose(mouth.0, mouth.1, self.side, 1., -0.33 * self.side);
        if lift > 0.04 {
            for d in [-1., 1.] {
                for j in -4..=4 {
                    let x = j as f32 * 0.214;
                    let y = d * (1. - x * x * 0.45) * aperture;
                    let fang = opening * (4. + rnd((j + 5) as u32) * 7.) * (1. - 0.61 * clamp);
                    let x = x * jaw;
                    q.l(x - 3., y + d * 2., x + 3., y + d * 2., 7., K);
                    q.poly(
                        &[(x - 2.5, y), (x + 2., y), (x + 1., y - d * fang)],
                        0xffdedad3,
                        0.,
                        0,
                    );
                }
            }
        }
        shed(&mut q, ZERO, t, self.hunter);
    }
}
pub fn shed(q: &mut Pen, at: V, t: f32, seed: u32) {
    let mut root = q.at(at.0, at.1, 1.);
    for (j, b) in [0.438, 0.706, 0.963].into_iter().enumerate() {
        let u = (t - b) / 0.43;
        if u <= 0. || u >= 1. {
            continue;
        }
        for i in 0..17u32 {
            let key = seed.wrapping_mul(33).wrapping_add(j as u32 * 53 + i) % 100000;
            let angle = -2.88 + rnd(key) * 3.81;
            let size = 0.38 + 0.77 * rnd(key + 124);
            let v = V::dir(angle);
            let drop = |s: f32| v * ((0.21 + s) * 93. * size) + V(0., 116. * s * s);
            let a = drop(u);
            let b = drop((u - (1. - u) * 0.19 * size).max(0.));
            let w = (1. - u) * size * 5.;
            let color = if i % 3 == 0 { 0xff52091b } else { 0xff931326 };
            let n = v.normal() * w;
            root.poly(
                &[(b.0, b.1), (a.0 - n.0, a.1 - n.1), (a.0 + n.0, a.1 + n.1)],
                color,
                0.,
                0,
            );
            root.dot(a.0, a.1, w * 0.76, color);
        }
    }
}

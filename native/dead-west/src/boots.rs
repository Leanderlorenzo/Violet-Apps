//! The Kid keeps his pen outline. World-space boot contacts, knees, cast
//! shadow and knockdown are projected from a small spatial stick rig.
use crate::{graphite::*, ink::*, range::*, rig::ik};
use std::f32::consts::PI;
pub const SIZE: f32 = 1.34;
#[derive(Default, Clone, Copy, Debug)]
pub struct Walk {
    pub feet: [V; 2],
    lift: [f32; 2],
    at: V,
    from: V,
    to: V,
    phase: f32,
    rate: f32,
    pub lead: usize,
    ready: bool,
    pub pace: f32,
}
fn rest(i: usize) -> V {
    V((i as f32 * 2. - 1.) * 20., 0.)
}
impl Walk {
    pub fn step(&mut self, at: V, dt: f32) -> Option<V> {
        if !self.ready || (at - self.at).len() > 83. {
            self.feet = [at + rest(0) * SIZE, at + rest(1) * SIZE];
            self.at = at;
            self.ready = true;
            self.rate = 0.;
            self.pace = 0.;
            self.lift = [0.; 2];
        }
        let delta = at - self.at;
        self.at = at;
        let speed = delta.len() / dt;
        self.pace += (speed - self.pace) * (1. - (-dt * 23.).exp());
        let mut contact = None;
        if self.rate > 0. {
            self.phase = (self.phase + dt * self.rate).min(1.);
            let u = smooth(0., 1., self.phase);
            self.feet[self.lead] = self.from + (self.to - self.from) * u;
            self.lift[self.lead] =
                (PI * self.phase).sin().max(0.) * (1. - u * 0.21) * (9. + (self.pace * 0.023).min(8.));
            if self.phase == 1. {
                self.lift[self.lead] = 0.;
                self.feet[self.lead] = self.to;
                if speed > 26. {
                    contact = Some(self.to)
                }
                self.lead = 1 - self.lead;
                self.rate = 0.;
            }
        }
        if self.rate == 0. {
            let travel = speed > 8.;
            if !travel {
                if (self.feet[self.lead] - at - rest(self.lead) * SIZE).len() < 1.2 {
                    self.lead = 1 - self.lead
                }
            }
            let i = self.lead;
            let mut target = at + rest(i) * SIZE;
            self.from = self.feet[i];
            self.phase = 0.;
            if travel {
                let dir = delta.unit();
                // Screen-left and screen-right contacts keep their identity on a turn.
                let sign = i as f32 * 2. - 1.;
                let width = V(sign * (3. + 9. * dir.1.abs()), sign * dir.0.abs() * 3.);
                let rate = (speed / 38.).clamp(4.3, 13.);
                let shift = (speed / rate).min(38.) * 1.24;
                target = at + dir * shift + width;
                if (target - self.from).len() > 9. {
                    self.rate = rate
                }
            } else if (self.from - target).len() > 1.2 {
                self.rate = 9.
            }
            self.to = target;
        }
        contact
    }
    pub fn joints(&self, at: V) -> [P; 2] {
        std::array::from_fn(|i| {
            if !self.ready {
                return P::ground(rest(i));
            }
            // Foreshorten travel in depth. Above the reach limit a boot rolls
            // off the heel instead of stretching the shin or popping to rest.
            let d = (self.feet[i] - at) * (1. / SIZE);
            let x = if d.0.abs() < 23. {
                d.0
            } else {
                d.0.signum() * (23. + 6. * ((d.0.abs() - 23.) / 6.).tanh())
            };
            let y = 12.5 * (d.1 / 25.).tanh();

            P::ground(V(x, y)) + Z * (self.lift[i] * 0.81)
        })
    }
}
fn point(v: P) -> Pt {
    let a = v.project(ZERO);
    (a.0, a.1)
}
pub fn local(f: &Fight, side: f32) -> [P; 2] {
    f.boots
        .joints(f.hero + crate::plant::BOOTS)
        .map(|p| P(p.0 * side, p.1, p.2))
}
pub fn knee(hip: P, toe: P, i: usize, run: f32, view: f32) -> P {
    let outward = if i == 0 { -1. } else { 1. };
    let pole =
        P(1. - view.abs() * 0.72, view * 1.16, 0.) * run + P(outward * 0.39, 0.76, 0.) * (1. - run);
    let mid = ik(hip, toe, pole + P(outward * 0.19, 0., 0.), 27., 27.);
    hip.mix(toe, 0.5).mix(mid, 0.18 + 0.61 * run)
}
pub fn legs(p: &mut Pen, hip: Pt, feet: [P; 2], run: f32, view: f32, sink: f32) {
    let root = P(hip.0, 0., -hip.1 / UP);
    for (i, foot) in feet.into_iter().enumerate() {
        let mut bend = point(knee(root, foot, i, run, view));
        // Take the weight on the planted leg. Fade back to the running stride.
        bend.0 += sink * (1. - run) * (0.96 - view.abs() * 0.5);
        p.line(hip, bend, 2.55, K);
        let end = point(foot);
        p.line(bend, end, 2.4, K);
        p.line(
            end,
            (end.0 + 3.8 - 2. * view.abs(), end.1 + view * 1.6 + 0.7),
            2.75,
            K,
        );
    }
}
pub fn cast(p: &mut Pen, f: &Fight, _side: f32) {
    crate::dirt::shadow_pose(
        p,
        f.hero + crate::plant::BOOTS,
        1.34,
        f.ground,
        32,
        10. - 18. * f.run + f.gait.cos() * f.run * 25.,
        1. - f.hurt * 0.16,
        f.time,
        false,
    );
}
pub fn down(p: &mut Pen, f: &Fight) {
    let at = f.hero + crate::plant::BOOTS;
    tumble(
        p,
        at,
        f.impact,
        f.aim,
        f.dead,
        f.boots,
        f.run,
        Subject::Rider(crate::posse::dress(f.rider)),
        0.,
    );
}
// The rider wardrobe and the turned share numeric IDs, not anatomy.
#[derive(Clone, Copy)]
pub enum Subject {
    Rider(u8),
}
pub fn tumble(
    p: &mut Pen,
    at: V,
    impact: V,
    aim: V,
    t: f32,
    feet: Walk,
    run: f32,
    who: Subject,
    fade: f32,
) {
    let mut q = p.at(at.0, at.1, SIZE);
    let knock = P::ground(impact).unit();
    let side = if knock.0.abs() > 0.27 {
        knock.0.signum()
    } else {
        aim.side()
    };
    let out = (knock + P(side * 0.86, 0., 0.)).unit();
    let back = P(out.1, -out.0, 0.);
    let fall = |a: f32, b: f32| smooth(a, b, t).powf(1.6);
    let hit = |a: f32| {
        let u = (t - a).max(0.);
        (u * 24.).sin().max(0.) * (-u * 10.).exp()
    };
    let recoil = crate::fall::bump(t, 0., 0.11, 0.35);
    let root = out * (recoil * 8.) + P(-2. * side, 0., 48.);
    let hip = root.mix(out * 12. + Z * 3., fall(0.04, 0.43)) + Z * hit(0.43) * 10.;
    let chest = (root + Z * 34. + out * (recoil * 14.)).mix(out * 43. + Z * 4., fall(0.14, 0.64))
        + Z * hit(0.64) * 13.;
    let head = (root + Z * (50. + recoil * 8.) + out * (recoil * 23.))
        .mix(out * 62. + Z * 13., fall(0.21, 0.7))
        + Z * hit(0.7) * 18.;
    let mut m = Model::new();
    let mut strokes = Vec::with_capacity(10);
    let mut line = |a: P, b: P| {
        strokes.push((a, b));
        m.rod(a, b, 1.8, 1.8, SOOT)
    };
    line(hip, chest);
    line(chest, head);
    for (i, toe) in feet.joints(at).into_iter().enumerate() {
        let sign = i as f32 * 2. - 1.;
        let press = fall(0.09, 0.58 + 0.093 * sign);
        let end = toe.mix(back * sign * 12. - out * (21. + sign * 5.) + Z, press)
            + Z * (hit(0.58 + sign * 0.093) * 8.);
        let bend = knee(hip, end, i, run, aim.1).mix(back * sign * 9. - out * 4. + Z * 6., press);
        line(hip, bend);
        line(bend, end);
        let reach = fall(0.16, 0.71 + sign * 0.11);
        let elbow = (chest + back * sign * 15. - Z * 14. + out * recoil * 9.)
            .mix(out * 33. + back * sign * 18. + Z * 3., reach);
        let wrist =
            (elbow + out * 15. + Z * recoil * 23.).mix(out * 22. + back * sign * 29. + Z * 1.5, reach);
        line(chest, elbow);
        line(elbow, wrist)
    }
    m.ball(head, 13., SOOT);
    m.shadow(&mut q, 32, fade);
    if (0.31..0.7).contains(&t) {
        crate::fall::sweep(&mut q, head + Z * 21. - out * 6., head, 2.45, 311)
    }
    for (a, b) in strokes {
        q.line(point(a), point(b), 2.55 * (1. - fade), K)
    }
    let xy = point(head);
    let mut face = q.pose(
        xy.0,
        xy.1,
        aim.side() * (1. - fade),
        1. - fade,
        side * (fall(0.1, 0.72) * 1.31 + recoil * 0.57 - hit(0.7) * 0.3),
    );
    let Subject::Rider(costume) = who;
    crate::cast::fallen_face(&mut face, t, costume);
}

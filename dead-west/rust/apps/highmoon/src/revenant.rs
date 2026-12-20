//! The turned townsfolk share the gang's foot plant and fall. Their
//! dragged shoulders and irregular reach run on independent phases.
use crate::{graphite::smooth, ink::*, plant::BOOTS, range::*};
pub const FIRST: u8 = 4;
pub const COUNT: u8 = 5;
pub const LAST: u8 = FIRST + COUNT - 1;
pub const GUIDE_END: usize = 16 + COUNT as usize;

// The drawing and collision use the same attack clock. In particular the
// Switchman's first footfall is a feint, not a second invisible contact.
#[derive(Clone, Copy)]
struct Part {
    vitality: f32,
    speed: f32,
    pace: f32,
    weave: f32,
    limp: f32,
    prepare: f32,
    action: f32,
    strike: f32,
    stride: f32,
    reach: f32,
    rest: f32,
}
const CAST: [Part; COUNT as usize] = [
    Part {
        vitality: 56.,
        speed: 114.,
        pace: 0.078,
        weave: 0.17,
        limp: 0.48,
        prepare: 0.54,
        action: 0.59,
        strike: 0.41,
        stride: 28.,
        reach: 83.,
        rest: 0.78,
    },
    Part {
        vitality: 38.,
        speed: 159.,
        pace: 0.086,
        weave: 0.46,
        limp: 0.28,
        prepare: 0.44,
        action: 0.49,
        strike: 0.38,
        stride: 84.,
        reach: 81.,
        rest: 0.72,
    },
    Part {
        vitality: 79.,
        speed: 96.,
        pace: 0.067,
        weave: 0.09,
        limp: 0.65,
        prepare: 0.78,
        action: 0.77,
        strike: 0.49,
        stride: 44.,
        reach: 96.,
        rest: 0.96,
    },
    Part {
        vitality: 49.,
        speed: 142.,
        pace: 0.09,
        weave: 0.3,
        limp: 0.52,
        prepare: 0.43,
        action: 0.85,
        strike: 0.63,
        stride: 92.,
        reach: 79.,
        rest: 0.82,
    },
    Part {
        vitality: 88.,
        speed: 89.,
        pace: 0.059,
        weave: 0.24,
        limp: 0.74,
        prepare: 0.72,
        action: 0.86,
        strike: 0.52,
        stride: 33.,
        reach: 103.,
        rest: 1.16,
    },
];
fn advance(role: u8, t: f32) -> f32 {
    let hit = CAST[(role - FIRST) as usize].strike;
    match role {
        7 => 0.32 * smooth(0.02, 0.18, t) + 0.68 * smooth(0.38, hit, t),
        6 => smooth(0.21, hit, t),
        8 => smooth(0., hit, t).powi(2),
        _ => smooth(0.04, hit, t),
    }
}
impl Fight {
    pub fn turned(&mut self, role: u8) {
        self.spawn(1);
        let e = self.foes.last_mut().unwrap();
        e.outlaw = role;
        e.max = CAST[(role - FIRST) as usize].vitality * (1. + 0.074 * (self.t.wave - 1) as f32);
        e.hp = e.max;
        e.wait = 0.27;
        e.dir = (self.hero - e.p).unit();
        e.side = e.dir.side();
    }
    pub(crate) fn shamble(&mut self, e: &mut Enemy, d: f32, dt: f32, pace: f32) {
        let role = e.outlaw;
        let part = CAST[(role - FIRST) as usize];
        let rel = self.hero - e.p;
        let dir = rel.unit();
        let dist = rel.len();
        let seen = self.revealed(e.p) && e.p.on_screen(self.camera, -9.);
        let clear = self.terrain.trace(e.p, self.hero, 2.).is_none();
        let old = e.p;
        let reach = part.stride + part.reach - 5.;
        e.wait = (e.wait - dt).max(0.);
        if e.stagger > 0.07 && e.wind > 0. {
            e.wind = 0.;
            e.wait = 0.36
        }
        if e.dash > 0. {
            let stage = 1. - e.dash / part.action;
            e.dash = (e.dash - dt).max(0.);
            let end = 1. - e.dash / part.action;
            let thrust = part.stride * (advance(role, end) - advance(role, stage));
            if role == 7 && stage < 0.18 && end >= 0.18 {
                self.cues.push(Cue::Rustle);
            }
            e.p = self.terrain.slide(e.p + e.dir * thrust, 23.);
            if stage < part.strike && end >= part.strike {
                let delta = self.hero - e.p;
                let along = delta.0 * e.dir.0 + delta.1 * e.dir.1;
                if along > if role == 8 { -36. } else { -18. }
                    && delta.len() < part.reach
                    && self.terrain.trace(e.p, self.hero, 2.).is_none()
                {
                    self.hurt(16 + e.outlaw as usize, e.dir)
                }
            }
        } else if e.wind > 0. {
            e.wind = (e.wind - dt).max(0.);
            if e.wind == 0. {
                e.dash = part.action;
                e.wait = part.action + part.rest;
                e.pattern += 1;
                self.cues.push(Cue::Foe((e.p - self.hero).bearing()))
            }
        } else if seen && clear && dist < reach && e.wait <= 0. && e.stagger <= 0. {
            e.dir = dir;
            e.charge = part.prepare;
            e.wind = e.charge;
            self.cues.push(Cue::Cry((e.p - self.hero).bearing(), role));
        } else {
            let field = &self.terrain;
            let direct = field.trace(e.p, self.hero, 22.).is_none();
            if direct || e.detour.is_some_and(|v| (e.p - v).len() < 11.) {
                e.detour = None
            }
            e.path_cooldown -= dt;
            if !direct && e.path_cooldown <= 0. {
                e.detour = field.waypoint(e.p, self.hero, 23.);
                e.path_cooldown = 0.37;
            }
            let mut walk = (e.detour.unwrap_or(self.hero) - e.p).unit();
            if direct && dist > reach * 0.83 {
                // Lead only on open ground. Peel off the line of the next
                // walker to avoid one solid file trailing a strafing rider.
                let ahead = self.velocity * ((dist - 85.).max(0.) * 0.00078).min(0.31);
                let side = if e.id % 2 == 0 { 1. } else { -1. };
                let shoulder = (dist - reach).clamp(0., 180.) * part.weave * side;
                let cut = self.hero + ahead + dir.normal() * shoulder;
                if field.trace(e.p, cut, 22.).is_none() {
                    walk = (cut - e.p).unit();
                }
                let mut space = ZERO;
                for other in &self.foes {
                    if other.id == e.id || other.outlaw == 0 {
                        continue;
                    }
                    let gap = e.p - other.p;
                    let d = gap.len();
                    if d < 75. && d > 0.01 {
                        space = space + gap * (1. / d - 1. / 75.);
                    }
                }
                walk = (walk
                    + space * 0.74
                    + walk.normal() * (part.weave * 0.22 * (self.time * 2.8 + e.id as f32).sin()))
                .unit();
            }
            let speed = part.speed * (if seen { 1.06 } else { 1.66 }) * pace * e.drag_factor();
            let step = e.soles.drive(role, e.id);
            let desired = walk * (speed * step);
            let desired = desired * (dt / d.max(0.0001));
            let stride = e.vel + (desired - e.vel) * (1. - (-d * 16.).exp());
            if dist > 51. || !clear {
                e.p = field.slide(e.p + stride * d, 23.)
            }
            let intent = if dist < 134. { dir } else { walk.unit() };
            let delta = crate::stride::turn(e.dir.angle(),intent.angle());
            e.dir=V::dir(e.dir.angle()+(delta*(1.-(-18.*d).exp())).clamp(-9.*d,9.*d));
        }
        if e.dir.0.abs() > 0.19 {
            e.side = e.dir.side();
        }
        e.vel = (e.p - old) * (1. / d);
        e.step += ((e.vel.len() / 134.).min(1.) - e.step) * (d * 16.);
        e.cycle += dt * 1.17 + (e.p - old).len() * part.pace;
        if crate::tread::step(e, d, &mut self.traces) && dist < 630. && self.boot_wait <= 0. {
            self.boot_wait = 0.076;
            self.cues.push(Cue::Tread(
                (e.p - self.hero).bearing(),
                (dist * 0.39) as u8,
                if e.soles.swing != e.id as usize % 2 {
                    2
                } else {
                    1
                },
            ));
        }
    }
}

// These are the same pen, face shape and hats as the living riders.
// Art remains separate from the targeting and reach calculations.
pub fn hat(p: &mut Pen, role: u8) {
    match role {
        4 => crate::cast::sheriff(p, false),
        5 => crate::posse::brim(p, 2),
        7 => {
            p.shape(
                "-15 -9 Q -21 -21 -4 -21 Q 8 -23 16 -17 14 -10 23 -7 Q 12 -4 -14 -6 Z",
                K,
                1.9,
            );
            p.stroke("-14 -12 Q -7 -10 14 -12 M 1 -17 6 -17 4 -14", 1.3, W);
            p.ink("-11 -5 -14 0 -13 4 M -12 -6 -9 -1", 2.);
        }
        8 => {
            p.shape(
                "-12 -8 -13 -25 -6 -24 -4 -27 8 -28 11 -10 Q 21 -11 23 -7 Q -8 -2 -22 -6 -20 -9 Z",
                K,
                1.7,
            );
            p.stroke(
                "-11 -13 Q -1 -11 10 -15 M -8 -21 -7 -17 M 4 -24 2 -20 5 -18",
                1.15,
                W,
            );
            p.ink("16 -8 19 -11 24 -11", 1.65);
        }
        _ => {
            p.shape(
                "-18 -7 -15 -13 Q -11 -24 2 -22 Q 16 -22 15 -10 23 -7 19 -4 -15 -5 Z",
                K,
                1.95,
            );
            p.stroke("-13 -11 Q -6 -13 5 -10 M -4 -18 -9 -15", 1.42, W);
            p.oval(7., -13., 5.5, 5., W, 1.6, K);
            p.dot(7., -13., 2.23, K);
        }
    }
}
pub(crate) fn face(p: &mut Pen, role: u8, jaw: f32, pain: f32, dead: f32) {
    if role == 5 {
        let mut hair = p.pose(-6., -5., 1., 1., -0.13 + 0.18 * jaw + pain * 0.46);
        hair.solid("-5 -4 Q -15 9 -7 27 -3 18 0 27 Q 3 16 6 6 3 -6 Z", K);
        hair.stroke("-6 6 Q -10 14 -6 20 M -3 10 -2 16", 1., W);
    }
    if pain > 0.08 || dead > 0. {
        crate::cast::expression(p, false, pain, 0., 0., dead, (role - 4) as u32, 255);
        p.ink("-11 1 -8 4 M -11 3 -8 1", 1.17);
        if role == 8 {
            p.ink("10 0 9 4 11 5", 1.4);
        }
        return;
    }
    p.shape(
        "-13 -1 C -13 -11 -8 -14 2 -14 Q 14 -13 13 1 C 13 10 9 13 0 13 Q -13 13 -13 -1 Z",
        W,
        2.35,
    );
    p.ink("-11 -3 -8 -1 -11 2 M -11 -1 -9 1", 1.18);
    if jaw>0.6 && jaw<0.74 {
        p.ink("-8 -4 -4 -6 0 -5 M 4 -3 10 -6 M -8 0 -4 2 0 0",2.);
        p.oval(7.,0.,3.28,4.,K,0.,K);p.dot(7.,1.,1.31,W);
        p.ink("-3 8 Q 2 4 8 8 M 7 3 8 6",1.75);
        return
    }
    let hollow = if role == 8 {4.3} else if jaw>0.74 {3.94} else {3.25};
    p.oval(-3.1, 0.6, hollow, hollow * 1.09, K, 0., K);
    p.oval(7.1, -0.1, 2.69, 3.11, K, 0., K);
    if role == 7 {
        p.stroke("-5 -1 -2 2 M -5 2 -2 -1", 0.92, W);
        p.ink("6 -6 3 -4 5 -2", 1.36);
    } else {
        p.dot(-2.2, 0.76, 1.05, W);
    }
    if role == 8 {
        p.ink("-8 -4 -6 -7 -2 -5 M 9 1 9 5", 1.1);
    }
    if role == 6 {
        p.ink("-8 5 -5 8 -6 10 M -8 8 -4 6", 1.38);
    }
    p.dot(if jaw>0.4{8.}else{6.7},if jaw>0.4{-0.5}else{0.6}, 1.15, W);
    p.ink("-6 2 -4 5 M 6 1 7 4", 1.15);
    if jaw > 0.74 {
        p.ink("-8 -5 -1 -3 M 4 -3 10 -6", 1.8);
    } else if jaw < 0.36 {
        p.ink(
            match role {
                5 => "-3 6 2 8 9 5",
                6 => "-4 8 3 6 6 8",
                7 => "-2 8 3 8 6 5",
                8 => "-3 7 Q 1 5 8 8",
                _ => "-4 7 4 6 8 8",
            },
            1.87,
        );
        return;
    } else if role == 6 || role == 8 {
        p.oval(3., 7.6, if role == 8 { 4.6 } else { 2.9 }, 2.36, K, 0., K);
        return;
    }
    let mut mouth = p.pose(2.8, 7., 1., if jaw > 0.74 { 1.53 } else { 0.87 }, -0.09);
    mouth.solid("-6 1 Q -4 -4 6 -1 5 5 Q 0 6 -4 4 Z", K);
    mouth.stroke("-2 0 -2 1 M 2 -1 2 1 M 1 5 1 4", 1.18, W);
}
pub fn down(p: &mut Pen, role: u8, t: f32) {
    face(p, role, 0.68, (1. - t * 3.6).max(0.), (t * 3.5).min(1.))
}
pub fn hat_lift(hit: f32) -> f32 {
    (std::f32::consts::PI * smooth(0., 0.92, 1. - hit))
        .sin()
        .max(0.)
}
pub fn draw(p: &mut Pen, e: &Enemy, t: f32) {
    pose(e, t).paint(p, e.p + BOOTS, None, 0.);
}
pub fn pose(e: &Enemy, t: f32) -> crate::tread::Figure {
    let right = e.side;
    let role = e.outlaw;
    let part = CAST[(role - FIRST) as usize];
    let v = e.dir.1;
    let front = e.dir.0.abs();
    let cycle = e.cycle;
    let lean = e.soles.swing_arm * right * 0.68 + 0.22 * (cycle * 0.44).sin() + e.soles.lean * 0.29;
    let drag = 0.5 + 0.4 * e.soles.swing_arm + 0.1 * cycle.sin();
    let jab = crate::fall::bump(e.flare, 0., 0.032, 0.104);
    let stagger = (crate::fall::bump(1. - e.hit, -0.04, 0.18, 0.85) + 0.16 * jab).min(1.13);
    let strike = if e.dash > 0. {
        1. - e.dash / part.action
    } else {
        0.
    };
    let swipe = crate::fall::bump(strike, if role == 7 { 0.35 } else { 0. }, part.strike, 0.97);
    let stutter = if role == 7 {
        crate::fall::bump(strike, 0., 0.18, 0.4)
    } else {
        0.
    };
    let bow = smooth(0., 0.95, e.aim())
        + if e.dash > 0. {
            1. - smooth(0., part.strike, strike)
        } else {
            0.
        };
    let recoil = crate::fall::bump(strike, part.strike, 0.8, 1.);
    let sway = match role {
        5 => -2.8,
        6 => 4.,
        7 => -1.,
        8 => 8.,
        _ => 0.,
    };
    let collapse = e.wounds() as f32 * 2.4;
    let fold = drag * (1.1 + part.limp * 3. * e.step)
        + e.soles.dip
        + 1.2
        + collapse
        + 4. * stutter
        + sway * 0.4
        + recoil * 3.
        - if role == 6 { bow * 5. } else { 0. };
    let hip = (-2. + lean * 2.3, -43. + fold);
    let thorax = (
        hip.0 + (11. + sway + lean * 2.) * (0.46 + front * 0.54) - 10. * bow
            + front * (13. * swipe + 7. * stutter)
            - 14. * stagger,
        hip.1 - 28. + fold * 0.32 + swipe * (6. + sway + v * 7.) - stagger * 2. + sway * 0.6,
    );
    let mut a = crate::tread::Figure::stance(e, t, right, hip, thorax);
    for side in [-1., 1.] {
        // The far arm carries the reach. The near elbow catches up
        // a little later, then drops under the shoulders on impact.
        let sway = (cycle + 0.77 * side).cos() * 0.48 + lean * side * 0.85;
        // Keep the wrists outside the face from front and rear. A step
        // stretches the reach while the injured shoulder lags behind.
        let open = side * (0.135 + 1.03 * v.abs().powi(2) + 0.12 * bow);
        let shove = front * 0.94 + 0.09;
        let height = 9. * v - 3. - 4. * bow + 1.7 * sway + stagger * 22.;
        let mut elbow = V(
            shove * 19. + open * 13. - bow * 4. + swipe * 5.,
            height * 0.35 + side * 5. + 6. + 1.5 * sway,
        );
        let mut wrist = V(
            shove * (39. + swipe * 7.) + open * 24. - stagger * 8.,
            height + side * 8. + 2.4 * sway - swipe * 4.,
        );
        let late = crate::fall::bump(strike, part.strike * 0.57, part.strike + 0.11, 1.);
        let hand = if side < 0. { swipe } else { late };
        match role {
            5 => {
                wrist.0 += side * (10. * bow - 7. * hand);
                wrist.1 -= 9. * hand + side * 4. * lean;
            }
            6 => {
                elbow.1 -= bow * 10.;
                wrist.1 -= bow * 19. - hand * 18.;
                wrist.0 -= 13. * bow;
            }
            7 => {
                wrist.0 += side * (13. * stutter - 10. * hand);
                wrist.1 += side * (9. * lean - 6. * hand) + 7. * stutter;
                elbow.1 += 6. * stutter - 8. * hand;
            }
            8 => {
                let swing = if side > 0. { 1. } else { -0.65 };
                wrist.0 += swing * (16. * bow - 23. * late);
                elbow.0 += swing * (8. * bow - 13. * late);
                wrist.1 += swing * (14. * lean + 18. * bow - 14. * hand) + 6.;
                elbow.1 += swing * (5. * lean + 8. * bow);
            }
            _ => {
                wrist.1 += 7. * late;
                wrist.0 += 6. * hand;
            }
        }
        // In profile the far elbow must clear the chin. As the body
        // turns towards us the wrists spread apart instead.
        if side < 0. {
            elbow.0 = elbow.0.max(front * 21.5 - (1. - front) * 26.);
            wrist.0 = wrist.0.max(front * 36. - (1. - front) * 51.);
        }
        elbow.1 += 5. * stagger;
        wrist.1 += 5. * recoil;
        // Two bone lengths constrain the reach, including the smear pose.
        let joint = elbow;
        elbow = elbow * (24. / elbow.len().max(24.));
        let forearm = wrist - joint;
        wrist = elbow + forearm * (30. / forearm.len().max(30.));
        a.arm((side > 0.) as usize, elbow, wrist);
    }
    let neck = (
        6. - stagger * 14. + 4. * swipe + 1.6 * e.soles.lean,
        -13. - stagger * 8. + lean + e.soles.dip * 0.32,
    );
    let tilt = 0.19 + 0.11 * lean - 0.78 * stagger - 0.33 * bow
        + 0.13 * recoil
        + 0.24 * stutter
        + if role == 8 {
            (cycle - 0.37).sin() * 0.24
        } else {
            0.
        };
    a.look(
        neck,
        tilt,
        hat_lift(e.hit),
        0.22 + bow + swipe + 0.23 * drag,
    );
    a.jaw = if e.wind > 0. || e.dash > 0. {
        0.95
    } else {
        let beat=((t*1.21+rnd(e.id)*6.) as usize+role as usize)%6;
        if e.hp<e.max*0.54{[0.84,0.36,0.23,0.83,0.58,0.26][beat]}
        else{[0.14,0.45,0.27,0.67,0.19,0.26][beat]}
    };
    a
}

// Loop a complete tell and recovery on the same joints used in play.
pub fn study(p: &mut Pen, e: &mut Enemy, t: f32) {
    let person = e.outlaw < FIRST;
    let mut part = CAST[e.outlaw.saturating_sub(FIRST) as usize];
    if person {
        part.prepare = [0.64, 0.85, 1.12][e.outlaw as usize - 1];
        part.action = 0.26;
        part.speed = 86.;
    }
    let phase = t.rem_euclid(3.7);
    let start = 1.1 + part.prepare;
    e.p = ZERO - BOOTS;
    e.dir = V(0.957, 0.29);
    e.side = 1.;
    // Project the walking pose onto the spot on the guide page.

    e.charge = part.prepare;
    e.wind = if phase >= 1.1 {
        (start - phase).max(0.)
    } else {
        0.
    };
    e.dash = if phase >= start {
        (start + part.action - phase).max(0.)
    } else {
        0.
    };
    let u = (phase - start - part.action - 0.19) / 0.42;
    e.hit = if (0.0..1.).contains(&u) { 1. - u } else { 0. };
    e.cycle = std::f32::consts::TAU * (phase / 3.7 + smooth(0., 1.1, phase));
    e.step = 0.88 * (1. - smooth(0.73, 1.2, phase) + smooth(3.2, 3.7, phase));
    // Use the same steps as the battlefield while the book follows the subject.
    // A guide page may update at 15 Hz, 30 Hz, or on every tap. Advance
    // fixed ticks on its own preview actor so the pose is independent of redraws.
    let track = |time: f32| {
        V(
            time.min(1.1) * part.speed * 1.25 + smooth(3.2, 3.7, time) * 59.,
            0.,
        )
    };
    if phase < e.travel || e.travel == 0. {
        e.soles = Default::default();
        e.soles.advance(ZERO, STEP, e.outlaw, e.id, e.dir);
        e.travel = 0.;
    }
    let target = (phase / STEP).floor() as u32;
    let sample_from = (e.travel / STEP).round() as u32;
    for sample in (sample_from + 1)..=target {
        e.travel = sample as f32 * STEP;
        e.soles
            .advance(track(e.travel), STEP, e.outlaw, e.id, e.dir);
    }
    let origin = track(e.travel);
    let mut actor = *e;
    actor.soles.feet = actor.soles.feet.map(|v| v - origin);
    if person {
        actor.recoil = if phase >= start {
            (1. - (phase - start) / 0.27).max(0.)
        } else {
            0.
        };
        actor.hit = 0.;
        actor.dir = V(0.98, -0.21);
        crate::posse::draw(p, &actor, &crate::tread::Figure::live(&actor, t));
    } else {
        draw(p, &actor, t)
    }
}

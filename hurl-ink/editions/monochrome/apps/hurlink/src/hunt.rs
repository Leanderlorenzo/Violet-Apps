// Creature locomotion, takeoff, contact and recovery. All paths and
// all four foot plants are evaluated at the fixed physics rate.
use super::*;

#[derive(Clone, Copy, Default)]
pub struct Paw {
    pub at: V,
    pub up: f32,
    pub weight: f32,
    anchor: V,
    planted: bool,
}
impl Player {
    fn plant(&mut self) {
        for (j, paw) in self.paws.iter_mut().enumerate() {
            let front = j < 2;
            let side = if j % 2 == 0 { -1. } else { 1. };
            let lead = if side < 0. { 0. } else { 0.31 };
            // The heel pushes before the matching hand reaches out.
            let phase = (self.stride / std::f32::consts::TAU - lead
                + if front { 0. } else { 0.26 })
            .rem_euclid(1.);
            let duty = if front { 0.286 } else { 0.237 };
            let stride = if front { self.face } else { self.hips };
            let base = self.p
                + stride * if front { 11.8 } else { -16.4 }
                + stride.perp() * (side * if front { 15.2 } else { 7.0 });
            let reach = STRIDE_BEAST * duty;
            let landing = base + stride * (reach * 0.50);
            if paw.weight < 0.001 {
                paw.anchor = base + stride * ((0.50 - phase.min(duty) / duty) * reach);
                paw.at = paw.anchor;
            }
            let on = phase < duty;
            if on && !paw.planted {
                paw.anchor = landing;
            }
            let u = ((phase - duty) / (1. - duty)).clamp(0., 1.);
            let rise = (std::f32::consts::PI * u).sin().max(0.);
            // Stay pinned on the ground. Swing around the ribs on the
            // return and limit reach on an abrupt reversal.
            let offset = if on {
                paw.anchor - base
            } else {
                stride * ((ease(u) - 0.5) * reach)
                    + stride.perp() * (side * rise * if front { 3.3 } else { 2.1 })
            };
            let goal = base + offset.clamp(reach * 0.59);
            paw.at += (goal - paw.at).clamp(4.1);
            paw.planted = on;
            paw.up = rise;
            paw.weight += (ease(self.pace * 1.6) - paw.weight) * 0.23;
        }
    }
    fn gather(&mut self) {
        self.pace *= 0.88;
        for paw in &mut self.paws {
            paw.weight *= 0.77;
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Attack {
    #[default]
    Catch,
    Drive,
    Pass,
    Hook,
    Bank,
}

impl Attack {
    fn contacts(self) -> &'static [f32] {
        match self {
            Self::Catch => &[0.098, 0.249, 0.506],
            Self::Drive => &[0., 0.296],
            Self::Pass => &[0.011, 0.175, 0.347],
            Self::Hook => &[0.024, 0.228],
            Self::Bank => &[0., 0.186, 0.426],
        }
    }
    fn low(self) -> bool {
        matches!(self, Self::Pass | Self::Hook | Self::Drive)
    }
}

#[derive(Clone, Copy, Default)]
pub struct Rebound {
    pub plant: V,
    pub normal: V,
    pub touch: f32,
}
#[path = "traverse.rs"]
mod traverse;
use traverse::Bound;

pub const LOAD: f32 = 0.152;
const BRACE: f32 = 0.10;

#[derive(Clone, Copy, Default)]
pub struct Leap {
    pub bound: Option<Bound>,
    pub wall: Option<Rebound>,
    pub brace: f32,
    pub grip: f32,
    pub reach: f32,
    pub landed: bool,
    pub launch: V,
    pub hop: bool,
    pub travel: f32,
    pub victim: Option<usize>,
    pub start: V,
    pub facing: V,
    pub timer: f32,
    pub duration: f32,
    pub lift: f32,
    pub curl: f32,
    pub slice: f32,
    pub hand: f32,
    pub contact: u8,
    pub attack: Attack,
    pub paired: bool,
    pub side: f32,
    pub lean: f32,
    pub crush: f32,
    origin: V,
    heading: V,
    approach: V,
    steer_weight: f32,
    slice_time: f32,
}

impl Leap {
    pub(super) fn lock_time(&self) -> f32 {
        if self.attack.low() {
            (self.duration * 0.43).min(0.095)
        } else {
            LOAD
        }
    }
    fn settle(&mut self) {
        self.slice = (self.slice - STEP / self.slice_time.max(0.11)).max(0.);
        self.crush = (self.crush - STEP * 6.2).max(0.);
        self.lean *= 0.91;
        self.curl = (self.curl - STEP * 7.8).max(0.);
        self.reach = (self.reach - STEP * 8.5).max(0.);
        self.grip = (self.grip - STEP * 7.2).max(0.);
        if self.grip == 0. {
            self.contact = 0;
            self.wall = None;
            self.landed = false;
        }
    }
    fn runup(&self, t: f32, duration: f32, d: V) -> V {
        // Absorb the moving body's speed in the hind legs. Don't
        // reverse a running approach for the anticipation pose.
        let load = self.launch * (duration * 0.81 * t * (1. - 0.5 * t));
        self.start + load - d * (ease(t) * 1.7)
    }
}

// Ease the two short intervals where the paws leave and meet the floor.
// The middle of the flight keeps its horizontal momentum.
fn flight(t: f32) -> f32 {
    t + t * (1. - t) * (t - 0.5) * 1.04
}
fn arc(t: f32) -> f32 {
    4. * t * (1. - t)
}

// A rebound is a real two-leg path. Test the whole body along both
// segments before committing, keeping the landing on the visible side.
fn bank_path(w: &World, from: V, guard: &Guard, tap: Option<V>) -> Option<Rebound> {
    let toward = guard.p - from;
    let dist = toward.len();
    if dist < 48. || dist > 158. || !w.clear(from, guard.p) {
        return None;
    }
    let dest = w.resolve(guard.p - toward.unit() * 16., 14.);
    let mut best = None;
    let mut cost = f32::MAX;
    let midpoint = from.to(guard.p, 0.44);
    let open = |a: V, b: V| {
        w.clear(a, b)
            && (1..=12).all(|i| {
                let v = a.to(b, i as f32 / 12.);
                (w.resolve(v, 13.8) - v).len2() < 0.16
            })
    };
    for wall in &w.walls {
        if wall.hi.x < midpoint.x - 96.
            || wall.lo.x > midpoint.x + 96.
            || wall.hi.y < midpoint.y - 96.
            || wall.lo.y > midpoint.y + 96.
        {
            continue;
        }
        for (index, &normal) in wall.normals.iter().enumerate() {
            if toward.unit().dot(normal).abs() > 0.66 {
                continue;
            }
            let a = wall.points[index];
            let b = wall.points[(index + 1) % wall.points.len()];
            let half = (b - a).len() * 0.5;
            if half < 17. {
                continue;
            }
            let along = (b - a).unit();
            let edge = near_seg(midpoint, a + along * 14., b - along * 14.);
            let plant = edge + normal * 18.0;
            let first = plant - from;
            let out = dest - plant;
            let height = (midpoint - edge).dot(normal);
            if !(25.0..=88.).contains(&height)
                || first.dot(normal) > -6.
                || out.dot(normal) < 11.
                || first.len() > 103.
                || out.len() > 140.
                || first.len() < 22.
                || out.len() < 22.
                || first.dot(toward) < 0.
                || out.dot(toward) < 0.
            {
                continue;
            }
            let score = if let Some(point) = tap {
                let d = (point - edge).len();
                if d > 60. || (point - edge).dot(normal) > 5. {
                    continue;
                }
                d
            } else {
                if height < 33. || first.len() + out.len() > dist + 72. {
                    continue;
                }
                (height - 51.).abs() + 0.18 * (first.len() + out.len())
            };
            if score < cost && open(from, plant) && open(plant, dest) {
                best = Some(Rebound {
                    plant,
                    normal,
                    touch: LOAD + 0.144 + first.len() * 0.00122,
                });
                cost = score;
            }
        }
    }
    best
}
impl Game {
    pub fn wall_attack(&self, tap: V) -> Option<(usize, Rebound)> {
        let p = &self.player;
        if !p.beast
            || p.leap.hop
            || p.leap.victim.is_some()
            || (tap - p.p).len() > 170.
            || !self
                .world
                .walls
                .iter()
                .any(|wall| wall.push(tap, 4.).len2() > 0.)
        {
            return None;
        }
        self.guards
            .iter()
            .enumerate()
            .filter(|(_, b)| b.state == State::Patrol)
            .filter_map(|(k, b)| bank_path(&self.world, p.p, b, Some(tap)).map(|r| (k, r)))
            .min_by_key(|(k, r)| {
                ((tap - r.plant).len() + 0.27 * (p.p - self.guards[*k].p).len()) as i32
            })
    }

    pub(super) fn hunt(&mut self, i: Input) {
        if self.traverse(i) {
            return;
        }
        let p = &mut self.player;
        let mut a = p.leap;
        let steer = if i.aim.len2() > 0.01 {
            i.aim.unit()
        } else {
            i.walk.unit()
        };
        if a.hop {
            a.timer += STEP;
            let load = 0.105;
            let u = (a.timer / load).min(1.);
            let t = ((a.timer - load) / (a.duration - load)).clamp(0., 1.);
            a.curl = ease(u) * (1. - ease(t * 4.)) + 0.46 * ease((t - 0.84) * 6.25);
            a.lift = 0.76 * arc(t);
            a.reach = ease(t * 3.3) * (1. - ease((t - 0.5) * 2.)) * 0.72;
            let dest = a
                .runup(u, load, a.facing)
                .to(a.start + a.facing * a.travel, flight(t));
            let next = self.world.resolve(dest, 15.);
            if self.world.clear(p.p, next) && (p.p - next).len() < 5. {
                p.vel = (next - p.p) * (1. / STEP);
                p.p = next;
            }
            p.face = p.face.turn(a.facing, 12. * STEP);
            p.hips = p.hips.turn(p.face, 8. * STEP);
            p.gather();
            if a.timer >= 0.066 && a.timer - STEP < 0.066 {
                self.audio.at(Sound::Leap, O, 0.8)
            }
            let left = a.duration - a.timer;
            if left < 0.073 {
                if left + STEP >= 0.073 {
                    self.audio.play(Sound::Slash);
                }
                a.slice_time = 0.203;
                a.slice = (0.64 + left / a.slice_time).min(1.);
            }
            if t >= 1. {
                self.audio.at(Sound::Land, O, 0.64);
                self.cam.punch(a.facing, 0.068);
                p.cooldown = 0.116;
                p.vel = a.facing * 74.;
                a.hop = false;
                p.leap = a;
                if let (_, Some(id)) = self.world.ray(p.p, p.face, 46.) {
                    self.ignite(id)
                }
            } else {
                p.leap = a;
            }
            return;
        }
        if let Some(k) = a.victim {
            let b = self.guards[k];
            // A deliberate reverse before the push-off cancels the
            // approach. Lifting a finger after a tap does not cancel.
            if !a.landed
                && a.timer < a.lock_time()
                && i.walk.len2() > 0.36
                && steer.dot(a.approach) < -0.5
            {
                p.vel = p.vel.clamp(80.);
                p.desired = steer;
                a.victim = None;
                a.wall = None;
                a.hop = false;
                a.lift = 0.;
                a.brace = 0.;
                p.leap = a;
                p.cooldown = 0.15;
                return;
            }
            // Crossfire sometimes removes the target. Finish an airborne
            // arc and settle onto the floor instead of snapping down.
            if b.state == State::Gone && (a.landed || a.timer + STEP >= a.duration) {
                if !a.landed && a.lift > 0. {
                    self.audio.at(Sound::Land, O, 0.61);
                    self.cam.punch(a.facing, 0.057);
                }
                p.vel = p.vel.clamp(112.);
                a.victim = None;
                a.lift = 0.;
                a.curl = 0.34;
                a.brace = 0.;
                p.leap = a;
                p.previous_attack = Some(a.attack);
                if a.wall.is_some() {
                    p.bank_rest = 4.8;
                    p.can_bank = false;
                }
                p.cooldown = 0.11;
                return;
            }
            a.timer += STEP;
            let since = a.timer - a.duration;
            let old = p.p;
            let kind = a.attack;
            let beats = kind.contacts();
            let beat = a.contact as usize;
            let last = beat + 1 == beats.len();
            let until = beats[beat] - since;
            let launch = a.wall.map_or(a.facing, |w| (w.plant - a.start).unit());
            let begin = a.wall.map_or(LOAD, |w| w.touch + BRACE);
            let d = a.facing;
            let n = d.perp() * a.side;
            // Close on the shoulder actually visible from this side.
            // Never turn the creature around just to share a guard's pose.
            let shoulder = match kind {
                Attack::Pass => -d * 13. + n * 14.,
                Attack::Drive => -d * 17. + n * 3.,
                Attack::Hook => -d * 18.,
                Attack::Bank => -d * 15. + n * 3.,
                Attack::Catch => -d * 15. + n * 2.5,
            };
            let end = self.world.resolve(b.p + shoulder, 14.);
            let next;
            let mut look = d;
            a.brace = 0.;
            a.reach = 0.;
            a.lift = 0.;
            a.curl = 0.;
            a.lean = 0.;
            a.crush = 0.;
            a.slice = (a.slice - STEP / a.slice_time.max(0.11)).max(0.);
            if since < 0. && kind.low() {
                let t = (a.timer / a.duration).min(1.);
                let curve = match kind {
                    Attack::Drive => t * (0.62 + 0.38 * t),
                    Attack::Pass => flight(t),
                    _ => ease(t),
                };
                let bend = if kind == Attack::Pass { 8. } else { 1.8 };
                next = a.start.to(end, curve) + n * (bend * arc(t));
                a.lean = a.side * arc(t);
                a.grip = ease((t - 0.74) / 0.26);
                match kind {
                    Attack::Drive => {
                        a.curl = 0.68 * arc(t);
                        a.reach = 0.65 * ease(t * t * 1.26);
                        a.lift = 0.16 * arc(t);
                    }
                    Attack::Pass => {
                        look = d.rot(V::dir(a.side * (0.23 - 0.83 * ease(t))));
                        a.reach = 0.45 * arc(t);
                        a.curl = 0.31 * arc(t);
                    }
                    _ => a.curl = 0.42 * arc(t),
                }
                if a.timer >= 0.036 && a.timer - STEP < 0.036 && kind != Attack::Hook {
                    self.audio.at(Sound::Bound, O, 1.16)
                }
            } else if a.timer < LOAD && !kind.low() {
                let u = a.timer / LOAD;
                look = launch;
                a.curl = ease(u);
                next = a.runup(u, LOAD, launch);
            } else if let Some(w) = a.wall.filter(|_| a.timer < begin) {
                let u = ((a.timer - LOAD) / (w.touch - LOAD)).clamp(0., 1.);
                let planted = ease((a.timer - w.touch) / BRACE);
                a.curl = 1. - ease(u * 3.) + 0.41 * planted;
                a.brace = ease((u - 0.60) * 2.5);
                a.lift = 0.39 * u + 0.31 * arc(u) - 0.075 * planted;
                a.reach = ease(u * 2.8) * (1. - ease((u - 0.75) * 4.));
                next = a.runup(1., LOAD, launch).to(w.plant, flight(u));
                if a.timer >= w.touch && a.timer - STEP < w.touch {
                    self.audio.at(Sound::Bound, -w.normal * 120., 1.16);
                    self.audio.at(Sound::Stone, -w.normal * 80., 0.52);
                    self.cam.punch(-w.normal, 0.067);
                }
                look = launch.turn(d, 3.14 * ease((u - 0.72) * 1.9 + planted * 0.55));
            } else if since < 0. {
                let t = ((a.timer - begin) / (a.duration - begin)).clamp(0., 1.);
                let rise = if a.wall.is_some() { 0.315 } else { 0. };
                a.lift = (arc(t) + rise * (1. - t) * (1. - t)).min(1.);
                a.brace = if a.wall.is_some() {
                    1. - ease(t * 3.8)
                } else {
                    0.
                };
                a.curl = if a.wall.is_some() { 0.41 } else { 1. } * (1. - ease(t * 4.5));
                a.reach = ease(t * 3.6) * (1. - ease((t - 0.56) / 0.44));
                a.lean = a.side * arc(t) * 0.44;
                let start = a.wall.map_or(a.runup(1., LOAD, launch), |w| w.plant);
                next = start.to(end, flight(t)) + n * (2.4 * arc(t));
                a.grip = ease((t - 0.68) / 0.32);
            } else {
                if !a.landed {
                    if (old - b.p).len() > 38. || !self.world.clear(old, b.p) {
                        p.leap = Leap::default();
                        p.vel = O;
                        p.cooldown = 0.16;
                        return;
                    }
                    a.landed = true;
                    a.origin = b.p;
                    a.heading = b.face;
                    if kind != Attack::Pass && kind != Attack::Hook {
                        self.audio.at(
                            Sound::Land,
                            O,
                            if kind == Attack::Drive { 1.18 } else { 0.91 },
                        );
                    }
                    self.cam.punch(
                        d,
                        match kind {
                            Attack::Drive | Attack::Bank => 0.185,
                            Attack::Pass | Attack::Hook => 0.05,
                            _ => 0.105,
                        },
                    );
                    p.inv = p.inv.max(beats[beats.len() - 1] + 0.125);
                }
                let progress = ease(since / beats[beats.len() - 1]);
                let settle = ease(since / 0.102);
                let crush = ease(since / 0.047) * (1. - ease((since - 0.047) / 0.09));
                a.grip = 1.;
                a.crush = crush;
                a.curl = crush * 0.48;
                let u = progress;
                // Move both bodies at contact. A running check carries
                // the guard into the skid. A flanking rake moves past him.
                let (carry, offset, twist) = match kind {
                    Attack::Drive => {
                        let slide = 1. - (1. - u.sqrt()).powi(3);
                        a.lean = a.side * (1. - u) * 0.71;
                        a.reach = (1. - settle) * 0.65;
                        (d * 32. * slide + n * 5. * u, -n * 6. * u, 0.84 * slide)
                    }
                    Attack::Pass => {
                        a.lean = -a.side * (0.51 + arc(u) * 0.45);
                        look = d.rot(V::dir(-a.side * (0.6 + 0.93 * ease(u * 1.6) - 0.54 * u)));
                        (-n * 6. * u, d * (28. * u) + n * (5. * arc(u)), 0.72 * u)
                    }
                    Attack::Hook => {
                        a.lean = a.side * (1. - 2. * u);
                        look = d.rot(V::dir(a.side * (0.32 - 0.64 * u)));
                        (n * 8. * u, -n * 5. * arc(u) - d * 4. * u, -0.88 * u)
                    }
                    Attack::Bank => {
                        a.lean = -a.side * arc(u);
                        (d * (13. * settle) - n * 6. * u, n * 4. * arc(u), -0.94 * u)
                    }
                    Attack::Catch => {
                        a.lean = a.side * (0.5 * settle - 0.75 * u);
                        (
                            d * 8. * settle + n * 3. * u,
                            n * (3. * arc(u)),
                            0.57 * settle - 0.9 * u,
                        )
                    }
                };
                // Bend a planted finish into the next drag. The enemy
                // follows the turn, and both bodies still collide with stone.
                let guide = if steer.len2() > 0.1 {
                    (d.perp().dot(steer) - d.perp().dot(a.approach)).clamp(-1., 1.)
                } else {
                    0.
                };
                a.steer_weight += (guide - a.steer_weight) * 0.125;
                let turn = a.steer_weight * ease(since / 0.17);
                let drag = d.perp() * (turn * if kind == Attack::Pass { 4. } else { 12. });
                look = look.rot(V::dir(turn * 0.43));
                a.lean += turn * 0.41;
                let g = &mut self.guards[k];
                let moved = self.world.resolve(a.origin + carry + drag, 11.);
                if self.world.clear(g.p, moved) && (moved - g.p).len() < 7. {
                    g.p = moved;
                }
                g.face = a.heading.rot(V::dir(twist * a.side + turn * 0.49));
                let pull = (a.slice * std::f32::consts::PI).sin();
                next = g.p
                    + shoulder
                    + offset
                    + d * (3.6 * crush + 2.9 * pull)
                    + d.perp() * (pull * a.hand * 1.45);
            }
            if !kind.low() && a.timer >= LOAD - 0.047 && a.timer - STEP < LOAD - 0.047 {
                self.audio.play(Sound::Leap);
            }
            if a.wall.is_some() && a.timer >= begin - 0.035 && a.timer - STEP < begin - 0.035 {
                self.audio.at(Sound::Leap, O, 0.82);
            }
            let span = match kind {
                Attack::Pass => 0.147,
                Attack::Drive => 0.24,
                Attack::Hook => 0.18,
                Attack::Catch if beat == 0 => 0.146,
                _ => {
                    if last {
                        0.222
                    } else {
                        0.171
                    }
                }
            };
            let wind = span * 0.36;
            if until < wind {
                a.hand = if beat == 1 { -a.side } else { a.side };
                a.paired = (kind == Attack::Drive && last) || (kind == Attack::Bank && beat == 0);
                a.slice_time = span;
                if until + STEP >= wind && !(kind == Attack::Drive && beat == 0) {
                    self.audio.at(
                        Sound::Slash,
                        d.perp() * a.hand * 56.,
                        if last { 1.08 } else { 0.82 },
                    );
                }
                if kind != Attack::Drive || last {
                    a.slice = (0.64 + until / span).clamp(0., 1.);
                }
            }
            let resolved = self.world.resolve(next, 14.);
            if (resolved - old).len() > 6.5 || !self.world.clear(old, resolved) {
                p.leap = Leap::default();
                p.cooldown = 0.124;
                p.vel = O;
                return;
            }
            p.p = resolved;
            p.vel = (resolved - old) * (1. / STEP);
            p.face = p.face.turn(look, STEP * 12.5);
            p.hips = p.hips.turn(p.face, STEP * 7.6);
            if kind.low() && !a.landed {
                let distance = (resolved - old).len();
                p.stride += distance * std::f32::consts::TAU / STRIDE_BEAST;
                p.pace += ((distance / (STEP * p.speed())).min(1.) - p.pace) * 0.19;
                p.plant();
            } else {
                p.gather();
            }
            if until <= 0. {
                if (b.p - resolved).len() > 38. || !self.world.clear(resolved, b.p) {
                    p.leap = Leap::default();
                    p.cooldown = 0.12;
                    p.vel = p.vel.clamp(94.);
                    return;
                }
                a.contact += 1;
                let blow = match kind {
                    Attack::Drive if !last => d,
                    Attack::Drive => (d - n * 0.39).unit(),
                    Attack::Pass => (d * 0.67 - n).unit(),
                    Attack::Hook if last => n,
                    Attack::Bank if beat == 0 => d,
                    _ => (p.face - p.face.perp() * a.hand * 0.91).unit(),
                };
                let blow = if last {
                    blow.rot(V::dir(a.steer_weight * 0.52))
                } else {
                    blow
                };
                if last || b.wounds >= 2 {
                    a.victim = None;
                    let exit = if steer.len2() > 0.1 { steer } else { d };
                    p.vel = exit
                        * match kind {
                            Attack::Pass => 147.,
                            Attack::Drive => 103.,
                            Attack::Hook => 45.,
                            _ => 78.,
                        };
                    p.cooldown = if kind.low() { 0.126 } else { 0.146 };
                    p.inv = p.inv.max(0.18);
                    p.desired = exit;
                    p.can_bank = a.wall.is_none();
                    p.previous_attack = Some(kind);
                    p.lead = -a.side;
                    if a.wall.is_some() {
                        p.bank_rest = 4.8;
                    }
                    // The paired finish and the close hook deliver the
                    // remaining two points of damage in a single contact.
                    if last && beats.len() == 2 && b.wounds == 1 {
                        self.guards[k].wounds = 2;
                    }
                }
                p.leap = a;
                self.wound(k, blow);
                return;
            }
            p.leap = a;
            return;
        }
        a.settle();
        p.leap = a;
        if steer.len2() > 0.1 {
            p.desired = steer
        }
        // The head leads, with the chest and pelvis following the turn.
        let forward = if p.vel.len() > 49. && i.aim.len2() < 0.1 {
            p.desired.turn(p.vel.unit(), 0.35)
        } else {
            p.desired
        };
        p.face = p.face.turn(forward, STEP * 10.8);
        p.plant();
        if p.cooldown > 0. {
            return;
        }
        let manual = self.buffer > 0.;
        let mut victim = None;
        let mut best = f32::MAX;
        for (k, b) in self.guards.iter().enumerate() {
            if b.state == State::Gone {
                continue;
            }
            let q = b.p - p.p;
            let dist = q.len();
            let align = p.desired.dot(q.unit());
            // A drag across a beam should remain a dodge. In particular
            // a nearby guard cannot steal a deliberate turn away from him.
            if dist > if manual { 148. } else { 110. }
                || (dist > 42. && align < if manual { 0.48 } else { 0.625 })
                || (!manual && steer.len2() > 0.1 && align < -0.18)
                || (!manual && steer.len2() < 0.1 && dist > 46.)
            {
                continue;
            }
            let weight = dist + 28. * (1. - align);
            if weight < best && self.world.clear(p.p, b.p) {
                victim = Some(k);
                best = weight;
            }
        }
        if let Some(k) = victim {
            let b = self.guards[k];
            let q = b.p - p.p;
            let direct = q.unit();
            let wall = if p.can_bank && p.bank_rest == 0. && q.len() > 49. {
                bank_path(&self.world, p.p, &b, None)
            } else {
                None
            };
            let from = wall.map_or(p.p, |w| w.plant);
            let distance = (b.p - from).len();
            let d = (b.p - from).unit();
            let cross = direct.perp().dot(p.desired);
            let prev = p.previous_attack;
            let fast = p.vel.len() > 126.;
            let mut kind = if wall.is_some() {
                Attack::Bank
            } else if distance < 58. {
                Attack::Hook
            } else if manual || b.face.dot(d) > 0.45 {
                Attack::Catch
            } else if cross.abs() > 0.28 {
                Attack::Pass
            } else if fast {
                Attack::Drive
            } else {
                Attack::Catch
            };
            if !manual && wall.is_none() && prev == Some(kind) {
                kind = match kind {
                    Attack::Drive => Attack::Pass,
                    Attack::Pass if fast => Attack::Drive,
                    Attack::Catch if distance > 62. => Attack::Pass,
                    Attack::Catch => Attack::Hook,
                    Attack::Hook => Attack::Pass,
                    _ => Attack::Catch,
                };
            }
            let mut side = if cross.abs() > 0.28 {
                cross.signum()
            } else {
                p.lead
            };
            if kind == Attack::Pass {
                // Choose the open flank. Never force a sideways path through
                // a jamb or pinch the creature between a guard and the wall.
                let free = |s: f32| {
                    let edge = b.p + d.perp() * s * 21.;
                    [edge - d * 16., edge, edge + d * 16.].iter().all(|&spot| {
                        self.world.clear(b.p, spot)
                            && self.world.clear(p.p, spot)
                            && (self.world.resolve(spot, 14.) - spot).len2() < 0.25
                    })
                };
                if !free(side) {
                    side = -side;
                }
                if !free(side) {
                    kind = if distance < 50. {
                        Attack::Hook
                    } else if prev == Some(Attack::Drive) {
                        Attack::Catch
                    } else {
                        Attack::Drive
                    };
                }
            }
            let off = wall.map_or(LOAD, |w| w.touch + BRACE);
            let duration = match kind {
                Attack::Pass => 0.10 + 0.00197 * distance,
                Attack::Hook => 0.112,
                Attack::Drive => 0.117 + 0.00192 * distance,
                _ => off + 0.215 + 0.00168 * distance,
            };
            p.leap = Leap {
                victim: Some(k),
                wall,
                start: p.p,
                launch: p.vel.clamp(210.),
                facing: d,
                approach: p.desired,
                attack: kind,
                side,
                duration,
                ..Default::default()
            };
            self.buffer = 0.;
        } else if manual {
            let facing = p.desired;
            let mut distance = 0.;
            for j in 1..=24 {
                let dest = p.p + facing * (j as f32 * 3.5);
                if !self.world.clear(p.p, dest)
                    || (self.world.resolve(dest, 15.) - dest).len() > 0.2
                {
                    break;
                }
                distance = j as f32 * 3.5;
            }
            let hand = if p.leap.hand > 0. { -1. } else { 1. };
            if distance >= 22. {
                p.leap = Leap {
                    hop: true,
                    start: p.p,
                    facing,
                    launch: p.vel.clamp(202.),
                    travel: distance,
                    duration: 0.298 + 0.00154 * distance,
                    hand,
                    ..Default::default()
                };
            } else {
                self.audio.play(Sound::Slash);
                p.leap.slice = 1.;
                p.leap.slice_time = 0.18;
                p.leap.hand = hand;
                p.cooldown = 0.23;
                if let (_, Some(id)) = self.world.ray(p.p, p.face, 50.) {
                    self.ignite(id)
                }
            }
            self.buffer = 0.;
        }
    }
}

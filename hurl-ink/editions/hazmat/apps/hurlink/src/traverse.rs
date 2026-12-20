// One tap chooses one landing. Keep each target in world coordinates so
// a quick sequence doesn't drift with the camera or the landing shake.
use super::*;

const GRIP: f32 = 0.116;
const HOLD: f32 = 0.59;
const HEIGHT: f32 = 0.335;

#[derive(Clone, Copy, Default)]
pub struct Bound {
    from: Option<Rebound>,
    to: Option<Rebound>,
    goal: V,
    guard: Option<usize>,
    load: f32,
    along: V,
}

impl Bound {
    pub(crate) fn look_ahead(self, p: &Player) -> V {
        let a = p.leap;
        // Look back into the room as the last hand meets the wall.
        let away = self.to.map_or(a.facing, |w| w.normal);
        a.facing
            .to(away, ease((a.timer / a.duration - 0.59) * 2.44))
            * 19.
    }
}

fn fits(world: &World, p: V) -> bool {
    (world.resolve(p, 14.85) - p).len2() < 0.01
}
fn corridor(world: &World, start: V, end: V) -> bool {
    let delta = end - start;
    if !world.clear(start, end) {
        return false;
    }
    let n = (delta.len() / 4.).ceil().max(1.) as usize;
    (1..=n).all(|j| fits(world, start + delta * (j as f32 / n as f32)))
}

// Aim at the visible lip, not the pointer's depth inside the black
// masonry. Slide along the edge to clear a bevel, barrel or corner.
fn ledge(world: &World, start: V, tap: V) -> Option<Rebound> {
    let delta = tap - start;
    let d = delta.unit();
    let mut best = None;
    let mut cost = f32::MAX;
    for wall in &world.walls {
        let at = wall.ray(start, d, delta.len() + 4.);
        let inside = wall.push(tap, 1.8).len2() > 0.;
        if !inside && at >= delta.len() + 4. {
            continue;
        }
        let hit = start + d * at;
        for (j, &normal) in wall.normals.iter().enumerate() {
            let a = wall.points[j];
            let b = wall.points[(j + 1) % wall.points.len()];
            if (start - a).dot(normal) < 12. || (tap - a).dot(normal) > 2. {
                continue;
            }
            let edge = b - a;
            if edge.len() < 13. {
                continue;
            }
            let tangent = edge.unit();
            let inset = 10.5f32.min(edge.len() * 0.4);
            let lo = a + tangent * inset;
            let hi = b - tangent * inset;
            let aimed = near_seg(tap, lo, hi);
            for aim in [aimed, near_seg(hit, lo, hi)] {
                for slip in [0., -12., 12., -26., 26., -43., 43., -61., 61.] {
                    let grab = near_seg(aim + tangent * slip, lo, hi);
                    let plant = grab + normal * 17.5;
                    let offset = plant - start;
                    let score = (grab - tap).len()
                        + 0.32 * (grab - aimed).len()
                        + 0.10 * (grab - hit).len()
                        + if inside { 0. } else { 55. };
                    if score >= cost
                        || offset.len() > 485.
                        || (offset.len() > 16. && offset.dot(d) < -2.)
                    {
                        continue;
                    }
                    if corridor(world, start, plant) {
                        best = Some(Rebound {
                            plant,
                            normal,
                            touch: 0.,
                        });
                        cost = score;
                    }
                }
            }
        }
    }
    best
}

// Stop on the near side of any obstacle, including a swinging door.
fn floor_target(world: &World, start: V, goal: V) -> V {
    let delta = (goal - start).clamp(465.);
    let limit = world.ray(start, delta.unit(), delta.len()).0;
    let delta = if limit < delta.len() {
        delta.unit() * (limit - 4.).max(0.)
    } else {
        delta
    };
    let steps = (delta.len() / 3.).ceil().max(1.) as usize;
    let mut p = start;
    for j in 1..=steps {
        let q = start + delta * (j as f32 / steps as f32);
        if !fits(world, q) {
            break;
        }
        p = q;
    }
    p
}

impl Game {
    pub fn on_wall(&self, point: V) -> bool {
        self.world
            .walls
            .iter()
            .any(|w| w.push(point, 1.8).len2() > 0.)
    }
    pub fn can_redirect(&self) -> bool {
        let a = self.player.leap;
        self.jump_taps
            .back()
            .is_some_and(|&point| self.on_wall(point))
            || a.bound.is_some_and(|path| path.to.is_some())
            || (a.victim.is_some() && a.wall.is_some_and(|w| a.timer < w.touch + BRACE))
    }
    pub fn queue_jump(&mut self, dest: V) {
        // Preserve the next two footfalls. Farther ahead the latest tap
        // wins, so a flurry of input can't take the player away for long.
        if self.jump_taps.len() >= 3 {
            self.jump_taps.pop_back();
        }
        self.jump_taps.push_back(dest);
    }

    fn launch_bound(
        &mut self,
        from: Option<Rebound>,
        to: Option<Rebound>,
        goal: V,
        guard: Option<usize>,
    ) {
        let p = &mut self.player;
        let delta = goal - p.p;
        let travel = delta.len();
        let facing = if travel > 0.1 {
            delta.unit()
        } else {
            to.map_or(p.face, |w| -w.normal)
        };
        let tangent = to.map_or(facing, |w| {
            let edge = w.normal.perp();
            if edge.dot(facing + p.face * 0.19) < 0. {
                -edge
            } else {
                edge
            }
        });
        let load = if from.is_some() { 0.064 } else { 0.118 };
        let duration = load + 0.188 + travel * 0.00232;
        let to = to.map(|w| Rebound {
            touch: duration,
            ..w
        });
        let path = Bound {
            from,
            to,
            goal,
            guard,
            load,
            along: tangent,
        };
        let (brace, lift, curl) = if from.is_some() {
            (1., HEIGHT, 0.48)
        } else {
            (0., 0., p.leap.curl)
        };
        p.leap = Leap {
            bound: Some(path),
            hop: true,
            wall: from.or(to),
            start: p.p,
            facing,
            launch: p.vel.clamp(202.),
            duration,
            travel,
            brace,
            lift,
            curl,
            ..Leap::default()
        };
        p.desired = facing;
        p.vel = O;
        self.buffer = 0.;
    }

    fn kick_to_guard(&mut self, wall: Rebound, k: usize) -> bool {
        let b = self.guards[k];
        let q = b.p - wall.plant;
        if b.state != State::Patrol
            || q.len() > 185.
            || q.len() < 22.
            || q.dot(wall.normal) < -4.
            || !corridor(&self.world, wall.plant, b.p - q.unit() * 15.)
        {
            return false;
        }
        let p = &mut self.player;
        let direction = q.unit();
        let side = if direction.perp().dot(wall.normal) < 0. {
            -1.
        } else {
            1.
        };
        // Enter the existing wall attack at its planted pose. Both
        // legs share the same contact point and only play their sound once.
        let begin = wall.touch + BRACE;
        p.leap = Leap {
            wall: Some(wall),
            start: wall.plant - p.face * 18.,
            brace: 1.,
            lift: HEIGHT,
            curl: 0.44,
            victim: Some(k),
            timer: begin - 0.044,
            duration: begin + 0.215 + 0.00168 * q.len(),
            facing: direction,
            attack: Attack::Bank,
            side,
            ..Leap::default()
        };
        self.buffer = 0.;
        true
    }

    fn take_target(&mut self, from: Option<Rebound>, tap: V) -> bool {
        let start = self.player.p;
        if self.on_wall(tap) {
            if let Some(grab) = ledge(&self.world, start, tap) {
                if from.is_some_and(|w| (w.plant - grab.plant).len() < 9.) {
                    return false;
                }
                let follow = self
                    .wall_attack(tap)
                    .filter(|(_, w)| {
                        w.normal.dot(grab.normal) > 0.81 && (w.plant - grab.plant).len() < 47.
                    })
                    .map(|(k, _)| k);
                self.launch_bound(from, Some(grab), grab.plant, follow);
                return true;
            }
            return false;
        }
        if let Some(w) = from {
            let target = self
                .guards
                .iter()
                .enumerate()
                .filter(|(_, b)| b.state == State::Patrol && (b.p - tap).len() < 24.)
                .min_by_key(|(_, b)| (b.p - tap).len2() as u32)
                .map(|(k, _)| k);
            if target.is_some_and(|k| self.kick_to_guard(w, k)) {
                return true;
            }
            let floor = floor_target(&self.world, start, tap);
            if (floor - start).len() >= 8. {
                self.launch_bound(from, None, floor, None);
                return true;
            }
        }
        false
    }

    fn push_off(&mut self, w: Rebound, path: Bound, input: Input) {
        let drag = input.walk;
        while let Some(point) = self.jump_taps.pop_front() {
            if self.take_target(Some(w), point) {
                return;
            }
        }
        if drag.len2() < 0.04
            && self.buffer <= 0.
            && path.guard.is_some_and(|k| self.kick_to_guard(w, k))
        {
            return;
        }
        let a = self.player.leap;
        let bounce = a.facing - w.normal * (2. * a.facing.dot(w.normal));
        let out = if drag.len2() > 0.04 {
            drag.unit()
        } else {
            bounce
        };
        let away = (out + w.normal * (0.48 - out.dot(w.normal)).max(0.)).unit();
        let mut dest = floor_target(&self.world, w.plant, w.plant + away * 98.);
        // In a corner, spring down the open side instead of pushing
        // against the neighbouring wall.
        for direction in [
            w.normal,
            (w.normal + path.along * 1.6).unit(),
            (w.normal - path.along * 1.6).unit(),
        ] {
            if (dest - w.plant).len() > 27. {
                break;
            }
            let q = floor_target(&self.world, w.plant, w.plant + direction * 76.);
            if (q - w.plant).len() > (dest - w.plant).len() {
                dest = q;
            }
        }
        self.launch_bound(Some(w), None, dest, None);
    }

    pub(super) fn traverse(&mut self, i: Input) -> bool {
        let mut a = self.player.leap;
        if a.bound.is_none() {
            if self.jump_taps.is_empty() {
                return false;
            }
            if let Some(w) = a
                .wall
                .filter(|w| a.victim.is_some() && a.timer >= w.touch && a.timer < w.touch + BRACE)
            {
                // A new touch can redirect an automatic wall attack too.
                a.victim = None;
                a.wall = Some(w);
                a.duration = w.touch;
                a.hop = true;
                a.bound = Some(Bound {
                    to: Some(w),
                    goal: w.plant,
                    along: w.normal.perp(),
                    ..Bound::default()
                });
            } else {
                if a.hop || a.victim.is_some() {
                    return false;
                }
                while let Some(dest) = self.jump_taps.pop_front() {
                    if self.take_target(None, dest) {
                        return true;
                    }
                }
                return false;
            }
        }
        let path = a.bound.unwrap();
        a.timer += STEP;
        let elapsed = a.timer - a.duration;
        if elapsed >= 0. && a.landed {
            if let Some(w) = path.to {
                let tapped = !self.jump_taps.is_empty();
                let release = if tapped || self.buffer > 0. || i.walk.len2() > 0.04 {
                    GRIP
                } else if path.guard.is_some() {
                    0.36
                } else {
                    HOLD
                };
                if elapsed >= release && (!i.choosing_landing || tapped || elapsed >= HOLD + 0.28) {
                    self.push_off(w, path, i);
                    return true;
                }
                // The eyes and shoulders turn into the room first, while
                // the hind foot stays on the stone until the push.
                let u = elapsed;
                let pose = (path.along + w.normal * (0.50 * ease(u / 0.148) - 0.20)).unit();
                self.player.face = self.player.face.turn(pose, STEP * 6.6);
                self.player.hips = self.player.hips.turn(path.along, STEP * 6.1);
                a.curl = 0.40 + 0.24 * (1. - ease(u / 0.145)) + 0.045 * (u * 11.).sin();
                a.lift = HEIGHT + 0.041 * (1. - ease(u / 0.14));
                a.brace = 1.;
                a.crush = (1. - ease(u / 0.126)) * 0.68;
                self.player.vel = O;
                self.player.leap = a;
                return true;
            }
        }

        let p = &mut self.player;
        let t = ((a.timer - path.load) / (a.duration - path.load)).clamp(0., 1.);
        let load = (a.timer / path.load.max(STEP)).min(1.);
        let old = p.p;
        let mut look = a.facing;
        let mut next;
        if path.from.is_none() {
            next = a.runup(load, path.load, a.facing).to(path.goal, flight(t));
            a.curl = ease(load) * (1. - ease(t * 4.1));
        } else {
            next = a.start.to(path.goal, flight(t));
            a.curl = (0.48 + 0.34 * ease(load)) * (1. - ease(t * 4.));
        }
        if a.timer >= path.load - 0.042 && a.timer - STEP < path.load - 0.042 {
            self.audio.at(
                Sound::Leap,
                O,
                if path.from.is_some() { 0.97 } else { 0.84 },
            );
        }
        let rise = if path.from.is_some() { HEIGHT } else { 0. };
        let high = if path.to.is_some() {
            HEIGHT + 0.041
        } else {
            0.
        };
        a.lift = rise * (1. - t) + high * t + arc(t) * (0.53 + (a.travel / 380.).min(0.21));
        let departing = if path.from.is_some() {
            1. - ease(t * 4.2)
        } else {
            0.
        };
        let arriving = if path.to.is_some() {
            ease((t - 0.62) / 0.38)
        } else {
            0.
        };
        a.brace = departing.max(arriving);
        a.wall = if departing > 0. {
            path.from
        } else {
            path.to.or(path.from)
        };
        a.reach = ease(t * 3.3) * (1. - ease((t - 0.52) * 2.1));
        a.crush = 0.;
        if let Some(w) = path.to {
            let pose = (path.along - w.normal * 0.20).unit();
            look = look.turn(pose, 3.14 * ease((t - 0.46) / 0.54));
            a.curl += 0.64 * arriving;
        }
        // Recheck each step: a door may have swung since the jump began.
        next = self.world.resolve(next, 15.);
        let step = next - old;
        let blocked =
            step.len() > 5.9 || self.world.ray(old, step.unit(), step.len()).0 < step.len();
        if blocked {
            next = old;
        }
        p.p = next;
        p.vel = (next - old) * (1. / STEP);
        p.face = p.face.turn(look, STEP * 11.8);
        p.hips = p.hips.turn(p.face, STEP * 8.6);
        p.gather();
        if t >= 1. || blocked {
            p.vel = O;
            a.landed = true;
            if let Some(w) = path.to.filter(|w| !blocked && (w.plant - p.p).len() < 0.5) {
                a.brace = 1.;
                a.wall = Some(w);
                a.crush = 0.68;
                self.audio.at(Sound::Bound, -w.normal * 120., 1.23);
                self.audio.at(Sound::Stone, -w.normal * 80., 0.54);
                self.cam.punch(-w.normal, 0.084);
            } else {
                self.audio.at(Sound::Land, O, 0.72);
                self.cam.punch(a.facing, 0.078);
                p.cooldown = 0.137;
                p.can_bank = true;
                p.desired = a.facing;
                a = Leap {
                    curl: 0.51,
                    crush: 0.61,
                    ..Leap::default()
                };
            }
        }
        p.leap = a;
        true
    }
}

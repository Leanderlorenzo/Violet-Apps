use crate::{
    audio::{Sound, Track},
    math::*,
    world::*,
};
pub const CAPACITY: u8 = 9;
pub const REFILL: f32 = 1.06;
const WINDUP: f32 = 0.36;
pub const STEP: f32 = 1. / 120.;
#[derive(Default, Clone, Copy)]
pub struct Input {
    pub walk: V,
    pub aim: V,
    pub trigger: bool,
    pub select: u8,
    pub point: Option<V>,
    // A touch began on the wall or in flight. Wait for a tap or drag
    // decision before taking the automatic rebound.
    pub choosing_landing: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Patrol,
    Gone,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gun {
    Whisper,
    Fan,
    Lance,
}
impl Gun {
    pub fn pick(self, n: u8) -> Gun {
        use Gun::*;
        match n {
            1 => Whisper,
            2 => Fan,
            3 => Lance,
            4 => match self {
                Whisper => Fan,
                Fan => Lance,
                Lance => Whisper,
            },
            _ => self,
        }
    }
    pub fn beam(self) -> (f32, f32, f32) {
        match self {
            Gun::Whisper => (26., 0.435, 335.),
            Gun::Fan => (24., 0.62, 227.),
            Gun::Lance => (27., 0.31, 396.),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Beam {
    pub tip: V,
    pub face: V,
    pub slope: f32,
    pub range: f32,
}
impl Beam {
    pub fn cast(world: &World, p: V, face: V, shape: (f32, f32, f32)) -> Self {
        let (len, slope, range) = shape;
        let travel = (world.ray(p, face, len + 2.).0 - 2.).clamp(0., len);
        Self {
            tip: p + face * travel,
            face,
            slope,
            range: range - travel,
        }
    }
    pub fn apex(self) -> V {
        self.tip - self.face * 8.
    }
    pub fn contains(self, at: V) -> bool {
        let diff = at - self.apex();
        let t = diff.dot(self.face);
        t > 0.
            && diff.len2() < (self.range + 8.).powi(2)
            && diff.dot(self.face.perp()).abs() < t * self.slope + 7.
    }
}
#[derive(Clone, Copy)]
pub struct Guard {
    pub p: V,
    pub face: V,
    pub vel: V,
    pub kind: u8,
    pub routine: Option<Routine>,
    pub state: State,
    pub clock: f32,
    pub stride: f32,
    pub seen: f32,
    pub wait: f32,
    pub locked: V,
    pub committed: bool,
    pub recoil: f32,
    pub salvo: i32,
    pub last: V,
    pub wounds: u8,
    pub stun: f32,
    pub shove: V,
}
impl Guard {
    fn new((p, face, kind): (V, V, u8)) -> Self {
        Self {
            p,
            face,
            kind,
            routine: None,
            vel: O,
            state: State::Patrol,
            clock: 0.,
            stride: p.x,
            seen: 0.,
            wait: 0.,
            locked: face,
            committed: false,
            recoil: 0.,
            salvo: 0,
            last: p,
            wounds: 0,
            stun: 0.,
            shove: O,
        }
    }
}
#[path = "hunt.rs"]
mod hunt;
pub use hunt::{Attack, Leap, Paw};
const STRIDE_BEAST: f32 = 84.;
pub struct Player {
    pub ammo: u8,
    pub reload: f32,
    pub beast: bool,
    pub leap: Leap,
    pub paws: [Paw; 4],
    pub previous_attack: Option<Attack>,
    pub lead: f32,
    pub can_bank: bool,
    pub bank_rest: f32,
    pub recovery: f32,
    pub p: V,
    pub vel: V,
    pub face: V,
    pub hips: V,
    pub stride: f32,
    pub gun: Gun,
    pub recoil: f32,
    pub swap: f32,
    pub cooldown: f32,
    pub focus: f32,
    pub desired: V,
    pub hp: u8,
    pub inv: f32,
    pub trail: f32,
    pub pace: f32,
}
impl Player {
    fn speed(&self) -> f32 {
        if self.beast {
            202.
        } else {
            144.
        }
    }
    pub fn lamp(&self, world: &World) -> Beam {
        let (l, s, r) = self.gun.beam();
        let pull = self.recoil * 2.3
            + 6. * (self.reload / REFILL * std::f32::consts::PI).sin()
            + (self.swap * std::f32::consts::PI).sin() * 9.;
        Beam::cast(world, self.p, self.face, (l - pull, s, r))
    }
}
impl Guard {
    // Offset only the upper body. Feet stay planted as the shoulders
    // compress, twist with the impact, then settle back over the hips.
    pub fn stagger(&self) -> f32 {
        if self.stun <= 0. {
            return 0.;
        }
        let t = (1. - self.stun / 0.116).clamp(0., 1.);
        let snap = (0.4 + 0.6 * ease(t / 0.22)) * (1. - ease((t - 0.18) / 0.82));
        snap * if self.wounds == 1 { 1. } else { 1.24 }
    }
    pub fn warning(&self) -> f32 {
        if self.committed && self.stun <= 0. {
            if self.kind == 0 && self.salvo % 2 == 1 {
                1.
            } else {
                ease((WINDUP - self.wait) / 0.235)
            }
        } else {
            0.
        }
    }
    pub fn lamp(&self, world: &World) -> Beam {
        Beam::cast(
            world,
            self.p,
            self.face,
            (
                27. - self.recoil * 22.,
                if self.kind == 0 {
                    0.42 - 0.342 * self.warning()
                } else {
                    0.55 - 0.292 * self.warning()
                },
                268. + 72. * self.face.x.abs(),
            ),
        )
    }
}
#[derive(Clone, Copy)]
pub struct Trace {
    pub start: V,
    pub end: V,
    pub age: f32,
    pub flash: bool,
}
// A guard's streak has one moving tip. Nothing is decided about its
// destination until it actually crosses an actor or the moving scenery.
#[derive(Clone, Copy)]
pub struct Incoming {
    pub p: V,
    pub d: V,
    pub distance: f32,
    pub shooter: usize,
    pub fan: bool,
}
pub struct Splash {
    pub p: V,
    pub age: f32,
    pub size: f32,
    pub dir: V,
    pub seed: u32,
}
pub struct Fire {
    pub p: V,
    pub age: f32,
    pub seed: u32,
}
pub struct Chip {
    pub p: V,
    pub speed: V,
    pub height: f32,
    pub vz: f32,
    pub r: f32,
    pub color: u8,
    pub spin: f32,
    pub angle: f32,
}
#[derive(Default)]
pub struct Camera {
    pub pos: V,
    pub bias: V,
    pub shock: V,
    pub kick: V,
    pub rumble: f32,
    pub tilt: f32,
    pub twist: f32,
    pub zoom: f32,
    pub jolt: V,
}
impl Camera {
    pub fn at(p: V, stage: u8) -> Self {
        let pos = if stage == 0 {
            v(320., 226.)
        } else {
            v(320., 180.)
        };
        Self {
            pos,
            bias: pos - p,
            ..Self::default()
        }
    }
    fn update(&mut self, p: &Player, aim: V, t: f32, rng: &mut Rng, stage: u8) {
        let look = if aim.len2() > 0.2 {
            aim * 38.
        } else {
            p.face * 15.
        };
        let mut target = (look + p.vel * 0.087).clamp(68.);
        // Follow the path of the jump, not the direction of the shoulders
        // as they twist around to grip a guard. Preserve impact impulses.
        if p.beast {
            target = if let Some(path) = p.leap.bound {
                path.look_ahead(p)
            } else if p.leap.victim.is_some() || p.leap.hop {
                p.leap.facing * 21.
            } else {
                (p.desired * 12. + p.vel * 0.052).clamp(30.)
            };
        }
        // Frame the right-hand junction while the long outside wall
        // borders the first corridor. Release gently as the player turns.
        if stage == 0 && p.p.x < 780. {
            let room = ease((780. - p.p.x) / 150.) * ease((310. - p.p.y) / 105.);
            target.y += (36. - target.y).max(0.) * room;
        }
        if p.beast {
            self.pos = self.pos.to(p.p + target, 1. - (-t * 13.2).exp());
            self.bias = self.pos - p.p;
        } else {
            self.bias = self.bias.to(target, 1. - (-t * 5.8).exp());
            self.pos = p.p + self.bias;
        }
        self.rebound(t, rng);
    }
    fn rebound(&mut self, t: f32, rng: &mut Rng) {
        self.shock += self.kick * t;
        self.kick -= (self.shock * 1330. + self.kick * 28.) * t;
        self.tilt += self.twist * t;
        self.twist -= (self.tilt * 970. + self.twist * 21.) * t;
        self.rumble *= (1. - t * 18.).max(0.);
        self.zoom *= (1. - t * 13.).max(0.);
        self.jolt = rng.dir() * (self.rumble * rng.f());
    }
    fn punch(&mut self, d: V, power: f32) {
        self.kick = (self.kick - d * (1170. * power)).clamp(2000.);
        self.rumble = (self.rumble + power * 13.).min(22.);
        self.twist = (self.twist + power * (if d.x > 0. { -4.85 } else { 4.85 })).clamp(-5.6, 5.6);
        self.zoom = (self.zoom + power * 0.028).min(0.052);
    }
}
#[path = "demolition.rs"]
mod demolition;
pub use demolition::Fragment;

pub struct Game {
    pub audio: Track,
    pub stage: u8,
    pub mark: Option<V>,
    mark_time: f32,
    jump_taps: std::collections::VecDeque<V>,
    pub world: World,
    pub player: Player,
    pub cam: Camera,
    pub guards: Vec<Guard>,
    pub traces: Vec<Trace>,
    pub incoming: Vec<Incoming>,
    pub splashes: Vec<Splash>,
    pub fires: Vec<Fire>,
    pub chips: Vec<Chip>,
    pub fragments: Vec<Fragment>,
    pub time: f32,
    pub active: bool,
    pub death: f32,
    pub win: f32,
    pub clock: f32,
    pub hurt: f32,
    accum: f32,
    hitlag: f32,
    pass_rest: f32,
    rng: Rng,
    shake: Rng,
    buffer: f32,
    aim_rng: Rng,
    last_target: Option<usize>,
}
impl Game {
    pub fn new(stage: u8) -> Self {
        let world = World::new(stage);
        // All bodies participate in the same collision, hit and pounce queries.
        // Only unarmed staff follow the work routines supplied by the room.
        let mut guards: Vec<_> = world.units.iter().copied().map(Guard::new).collect();
        for &routine in &world.staff {
            let mut worker = Guard::new((routine.home, (routine.away - routine.home).unit(), 0));
            worker.stride = 0.;
            worker.routine = Some(routine);
            guards.push(worker);
        }
        let (p, face) = if stage == 1 {
            (v(285., 189.), V::dir(-1.48))
        } else {
            (v(305., 190.), V::dir(0.05))
        };
        let player = Player {
            ammo: CAPACITY,
            reload: 0.,
            recovery: 0.,
            beast: false,
            leap: Leap::default(),
            paws: [Paw::default(); 4],
            previous_attack: None,
            lead: 1.,
            can_bank: false,
            bank_rest: 0.,
            p,
            vel: O,
            face,
            hips: face,
            stride: 0.,
            gun: Gun::Whisper,
            recoil: 0.,
            swap: 0.,
            cooldown: 0.,
            focus: 0.,
            desired: face,
            hp: 3,
            inv: 0.,

            trail: 0.,
            pace: 0.,
        };
        Self {
            stage,
            audio: Track::new(),
            mark: None,
            mark_time: 0.,
            jump_taps: Default::default(),
            world,
            guards,
            player,
            cam: Camera::at(p, stage),
            traces: vec![],
            incoming: Vec::with_capacity(16),
            splashes: vec![],
            fires: vec![],
            chips: vec![],
            fragments: vec![],
            time: 0.,
            active: false,
            accum: 0.,
            hitlag: 0.,
            pass_rest: 0.,
            death: 0.,
            win: 0.,
            clock: 0.,
            hurt: 0.,
            rng: Rng(123901865),
            shake: Rng(73510347),
            buffer: 0.,
            aim_rng: Rng(0xd273bc1),
            last_target: None,
        }
    }
    pub fn restart(&mut self, stage: u8) {
        let gun = self.player.gun;
        let beast = self.player.beast;
        *self = Self::new(stage % MAPS);
        self.player.beast = beast;
        self.player.gun = gun;
    }
    pub fn advance(&mut self, dt: f32, i: Input) {
        self.audio.cues.clear();
        let dt = dt.clamp(0., 0.1);
        self.clock += dt;
        match i.select {
            5 => {
                if !self.player.beast {
                    self.begin_reload()
                }
            }
            6 => {
                self.player.beast = !self.player.beast;
                self.audio.play(if self.player.beast {
                    Sound::Growl
                } else {
                    Sound::Change
                });
                self.player.leap = Leap::default();
                self.player.paws = [Paw::default(); 4];
                self.player.previous_attack = None;
                self.player.lead = 1.;
                self.player.can_bank = false;
                self.player.bank_rest = 0.;
                self.jump_taps.clear();
                self.player.pace = 0.;
                self.player.stride = 0.;
                self.player.vel = O;
                self.player.recoil = 0.;
                self.player.focus = 0.;
                self.buffer = 0.;
                self.mark = None;
                self.last_target = None;
            }
            8 => {
                self.restart(self.stage + 1);
                self.audio.play(Sound::Exit);
                return;
            }
            _ => {}
        }
        if let Some(dest) = i.point {
            if self.player.beast {
                self.queue_jump(dest)
            } else {
                self.mark = Some(dest);
                self.mark_time = 0.8;
            }
            self.active = true;
        } else if i.walk.len2() > 0.01 || i.aim.len2() > 0.01 {
            self.mark = None;
        }
        if i.select > 0 && i.select <= 4 && !self.player.beast {
            let p = &mut self.player;
            let next = p.gun.pick(i.select);
            if next != p.gun {
                p.gun = next;
                self.audio.play(Sound::Change);
                p.swap = 1.;
                p.cooldown = p.cooldown.min(0.17);
                p.focus = 0.;
                self.last_target = None;
            }
        }
        self.player.swap = (self.player.swap - dt * 5.7).max(0.);
        if i.trigger {
            self.buffer = 0.28;
        }
        if i.walk.len2() > 0.01 || i.trigger || i.aim.len2() > 0.04 {
            self.active = true
        }
        if !self.active {
            self.staff_step(dt);
            return;
        }
        self.accum += dt;
        while self.accum >= STEP {
            self.accum -= STEP;
            if self.hitlag > 0. {
                self.hitlag -= STEP;
                // Pause the contact pose while inertia carries the camera
                // and airborne fragments through the impact.
                self.animate_impact();
                self.cam.rebound(STEP, &mut self.shake);
                continue;
            }
            if self.win > 0. {
                self.win += STEP;
                if self.win > 0.37 {
                    self.restart(self.stage + 1);
                    break;
                }
                self.fx();
                let stride = STEP * self.player.speed();
                self.player.p.x += stride;
                self.player.stride += stride
                    * if self.player.beast {
                        std::f32::consts::TAU / STRIDE_BEAST
                    } else {
                        0.077
                    };
                self.player.recoil = (self.player.recoil - STEP * 9.).max(0.);
                self.cam.pos = self.player.p + self.cam.bias;
                continue;
            }
            self.time += STEP;
            self.fx();
            if self.death > 0. {
                self.death += STEP;
                if self.death > 0.81 {
                    self.restart(self.stage);
                    break;
                }
            } else {
                self.mark_time -= STEP;
                if self.mark_time <= 0. {
                    self.mark = None;
                }
                self.motion(i);
                if self.player.beast {
                    self.hunt(i);
                } else {
                    self.sweep(i);
                }

                self.buffer -= STEP;
            }
            for d in &mut self.world.doors {
                d.tick(STEP)
            }
            self.pass_rest -= STEP;
            self.fly();
            self.enemies();
            self.staff_step(STEP);
            self.cam
                .update(&self.player, i.aim, STEP, &mut self.shake, self.stage);
            if self.death == 0.
                && self.player.p.x > self.world.exit.x
                && (self.player.p.y - self.world.exit.y).abs() < 51.
            {
                self.audio.play(Sound::Exit);
                self.win = STEP
            }
        }
    }
    fn motion(&mut self, i: Input) {
        let p = &mut self.player;
        p.inv = (p.inv - STEP).max(0.);
        p.cooldown = (p.cooldown - STEP).max(0.);
        p.recoil = (p.recoil - STEP * 9.8).max(0.);
        if p.reload > 0. {
            let before = p.reload;
            p.reload = (p.reload - STEP).max(0.);
            if !p.beast {
                for (remaining, sound) in [
                    (REFILL - 0.11, Sound::Eject),
                    (0.44, Sound::Insert),
                    (0.082, Sound::Ready),
                ] {
                    if before > remaining && p.reload <= remaining {
                        self.audio.play(sound)
                    }
                }
            }
            if p.reload == 0. {
                p.ammo = CAPACITY;
            }
        }
        if p.hp < 3 {
            p.recovery += STEP;
            if p.recovery > 5.25 {
                p.hp += 1;
                p.recovery = 2.75;
            }
        }
        p.bank_rest = (p.bank_rest - STEP).max(0.);
        if p.beast && (p.leap.victim.is_some() || p.leap.hop) {
            return;
        }
        // Drive a low, gathered bound from the hind feet. Distance controls
        // phase, so planted feet stop cycling if the body meets a wall.
        let top = p.speed();
        let mut desire = i.walk.clamp(1.) * top;
        // Let a moving player finish the encounter instead of running
        // through the target during the first two reactions. Strafing is free.
        if !p.beast && desire.len2() > 0.01 {
            for b in &self.guards {
                let q = b.p - p.p;
                if b.routine.is_some() || b.state == State::Gone || q.len2() > 87. * 87. {
                    continue;
                }
                let dir = q.unit();
                let inward = dir.dot(desire);
                if inward > 0.
                    && dir.dot(desire.unit()) > 0.78
                    && dir.dot(p.face) > 0.77
                    && self.world.clear(p.p, b.p)
                {
                    let rate = ease((q.len() - 40.) / 51.);
                    desire = desire * (0.1 + rate * 0.9);
                }
            }
        }
        if p.beast {
            let drive = (p.stride - 0.64).cos();
            desire = desire * (1. + 0.045 * drive * p.pace);
        }
        let accel = if desire.len2() < 50. {
            31.
        } else if desire.dot(p.vel) < 0. {
            27.
        } else if p.beast {
            15.
        } else {
            20.
        };
        p.vel = p.vel.to(desire, 1. - (-STEP * accel).exp());
        let before = p.p;
        let mut new = before + p.vel * STEP;
        for door in &mut self.world.doors {
            let d = new - near_seg(new, door.pivot, door.end());
            if d.len() < 19. {
                let slow = door.speed.abs() < 1.;
                door.kick(new, p.vel);
                if slow && door.speed.abs() > 4. {
                    self.audio.at(Sound::Door, door.end() - p.p, 1.)
                }
                new += d.unit() * (19. - d.len()) * 0.55;
            }
        }
        p.p = self.world.resolve(new, 15.0);
        let step = p.p - before;
        let previous = p.stride;
        if p.beast {
            p.stride += step.len() * std::f32::consts::TAU / STRIDE_BEAST;
            // The leading knuckle lands before its partner. Footfall
            // sounds use the same phase as the two planted hands.
            for (part, gain) in [(0.0, 0.83), (0.31, 0.57)] {
                let phase = |s: f32| (s / std::f32::consts::TAU - part).floor();
                if phase(previous) != phase(p.stride) && step.len() > 0.26 {
                    self.audio
                        .at(Sound::Bound, O, gain * p.pace.clamp(0.45, 1.));
                }
            }
            p.pace += (step.len() / (STEP * top) - p.pace).clamp(-0.42, 0.42) * 0.19;
        } else {
            let landed = |phase: f32| ((phase / std::f32::consts::PI) + 0.5) as i32;
            let foot = landed(previous);
            p.stride += step.len() * 0.077;
            if landed(p.stride) != foot && step.len() > 0.3 {
                let side = if foot % 2 == 0 { 1. } else { -1. };
                self.audio.at(
                    Sound::Step,
                    p.hips.perp() * side * 12.,
                    (step.len() / (STEP * top)).clamp(0.36, 1.),
                );
            }
            p.pace += (step.len() / (STEP * top) - p.pace) * 0.22;
        }
        p.hips = p.hips.turn(
            if step.len() > 0.18 {
                step.unit()
            } else {
                p.face
            },
            if p.beast { 6.6 * STEP } else { 12. * STEP },
        );
        if p.hp < 3 {
            p.trail -= step.len();
            if p.trail <= 0. {
                p.trail = self.rng.range(9., 25.);
                let pos = p.p - self.rng.dir() * 8.;
                self.chips.push(Chip {
                    p: pos,
                    speed: O,
                    height: 0.,
                    vz: 0.,
                    r: self.rng.range(0.7, 2.8),
                    color: 0,
                    spin: 0.,
                    angle: 0.,
                })
            }
        }
    }
    // Walking sets a heading. Independent aim overrides it, but the light
    // still has to turn across the scene before the first shot.
    fn sweep(&mut self, i: Input) {
        let p = &mut self.player;
        if let Some(at) = self.mark {
            p.desired = (at - p.p).unit();
        } else if i.aim.len2() > 0.04 {
            p.desired = i.aim.unit()
        } else if i.walk.len2() > 0.01 {
            p.desired = i.walk.unit()
        }
        let (_, slope, range) = p.gun.beam();
        let mut preferred = None;
        let mut cost = f32::MAX;
        for (idx, b) in self.guards.iter().enumerate() {
            let q = b.p - p.p;
            let dist = q.len();
            if b.state != State::Patrol || dist > range || dist < 0.1 {
                continue;
            }
            let alignment = q.dot(p.desired) / dist;
            // A one-finger walk can catch a guard just outside the current
            // beam. A deliberate second-finger aim gets the narrower assist.
            let catch = slope
                + if i.aim.len2() > 0. {
                    -0.04
                } else if self.last_target == Some(idx) {
                    // A nearby target moves faster across the phone than
                    // a distant one. Avoid flicking off between steps.
                    0.16 + 0.39 * ease((210. - dist) / 90.)
                } else {
                    0.105
                };
            if alignment < (1. + catch * catch).sqrt().recip() && !(dist < 60. && alignment > 0.70)
            {
                continue;
            }
            let score = dist + 155. * (1. - alignment)
                - if self.last_target == Some(idx) {
                    32.
                } else {
                    0.
                };
            if score < cost && self.world.clear(p.p, b.p) {
                cost = score;
                preferred = Some(idx);
            }
        }
        let mut goal = p.desired;
        if let Some(k) = preferred {
            let offset = self.guards[k].p - p.p;
            let correction = if self.mark.is_some() {
                0.
            } else if offset.len() < 64. {
                0.82
            } else if i.aim.len2() > 0. {
                0.29
            } else {
                0.755 + 0.09 * ease(p.focus / 0.125)
            };
            goal = goal.to(offset.unit(), correction).unit()
        }
        let angle = p.face.perp().dot(goal).atan2(p.face.dot(goal));
        let rate = (angle.abs() * 19.).min(11.8);
        p.face = p.face.turn(goal, rate * STEP).unit();
        let lamp = p.lamp(&self.world);
        let mut target = None;
        let mut nearest = f32::MAX;
        for (k, b) in self.guards.iter().enumerate() {
            if b.state != State::Patrol {
                continue;
            }
            let delta = b.p - p.p;
            let distance = delta.len();
            let inside = lamp.contains(b.p) || (distance < 47. && delta.unit().dot(p.face) > 0.72);
            if !inside
                || distance >= nearest
                || !self.world.clear(p.p, b.p)
                || !self.world.clear(lamp.apex(), b.p)
            {
                continue;
            }
            target = Some(k);
            nearest = distance
        }
        if target != self.last_target {
            p.focus = 0.;
            self.last_target = target;
        }
        if target.is_some() {
            p.focus += STEP;
        }
        if p.cooldown > 0. || p.swap > 0.48 || p.reload > 0. || p.ammo == 0 {
            return;
        }
        let manual = self.buffer > 0. || self.mark.is_some();
        if manual && angle.abs() > 0.022 && (self.mark.is_some() || i.aim.len2() > 0.01) {
            return;
        }
        if !manual && (target.is_none() || p.focus < 0.085) {
            return;
        }
        let mut dir = p.face;
        let mut err = 0.;
        if let Some(k) = target.filter(|_| self.mark.is_none() && !manual) {
            let delta = self.guards[k].p - p.p;
            let steady = ease((p.focus - 0.10) / 0.41);
            let strength = if nearest < 68. {
                0.72
            } else {
                let close = if i.aim.len2() > 0. {
                    0.
                } else {
                    ease((210. - nearest) / 105.)
                };
                0.34 + steady * 0.4 + close * 0.29 * (1. - steady)
            };
            dir = dir.to(delta.unit(), strength).unit();
            let drift = if p.gun == Gun::Lance { 0.040 } else { 0.063 };
            let spread =
                drift * (0.70 + 0.68 * p.pace + angle.abs().min(0.55)) * (1. - 0.54 * steady);
            err = self.aim_rng.range(-spread, spread);
        }
        let shot = dir.rot(V::dir(err));
        p.ammo -= 1;
        self.mark = None;
        self.buffer = 0.;
        let (delay, power) = match p.gun {
            Gun::Whisper => (0.191, 0.105),
            Gun::Fan => (0.43, 0.27),
            Gun::Lance => (0.53, 0.33),
        };
        p.recoil = 1.;
        p.cooldown = delay;
        self.cam.punch(shot, power);
        self.audio.play(match p.gun {
            Gun::Whisper => Sound::Whisper,
            Gun::Fan => Sound::Fan,
            Gun::Lance => Sound::Lance,
        });
        self.player_shot(lamp, shot);
        if self.player.ammo == 0 {
            self.begin_reload();
        }
    }
    fn begin_reload(&mut self) {
        let p = &mut self.player;
        if p.ammo < CAPACITY && p.reload == 0. {
            p.reload = REFILL;
            p.focus = 0.;
            self.last_target = None;
            self.active = true;
        }
    }
    fn player_shot(&mut self, lamp: Beam, shot: V) {
        let p = self.player.p;
        let gun = self.player.gun;
        let radius = (lamp.tip - p).len();
        let (_, _, range) = gun.beam();
        let count = if gun == Gun::Fan { 9 } else { 1 };
        let mut hits = 0;
        let mut struck = Vec::new();
        for j in 0..count {
            let spread = if j == 0 {
                0.
            } else {
                let sign = if j % 2 == 1 { 1. } else { -1. };
                sign * ((j + 1) / 2) as f32 * 0.123 + self.aim_rng.range(-0.03, 0.03)
            };
            let axis = shot.rot(V::dir(spread));
            let (mut len, rock) = self.world.ray(p, axis, range);
            let mut victim = None;
            for k in 0..self.guards.len() {
                let g = self.guards[k];
                if g.state != State::Patrol {
                    continue;
                }
                let t = ray_circle(p, axis, g.p, 13.);
                if t < len
                    && self.world.clear(p, g.p)
                    && (lamp.contains(g.p) || (g.p - p).len() < 47.)
                {
                    if gun == Gun::Lance {
                        // The light lance can cross multiple figures in one flash.
                        self.wound(k, axis);
                        hits += 1;
                    } else {
                        victim = Some(k);
                        len = t;
                    }
                }
            }
            let mut end = p + axis * len;
            if let Some(k) = victim {
                if !struck.contains(&k) {
                    struck.push(k);
                    self.wound(k, axis);
                    if self.guards[k].state == State::Gone {
                        // The bright remnant of the final streak ends on the scenery.
                        end = p + axis * self.world.ray(p, axis, range.min(len + 130.)).0;
                    }
                    hits += 1;
                }
            } else if let Some(id) = rock {
                if self.world.rocks[id].fuel && (j == 0 || (end - p).len() > 66.) {
                    self.ignite(id);
                } else if !self.world.rocks[id].fuel {
                    self.fracture(id, axis, false);
                }
            } else if len < range {
                if j == 0 {
                    self.audio.at(Sound::Stone, end - p, 1.);
                }
                self.debris(end, -axis, if count > 1 { 2 } else { 6 }, 4);
            }
            self.traces.push(Trace {
                start: p + lamp.face * radius.min((len - 1.).max(0.)),
                end,
                age: 0.,
                flash: j == 0,
            });
        }
        if hits > 1 {
            self.hitlag = 0.048;
        }
    }
    fn enemies(&mut self) {
        let pos = self.player.p;
        for k in 0..self.guards.len() {
            let mut g = self.guards[k];
            if g.state == State::Gone {
                continue;
            }
            if self.player.beast
                && self.player.leap.victim == Some(k)
                && self.player.leap.timer >= self.player.leap.lock_time()
            {
                self.guards[k].committed = false;
                self.guards[k].stun = (g.stun - STEP).max(0.);
                self.guards[k].vel = g.vel * 0.85;
                self.guards[k].recoil = (g.recoil - STEP).max(0.);
                continue;
            }
            g.recoil = (g.recoil - STEP).max(0.);
            if g.stun > 0. {
                g.stun = (g.stun - STEP).max(0.);
                g.p = self.world.resolve(g.p + g.shove * STEP, 11.);
                g.shove = g.shove * (1. - STEP * 14.);
                g.vel = g.vel * 0.84;
                self.guards[k] = g;
                continue;
            }
            if g.routine.is_some() {
                self.guards[k] = g;
                continue;
            }
            g.wait -= STEP;
            g.clock += STEP;
            if self.death > 0. {
                continue;
            }
            let offset = pos - g.p;
            let range = offset.len();
            if range > 530. && g.seen <= 0. {
                continue;
            }
            let dir = offset.unit();
            // In portrait the player sees much farther along a hall than
            // across it. Keep the initial warning on the screen.
            let lit = range < 340. && g.lamp(&self.world).contains(pos);
            let sees = range < 340.
                && (offset.y.abs() < 189. || g.committed)
                && (lit || range < 86. || g.seen > 0. && g.face.dot(dir) > 0.3)
                && self.world.clear(g.p, pos);
            if sees {
                if g.seen <= 0. {
                    let prepare = if range > 249. { 0.65 } else { 0.82 };
                    g.wait = g
                        .wait
                        .max(prepare + 0.14 * g.kind as f32 + self.rng.range(0., 0.169));
                    g.salvo = 0;
                }
                g.seen = 1.4;
                g.last = pos;
                if !g.committed && g.wait <= WINDUP && g.face.dot(dir) > 0.96 {
                    self.audio.at(Sound::Focus, g.p - pos, 1.);
                    g.locked = dir;
                    g.committed = true;
                    g.wait = WINDUP;
                }
            } else {
                g.seen -= STEP;
                if !g.committed {
                    g.wait = g.wait.max(WINDUP + 0.06);
                }
            }
            if g.seen <= 0. {
                let shift = (g.clock * 1.84 + k as f32 * 1.64).sin() * 0.56;
                g.face = g
                    .face
                    .turn(self.world.units[k].1.rot(V::dir(shift)), 1.6 * STEP);
                self.guards[k] = g;
                continue;
            }
            let to = (g.last - g.p).unit();
            let step = if g.committed {
                O
            } else if !sees {
                to * 74.
            } else if range < 62. {
                -to * 38.
            } else if range > 186. {
                to * 54.
            } else {
                to.perp() * (g.clock * 3. + k as f32).sin() * 14.
            };
            g.vel = g.vel.to(step, 0.14);
            let previous = g.stride;
            g.stride += g.vel.len() * STEP * 0.092;
            if range < 232.
                && g.vel.len() > 29.
                && (previous / std::f32::consts::PI) as u32
                    != (g.stride / std::f32::consts::PI) as u32
                && self.world.clear(pos, g.p)
            {
                self.audio.at(Sound::Step, g.p - pos, 0.46);
            }
            let mut at = g.p + g.vel * STEP;
            for (j, b) in self.guards.iter().enumerate() {
                if j != k && b.state == State::Patrol {
                    let d = at - b.p;
                    if d.len2() < 625. {
                        at += d.unit() * ((25. - d.len()) * 0.4)
                    }
                }
            }
            let d = at - pos;
            if d.len2() < 23. * 23. && self.player.leap.victim != Some(k) {
                at = pos + d.unit() * 23.
            }
            for door in &self.world.doors {
                let q = at - near_seg(at, door.pivot, door.end());
                if q.len() < 15. {
                    at += q.unit() * (15. - q.len())
                }
            }
            g.p = self.world.resolve(at, 11.);
            g.face = g
                .face
                .turn(if g.committed { g.locked } else { to }, STEP * 5.8);
            // Once the beam tightens, both flashes in a pair follow
            // the same lane, even if the player has cut behind cover.
            if g.committed && g.wait <= 0. {
                let d = g.locked.rot(V::dir(self.rng.range(-0.024, 0.024)));
                g.salvo += 1;
                g.committed = g.kind == 0 && g.salvo % 2 == 1;
                g.wait = if g.kind == 1 {
                    1.32
                } else if g.salvo % 2 == 1 {
                    0.255
                } else {
                    1.04
                };
                self.guards[k] = g;
                self.burst(k, d)
            } else {
                self.guards[k] = g
            }
        }
    }
    fn burst(&mut self, k: usize, d: V) {
        let g = self.guards[k];
        self.guards[k].recoil = 0.125;
        let spread = g.kind == 1;
        self.audio.at(
            if spread { Sound::Heavy } else { Sound::Guard },
            g.p - self.player.p,
            1.,
        );
        let tip = g.lamp(&self.world).tip;
        self.cam.punch(d, 0.05);
        self.traces.push(Trace {
            start: tip,
            end: tip + d * 13.,
            age: 0.,
            flash: true,
        });
        self.debris(tip, -d.perp(), 2, 4);
        for i in 0..if spread { 6 } else { 1 } {
            let ray = if spread {
                d.rot(V::dir(
                    (i as f32 - 2.5) * 0.078 + self.rng.range(-0.012, 0.012),
                ))
            } else {
                d
            };
            // Start inside the pose and sweep the short distance to the
            // lens too. A close overlap must never skip the player or cover.
            let start = g.p + ray * self.world.ray(g.p, ray, 10.).0 * 0.96;
            self.incoming.push(Incoming {
                p: start,
                d: ray,
                distance: 0.,
                shooter: k,
                fan: spread,
            });
        }
    }
    fn fly(&mut self) {
        for i in (0..self.incoming.len()).rev() {
            let mut shot = self.incoming[i];
            let ray = shot.d;
            let start = shot.p;
            let travel = STEP * if shot.fan { 393. } else { 465. };
            let (mut t, rock) = self.world.ray(start, ray, travel);
            let mut victim = None;
            for (j, b) in self.guards.iter().enumerate() {
                if shot.shooter == j || b.state == State::Gone {
                    continue;
                }
                let l = ray_circle(start, ray, b.p, 13.);
                if l < t {
                    t = l;
                    victim = Some(j);
                }
            }
            let airborne = self.player.beast && self.player.leap.lift > 0.36;
            if !airborne && ray_circle(start, ray, self.player.p, 12.) < t {
                self.hurt_player(ray)
            } else if let Some(j) = victim {
                self.wound(j, ray)
            } else if let Some(j) = rock {
                if self.world.rocks[j].fuel {
                    self.ignite(j)
                } else {
                    self.fracture(j, ray, false)
                }
            } else if t < travel {
                self.debris(start + ray * t, -ray, 7, 2)
            } else if shot.distance < 475. {
                let along = (self.player.p - start).dot(ray);
                // One pass per near miss, with room for a whole fan to
                // cross without stacking multiple hiss sounds.
                if self.pass_rest <= 0.
                    && along.abs() < travel + 4.
                    && (start - self.player.p).len2() < 68. * 68.
                    && self.death == 0.
                {
                    self.audio
                        .at(Sound::Pass, (start - self.player.p) * 2.7, 1.);
                    self.pass_rest = 0.16;
                }
                shot.p += ray * travel;
                shot.distance += travel;
                self.incoming[i] = shot;
                continue;
            }
            self.incoming.swap_remove(i);
        }
    }
    fn wound(&mut self, k: usize, d: V) {
        if self.guards[k].state != State::Patrol {
            return;
        }
        let target = &mut self.guards[k];
        target.wounds += 1;
        let step = target.wounds;
        target.stun = 0.116;
        target.committed = false;
        target.shove = d * if step == 1 { 94. } else { 133. };
        let at = target.p;
        if step >= 3 {
            self.splat(k, d, 1.12);
            return;
        }
        self.audio.at(
            if step == 1 { Sound::Hit } else { Sound::Tear },
            at - self.player.p,
            1.,
        );
        self.splashes.push(Splash {
            p: at + d * 5.,
            age: 0.,
            size: if step == 1 { 0.335 } else { 0.63 },
            dir: d,
            seed: self.rng.word(),
        });
        self.debris(at, d, if step == 1 { 8 } else { 15 }, 0);
        if step == 2 {
            let away = -self.guards[k].face.perp();
            self.debris(at + away * 6., (away + d * 0.46).unit(), 1, 1);
        }
        self.cam.punch(d, if step == 1 { 0.17 } else { 0.27 });
        self.hitlag = if step == 1 { 0.012 } else { 0.021 };
    }
    fn splat(&mut self, k: usize, d: V, size: f32) {
        let p = self.guards[k].p;
        self.guards[k].state = State::Gone;
        self.audio.at(
            Sound::Finish,
            p - self.player.p,
            if size > 1.13 { 0.56 } else { 1. },
        );
        self.splashes.push(Splash {
            p,
            dir: d,
            age: 0.,
            size,
            seed: self.rng.word(),
        });
        // The supporting arm was already lost on the second contact.
        self.debris(
            p,
            d.perp(),
            if self.guards[k].wounds < 2 { 2 } else { 1 },
            1,
        );
        self.debris(p, -d, 2, 3);
        self.debris(p, d, 21, 0);
        self.cam.punch(
            d,
            if size > 1. {
                1.1
            } else if size == 1. {
                0.77
            } else {
                0.63
            },
        );
        self.hitlag = if size > 1. { 0.043 } else { 0.027 };
    }
    fn hurt_player(&mut self, d: V) {
        if self.player.inv > 0. || self.death > 0. {
            return;
        }
        self.player.hp -= 1;
        self.audio.play(if self.player.hp == 0 {
            Sound::Fall
        } else {
            Sound::Hurt
        });
        self.player.recovery = 0.;
        self.player.inv = 1.015;
        self.player.vel += d * 360.;
        self.hurt = 0.112;
        self.hitlag = 0.04;
        self.cam.punch(d, 0.89);
        let pos = self.player.p;
        self.debris(pos, d, 18, 0);
        if self.player.hp == 0 {
            self.death = STEP;
            self.splashes.push(Splash {
                p: pos,
                dir: d,
                age: 0.,
                size: 1.24,
                seed: self.rng.word(),
            });
            self.debris(pos, d, 12, 3);
        }
    }
    fn ignite(&mut self, id: usize) {
        if !self.world.rocks[id].fuel {
            self.fracture(id, self.player.face, true);
            return;
        }
        if !self.world.rocks[id].live {
            return;
        }
        self.world.rocks[id].live = false;
        let p = self.world.rocks[id].p;
        self.audio.at(Sound::Blast, p - self.player.p, 1.18);
        self.fires.push(Fire {
            p,
            age: 0.,
            seed: self.rng.word(),
        });
        let delta = self.player.p - p;
        let d = delta.unit();
        self.debris(p, d, 36, 5);
        self.cam.punch(-d, 0.82);
        self.shock_fittings(p);
        if delta.len() < 68. && self.world.clear(p, self.player.p) {
            self.hurt_player(d)
        }
        for k in 0..self.guards.len() {
            let b = self.guards[k];
            if b.state == State::Patrol && (b.p - p).len() < 101. && self.world.clear(p, b.p) {
                self.splat(k, (b.p - p).unit(), 1.16)
            }
        }
    }
    fn debris(&mut self, p: V, d: V, n: u32, color: u8) {
        for i in 0..n {
            let dir = if matches!(color, 1 | 3) {
                d * (if i == 0 { 1. } else { -1. }) + d.perp() * self.rng.range(-0.19, 0.19)
            } else if color == 5 {
                self.rng.dir()
            } else {
                (d + self.rng.dir() * 1.35).unit()
            };
            let r = self.rng.range(0.45, 1.9)
                * match color {
                    1 => 1.4,
                    3 | 5 => 2.6,
                    2 => 1.55,
                    _ => 1.,
                };
            let speed = dir
                * match color {
                    1 | 3 => self.rng.range(82., 133.),
                    2 | 4 => self.rng.range(45., 133.),
                    _ => self.rng.range(90., 450.),
                };
            let limb = matches!(color, 1 | 3);
            self.chips.push(Chip {
                p,
                speed: speed * if color == 0 { 0.64 } else { 1. },
                height: if color == 0 {
                    0.
                } else if limb {
                    2.8
                } else if color == 2 {
                    0.8
                } else {
                    5.
                },
                vz: self.rng.range(24., 91.)
                    * if color == 0 {
                        0.
                    } else if limb {
                        0.22
                    } else {
                        1.
                    },
                spin: self.rng.range(-17., 17.) * if limb { 0.29 } else { 1. },
                r,
                color,
                angle: self.rng.f() * if limb { 1.35 } else { 6.28 }
                    + if limb { dir.y.atan2(dir.x) - 0.68 } else { 0. },
            })
        }
    }
    fn fx(&mut self) {
        self.hurt = (self.hurt - STEP).max(0.);
        self.traces.retain_mut(|t| {
            t.age += STEP;
            t.age < 0.21
        });
        self.animate_impact();
        let mut chain = vec![];
        for f in &mut self.fires {
            f.age += STEP;
            if f.age > 0.206 && f.age <= 0.206 + STEP {
                for (k, r) in self.world.rocks.iter().enumerate() {
                    if r.live
                        && r.fuel
                        && (f.p - r.p).len() < 75.
                        && self
                            .world
                            .clear(f.p, r.p - (r.p - f.p).unit() * (r.radius + 0.5))
                    {
                        chain.push(k)
                    }
                }
            }
        }
        self.fires.retain(|f| f.age < 1.46);
        for k in chain {
            self.ignite(k)
        }
    }
    fn animate_impact(&mut self) {
        self.settle_fragments();
        for s in &mut self.splashes {
            s.age += STEP
        }
        for c in &mut self.chips {
            let limb = matches!(c.color, 1 | 3);
            if c.height == 0. && c.vz == 0. {
                if c.speed.len2() < 1. {
                    continue;
                }
                // Surface pigment travels along the floor. Loose sleeves
                // and boots skid briefly after landing and catch on walls.
                let drag = if limb { 19. } else { 12. };
                c.speed = c.speed * (1. - STEP * drag);
                c.spin *= 0.76;
                c.angle += c.spin * STEP;
                c.p = self
                    .world
                    .resolve(c.p + c.speed * STEP, if limb { 3. } else { 0.6 });
                if c.speed.len2() < 1. {
                    c.speed = O;
                    c.spin = 0.;
                }
                continue;
            }
            if limb {
                let next = c.p + c.speed * STEP;
                let bounce = self.world.resolve(next, 2.) - next;
                if bounce.len2() > 0.01 {
                    let normal = bounce.unit();
                    c.speed -= normal * (1.39 * c.speed.dot(normal));
                    c.spin *= -0.7;
                }
            }
            c.p += c.speed * STEP;
            c.angle += c.spin * STEP;
            c.height += c.vz * STEP;
            c.vz -= 475. * STEP;
            c.speed = c.speed * (1. - STEP * 3.2);
            if c.height < 0. {
                c.height = 0.;
                if limb {
                    c.vz = 0.;
                    c.spin *= 0.23;
                    c.speed = c.speed * 0.56;
                } else if c.vz < -55. {
                    c.vz *= -0.32;
                    c.spin *= 0.5;
                    c.speed = c.speed * 0.6
                } else {
                    c.vz = 0.
                }
            }
        }
        if self.chips.len() > 1400 {
            self.chips.drain(..self.chips.len() - 1400);
        }
    }
}

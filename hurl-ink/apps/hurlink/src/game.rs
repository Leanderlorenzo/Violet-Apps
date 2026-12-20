use crate::{
    audio::{Sound, Track},
    math::*,
    world::*,
};
pub const CAPACITY: u8 = 10;
const GUARD_HEALTH: u8 = 5;
pub const PLAYER_HEALTH: u8 = 5;
pub const RUNNER_BOOT: u8 = 6;
pub const CREATURE_PAW: u8 = 7;
const BLOOD_SCALE: f32 = 0.96 * 0.80;
pub const SLEEVE_HIT: u8 = 3;
pub const REACTION_TIME: f32 = 0.31;
const SETTLE_TIME: f32 = 0.78;
const HEAL_AFTER: f32 = 5.25;
const STAGGER_TIME: f32 = 0.116;
pub const REFILL: f32 = 1.06;
const WINDUP: f32 = 0.36;
pub const STEP: f32 = 1. / 120.;
// Four simulation ticks give the leading joint time to move before the burst.
const IMPACT_LEAD: f32 = 4. * STEP;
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
// Visual momentum is separate from the collider. All displacements are in
// world space, so turning the light cannot swing the guard through an arc.
#[derive(Clone, Copy, Default)]
pub struct Balance {
    pub sway: V,
    pub turn: f32,
    pub hood: V,
    pub hood_turn: f32,
    velocity: V,
    spin: f32,
    pub feet: [V; 2],
    start: [V; 2],
    pub side: f32,
    across: V,
    lead: f32,
}
impl Balance {
    fn strike(&mut self, dir: V, offset: V, across: V, wounds: u8) {
        self.start = self.feet;
        self.across = across;
        let side = if offset.dot(across) >= 0. { 1. } else { -1. };
        self.side = side;
        self.lead = if self.lead == 0. { side } else { -self.lead };
        let torque = (offset.perp().dot(dir) / 11.).clamp(-1., 1.);
        let strength = 127. + wounds as f32 * 20.;
        self.velocity = (self.velocity + (dir + dir.perp() * (0.22 * side)) * strength).clamp(258.);
        self.spin = (self.spin + (side * 0.87 + torque * 0.45) * (9. + 2.1 * wounds as f32))
            .clamp(-18., 18.);
    }
    fn tick(&mut self, age: f32, planted: V, dir: V, wounds: u8) {
        // Exact damped response. A second hit adds velocity without ever
        // resetting the position or twisting back through the resting pose.
        let rate = 12.5;
        let decay = (-rate * STEP).exp();
        let drift = self.velocity + self.sway * rate;
        let twist = self.spin + self.turn * rate;
        self.sway = (self.sway + drift * STEP) * decay;
        self.velocity = (self.velocity - drift * (rate * STEP)) * decay;
        self.turn = (self.turn + twist * STEP) * decay;
        self.spin = (self.spin - twist * (rate * STEP)) * decay;
        self.hood = self.hood.to(self.sway, 0.19);
        self.hood_turn += (self.turn - self.hood_turn) * 0.16;

        // Alternate the foot that catches the weight. The other stays at
        // contact until the leading boot has almost finished its step.
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            let first = side == self.lead;
            let start = if first { 0.025 } else { 0.104 };
            let phase = ((age - start) / 0.108).clamp(0., 1.);
            let lift = 4. * phase * (1. - phase);
            let stride = if first { 11. + wounds as f32 } else { 3.5 };
            let width = if first {
                6. + 3. * lift
            } else {
                3. + 1.7 * lift
            };
            let step = (dir * stride + self.across * (side * width)).clamp(16.);
            let landing = 1. - ease((age - start - 0.091) / 0.184);
            self.feet[i] = (self.start[i] + planted)
                .clamp(14.)
                .to(step * landing, ease(phase));
        }
    }
}
#[derive(Clone, Copy)]
pub struct Guard {
    pub p: V,
    pub face: V,
    pub vel: V,
    pub kind: u8,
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
    pub previous_wounds: u8,
    pub shaken: f32,
    pub stun: f32,
    pub shove: V,
    pub hit_age: f32,
    pub plant: V,
    pub balance: Balance,
    // Contact sites in suit coordinates, so the damage turns with the figure.
    pub contacts: [V; 4],
}
impl Guard {
    fn new((p, face, kind): (V, V, u8)) -> Self {
        Self {
            p,
            face,
            kind,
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
            previous_wounds: 0,
            shaken: 0.,
            stun: 0.,
            shove: O,
            hit_age: REACTION_TIME,
            plant: p,
            balance: Balance::default(),
            contacts: [O; 4],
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
    pub blood: Vec<Splash>,
    // Signed shoulder positions follow the suit through turns and form changes.
    wounds: [f32; PLAYER_HEALTH as usize],
    pub inv: f32,
    pub trail: f32,
    pub pace: f32,
}
impl Player {
    pub fn stain(&self, side: f32) -> f32 {
        let count = (PLAYER_HEALTH - self.hp) as usize;
        let mut depth = 0.;
        for (i, &hit) in self.wounds[..count].iter().enumerate() {
            if hit == side {
                depth += if i + 1 == count {
                    let bloom = 0.45 + 0.55 * ease(self.recovery / 0.16);
                    bloom * (1. - ease((self.recovery - (HEAL_AFTER - 0.36)) / 0.36))
                } else {
                    1.
                };
            }
        }
        depth
    }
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
    pub fn suit_angle(&self, id: usize) -> f32 {
        if self.kind == 1 {
            -0.35
        } else {
            0.91 + 0.14 * (id as f32 * 2.1).sin()
        }
    }
    pub fn hit_side(&self, index: usize) -> f32 {
        if self.contacts[index].y >= 0. {
            1.
        } else {
            -1.
        }
    }
    pub fn lost_arm(&self, side: f32) -> bool {
        self.wounds >= SLEEVE_HIT && side == self.hit_side(2)
    }
    pub fn visible_wounds(&self) -> u8 {
        if self.hit_age < IMPACT_LEAD {
            self.previous_wounds
        } else {
            self.wounds
        }
    }
    // Hit stop arrests the feet, while the upper body keeps moving.
    pub fn stagger(&self) -> f32 {
        let t = self.hit_age;
        let attack = 0.46 + 0.54 * ease(t / 0.032);
        let release = if self.state == State::Gone {
            ease((t - 0.084) / 0.105)
        } else {
            ease((t - 0.047) / 0.096)
        };
        attack * (1. - release) * (0.87 + 0.097 * self.wounds as f32)
    }
    pub fn warning(&self) -> f32 {
        if self.committed {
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
impl Trace {
    // Both the light and the painted flame run through the impact pause.
    pub fn incandescence(&self) -> f32 {
        if !self.flash {
            return 0.;
        }
        (0.78 + 0.22 * ease(self.age / 0.018)) * (1. - ease((self.age - 0.035) / 0.08))
    }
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
    pub delay: f32,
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
}
impl Camera {
    pub fn at(p: V, stage: u8) -> Self {
        let pos = if stage == 0 {
            v(320., 226.)
        } else {
            v(320., 180.)
        };
        Self { pos, bias: pos - p }
    }
    fn update(&mut self, p: &Player, aim: V, t: f32, stage: u8) {
        // A stationary runner can sweep the light and fire without
        // disturbing the framing, including the first shot after spawn.
        if !p.beast && aim.len2() <= 0.2 && p.vel.len2() < 0.0001 {
            self.bias = self.pos - p.p;
            return;
        }
        let look = if aim.len2() > 0.2 {
            aim * 38.
        } else {
            // Follow the requested heading, independent of automatic aim.
            p.desired * 15.
        };
        let mut target = (look + p.vel.clamp(p.speed()) * 0.087).clamp(68.);
        // Follow the path of the jump, not the direction of the shoulders
        // as they twist around to grip a guard.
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
        // Ease toward the runner as well as the creature, so a collision
        // moves the character first and cannot snap the whole frame.
        let rate = if p.beast { 13.2 } else { 14. };
        self.pos = self.pos.to(p.p + target, 1. - (-t * rate).exp());
        self.bias = self.pos - p.p;
    }
}
#[path = "demolition.rs"]
mod demolition;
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
    buffer: f32,
    aim_rng: Rng,
    last_target: Option<usize>,
}
impl Game {
    pub fn new(stage: u8) -> Self {
        let world = World::new(stage);
        let guards = world.units.iter().copied().map(Guard::new).collect();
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
            hp: PLAYER_HEALTH,
            blood: Vec::new(),
            wounds: [0.; PLAYER_HEALTH as usize],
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
            return;
        }
        self.accum += dt;
        while self.accum >= STEP {
            self.accum -= STEP;
            if self.hitlag > 0. {
                self.hitlag -= STEP;
                // Keep the world fixed while the local hit effects play.
                self.animate_impact();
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
            self.cam.update(&self.player, i.aim, STEP, self.stage);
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
        if p.hp < PLAYER_HEALTH {
            p.recovery += STEP;
            if p.recovery > HEAL_AFTER {
                p.hp += 1;
                p.recovery = HEAL_AFTER - 2.5;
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
        // through the target during repeated reactions. Strafing is free.
        if !p.beast && desire.len2() > 0.01 {
            for b in &self.guards {
                let q = b.p - p.p;
                if b.state == State::Gone || q.len2() > 87. * 87. {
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
        if p.hp < PLAYER_HEALTH {
            p.trail -= step.len();
            if p.trail <= 0. {
                p.trail = self.rng.range(9., 25.);
                let side = p.wounds[(PLAYER_HEALTH - p.hp - 1) as usize];
                let pos = p.p + p.face.perp() * (side * 9.) - self.rng.dir() * 4.;
                self.chips.push(Chip {
                    delay: 0.,
                    p: pos,
                    speed: O,
                    height: 0.,
                    vz: 0.,
                    r: self.rng.range(0.8, 2.2) + 0.28 * (PLAYER_HEALTH - p.hp) as f32,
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
        let delay = match p.gun {
            Gun::Whisper => 0.191,
            Gun::Fan => 0.43,
            Gun::Lance => 0.53,
        };
        p.recoil = 1.;
        p.cooldown = delay;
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
                        self.wound(k, axis, p + axis * t);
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
                    self.wound(k, axis, end);
                    if self.guards[k].state == State::Gone {
                        // The bright remnant of the final streak ends on the scenery.
                        end = p + axis * self.world.ray(p, axis, range.min(len + 130.)).0;
                    }
                    hits += 1;
                }
            } else if let Some(id) = rock {
                if self.world.rocks[id].fuel && (j == 0 || (end - p).len() > 66.) {
                    self.ignite(id);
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
            let flinching = g.stun > 0.;
            if flinching {
                g.stun = (g.stun - STEP).max(0.);
                g.p = self.world.resolve(g.p + g.shove * STEP, 11.);
                g.shove = g.shove * (1. - STEP * 14.);
                g.vel = g.vel * 0.84;
                // The shoulders recoil, but the response clock keeps ticking.
                // Only a creature grapple fully interrupts a guard's turn.
                if self.player.beast {
                    self.guards[k] = g;
                    continue;
                }
            }
            g.shaken = (g.shaken - STEP).max(0.);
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
                    let prepare = if self.player.beast {
                        if range > 249. {
                            0.65
                        } else {
                            0.82
                        }
                    } else if range > 249. {
                        0.48
                    } else {
                        0.58
                    };
                    g.wait = g
                        .wait
                        .max(prepare + 0.14 * g.kind as f32 + self.rng.range(0., 0.169));
                    g.salvo = 0;
                }
                g.seen = 1.4;
                g.last = pos;
                if !g.committed && g.wait <= WINDUP && g.face.dot(dir) > 0.96 {
                    self.audio.at(Sound::Focus, g.p - pos, 1.);
                    // A guard who's been hit can shoot back, but the
                    // stagger throws the warning beam off center. Keep
                    // the visible lane fixed from here through release.
                    let drift = if !self.player.beast && g.shaken > 0. {
                        let side = if k % 2 == 0 { 1. } else { -1. };
                        side * ((24. / range.max(50.)).min(0.32) + 0.19 * g.kind as f32)
                    } else {
                        0.
                    };
                    g.locked = dir.rot(V::dir(drift));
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
            let step = if g.committed || flinching {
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
            let mut at = if flinching { g.p } else { g.p + g.vel * STEP };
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
            if g.committed && g.wait <= 0. && !flinching {
                let d = g.locked.rot(V::dir(self.rng.range(-0.024, 0.024)));
                g.salvo += 1;
                g.committed = g.kind == 0 && g.salvo % 2 == 1;
                g.wait = if g.kind == 1 {
                    1.32
                } else if g.salvo % 2 == 1 {
                    if self.player.beast {
                        0.255
                    } else {
                        0.168
                    }
                } else {
                    if self.player.beast {
                        1.04
                    } else {
                        0.86
                    }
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
        self.traces.push(Trace {
            start: tip,
            end: tip + d * self.world.ray(tip, d, 13.).0,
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
                self.wound(j, ray, start + ray * t)
            } else if let Some(j) = rock {
                if self.world.rocks[j].fuel {
                    self.ignite(j)
                } else {
                    self.debris(start + ray * t, -ray, 5, 2)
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
    fn wound(&mut self, k: usize, d: V, contact: V) {
        // Keep the first flinch, sleeve stagger and fall on the existing
        // five-stage animation scale. Creature attacks use impact() separately.
        let amount = if self.guards[k].wounds == 0 { 1 } else { 2 };
        self.contact(k, d, amount, contact);
    }
    fn impact(&mut self, k: usize, d: V, amount: u8) {
        self.contact(k, d, amount, self.guards[k].p - d * 13.);
    }
    fn contact(&mut self, k: usize, d: V, amount: u8, contact: V) {
        let target = &mut self.guards[k];
        if target.state != State::Patrol {
            return;
        }
        let previous = target.wounds;
        target.previous_wounds = previous;
        target.wounds = (previous + amount).min(GUARD_HEALTH);
        let step = target.wounds;
        let at = target.p;
        target.hit_age = 0.;
        target.plant = at;
        let front = target.face.rot(V::dir(target.suit_angle(k)));
        let local = contact - at;
        let site = v(local.dot(front), local.dot(front.perp()));
        for i in previous..step.min(4) {
            target.contacts[i as usize] = site;
        }
        target.balance.strike(d, local, front.perp(), step);
        let side_axis = front.perp() * target.hit_side(2);
        target.stun = STAGGER_TIME;
        target.shaken = 2.25;
        if self.player.beast {
            target.committed = false;
        } else if !target.committed
            && (target.seen <= 0. || (target.salvo == 0 && previous == 0))
            && (target.p.y - self.player.p.y).abs() < 189.
            && self.world.clear(target.p, self.player.p)
        {
            target.last = self.player.p;
            target.seen = 1.4;
            // Begin the normal warning immediately so a facing guard can still
            // respond between the second stagger and the third hit.
            target.wait = WINDUP + 0.045 * target.kind as f32;
            target.salvo = 0;
        }
        if step == GUARD_HEALTH {
            self.splat(k, d, false, previous >= SLEEVE_HIT);
            return;
        }
        // Vary the lateral spread and release so the next hit is legible
        // even if the guard is pinned against a wall on an existing stain.
        let (size, side, push, pause) = match step {
            1 => (0.38, 0.44, 94., 0.012),
            2 => (0.50, -0.52, 108., 0.016),
            3 => (0.66, 0.64, 124., 0.021),
            _ => (0.84, -0.39, 133., 0.024),
        };
        target.shove = d * push;
        let pause = if amount > 1 {
            if step < SLEEVE_HIT {
                0.012
            } else {
                0.021
            }
        } else {
            pause
        };
        let flow = (d + d.perp() * side).unit();
        let tear = previous < SLEEVE_HIT && step >= SLEEVE_HIT;
        self.audio.at(
            if step < SLEEVE_HIT {
                Sound::Hit
            } else {
                Sound::Tear
            },
            at - self.player.p,
            1. + 0.046 * step as f32,
        );
        // Start under the struck side and carry the spray through the pose.
        let size = size * BLOOD_SCALE;
        let origin = at + front.perp() * (site.y.clamp(-9., 9.) * 0.7) + flow * 4.;
        self.splashes.push(Splash {
            p: origin,
            age: -IMPACT_LEAD,
            size,
            dir: flow,
            seed: self.rng.word(),
        });
        let start = self.chips.len();
        self.debris(origin, flow, if step < SLEEVE_HIT { 8 } else { 15 }, 0);
        for c in &mut self.chips[start..] {
            c.delay = IMPACT_LEAD;
            c.r *= size;
            c.speed = c.speed * size.sqrt();
        }
        if tear {
            // Release from the damaged shoulder. Keep the sleeve close to
            // its previous joint while its own momentum takes over.
            let socket = at + side_axis * 9. - front * 2.;
            self.debris(socket + side_axis * 4., (side_axis + d * 0.38).unit(), 1, 1);
            let sleeve = self.chips.last_mut().unwrap();
            sleeve.delay = IMPACT_LEAD;
            sleeve.angle = side_axis.y.atan2(side_axis.x) - 0.36;
            sleeve.speed = sleeve.speed * 0.74;
        }
        self.hitlag = self.hitlag.max(pause);
    }
    fn splat(&mut self, k: usize, d: V, blast: bool, lost_sleeve: bool) {
        let p = self.guards[k].p;
        self.guards[k].state = State::Gone;
        // Leave a short visual follow-through after removing the collider.
        self.guards[k].shove = d;
        if blast {
            self.guards[k].hit_age = REACTION_TIME;
        }
        self.audio.at(
            Sound::Finish,
            p - self.player.p,
            if blast { 0.56 } else { 1. },
        );
        self.splashes.push(Splash {
            p,
            dir: d,
            age: if blast { 0. } else { -IMPACT_LEAD },
            size: BLOOD_SCALE * if blast { 1.16 } else { 1.11 },
            seed: self.rng.word(),
        });
        let start = self.chips.len();
        // A finishing blow can skip the intermediate sleeve hit.
        self.debris(p, d.perp(), if lost_sleeve { 1 } else { 2 }, 1);
        self.debris(p, -d, 2, 3);
        self.debris(p, d, 21, 0);
        if !blast {
            for c in &mut self.chips[start..] {
                c.delay = IMPACT_LEAD;
            }
        }
        self.hitlag = 0.043;
    }
    fn hurt_player(&mut self, d: V) {
        if self.player.inv > 0. || self.death > 0. {
            return;
        }
        let wound = (PLAYER_HEALTH - self.player.hp) as usize;
        let lateral = self.player.face.perp();
        let from = -d.dot(lateral);
        let side = if from.abs() > 0.12 {
            from.signum()
        } else if wound % 2 == 0 {
            1.
        } else {
            -1.
        };
        self.player.wounds[wound] = side;
        self.player.hp -= 1;
        self.player.trail = 0.;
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
        let pos = self.player.p;
        let origin = pos + lateral * (side * 10.);
        self.debris(origin, d, 18, 0);
        if self.player.hp > 0 {
            // Start outside the silhouette, even when the runner stands still.
            // Reuse the spray seed to keep gameplay randomness unchanged.
            self.player.blood.push(Splash {
                p: origin,
                dir: (d + lateral * (side * 0.4)).unit(),
                age: 0.,
                size: (0.39 + 0.115 * wound as f32) * BLOOD_SCALE,
                seed: self.rng.0,
            });
        } else {
            self.death = STEP;
            self.player.blood.push(Splash {
                p: pos,
                dir: d,
                age: 0.,
                size: 1.24 * BLOOD_SCALE,
                seed: self.rng.word(),
            });
            self.debris(
                pos,
                d,
                2,
                if self.player.beast {
                    CREATURE_PAW
                } else {
                    RUNNER_BOOT
                },
            );
        }
    }
    fn ignite(&mut self, id: usize) {
        if !self.world.rocks[id].live || !self.world.rocks[id].fuel {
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
        self.blast_doors(p);
        if delta.len() < 68. && self.world.clear(p, self.player.p) {
            self.hurt_player(d)
        }
        for k in 0..self.guards.len() {
            let b = self.guards[k];
            if b.state == State::Patrol && (b.p - p).len() < 101. && self.world.clear(p, b.p) {
                self.splat(k, (b.p - p).unit(), true, b.wounds >= SLEEVE_HIT)
            }
        }
    }
    fn debris(&mut self, p: V, d: V, n: u32, color: u8) {
        for i in 0..n {
            let dir = if matches!(color, 1 | 3 | RUNNER_BOOT | CREATURE_PAW) {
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
                    1 | 3 | RUNNER_BOOT | CREATURE_PAW => self.rng.range(82., 133.),
                    2 | 4 => self.rng.range(45., 133.),
                    _ => self.rng.range(90., 450.),
                };
            let limb = matches!(color, 1 | 3 | RUNNER_BOOT | CREATURE_PAW);
            self.chips.push(Chip {
                delay: 0.,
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
        // Round away any sub-tick residue so pigment and detached parts
        // appear on the exact tick the pose exposes the new damage.
        let remaining = |t: f32| if t <= 1.5 * STEP { 0. } else { t - STEP };
        for guard in &mut self.guards {
            if guard.balance.side != 0. {
                guard.hit_age += STEP;
                guard.balance.tick(
                    guard.hit_age,
                    guard.plant - guard.p,
                    guard.shove.unit(),
                    guard.wounds,
                );
                if guard.hit_age >= SETTLE_TIME
                    || (guard.state == State::Gone && guard.hit_age >= REACTION_TIME)
                {
                    guard.balance = Balance::default();
                }
            }
        }
        self.traces.retain_mut(|t| {
            t.age += STEP;
            t.age < 0.21
        });
        for s in self.splashes.iter_mut().chain(&mut self.player.blood) {
            s.age = if s.age < 0. {
                -remaining(-s.age)
            } else {
                s.age + STEP
            };
        }
        for c in &mut self.chips {
            if c.delay > 0. {
                c.delay = remaining(c.delay);
                continue;
            }
            let limb = matches!(c.color, 1 | 3 | RUNNER_BOOT | CREATURE_PAW);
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

#[cfg(test)]
mod suit_tests {
    use super::*;

    #[test]
    fn stagger_carries_momentum_between_hits_and_settles() {
        let mut g = Game::new(3);
        let dir = v(1., 0.);
        let at = g.guards[0].p;
        let contact = at + v(-10., 5.);
        g.wound(0, dir, contact);
        for _ in 0..4 {
            g.animate_impact();
        }
        let early = g.guards[0].balance;
        assert!(early.sway.x > early.hood.x && early.hood.x > 0.);
        for _ in 4..12 {
            g.animate_impact();
        }
        let peak = g.guards[0].balance;
        assert!(peak.sway.x > early.sway.x);
        assert_eq!(peak.feet.iter().filter(|p| p.len2() > 1.).count(), 1);
        for _ in 12..24 {
            g.animate_impact();
        }
        let moving = g.guards[0].balance;
        assert!(moving.sway.x > 1. && moving.turn.abs() > 0.04);
        g.wound(0, dir, contact);
        let next = g.guards[0].balance;
        assert_eq!(moving.sway, next.sway);
        assert_eq!(moving.turn, next.turn);
        assert_eq!(moving.feet, next.feet);
        assert_eq!(moving.lead, -next.lead);
        assert!(next.velocity.x > moving.velocity.x);
        for _ in 0..100 {
            g.animate_impact();
        }
        let rest = g.guards[0].balance;
        assert_eq!(rest.sway, O);
        assert_eq!(rest.turn, 0.);
        assert_eq!(rest.feet, [O; 2]);
    }

    #[test]
    fn each_impact_leads_the_burst_by_four_ticks() {
        let mut game = Game::new(3);
        for (before, after) in [(0, 1), (1, SLEEVE_HIT), (SLEEVE_HIT, GUARD_HEALTH)] {
            let p = game.guards[0].p;
            let first = game.chips.len();
            game.wound(0, v(1., 0.), p + v(-10., 6.));
            for _ in 0..4 {
                let guard = game.guards[0];
                assert!(guard.stagger() > 0.);
                assert_eq!(guard.visible_wounds(), before);
                assert!(game.splashes.last().unwrap().age < 0.);
                assert!(game.chips[first..].iter().all(|c| c.delay > 0.));
                game.animate_impact();
            }
            assert_eq!(game.guards[0].visible_wounds(), after);
            assert_eq!(game.splashes.last().unwrap().age, 0.);
            assert!(game.chips[first..].iter().all(|c| c.delay == 0.));
        }
    }

    #[test]
    fn a_turn_keeps_the_worn_sleeve_on_its_original_side() {
        for side in [-1., 1.] {
            let mut g = Game::new(3);
            let front = g.guards[0].face.rot(V::dir(g.guards[0].suit_angle(0)));
            let out = front.perp() * side;
            let at = g.guards[0].p;
            for _ in 0..2 {
                g.wound(0, -out, at + out * 13.);
            }
            let sleeve = g.chips.iter().find(|c| c.color == 1).unwrap();
            assert!((sleeve.p - at).dot(out) > 8.);
            assert!(sleeve.speed.dot(out) > 0.);
            g.guards[0].face = -g.guards[0].face;
            assert_eq!(g.guards[0].hit_side(0), side);
            assert!(g.guards[0].lost_arm(side));
            assert!(!g.guards[0].lost_arm(-side));
            assert_eq!(g.chips.iter().filter(|c| c.color == 1).count(), 1);
            g.wound(0, -out, at + out * 13.);
            assert_eq!(g.guards[0].hit_side(3), -side);
            assert_eq!(g.guards[0].state, State::Gone);
            assert_eq!(g.chips.iter().filter(|c| c.color == 1).count(), 2);
        }
    }
}

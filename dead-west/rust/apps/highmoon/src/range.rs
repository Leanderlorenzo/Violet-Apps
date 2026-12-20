//! Deterministic combat. Things are positioned by their centre of mass, in phone pixels.
//! The simulation advances at 120 Hz, independently of drawing and of sound.
use crate::{
    book::*,
    ink::{noise, rnd},
};
use std::f32::consts::TAU;
pub const ZOOM: f32 = 0.80;
pub const HALF_X: f32 = 360. / ZOOM;
pub const HALF_Y: f32 = 800. / ZOOM;
pub const START: V = V(360., 814.);
pub const FEET: f32 = 53.;
pub const STEP: f32 = 1. / 120.;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V(pub f32, pub f32);
impl std::ops::Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
}
impl std::ops::Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1)
    }
}
impl std::ops::Mul<f32> for V {
    type Output = Self;
    fn mul(self, t: f32) -> Self {
        Self(self.0 * t, self.1 * t)
    }
}
pub const ZERO: V = V(0., 0.);
impl V {
    pub fn len(self) -> f32 {
        (self.0 * self.0 + self.1 * self.1).sqrt()
    }
    pub fn unit(self) -> Self {
        self * (1. / self.len().max(0.0001))
    }
    pub fn angle(self) -> f32 {
        self.1.atan2(self.0)
    }
    pub fn dir(a: f32) -> Self {
        Self(a.cos(), a.sin())
    }
    pub fn on_screen(self, center: V, border: f32) -> bool {
        let d = self - center;
        d.0.abs() <= HALF_X + border && d.1.abs() <= HALF_Y + border
    }
    pub fn normal(self) -> Self {
        Self(-self.1, self.0)
    }
    pub fn side(self) -> f32 {
        if self.0 < 0. {
            -1.
        } else {
            1.
        }
    }
    pub fn bearing(self) -> i8 {
        (self.0 * 100. / self.len().max(120.)) as i8
    }
    pub fn local_angle(self) -> f32 {
        self.1.atan2(self.0.abs())
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Stop(u8),
    Tap,
    Shot(usize),
    Human(i8, bool),
    Claws(i8, u8, usize),
    Snarl(i8, usize),
    Cry(i8, u8),
    Tread(i8, u8, u8),
    Distant(usize, i8, u8),
    Rush(i8),
    Reload,
    Handle(usize, u16),
    Settle(usize),
    Voice(i8, usize, u8), // family, distress / fury / death
    Land(i8, bool),
    Click,
    Hit(i8),
    Crit(i8),
    Block,
    Damage,
    Alarm,
    Rustle,
    Snare,
    Gulp,
    Foe(i8),
    Blast,
    Gift,
    Buy,
    Fail,
    Death,
    Clear,
    Boss,
    Step,
    Hoof(u8),
    Nicker,
    Rupture(bool, i8),
    Weight(u8),
    Groundfall,
    Gather,
}
/// Captured on impact so a settings change cannot resize ink already in flight.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InkLoad {
    Creature,
    Person(u8),
}
impl InkLoad {
    pub fn for_role(outlaw: u8, amount: u8) -> Self {
        if outlaw == 0 {
            Self::Creature
        } else {
            Self::Person(amount)
        }
    }
    pub fn spread(self) -> f32 {
        match self {
            Self::Person(0) => 0.66,
            Self::Person(1) => 0.90,
            _ => 1.,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Art {
    Organ,
    Dust,
    Chip,
    Impact(u32, bool),
    Spray(bool, bool, InkLoad),
    Wake(usize, bool),
    Casing(usize),
    Boom(f32),
    Ring,
    Shield,
    Slash,
    Print,
    Heal,
}
#[derive(Clone, Copy, Debug)]
pub struct Fx {
    pub a: Art,
    pub p: V,
    pub d: V,
    pub time: f32,
    pub life: f32,
    pub salt: u32,
}
impl Fx {
    pub fn ink_load(&self) -> InkLoad {
        match self.a {
            Art::Spray(_, _, load) => load,
            _ => InkLoad::Creature,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Breed {
    #[default]
    Common,
    Matron,
    Hopper,
    Shade,
    Weaver,
}

#[derive(Clone, Copy, Debug)]
pub struct Enemy {
    pub wound:u8,
    pub wounded_at:f32,
    pub pull:f32,
    pub saddle: Option<crate::horse::Horse>,
    pub last_volley: Option<u32>,
    pub rush: f32,
    pub breed: Breed,
    pub outlaw: u8,
    pub badge: u8,
    pub soles: crate::tread::Gait,
    pub lurk: f32,
    pub travel: f32,
    pub brood_call: u8,
    pub motion: crate::stride::Stride,
    pub cuts: [[V; 2]; 10],
    pub samples: usize,
    pub(crate) path_cooldown: f32,
    progress: f32,
    unseen: f32,
    pub(crate) checkpoint: V,
    pub(crate) detour: Option<V>,
    pub k: usize,
    pub id: u32,
    pub p: V,
    pub vel: V,
    pub dir: V,
    pub max: f32,
    pub hp: f32,
    pub wait: f32,
    pub charge: f32,
    pub wind: f32,
    pub dash: f32,
    pub hit: f32,
    pub response: u8,
    pub second: f32,
    pub flare: f32,
    pub critical: bool,
    pub injured: usize,
    bleed: f32,
    pub stagger: f32,
    pub fury: f32,
    pub recoil: f32,
    pub cycle: f32,
    pub slow: f32,

    pub step: f32,
    pub pattern: u32,
    pub connected: bool,
    pub born: f32,
    pub side: f32,
    pub knock: V,
    pub impulse: V,
}
const SPEED: [f32; 32] = [
    1550., 1370., 1660., 2050., 1190., 1780., 1630., 1560., 1270., 1920., 1480., 1830., 1150., 1720.,
    1928., 1790., 1580., 1920., 790., 1675., 1760., 1740., 2150., 1010., 1520., 1250., 1690., 1120.,
    1550., 940., 1440., 1530.,
];
impl Enemy {
    pub fn timbre(&self) -> usize {
        if self.outlaw != 0 {
            return 11 + (self.outlaw.saturating_sub(4) % 5) as usize;
        }
        match crate::rig::brood(self.k, self.id) {
            3 => 9,
            4 => 10,
            _ => self.k.saturating_sub(1).min(8),
        }
    }
    pub fn wounds(&self) -> usize {
        let ratio = self.hp / self.max;
        if self.k >= 7 {
            return usize::from(ratio <= 0.51);
        }
        if ratio <= 0.19 {
            3
        } else if ratio <= 0.37 {
            2
        } else if ratio <= 0.58 {
            1
        } else {
            0
        }
    }
    pub fn drag_factor(&self) -> f32 {
        let pulse = (self.cycle * 2.).sin();
        if self.k >= 7 {
            return 1.;
        }
        match self.wounds() {
            1 => 0.72 + 0.13 * pulse,
            2 => 0.41 + 0.15 * pulse,
            3 => 0.155 + 0.1 * pulse,
            _ => 1.,
        }
    }
    pub fn scale(&self) -> f32 {
        if self.outlaw > 0 {
            return crate::boots::SIZE;
        }
        match self.breed {
            Breed::Hopper => return 0.89,
            Breed::Matron => return 2.19,
            Breed::Shade => return 1.58,
            Breed::Weaver => return 1.02,
            _ => {}
        }
        match crate::rig::brood(self.k, self.id) {
            3 => return 1.09,
            4 => return 1.27,
            1 => return 0.86 + 0.13 * rnd(self.id + 6),
            2 => return 1.13 + 0.10 * rnd(self.id + 3),
            _ => {}
        }
        [1.34, 1.80, 2.26, 1.89, 1.81, 1.97, 1.83, 2.49, 2.71, 2.52][self.k]
            * (1. + 0.065 * rnd(self.id + 87))
    }
    pub fn radius(&self) -> f32 {
        if self.outlaw > 0 {
            return 25.;
        }
        match self.breed {
            Breed::Matron => return 46.,
            Breed::Hopper | Breed::Weaver => return 22.,
            _ => {}
        }
        match crate::rig::brood(self.k, self.id) {
            3 => return 21.,
            4 => return 28.,
            1 => return 18.,
            2 => return 25.,
            _ => {}
        }
        [18., 31., 36., 31., 37., 37., 36., 51., 61., 62.][self.k]
    }
    pub fn aim(&self) -> f32 {
        if self.wind > 0. {
            1. - self.wind / self.charge
        } else {
            0.
        }
    }
    pub fn span(&self) -> f32 {
        match crate::rig::brood(self.k, self.id) {
            3 => 0.76,
            4 => 0.92,
            1 => 0.39,
            2 => 0.66,
            _ => [0., 0.59, 0.64, 0.57, 0.89, 0.87, 0.72, 0.91, 0.93, 0.97][self.k],
        }
    }
    pub fn sweep(&self) -> bool {
        self.k >= 7 && self.pattern % 3 == 1
    }
    pub fn active(&self) -> bool {
        self.born <= 0. && self.lurk <= 0. && self.hp > 0.
    }
}
#[derive(Clone, Debug)]
pub struct Shot {
    pub volley: u32,
    pub track: crate::pulse::Track,
    pub origin: V,
    pub p: V,
    pub v: V,
    pub power: f32,
    pub crit: bool,
    pub left: i32,
    pub bounce: u8,
    pub life: f32,
    pub hits: Vec<u32>,
}
pub struct Nest {
    pub from: V,
    pub at: V,
    pub age: f32,
}
pub struct Fight {
    pub below: bool,
    pub meal: Option<crate::hunger::Meal>,
    pub chew_wait: f32,
    pub boot_wait: f32,
    pub acting: crate::acting::Acting,
    pub hearts: u32,
    pub spatter: u8,
    pub people_ink: u8,
    pub prize: u8,
    pub claw_wait: f32,
    pub nests: Vec<Nest>,
    pub silk: f32,
    pub bag: crate::trail::Bag,
    pub last_pose: Vec<(u32, crate::rig::Body, Option<crate::tread::Figure>)>,
    pub stains: Vec<crate::fall::Stain>,
    pub pulse: V,
    pub beat_left: f32,
    pub falls: Vec<crate::fall::Fall>,
    pub traces: Vec<crate::stride::Trace>,
    pub t: Ticket,
    pub g: Gun,
    pub time: f32,
    pub hero: V,
    pub camera: V,
    pub velocity: V,
    pub push: V,
    pub impact: V,
    pub ground: usize,
    pub aim: V,
    pub grip: f32,

    pub run: f32,
    pub gait: f32,
    pub moving: f32,
    pub cool: f32,
    pub recoil: f32,
    pub ammo: i32,
    pub reload: f32,
    pub fired: u32,
    pub shield: u8,
    pub hurt: f32,
    pub safe: f32,
    pub flash_age: f32,
    pub rooks: Vec<(i32, i32, f32)>,
    pub frozen: f32,
    pub shake: f32,
    pub foes: Vec<Enemy>,
    pub incoming: Vec<crate::posse::Spur>,
    pub rider: u8,
    pub charged: bool,
    pub shots: Vec<Shot>,
    pub patch: crate::plant::Patch,
    pub caught: Option<crate::plant::Catch>,
    pub hunt: crate::monument::Terrain,
    pub terrain: crate::monument::Terrain,
    pub style: u8,
    pub muzzle: u8,
    pub marker: u8,
    pub print: Print,
    pub horror: bool,
    pub wounds: u32,
    pub fx: Vec<Fx>,
    pub cues: Vec<Cue>,
    pub pending: u32,
    pub spawned: u32,
    pub next: f32,
    pub done: f32,
    pub money: u32,
    pub frags: u32,
    pub dead: f32,
    pub rng: u32,
    pub boss: usize,
    pub last: usize,
    pub horse: crate::horse::Horse,
    pub loose: Vec<(crate::horse::Horse, V)>,
    pub boots: crate::boots::Walk,
    pub target: Option<u32>,
    pub momentum: u32,
    pub combo: f32,
}
fn tick(x: &mut f32, d: f32) {
    *x = (*x - d).max(0.)
}
impl Fight {
    pub fn new(t: Ticket) -> Self {
        let g = t.stat();
        let w = t.wave;
        let boss = if !t.ambush && !t.horde && w % 10 == 0 {
            7 + ((w / 10 - 1) % 3) as usize
        } else {
            0
        };
        let total = if t.horde {
            20
        } else if t.ambush {
            10
        } else if boss > 0 {
            1
        } else {
            (4 + w * 2 + w / 3).min(36)
        };
        let shield = t.buffs[6];
        let rng = noise(t.seed ^ w.wrapping_mul(3191));
        let ground = crate::land::field(t.seed, 1 + (w - 1) / 10);
        let mut f = Self {
            below: false,
            hearts: 0,
            spatter: 0,
            people_ink: 1,
            prize: 0,
            claw_wait: 0.,
            last_pose: vec![],
            stains: vec![],
            pulse: ZERO,
            beat_left: 0.,
            falls: vec![],
            nests: vec![],
            silk: 0.,
            traces: vec![],
            t,
            g,
            time: 0.,
            hero: START,
            camera: START,
            velocity: ZERO,
            push: ZERO,
            impact: ZERO,
            ground,
            aim: V(1., -0.34),
            grip: 1.,

            run: 0.,
            gait: 0.,
            moving: 0.,
            cool: 0.,
            meal: None,
            chew_wait: 0.,
            boot_wait: 0.,
            acting: Default::default(),
            recoil: 0.,
            ammo: g.cap,
            reload: 0.,
            fired: 0,
            shield,
            hurt: 0.,
            safe: 0.,
            flash_age: 10.,
            rooks: Vec::new(),
            frozen: 0.,
            shake: 0.,
            foes: vec![],
            incoming: vec![],
            rider: 0,
            charged: false,
            shots: vec![],
            hunt: Default::default(),
            terrain: Default::default(),
            patch: Default::default(),
            caught: None,
            style: 2,
            muzzle: 9,
            marker: 0,
            print: Print::default(),
            horror: false,
            bag: Default::default(),
            wounds: 0,
            fx: vec![],
            cues: vec![],
            pending: total,
            spawned: 0,
            next: 0.025,
            done: 0.,
            money: 0,
            frags: 0,
            dead: 0.,
            rng,
            boss,
            last: 0,
            horse: crate::horse::Horse::new(START),
            loose: vec![],
            boots: Default::default(),
            target: None,
            momentum: 0,
            combo: 0.,
        };
        f.hunt.build(START, &f.t, ground, true);
        f.terrain.refresh(START, &f.t, ground);
        f.settle_roots();
        f.stable();
        if boss != 0 {
            f.cues.push(Cue::Boss);
            f.aim = V(0.65, -0.76)
        }
        f.acting.advance(0., f.aim.1);
        f
    }
    /// Resolve the exposure from world space. No clock reset at a town boundary.
    pub fn dread(&self) -> f32 {
        if self.below {
            return 1.;
        }
        if self.t.blackout {
            return 1.;
        }
        if self.t.midnight || self.t.horde {
            return 0.;
        }
        if self.horror || (self.t.ambush && !self.t.noon) || self.boss != 0 {
            return 1.;
        }
        let mut nearest = f32::MAX;
        for i in 3..crate::homestead::TOWNS.len() {
            let d = self.hero + crate::plant::BOOTS - crate::homestead::centre(i);
            nearest = nearest.min(d.0 * d.0 + d.1 * d.1);
        }
        if nearest >= 1000. * 1000. {
            return 0.;
        }
        1. - crate::graphite::smooth(570., 1000., nearest.sqrt())
    }
    pub fn dark(&self) -> f32 {
        if self.below {
            return 1.;
        }
        if self.t.midnight || self.t.horde {
            return 1.;
        }
        let t = self.t.clock as f32 / 120.;
        let u = ((t - 24.) / 16.).min((88. - t) / 14.).clamp(0., 1.);
        let base = u * u * (3. - 2. * u);
        base + (1. - base) * self.dread()
    }
    pub fn light_radius(&self) -> f32 {
        if self.below {
            return 269.;
        }
        let progress = if self.t.midnight || self.t.horde {
            0.55 - 0.24 * (self.time * 0.23).cos()
        } else {
            ((self.t.clock as f32 / 120. - 40.) / 34.).clamp(0., 1.)
        };
        let ordinary = 592. - progress * progress * (3. - 2. * progress) * 134.;
        ordinary + (339. + if self.boss != 0 { 34. } else { 0. } - ordinary) * self.dread()
    }
    pub fn revealed(&self, p: V) -> bool {
        let dark = self.dark();
        if dark < 0.01 {
            return true;
        }
        let r = p - self.hero;
        let v = V(r.0, r.1 * 0.86);
        let limit = self.light_radius() * (0.94 + 1.58 * (1. - dark));
        v.0 * v.0 + v.1 * v.1 < limit * limit
    }
    pub fn region(&self) -> usize {
        ((self.t.wave - 1) / 10 % 3) as usize
    }
    pub fn random(&mut self) -> f32 {
        self.rng = noise(self.rng);
        rnd(self.rng)
    }
    pub(crate) fn fx(&mut self, a: Art, p: V, d: V, life: f32) {
        let salt = noise(self.rng ^ (self.fx.len() as u32 * 17) ^ self.time.to_bits());
        if self.fx.len() >= 170 {
            self.fx.remove(0);
        }
        self.fx.push(Fx {
            a,
            p,
            d,
            time: 0.,
            life,
            salt,
        })
    }
    // A fixed budget of five turned, three riders and two stalkers per
    // street. The three riders arrive together. Both ambush windows vary.
    pub fn dead_run_entry(&mut self) {
        if self.t.horde {
            // Use the remaining budget so a ranch restore resumes the same formation.
            let seed = noise(self.t.seed ^ self.t.wave.wrapping_mul(8317));
            let slot = 20 - self.pending;
            if slot == 3 + seed % 5 && self.pending >= 2 {
                self.posse(2);
                self.pending -= 2;
                self.next = 1.74;
            } else {
                if slot == 11 + (seed >> 9) % 8 {
                    self.spawn([5, 3, 6, 1][self.t.wave as usize % 4]);
                    let e = self.foes.last_mut().unwrap();
                    e.rush = -1.;
                    e.wait = 0.17;
                } else {
                    self.turned(4 + ((slot + seed % 5) % 5) as u8);
                }
                self.pending -= 1;
                self.next = (0.93 - 0.03 * self.t.wave.min(14) as f32) * (0.76 + 0.44 * self.random());
            }
            return;
        }

        let i = self.spawned;
        let wave = self.t.wave;
        let seed = noise(self.t.seed ^ wave.wrapping_mul(541));
        if self.t.noon {
            // Three whole posses per ten, with a single intruder between them.
            if self.pending % 10 == 7 || self.pending < 3 {
                self.spawn([3, 6, 1, 5, 2][(wave as usize - 1) % 5]);
                // Track the flank of the first gang from beyond the frame.
                // Even if the gang is gone, enter from the normal spawn point.
                if self.t.midnight || self.t.horde {
                    if let Some(p) = self
                        .foes
                        .iter()
                        .find(|e| e.outlaw == 1 && e.hp > 0.)
                        .map(|e| e.p)
                    {
                        let axis = (p - self.camera).unit();
                        for dist in [110., 190., 280., 360., 470., 590.] {
                            let at = p + axis * dist + axis.normal() * 46.;
                            if !at.on_screen(self.camera, 190.) && self.hunt.slide(at, 48.) == at {
                                let e = self.foes.last_mut().unwrap();
                                e.p = at;
                                e.checkpoint = at;
                                e.dir = (self.hero - at).unit();
                                break;
                            }
                        }
                    }
                }
                let e = self.foes.last_mut().unwrap();
                if self.t.midnight || self.t.horde {
                    // An adult hunter stays up long enough for the rider to
                    // choose whether to let a feeding finish or intervene.
                    e.max = e.max.max(138. + (wave - 1) as f32 * 9.);
                    e.hp = e.max;
                }
                e.rush = -1.;
                e.wait = 0.13;
                self.pending -= 1;
            } else {
                self.gang();
                self.pending -= 3;
            }
            self.next = if self.t.midnight && self.pending % 10 == 7 {
                1.24
            } else if self.t.midnight && self.pending % 10 == 6 {
                3.24
            } else if self.pending % 10 == 6 {
                1.48
            } else {
                3.52 - wave as f32 * 0.13
            };
            return;
        }
        if i == 3 && self.pending >= 3 {
            self.gang();
            self.pending -= 3;
        } else {
            if i == 1 + seed % 2 || i == 6 + (seed >> 5) % 4 {
                let k = [3, 5, 1, 6, 2][((i + wave) % 5) as usize];
                self.spawn(k);
                let e = self.foes.last_mut().unwrap();
                e.rush = -1.;
                e.wait = 0.16;
                e.max = (43. + wave as f32 * 6.).min(e.hp * 1.24);
                e.hp = e.max;
            } else {
                self.turned(4 + ((i + wave + (seed >> 12)) % crate::revenant::COUNT as u32) as u8);
            }
            self.pending -= 1;
        }
        // A quiet pocket before the second rush. No visible teleport.
        self.next = match self.spawned {
            1 => 1.12,
            3 => 1.25,
            6 => 2.1,
            8 => 1.5,
            _ => 0.86,
        } * (1.03 - 0.052 * wave as f32);
    }
    pub(crate) fn scatter_rooks(&mut self, at: V) {
        crate::homestead::poles(at, |i, j| {
            if crate::homestead::flock(i, j)
                && (crate::homestead::post(i, j) + V(133., 0.) - at).len() < 688.
                && !self.rooks.iter().any(|r| (r.0, r.1) == (i, j))
            {
                self.rooks.push((i, j, self.time));
                self.cues.push(Cue::Rustle);
            }
        });
    }
    pub fn spawn(&mut self, forced: usize) {
        let w = self.t.wave;
        let k = if forced > 0 {
            forced
        } else {
            let kinds: &[usize] = if self.dark() > 0.64 {
                &[3, 5, 1, 3, 6, 5, 2, 4, 5, 3]
            } else if w == 1 {
                &[1, 2, 1, 6, 2, 4, 1, 2]
            } else {
                &[4, 1, 6, 2, 1, 2, 4, 6, 1, 2]
            };
            kinds[(self.spawned as usize
                + if w > 2 {
                    (self.random() * 3.) as usize
                } else {
                    0
                })
                % kinds.len()]
        };
        let dark = self.dark() > 0.61;
        let has_mother = self
            .foes
            .iter()
            .any(|e| e.breed == Breed::Matron && e.hp > 0.);
        let shade = if forced == 0
            && dark
            && (k == 5 || self.spawned % 7 == 4)
            && !self.foes.iter().any(|e| e.lurk > 0.)
        {
            self.terrain.corner(self.hero).or_else(|| {
                if k == 5 {
                    self.terrain.lair(self.hero)
                } else {
                    None
                }
            })
        } else {
            None
        };
        let (k, breed) = if forced != 0 {
            (k, Breed::Common)
        } else if shade.is_some() {
            (5, Breed::Shade)
        } else if w >= 2 && !has_mother && (self.foes.len() >= 3 || (self.spawned == 1 && w >= 3)) {
            (4, Breed::Matron)
        } else if w >= 2 && self.spawned % 5 == 3 {
            (2, Breed::Weaver)
        } else if self.spawned == 7 && w > 1 {
            // Leave one ordinary trapjaw slot for the first Bellows.
            // The skipjack cadence would otherwise take its place.
            (2, Breed::Common)
        } else if self.spawned % 5 == 2 || (w > 1 && self.spawned % 7 == 4) {
            (6, Breed::Hopper)
        } else if k == 4 && w < 3 {
            (1, Breed::Common)
        } else {
            (k, Breed::Common)
        };
        let k = if breed == Breed::Common && forced == 0 && self.spawned > 0 && self.spawned % 6 != 4 {
            if matches!((self.spawned + 1) % 4, 2 | 3) {
                1
            } else {
                2
            }
        } else {
            k
        };
        self.spawned += 1;
        // Allocate space for the whole silhouette outside the viewport,
        // including the boss, its shadow, motion of the camera and foot spread.
        let ordinal = self.spawned - 1;
        let mut p;
        let mut attempt = 0;
        loop {
            let side = if (ordinal + attempt) % 2 == 0 {
                -1.
            } else {
                1.
            };
            let v = if ordinal % 5 == 2 && attempt < 7 {
                V((self.random() - 0.5) * 780., side * (HALF_Y + 286.))
            } else {
                let y = if ordinal == 0 {
                    (self.random() - 0.5) * 585.
                } else {
                    (self.random() - 0.5) * 1700.
                };
                V(side * (HALF_X + if k >= 7 { 294. } else { 231. }), y)
            };
            p = self.camera + v;
            if self.hunt.slide(p, 72.) == p
                && (ordinal != 0 || attempt > 6 || self.terrain.trace(self.hero, p, 19.).is_none())
                && self.foes.iter().all(|e| (e.p - p).len() > 135.)
            {
                break;
            }
            attempt += 1;
            if attempt > 24 {
                p = self.camera + V(side * (HALF_X + 302.), 0.);
                break;
            }
        }
        if let Some(at) = shade {
            p = at;
        }
        if forced == 0 && has_mother && shade.is_none() {
            // A litter enters from the same edge as its mother. Never teleport a visible child.
            if let Some(m) = self
                .foes
                .iter()
                .find(|e| e.breed == Breed::Matron && !e.p.on_screen(self.camera, 186.))
            {
                let q = m.p
                    + V(
                        (ordinal % 3) as f32 * 43.,
                        if ordinal % 2 == 0 { 124. } else { -124. },
                    );
                if !q.on_screen(self.camera, 220.) && self.hunt.slide(q, 57.) == q {
                    p = q;
                }
            }
        }
        let lineage = crate::rig::brood(k, self.spawned);
        let hp = match lineage {
            3 => 49.,
            4 => 81.,
            1 => 33.,
            2 => 48.,
            _ => [0., 62., 54., 71., 111., 89., 57., 835., 1025., 1130.][k],
        } * (1. + (w - 1) as f32 * 0.087 + ((w - 1) / 10) as f32 * 0.19);
        let hp = match breed {
            Breed::Matron => hp * 1.23,
            Breed::Hopper => hp * 0.58,
            Breed::Weaver => hp * 0.78,
            _ => {
                if k >= 7 {
                    hp * 1.24
                } else {
                    hp
                }
            }
        };
        let wait = if k >= 7 {
            1.1
        } else {
            0.4 + self.random() * 0.65
        };
        let cycle = self.random() * TAU;
        let side = if self.spawned % 2 == 0 { 1. } else { -1. };
        if self.below {
            p = crate::basin::spawn(self.camera, self.rng);
        }
        self.foes.push(Enemy {
            wound:0,wounded_at:0.,pull:0.,
            saddle: None,
            rush: 0.,
            outlaw: 0,
            badge: 0,
            soles: Default::default(),
            breed,
            travel: 0.,
            brood_call: 0,
            lurk: if shade.is_some() { 5.6 } else { 0. },
            motion: Default::default(),
            cuts: [[p; 2]; 10],
            samples: 0,
            path_cooldown: 0.,
            progress: 0.,
            unseen: 0.,
            checkpoint: p,
            detour: None,
            k,
            id: self.spawned,
            p,
            vel: ZERO,
            dir: (self.hero - p).unit(),
            max: hp,
            hp,
            wait,
            charge: 1.,
            wind: 0.,
            dash: 0.,
            hit: 0.,
            response: 2,
            second: 0.,
            flare: 0.,
            critical: false,
            injured: 0,
            bleed: 0.,
            stagger: 0.,
            fury: 0.,
            last_volley: None,
            recoil: 0.,
            cycle,
            slow: 0.,

            step: 0.,
            pattern: 0,
            connected: false,
            knock: ZERO,
            impulse: ZERO,
            born: 0.,
            side,
        });
    }
    pub fn start_reload(&mut self) {
        if self.caught.is_some() {
            return;
        }
        if self.ammo < self.g.cap && self.reload <= 0. && self.done == 0. && self.dead == 0. {
            self.reload = self.g.reload;
            self.cues
                .push(Cue::Handle(self.t.gun, (self.g.reload * 1000.) as u16));
        }
    }
    // Preserve handedness across the vertical centre line, even when aim
    // jitters between two targets. The barrel remains on the true bearing.
    pub fn hand(&self) -> f32 {
        if self.aim.0.abs() > 0.175 {
            self.aim.side()
        } else {
            self.grip
        }
    }
    fn shoot(&mut self) {
        let g = self.g;
        let id = self.t.gun;
        let b = self.t.buffs;
        self.ammo -= 1;
        self.fired += 1;
        self.cool = if id == 17 {
            g.gap * (1. + 1.27 * (1. - (g.cap - self.ammo) as f32 / 9.).max(0.))
        } else if id == 13 && self.ammo == g.cap - 1 {
            0.047
        } else if matches!(id, 6 | 21) && self.fired % 3 != 0 {
            g.gap * 0.15
        } else if matches!(id, 11 | 26) {
            g.gap * (0.39 + 0.61 * self.ammo as f32 / g.cap as f32)
        } else {
            g.gap
        };
        self.acting.weapon = id;
        self.acting.fire(self.rider, self.cool);
        self.acting.offhand = self.fired % 2 == 0;
        self.recoil = 1.;
        self.flash_age = 0.;
        self.scatter_rooks(self.hero);
        let quickdraw = std::mem::take(&mut self.charged);
        let crit = (self.t.seal == 1 && self.ammo == g.cap - 1)
            || (id == 15 && self.fired % 8 == 0)
            || quickdraw
            || (id == 0 && self.fired % 6 == 0)
            || (id == 24 && self.ammo == 0)
            || (id == 28 && self.ammo == g.cap - 1)
            || (id == 31 && self.fired % 3 == 0)
            || self.random()
                < 0.128 + 0.09 * b[5] as f32 + if self.t.mods & 2 != 0 { 0.18 } else { 0. };
        let dmg = g.dmg
            * (if crit {
                if self.t.path(5) {
                    3.
                } else {
                    2.
                }
            } else {
                1.
            })
            * (if self.ammo == 0 {
                1. + b[12] as f32
            } else {
                1.
            });
        let v = self.aim.unit();
        let base = self.hero + V(0., -6.);
        let side = self.hand();
        let (x, y) = crate::cast::grasp(id, v.1.atan2(v.0 * side));
        let wrist = self.hero
            + if self.horse.aboard() {
                self.horse.rider_offset()
            } else {
                ZERO
            }
            + V(side * (x + 1.), y - 16.) * crate::boots::SIZE
            + v * (3. * crate::boots::SIZE)
            - v.normal() * (side * 3. * crate::boots::SIZE);
        let (sx, sy) = crate::cast::socket(id, v.1.atan2(v.0 * side));
        let offset = if id == 16 && self.fired % 2 == 0 {
            let (dx, dy) = crate::cast::twin_wrist(v.1.atan2(v.0 * side));
            V(dx * side, dy) * crate::boots::SIZE
        } else {
            ZERO
        };
        let tip = wrist + offset + v * (sx * 1.34) + v.normal() * (sy * 1.34 * side);
        let goal = self
            .target
            .and_then(|tag| self.foes.iter().find(|e| e.id == tag))
            .map_or(290., |e| (e.p - base).len());
        // Trace the centre to the tip as well for targets inside the reach of the drawing.
        let start = if goal > 112. { tip } else { base + v * 7. };
        let sight = (base + v * goal - start).unit();

        if !matches!(id, 18 | 23 | 27 | 29 | 31) {
            let at = wrist + offset;
            let floor = self.hero.1 + crate::plant::BOOTS.1 - at.1;
            self.fx(Art::Casing(id), at, V(-side, floor), 0.64);
        }
        let force = match id {
            1 | 3 | 8 | 12 | 22 | 25 => 96.,
            19 => 111.,
            21 | 24 | 26 | 28 | 30 => 25.,
            17 => 34.,
            14 | 15 => 25.,
            16 => 15.,
            18 => 9.,
            _ => 0.,
        };
        self.push = self.push - v * force;
        self.cues.push(Cue::Shot(id));
        if self.beat_left < 0.045 {
            self.pulse = v * (-0.81);
            self.beat_left = 0.138;
        }
        self.shake = self.shake.max(
            [
                0.41, 0.97, 0.24, 0.86, 0.44, 0.12, 0.22, 0.51, 1.05, 0.79, 0.38, 0.13, 0.52, 0.11,
                0.51, 0.14, 0.28, 0.2, 0.13, 0.43, 0.16, 0.28, 0.57, 0.06, 0.34, 0.61, 0.17, 0.31,
                0.38, 0.16, 0.27, 0.22,
            ][id],
        );
        if let Some(point) = self.terrain.trace(base, start, 2.) {
            self.fx(Art::Chip, point, v * (-1.), 0.31);
            if self.ammo == 0 {
                self.start_reload()
            }
            return;
        }
        // Each additional pellet keeps its own flight and piercing history.
        for j in 0..g.pellets + b[9] as i32 + i32::from(self.t.path(0) && self.ammo == g.cap - 1) {
            let side = j >= g.pellets;
            let spread = if side {
                (j - g.pellets + 1) as f32 * 0.023 * if j % 2 == 0 { 1. } else { -1. }
            } else if g.pellets > 1 {
                g.spread * ((j as f32 + self.random()) / g.pellets as f32 * 2. - 1.)
            } else {
                g.spread * (self.random() * 2. - 1.)
            };
            let vel = V::dir(sight.angle() + spread) * SPEED[id];
            self.shots.push(Shot {
                volley: self.fired,
                track: Default::default(),
                origin: start,
                p: start,
                v: vel,
                power: dmg,
                crit,
                left: g.pierce + if id == 6 && self.fired % 3 == 0 { 1 } else { 0 },
                bounce: b[15]
                    + u8::from(self.t.path(7))
                    + u8::from(self.rider == 3 && self.fired % 3 == 0)
                    + if matches!(id, 10 | 27) { 2 } else { 0 },
                life: if id == 18 { 0.41 } else { 2.1 },
                hits: Vec::new(),
            })
        }
        if self.ammo == 0 {
            self.start_reload()
        }
    }
    fn plant_boot(&mut self, d: f32) {
        if self.horse.aboard() {
            return;
        }
        if let Some(foot) = self.boots.step(self.hero + crate::plant::BOOTS, d) {
            let dir = self.velocity.unit();
            self.fx(Art::Dust, foot, dir * (-12.), 0.38);
            self.fx(Art::Print, foot, dir, 4.86);
            if self.velocity.len() > 136. {
                self.cues.push(Cue::Step)
            }
        }
    }
    fn hero_step(&mut self, input: V, d: f32) {
        let b = self.t.buffs;
        tick(&mut self.cool, d);
        tick(&mut self.hurt, d * 1.88);
        tick(&mut self.safe, d);
        tick(&mut self.recoil, d * 6.9);
        tick(&mut self.combo, d);
        if self.combo <= 0. {
            self.momentum = 0
        }
        if self.reload > 0. {
            tick(&mut self.reload, d);
            if self.reload <= 0. {
                self.ammo = self.g.cap;
                if self.t.path(1) {
                    self.safe = self.safe.max(0.43);
                    self.fx(Art::Shield, self.hero, ZERO, 0.36);
                }
                self.cues.push(Cue::Settle(self.t.gun));
            }
        }
        let amt = input.len().min(1.);
        self.hero = self.terrain.rider(self.hero + self.push * d);
        self.push = self.push * (1. - d * 14.);
        if self.push.len() < 0.6 {
            self.push = ZERO
        }
        tick(&mut self.silk, d);
        self.nests.retain_mut(|n| {
            n.age += d;
            n.age < 3.2
        });
        for nest in &self.nests {
            if nest.age > 0.27
                && nest.age < 2.98
                && (nest.at - self.hero - crate::plant::BOOTS).len() < 74.
            {
                self.silk = 0.37;
            }
        }
        let speed = self.horse.rate()
            * (if !self.below && crate::basin::wet(self.hero + crate::plant::BOOTS) {
                0.84
            } else {
                1.
            })
            * (if self.silk > 0. { 0.64 } else { 1. })
            * (if self.t.trinkets & 1 != 0 {
                366.24
            } else {
                327.
            })
            * (1. + b[1] as f32 * 0.14)
            * match self.t.gun {
                17 => 0.8,
                18 | 26 | 27 => 0.9,
                20 => 1.05,
                _ => 1.,
            }
            * if self.rider == 4 { 1.11 } else { 1. };
        if amt > 0.001 {
            self.moving += d;
            if self.rider == 1 && self.moving > 0.77 {
                self.charged = true;
            }
            let desired = input.unit() * (speed * amt);
            let pickup = if self.horse.mounted { 7.4 } else { 28. };
            self.velocity = self.velocity + (desired - self.velocity) * (d * pickup);
            let last = self.hero;
            self.run = (self.run + 14. * d).min(1.);
            let next = self.hero + self.velocity * d;
            self.hero = self.terrain.rider(if self.horse.mounted {
                self.terrain.slide(next, 49.)
            } else {
                next
            });
            self.gait += (self.hero - last).len() * 0.081;
            self.aim = input.unit();
            self.grip = self.hand();
            if (self.hero - last).len() < 0.02 {
                self.run = (self.run - 19. * d).max(0.);
            }
            self.target = None;
            if self.moving > 0.16 {
                self.start_reload()
            }
            return;
        }
        if self.horse.mounted && self.velocity.len() > 13. {
            self.velocity = self.velocity * (1. - d * 11.5);
            self.hero = self
                .terrain
                .rider(self.terrain.slide(self.hero + self.velocity * d, 49.));
        } else {
            self.velocity = ZERO;
        }
        self.run = (self.run - 19. * d).max(0.);
        self.moving = 0.;
        if self.recoil > if self.t.gun >= 5 { 0.68 } else { 0.42 } && self.cool > 0. {
            return;
        }
        if self.reload > 0.14 {
            self.target = None;
            return;
        }
        // Keep the gaze on a target while following through a shot. When
        // ready to fire, the closest visible target still wins outright.
        let distance = |e: &Enemy| {
            let d = (e.p - self.hero).len();
            if Some(e.id) == self.target {
                d * 0.9
            } else {
                d
            }
        };
        let near = self
            .foes
            .iter()
            .filter(|e| {
                e.active()
                    && !self.meal.is_some_and(|m| m.prey == e.id && m.age >= 0.15)
                    && (self.t.gun != 18 || (e.p - self.hero).len() < 345.)
                    && e.p.on_screen(self.camera, -4.)
                    && self.revealed(e.p)
                    && self
                        .terrain
                        .trace(self.hero + V(0., -6.), e.p, 3.)
                        .is_none()
            })
            .min_by(|a, b| distance(a).total_cmp(&distance(b)));
        self.target = near.map(|e| e.id);
        if let Some(e) = near {
            let diff = e.p - self.hero + V(0., 6.);
            let lead = e.vel * (diff.len() / SPEED[self.t.gun]).min(0.4) * 0.82;
            let goal = (diff + lead).unit();
            let cross = self.aim.0 * goal.1 - self.aim.1 * goal.0;
            let dot = self.aim.0 * goal.0 + self.aim.1 * goal.1;
            let angle = cross.atan2(dot);
            let turn = (9. + 10. * angle.abs().min(1.6)) * d;
            if self.fired != 0 && angle.abs() > turn && self.aim.len() > 0.5 {
                let a = self.aim.1.atan2(self.aim.0) + turn.copysign(angle);
                self.aim = V(a.cos(), a.sin());
                self.grip = self.hand();
                return;
            }
            self.aim = goal;
            self.grip = self.hand();
            if self.aim.len() < 0.1 {
                self.aim = V(1., 0.)
            }
            if self.cool <= 0. && self.reload == 0. && self.hurt < 0.42 {
                self.shoot()
            }
        }
    }
    pub(crate) fn hurt(&mut self, k: usize, force: V) {
        if self.safe > 0. || self.t.hp <= 0 {
            return;
        }
        self.safe = 1.04 + self.t.buffs[18] as f32 * 0.29;
        if self.shield > 0 {
            self.shield -= 1;
            self.fx(Art::Shield, self.hero, ZERO, 0.52);
            self.cues.push(Cue::Block);
            return;
        }
        if self.horse.mounted && self.horse.startle() {
            self.cues.push(Cue::Nicker);
        }
        self.wounds += 1;
        self.last = k;
        self.impact = if force.len() > 0.01 {
            force.unit()
        } else {
            self.aim * -1.
        };
        self.push = self.impact * 433.;
        self.hurt = 1.;
        self.shake = 10.;
        self.frozen = 0.065;
        self.t.hp -= 1;
        self.fx(Art::Slash, self.hero, self.impact, 0.31);
        self.cues.push(Cue::Damage);
        if self.t.buffs[17] > 0 {
            let power = 36. * self.t.buffs[17] as f32;
            self.fx(Art::Boom(210.), self.hero, ZERO, 0.42);
            for e in &mut self.foes {
                if e.active() {
                    e.hp -= power;
                    e.hit = 1.
                }
            }
        }
    }
    fn enemy_step(&mut self, d: f32) {
        let w = self.t.wave;
        let pace = if w == 1 {
            0.87
        } else {
            1. + ((w - 1) as f32 * 0.014).min(0.65)
        };
        let pace = pace * (1. + self.dark() * 0.175);
        tick(&mut self.claw_wait, d);
        let mut collision = 0;
        let mut hatch = 0;
        let leader = self
            .foes
            .iter()
            .find(|e| e.breed == Breed::Matron || e.k >= 7)
            .map(|e| (e.p, e.id, e.wind > 0.));
        let mut impulse = ZERO;
        for i in 0..self.foes.len() {
            let mut e = self.foes[i];
            if e.hp <= 0. {
                continue;
            }
            if self.horse.lost > 0. && e.id == self.horse.killer {
                self.foes[i].dir = (self.horse.at - crate::plant::BOOTS - e.p).unit();
                self.foes[i].hit = (e.hit - 4.6 * d).max(0.);
                self.foes[i].flare = (e.flare - d).max(0.);
                self.foes[i].cycle += d * 12.;
                self.foes[i].vel = ZERO;
                continue;
            }
            if self
                .meal
                .is_some_and(|m| m.prey == e.id || m.hunter == e.id)
            {
                e.hit = (e.hit - 4.6 * d).max(0.);
                e.flare = (e.flare - d).max(0.);
                self.foes[i] = e;
                continue;
            }
            // A final shattered support starts the terminal struggle. Wounded
            // stragglers cannot hold a whole wave open from behind cover.
            if e.wounds() == 3 {
                e.bleed += d;
                if e.bleed >= 4.8 {
                    e.hp = 0.;
                    e.critical = false;
                    self.foes[i] = e;
                    continue;
                }
            }
            if e.lurk > 0. {
                if e.id >= crate::trail::SENTRY && (self.hero - e.p).len() > 590. && self.pending > 0 {
                    continue;
                }
                let hidden = self.terrain.trace(e.p, self.hero, 4.).is_some();
                if hidden && e.lurk > 0.94 {
                    let tip = e.p + (self.hero - e.p).unit().normal() * (e.side * d * 39.);
                    if self.terrain.trace(tip, self.hero, 4.).is_some() {
                        e.p = self.hunt.slide(tip, e.radius());
                        e.cycle += d * 2.3;
                    }
                }
                let warning = e.lurk > 0.82;
                tick(&mut e.lurk, d);
                if !hidden && (self.hero - e.p).len() < 437. {
                    e.lurk = e.lurk.min(0.41);
                }
                if warning && e.lurk <= 0.82 {
                    self.cues
                        .push(Cue::Claws((e.p - self.hero).bearing(), 43, 5));
                }
                if (self.dark() < 0.45 && e.id < crate::trail::SENTRY)
                    || (self.hero - e.p).len() < 314.
                    || self.pending == 0 && self.foes.len() == 1
                {
                    e.lurk = 0.;
                }
                if e.lurk == 0. {
                    e.born = 0.52;
                    e.wait = 0.35;
                    self.cues.push(Cue::Rustle);
                    if hidden {
                        e.detour = self.hunt.waypoint(e.p, self.hero, e.radius());
                    }
                    e.knock = (e.detour.unwrap_or(self.hero) - e.p).unit() * 419.;
                    self.cues.push(Cue::Snarl((e.p - self.hero).bearing(), 5));
                }
                self.foes[i] = e;
                continue;
            }
            if e.k >= 7 && e.brood_call < 2 && e.hp / e.max < [0.69, 0.31][e.brood_call as usize] {
                e.brood_call += 1;
                hatch = if e.brood_call == 1 { 2 } else { 3 };
                self.cues.push(Cue::Boss);
            }
            if e.born > 0. {
                tick(&mut e.born, d);
                if e.breed == Breed::Shade {
                    if e.detour.is_some_and(|v| (v - e.p).len() < 12.) {
                        e.detour = None;
                    }
                    let toward = (e.detour.unwrap_or(self.hero) - e.p).unit();
                    e.p = self.hunt.slide(e.p + toward * (228. * d), e.radius());
                    e.dir = toward;
                    e.cycle += d * 9.;
                    e.step = 0.82;
                }
                if e.born == 0. {
                    self.fx(Art::Dust, e.p + V(0., 48.), V(28., 1.), 0.5)
                }
                self.foes[i] = e;
                continue;
            }
            let rel = e.p - self.camera;
            // A detour can oscillate around a distant obstacle and keep
            // resetting the local progress timer. Track uninterrupted absence
            // as well, then bring stragglers back from another hidden edge.
            let margin = if e.k >= 7 { 210. } else { 50. };
            if e.p.on_screen(self.camera, margin) {
                e.unseen = 0.;
            } else {
                e.unseen += d;
            }
            if e.unseen > 8.
                || !e.p.on_screen(self.camera, 389.)
                || (e.progress > 1.6 && !e.p.on_screen(self.camera, 296.))
            {
                // Rejoin from the leading rim only after leaving the visible field.
                let v = if rel.0.abs() > HALF_X + 389. {
                    V(
                        -rel.0.signum() * (HALF_X + 303.),
                        (self.random() - 0.5) * 1324.,
                    )
                } else {
                    V(
                        (self.random() - 0.5) * 781.,
                        -rel.1.signum() * (HALF_Y + 303.),
                    )
                };
                e.p = self.camera + v;
                e.unseen = 0.;
                e.dir = (self.hero - e.p).unit();
                e.samples = 0;
                e.progress = 0.;
                e.detour = None;
                e.checkpoint = e.p;
                e.motion = Default::default();
                e.soles = Default::default();
                e.dash = 0.;
                e.wind = 0.;
                e.wait = 0.74;
                e.knock = ZERO;
                e.hit = 0.;
                e.recoil = 0.;
            }
            // The limbs can fold past rails. Route the carapace itself through
            // gaps rather than requiring room for its widest stride.
            let pad = match e.outlaw {
                0 => (e.radius() + 7.).min(if e.k >= 7 { 58. } else { 38. }),
                1..=3 => 25.,
                _ => 23.,
            };
            // Use the outer cemetery hull on approach. Once the Kid takes
            // cover inside, follow the gaps between the actual tombstones.
            let out = self.hunt.slide(self.hero, 1.);
            let field = if e.outlaw == 0 && out == self.hero {
                &self.hunt
            } else {
                &self.terrain
            };
            e.p = field.slide(e.p + e.knock * d, pad);
            e.knock = e.knock * (1. - d * 14.);

            tick(&mut e.hit, 2.65 * d);
            if e.second > 0. {
                tick(&mut e.second, d);
                if e.second <= 0. {
                    e.knock = e.impulse * if e.k >= 7 { 73. } else { 207. };
                    e.stagger = e.stagger.max(if e.k >= 7 { 0.05 } else { 0.15 });
                    e.flare = e.flare.max(0.038);
                    self.cues.push(Cue::Weight(1));
                }
            }
            tick(&mut e.flare, d);
            tick(&mut e.fury, 0.72 * d);
            tick(&mut e.stagger, d);
            tick(&mut e.slow, d);
            tick(&mut e.recoil, 5.8 * d);
            let rate = if e.slow > 0. { 0.52 } else { 1. };
            let dt = d * rate * if e.stagger > 0. { 0.25 } else { 1. };
            let k = e.k;
            if e.outlaw >= 4 {
                self.shamble(&mut e, d, dt, pace);
                self.foes[i] = e;
                continue;
            }
            if e.outlaw != 0 {
                self.gunslinger(&mut e, d, dt, pace);
                self.foes[i] = e;
                continue;
            }
            let delta = self.hero - e.p;
            let dist = delta.len();
            let toward = delta.unit();
            let sprint = if self.t.ambush {
                if e.rush < 0.
                    && dist < self.light_radius() * 1.37
                    && field.trace(e.p, self.hero, 4.).is_none()
                {
                    e.rush = 0.82;
                    self.cues.push(Cue::Rush(if delta.0 > 0. { -1 } else { 1 }));
                }
                if e.rush > 0. {
                    e.rush = (e.rush - dt).max(0.);
                    // Gather for an instant before breaking through the edge.
                    if e.rush > 0.71 {
                        0.23
                    } else {
                        1.53 + crate::fall::bump(0.71 - e.rush, 0., 0.20, 0.69) * 1.19
                    }
                } else {
                    1.44
                }
            } else {
                1.
            };
            let outside = crate::graphite::smooth(0.85, 1.12, dist / self.light_radius()) * self.dark();
            let speed = (1.31 + 0.61 * outside)
                * sprint
                * [0., 95., 126., 134., 83., 101., 134., 113., 126., 122.][k]
                * pace;
            let lineage = crate::rig::brood(k, e.id);
            let limp = e.drag_factor();
            let speed = speed
                * limp
                * (1. + e.fury * 0.13)
                * match lineage {
                    1 => 1.53,
                    2 => 1.21,
                    _ => 1.,
                };
            let range = crate::rig::reach(k, e.id) * e.scale() * 0.98;
            let speed = speed
                * if k >= 7 {
                    1.19 + 0.25 * (1. - e.hp / e.max)
                } else if e.breed == Breed::Hopper {
                    1.27
                } else {
                    1.
                };
            let old = e.p;
            let in_view = e.p.on_screen(self.camera, -12.) && self.revealed(e.p);
            let clear = self.terrain.trace(e.p, self.hero, 5.).is_none();
            if e.dash > 0. {
                let u = 1. - e.dash / e.span();
                // The second beat of the bosses' three-beat phrase is a planted sweep.
                let sweep = k >= 7 && e.pattern % 3 == 2;
                tick(&mut e.dash, dt);
                let next = 1. - e.dash / e.span();
                if sweep && u < 0.21 && next >= 0.21 {
                    self.shake = self.shake.max(5.1);
                    self.cues.push(Cue::Blast);
                }
                // Only the load-bearing step travels. The cutting arc is driven
                // by the rig, independently of how quickly the body moves.
                let shift = |t: f32| {
                    let a = crate::graphite::smooth;
                    if e.travel > 0. {
                        return e.dir * (e.travel * a(0.09, 0.49, t))
                            + e.dir.normal() * (e.side * 13. * (t * std::f32::consts::PI).sin());
                    }
                    let lean = a(0.08, 0.46, t) - 0.61 * a(0.52, 0.94, t);
                    let cork = (t * TAU).sin() * e.side;
                    e.dir * (lean * if sweep { 0. } else { 12. })
                        + e.dir.normal() * (cork * if matches!(k, 3 | 5 | 6 | 8) { 9. } else { 2. })
                };
                e.p = field.slide(e.p + shift(next) - shift(u), pad);
                if e.travel > 0. && u < 0.49 && next >= 0.49 {
                    self.cues.push(Cue::Block);
                    self.shake = self.shake.max(if k >= 7 { 6. } else { 2. });
                }
                if e.dash == 0. {
                    e.travel = 0.;
                    e.recoil = 1.;
                }
            } else if e.wind > 0. {
                tick(&mut e.wind, dt);
                if e.wind == 0. {
                    e.pattern += 1;
                    if e.breed == Breed::Weaver {
                        let end = e.p + e.dir * dist.min(283.);
                        let tip = self.terrain.trace(e.p, end, 4.).unwrap_or(end);
                        if self.nests.len() < 10 {
                            self.nests.push(Nest {
                                from: e.p,
                                at: tip + crate::plant::BOOTS,
                                age: 0.,
                            });
                        }
                        self.cues.push(Cue::Rustle);
                    }
                    e.dash = e.span();
                    self.cues.push(Cue::Foe((e.p - self.hero).bearing()));
                    e.wait = [0., 0.85, 1.1, 0.77, 1.32, 1., 1.16, 0.81, 0.84, 0.95][k] / pace;
                    if k >= 7 && e.hp < e.max * 0.5 {
                        e.wait *= 0.48
                    }
                    e.side *= -1.;
                }
            } else {
                tick(&mut e.wait, dt);
                e.progress += dt;
                if (e.p - e.checkpoint).len() > 49. {
                    e.checkpoint = e.p;
                    e.progress = 0.;
                }
                let direct = clear && field.trace(e.p, self.hero, pad - 0.6).is_none();
                if direct
                    || e.detour.is_some_and(|v| {
                        (v - e.p).len() < 8. || field.trace(e.p, v, pad - 0.7).is_some()
                    })
                {
                    e.detour = None;
                }
                tick(&mut e.path_cooldown, dt);
                if e.path_cooldown <= 0. && !direct && e.detour.is_none() {
                    e.detour = field.waypoint(e.p, self.hero, pad);
                    e.path_cooldown = if e.detour.is_some() { 0.06 } else { 0.31 };
                    e.progress = 0.;
                }
                let mut mv = if let Some(v) = e.detour {
                    (v - e.p).unit()
                } else {
                    if direct {
                        toward
                    } else {
                        field.steer(e.p, self.hero, pad, e.side)
                    }
                };
                // Let a routed hunter clear the corner before resuming its
                // lateral gait. Otherwise a single side step spoils the ray
                // that just cleared the rock, reversing the route every tick.
                if direct && dist < 570. && e.detour.is_none() {
                    let retreat = e.wait > 0. && e.pattern > 0 && dist < range * 0.85;
                    let flank = match k {
                        3 => 0.46,
                        6 | 9 => 0.63,
                        5 => 0.24,
                        _ => 0.08,
                    };
                    if retreat {
                        mv = toward * (-0.58)
                    }
                    let side_step = toward.normal()
                        * (flank * e.side * (1. + 0.47 * (self.time * 3. + e.id as f32).sin()));
                    let ahead = e.p + (mv + side_step) * dist.min(43.);
                    if retreat || (in_view && field.trace(ahead, self.hero, pad - 0.6).is_none()) {
                        mv = mv + side_step;
                    }
                }
                if let Some((m, tag, calling)) = leader {
                    if direct
                        && e.id != tag
                        && dist > 290.
                        && e.detour.is_none()
                        && (m - e.p).len() < 715.
                    {
                        let host = (self.hero - m).unit();
                        let lane = m
                            + host.normal() * (e.side * (105. + (e.id % 3) as f32 * 35.))
                            + host * 65.;
                        let join = if calling {
                            toward * 1.8
                        } else {
                            (lane - e.p).unit()
                        };
                        mv = mv * 0.65 + join * 0.52;
                    }
                }
                for other in &self.foes {
                    if other.id == e.id || !other.active() {
                        continue;
                    }
                    let diff = e.p - other.p;
                    let space = e.radius() + other.radius() + 29.;
                    if diff.len() < space && e.detour.is_none() {
                        mv = mv + diff.unit() * ((space - diff.len()) / space * 2.2)
                    }
                }
                if (!in_view || dist > 590.) && e.rush <= 0. {
                    // After a sustained run, let trailing hunters recover the
                    // distance lost going around cover. Ease out before entry.
                    let gap = (rel.0.abs() - HALF_X).max(rel.1.abs() - HALF_Y);
                    let lag = crate::graphite::smooth(-38., 142., gap);
                    let heading = self.velocity.unit();
                    let follow = (toward.0 * heading.0 + toward.1 * heading.1).max(0.);
                    let chase = crate::graphite::smooth(0.42, 1.2, self.moving) * lag * follow;
                    mv = mv * (2.1 + chase * (self.velocity.len() / speed.max(1.)).min(3.8) * 0.96);
                }
                let weight = match k {
                    1 | 4 => 1. - 0.31 * (e.cycle * 2.).cos(),
                    2 | 5 => 1. + 0.27 * e.cycle.sin(),
                    _ => 1.,
                };
                e.p = field.slide(e.p + mv * (dt * speed * weight * (1. - 0.68 * e.hit)), pad);
                if (e.p - old).len() > 0.01 && e.recoil < 0.26 {
                    e.dir = (e.p - old).unit()
                }
                let leap = (matches!(e.breed, Breed::Hopper | Breed::Shade) && e.wounds() < 2)
                    || (k >= 7 && e.pattern % 3 == 0);
                let reach = if leap {
                    if k >= 7 {
                        405.
                    } else {
                        276.
                    }
                } else if e.breed == Breed::Weaver {
                    265.
                } else if e.sweep() {
                    e.radius() + 143.
                } else {
                    range
                };
                if in_view && e.wait <= 0. && clear && dist < reach {
                    e.charge = [0., 0.51, 0.54, 0.41, 0.73, 0.56, 0.61, 0.77, 0.84, 0.92][k]
                        * (1. + self.t.buffs[19] as f32 * 0.14);
                    e.travel = if leap { (dist - 24.).max(0.) } else { 0. };
                    if leap {
                        e.charge = e.charge.max(0.57);
                    }
                    if e.k >= 7 {
                        e.charge *= 0.86;
                        if e.brood_call >= 2 {
                            e.charge *= 0.86
                        }
                    }
                    e.charge *= 1. - e.fury * 0.21;
                    e.wind = e.charge;
                    if dist < 790. {
                        self.cues.push(Cue::Snarl(
                            (e.p - self.hero).bearing(),
                            match lineage {
                                3 => 10,
                                4 => 11,
                                _ => k,
                            },
                        ));
                    }
                    e.samples = 0;
                    e.progress = 0.;
                    e.connected = false;
                    e.dir = if toward.len() > 0.1 {
                        toward
                    } else {
                        V(1., 0.)
                    };
                    if k >= 3 {
                        self.cues.push(Cue::Alarm)
                    }
                }
            }
            e.vel = (e.p - old) * (1. / d);
            // Do not lead a target with the velocity of a one-frame rebound.
            if e.dash > 0. {
                e.vel = e.vel.unit() * e.vel.len().min(296.);
            }
            let old_feet = e.motion.feet;
            crate::stride::advance(&mut e, d, &mut self.traces, &self.terrain);
            if dist < 850.
                && self.claw_wait <= 0.
                && e.vel.len() > 15.
                && e.motion
                    .feet
                    .iter()
                    .zip(&old_feet)
                    .any(|(now, was)| was.progress < 1. && now.progress >= 1.)
            {
                self.cues.push(Cue::Claws(
                    (e.p - self.hero).bearing(),
                    (dist * 0.30) as u8,
                    k,
                ));
                self.claw_wait = if dist < 360. { 0.072 } else { 0.106 };
            }
            if e.dash > 0. {
                let tips = crate::rig::claws(&e, self.time);
                e.cuts.rotate_right(1);
                e.cuts[0] = tips;
                e.samples = (e.samples + 1).min(e.cuts.len());
                let phase = 1. - e.dash / e.span();
                let sweep = k >= 7 && e.pattern % 3 == 2;
                let touch = if e.travel > 0. {
                    (0.31..0.62).contains(&phase)
                        && (e.p - self.hero).len() < e.radius() + if k >= 7 { 60. } else { 32. }
                } else if sweep {
                    (0.22..0.73).contains(&phase) && (self.hero - e.p).len() < e.radius() + 127.
                } else {
                    (0..2).any(|i| {
                        if !crate::rig::cutting(&e, i, phase) {
                            return false;
                        }
                        let rel = self.hero - e.p;
                        let tip = tips[i] - e.p;
                        let along =
                            (rel.0 * tip.0 + rel.1 * tip.1) / (tip.0 * tip.0 + tip.1 * tip.1).max(1.);
                        (rel - tip * along.clamp(0., 1.)).len() < 22. + e.radius() * 0.36
                    })
                };
                if touch && !e.connected && clear && self.terrain.trace(e.p, self.hero, 5.).is_none() {
                    collision = match e.breed {
                        Breed::Matron => 13,
                        Breed::Hopper => 14,
                        Breed::Shade => 15,
                        Breed::Weaver => 16,
                        _ => {
                            if lineage == 0 || lineage >= 3 {
                                k
                            } else {
                                10 + lineage
                            }
                        }
                    };
                    impulse = (self.hero - e.p).unit();
                    e.connected = true;
                }
            } else {
                e.samples = 0;
            }
            self.foes[i] = e
        }
        for j in 0..hatch {
            let (kind, breed) = match (self.boss, j) {
                (8, 0) => (2, Breed::Weaver),
                (8, 1) | (7, 0) => (6, Breed::Hopper),
                (9, 0) => (4, Breed::Matron),
                (9, 1) => (5, Breed::Shade),
                (_, 2) => (2, Breed::Weaver),
                _ => (1, Breed::Common),
            };
            self.spawn(kind);
            let e = self.foes.last_mut().unwrap();
            e.breed = breed;
            e.max *= 0.73;
            e.hp = e.max;
        }
        if collision > 0 {
            self.hurt(collision, impulse)
        }
    }
    fn impact(&mut self, i: usize, s: &Shot) {
        let id = self.t.gun;
        let unit = s.v.unit();
        let e = &mut self.foes[i];
        let p = e.p;
        let target = e.id;
        let human = e.outlaw != 0;
        let ink = InkLoad::for_role(e.outlaw, self.people_ink);
        let before = e.wounds();
        let power = if self.t.path(3) && e.slow > 0. {
            s.power * 1.55
        } else {
            s.power
        };
        if power >= e.hp && (e.k < 7 || e.hp <= e.max * 0.092) && e.hp > 0. {
            self.last_pose.push((
                target,
                crate::rig::live(e, self.time),
                (e.outlaw > 0).then(|| crate::tread::Figure::live(e, self.time)),
            ))
        }
        e.hp -= if e.k >= 7 {
            power.min(e.max * 0.092)
        } else {
            power
        };
        e.fury = 1.;
        if e.wounds() > before {
            if e.injured == 0 {
                e.injured = if unit.0 > 0. { 1 } else { 2 };
            }
            e.stagger = if e.k < 7 { 0.33 } else { 0.15 };
            if e.k < 7 && e.wounds() > 1 {
                e.wind = 0.;
                e.dash = 0.;
                e.travel = 0.;
                e.wait = 0.42;
                e.samples = 0;
            }
        }
        // Only sister pellets share ink and sound. A separate shot can
        // arrive a single tick later and should still feel like a new hit.
        let fresh = e.last_volley.replace(s.volley) != Some(s.volley);
        if fresh && (e.flare == 0. || s.crit || !e.critical) {
            e.critical = s.crit;
            e.flare = if s.crit {
                0.226
            } else if human {
                0.153
            } else if matches!(id, 2 | 5 | 6 | 11 | 13 | 15 | 17 | 18 | 20 | 21 | 26 | 29) {
                0.107
            } else {
                0.129
            };
        }
        // Finish the airborne hat arc even during a sustained burst.
        if fresh && (!human || e.hit <= 0.075) {
            e.hit = 1.;
        }

        if self.t.mods & 128 != 0 || self.t.buffs[8] > 0 {
            e.slow = 0.7 + self.t.buffs[8] as f32 * 0.63
        }
        let heavy = s.crit || e.hp <= 0. || id == 3;
        e.impulse = unit;
        e.knock = unit
            * if e.k >= 7 {
                68.
            } else if matches!(id, 2 | 5 | 6 | 11 | 13 | 15 | 17 | 18 | 20 | 21 | 26 | 29) {
                if heavy {
                    174.
                } else {
                    48.
                }
            } else if id == 19 {
                if heavy {
                    377.
                } else {
                    314.
                }
            } else if matches!(id, 1 | 25) {
                350.
            } else if heavy {
                295.
            } else {
                198.
            };
        let quick = matches!(id, 2 | 5 | 6 | 11 | 13 | 15 | 17 | 18 | 20 | 21 | 26 | 29);
        let weight = if e.k >= 7 {
            0.27
        } else if e.scale() > 1.97 {
            0.8
        } else {
            1.
        };
        let strength = if quick && !heavy { 0.44 } else { 1. };
        e.response = self.style;
        e.second = 0.;
        let push = match self.style {
            0 => 0.62,
            1 => 1.03,
            _ => 1.86,
        };
        e.knock = e.knock * push * if self.t.seal == 2 { 1.48 } else { 1. };
        if self.t.seal == 2 && e.k < 7 {
            e.slow = e.slow.max(0.3);
        }
        if self.t.seal == 3 && s.crit && self.reload == 0. {
            self.ammo = (self.ammo + 1).min(self.g.cap);
        }
        // The weight of a clean hit arrests the current step. Armour stops
        // a boss from being locked in place. Fast volleys get less leverage.
        let delay = [0.245, 0.108, 0.139][self.style as usize] * weight * strength;
        e.stagger = e.stagger.max(delay);
        if self.style == 1 {
            e.second = 0.138
        }
        if self.style == 0 && e.k < 7 && (!quick || heavy) && (e.wind > 0. || e.dash > 0.) {
            e.wind = 0.;
            e.dash = 0.;
            e.travel = 0.;
            e.wait = e.wait.max(0.38);
            e.samples = 0;
        }
        if e.k < 7 && !heavy {
            if !matches!(id, 2 | 5 | 6 | 11 | 13 | 15 | 17 | 18 | 20 | 21 | 26 | 29) {
                self.frozen = self.frozen.max([0.043, 0.023, 0.035][self.style as usize])
            }
            self.shake = self.shake.max(if quick { 0.21 } else { 0.52 });
        }
        // A surviving target takes local stagger and its full flash.
        // Pausing the entire clock here breaks automatic fire on every crit.
        if heavy && (!quick || e.hp <= 0.) {
            self.frozen = self.frozen.max(if s.crit {
                0.048
            } else if e.hp <= 0. {
                0.031
            } else {
                0.019
            });
            self.shake = self.shake.max(1.13)
        }
        let kick = if s.crit {
            3.6
        } else if heavy {
            2.6
        } else if quick {
            0.72
        } else {
            1.49
        };
        if self.beat_left < 0.085 || self.pulse.len() <= kick {
            self.pulse = unit * kick;
            self.beat_left = 0.138;
        }
        let alive = e.hp > 0.;
        if fresh && alive {
            let mode = if e.hp < e.max * 0.42 { 1 } else { 0 };
            self.cues
                .push(Cue::Voice((e.p - self.hero).bearing(), e.timbre(), mode));
        }
        if fresh {
            // Retire the preceding drawing on this target. A short-lived
            // critical mark gets its full span even during sustained fire.
            self.fx
                .retain(|fx| !matches!(fx.a,Art::Impact(tag,_) if tag==target));
            self.fx(
                Art::Impact(target, s.crit),
                s.p,
                unit,
                if heavy { 0.37 } else { 0.25 },
            );
            let pan = (s.p - self.hero).bearing();
            self.cues.push(if human {
                Cue::Human(pan, s.crit)
            } else if s.crit {
                Cue::Crit(pan)
            } else {
                Cue::Hit(pan)
            });
            if !quick || heavy {
                self.cues
                    .push(Cue::Weight(if self.style == 1 { 3 } else { self.style }));
            }
        }
        if fresh && s.crit && self.t.path(4) {
            self.ammo = (self.ammo + 2).min(self.g.cap);
            self.reload = 0.;
        }
        if fresh && self.t.path(2) {
            for other in &mut self.foes {
                if other.id != target && (other.p - p).len() < 161. {
                    other.slow = other.slow.max(1.45);
                }
            }
        }
        if fresh && alive {
            self.fx(Art::Spray(false, s.crit, ink), s.p, unit, 0.53);
        }
        if id == 8 {
            self.splash(p, 157., s.power * 0.77, Some(i));
            self.cues.push(Cue::Blast);
        }
        if id == 4 {
            self.splash(p, 102., s.power * 0.60, Some(i))
        }
    }
    fn splash(&mut self, p: V, r: f32, amt: f32, exclude: Option<usize>) {
        self.fx(Art::Boom(r), p, ZERO, 0.57);
        let mut splashes = Vec::new();
        for (i, e) in self.foes.iter_mut().enumerate() {
            if Some(i) != exclude
                && e.active()
                && (e.p - p).len() < r + e.radius()
                && self.terrain.trace(p, e.p, 0.).is_none()
            {
                if amt >= e.hp && e.hp > 0. {
                    self.last_pose.push((
                        e.id,
                        crate::rig::live(e, self.time),
                        (e.outlaw > 0).then(|| crate::tread::Figure::live(e, self.time)),
                    ))
                }
                e.hp -= amt;
                e.impulse = (e.p - p).unit();
                e.knock = e.impulse * 194.;
                e.flare = 0.126;
                e.critical = false;
                e.fury = 1.;
                if e.wounds() > 0 && e.injured == 0 {
                    e.injured = 1;
                }
                if e.hp > 0. {
                    splashes.push((e.p, e.impulse, InkLoad::for_role(e.outlaw, self.people_ink)));
                }
                e.hit = 1.
            }
        }
        for (p, dir, ink) in splashes {
            self.fx(Art::Spray(false, false, ink), p, dir, 0.45);
        }
    }
    // Keep contacts continuous even for small ticks and close-up cover.
    fn projectile_step(&mut self, d: f32) {
        for s in &mut self.shots {
            s.track.push(s.p)
        }
        let peak = self.shots.iter().map(|s| s.v.len()).fold(0.0f32, f32::max);
        let steps = (peak * d / 13.).ceil() as u32;
        for _ in 0..steps {
            self.advance_projectiles(d / steps as f32)
        }
    }
    fn advance_projectiles(&mut self, d: f32) {
        for j in (0..self.shots.len()).rev() {
            let mut s = self.shots.swap_remove(j);
            s.life -= d;
            if self.t.gun == 12 {
                let v = s.v.unit();
                if let Some(e) = self
                    .foes
                    .iter()
                    .filter(|e| {
                        e.active()
                            && !s.hits.contains(&e.id)
                            && self.revealed(e.p)
                            && (e.p - s.p).unit().0 * v.0 + (e.p - s.p).unit().1 * v.1 > 0.21
                    })
                    .min_by(|a, b| (a.p - s.p).len().total_cmp(&(b.p - s.p).len()))
                {
                    let turn = (e.p + e.vel * ((e.p - s.p).len() / s.v.len() * 0.75) - s.p).unit();
                    s.v = (v + (turn - v) * (d * 17.).min(0.45)).unit() * s.v.len();
                }
            }
            let prev = s.p;
            s.p = s.p + s.v * d;
            if let Some(point) = self.terrain.trace(prev, s.p, 2.) {
                self.fx(
                    Art::Wake(self.t.gun, s.crit),
                    point,
                    point - s.origin,
                    0.074,
                );
                self.fx(Art::Chip, point, s.v.unit() * (-1.), 0.29);
                continue;
            }
            let r = s.p - self.camera;
            let edge = if s.p.on_screen(self.camera, 10.) {
                s.p
            } else {
                self.camera + V(r.0.clamp(-HALF_X, HALF_X), r.1.clamp(-HALF_Y, HALF_Y))
            };
            if edge != s.p {
                if s.bounce > 0 {
                    if edge.0 != s.p.0 {
                        s.v.0 *= -1.
                    }
                    if edge.1 != s.p.1 {
                        s.v.1 *= -1.
                    }
                    s.p = edge;
                    s.bounce -= 1;
                    self.fx(Art::Wake(self.t.gun, s.crit), edge, edge - s.origin, 0.085);
                    s.origin = edge;
                    s.track.clear();
                    self.fx(Art::Ring, s.p, ZERO, 0.16);
                } else {
                    continue;
                }
            }
            for i in 0..self.foes.len() {
                let e = &self.foes[i];
                if !e.active()
                    || !self.revealed(e.p)
                    || self.meal.is_some_and(|m| m.prey == e.id && m.age >= 0.15)
                    || s.hits.contains(&e.id)
                    || (e.p - s.p).len() > e.radius() + 6.
                    || self.terrain.trace(s.p, e.p, 0.).is_some()
                {
                    continue;
                }
                s.hits.push(e.id);
                self.impact(i, &s);
                if self.t.gun == 9 {
                    s.power *= 1.27
                }
                if s.bounce > 0 {
                    if let Some(other) = self
                        .foes
                        .iter()
                        .filter(|t| {
                            t.active()
                                && !s.hits.contains(&t.id)
                                && (t.p - s.p).len() < 395.
                                && self.revealed(t.p)
                                && self.terrain.trace(s.p, t.p, 1.).is_none()
                        })
                        .min_by(|a, b| (a.p - s.p).len().total_cmp(&(b.p - s.p).len()))
                    {
                        s.v = (other.p - s.p).unit() * s.v.len();
                        self.fx(Art::Wake(self.t.gun, s.crit), s.p, s.p - s.origin, 0.076);
                        s.origin = s.p;
                        s.track.clear();
                        s.bounce -= 1;
                        break;
                    }
                }
                s.left -= 1;
                if s.left < 0 {
                    self.fx(Art::Wake(self.t.gun, s.crit), s.p, s.p - s.origin, 0.076);
                    break;
                }
            }
            if s.left >= 0 && s.life > 0. {
                self.shots.push(s)
            }
        }
    }
    fn reap(&mut self) {
        while let Some(i) = self.foes.iter().position(|e| e.hp <= 0.) {
            let e = self.foes.swap_remove(i);
            crate::basin::fell(self, e.id);
            if let Some(mut h) = e.saddle {
                h.mounted = false;
                h.high = 0.;
                h.startle();
                self.cues.push(Cue::Nicker);
                let go = if (e.p - self.hero).len() < 1. {
                    V(1., 0.)
                } else {
                    (e.p - self.hero).unit()
                };
                self.loose.push((h, go));
            }
            self.cues
                .push(Cue::Voice((e.p - self.hero).bearing(), e.timbre(), 2));
            self.cues
                .push(Cue::Rupture(e.critical, (e.p - self.hero).bearing()));
            if e.breed == Breed::Matron {
                for child in &mut self.foes {
                    if (e.p - child.p).len() < 650. {
                        child.stagger = 0.48;
                        child.fury = 1.;
                        child.wait = 0.47;
                    }
                }
                self.cues.push(Cue::Blast);
            }
            let b = self.t.buffs;
            if e.k >= 7 && e.outlaw == 0 {
                self.hearts += 1;
                self.fx(Art::Organ, e.p, V(0., -1.), 1.83);
            }
            if e.k >= 7 {
                if self.random() < 0.3 && !self.t.relic {
                    self.prize = 2;
                    self.t.relic = true;
                    self.g = self.t.stat();
                } else {
                    self.prize = 1;
                    self.bag.coins += 10;
                    self.t.cash += 10;
                }
                self.cues.push(Cue::Gift);
            }
            self.frags += 1;
            self.t.kills += 1;
            self.momentum += 1;
            if self.rider == 5 && self.t.kills % 32 == 0 && self.t.hp <= 2 {
                self.t.hp = (self.t.hp + 1).min(self.t.max());
            }
            self.combo = 2.18;
            let value = [0, 100, 120, 180, 170, 200, 145, 1250, 1750, 2250][e.k];
            self.t.score = self
                .t
                .score
                .saturating_add(value + 25 * (self.momentum - 1).min(8));
            // Higher country pays a better rate. Darkness adds risk pay, not a second purse.
            let stage = ((self.t.wave - 1) / 10).min(6);
            let bounty = if e.k >= 7 {
                5. + stage as f32
            } else {
                let roll = noise(self.t.seed ^ self.t.kills.wrapping_mul(0x9e3779b9)) % 100;
                let odds = 31
                    + stage * 7
                    + if self.dark() > 0.6 { 13 } else { 0 }
                    + if self.momentum >= 4 { 9 } else { 0 };
                if roll < odds {
                    1. + if roll < stage * 3 { 1. } else { 0. }
                } else {
                    0.
                }
            } * (if self.t.trinkets & 8 != 0 { 1.25 } else { 1. });
            self.award(if e.k >= 7 { 25 } else { 5 });
            // Stochastic rounding retains fractional bonuses on one-coin awards.
            let payout = bounty * (1. + 0.35 * b[10] as f32);
            let amount = payout as u32
                + u32::from(rnd(self.t.seed ^ self.t.kills.wrapping_mul(179)) < payout.fract());
            self.money += amount;
            self.t.cash += amount;
            self.bag.coins += amount;

            let impulse = if e.impulse.len() > 0.05 {
                e.impulse
            } else {
                e.dir * (-1.)
            };
            self.falls.push(crate::fall::Fall::start(
                &e,
                impulse,
                self.time,
                self.ground,
            ));
            let fall = self.falls.last_mut().unwrap();
            if let Some(i) = self.last_pose.iter().position(|(id, _, _)| *id == e.id) {
                let (_, body, man) = self.last_pose.swap_remove(i);
                fall.initial = body;
                fall.man = man;
            }
            fall.critical = e.critical;
            let ink = InkLoad::for_role(e.outlaw, self.people_ink);
            fall.ink = ink;
            let large = fall.large();
            self.fx(
                Art::Spray(true, large, ink),
                e.p,
                impulse,
                if large { 0.87 } else { 0.71 },
            );
            if b[14] > 0 {
                self.splash(e.p, 124., self.g.dmg * 0.58 * b[14] as f32, None)
            }
            if e.k >= 7 {
                self.shake = 4.3;
                self.frozen = 0.065;
                self.fx(Art::Boom(185.), e.p, ZERO, 0.84);
                self.cues.push(Cue::Blast)
            }
        }
    }
    pub fn award(&mut self, xp: u32) {
        let was = self.t.xp / 50;
        self.t.xp = self.t.xp.saturating_add(xp);
        if self.t.xp / 50 > was && was < 20 {
            self.g = self.t.stat();
            self.cues.push(Cue::Gather);
        }
    }
    fn gather(&mut self) {
        for i in 0..self.falls.len() {
            let q = &mut self.falls[i];
            if q.claimed
                || q.age < 0.18
                || q.age >= q.claim_until()
                || (q.at - self.hero - crate::plant::BOOTS).len() > 148.
            {
                continue;
            }
            q.claimed = true;
            self.award(7);
            self.cues.push(Cue::Gather);
        }
    }
    pub fn update(&mut self, input: V) {
        let d = STEP;
        self.flash_age += d;
        self.rooks.retain(|q| self.time - q.2 < 24.);
        tick(&mut self.beat_left, d);
        // Drying ink, contact and the white wake keep their own time
        // during hit stop, including the instant a stain meets the ground.
        self.fx.retain_mut(|f| {
            if self.frozen > 0. && !matches!(f.a, Art::Spray(..) | Art::Wake(..) | Art::Impact(..)) {
                return true;
            }
            if let Art::Spray(false, heavy, _) = f.a {
                if f.time < 0.17 && f.time + d >= 0.17 && self.stains.len() < 56 {
                    self.stains
                        .push(crate::carmine::transfer(f, heavy, self.marker));
                }
            }
            f.time += d;
            f.time < f.life
        });
        // The splash, descending joints and their ground marks are on
        // the same clock, even when the living actors are in hit-stop.
        self.stains.retain_mut(|s| s.advance(d));
        let mut land = false;
        self.falls.retain_mut(|q| {
            let t = q.contact();
            if q.age < t && q.age + d >= t {
                land |= q.large();
                if !q.large() {
                    self.cues
                        .push(Cue::Land((q.at - self.hero).bearing(), q.man.is_some()));
                }
                let mark = q.pool();
                self.stains.push(mark);
            }
            q.age += d;
            q.age < q.life()
        });
        if land {
            self.shake = self.shake.max(1.47);
            if self.beat_left < 0.06 {
                self.pulse = V(0., 2.1);
                self.beat_left = 0.138;
            }
            self.cues.push(Cue::Groundfall);
        }
        if self.frozen > 0. {
            tick(&mut self.frozen, d);
            // Keep the framing easing toward the planted feet through a contact hold.
            self.camera = self.camera + (self.hero - self.camera) * (d * 10.);
            return;
        }
        self.time += d;
        self.traces.retain_mut(|q| {
            q.age += d;
            q.age < 1.6
        });
        self.t.clock = (self.t.clock + 1) % DAY;
        if (self.t.midnight || self.t.horde) && !(40 * 120..74 * 120).contains(&self.t.clock) {
            self.t.clock = 40 * 120;
        }
        tick(&mut self.shake, 41. * d);

        if self.dead > 0. {
            self.dead += d;
            if let Some(mut m) = self.meal.take().filter(|m| m.fatal) {
                m.last(self, d);
                self.meal = Some(m);
            }
            return;
        }
        if self.caught.is_some() {
            self.swallowed();
            return;
        }
        if self.done > 0. {
            self.acting.advance(d, self.aim.1);
            self.mount_step(d);
            self.loose.retain_mut(|(h, dir)| {
                let speed = 413. * (1. - 0.89 * h.rear().max(0.));
                let target = self
                    .terrain
                    .rider(h.at + *dir * (speed * d) - crate::plant::BOOTS)
                    + crate::plant::BOOTS;
                if (h.at - target).len() < speed * d * 0.18 {
                    *dir = dir.normal();
                }
                h.advance(target, d, &mut self.cues, (target - self.hero).len() < 470.);
                target.on_screen(self.camera, 259.)
            });
            self.done += d;
            self.run = (self.run - 12. * d).max(0.);
            self.plant_boot(d);
            tick(&mut self.recoil, 6. * d);
            return;
        }
        if self.pending > 0 {
            self.next -= d;
            if self.next <= 0. && self.foes.len() < 27 {
                if self.t.ambush || self.t.horde {
                    self.dead_run_entry()
                } else {
                    let n = if self.spawned < 3 {
                        1
                    } else if self.t.wave >= 6 || self.spawned > if self.t.wave == 1 { 6 } else { 4 } {
                        2
                    } else {
                        1
                    };
                    if self.t.wave % 2 == 0
                        && self.boss == 0
                        && self.pending >= 3
                        && self.spawned == 3
                        && self.foes.len() <= 24
                    {
                        self.gang();
                        self.pending -= 3;
                    } else {
                        for _ in 0..self.pending.min(n) {
                            // Reserve slots inside the existing budget. Towns and
                            // dread use more townsfolk, never an instant extra pack.
                            let ordinal = self.spawned;
                            let haunted = self.dread() > 0.57;
                            if self.boss == 0
                                && (ordinal == 1
                                    || (ordinal + 1) % 7 == 0
                                    || (haunted && ordinal % 3 == 2))
                            {
                                self.turned(
                                    4 + ((ordinal / 2 + self.t.wave - 1)
                                        % crate::revenant::COUNT as u32)
                                        as u8,
                                );
                            } else {
                                self.spawn(self.boss);
                            }
                            self.pending -= 1
                        }
                    }
                    self.next = match self.spawned {
                        1 => {
                            if self.t.wave == 1 {
                                1.5
                            } else {
                                0.71
                            }
                        }
                        2 => 0.72,
                        3 => 0.63,
                        _ => {
                            (1.21 - self.t.wave as f32 * 0.051 - self.spawned as f32 * 0.031).max(0.56)
                        }
                    };
                }
            }
        }
        self.hunt.build(self.hero, &self.t, self.ground, true);
        self.terrain.refresh(self.hero, &self.t, self.ground);
        self.hero_step(input, d);
        self.mount_step(d);
        self.loose.retain_mut(|(h, dir)| {
            let speed = 413. * (1. - 0.89 * h.rear().max(0.));
            let target = self
                .terrain
                .rider(h.at + *dir * (speed * d) - crate::plant::BOOTS)
                + crate::plant::BOOTS;
            if (h.at - target).len() < speed * d * 0.18 {
                *dir = dir.normal();
            }
            h.advance(target, d, &mut self.cues, (target - self.hero).len() < 470.);
            target.on_screen(self.camera, 259.)
        });
        self.acting.advance(d, self.aim.1);
        self.plant_boot(d);
        self.gather();
        if self.check_roots() {
            self.horse.mounted = false;
            self.horse.coming = false;
            self.horse.high = 0.;
            self.horse.away = 1.5;
            return;
        }
        if self.below {
            crate::basin::treasure(self, d);
        } else {
            crate::trail::scavenge(self, d);
            crate::basin::outlands(self);
        }
        // The camera lags behind the direction of movement. It never clamps a step.
        let follow = self.hero - self.velocity * 0.088;
        self.camera =
            self.camera + (follow - self.camera) * (d * if input.len() < 0.05 { 11.5 } else { 8.5 });
        self.projectile_step(d);
        if self.meal.is_some() || self.foes.iter().any(|e| e.outlaw != 0) {
            self.feed(d);
        }
        tick(&mut self.boot_wait, d);
        self.enemy_step(d);
        self.spurs(d);

        self.reap();
        if self.t.hp <= 0 {
            self.dead = d;
            crate::hunger::Meal::finish(self);
            self.cues.push(Cue::Death);
        } else if self.pending == 0 && self.foes.is_empty() {
            self.done = d;

            self.shots.clear();
            let heal = i32::from(self.boss > 0 || (self.t.buffs[13] > 0 && self.t.wave % 3 == 0));
            if heal > 0 {
                self.t.hp = (self.t.hp + heal).min(self.t.max());
                self.fx(Art::Heal, self.hero, ZERO, 0.86)
            }
            self.cues.push(Cue::Clear);
        }
    }
}
pub fn draft(t: &Ticket) -> [usize; 3] {
    let mut deck: Vec<usize> = (0..CARDS.len())
        .filter(|&i| t.buffs[i] < CARDS[i].2 && (i != 11 || t.hp < t.max()))
        .collect();
    let mut seed = noise(t.seed ^ t.wave.wrapping_mul(5359));
    let mut hand = [0; 3];
    for i in 0..3 {
        seed = noise(seed);
        let card = if t.wave <= 3 && deck.contains(&[0, 1, 9][i]) {
            [0, 1, 9][i]
        } else if i == 1 {
            let pick = [4, 7, 15, 3, 12, 9, 14, 16];
            (0..8)
                .map(|k| pick[(k + t.wave as usize - 2) % 8])
                .find(|n| deck.contains(n))
                .unwrap_or_else(|| deck.first().copied().unwrap_or(21))
        } else if deck.is_empty() {
            [20, 21, 22][i]
        } else if i == 0 && t.hp <= 2 {
            11
        } else {
            deck[seed as usize % deck.len()]
        };
        deck.retain(|x| *x != card);
        hand[i] = card
    }
    // The earned fork occupies two cards. A regular perk is always
    // available if the player wants to build another route first.
    if t.wave > 1 && !deck.is_empty() {
        let start = t.wave as usize % FORKS.len();
        if let Some(i) = (0..FORKS.len())
            .map(|n| (n + start) % FORKS.len())
            .find(|&i| t.open_pair(i))
        {
            hand[1] = 23 + i * 2;
            hand[2] = 24 + i * 2;
        } else if let Some(&next) = FORKS
            .iter()
            .find(|&&i| t.buffs[i] == 1 && deck.contains(&i))
        {
            hand[1] = next;
        } else if t.wave <= 4 && deck.contains(&8) {
            hand[2] = 8;
        }
    }
    hand
}

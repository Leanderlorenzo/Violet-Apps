//! One stereo mixer for the game and the offline renderer. All times are
//! counted in samples. Bounded voices, shared procedural sounds, no I/O here.
mod palette;
mod space;
use crate::range::Cue;
use palette::{Sound, TAKES};
const HZ: f32 = 48000.;
fn random(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed as i32 as f32 / 2147483648.
}
#[derive(PartialEq, Copy, Clone)]
enum Bus {
    Wounded,
    Body,
    Near,
    Far,
    Music,
    Detail,
}
struct Voice {
    sound: &'static [f32],
    bus: Bus,
    start: u64,
    pos: f32,
    rate: f32,
    gains: [f32; 2],
    wet: f32,
    cut: f32,
    low: f32,
}
pub struct Music {
    pub mix: u8,
    cave: f32,
    water: f32,
    bank: &'static [Box<[f32]>],
    voices: Vec<Voice>,
    room: space::Space,
    take: [usize; palette::COUNT],
    rng: u32,
    air: [f32; 2],
    wind: [f32; 2],
    dc: [f32; 2],
    tick: u64,
    next: u64,
    beat: usize,
    phases: [f32; 6],
    tension: f32,
    impact: f32,
    shock: f32,
    blast: f32,
    burst: f32,
    weight_pan: f32,
    twin_side: f32,
    foot: f32,
    dark: f32,
    night: bool,
    last_voice: [u64; 16],
    silent: bool,
}
impl Music {
    pub fn new() -> Self {
        Self {
            mix: 0,
            cave: 0.,
            water: 0.,
            bank: palette::palette(),
            voices: Vec::with_capacity(40),
            room: space::Space::new(),
            take: [0; palette::COUNT],
            rng: 0x931ac375,
            air: [0.; 2],
            wind: [0.; 2],
            dc: [0.; 2],
            tick: 0,
            next: 0,
            beat: 0,
            phases: [0.; 6],
            tension: 0.,
            impact: 0.,
            shock: 0.,
            blast: 0.,
            burst: 0.,
            weight_pan: 0.,
            twin_side: 0.16,
            foot: 1.,
            night: false,
            dark: 0.,
            last_voice: [0; 16],
            silent: false,
        }
    }
    pub fn night(&mut self, value: bool) {
        self.night = value;
    }
    fn strike(
        &mut self,
        id: usize,
        bus: Bus,
        gain: f32,
        ms: f32,
        rate: f32,
        pan: f32,
        wet: f32,
        cut: f32,
    ) {
        let start = self.tick + (ms * 48.) as u64;
        let a = random(&mut self.rng);
        let b = random(&mut self.rng);
        let take = (self.take[id] + 1 + usize::from(a > 0.)) % TAKES;
        self.take[id] = take;
        let width = if id < 16 {
            0.022
        } else if matches!(bus, Bus::Music) {
            0.0007
        } else if id >= palette::CALLS {
            0.017
        } else if id == Sound::Clatter as usize {
            0.028
        } else {
            0.034
        };
        let pan = pan.clamp(-0.91, 0.91);
        let surface = matches!(id,x if x==Sound::Clatter as usize||x==Sound::Sand as usize||x==Sound::Step as usize||x==Sound::Scuff as usize);
        let scale = if surface {
            0.28
        } else if id >= palette::CALLS {
            0.51
        } else {
            match bus {
                Bus::Near => 0.46,
                Bus::Body => 0.56,
                Bus::Wounded => 0.84,
                Bus::Far => 0.48,
                Bus::Music => 0.69,
                Bus::Detail => 0.55,
            }
        };
        let gain = gain * scale * (1. + width * a);
        let cut = cut.min(if surface {
            0.19
        } else if id >= palette::CALLS {
            0.64
        } else {
            match bus {
                Bus::Near => 0.94,
                Bus::Far => 0.36,
                Bus::Body => 0.84,
                _ => 0.41,
            }
        });
        let wet = wet.min(1.) + 0.12;
        let v = Voice {
            sound: &self.bank[id * TAKES + take],
            bus,
            start,
            pos: 0.,
            rate: rate * (1. + width * b),
            gains: [gain * (1. - pan).sqrt(), gain * (1. + pan).sqrt()],
            wet,
            cut,
            low: 0.,
        };
        if self.voices.len() == 40 {
            let remaining = |v: &Voice| (v.gains[0] + v.gains[1]) * (1. - v.pos / v.sound.len() as f32);
            let index = self
                .voices
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| remaining(a).total_cmp(&remaining(b)))
                .unwrap()
                .0;
            self.voices.swap_remove(index);
        }
        self.voices.push(v);
    }
    fn play(&mut self, sound: Sound, bus: Bus, gain: f32, ms: f32, rate: f32, pan: f32, wet: f32) {
        self.strike(sound as usize, bus, gain, ms, rate, pan, wet, 1.);
    }
    fn throat(&mut self, x: i8, k: usize, phase: u8) {
        use Bus::*;
        let k = k.min(15);
        let p = x as f32 * 0.007;
        let r = random(&mut self.rng);
        let len = self.tick.saturating_add(1);
        let full = phase >= 2 || self.last_voice[k] == 0 || len - self.last_voice[k] > 11600;
        let pitch = [
            1.22, 0.87, 1.1, 0.67, 0.91, 1.27, 0.62, 0.81, 0.59, 0.79, 1.16, 0.94, 1.09, 0.88, 1., 0.96,
        ][k] * (1. + r * 0.073);
        if phase < 3 {
            self.strike(
                if k > 10 {
                    8
                } else if k % 2 == 0 {
                    9
                } else {
                    10
                },
                Body,
                if phase == 2 { 0.68 } else { 0.49 },
                8. + r * 4.,
                pitch,
                p,
                0.41,
                0.81,
            );
        }
        if !full {
            return;
        }
        self.last_voice[k] = len;
        let (tone, throat, delay, fold, weight) = match phase {
            0 => (1.32, 0.27, 17., 13, 0.35),
            1 => (0.87, 0.61, 21., 11, 0.47),
            2 => (
                0.76 + 0.14 * r,
                0.74,
                37.,
                if k % 3 == 0 { 13 } else { 12 },
                0.48,
            ),
            _ => (
                0.91,
                0.91,
                0.,
                [13, 11, 12, 11, 13, 12, 11, 12, 11, 13, 11][k % 11],
                0.49,
            ),
        };
        let tone = tone
            * if k >= 11 {
                1.
            } else {
                [
                    1.09, 0.88, 1.12, 0.74, 0.99, 1.19, 0.82, 0.76, 0.73, 0.95, 1.08,
                ][k]
            };
        let fall = if phase == 2 { 1. } else { 0.72 };
        self.strike(
            palette::CALLS + k,
            Far,
            throat,
            delay,
            tone * (1. + 0.073 * r),
            p,
            fall,
            0.78,
        );
        self.strike(fold, Body, weight, 11. + 9. * r, pitch, p, fall, 0.69);
        if k < 11 && (phase == 2 || (phase == 3 && r > 0.16)) {
            self.strike(
                palette::CALLS + k,
                Far,
                if phase == 2 { 0.31 } else { 0.18 },
                84. + r * 43.,
                tone * (0.62 + 0.13 * r),
                p * 0.73,
                1.,
                0.39,
            );
        }
        if phase == 2 || phase == 3 {
            let rasp = if k % 3 == 1 {
                Sound::Hiss
            } else {
                Sound::Breath
            };
            self.play(rasp, Far, 0.23, 84. + 37. * r, pitch * 0.81, p * 0.77, 0.89);
        }
    }
    pub fn cue(&mut self, c: Cue) {
        use Bus::*;
        use Cue::*;
        use Sound as S;
        if matches!(
            c,
            Cue::Snarl(..) | Cue::Cry(..) | Cue::Rush(..) | Cue::Boss | Cue::Damage
        ) {
            self.tension = 1.;
        }
        match c {
            Shot(model) => {
                let i = crate::book::RACK
                    .iter()
                    .position(|&g| g == model)
                    .unwrap_or(model % 8);
                // Desert Eagle layers a lower mechanical snap over the revolver sample.
                let voice = if i == 8 { 0 } else { i };
                let mut pan = 0.063 * random(&mut self.rng);
                if model == 16 {
                    self.twin_side = -self.twin_side;
                    pan += self.twin_side;
                }
                let (rate, wet, color, level) = match self.mix {
                    1 => (1.061, 0.39, 0.95, 0.95),
                    2 => (0.88, 0.96, 0.71, 1.),
                    _ => (1., 0.63, 0.86, 1.),
                };
                let power = [0.81, 0.45, 0.55, 0.78, 0.63, 0.59, 0.38, 0.35, 0.68][i]
                    * level
                    * (1. - 0.32 * self.burst);
                let v = random(&mut self.rng);
                self.strike(
                    voice,
                    Near,
                    power * (1. + v * 0.044),
                    0.,
                    rate * (1. + v * 0.035),
                    pan,
                    wet,
                    color,
                );
                if i != 7 {
                    let tone = [0.79, 1.24, 1.3, 0.68, 0.92, 1.16, 0.87, 0.9, 0.72][i];
                    let transient = [
                        S::Snap,
                        S::Clasp,
                        S::Tick,
                        S::Split,
                        S::Boards,
                        S::Iron,
                        S::Jaw,
                        S::Fire,
                        S::Breech,
                    ][i];
                    self.play(
                        transient,
                        Detail,
                        0.18 + v * 0.04,
                        2. + v * 1.5,
                        tone,
                        -pan,
                        0.53,
                    );
                    if self.burst < 0.52 {
                        self.strike(
                            voice,
                            Far,
                            0.16,
                            69. + v * 23.,
                            rate * 0.88,
                            0.5 * v,
                            0.91,
                            0.19,
                        );
                        self.play(S::Fall, Far, 0.14, 115. - v * 19., tone, -0.42 * v, 0.84);
                    }
                }
                match i {
                    7 => {
                        if self.burst < 0.18 {
                            self.play(S::Fire, Far, 0.26, 3., 0.84, pan, 0.95);
                        }
                    }
                    6 => self.play(
                        S::Clatter,
                        Detail,
                        0.28,
                        17.,
                        0.81 + self.burst * 0.18,
                        -pan,
                        0.43,
                    ),
                    0 | 3 => self.play(S::Crumble, Far, 0.24, 75., 0.95, -0.43, 0.9),
                    4 | 5 => self.play(S::Clasp, Detail, 0.09, 45., 1.23, -pan, 0.44),
                    _ => {}
                }
                // Dry crack, chest resonance and a return from the far edge of the field.
                if self.burst < 0.34 && matches!(i,0|3|4|5) {
                    self.play(S::Pulse, Body, 0.24, 8., if i==3{0.81}else{1.08},pan,0.31);
                    self.play(S::Boards, Far, 0.11, 169.+19.*v, 0.77+v*0.04, -0.69*v,0.96);
                }
                if self.burst < 0.41 {
                    self.play(S::Scuff, Far, 0.21, 56., 0.73, -pan, 0.94);
                }
                self.burst = (self.burst + 0.63).min(1.);
                self.blast = 1.;
            }
            Claws(x, range, k) => {
                let pan = x as f32 * 0.007;
                let d = range as f32 / 255.;
                let rate = match k {
                    4 | 7..=9 => 0.63,
                    1 | 6 => 1.23,
                    _ => 0.91,
                };
                self.strike(
                    S::Clatter as usize,
                    Far,
                    0.40 - 0.34 * d,
                    0.,
                    rate,
                    pan,
                    0.57,
                    0.94 - 0.71 * d,
                );
                let scuttle = random(&mut self.rng);
                for i in 1..=1 + k % 3 {
                    self.play(
                        if i == 1 { S::Clatter } else { S::Tick },
                        Detail,
                        (0.19 - 0.16 * d) / (i as f32),
                        i as f32 * (15. + scuttle * 5.),
                        rate * (1. + 0.08 * i as f32),
                        pan + scuttle * 0.13,
                        0.42,
                    );
                }
                // A soft grit release follows the planted foot, offset from the nail taps.
                let scrape = random(&mut self.rng);
                self.play(
                    if k % 2 == 0 { S::Sand } else { S::Scuff },
                    Far,
                    (0.28 - 0.2 * d).max(0.),
                    22. + 10. * scrape,
                    0.78 * rate,
                    pan * 0.9,
                    0.73,
                );
                if k == 5 || k == 1 {
                    self.play(
                        S::Tick,
                        Detail,
                        0.036 * (1. - d),
                        if k == 5 { 24. } else { 10. },
                        if k == 5 { 0.64 } else { 1.31 },
                        pan,
                        0.38,
                    );
                }
                if rate < 0.7 {
                    self.play(S::Fall, Far, 0.09 - 0.071 * d, 3., 0.82, pan, 0.72)
                }
            }
            Tread(x, range, k) => {
                let pan = x as f32 * 0.008;
                let level = 0.185 * (1. - 0.82 * range as f32 / 255.);
                self.play(
                    S::Step,
                    Far,
                    level,
                    0.,
                    [1.05, 0.79, 0.68][k as usize],
                    pan,
                    0.36,
                );
                if k > 0 {
                    self.play(
                        if k == 2 { S::Scuff } else { S::Sand },
                        Far,
                        level * 0.86,
                        12.,
                        0.84,
                        pan,
                        0.52,
                    );
                }
            }
            Cry(x, k) => self.strike(
                palette::CALLS + 11 + (k.saturating_sub(4) % 5) as usize,
                Far,
                0.46,
                0.,
                0.90,
                x as f32 * 0.007,
                0.53,
                0.92,
            ),
            Snarl(x, k) => {
                self.throat(x, k.saturating_sub(1) % 11, 3);
            }
            Voice(x, k, phase) => self.throat(x, k, phase),
            Land(x, person) => {
                let pan = x as f32 * 0.007;
                self.strike(
                    15,
                    Body,
                    if person { 0.48 } else { 0.62 },
                    0.,
                    if person { 1.14 } else { 0.98 },
                    pan,
                    0.61,
                    0.61,
                );
                self.play(
                    if person { S::Scuff } else { S::Clatter },
                    Detail,
                    0.29,
                    24.,
                    0.78,
                    pan,
                    0.42,
                )
            }
            Distant(id, side, range) => {
                let d = range as f32 / 255.;
                self.strike(
                    id,
                    Far,
                    0.74 - 0.22 * d,
                    0.,
                    0.94,
                    side as f32 * 0.0081,
                    0.98 + d * 0.19,
                    0.70 - 0.47 * d,
                );
            }
            Hit(x) | Crit(x) | Human(x, _) => {
                let crit = matches!(c, Crit(_) | Human(_, true));
                let human = matches!(c, Human(..));
                let pan = x as f32 * 0.0064;
                let gain = if crit { 1.05 } else { 0.91 };
                let lag = if self.blast > 0.75 { 6. } else { 0. };
                let splash = random(&mut self.rng);
                self.strike(
                    if human { 8 } else { 9 },
                    Body,
                    0.47 * gain,
                    15. + splash * 9.,
                    1. + splash * 0.11,
                    pan,
                    0.49,
                    0.71,
                );
                self.play(
                    if human { S::Sinew } else { S::Plate },
                    Body,
                    0.49 * gain * (1. - 0.40 * self.impact),
                    lag,
                    1.,
                    pan,
                    0.37,
                );
                let (layer, delay, speed) = match self.mix {
                    1 => (if human { S::Flesh } else { S::Snap }, 4., 1.12),
                    2 => (if human { S::Tumble } else { S::Split }, 13., 0.68),
                    _ => (if human { S::Skin } else { S::Shell }, 7., 0.86),
                };
                self.play(
                    layer,
                    Body,
                    0.21 * gain,
                    lag + delay + 3. * splash,
                    speed * (1. + 0.16 * splash),
                    pan,
                    0.67,
                );
                if crit {
                    self.play(S::Iron, Body, 0.17, lag + 12., 1.29, pan * 0.71, 0.62);
                    if self.impact < 0.46 {
                        self.play(S::Bloom, Music, 0.12, lag + 38., 0.749154, pan * 0.53, 0.56);
                    }
                }
                self.impact = 1.;
                self.weight_pan = pan;
            }
            Weight(k) => {
                let pan = self.weight_pan;
                let (sound, level, rate) = match k {
                    0 => (S::Shell, 0.63, 0.78),
                    1 => (S::Snap, 0.56, 1.21),
                    2 => (S::Tumble, 0.57, 0.94),
                    _ => (S::Tear, 0.49, 1.07),
                };
                self.play(sound, Body, level, 14., rate, pan, 0.55);
            }
            Rupture(big, x) => {
                let pan = x as f32 * 0.0066;
                self.play(
                    if big { S::Spine } else { S::Skin },
                    Body,
                    0.87,
                    16.,
                    if big { 0.83 } else { 1.03 },
                    pan,
                    0.5,
                );
                self.play(S::Sand, Detail, 0.32, 73., 0.66, pan - 0.23, 0.61);
                self.play(S::Tear, Detail, 0.35, 43., 0.88, pan + 0.26, 0.45);
                self.impact = 1.;
            }
            Groundfall => self.play(S::Fall, Body, 0.89, 0., 0.87, 0., 0.74),
            Damage => {
                self.shock = 1.;
                self.play(S::Wound, Wounded, 0.85, 0., 1., 0., 0.41);
                self.impact = 1.;
            }
            Rush(side) => {
                let p = side as f32 * 0.82;
                self.play(S::Rush, Far, 0.93, 0., 1.12, p, 0.47);
                self.play(S::Jaw, Far, 0.47, 68., 0.91, p * 0.37, 0.69);
            }
            Foe(side) => {
                let p = side as f32 * 0.008;
                self.play(S::Lunge, Far, 0.60, 0., 1.59, p, 0.38);
                self.play(S::Hiss, Far, 0.32, 13., 1.24, p, 0.43);
            }
            Alarm => self.play(S::Creak, Far, 0.55, 0., 0.82, -0.09, 1.05),
            Rustle => self.play(S::Scuff, Detail, 0.32, 0., 1.27, 0.21, 0.52),
            Snare => {
                self.play(S::Tear, Body, 0.81, 0., 0.78, 0., 0.41);
                self.play(S::Jaw, Body, 0.49, 45., 0.66, 0., 0.72);
            }
            Gulp => {
                self.strike(10, Body, 0.59, 12., 0.83, 0.09, 0.56, 0.81);
                self.play(S::Skin, Body, 0.68, 0., 0.54, 0., 0.45);
                self.play(S::Pulse, Body, 0.82, 84., 0.63, 0., 0.76);
            }
            Block => self.play(S::Iron, Body, 0.68, 0., 0.87, 0., 0.67),
            Hoof(i) => self.play(
                S::Hooves,
                Detail,
                if i < 2 { 0.194 } else { 0.16 },
                0.,
                0.88 + 0.073 * i as f32,
                if i % 2 == 0 { -0.14 } else { 0.14 },
                0.31,
            ),
            Nicker => self.play(S::Breath, Detail, 0.36, 0., 0.92, -0.06, 0.48),
            Step => {
                self.foot *= -1.;
                self.play(S::Step, Detail, 0.082, 0., 1., 0.16 * self.foot, 0.27);
            }
            Handle(id, millis) => {
                let i = crate::book::RACK.iter().position(|&a| a == id).unwrap_or(0);
                let t = millis as f32;
                let r = random(&mut self.rng);
                let pitch = [0.91, 1.06, 1.2, 0.71, 0.84, 1.31, 0.63, 0.74, 0.94][i] * (1. + r * 0.046);
                let (pickup, travel, land) = match i {
                    0 => (S::Clasp, S::Sand, S::Bronze),
                    1 => (S::Tick, S::Scuff, S::Clasp),
                    2 => (S::Snap, S::Sand, S::Tick),
                    3 => (S::Boards, S::Creak, S::Clasp),
                    4 => (S::Clasp, S::Scuff, S::Breech),
                    5 => (S::Tick, S::Sand, S::Clasp),
                    6 => (S::Breech, S::Clatter, S::Boards),
                    _ => (S::Clasp, S::Hiss, S::Breath),
                };
                self.play(pickup, Detail, 0.27, 0., pitch, -0.16, 0.32);
                self.play(travel, Detail, 0.24, t * 0.17, pitch * 0.86, 0.19, 0.52);
                if matches!(i, 0 | 5 | 6) {
                    self.strike(14, Detail, 0.25, t * 0.27, pitch, 0.12, 0.46, 0.55);
                    self.strike(14, Detail, 0.19, t * 0.56, pitch * 1.13, -0.22, 0.42, 0.6);
                }
                self.play(land, Detail, 0.13, t * (0.73 + 0.03 * r), pitch, 0., 0.44);
                let close = [
                    S::Iron,
                    S::Boards,
                    S::Snap,
                    S::Tumble,
                    S::Iron,
                    S::Snap,
                    S::Clasp,
                    S::Hiss,
                    S::Iron,
                ][i];
                self.play(S::Breath, Far, 0.09, t * 0.22, pitch * 0.81, -0.24, 0.76);
                self.play(
                    close,
                    Detail,
                    0.21,
                    t * 0.63 + 13. * r,
                    pitch * 0.78,
                    0.15,
                    0.56,
                );
                self.play(S::Scuff, Detail, 0.21, t * 0.67, pitch, -0.1, 0.63);
            }
            Settle(id) => {
                let (tail, speed) = match id {
                    4 => (S::Clasp, 0.82),
                    16 => (S::Tick, 1.03),
                    17 => (S::Boards, 0.83),
                    18 => (S::Hiss, 0.87),
                    2 => (S::Breech, 0.88),
                    20 => (S::Clasp, 1.26),
                    8 => (S::Fall, 0.79),
                    _ => (S::Creak, 1.2),
                };
                self.play(tail, Detail, 0.218, 0., speed, 0., 0.39);
                self.play(S::Boards, Body, 0.116, 7., 0.78 * speed, 0.06, 0.58);
            }
            Reload => {
                self.play(S::Breech, Detail, 0.52, 0., 0.93, 0.16, 0.35);
                self.play(S::Sand, Detail, 0.22, 118., 0.92, -0.22, 0.26);
            }
            Click => self.play(S::Clasp, Detail, 0.47, 0., 0.89, 0.10, 0.40),
            Stop(place) => match place {
                11 | 12 | 18 => {
                    // Pitch falls through the wreck. Depots answer one another a fifth apart.
                    let tune = if place == 18 { 1.125 } else { 0.75 };
                    for (ms, gain) in [(0., 0.27), (364., 0.12), (668., 0.051)] {
                        self.play(S::Toll, Far, gain, ms, tune, -0.46 + ms * 0.0012, 1.16);
                        self.play(S::Hiss, Far, gain * 0.9, ms + 53., 0.75, 0.4, 0.74);
                    }
                    if place == 11 {
                        self.play(S::Creak, Far, 0.56, 204., 0.52, -0.55, 1.24);
                    }
                }
                13 | 15 => {
                    self.play(S::Boards, Far, 0.36, 99., 0.69, 0.36, 0.92);
                    self.play(S::Sand, Far, 0.3, 353., 0.8, -0.41, 0.83);
                }
                14 | 16 | 19 => {
                    self.play(S::Creak, Far, 0.52, 0., 0.49, -0.33, 1.15);
                    self.play(S::Breath, Far, 0.35, 352., 0.65, 0.62, 1.1);
                    self.play(S::Veil, Music, 0.11, 766., 0.75, -0.1, 1.1);
                }
                0 | 7 => {
                    // A long brass call and a reply from down the line.
                    for (offset, gain) in [(0., 0.39), (452., 0.18)] {
                        self.play(S::Toll, Far, gain, offset, 0.89, -0.41, 1.1);
                        self.play(S::Veil, Music, gain * 0.54, offset + 42., 1.34, 0.36, 1.3);
                        self.play(S::Hiss, Far, gain * 0.55, offset + 83., 0.61, 0.2, 0.96);
                    }
                }
                4 => {
                    // The three knocks in the ledger. The line answers a little too late.
                    for ms in [0., 85., 224., 724.] {
                        self.play(S::Tick, Detail, 0.48, ms, 0.91, -0.25, 0.29);
                        self.play(S::Clasp, Far, 0.22, ms + 21., 1.14, 0.16, 0.81)
                    }
                }
                6 => {
                    self.play(S::Toll, Far, 0.5, 0., 0.74, 0., 1.3);
                    self.play(S::Toll, Far, 0.17, 254., 0.73, -0.58, 1.3);
                }
                2 | 5 => {
                    self.play(S::Creak, Far, 0.49, 0., 0.61, -0.17, 1.1);
                    self.play(S::Bloom, Music, 0.22, 213., 1.05, 0.21, 1.25)
                }
                _ => self.cue(Gift),
            },
            Tap => self.play(S::Tick, Detail, 0.122, 0., 0.91, 0., 0.19),
            Gather => self.play(S::Gather, Detail, 0.22, 0., 0.97, 0.09, 0.42),
            Blast => {
                self.play(S::Crumble, Body, 0.91, 0., 0.95, 0., 0.98);
                self.play(S::Sand, Far, 0.43, 120., 0.54, 0.31, 0.73);
            }
            Gift | Buy | Clear => {
                self.play(S::Bronze, Detail, 0.23, 0., 1., -0.1, 0.6);
                self.play(S::Bloom, Music, 0.165, 10., 1., 0.16, 0.91);
                self.play(S::Bloom, Music, 0.103, 81., 1.5, -0.18, 0.87);
                if c == Clear {
                    self.play(S::Veil, Music, 0.186, 22., 1., 0., 0.67);
                }
            }
            Fail => self.play(S::Tick, Detail, 0.28, 0., 0.59, 0., 0.19),
            Death | Boss => {
                self.play(
                    S::Toll,
                    Music,
                    0.42,
                    0.,
                    if c == Death { 0.74 } else { 1. },
                    0.,
                    1.,
                );
                self.play(S::Jaw, Far, 0.59, 89., 0.55, 0.13, 1.07);
            }
        }
    }

    fn score(&mut self, level: u8) {
        // Swells are tied to the scene. Tuned material leaves open air
        // between phrases, with no repeating plucked melody.
        let breeze = random(&mut self.rng);
        if self.burst < 0.12 && self.tension < 0.33 {
            match level {
                5 => self.play(Sound::Creak, Bus::Far, 0.063, 120., 0.72, breeze * 0.78, 1.),
                6 => self.play(Sound::Hiss, Bus::Far, 0.033, 66., 0.59, breeze * 0.57, 0.83),
                1 if self.beat % 3 == 2 => {
                    self.play(Sound::Veil, Bus::Music, 0.048, 90., 1.4983, 0.23, 0.97)
                }
                _ => {}
            }
        }
        if level == 3 {
            self.play(Sound::Pulse, Bus::Music, 0.083, 0., 0.86, 0., 0.78)
        }
        self.next = self.tick
            + if level == 3 {
                60480
            } else {
                (184560. + breeze * 17591.) as u64
            };
        self.beat += 1;
    }
    fn air_score(&mut self, level: u8) -> [f32; 2] {
        const TAU: f32 = std::f32::consts::TAU;
        self.tension *= 0.999982;
        let mut s = [0.; 6];
        for (i, f) in [55., 73.416, 110.19, 146.83, 0.091, 0.047]
            .iter()
            .enumerate()
        {
            let p = &mut self.phases[i];
            *p += f * TAU / HZ;
            if *p >= TAU {
                *p -= TAU
            }
            s[i] = p.sin()
        }
        let air = (0.5 + 0.5 * s[4]).powi(2);
        let bow = (0.5 - 0.5 * s[5]).powi(2);
        let gain = if level == 1 {
            0.011
        } else {
            0.0032 + self.dark * 0.007 + self.tension * 0.016
        };
        let pedal = (s[1] + s[3] * 0.37) * air;
        let reply = (s[0] * 0.66 + s[2] * 0.38) * bow;
        let envelope = gain
            * (1. - 0.89 * self.blast.max(self.impact).max(self.shock))
            * (self.tick as f32 / 37025.).min(1.);
        [
            envelope * (pedal + reply * 0.74),
            envelope * (reply + pedal * 0.77),
        ]
    }
    pub fn render(&mut self, data: &mut [i16], level: u8) {
        if level == 0 {
            data.fill(0);
            self.voices.clear();
            if !self.silent {
                self.room.clear();
                self.dc = [0.; 2];
                self.blast = 0.;
                self.shock = 0.;
                self.impact = 0.;
                self.burst = 0.;
                self.silent = true;
            }
            return;
        }
        self.silent = false;
        for pair in data.chunks_exact_mut(2) {
            if level!=8 && self.tick >= self.next {
                self.score(level);
            }
            self.cave += (f32::from(level == 5) - self.cave) * 0.000115;
            self.water += (f32::from(level == 6) - self.water) * 0.00005;
            self.dark += (f32::from(self.night || level == 3 || level == 5) - self.dark) * 0.00008;
            self.impact *= 0.99958;
            self.shock *= 0.999869;
            self.blast *= 0.99956;
            self.burst *= 0.99990;
            let crowd = self.blast.max(self.impact);
            // Offline single effects use bus 8. Atmosphere belongs to the scene,
            // never to each of the overlapping footsteps or shots.
            let mut dry = if level==8 {[0.;2]}else{ self.air_score(level) };
            let mut send = [0.; 2];
            for k in 0..2 {
                let n = random(&mut self.rng);
                self.wind[k] += 0.025 * (n - self.wind[k]);
                self.air[k] += 0.007 * (self.wind[k] - self.air[k]);
                if level==8 {continue;}
                dry[k] += (self.wind[k] - self.air[k])
                    * (0.020 + 0.014 * self.dark + 0.022 * self.water + 0.008 * self.phases[4].sin())
                    * (1. - 0.19 * crowd)
                    * (1. - 0.75 * self.cave);
            }
            let mut i = 0;
            while i < self.voices.len() {
                let voice = &mut self.voices[i];
                if self.tick < voice.start {
                    i += 1;
                    continue;
                }
                let j = voice.pos as usize;
                if j + 1 >= voice.sound.len() {
                    self.voices.swap_remove(i);
                    continue;
                }
                let frac = voice.pos - j as f32;
                let x = voice.sound[j] + (voice.sound[j + 1] - voice.sound[j]) * frac;
                voice.pos += voice.rate;
                voice.low += (x - voice.low) * voice.cut;
                let duck = match voice.bus {
                    Bus::Near if j > 280 => 1. - 0.54 * self.impact * ((j - 280) as f32 / 184.).min(1.),
                    Bus::Music => 1. - 0.62 * crowd,
                    Bus::Far => 1. - 0.21 * self.impact,
                    Bus::Detail => 1. - 0.29 * crowd,
                    _ => 1.,
                };
                let v = voice.low
                    * duck
                    * if voice.bus == Bus::Wounded {
                        1.
                    } else {
                        1. - 0.78 * self.shock
                    };
                for k in 0..2 {
                    let s = v * voice.gains[k];
                    dry[k] += s;
                    send[k] += s * voice.wet;
                }
                i += 1;
            }
            let wet = self.room.advance(send, self.dark, self.cave, self.water);
            let amount = (0.81 + 0.08 * self.dark + 0.18 * self.cave) * (1. - crowd * 0.19);
            for k in 0..2 {
                let x = dry[k] * (1. - 0.21 * self.cave) + wet[k] * amount;
                self.dc[k] += 0.0026 * (x - self.dc[k]);
                let a = (x - self.dc[k]) * 0.94;
                // Preserve the transient, with a smooth knee and some true-peak margin.
                let excess = (a.abs() - 0.58).max(0.);
                let limited = a.signum() * (a.abs().min(0.58) + excess / (1. + excess * 3.65));
                pair[k] = (limited * 28500.) as i16;
            }
            self.tick += 1;
        }
    }
}

#[cfg(target_os = "macos")]
extern "C" {
    fn moon_buffered() -> usize;
}
pub struct Radio {
    tx: std::sync::mpsc::SyncSender<Cue>,
    mode: std::sync::Arc<std::sync::atomic::AtomicU8>,
}
use std::sync::atomic::Ordering::Relaxed;
impl Radio {
    pub fn start() -> Self {
        let (tx, rx) = std::sync::mpsc::sync_channel(32);
        let mode = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(0));
        let active = mode.clone();
        let _ = std::thread::Builder::new()
            .name("telegraph".into())
            .spawn(move || {
                use std::time::{Duration, Instant};
                let mut music = Music::new();
                // 480 stereo frames at 48 kHz. Preserve the phone driver's native
                // packet size. The Mac producer is paced by the audio callback.
                #[cfg(target_os = "macos")]
                let mut data = [0i16; 960];
                #[cfg(not(target_os = "macos"))]
                let mut data = [0i16; 1920];
                let mut wake = Instant::now();
                #[cfg(not(target_os = "macos"))]
                let mut out: Option<std::fs::File> = None;
                loop {
                    let raw = active.load(Relaxed);
                    if raw == 255 {
                        break;
                    }
                    music.mix = raw >> 4;
                    let mode = raw & 15;
                    let level = if mode == 4 { 2 } else { mode };
                    music.night(mode == 4);
                    if level == 255 {
                        break;
                    }
                    #[cfg(target_os = "macos")]
                    if level != 0 && unsafe { moon_buffered() } >= 2 * data.len() {
                        std::thread::sleep(Duration::from_millis(2));
                        continue;
                    }
                    while let Ok(c) = rx.try_recv() {
                        if level != 0 {
                            music.cue(c)
                        }
                    }
                    music.render(&mut data, level);
                    if level > 0 {
                        #[cfg(target_os = "macos")]
                        unsafe {
                            extern "C" {
                                fn moon_audio(p: *const i16, n: usize);
                            }
                            moon_audio(data.as_ptr(), data.len());
                        }
                        #[cfg(not(target_os = "macos"))]
                        {
                            use std::io::Write;
                            if out.is_none() {
                                out = std::fs::OpenOptions::new()
                                    .write(true)
                                    .open("/dev/violet/audio")
                                    .ok();
                                if out.is_none() {
                                    std::thread::sleep(Duration::from_millis(500));
                                    continue;
                                }
                            }
                            // The phone and host are both little-endian. The slice does not outlive this write.
                            let bytes = unsafe {
                                std::slice::from_raw_parts(data.as_ptr().cast::<u8>(), data.len() * 2)
                            };
                            if out.as_mut().unwrap().write_all(bytes).is_err() {
                                out = None
                            }
                        }
                    } else {
                        #[cfg(not(target_os = "macos"))]
                        {
                            out = None;
                        }
                    }
                    #[cfg(target_os = "macos")]
                    if level != 0 {
                        std::thread::sleep(Duration::from_millis(4));
                        wake = Instant::now();
                        continue;
                    }
                    wake += Duration::from_millis(20);
                    let now = Instant::now();
                    if wake > now {
                        std::thread::sleep(wake - now)
                    } else if now.duration_since(wake).as_millis() > 45 {
                        wake = now
                    }
                }
            });
        Self { tx, mode }
    }
    pub fn set(&self, level: u8) {
        self.mode.store(level, Relaxed)
    }
    pub fn play(&self, c: Cue) {
        let _ = self.tx.try_send(c);
    }
}
impl Drop for Radio {
    fn drop(&mut self) {
        self.set(255)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn energy(b: &[i16], ch: usize) -> f64 {
        b.iter()
            .skip(ch)
            .step_by(2)
            .map(|x| (*x as f64).powi(2))
            .sum()
    }
    #[test]
    fn palette_is_finite_bounded_and_varies_each_take() {
        let bank = palette::palette();
        let bytes = bank.iter().map(|s| s.len() * 4).sum::<usize>();
        eprintln!("Resident cue bank {bytes} bytes");
        assert!(bytes < 16 * 1024 * 1024, "bank bytes {}", bytes);
        for family in bank.chunks_exact(TAKES) {
            for t in family {
                assert!(t.iter().all(|x| x.is_finite() && x.abs() <= 1.0001));
                assert!(t.iter().any(|x| x.abs() > 0.95));
            }
            assert_ne!(family[0], family[1]);
            assert_ne!(family[1], family[2]);
        }
    }
    #[test]
    fn pan_and_distance_come_through_on_both_speakers() {
        let scene = |cue| {
            let mut m = Music::new();
            let mut b = vec![0; 9600];
            m.cue(cue);
            m.render(&mut b, 2);
            let left = energy(&b, 0);
            let right = energy(&b, 1);
            (left, right)
        };
        for side in [-100, 100] {
            for c in [
                Cue::Hit(side),
                Cue::Crit(side),
                Cue::Foe(side),
                Cue::Distant(0, side, 120),
                Cue::Rupture(true, side),
            ] {
                let (l, r) = scene(c);
                assert!(
                    l.min(r) > 1000000. && l.max(r) > l.min(r) * 1.45,
                    "{c:?}: {l} {r}"
                );
                assert_eq!(side > 0, r > l);
            }
        }
        let (l, r) = scene(Cue::Distant(0, 0, 230));
        let (a, b) = scene(Cue::Distant(0, 0, 40));
        assert!(l + r < (a + b) * 0.75);
    }
    #[test]
    fn rapid_fire_remains_bounded_and_mute_kills_returns() {
        let mut m = Music::new();
        let mut b = vec![0i16; 960];
        for i in 0..220 {
            for c in [
                Cue::Shot(i % 16),
                Cue::Hit(90),
                Cue::Rupture(true, -90),
                Cue::Groundfall,
            ] {
                m.cue(c);
            }
            m.render(&mut b, 3);
            assert!(b.iter().all(|s| s.unsigned_abs() < 24500));
            assert!(m.voices.len() <= 40);
        }
        m.render(&mut b, 0);
        assert!(b.iter().all(|&s| s == 0));
        assert!(m.voices.is_empty());
        m.render(&mut b, 2);
        assert!(b.iter().all(|s| s.unsigned_abs() < 1500));
    }
    #[test]
    fn stereo_field_survives_mono_and_output_is_block_independent() {
        let passage = |n| {
            let mut out = vec![0; 96000];
            let mut m = Music::new();
            m.cue(Cue::Shot(0));
            m.cue(Cue::Crit(-48));
            for b in out.chunks_mut(n) {
                m.render(b, 2);
            }
            out
        };
        let b = passage(960);
        assert_eq!(b, passage(1920));
        let mono = b
            .chunks_exact(2)
            .map(|s| (s[0] as f64 + s[1] as f64).powi(2))
            .sum::<f64>();
        assert!(mono > 1.35 * (energy(&b, 0) + energy(&b, 1)));
    }
}

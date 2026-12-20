// Procedural foley shared by Violet, desktop, the browser and film capture.
// The sound generator has its own random stream. It never advances the game RNG.
use crate::math::*;
use std::{f32::consts::TAU, sync::OnceLock};
pub const RATE: usize = 48_000;
const HZ: f32 = RATE as f32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum Sound {
    Step,
    Bound,
    Whisper,
    Fan,
    Lance,
    Guard,
    Heavy,
    Stone,
    Hit,
    Tear,
    Finish,
    Eject,
    Insert,
    Ready,
    Blast,
    Leap,
    Land,
    Slash,
    Hurt,
    Fall,
    Door,
    Exit,
    Change,
    Growl,
    Focus,
    Pass,
    Shatter,
    Clatter,
}
use Sound::*;
const SOUNDS: &[Sound] = &[
    Step, Bound, Whisper, Fan, Lance, Guard, Heavy, Stone, Hit, Tear, Finish, Eject, Insert, Ready,
    Blast, Leap, Land, Slash, Hurt, Fall, Door, Exit, Change, Growl, Focus, Pass, Shatter, Clatter,
];

// Also read by the browser as one index and four floats.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Cue {
    pub sound: Sound,
    pub pitch: f32,
    pub gain: f32,
    pub pan: f32,
    pub delay: f32,
}
pub struct Track {
    pub cues: Vec<Cue>,
    random: Rng,
}
impl Track {
    pub fn new() -> Self {
        Self {
            cues: Vec::with_capacity(12),
            random: Rng(0xdef67bba),
        }
    }
    pub fn play(&mut self, sound: Sound) {
        self.at(sound, O, 1.);
    }
    pub fn at(&mut self, sound: Sound, offset: V, volume: f32) {
        let distance = offset.len();
        if distance > 535. || self.cues.len() >= 32 {
            return;
        }
        let pan = (world_to_display(offset).x / 210.).clamp(-0.83, 0.83);
        let amount = match sound {
            Step | Bound | Slash | Hit | Tear | Finish | Stone => 0.115,
            Whisper | Guard | Fan | Lance | Heavy => 0.048,
            _ => 0.033,
        };
        let pitch = 1. + self.random.range(-amount, amount);
        let gain = volume * self.random.range(0.94, 1.) / (1. + distance * distance * 0.000009);
        let delay = match sound {
            Hit | Tear | Finish => 0.009,
            Stone => 0.024,
            _ => 0.,
        } + distance * 0.000051;
        self.cues.push(Cue {
            sound,
            pitch,
            gain,
            pan,
            delay,
        });
    }
}

struct Clip {
    dry: Vec<f32>,
    rng: Rng,
}
impl Clip {
    // Short attack, exponential decay. All times in milliseconds.
    fn layer(
        &mut self,
        start: f32,
        rise: f32,
        decay: f32,
        level: f32,
        mut wave: impl FnMut(f32, &mut Rng) -> f32,
    ) {
        let first = (start * 48.) as usize;
        let len = ((rise + decay * 7.5) * 48.) as usize;
        self.dry.resize(self.dry.len().max(first + len), 0.);
        let fade = (-1. / (decay * 48.)).exp();
        let mut env = level;
        let attack = (rise * 48.).max(2.);
        for (i, sample) in self.dry[first..first + len].iter_mut().enumerate() {
            let t = i as f32;
            let value = if t < attack {
                level * ease(t / attack)
            } else {
                env *= fade;
                env
            };
            *sample += wave(t / HZ, &mut self.rng) * value;
        }
    }
    fn tone(&mut self, at: f32, from: f32, to: f32, rise: f32, decay: f32, gain: f32) {
        let mut phase = 0.;
        let mut bend = from - to;
        let fall = (-1. / ((rise + decay * 0.32) * 48.)).exp();
        self.layer(at, rise, decay, gain, |_, _| {
            phase += (to + bend) * TAU / HZ;
            if phase > TAU {
                phase -= TAU
            }
            bend *= fall;
            phase.sin()
        });
    }
    // Subtract two lowpasses for a band of grit, smoothing a second
    // time to soften the top end on small speakers.
    fn grit(&mut self, at: f32, low: f32, high: f32, rise: f32, decay: f32, gain: f32) {
        let (mut l, mut h, mut y) = (0., 0., 0.);
        let a = 1. - (-TAU * low / HZ).exp();
        let b = 1. - (-TAU * high / HZ).exp();
        let scale = 1.9 / b.sqrt();
        self.layer(at, rise, decay, gain, |_, rng| {
            let white = rng.range(-1., 1.);
            h += (white - h) * b;
            l += (white - l) * a;
            y += ((h - l) - y) * b;
            y * scale
        });
    }
    fn click(&mut self, t: f32, hz: f32, gain: f32) {
        self.grit(t, 1450., 11400., 0.12, 3.9, gain * 0.82);
        for (r, g, d) in [(1., 0.46, 12.), (1.753, 0.28, 7.), (2.36, 0.18, 16.)] {
            self.tone(t, hz * r * 1.04, hz * r, 0.16, d, gain * g)
        }
    }
    fn thump(&mut self, t: f32, f: f32, gain: f32) {
        self.tone(t, 3.6 * f, f, 0.67, 43., gain * 0.77);
        self.grit(t, 70., 640., 0.83, 23., gain * 0.63);
        self.grit(t, 420., 2800., 0.21, 8., gain * 0.48);
    }
    fn make(sound: Sound) -> Vec<f32> {
        let mut c = Self {
            dry: vec![],
            rng: Rng((sound as u32 + 17).wrapping_mul(0x87ab433)),
        };
        let (peak, room) = match sound {
            Step | Bound => {
                let big = sound == Bound;
                c.thump(
                    0.,
                    if big { 86. } else { 131. },
                    if big { 0.45 } else { 0.24 },
                );
                c.grit(4., 420., 3100., 5., 13., 0.31);
                c.grit(25., 700., 4900., 9., 21., 0.19);
                if big {
                    c.thump(24., 112., 0.34);
                    c.grit(39., 320., 1400., 7., 25., 0.18)
                }
                (if big { 0.20 } else { 0.14 }, 0.12)
            }
            Whisper => {
                // Compact, airy report with a dry double tick and short room tail.
                c.grit(0., 1100., 7350., 0.24, 5.8, 0.82);
                c.grit(1.4, 350., 1950., 1.3, 15., 0.64);
                c.tone(0., 1530., 371., 0.54, 13.5, 0.72);
                c.grit(6., 1920., 5380., 3., 14., 0.32);
                c.tone(0., 760., 127., 0.35, 27., 0.88);
                c.tone(4., 290., 106., 1.1, 31., 0.47);
                c.grit(7., 970., 3550., 4.3, 22., 0.29);
                c.click(21., 1650., 0.39);
                c.click(52., 1890., 0.5);
                c.click(121., 3270., 0.12);
                c.grit(61., 710., 2200., 1., 9., 0.115);
                (0.75, 0.205)
            }
            Fan | Lance | Guard | Heavy => {
                let heavy = sound == Heavy || sound == Fan;
                let tail = if heavy { 67. } else { 31. };
                c.thump(0., if heavy { 62. } else { 105. }, 1.28);
                c.grit(0., 1700., 11800., 0.12, 6., 0.91);
                c.grit(0.9, 290., 3760., 0.4, tail * 0.6, 0.78);
                c.grit(3., 40., 460., 1., tail, 0.82);
                c.tone(5., 385., 79., 0.8, tail, 0.58);
                if heavy {
                    c.thump(13., 84., 0.72);
                    c.click(145., 590., 0.28);
                }
                if sound == Lance {
                    c.tone(3., 2680., 391., 0.7, 34., 0.44);
                    c.click(55., 900., 0.47);
                }
                if sound == Guard || sound == Heavy {
                    (0.71, 0.36)
                } else {
                    (0.89, 0.29)
                }
            }
            Shatter => {
                c.grit(0., 3600., 12400., 0.18, 32., 0.49);
                for (i, f) in [2170., 3140., 4360., 2650., 1520., 3620., 2320., 4760.]
                    .into_iter()
                    .enumerate()
                {
                    let at = i as f32 * (3.1 + i as f32 * 3.3);
                    c.click(at, f, 0.47 / (1. + at * 0.014));
                    c.tone(
                        at,
                        f * 1.015,
                        f,
                        0.22,
                        21. + at * 0.09,
                        0.18 / (1. + at * 0.01),
                    );
                }
                (0.42, 0.32)
            }
            Clatter => {
                c.thump(0., 87., 0.62);
                for (t, f) in [(0., 620.), (12., 1170.), (62., 770.), (153., 530.)] {
                    c.click(t, f, 0.54);
                    c.tone(t, f * 1.04, f, 0.53, 36., 0.14);
                }
                (0.51, 0.28)
            }
            Stone => {
                c.grit(0., 980., 9500., 0.22, 9., 0.59);
                c.click(0., 2740., 0.72);
                c.tone(1., 4900., 1670., 1., 17., 0.13);
                c.click(37., 2100., 0.16);
                (0.27, 0.25)
            }
            Hit | Tear | Finish => {
                let n = if sound == Hit {
                    6
                } else if sound == Tear {
                    13
                } else {
                    23
                };
                c.thump(0., if n == 6 { 126. } else { 86. }, 0.62);
                c.grit(0., 450., 3650., 0.8, 14., 0.72);
                c.grit(5., 1800., 7600., 1., 22., 0.28);
                for j in 0..n {
                    let t = 5. + j as f32 * c.rng.range(4.6, 9.2);
                    let f = c.rng.range(290., 1430.);
                    let g = c.rng.range(0.22, 0.68) * (1. - j as f32 / (n + 3) as f32);
                    c.tone(t, f * 0.54, f * 1.85, 0.23, 4.2, g);
                    c.grit(t + 0.8, 1900., 8710., 0.25, 5.7, g * 0.75);
                    c.grit(t, 320., 3600., 0.4, 4.2, g);
                }
                if n > 6 {
                    c.grit(26., 160., 1600., 7., 32., 0.28)
                }
                if n > 13 {
                    c.thump(97., 59., 0.81);
                    c.grit(102., 150., 1040., 12., 59., 0.44)
                }
                (
                    if n == 6 {
                        0.48
                    } else if n == 13 {
                        0.59
                    } else {
                        0.75
                    },
                    0.15,
                )
            }
            Eject | Insert | Ready | Change => {
                let f = match sound {
                    Eject => 1350.,
                    Insert => 627.,
                    Change => 940.,
                    _ => 1920.,
                };
                c.click(0., f, 1.);
                c.click(if sound == Ready { 29. } else { 48. }, f * 0.68, 0.82);
                c.grit(7., 1100., 7700., 5., 14., 0.35);
                if sound != Ready {
                    c.grit(26., 270., 1700., 20., 28., 0.29)
                }
                if sound == Change {
                    c.click(94., 1460., 0.74)
                }
                if sound == Insert {
                    c.thump(37., 129., 0.46)
                }
                (if sound == Ready { 0.39 } else { 0.46 }, 0.18)
            }
            Blast => {
                c.grit(0., 210., 8900., 0.3, 29., 1.1);
                c.thump(6., 58., 1.46);
                c.tone(6., 172., 42., 2., 150., 1.06);
                c.grit(12., 36., 460., 5., 185., 1.26);
                c.grit(17., 72., 1310., 14., 102., 0.79);
                c.thump(61., 72., 0.57);
                c.grit(80., 530., 3100., 31., 128., 0.19);
                for i in 0..13 {
                    let t = 80. + i as f32 * c.rng.range(22., 52.);
                    let f = c.rng.range(880., 3800.);
                    c.click(t, f, 0.30 / (1. + t * 0.006));
                }
                (0.98, 0.42)
            }
            Leap | Slash => {
                let jump = sound == Leap;
                let rise = if jump { 98. } else { 42. };
                c.grit(0., 110., 640., rise, 27., 0.89);
                c.grit(rise * 0.46, 470., 1960., rise * 0.5, 22., 0.79);
                c.grit(rise * 0.79, 1640., 6700., rise * 0.27, 27., 0.68);
                // A moving resonance lifts through the rushing air, then falls away.
                let (mut low, mut band) = (0., 0.);
                c.layer(0., rise, if jump { 55. } else { 32. }, 0.82, |time, rng| {
                    let head = time * 1000. / rise;
                    let f =
                        (if jump { 0.09 } else { 0.23 }) * (1. - 0.75 * ease((head - 0.45) * 0.78));
                    low += f * band;
                    band += f * (rng.range(-1., 1.) - low - 0.22 * band);
                    band
                });
                if jump {
                    c.thump(17., 103., 0.48)
                } else {
                    c.grit(44., 520., 6700., 0.5, 9., 0.53)
                }
                (if jump { 0.43 } else { 0.525 }, 0.16)
            }
            Land | Hurt | Fall | Door => {
                c.thump(0., if sound == Land { 81. } else { 67. }, 1.);
                c.grit(7., 70., 740., 1., 65., 0.39);
                if sound == Door {
                    c.click(0., 559., 0.8);
                    c.click(81., 432., 0.33)
                }
                if sound == Hurt || sound == Fall {
                    c.tone(0., 209., 54., 0.8, 112., 0.68);
                    c.thump(111., 86., 0.35);
                    if sound == Fall {
                        c.grit(11., 60., 860., 9., 161., 0.58);
                        c.thump(245., 49., 0.73)
                    }
                }
                (
                    if sound == Door {
                        0.38
                    } else if sound == Land {
                        0.45
                    } else {
                        0.62
                    },
                    0.245,
                )
            }
            Exit => {
                c.grit(0., 90., 1060., 37., 71., 0.56);
                c.click(16., 687., 0.64);
                c.click(126., 463., 0.7);
                c.thump(145., 79., 0.57);
                (0.42, 0.31)
            }
            Focus => {
                // A short mechanical catch as the lamp draws in.
                c.grit(0., 650., 3450., 9., 21., 0.24);
                c.click(4., 1360., 0.65);
                c.click(45., 2340., 0.88);
                c.tone(45., 1880., 1650., 0.5, 36., 0.092);
                (0.32, 0.12)
            }
            Pass => {
                c.grit(0., 2200., 7400., 8., 11., 0.54);
                c.grit(6., 780., 3500., 8., 26., 0.86);
                c.tone(2., 2340., 640., 8., 16., 0.084);
                (0.29, 0.09)
            }
            Growl => {
                c.grit(0., 65., 680., 22., 79., 0.56);
                for j in 1..=7 {
                    let f = j as f32;
                    c.tone(0., 121. * f, 51. * f, 19., 117., 0.41 / f.sqrt())
                }
                c.thump(25., 74., 0.4);
                (0.49, 0.24)
            }
        };
        // Short, irregular reflections followed by damped recirculation.
        // Bake them once. No convolution work is needed during play.
        let size = c.dry.len() + if room > 0.3 { 20160 } else { 9600 };
        c.dry.resize(size, 0.);
        let mut mono = c.dry.clone();
        for (lag, weight) in [
            (619, 0.83),
            (1049, -0.72),
            (1637, 0.59),
            (2441, 0.44),
            (3469, -0.35),
        ] {
            let mut filtered = 0.;
            let mut echo = vec![0.; lag];
            for i in lag..size {
                let old = echo[i % lag];
                filtered += 0.39 * (c.dry[i - lag] + old * 0.43 - filtered);
                mono[i] += room * weight * filtered;
                echo[i % lag] = filtered;
            }
        }
        let max = mono.iter().map(|x| x.abs()).fold(0.001f32, f32::max);
        for (i, x) in mono.iter_mut().enumerate() {
            let v = 1.48 * *x / max;
            *x = peak * (v / (1. + 0.48 * v.abs())) * ease((size - i - 1) as f32 / 640.);
        }
        mono
    }
}
pub fn bank() -> &'static [Vec<f32>] {
    static BANK: OnceLock<Vec<Vec<f32>>> = OnceLock::new();
    BANK.get_or_init(|| {
        SOUNDS
            .iter()
            .enumerate()
            .map(|(index, &s)| {
                assert_eq!(index, s as usize);
                Clip::make(s)
            })
            .collect()
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub mod mix {
    use super::*;
    struct Voice {
        samples: &'static [f32],
        pos: f32,
        rate: f32,
        wait: usize,
        l: f32,
        r: f32,
    }
    pub struct Mixer {
        voices: Vec<Voice>,
    }
    impl Mixer {
        pub fn new() -> Self {
            bank();
            Self {
                voices: Vec::with_capacity(48),
            }
        }
        pub fn active(&self) -> bool {
            !self.voices.is_empty()
        }
        pub fn stop(&mut self) {
            self.voices.clear()
        }
        pub fn play(&mut self, c: Cue) {
            if self.voices.len() >= 48 {
                self.voices.remove(0);
            }
            let (r, l) = ((c.pan + 1.) * TAU * 0.125).sin_cos();
            self.voices.push(Voice {
                samples: &bank()[c.sound as usize],
                pos: 0.,
                rate: c.pitch,
                wait: (c.delay * HZ) as usize,
                l: l * c.gain,
                r: r * c.gain,
            });
        }
        pub fn render(&mut self, stereo: &mut [f32]) {
            stereo.fill(0.);
            self.voices.retain_mut(|v| {
                let skip = v.wait.min(stereo.len() / 2);
                v.wait -= skip;
                for pair in stereo[skip * 2..].chunks_exact_mut(2) {
                    let idx = v.pos as usize;
                    if idx + 1 >= v.samples.len() {
                        return false;
                    }
                    let a = v.samples[idx];
                    let sample = a + (v.samples[idx + 1] - a) * (v.pos - idx as f32);
                    pair[0] += sample * v.l;
                    pair[1] += sample * v.r;
                    v.pos += v.rate;
                }
                true
            });
            // Leave quiet actions untouched and round only the highest peaks.
            for x in stereo.iter_mut() {
                let over = x.abs() - 0.72;
                if over > 0. {
                    *x = x.signum() * (0.72 + over / (1. + 4. * over));
                }
            }
        }
        pub fn pcm(&mut self, tmp: &mut [f32], bytes: &mut [u8]) {
            self.render(tmp);
            for (sample, b) in tmp.iter().zip(bytes.chunks_exact_mut(2)) {
                b.copy_from_slice(&((*sample * 32767.) as i16).to_le_bytes());
            }
        }
    }
}

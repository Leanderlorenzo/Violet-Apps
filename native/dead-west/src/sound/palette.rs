//! Build short mono sounds in memory. No files, codecs or per-frame synthesis of
//! the costly filters. Each variation has its own grain and secondary transients.
use super::{random, HZ};
use std::f32::consts::TAU;
use std::sync::OnceLock;

pub const TAKES: usize = 3;
#[derive(Copy, Clone)]
#[repr(usize)]
pub enum Sound {
    // 0..16 are the individual player voices.
    Flesh = 16,
    Split,
    Shell,
    Fall,
    Step,
    Skin,
    Spine,
    Lunge,
    Iron,
    Breech,
    Tick,
    Clasp,
    Sand,
    Gather,
    Tear,
    Rush,
    Creak,
    Hiss,
    Scuff,
    Toll,
    Crumble,
    Jaw,
    Snap,
    Tumble,
    Pulse,
    Bronze,
    Bloom,
    Boards,
    Abyss,
    Fire,
    Sinew,
    Plate,
    Clatter,
    Wound,
    Hooves,
    Breath,
    Veil,
}
pub const CALLS: usize = Sound::Veil as usize + 1;
pub const COUNT: usize = CALLS + 16;
pub fn palette() -> &'static [Box<[f32]>] {
    static BANK: OnceLock<Vec<Box<[f32]>>> = OnceLock::new();
    BANK.get_or_init(|| {
        (0..COUNT * TAKES)
            .map(|i| {
                let mut b = Paint {
                    seed: crate::ink::noise(i as u32 + 35) | 1,
                    v: Vec::new(),
                };
                let k = i / TAKES;
                if k < 8 {
                    b.breaker(k);
                } else if k < 16 {
                    b.source(k, i % TAKES);
                } else if k >= CALLS {
                    b.voice(k - CALLS, i % TAKES);
                } else {
                    b.object(k);
                }
                b.finish()
            })
            .collect()
    })
}
struct Paint {
    seed: u32,
    v: Vec<f32>,
}
impl Paint {
    fn f(&mut self) -> f32 {
        0.5 + 0.5 * random(&mut self.seed)
    }
    fn region(&mut self, ms: f32, span: f32) -> &mut [f32] {
        let from = (ms * 48.) as usize;
        let end = from + (span * 48.) as usize;
        if self.v.len() < end {
            self.v.resize(end, 0.)
        }
        &mut self.v[from..end]
    }
    // High and low corners surround a moving band of pressure noise.
    // Decay is specified as the time to -35 dB, separate from rise time.
    fn dust(&mut self, ms: f32, rise: f32, decay: f32, lo: f32, hi: f32, amp: f32) {
        if amp.abs() < 0.000001 {
            return;
        }
        let mut seed = crate::ink::noise(self.seed) | 1;
        self.f();
        let (mut x, mut y, mut contour) = (0., 0., 0.);
        let alpha = 1. - (-TAU * hi / HZ).exp();
        let beta = 1. - (-TAU * lo / HZ).exp();
        let damp = (-4. / (decay * 48.)).exp();
        let mut gain = amp * (0.6 + 0.48 / alpha.sqrt());
        let fade = 1. / (rise * 48.).max(1.);
        let mut attack = 0f32;
        for s in self.region(ms, decay * 1.6 + rise) {
            let a = random(&mut seed);
            contour += 0.006 * (a - contour);
            x += (a - x) * (alpha * (0.56 + 0.44 * (gain / amp)));
            y += beta * (x - y);
            attack = (attack + fade).min(1.);
            *s += (x - y) * gain * attack * (0.84 + (contour * 3.8).abs().min(0.6));
            if attack >= 1. {
                gain *= damp;
            }
        }
    }
    // Inharmonic modes for metal, ceramic and wood. The early bend is very
    // short to avoid the familiar electronic pitch sweep.
    fn mode(&mut self, ms: f32, hz: f32, extra: f32, decay: f32, amp: f32) {
        let mut bend = extra * TAU / HZ;
        let f = hz * TAU / HZ;
        let mut gain = amp;
        let mut ph = 0f32;
        let damp = (-5. / (48. * decay)).exp();
        let onset = (hz / 26000.).min(0.23);
        for (n, s) in self.region(ms, decay * 1.4).iter_mut().enumerate() {
            ph += f + bend;
            if ph > TAU {
                ph -= TAU;
            }
            *s += gain * ph.sin() * (n as f32 * onset).min(1.);
            gain *= damp;
            bend *= 0.9964;
        }
    }
    fn tap(&mut self, ms: f32, hz: f32, amp: f32, decay: f32) {
        self.dust(ms, 0.09, 7., 930., 12600., amp * 0.68);
        for (m, k) in [(1., 0.42), (1.73, 0.27), (2.89, 0.16), (4.51, 0.08)] {
            let detune = 0.966 + 0.068 * self.f();
            self.mode(ms, hz * detune * m, 0., decay / (m * 0.74 + 0.23), amp * k)
        }
    }
    fn thud(&mut self, ms: f32, root: f32, amp: f32, decay: f32) {
        self.dust(ms, 1.2, decay * 0.8, 38., 620., amp * 0.69);
        self.mode(ms, root, root * 1.75, decay, amp * 0.54);
        self.mode(ms + 0.4, root * 2.31, root * 2.9, decay * 0.49, amp * 0.37);
        self.mode(ms + 0.7, root * 3.86, root * 3.6, decay * 0.21, amp * 0.23);
    }
    fn chips(&mut self, ms: f32, count: usize, span: f32, hz: f32, amp: f32) {
        for i in 0..count {
            let t = (i as f32 + self.f()) / count as f32;
            let at = ms + span * t * t;
            let vol = amp * (1. - t * 0.68) * (0.58 + 0.82 * self.f());
            let f = hz * (0.59 + self.f() * 0.98);
            let len = 4. + self.f() * 16.;
            self.dust(at, 0.22, len, 0.39 * f, 3. * f, vol);
            self.mode(at, f, 0.72 * f, len, vol * 0.35);
        }
    }
    // Negative pressure followed by a clipped broadband impulse and a pair
    // of diffuse early returns. Longer room response is handled by Space.
    // The second bank holds independent attack, mouth and surface recordings
    // synthesised once. Their transient timing is unrelated to the principal take.
    fn source(&mut self, k: usize, take: usize) {
        let u = self.f();
        match k {
            8..=10 => {
                let pitch = [1.3, 0.92, 0.64][k - 8];
                self.thud(0., (103. + u * 39.) * pitch, 0.53, 92.);
                self.dust(1., 0.28, 31., 95., 3270., 0.57);
                // Sparse large drops give way to a finer spray. Rising bubble modes.
                for i in 0..(24 + 9 * take) {
                    let v = self.f();
                    let w = self.f();
                    let n = self.f();
                    let at = 3. + v * v * (94. + 22. * (k - 8) as f32);
                    let base = (210. + 1590. * w * w) * pitch;
                    let amp = (1. - 0.34 * v) * (0.19 + 0.44 * n);
                    // Short upward liquid resonances. Several arrive after the dry contact.
                    if i % 3 == 1 {
                        self.mode(
                            at + 14. + w * 53.,
                            base * 1.57,
                            -base * 0.89,
                            13. + v * 11.,
                            amp * 0.72,
                        );
                        self.dust(at + 22., 1., 28., 175., 3900., amp * 0.19);
                    }
                    self.mode(at, base, -base * 0.44, 6. + 9. * n, amp);
                    self.dust(at, 0.27, 3. + w * 13., base * 0.42, base * 3.7, amp * 0.69);
                    if i % 6 == 0 {
                        self.dust(at, 0.6, 23., 55., 1600., amp * 0.6);
                    }
                }
            }
            11..=13 => {
                // Strained reed, paired folds and unstable exhalation. Each
                // articulation has its own attack shape and break in the voice.
                let mut seed = self.seed;
                let mut slow = 0.;
                let mut fast = 0.;
                let mut p = 0.;
                let mut b = 0.;
                let length = [238., 338., 178.][k - 11] * (0.84 + 0.28 * u);
                let voice = self.region(0., length);
                let n = voice.len() as f32;
                let mut throat = [(0., 0.); 3];
                let mut f = [0.; 3];
                for (i, x) in voice.iter_mut().enumerate() {
                    let t = i as f32 / n;
                    let r = random(&mut seed);
                    slow += 0.004 * (r - slow);
                    fast += 0.36 * (r - fast);
                    let leap = (t * (8. + take as f32 * 4.)).sin();
                    let pitch = match k {
                        11 => 61. + 27. * leap + 35. * (1. - t),
                        12 => 132. + (232. + 74. * leap) * (1. - t).powi(2),
                        _ => 87. + 66. * (t * 6.4).sin().abs(),
                    };
                    let hz = pitch * (1. + 0.9 * slow + u * 0.15);
                    p = (p + hz / HZ).fract();
                    b = (b + hz * (0.476 + 0.11 * leap) / HZ).fract();
                    let crack = if k == 13 {
                        0.16 + 0.84 * (t * 16. + p * 0.22).fract().powi(2)
                    } else {
                        1.
                    };
                    let rasp = 0.58 * (fast - slow) + 0.78 * ((p * 2. - 1.) + 0.54 * (b * 2. - 1.));
                    let drive = rasp * crack * (1. - t * 0.67) + fast * (0.12 + t * 0.4);
                    if i % 32 == 0 {
                        let open = 0.74 + 0.24 * leap + slow;
                        for (j, h) in [370. + pitch * 1.5, 1150. + pitch * 3., 2700. + 480. * leap]
                            .iter()
                            .enumerate()
                        {
                            f[j] = 2. * (TAU * h * open / HZ).cos();
                        }
                    }
                    let mut y = 0.;
                    for j in 0..3 {
                        let damp = [0.987, 0.98, 0.967][j];
                        let (a, b) = throat[j];
                        let z = drive * (1. - damp) + damp * f[j] * a - damp * damp * b;
                        throat[j] = (z, a);
                        y += z * [0.13, 0.34, 0.31][j];
                    }
                    *x = (y + drive * 0.18).tanh() * (t * 37.).min(1.) * (1. - t).powi(2);
                }
            }
            14 => {
                self.dust(0., 6., 112., 76., 1860., 0.23);
                for i in 0..5 {
                    let t = i as f32;
                    self.tap(
                        5. + t * (11. + 2. * t) + u * 4.,
                        870. + 67. * t + u * 192.,
                        0.54 - t * 0.057,
                        19.,
                    );
                }
            }
            _ => {
                self.thud(0., 116. + u * 25., 0.74, 116.);
                self.dust(3., 3., 78., 103., 2606., 0.51);
                self.chips(5., 9, 69., 942., 0.32);
            }
        }
    }
    fn breaker(&mut self, k: usize) {
        let (root, spread, brilliance, gap) = [
            (82., 142., 10200., 35.),
            (149., 68., 7300., 11.),
            (126., 88., 11900., 22.),
            (66., 192., 6200., 46.),
            (95., 145., 9700., 27.),
            (166., 94., 12200., 23.),
            (114., 54., 8600., 9.),
            (77., 184., 4900., 55.),
        ][k % 8];
        let u = self.f();
        let len = spread * (0.94 + u * 0.13);
        if k % 8 == 7 {
            // Overlap tapered gusts across successive animation pulses.
            // Short impulses here make a sustained jet sound like taps.
            let mut seed = self.seed;
            let mut rush = 0.;
            let mut bass = 0.;
            let mut hiss = 0.;
            for (i, x) in self.region(0., 316.).iter_mut().enumerate() {
                let t = i as f32 / (48. * 316.);
                let env = (t * std::f32::consts::PI).sin();
                let n = random(&mut seed);
                hiss += 0.54 * (n - hiss);
                rush += 0.044 * (n - rush);
                bass += 0.009 * (rush - bass);
                let roar = 6. * (rush - bass) + 13. * bass + 0.41 * (hiss - rush);
                *x = env * (roar * (0.94 + 0.24 * (t * 13. + u * 5.).sin())).tanh();
            }
            self.chips(58., 9, 161., 2580., 0.09);
            return;
        }
        // A sharp leading front breaks into a short, noisy pressure
        // packet. Give the horizon a slower, much darker return.
        let low = [57., 132., 91., 48., 69., 158., 107., 87.][k];
        self.thud(0.4, low, 1.3, 0.73 * len);
        match k {
            0 => {
                self.mode(1., 82., 152., 154., 1.16);
                self.tap(13. + 3. * u, 1190., 0.59, 45.);
                self.dust(31., 0.6, 97., 110., 4200., 0.94);
            }
            1 => {
                self.dust(2., 0.21, 26., 155., 3200., 1.91);
                self.tap(20., 492., 0.76, 23.);
            }
            2 => {
                self.dust(0., 0.07, 13., 950., 14300., 1.74);
                self.thud(10., 119., 0.93, 55.)
            }
            3 => {
                self.thud(9., 51., 1.65, 245.);
                self.dust(26., 3., 187., 40., 1450., 0.91);
            }
            4 => {
                self.thud(5., 76., 1.08, 146.);
                self.tap(29., 723., 0.65, 28.);
            }
            5 => {
                self.tap(3., 980., 0.71, 21.);
                self.dust(10., 0.08, 34., 412., 7600., 1.33);
            }
            6 => {
                self.dust(4., 0.18, 26., 77., 2750., 1.33);
                self.tap(11., 312., 0.68, 18.);
            }
            _ => {}
        }
        let size = match k % 8 {
            0 | 3 => 1.22,
            1 | 6 => 0.76,
            _ => 1.0,
        };
        let start = 0.24 + u * 0.54;
        self.dust(0., 0.032, 8. + u * 4., 1470., brilliance, 1.54);
        self.dust(start, 0.067, 23. * size, 410., brilliance * 0.86, 1.33);
        self.dust(start + 0.52, 0.22, len * 0.56, 124., 3690., 1.25);
        self.dust(0.9, 0.92, len * 1.19, 28., 697., 1.51);
        self.dust(1.4, 0.81, len * 1.42, 12., 214., 2.04);
        self.mode(0.06, root * 0.74, 99., len * 0.74, -0.35);
        // Offset transients distinguish a single snap from a rolling crack.
        match k % 8 {
            1 | 6 => {
                self.dust(6. + u * 3., 0.12, 15., 1700., 11410., 0.54);
                self.chips(9., 3, 20., 3510., 0.071);
            }
            3 => {
                for j in 0..6 {
                    let x = self.f();
                    self.dust(
                        2. + j as f32 * 2.4 + x,
                        0.14,
                        31.,
                        180.,
                        3900. + x * 5200.,
                        0.74 - x * 0.31,
                    );
                }
            }
            2 | 4 => {
                self.dust(2., 0.08, 14., 2350., 14312., 1.19);
                self.dust(13., 0.17, 28., 346., 5698., 0.47);
            }
            _ => {
                self.dust(5.6, 0.25, 17., 517., 8200., 0.73);
                self.dust(12., 2., 62., 55., 1660., 0.52);
            }
        }
        self.dust(gap * 0.58, 0.36, 51., 721., 6310., 0.33);
        self.dust(gap + 10., 3., len * 1.5, 43., 2700., 0.55);
        self.dust(gap + 53., 12., len * 1.74, 87., 1663., 0.32);
        // Diffuse aftershock, brighter and shorter in the small profiles.
        let wall = [0.58, 0.18, 0.31, 0.64, 0.45, 0.25, 0.14, 0.][k];
        self.dust(38. + u * 39., 12., len * 1.45, 29., 349., wall);
        if k == 0 || k == 3 || k == 4 {
            self.dust(121. - u * 26., 9., 203., 53., 811., wall * 0.32);
            self.dust(207. + u * 21., 19., 131., 139., 1580., wall * 0.17);
        }
        self.dust(103. + 71. * u, 11., len * 1.7, 41., 951., 0.17);
        for x in &mut self.v {
            *x = (*x * [1.27, 0.92, 1.07, 1.56, 1.33, 1.06, 0.91, 1.][k]).tanh()
        }
    }
    // Each mouth changes vowel during its call. A second vibrating fold can
    // catch, skip beats and give way to air. Excitation is fed through three
    // parallel resonators. No sampled animal or playback-rate trick.
    fn voice(&mut self, n: usize, take: usize) {
        let (root, a, b, rate, len) = [
            (96., 680., 1290., 16., 320.),
            (64., 425., 930., 31., 501.),
            (168., 1050., 2270., 7., 312.),
            (45., 298., 875., 9., 596.),
            (88., 475., 1560., 21., 361.),
            (146., 873., 2080., 33., 376.),
            (52., 397., 978., 4., 538.),
            (66., 725., 1910., 12., 579.),
            (40., 299., 715., 17., 646.),
            (74., 970., 1370., 9., 407.),
            (159., 1074., 2690., 23., 321.),
            (97., 421., 1237., 7., 543.),
            (178., 716., 1581., 1.8, 490.),
            (114., 538., 1020., 5., 461.),
            (137., 681., 1490., 12., 395.),
            (75., 520., 970., 4., 578.),
        ][n];
        let mut seed = self.seed;
        let vel = 0.83 + 0.21 * self.f() + 0.047 * take as f32;
        let mut state = [(0f32, 0f32); 3];
        let (mut p, mut q, mut grit, mut air) = (0f32, 0f32, 0f32, 0f32);
        let stretch = if n < 11 {
            [
                1.19, 1.32, 1.12, 1.22, 1.17, 1.03, 1.19, 1.22, 1.31, 1.10, 1.14,
            ][n]
        } else {
            1.
        };
        let slice = self.region(0., len * vel * stretch);
        let size = slice.len() as f32;
        let mut coef = [0.; 3];
        let mut rasp_phase = 0.;
        let mut break_phase = 0.;
        for (j, x) in slice.iter_mut().enumerate() {
            let u = j as f32 / size;
            let r = random(&mut seed);
            grit += 0.008 * (r - grit);
            air += 0.39 * (r - air);
            let pulse = (TAU * u * len * 0.001 * rate + grit * 3.).sin();
            let bend = match take {
                0 => 1.27 - 0.61 * u,
                1 => 0.66 + 0.61 * (3.4 * u).sin(),
                _ => 0.84 + 0.26 * (9. * u).sin() + 0.17 * u,
            };
            let hz = root * vel * (bend + grit * 0.75 + 0.04 * pulse);
            p = (p + hz / HZ).fract();
            q = (q + hz / HZ * (0.49 + grit * 0.18 + 0.03 * pulse)).fract();
            let open = (3.14159 * u).sin().max(0.);
            let gate = if n < 11 {
                0.34 + 0.66 * (pulse * 0.5 + 0.5).powi(2)
            } else {
                0.9 + 0.1 * pulse
            };
            let tissue = (p * 2. - 1.) * (0.63 + 0.19 * pulse) + 0.44 * (q * 2. - 1.);
            let rasp = (air - grit) * (0.55 + (1. - open) * 1.51);
            let excite = match n {
                0 | 3 | 6 | 10 => (tissue * 0.44 + rasp * 1.49) * (gate + 0.21) * open + rasp * 0.11,
                1 | 4 | 8 => tissue * open * gate.powi(3) + rasp * (0.47 + 0.48 * gate),
                2 | 5 | 7 | 9 => tissue * open * gate * (0.41 + grit * 3.4) + rasp * (0.44 + 0.7 * u),
                _ => tissue * open + rasp * 0.85,
            };
            if j % 48 == 0 {
                for (i, f) in [a * (0.57 + open * 0.59), b * (1.24 - 0.41 * u), b * 1.71]
                    .iter()
                    .enumerate()
                {
                    coef[i] = 2. * (TAU * f * vel / HZ).cos();
                }
            }
            let mut y = 0.;
            for i in 0..3 {
                let r = [0.991, 0.985, 0.973][i];
                let (v, w) = state[i];
                let z = coef[i] * r * v - r * r * w + excite * (1. - r);
                state[i] = (z, v);
                y += z * [0.14, 0.24, 0.28][i]
            }
            let shape = match n % 4 {
                0 => (1. - u).sqrt() * (u * 13.).min(1.),
                1 => open * (0.48 + 0.52 * (u * 8. + 0.4).cos().abs()),
                2 => open * (1. - 0.69 * crate::fall::bump(u, 0.22, 0.39, 0.49)),
                _ => open * open,
            };
            // Subharmonics slip in and out of sync. Narrow high voices split
            // in the middle, heavy calls break down into a loose rattle.
            let slide = match (n + take) % 4 {
                0 => 0.67 + 0.87 * open.powi(3) - u * 0.32,
                1 => 1.38 - u * 0.74 + 0.13 * (17. * u).sin(),
                2 => 0.51 + 1.28 * u * (1.25 - u) + (0.18 + grit) * pulse,
                _ => 0.79 + 0.35 * (u * 5.3).sin() + 0.37 * u,
            };
            let pitch = ([
                268., 151., 523., 117., 199., 381., 125., 214., 92., 366., 542., 155., 258., 185.,
                214., 115.,
            ][n])
                * slide
                * (1. + grit * 0.28);
            rasp_phase = (rasp_phase + TAU * pitch / HZ) % TAU;
            break_phase = (break_phase + TAU * pitch * (0.466 + 0.057 * pulse) / HZ) % TAU;
            let reed = (rasp_phase + 1.46 * break_phase.sin() + 0.61 * air).sin();
            let slip = (0.2 + 0.8 * (p * TAU).cos().abs()) * (0.61 + 0.39 * pulse);
            let breath = if n < 11 { 1.13 + u * 0.29 } else { 0.22 };
            let rasp = (reed + 0.33 * (rasp_phase * 3. + break_phase).sin()) * open * slip * breath;
            *x = (y * 1.54 + 0.31 * excite + rasp * 1.01 + air * open * 0.25).tanh()
                * shape
                * (1.06 - u * 0.29)
        }
        if n < 11 {
            self.chips(6., 3 + n % 5, 75., 1280. + a, 0.15);
            self.dust(10., 25., len * 0.54, 67., a * 1.7, 0.27);
            self.dust(len * 0.59, 19., len * 0.33, 194., b * 1.68, 0.29);
            if n % 3 == 0 {
                self.chips(len * 0.61, 7, 74., 1154., 0.37);
            }
        }
    }
    fn object(&mut self, k: usize) {
        use Sound::*;
        let u = self.f();
        let is = |s: Sound| k == s as usize;
        if is(Hooves) {
            self.thud(2., 94. + 15. * u, 0.77, 56.);
            self.dust(0., 0.28, 34., 311., 3580., 0.56);
            self.tap(0., 430. + 38. * u, 0.76, 14.);
            self.tap(10., 786., 0.38, 18.);
            self.dust(16., 7., 89., 94., 1850., 0.34);
        } else if is(Breath) {
            self.dust(0., 28., 391., 178., 965., 0.36);
            self.dust(24., 47., 420., 502., 2117., 0.31);
            for j in 0..12 {
                let k = j as f32;
                let amp = (0.16 + k * 0.21).min(1.) * (1. - k / 12.);
                self.dust(
                    28. + k * 23. + k * k * 1.9,
                    4.,
                    62.,
                    147.,
                    1480. - 63. * k,
                    amp,
                );
                self.mode(
                    27. + k * 23. + k * k * 1.9,
                    166. + u * 18. - 6. * k,
                    0.,
                    53.,
                    amp * 0.31,
                );
            }
        } else if is(Step) || is(Sand) || is(Scuff) || is(Clatter) {
            let claw = is(Clatter);
            let sole = is(Step);
            self.dust(
                0.,
                if claw { 0.4 } else { 6. },
                if sole { 76. } else { 53. },
                61.,
                if claw { 6800. } else { 1110. },
                0.78,
            );
            self.dust(13., 8., 99., 241., 3240., 0.44);
            self.chips(
                3.,
                if claw { 4 } else { 8 },
                59.,
                if claw { 2480. } else { 732. },
                if claw { 0.73 } else { 0.15 },
            );
            if claw {
                self.tap(13. + u * 26., 2114., 0.33, 23.)
            }
            if sole {
                self.thud(2., 128., 0.68, 71.)
            }
        } else if is(Wound) || is(Pulse) || is(Fall) || is(Tumble) {
            self.thud(0., if is(Fall) { 61. } else { 79. }, 1.1, 168.);
            self.dust(3., 2., 96., 104., 2012., 0.7);
            if is(Wound) || is(Pulse) {
                self.thud(181. + u * 15., 59., 0.84, 208.)
            }
            if is(Wound) {
                self.dust(0., 0.34, 62., 528., 7210., 1.47);
                self.dust(90., 68., 297., 590., 2120., 0.43)
            }
            if is(Tumble) {
                self.chips(16., 8, 157., 473., 0.39)
            }
        } else if is(Flesh) || is(Skin) || is(Sinew) || is(Tear) || is(Spine) || is(Jaw) {
            let snap = is(Spine) || is(Jaw);
            let w = if is(Tear) {
                166.
            } else if is(Sinew) {
                81.
            } else {
                103.
            };
            self.thud(1., 93. + u * 34., 1.28, w * 1.3);
            self.dust(0., 0.22, 29., 310., 5460., 1.37);
            self.chips(
                2.,
                if snap { 9 } else { 15 },
                w,
                if snap { 1495. } else { 781. },
                0.5,
            );
            for j in 0..7 {
                let a = self.f();
                self.mode(
                    9. + a * w * 0.69,
                    320. + 610. * a,
                    600. + j as f32 * 97.,
                    16.,
                    0.26,
                )
            }
            if is(Jaw) || is(Sinew) {
                self.dust(31., 3., 82., 44., 1291., 0.73)
            }
        } else if is(Plate) || is(Shell) || is(Split) || is(Snap) || is(Crumble) {
            self.dust(0., 0.13, 24., 592., 9470., 1.28);
            self.thud(0.5, 65. + u * 13., 1.02, 164.);
            self.tap(4., 1200. + u * 430., 0.58, 36.);
            self.chips(
                7.,
                if is(Split) { 16 } else { 6 },
                if is(Crumble) { 192. } else { 78. },
                1881.,
                0.71,
            );
            self.dust(32., 2., 166., 96., 1051., 0.61);
        } else if is(Rush) || is(Hiss) || is(Lunge) || is(Fire) || is(Creak) {
            self.dust(
                0.,
                if is(Lunge) { 2. } else { 33. },
                122.,
                181.,
                6200.,
                0.89,
            );
            self.dust(38., 19., 175., 51., 880., 1.1);
            if is(Creak) {
                self.chips(0., 21, 279., 573., 0.39)
            }
            if is(Rush) || is(Lunge) {
                self.thud(41., 113., 0.78, 154.);
                self.dust(33., 0.3, 19., 1000., 8860., 0.67)
            }
        } else if is(Toll) || is(Abyss) || is(Veil) || is(Bloom) {
            let low = if is(Toll) {
                146.83
            } else if is(Bloom) {
                293.66
            } else {
                73.416
            };
            let len = if is(Bloom) { 370. } else { 970. };
            self.dust(0., 52., len, 72., 680., 0.21);
            for (i, ratio) in [1., 1.005, 1.4983, 2.001, 3.007, 4.48].iter().enumerate() {
                self.mode(
                    6. + i as f32 * 11.,
                    low * ratio,
                    0.,
                    len,
                    0.32 / (1. + i as f32 * 0.43),
                )
            }
            for (j, x) in self.v.iter_mut().enumerate() {
                *x *= (j as f32
                    / (if is(Toll) {
                        600.
                    } else if is(Bloom) {
                        2300.
                    } else {
                        10800.
                    }))
                .min(1.)
                .powi(2)
            }
        } else {
            let f = if is(Tick) {
                539.
            } else if is(Bronze) || is(Gather) {
                1175.
            } else if is(Boards) {
                261.
            } else {
                897.
            };
            self.tap(0., f, 1., if is(Tick) { 27. } else { 87. });
            self.dust(2., 1., 51., 143., 4142., 0.58);
            if is(Breech) || is(Clasp) {
                self.tap(46. + u * 14., 1109., 0.96, 33.);
                self.dust(13., 5., 54., 630., 5290., 0.39)
            }
            if is(Iron) || is(Bronze) || is(Gather) {
                self.mode(8., f * 1.5, 0., 160., 0.24)
            }
        }
    }
    fn finish(mut self) -> Box<[f32]> {
        let n = self.v.len();
        let mut dc = 0.;
        let mut peak = 0f32;
        for (i, x) in self.v.iter_mut().enumerate() {
            dc += 0.0032 * (*x - dc);
            *x -= dc;
            *x *= ((n - i) as f32 / 420.).min(1.);
            peak = peak.max(x.abs());
        }
        let gain = 1. / peak.max(0.0001);
        for x in &mut self.v {
            let a = *x * gain;
            *x = a * (1.35 - 0.35 * a.abs());
        }
        // Keep the body and early reflections. End below -54 dB with a
        // short ramp so low-level tails don't occupy voices or bank space.
        if let Some(last) = self.v.iter().rposition(|x| x.abs() > 0.002) {
            let keep = last + 1 + 192;
            if keep < n {
                self.v.truncate(keep);
                for (i, x) in self.v[last + 1..].iter_mut().enumerate() {
                    *x *= (191 - i) as f32 / 192.;
                }
            }
        }
        self.v.into_boxed_slice()
    }
}

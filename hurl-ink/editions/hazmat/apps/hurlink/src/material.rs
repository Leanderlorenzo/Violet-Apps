use crate::math::*;

// Reflected colours at each exposure, ranging from unlit paper to the
// brightest flecks of snow. The distant lamps stay bluer than the runner's.
pub struct Wash {
    dusk: [u32; 256],
    pearl: [u32; 256],
    flare: [u32; 256],
    pub slate: [u32; 256],
    signal: [u32; 256],
}
impl Wash {
    #[inline]
    pub fn snow(&self, value: usize, light: crate::light::Lux) -> u32 {
        let beam = (light.direct * 445.).min(256.) as u32;
        let cold = mix(self.dusk[value], self.pearl[value], beam);
        let cold = self.reflection(cold, value, light.alarm);
        if light.heat <= 0. {
            return cold;
        }
        mix(
            cold,
            self.flare[value],
            (light.heat * 370.).min(256.) as u32,
        )
    }

    #[inline]
    pub fn reflection(&self, base: u32, level: usize, alarm: f32) -> u32 {
        if alarm < 0.001 {
            return base;
        }
        mix(base, self.signal[level], (alarm * 512.).min(239.) as u32)
    }

    fn new() -> Self {
        let ramp = |stops: &[u32; 9]| {
            std::array::from_fn(|i: usize| {
                let j = i / 32;
                mix(stops[j], stops[j + 1], ((i % 32) * 8) as u32)
            })
        };
        Self {
            dusk: ramp(&[
                0, 0x0d151f, 0x1c3146, 0x354f6a, 0x556f88, 0x8297ae, 0xafc0ce, 0xdadfe5, 0xfffbf2,
            ]),
            pearl: ramp(&[
                0, 0x101823, 0x223649, 0x445a70, 0x707f95, 0xa4a6b6, 0xd0cbd5, 0xefe3e1, 0xfffbef,
            ]),
            flare: ramp(&[
                0, 0x221937, 0x54304e, 0x975260, 0xd17565, 0xf99b6c, 0xffc588, 0xffe3b1, 0xffffeb,
            ]),
            signal: ramp(&[
                0, 0x3d1018, 0x822025, 0xb92c21, 0xe43825, 0xfe5739, 0xff7951, 0xffaa7d, 0xffe6bd,
            ]),
            slate: ramp(&[
                0, 0x101620, 0x232e3f, 0x3b4a5f, 0x57667f, 0x82889b, 0xa7abc4, 0xd5d0dc, 0xfcefe3,
            ]),
        }
    }
}
// Each entry represents a sample of solid pigment. The strata have separate
// transfer curves for the floor and the rubble.
pub struct Stock {
    pub wash: Wash,
    pub pixels: Vec<u32>,
    pub rough: Vec<f32>,
    blood_fibre: Vec<f32>,
    paper_fibre: Vec<i16>,
    pub frost: Vec<i8>,
}
// One horizontal period exceeds even the widest viewport.
pub const STRIDE: usize = 1024;
pub const ROWS: usize = 512;
pub const AREA: usize = STRIDE * ROWS;
// Keep the original Hurl pigment for spray, stains and the figure rig.
pub const BLOOD: u32 = 0xffa50011;

// Red-violet liquid has a different ink response to the surrounding snow.
#[inline]
pub fn wet(c: u32) -> bool {
    let g = (c >> 8) & 255;
    g < 67 && ((c >> 16) & 255) > g + 26 && (c & 255) > g
}

// Ink absorption at the current surface sample. The axes of the printing
// screen are oblique to the stock. Dot size increases with the ink load.
// Subpixel variation comes from fibres embedded in the same ground.
#[inline(always)]
pub fn print_tone<const D: usize>(color: u32, x: i32, y: i32, stock: &Stock) -> u32 {
    let g = (color >> 8) & 255;
    if g < 12 || wet(color) {
        return color;
    }
    let a = (((x * 21 + y * 10) >> 9) & 255) - 128;
    let b = (((y * 21 - x * 10) >> 9) & 255) - 128;
    let radius = a * a + b * b;
    let d = g as i32;
    let amount = d.min(255 - d);
    // Fixed-point bilinear sampling keeps the fibres in place during
    // subpixel camera motion without a second pass over the framebuffer.
    let u = x + (x >> 1);
    let v = y + (y >> 1);
    let i = ((u >> 12) & 127) as usize;
    let j = ((v >> 12) & 127) as usize;
    let sx = (u >> 5) & 127;
    let sy = (v >> 5) & 127;
    let fibre = |x: usize, y: usize| stock.paper_fibre[(y & 127) * 128 + (x & 127)] as i32;
    let line = |row| (128 - sx) * fibre(i, row) + sx * fibre(i + 1, row);
    let pigment = (line(j) * (128 - sy) + line(j + 1) * sy) >> 14;
    let bite = ((15600 - 52 * d - radius + 8 * pigment) * 11 >> 8).clamp(0, 256);
    let strength = if D == 1 {
        3
    } else if D == 2 {
        26
    } else {
        36
    };
    let screen = (156 - ((d * 156) >> 8) - bite) * strength;
    let grain = if D == 1 { 36 } else { 78 };
    let shift = (amount * (screen + pigment * grain) + 32768) >> 16;
    // The three channels move together over the midtones. Clamp the
    // saturated ends individually so a highlight cannot wrap to black.
    let min = (color & 255).min(g).min((color >> 16) & 255) as i32;
    let max = (color & 255).max(g).max((color >> 16) & 255) as i32;
    if min + shift >= 0 && max + shift <= 255 {
        color.wrapping_add((shift * 0x10101) as u32)
    } else {
        tint(color, shift)
    }
}
pub const fn rgb(r: u32, g: u32, b: u32) -> u32 {
    0xff000000 | (r << 16) | (g << 8) | b
}
#[inline]
pub fn luma(c: u32) -> u32 {
    (((c >> 16) & 255) * 76 + ((c >> 8) & 255) * 150 + (c & 255) * 30) >> 8
}
pub fn tint(c: u32, n: i32) -> u32 {
    let ch = |s: u32| ((((c >> s) & 255) as i32 + n).clamp(0, 255)) as u32;
    rgb(ch(16), ch(8), ch(0))
}
#[inline]
pub fn mix(a: u32, b: u32, amt: u32) -> u32 {
    const M: u32 = 0x00ff00ff;
    let rest = 256 - amt;
    0xff000000
        | ((((a & M) * rest + (b & M) * amt) >> 8) & M)
        | ((((a & 0xff00) * rest + (b & 0xff00) * amt) >> 8) & 0xff00)
}
fn field(grid: &[f32], x: usize, y: usize, s: usize) -> f32 {
    let n = STRIDE / s;
    let ix = x / s;
    let iy = y / s;
    let at = |i: usize, j: usize| grid[(j % (ROWS / s)) * n + i % n];
    let fx = ease((x % s) as f32 / s as f32);
    let fy = ease((y % s) as f32 / s as f32);
    let a = at(ix, iy);
    let b = at(ix + 1, iy);
    let c = at(ix, iy + 1);
    let d = at(ix + 1, iy + 1);
    (a + (b - a) * fx) * (1. - fy) + (c + (d - c) * fx) * fy
}
impl Stock {
    pub fn original_wash(&self, origin: V, dx: i32, dy: i32, col: usize) -> u32 {
        let x = (origin.x * 16384.) as i32 + dx * col as i32;
        let y = (origin.y * 16384.) as i32 + dy * col as i32;
        let u = (x >> 14) as usize & (STRIDE - 1);
        let r = (u + 1) & (STRIDE - 1);
        let a = ((y >> 14) as usize & (ROWS - 1)) * STRIDE;
        let b = (a + STRIDE) & (AREA - 1);
        let fx = ((x >> 6) & 255) as u32;
        let fy = ((y >> 6) & 255) as u32;
        let src = &self.pixels[2 * AREA..];
        let sample = |at| (src[at + u] & 255) * (256 - fx) + (src[at + r] & 255) * fx;
        (sample(a) * (256 - fy) + sample(b) * fy + 32768) >> 16
    }
    pub fn new() -> Self {
        let mut rng = Rng(7159691);
        let grid: Vec<f32> = (0..AREA).map(|_| rng.range(-1., 1.)).collect();
        let mut pixels = vec![0; AREA * 3];
        let mut frost = vec![0i8; AREA];
        let mut rough = vec![0.; 128 * 128];
        let mut blood_fibre = vec![0.; 128 * 128];
        for y in 0..ROWS {
            for x in 0..STRIDE {
                let i = y * STRIDE + x;
                let n = |s| field(&grid, x, y, s);
                // Retain Hurl's original brush stock and microrelief. Both
                // control the way a splash wets the ground under the lamp.
                let large = n(64) * 0.67 + n(32) * 0.61 + n(16) * 0.56;
                let small = n(8) * 0.53 + n(4) * 0.37 + n(2) * 0.25 + n(1) * 0.33;
                // Two crossed brush directions. Bristles only catch the raised
                // ridges of a wash. The coordinate periods match the stock.
                let rake = field(&grid, x + 2 * y, 6 * y + x, 16);
                let swipe = field(&grid, 4 * x + y, 2 * y + STRIDE - x, 16);
                let grain = field(&grid, x, y * 4 + x, 4);
                let wash = large * 0.75 + small * 0.39;
                let pull = ease((wash + 0.28 * rake + grain * 0.14 - 0.19) * 4.);
                let ink = ease((-wash + swipe * 0.34 - 0.24) * 4.);
                let tooth = n(1) * 4.8 + n(2) * 2.3;
                let dry = pull * (10. + grain * 8. + rake * 4.) - ink * (11. + swipe * 5.);
                pixels[i + 2 * AREA] = tint(
                    0xff808080,
                    (wash * 6.1 + dry + small * 5. + tooth * 0.8).round() as i32,
                );
                if x < 128 && y < 128 {
                    blood_fibre[y * 128 + x] = small * 0.85 + grid[i] * 0.37
                }
                let body = wash;
                let broken = dry;
                let large = n(128) * 0.64 + n(64) * 0.55 + n(32) * 0.28;
                let small = n(16) * 0.25 + n(8) * 0.32 + n(4) * 0.14;
                if x < 128 && y < 128 {
                    rough[y * 128 + x] = small * 0.85 + grid[i] * 0.37;
                }
                let tooth = n(1) * 4. + n(2) * 2.3;
                // Broad windblown banks follow the long axis of the maze.
                let bank = field(&grid, 6 * x + y, y, 64) * 0.48
                    + large
                    + field(&grid, 9 * x + y, 2 * y, 64) * 0.18;
                let glint = field(&grid, 19 * x + 3 * y, y, 16);
                let crinkle = small + glint * 0.14;
                let wash = ease((bank + crinkle * 0.25 - 0.12) * 2.3);
                let drift = ease((-bank + crinkle * 0.56 - 0.29) * 7.5);
                let shadow = drift * (33. + glint * 10.);
                // Shallow beds of wind-cut snow. Their lips break into
                // dry pen strokes where the brush crosses the grain.
                let ridge = 0.55 * bank + 0.29 * body + 0.24 * crinkle + 0.071 * rake;
                let lip = (ridge + 0.216).abs();
                let scarp = ease((0.039 - lip) * 36.) * ease((0.41 + grain) * 2.2);
                let bank_tone = if ridge < -0.22 {
                    -22.
                } else if ridge > 0.32 {
                    10.
                } else {
                    0.
                };
                let paper = (221.
                    + body * 10.
                    + broken * 0.73
                    + small * 10.
                    + grain * 3.
                    + tooth * 0.98
                    + bank_tone * 0.65
                    + wash * 8.
                    - shadow * 0.40
                    - scarp * 41.)
                    .clamp(57., 254.) as u32;
                pixels[i] = rgb(paper, paper, paper);
                // Distances to adjacent fault planes give each rock a
                // separate sloping flank and a shelf that can hold snow.
                let u = x as f32 / 85.333336 + large * 0.11 + small * 0.048;
                let v = y as f32 / 64. - x as f32 / 512. + large * 0.06 + small * 0.034;
                let mut best = 2.;
                let mut other = 2.;
                let mut slope = 0.;
                let mut height = 0.;
                let mut pivot = 0.;
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        let a = (u.floor() as i32) + dx;
                        let b = (v.floor() as i32) + dy;
                        // Counter-shear the wrap when crossing the long axis.
                        let ix = a.rem_euclid(12) + 12 * (b + 2 * a.div_euclid(12)).rem_euclid(8);
                        let k = ix as usize * 7;
                        let g = u - a as f32 - 0.5 - grid[k] * 0.44;
                        let h = v - b as f32 - 0.5 - grid[k + 1] * 0.45;
                        let d = g * g + h * h;
                        if d < best {
                            other = best;
                            best = d;
                            slope = h * 0.62 - g * 0.74;
                            height = grid[k + 2];
                            pivot = g * grid[k + 4] - h * grid[k + 5];
                        } else if d < other {
                            other = d;
                        }
                    }
                }
                let edge = (other - best) * 39.;
                let rise = field(&grid, 3 * x + y, y, 128) * 0.13 + large * 0.21 + small * 0.034;
                let snow = 0.54 * slope + 0.12 * height + rise + 0.06 * pivot;
                let phase = pivot + small * 0.04 + 0.09 * slope;
                let rim = (snow - 0.173).abs();
                let shade = if phase < -0.19 {
                    -24.
                } else if phase > 0.15 {
                    22.
                } else {
                    0.
                };
                let hatch = if phase.abs() < 0.008 && slope < -0.2 {
                    46.
                } else {
                    0.
                };
                let side = 125. + 32. * height + 36. * slope + shade + small * 14. - hatch;
                let face = if edge < 0.94 + small * 0.48 {
                    21.
                } else if snow > 0.173 {
                    238. + 9. * large + small * 3.
                } else if rim < 0.014 {
                    32.
                } else if edge < 2.48 && slope < 0.14 {
                    side * 0.53
                } else if (phase + 0.19).abs() < 0.009 && large < 0.1 {
                    side * 0.39
                } else {
                    side
                };
                let sample = (face + tooth * 1.44).clamp(9., 250.) as u32;
                frost[i] = (large * 57. + small * 23. + n(4) * 3. + tooth * 0.32) as i8;
                pixels[i + AREA] = rgb(sample, sample, sample);
            }
        }
        // The original four-neighbour integration, applied once to the
        // pigment before lighting. Wrap the filter at the material boundary.
        // Keep the actor silhouettes and projected lights at native resolution.
        for layer in pixels.chunks_exact_mut(AREA) {
            let raw = layer.to_vec();
            for y in 0..ROWS {
                let line = y * STRIDE;
                for x in 0..STRIDE {
                    let i = line + x;
                    let a = mix(
                        raw[line + ((x + STRIDE - 1) & (STRIDE - 1))],
                        raw[line + ((x + 1) & (STRIDE - 1))],
                        128,
                    );
                    let b = mix(
                        raw[(i + AREA - STRIDE) & (AREA - 1)],
                        raw[(i + STRIDE) & (AREA - 1)],
                        128,
                    );
                    layer[i] = mix(raw[i], mix(a, b, 128), 136);
                }
            }
        }
        Self {
            pixels,
            wash: Wash::new(),
            paper_fibre: rough.iter().map(|r| (r * 128.) as i16).collect(),
            rough,
            blood_fibre,
            frost,
        }
    }
    #[inline(always)]
    pub fn noise(&self, x: i32, y: i32) -> f32 {
        self.rough[((y as usize & 127) << 7) + (x as usize & 127)]
    }

    // Sample continuous local coordinates on a moving surface. A patch
    // follows the material through a turn and never changes with the clock.
    #[inline(always)]
    pub fn tooth(&self, u: f32, v: f32) -> f32 {
        Self::fibre(&self.rough, u, v)
    }
    #[inline(always)]
    pub fn wet_tooth(&self, u: f32, v: f32) -> f32 {
        Self::fibre(&self.blood_fibre, u, v)
    }
    #[inline(always)]
    fn fibre(data: &[f32], u: f32, v: f32) -> f32 {
        let noise = |x: i32, y: i32| data[((y as usize & 127) << 7) + (x as usize & 127)];
        let x = u.floor();
        let y = v.floor();
        let (du, dv) = (u - x, v - y);
        let (x, y) = (x as i32, y as i32);
        let a = noise(x, y);
        let b = noise(x + 1, y);
        let c = noise(x, y + 1);
        let d = noise(x + 1, y + 1);
        let top = a + (b - a) * du;
        top + (c + (d - c) * du - top) * dv
    }
}

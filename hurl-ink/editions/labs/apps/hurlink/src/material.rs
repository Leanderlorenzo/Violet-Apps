use crate::math::*;

// Reflected colours at each exposure, ranging from unlit paper to the
// white highlights in the glaze.
pub struct Wash {
    dusk: [u32; 256],
    pearl: [u32; 256],
    flare: [u32; 256],
    pub slate: [u32; 256],
    signal: [u32; 256],
}
impl Wash {
    #[inline]
    pub fn ceramic(&self, value: usize, light: crate::light::Lux) -> u32 {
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
                0, 0x191918, 0x444440, 0x767770, 0xa4a59e, 0xc5c7bf, 0xdfe1d9, 0xefefe8, 0xfffffb,
            ]),
            pearl: ramp(&[
                0, 0x222220, 0x565753, 0x898a83, 0xbdbeb6, 0xe2e2db, 0xf2f2ee, 0xfafaf5, 0xffffff,
            ]),
            flare: ramp(&[
                0, 0x221937, 0x54304e, 0x975260, 0xd17565, 0xf99b6c, 0xffc588, 0xffe3b1, 0xffffeb,
            ]),
            signal: ramp(&[
                0, 0x3d1018, 0x822025, 0xb92c21, 0xe43825, 0xfe5739, 0xff7951, 0xffaa7d, 0xffe6bd,
            ]),
            slate: ramp(&[
                0, 0x1c1b17, 0x383932, 0x5d605a, 0x82847b, 0xabada4, 0xd1d1c3, 0xe8e8db, 0xfffff9,
            ]),
        }
    }
}
// Each entry represents a sample of solid pigment. The strata have separate
// transfer curves for porcelain and wet pigment.
pub struct Stock {
    pub wash: Wash,
    pub pixels: Vec<u32>,
    pub steel: Vec<u8>,
    pub rough: Vec<f32>,
    blood_fibre: Vec<f32>,
    paper_fibre: Vec<i16>,
}
// One horizontal period exceeds even the widest viewport.
pub const STRIDE: usize = 1024;
pub const ROWS: usize = 512;
pub const AREA: usize = STRIDE * ROWS;
// Keep the original Hurl pigment for spray, stains and the figure rig.
pub const BLOOD: u32 = 0xffa50011;

// Red-violet liquid has a different ink response to the surrounding ceramic.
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
        let src = &self.pixels[AREA..];
        let sample = |at| (src[at + u] & 255) * (256 - fx) + (src[at + r] & 255) * fx;
        (sample(a) * (256 - fy) + sample(b) * fy + 32768) >> 16
    }
    pub fn new() -> Self {
        let mut rng = Rng(7159691);
        let grid: Vec<f32> = (0..AREA).map(|_| rng.range(-1., 1.)).collect();
        let mut pixels = vec![0; AREA * 2];
        let mut steel = vec![0u8; AREA];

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
                pixels[i + AREA] = tint(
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
                // A fired porcelain body with a dragged slip and occasional flecks
                // in the glaze. Seams and joints are resolved at display density.
                let paper = (238.
                    + body * 5.1
                    + broken * 0.42
                    + small * 7.
                    + tooth * 1.07
                    + large * 4.1
                    + grain * 2.6
                    - if grid[i] < -0.987 && small < -0.18 {
                        64.
                    } else {
                        0.
                    })
                .clamp(92., 254.) as u32;
                pixels[i] = rgb(paper, paper, paper);
                // Curl the brushing with the irregularities left by rolling
                // rather than applying a grain pass across the finished frame.
                let brush = field(&grid, x + y * 2, y * 8, 16);
                let scuff = field(&grid, x + 3 * y, y + 2 * x, 32);
                let bite = ease((scuff - 0.25) * 4.) * ease((brush + 0.13) * 3.);
                let polish = ease((0.47 - body + grain * 0.1) * 1.35);
                steel[i] = (116.
                    + polish * 30.
                    + large * 19.
                    + dry * 0.76
                    + brush * 8.
                    + bite * 29.
                    + small * 12.
                    + tooth * 0.83)
                    .clamp(76., 211.) as u8;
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
            steel,
            wash: Wash::new(),
            paper_fibre: rough.iter().map(|r| (r * 128.) as i16).collect(),
            rough,
            blood_fibre,
        }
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

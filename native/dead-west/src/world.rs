//! The title drawing and spare props used on the intermission pages.
use crate::ink::*;
use violet::Canvas;
pub fn paper(c: &mut Canvas) {
    // Deckle grain with no image assets. Grain repeats after a long strip.
    let mut salt = 94117u32;
    for line in c.px.chunks_mut(720) {
        for v in line {
            salt = salt.wrapping_mul(1664525).wrapping_add(1013904223);
            let n = (salt >> 28) as u32;
            *v = 0xffc8ccd2 + n * 0x010101;
        }
    }
}
pub fn glint(p: &mut Pen, x: f32, y: f32, r: f32) {
    let mut g = p.at(x, y, r / 10.);
    g.solid(
        "-1 -14 Q 1 -2 10 0 Q 1 1 0 13 Q -1 1 -10 1 Q -2 -2 -1 -14 Z",
        K,
    )
}
pub fn skull(p: &mut Pen) {
    p.shape(
        "-16 -6 Q -39 2 -44 -21 Q -51 9 -17 5 17 5 Q 51 9 44 -21 Q 39 2 16 -6 Z",
        W,
        2.,
    );
    p.shape(
        "0 -14 Q -22 -16 -20 -3 -17 3 -18 9 -9 13 -5 27 4 26 9 13 19 8 17 4 21 -3 Q 20 -13 0 -14 Z",
        W,
        2.,
    );
    p.solid(
        "-14 -2 Q -6 -3 -6 8 Q -15 8 -14 -2 M 14 -2 Q 6 -3 6 8 Q 15 8 14 -2 M 0 15 -3 23 3 23 Z",
        K,
    );
    p.ink(
        "-3 -13 1 -9 -2 -5 3 -2 M -18 -6 -14 -9 M -13 11 -8 11 M 10 11 14 9 M -31 0 -30 3 M 32 -1 31 3",
        1.1,
    )
}
pub fn grass(p: &mut Pen, x: f32, y: f32, s: f32) {
    let mut g = p.at(x, y, s);
    g.ink(
        "-14 0 12 0 M -4 0 -11 -10 M 0 0 Q -3 -9 1 -15 M 3 0 Q 8 -12 14 -11 M 8 0 13 -4",
        1.7,
    )
}
#[cfg(all(target_os = "macos", feature = "proof"))]
pub fn board(p: &mut Pen, w: f32, h: f32) {
    let mut q = p.pose(0., 0., w / 600., h / 300., 0.);
    q.shape("-300 -149 Q -178 -154 -74 -151 Q 100 -146 300 -152 298 -74 306 -58 295 -36 302 51 294 72 305 93 300 150 Q 107 154 -28 149 Q -110 146 -297 152 -297 80 -305 57 -294 32 -300 -65 -292 -83 -303 -100 Z",W,6.1);
    q.ink("-278 -127 275 -128 277 124 -277 125 Z", 3.25);
    for d in [-1., 1.] {
        for v in [-1., 1.] {
            q.dot(d * 285., v * 133., 4.45, K)
        }
    }
}

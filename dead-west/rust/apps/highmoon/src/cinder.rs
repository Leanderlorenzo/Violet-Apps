//! A pressure pen alphabet. Keep the outside nib rough and the counters clear.
use crate::ink::*;
pub const RUST: u32 = 0xffc6413a;
fn cut(ch: u8) -> &'static str {
    match ch {
        b'A' => "0 41 10 5 14 -1 21 40 M 1 26 20 21",
        b'B' => "2 41 1 0 Q 31 -5 6 18 C 27 12 20 39 0 39",
        b'C' => "19 6 Q 1 -8 1 25 Q 0 47 20 33",
        b'D' => "1 -2 3 41 C 30 31 19 1 0 0",
        b'E' => "19 -1 2 2 1 39 20 35 M -1 21 16 17",
        b'F' => "1 41 3 1 22 -1 M 0 21 15 18",
        b'G' => "18 4 C 1 -6 -7 43 10 39 Q 21 37 18 19 10 22",
        b'H' => "0 -1 2 42 M 19 -2 17 39 M -2 23 21 16",
        b'I' => "3 2 17 0 M 10 -1 9 40 M 3 40 16 38",
        b'J' => "16 -1 14 33 Q 7 47 -1 31",
        b'K' => "0 0 1 41 M 19 -2 1 22 20 41",
        b'L' => "3 -2 1 40 20 36",
        b'M' => "-1 41 2 -1 11 26 18 1 21 42",
        b'N' => "0 41 2 1 18 39 19 -3",
        b'O' => "12 0 C -1 -1 -6 43 10 39 C 24 36 22 -1 9 0",
        b'P' => "2 43 1 1 C 23 -6 27 15 2 21",
        b'Q' => "11 0 C -4 3 -3 40 9 40 C 26 38 21 -2 10 0 M 10 26 23 44",
        b'R' => "1 41 2 0 C 24 -5 23 15 4 20 18 42",
        b'S' => "18 3 C 11 -6 -7 7 8 18 C 30 34 11 46 0 35",
        b'T' => "-2 3 22 -1 M 9 1 10 42",
        b'U' => "0 1 2 32 Q 8 49 17 31 19 -2",
        b'V' => "-2 0 9 41 20 -2",
        b'W' => "-1 0 4 40 11 17 16 41 22 -3",
        b'X' => "2 -2 18 41 M 20 -1 0 40",
        b'Y' => "-1 1 10 22 20 -3 M 10 19 8 41",
        b'Z' => "1 3 20 0 0 40 20 36",
        b'0' => "11 0 C 0 -1 -1 22 2 34 C 7 49 22 37 20 16 Q 19 -1 10 0",
        b'1' => "0 10 12 0 11 40 M 1 41 20 39",
        b'2' => "1 9 C 2 -4 26 -5 19 12 Q 16 20 0 39 21 37",
        b'3' => "1 3 Q 32 -5 7 19 C 25 15 26 43 1 39",
        b'4' => "18 41 18 0 0 27 22 26",
        b'5' => "21 0 3 2 1 19 C 24 5 28 44 0 39",
        b'6' => "17 0 C 2 6 -3 35 8 40 C 26 44 22 9 2 21",
        b'7' => "-1 4 20 1 Q 8 23 6 41 M 4 20 19 18",
        b'8' => "12 19 C -6 11 4 -2 13 0 C 23 1 21 13 9 20 C -4 27 0 42 11 40 C 24 40 21 24 10 19",
        b'9' => "19 14 C 20 -6 2 -2 1 12 C 0 26 16 22 19 14 Q 19 29 3 40",
        _ => "",
    }
}
pub fn title(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, text: &str, col: u32, t: f32) {
    let n = text.len() as f32;
    let step = (w / n).min(h * 0.79);
    let a = (t * 5.).floor() as u32 % 4;
    for (i, ch) in text.bytes().enumerate() {
        let d = cut(ch);
        if d.is_empty() {
            continue;
        }
        let s = i as u32 * 237 + ch as u32 * 83;
        let z = h / 40. * (0.94 + 0.12 * rnd(s));
        let dx = (i as f32 - n * 0.5 + 0.5) * step;
        let wave=(t*12.).floor()/12.*2.8-i as f32*0.77;
        let z=z*(1.+wave.cos()*0.032);
        let mut q = p.pose(
            x + dx - step * 0.32,
            y + h * 0.053 * wave.sin() - z * 0.5 * 40. + (rnd(s + 3) - 0.5) * h * 0.12 - dx * 0.033,
            step / 29.,
            z,
            (rnd(s + 1) - 0.53) * 0.153 + 0.045 * (1.3*wave).sin(),
        );
        q.wash = 0;
        q.stroke(d, 2.36, col);
        for j in 0..4 {
            let m = s + 121 * j + a;
            q.pose(
                -1.3 + 2.6 * rnd(m),
                rnd(m + 1) * 2. - 1.,
                1.,
                1.,
                (rnd(m + 2) - 0.5) * 0.061,
            )
            .stroke(d, 0.44 + j as f32 * 0.13, col)
        }
        if h > 80. {
            for j in 0..18 {
                let n = s + 53 * j;
                let x = rnd(n) * 19.;
                let y = rnd(n + 1) * 42.;
                if j % 4 == 0 {
                    q.l(x, y, x - 0.15, y + 3.6 * rnd(n + 8), 0.34, col);
                } else {
                    q.dot(x, y, 0.21 + 0.22 * rnd(n + 9), col);
                }
            }
        }
    }
}
pub fn slash(p: &mut Pen, x: f32, y: f32, w: f32, t: f32) {
    let mut q = p.pose(x, y, w / 210., 1., -0.044);
    q.wash = 0;
    q.solid(
        "-110 2 -91 -1 -94 -3 71 -3 59 -1 112 1 11 3 27 4 -75 4 -58 2 Z",
        RUST,
    );
    for j in 0..30 {
        let x = rnd(j + 58) * 209. - 104.;
        let y = rnd(j + 27) * 6. - 3.;
        q.l(x, y, x + 12. * rnd(j), y + (t * 5.).sin() * 0.69, 1., RUST)
    }
}

// Hand-built longitudinal sections, projected and depth sorted before hatching.
// The two chambers contract out of phase. The three open vessels turn with them.
pub fn relic(p: &mut Pen, u: f32) {
    let rot = 1.86 * u - 0.82;
    let beat = (u * 24.).sin().max(0.).powi(6);
    let project = |x: f32, y: f32, z: f32| {
        (
            (x * rot.cos() + z * rot.sin(), y - z * 0.19),
            z * rot.cos() - x * rot.sin(),
        )
    };
    let mut patches = Vec::with_capacity(204);
    for side in [-1., 1.] {
        let node = |i: usize, j: usize| {
            let t = i as f32 / 8.;
            let a = j as f32 * std::f32::consts::TAU / 12.;
            let section = [1.2, 7.4, 10., 11.2, 11., 9., 6., 3.1, 0.33][i];
            let w = section * (1. - beat * 0.12) * (1. - side * 0.14);
            let x = 5.8 * side * (1. - t) + 9. * t * t - 3.;
            let pos = project(
                x + a.cos() * w,
                -14. + t * 36. + side * (1. - t) * 2.,
                a.sin() * w * 0.89 + side * 2.,
            );
            let l = 0.45 - 0.4 * (a + rot).cos() + 0.23 * (a - rot).sin() - 0.52 * t;
            (pos.0, pos.1, l)
        };
        for i in 0..8 {
            for j in 0..12 {
                let r = [
                    node(i, j),
                    node(i, j + 1),
                    node(i + 1, j + 1),
                    node(i + 1, j),
                ];
                let z = r.iter().map(|s| s.1).sum::<f32>();
                patches.push((z, r.map(|v| v.0), r[0].2));
            }
        }
    }
    patches.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for &(_, a, l) in &patches {
        let col = [
            0xff0a090e, 0xff18171c, 0xff313034, 0xff575659, 0xff838186, 0xffb6b3b5,
        ][(l * 6.).clamp(0., 5.) as usize];
        p.poly(&a, col, 0.46, col);
        if l > 0.05 {
            p.line(a[0], a[3], 0.64, K);
        }
        if l > 0.16 {
            for j in 0..3 {
                let t = j as f32 * 0.33;
                let x = a[0].0 * (1. - t) + a[1].0 * t;
                let y = a[0].1 * (1. - t) + a[1].1 * t;
                p.l(x, y, x - 0.86, y + 1.7, 0.28, if l > 0.42 { W } else { K });
            }
        }
    }
    // Crooked aortic arch folding over the separate ducts.
    let mut root = p.pose(rot * 3., -4., 1., 1., rot * 0.18);
    root.path("-9 -3 Q -14 -9 -16 -11 -13 -14 -9 -12 -13 -17 -10 -19 -5 -15 Q 1 -20 4 -18 6 -21 9 -18 8 -16 Q 14 -13 9 -6 6 -8 Q 9 -14 4 -13 -2 -10 1 -1 -5 2 Z",K,0.7,W);
    root.stroke(
        "-7 -3 Q -8 -15 3 -15 Q 11 -16 9 -9 M -13 -12 -9 -9 M -11 -17 -8 -13",
        1.74,
        G,
    );
    root.stroke(
        "-6 -4 Q -6 -14 3 -14 M -4 -16 -6 -19 M -1 -17 -3 -21 M 2 -16 2 -20",
        0.78,
        W,
    );
    for (x, y) in [(-5., -16.), (0., -18.), (4., -17.)] {
        root.l(x, y, x - 1., y - 4., 2.1, K);
        root.l(x - 1., y - 1., x - 1.7, y - 4., 0.57, W);
    }
    for side in [-1., 1.] {
        let at = |x: f32, y: f32| project(x * side, y, 9.7 - y.abs() * 0.36).0;
        let a = at(-2., -11.);
        let b = at(2., -4.);
        let c = at(5., 9.);
        p.quad(a, b, c, 1.3, K);
        p.quad((a.0 + 0.7, a.1), b, c, 0.62, W);
        p.quad(b, at(7., -5.), at(10., 1.), 0.7, W);
    }
}

// Use the catalogue ink as a mask for graphite deposits, skips and edge fibres.

#[test]
fn brush_titles_cover_every_place_rider_and_item() {
    use crate::{
        basin::SITES,
        book::{GUNS, RACK},
        posse::NAMES,
    };
    for label in RACK
        .map(|i| GUNS[i].name)
        .into_iter()
        .chain(SITES.map(|s| s.0))
        .chain(NAMES)
    {
        assert!(
            label.bytes().all(|c| c == b' ' || !cut(c).is_empty()),
            "missing title glyph in {label}"
        );
    }
}

// Small labels keep the same cut as the title. Only the dry edge is re-inked
// on each held frame. The stems and the letter spacing stay in place.
pub fn incise(
    p: &mut Pen,
    x: f32,
    y: f32,
    h: f32,
    max: f32,
    text: &str,
    col: u32,
    align: f32,
    weight: f32,
) {
    if h <= 0. || max <= 0. || text.is_empty() || col == 0 {
        return;
    }
    let step = |ch: char| match ch {
        ' ' => 0.39,
        '.' | ',' | ':' | '\'' | '!' => 0.35,
        _ => 0.73,
    };
    let units = text.chars().map(step).sum::<f32>().max(0.1);
    let sx = h.min(max / units);
    let sy = h.min(sx * 1.34);
    let mut left = x - sx * units * (1. + align) * 0.5;
    let seed = p.etch as u32;
    let ink = p.tone(col);
    let width = if sy < 26. {
        3.4
    } else if weight > 1.57 {
        3.3
    } else {
        2.67
    };
    for (i, ch) in text.chars().enumerate() {
        let space = step(ch) * sx;
        if ch != ' ' {
            let c = ch.to_ascii_uppercase();
            let path = cut(c as u8);
            let k = i as u32 * 413 + c as u32 * 19;
            let mut q = p.pose(
                left + space * 0.143,
                y + sy * (-0.5 + (rnd(k) - 0.5) * 0.054),
                space / 28.,
                sy / 40.,
                (rnd(k + 3) - 0.43) * 0.077,
            );
            q.wash = 0;
            if path.is_empty() {
                for edge in strokes(c) {
                    for pts in edge.windows(2) {
                        let v = |a: (u8, u8)| (a.0 as f32 * 0.21, a.1 as f32 * 0.406);
                        q.line(v(pts[0]), v(pts[1]), width, ink)
                    }
                }
            } else {
                q.stroke(path, width, ink);
                if sy > 27. {
                    let d = rnd(k + seed) * 1.4;
                    q.pose(-1. + d, -0.6, 1.03, 1.044, 0.016)
                        .stroke(path, 0.86, ink);
                    if sy >= 39. {
                        let reach = 3. + rnd(k + seed + 6) * 6.;
                        if i % 3 != 0 {
                            q.l(1., 37., -0.45, 40. + reach, 0.7, ink)
                        }
                    }
                }
            }
        }
        left += space;
    }
}

//! Two-colour transfers for the frontier and menu controls.
use crate::ink::*;
pub const BLACK: u32 = 0xff090909;
pub const PAPER: u32 = 0xfff3f3f3;
pub const FOG: u32 = 0xffb1b1b1;
pub const HOT: u32 = PAPER;
pub fn button(p: &mut Pen, w: f32, h: f32) {
    let mut q = p.pose(0., 0., w / 500., h / 100., 0.);
    q.wash = 0;
    let shape =
        "-193 -49 Q -245 -50 -248 -2 Q -247 50 -188 49 193 49 Q 249 47 247 -4 Q 245 -50 195 -50 Z";
    q.solid(shape, PAPER);
    q.pose(1., 1., 1.011, 1.058, -0.004)
        .stroke(shape, 0.9, PAPER);
    for j in [-1., 1.] {
        let mut r = q.pose(201. * j, 0., 1., 1., 0.);
        r.solid("0 -16 4 -4 14 0 4 3 -1 16 -4 4 -14 0 -4 -3 Z", BLACK)
    }
}
pub fn underline(p: &mut Pen, x: f32, y: f32, w: f32) {
    let mut q = p.pose(x, y, w / 100., 1., -0.034);
    q.solid("-52 3 Q 9 -6 54 1 5 1 39 4 -19 2 Z", PAPER);
    q.l(-37., 5., 35., -1., 0.9, PAPER)
}
pub const LANDMARKS: [Pt; 10] = [
    (265., 424.),
    (534., 373.),
    (594., 647.),
    (114., 601.),
    (553., 893.),
    (150., 1002.),
    (367., 562.),
    (335., 836.),
    (335., 237.),
    (105., 808.),
];

fn chart(p: &mut Pen) {
    // An old survey sheet. Dithered crags, contour spurs and the single
    // line of track correspond to the actual districts in the field.
    let paper = 0xffdedede;
    p.solid(
        "23 144 Q 352 121 694 146 Q 718 603 691 1041 Q 357 1071 23 1043 Q 1 598 23 144 Z",
        paper,
    );
    for band in 0..3 {
        let mut q = match band {
            0 => p.at(24., 144., 1.),
            1 => p.pose(692., 1040., -1., -1., 0.),
            _ => p.pose(23., 1045., 1., -1., 0.),
        };
        let mut last = (0., 0.);
        for n in 0..85 {
            let u = n as f32 / 84.;
            let y = u * if band == 2 { 200. } else { 352. };
            let x = (1. - u).powi(3) * if band == 2 { 155. } else { 225. }
                + 4.
                + rnd(n + 687) * 9.
                + (u * 30.).sin() * 6.;
            q.l(0., y, x, y, 4.6, 0xff838383);
            for j in 0..(x / 5.) as usize {
                q.dot(j as f32 * 5. + (n % 2) as f32 * 2.5, y, 1.65, BLACK)
            }
            q.line(last, (x, y), 2.5, BLACK);
            last = (x, y)
        }
    }
    for (k, (x, y, w, h)) in [
        (165., 251., 112., 102.),
        (460., 212., 112., 70.),
        (415., 409., 69., 86.),
        (601., 524., 69., 65.),
        (107., 727., 62., 47.),
        (419., 963., 119., 45.),
    ]
    .iter()
    .copied()
    .enumerate()
    {
        for j in 0..63 {
            let a = j as f32 * 2.4;
            let r = (j as f32 / 64.).sqrt();
            let u = x + (a.cos() * r * w + rnd(j) * 8.);
            let v = y + a.sin() * r * h + rnd(j + 21) * 5.;
            if LANDMARKS
                .iter()
                .any(|(x, y)| (u - x).abs() < 104. && (v - y + 17.).abs() < 49.)
            {
                continue;
            }
            let mut q = p.at(u, v, 0.6 + 0.8 * rnd(j));
            if k == 4 {
                q.solid("-7 0 1 -18 7 0 Z", BLACK)
            } else if j % 2 == 0 {
                q.stroke("-7 0 0 -11 5 -3 M -6 -1 0 -9", 2., K)
            }
        }
    }
    // Narrow dotted trails. Keep out of the place names.
    for (k, (a, b)) in [
        (9, 3),
        (3, 0),
        (0, 6),
        (1, 6),
        (1, 2),
        (4, 2),
        (4, 7),
        (5, 7),
        (9, 5),
        (6, 7),
    ]
    .iter()
    .copied()
    .enumerate()
    {
        let (x, y) = LANDMARKS[a];
        let (u, v) = LANDMARKS[b];
        for j in 0..58 {
            let t = j as f32 / 58.;
            let dx = (t * 3.14159).sin() * (25. + 12. * (t * 12. + k as f32).sin());
            let m = x + (u - x) * t + dx;
            let n = y + (v - y) * t + dx * 0.57;
            if LANDMARKS
                .iter()
                .any(|(x, y)| (m - x).abs() < 101. && (n - y + 19.).abs() < 35.)
            {
                continue;
            }
            p.dot(m, n, 1.4, 0xff474747)
        }
    }
    let mut q = p.at(594., 180., 1.);
    q.stroke("0 70 0 12 M -11 35 0 11 10 35", 3.1, BLACK);
    q.word(0., -10., 19., 25., "N", BLACK);
}
pub fn stock(c: &mut violet::Canvas, key: i32) {
    let tab = key % 5;
    if tab == 2 {
        crate::dusk::plate(c, [0, -2, -10][(key / 5 % 3) as usize]);
        return;
    }
    c.px.fill(BLACK);
    if tab == 3 {
        chart(&mut Pen::new(c))
    }
    for (i, v) in c.px.iter_mut().enumerate() {
        let a = (*v & 255) as i32;
        let h = noise(i as u32);
        let d = ((h & 31) as i32 + ((h >> 5) & 31) as i32 - 31) / (if a < 20 { 5 } else { 2 });
        *v = 0xff000000 | ((a + d).clamp(0, 255) as u32) * 0x10101
    }
}

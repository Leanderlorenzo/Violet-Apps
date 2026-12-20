//! Small drawings for the signs, trading post, and the trail guide.
use crate::{action::*, cast::*, ink::*, world};
pub fn boot(p: &mut Pen) {
    p.shape(
        "-13 -22 Q -5 -16 7 -23 4 3 Q 10 10 22 11 Q 26 16 20 18 2 18 -3 14 -5 18 -16 18 -16 8 -12 3 Z",
        K,
        2.,
    );
    p.stroke(
        "-9 -15 -9 2 M -6 -9 -2 -5 3 -11 M -14 11 -4 10 3 14 19 15",
        2.,
        W,
    );
    p.star(-17., 6., 7., 7, 0.49, 0., W, 1.4);
    p.dot(-17., 6., 1.6, K)
}
pub fn lightning(p: &mut Pen) {
    p.shape("-1 -22 17 -22 4 -4 14 -4 -13 23 -6 5 -17 5 Z", K, 1.8);
    p.stroke("1 -18 -11 0 -5 0", 1.3, W)
}
pub fn eye(p: &mut Pen, evil: bool) {
    p.shape("-26 0 Q 1 -30 26 0 Q 1 29 -26 0 Z", W, 2.9);
    p.dot(0., 0., 11., K);
    if evil {
        p.star(0., -1., 9., 4, 0.38, 0., W, 0.);
        p.ink("-24 -20 0 -12 23 -19", 3.)
    } else {
        p.dot(3., -4., 3., W);
        p.ink("-14 -16 -17 -21 M 1 -18 1 -23 M 15 -15 18 -21", 2.3)
    }
}
pub fn part(p: &mut Pen, id: usize) {
    match id {
        0 | 1 => eye(p, id == 1),
        2 => {
            p.shape("-16 -14 C -16 -27 -5 -14 0 -19 Q 21 -27 16 -6 Q 12 9 11 16 Q 8 27 4 18 Q 1 -8 -5 13 Q -11 29 -13 11 Z",W,3.);
            p.ink("-12 -11 -10 -5 M -5 -16 3 -13", 1.9);
            world::glint(p, 18., -18., 6.)
        }
        3 => {
            p.star(0., 0., 23., 9, 0.57, 0.23, K, 1.8);
            p.dot(0., 0., 7., W);
            p.dot(0., 0., 3., K);
            p.ink("-16 0 -28 0", 4.)
        }
        4 => {
            p.shape(
                "-18 -14 -10 -15 -12 -21 12 -21 10 -14 18 -13 17 16 0 21 -19 15 Z",
                W,
                3.,
            );
            p.shape("-19 -14 19 -14 17 -1 1 6 -18 -1 Z", K, 1.7);
            p.dot(0., -1., 2.7, W);
            p.ink("-14 5 -13 12 -5 14 M 9 11 12 10", 1.7)
        }
        5 => {
            arc(p, 17., -1.57, 4.98, 3.2, K);
            p.shape("-23 -3 -12 -10 -12 3 Z", K, 1.);
            p.ink("0 -11 0 1 8 4", 3.);
            p.dot(0., 0., 3., K)
        }
        6 => {
            p.shape(
                "-20 18 -18 -7 Q -14 -24 1 -22 Q 20 -21 19 -5 22 20 12 13 5 21 -3 13 -13 20 -17 16 Z",
                W,
                2.8,
            );
            p.oval(-5., -4., 3., 6., K, 0., K);
            p.oval(8., -5., 3., 6., K, 0., K);
            p.ink("-1 4 5 3", 2.)
        }
        _ => {
            for i in 0..6 {
                p.pose(0., 0., 1., 1., i as f32 * 1.0472)
                    .ink("0 0 22 0 M 19 -5 12 0 19 6", 2.65)
            }
            p.dot(0., 0., 4.5, W);
            p.ring(0., 0., 4., 2., K)
        }
    }
}
pub fn perk(p: &mut Pen, i: usize, t: f32) {
    match i {
        0 => {
            heart(p, true);
            p.word(20., -14., 17., 20., "+", K)
        }
        1 => boot(p),
        2 => {
            p.star(0., 0., 26., 9, 0.53, t, K, 0.);
            p.star(0., 0., 17., 6, 0.31, -t, W, 0.)
        }
        3 => lightning(p),
        4 => part(p, 5),
        5 => part(p, 1),
        6 => hat(&mut p.at(0., 13., 0.78), false),
        7 => part(p, 6),
        8 => part(p, 7),
        9 => {
            gun(&mut p.pose(-6., 6., 1.12, 1.12, -0.21), 0, 0., 0);
            gun(&mut p.pose(5., -10., -1., 1., 0.3), 0, 0., 0)
        }
        10 => coin(&mut p.at(0., 0., 1.3)),
        11 => {
            p.shape(
                "-8 -23 8 -23 8 -17 5 -17 5 -9 14 -2 14 20 -14 20 -14 -1 -5 -9 -5 -16 -8 -17 Z",
                W,
                2.7,
            );
            p.ink("-12 1 12 1 M -12 15 12 15 M 0 4 0 12 M -4 8 4 8", 2.3)
        }
        12 => shell(&mut p.pose(0., 0., 2.4, 2.4, 0.23), 0, true),
        13 => {
            p.shape("-17 -5 14 -5 14 16 9 21 -12 21 -17 14 Z", K, 2.5);
            p.ink("16 -3 Q 33 2 15 13 M -9 -10 Q -14 -14 -9 -21 M 0 -11 Q -5 -17 1 -24 M 9 -10 Q 5 -14 10 -19",2.7);
            p.stroke("-12 0 -12 9", 1.8, W)
        }
        14 => {
            p.dot(0., 0., 13., K);
            for j in 0..9 {
                let mut q = p.pose(0., 0., 1., 1., j as f32 * 0.7);
                q.dot(19., 1., 2.9, K);
                q.l(6., 0., 12. + rnd(j) * 11., 3., 2.4, K)
            }
        }
        15 => {
            p.ink(
                "-23 -10 2 15 23 -19 M 9 -13 23 -19 24 -6 M -17 20 17 20",
                3.3,
            );
            p.dot(2., 15., 4.3, K)
        }
        16 => part(p, 4),
        17 => world::skull(&mut p.at(0., 0., 0.61)),
        18 => {
            p.shape(
                "-22 -17 0 -23 22 -17 Q 23 12 0 24 Q -18 15 -22 -17 Z",
                W,
                3.,
            );
            p.star(0., -1., 15., 6, 0.58, 0., K, 0.)
        }
        19 => {
            p.ink("-16 -20 16 -20 M -16 20 16 20 M -12 -20 Q -15 -8 1 0 Q -14 9 -12 20 M 13 -20 Q 14 -8 1 0 Q 16 9 13 20",2.8);
            p.solid("-10 18 0 7 12 18 Z M -8 -10 10 -10 0 -2 Z", K)
        }
        _ => coin(p),
    }
}
pub fn audio(p: &mut Pen, on: bool) {
    p.shape("-21 -7 -13 -7 1 -20 1 20 -13 8 -21 8 Z", K, 1.9);
    if on {
        p.ink("9 -10 Q 18 -2 9 10 M 15 -16 Q 31 0 15 16", 3.8)
    } else {
        p.ink("9 -7 22 7 M 9 7 22 -7", 3.6)
    }
}
pub fn trick(p: &mut Pen, id: usize, t: f32) {
    let i = (t * 10.) as usize % 24;
    let frame = i.min(15);
    let u = [
        0., 0., -0.04, -0.1, 0.08, 0.39, 0.82, 1.1, 1., 0.8, 0.51, 0.26, 0.09, 0., 0., 0.,
    ][frame];
    let h = (t * 10.).floor() * 0.1;
    p.cel = 1 + frame as u8 % 3;
    match id {
        0 | 11 | 13 => {
            // A small skip on recovery. The drink or medicine rises to the mouth.
            let jump = if id == 0 { u * 12. } else { 0. };
            let mut q = p.at(-18., 1. - jump, 1.42);
            q.ink(
                "0 -8 -3 12 -16 27 -21 41 M -3 12 12 25 17 41 M -1 -7 -13 4 -7 11",
                2.6,
            );
            head(
                &mut q.pose(0., -21., 1., 1., -u * 0.19),
                0,
                i == 8,
                false,
                0.,
            );
            let dr = id != 0;
            let wrist = (
                27. - if dr { u * 10. } else { 0. },
                3. - u * if dr { 13. } else { 9. },
            );
            q.line((-1., -6.), (14., 8. - u * 5.), 2.52, K);
            q.line((14., 8. - u * 5.), wrist, 2.5, K);
            let s = if dr { 0.49 } else { 0.64 + 0.16 * u };
            perk(
                &mut q.pose(
                    wrist.0 + 6.,
                    wrist.1 - 5.,
                    s,
                    s,
                    if dr { -0.95 * u } else { -0.2 },
                ),
                id,
                h,
            );
            if u > 0.5 {
                q.ink("42 -29 45 -33 M 47 -22 53 -24", 1.5)
            }
        }
        1 | 3 | 4 | 16 => {
            p.stroke("-80 63 -29 63 M -13 62 53 62", 2.5, G);
            actor(
                &mut p.at(-13. + 12. * u, 61., 1.1),
                &Actor {
                    time: h,
                    run: if id == 16 { 0. } else { 1. },
                    cycle: if i < 16 { (frame as f32) * 0.79 } else { 0. },
                    reload: if id == 4 { frame as f32 / 15. } else { 0. },
                    angle: -0.52,
                    ..Actor::default()
                },
            );
            if id == 1 {
                p.ink("-72 -8 -39 -8 M -65 6 -46 6 M -72 26 -53 26", 2.7);
                if i < 14 {
                    p.ink("-78 -17 -72 -17 M -51 45 -43 43", 2.)
                }
            } else {
                let (x, y) = if id == 16 { (-26., 18.) } else { (49., -36.) };
                perk(&mut p.at(x, y, 0.76 + u * 0.09), id, h)
            }
        }
        9 => {
            for (x, d) in [(-26., -1.), (26., 1.)] {
                actor(
                    &mut p.pose(x, 54., d * 0.96, 0.96, 0.),
                    &Actor {
                        angle: -0.47,
                        recoil: if (d < 0. && i == 6) || (d > 0. && i == 10) {
                            1.
                        } else {
                            0.
                        },
                        time: h + d * 0.7,
                        ..Actor::default()
                    },
                );
                if (d < 0. && i == 6) || (d > 0. && i == 10) {
                    p.star(x + d * 40., -39., 14., 7, 0.4, h, K, 0.)
                }
            }
        }
        6 => {
            let mut q = p.at(-3., 2., 2.06);
            q.shape("-17 -12 Q -21 21 2 18 Q 19 18 17 -10 Z", W, 2.7);
            q.dot(2., 1., 2., K);
            q.dot(11., 1., 2., K);
            q.ink("-1 10 Q 5 7 11 9", 2.);
            hat(&mut q.pose(0., 0., 0.94 + u * 0.2, 1., -0.08 * u), false);
            q.ink("-28 -28 -32 -34 M -21 -32 -23 -37", 1.52)
        }
        8 | 7 | 17 => {
            let mut q = p.pose(0., -2. - 12. * u, 2.11, 2.11, 0.14 * u);
            perk(&mut q, id, h);
            p.oval(0., 57., 39. - 9. * u, 3., G, 0., K);
            if i < 13 {
                p.ink("58 -26 64 -34 M -60 -21 -70 -27 M 60 -15 72 -17", 3.)
            }
        }
        19 => {
            let mut v = p.pose(0., 1., 2.25, 2.25, 3.14159 * (frame as f32 / 15.));
            perk(&mut v, id, h);
            if i < 14 {
                arc(p, 66., -2.1 + frame as f32 * 0.16, 1., 3., K);
                arc(p, 68., 1. + frame as f32 * 0.16, 0.74, 3., K)
            }
        }
        10 | 20..=22 => {
            for n in 0..3 {
                let mut q = p.pose(
                    n as f32 * 35. - 35.,
                    19. - u * 30. - (n % 2) as f32 * 31.,
                    1.64 * (h * 4. + n as f32).cos().abs().max(0.28),
                    1.61,
                    -0.16 + n as f32 * 0.26,
                );
                coin(&mut q)
            }
        }
        _ => {
            let s = 2. + u * 0.21;
            let mut q = p.pose(0., 0., s, s, -0.09 + 0.21 * u);
            perk(&mut q, id, h);
            if u > 0.12 {
                p.ink(
                    "-69 -8 -56 -4 M -64 16 -53 11 M 50 -35 60 -43 M 58 -25 70 -27",
                    3.,
                )
            }
        }
    }
}

//! Pencil skull for the hand-drawn character studies.
use crate::ink::*;
const I: u32 = 0xff090908;
const B: u32 = 0xfff6f3e7;
pub fn skull(p: &mut Pen, pale: bool, hit: f32, snarl: f32, blink: bool) {
    let jaw = if hit > 0.64 {
        6.8
    } else if hit > 0.21 {
        3.8
    } else {
        snarl * 3.6
    };
    if pale {
        p.shape(
            "-9 1 -8 -6 -4 -10 3 -9 8 -6 9 -1 7 6 4 9 -3 8 -8 5 Z",
            B,
            1.34,
        );
        p.solid(
            "-9 -1 -6 3 -5 0 -2 5 0 3 3 6 5 3 9 1 7 8 4 13 -3 10 -7 7 Z",
            I,
        );
        p.ink("-6 -5 -4 -7 M -7 -3 -6 -4 M 7 -4 8 -2", 0.7);
        let mut j = p.at(0., jaw, 1.);
        j.shape("-5 6 -3 8 0 9 2 11 5 7 7 6 5 12 1 14 -4 11 Z", I, 0.75);
        j.stroke("-4 7 -2 10 0 9 M 3 11 5 9", 1.1, B);
        p.solid("-4 4 -2 6 0 4 -1 9 Z M 3 6 6 4 5 8 Z", B);
        if hit > 0.64 {
            p.ink("-5 -2 -1 0 -5 1 M 8 -3 5 -1 7 0", 1.44)
        } else {
            for (x, y) in [(-2., -1.), (5., -2.)] {
                p.dot(x, y, if blink { 0.6 } else { 1.37 + hit * 2. }, I);
                if hit > 0.1 {
                    p.dot(x, y, 0.9, B)
                }
            }
        }
    } else {
        p.path(
            "-6 -14 Q 2 -13 8 -5 8 0 5 6 3 11 -2 8 -5 4 -6 -1 -7 -8 Z",
            I,
            1.,
            I,
        );
        p.stroke("-7 -12 -7 -7 M -5 -14 -2 -13 M 5 6 4 11", 0.74, I);
        if hit > 0.65 {
            p.stroke("-3 -3 2 0 -2 2 M 7 -3 5 -1 6 0", 1.3, B)
        } else if snarl > 0.37 || blink {
            p.stroke("-3 -2 2 0 M 5 -1 7 -3", 1.29, B)
        } else {
            p.oval(0., -1., 1.46 + hit * 2., 1.66 + hit * 2., B, 0., 0);
            if hit > 0.1 {
                p.dot(0., -1., 0.85, I)
            }
            p.l(6., -2., 5.7, -0.5, 0.95, B)
        }
        if jaw > 0.1 {
            p.poly(
                &[
                    (-4., 4.),
                    (6., 3.),
                    (4., 9. + jaw),
                    (1., 11. + jaw),
                    (-3., 8. + jaw),
                ],
                I,
                0.,
                0,
            );
            p.poly(
                &[(-2., 5.), (4.8, 4.), (2.6, 5. + jaw), (0., 4. + jaw)],
                B,
                0.,
                0,
            );
            p.l(1., 4., 1., 5. + jaw * 0.47, 0.86, I)
        }
    }
}

//! Animated ink shadows and camera transform.
use crate::{ink::*, range::*};
pub fn offset(f: &Fight, motion: bool) -> V {
    let z = if motion { f.shake } else { 0. };
    let n = (f.time * 55.) as u32;
    // A struck exposure, one counterstroke and an eased return. Simulation
    // hit-stop can hold the drawing without freezing the camera spring.
    let t = (1. - f.beat_left / 0.138).clamp(0., 1.);
    let kick = if motion {
        f.pulse * ((1. - t).powi(2) * (t * 8.9).cos())
    } else {
        ZERO
    };
    let z = z * (0.42 + 0.58 * t);
    V(
        360. - (f.camera.0 * ZOOM + kick.0 + (rnd(n) * 2. - 1.) * z).round(),
        800. - (f.camera.1 * ZOOM + kick.1 + (rnd(n + 71) * 2. - 1.) * z).round(),
    )
}
// Penumbra and contact strokes use separate exposures. The two soles slide
// through the cast as the weight transfers, while wing shadows fold on a dive.
pub fn cast(p: &mut Pen, at: V, sc: f32, k: usize, seed: u32, stride: f32, height: f32) {
    shadow_pose(p, at, sc, k, seed, stride, height, 0., false)
}
pub fn shadow_pose(
    p: &mut Pen,
    at: V,
    sc: f32,
    k: usize,
    seed: u32,
    stride: f32,
    height: f32,
    t: f32,
    winged: bool,
) {
    let n = seed & 65535;
    let frame = (t * 13.) as u32;
    let cel = (frame + n) % 3;
    let wind = (0.38 * frame as f32 + n as f32).sin();
    let mut q = p.at(at.0, at.1, sc);
    q.cel = 1 + cel as u8;
    let paper = crate::land::PAPER[k];
    let umbra = crate::land::tint(paper, -87);
    let edge = crate::land::tint(paper, -108);
    let dry = crate::land::tint(paper, -50);
    let h = height * (0.89 + 0.11 * rnd(n + 7));
    let l = if winged {
        30.
    } else {
        if k % 2 == 0 {
            38.
        } else {
            65.
        }
    } * h;
    let tip = l + stride * 0.23 + wind * 1.2;
    let w = if winged {
        12. + (t * 6.28).sin() * 6.
    } else {
        7.
    };
    let mut r = q.pose(0., 0., 1., 1., -0.41 + 0.025 * wind);
    for side in [-1., 1.] {
        let x = if winged {
            tip * 0.8
        } else {
            side * (11. + stride)
        };
        let y = if winged { w * side } else { 0.41 * x };
        r.poly(
            &[
                (x - 3., y - 1.),
                (x + 2., y - 2.),
                (l * 0.43, side * 4. - 3.7),
                (tip * 0.68, -4.),
                (tip * 0.62, 5.),
                (l * 0.38, side * 4. + 2.),
                (x + 3., y + 1.3),
            ],
            umbra,
            0.,
            0,
        );
        if !winged {
            r.l(x - 5., y, x + 4., y, 1.75, edge)
        }
    }
    r.poly(
        &[
            (l * 0.33, 0.),
            (l * 0.51, -w),
            (l * 0.74, -w - 1.),
            (tip - 1., -6.),
            (tip + 7., -3.),
            (tip + 10., 1.),
            (tip + 4., 5.),
            (l * 0.8, 6.),
            (l * 0.64, w + 2.),
            (l * 0.42, 6.),
        ],
        umbra,
        0.,
        0,
    );
    if winged {
        for d in [-1., 1.] {
            let z = w * d * 2.35;
            r.poly(
                &[
                    (tip * 0.47, 0.),
                    (tip * 0.5, z * 0.69),
                    (tip * 0.7, z),
                    (tip * 0.7 + 4., z * 0.71),
                    (tip * 0.92, z * 0.45),
                    (tip * 0.86, 0.),
                ],
                umbra,
                0.,
                0,
            )
        }
    }
    for i in 0..10 {
        let s = n + 31 * i;
        let slide = rnd(s + cel) * 3.;
        let y = i as f32 * 1.74 - 7.7 + wind * 0.7;
        let a = rnd(s + 8) * l * 0.46 - 4. + stride * 0.29 + slide;
        let b = tip + 13. - rnd(s + 48) * 28. + slide;
        r.l(
            a,
            y,
            b,
            y + 0.52 * wind + 0.06 * stride,
            0.55 + rnd(s + 9) * 0.79,
            if i % 3 == 0 { dry } else { edge },
        );
    }
    if !winged {
        for i in 0..9 {
            let s = n + 11 * i + cel;
            let y = i as f32 * 1.25 - 5.;
            let x = -rnd(s) * 21. + stride * 0.39;
            q.l(
                x,
                y,
                x + 10. + rnd(s + 9) * 25.,
                y - 2. - wind * 0.7,
                0.71 + rnd(s + 2) * 0.9,
                if i % 3 == 2 { K } else { edge },
            )
        }
    }
}

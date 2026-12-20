//! District props use the same oblique view as the ranch. The camera,
// collision grid, lamp occlusion and painter order use a common foundation.
use super::*;
use crate::basin::SITES;
#[derive(Clone, Copy)]
pub struct Piece {
    pub at: V,
    kind: u8,
    seed: u32,
}
fn district(mut emit: impl FnMut(Piece)) {
    let mut add = |i: usize, x, y, kind, seed| {
        emit(Piece {
            at: START + SITES[i].1 + V(x, y),
            kind,
            seed,
        })
    };
    for i in 0..2 {
        add(i, 0., 0., 0, i as u32);
        for k in 0..13 {
            if (i == 0 && k % 2 == 0 && k > 2) || (i == 1 && k % 2 == 1 && k > 5) {
                continue;
            }
            let side = if k % 2 == 0 { 1. } else { -1. };
            add(
                i,
                side * (339. + k as f32 * 48.),
                -44. - rnd(k + 11) * 240.,
                1,
                111 + k,
            );
        }
    }
    for k in 0..88 {
        let x = k % 10;
        let y = k / 10;
        let r = 531 * k + 17;
        let u = (x as f32 - 4.5) * 174. + 99. * rnd(r) - 45.;
        let v = (y as f32 - 4.5) * 165. + 90. * rnd(r + 14) - 45.;
        if (u + 83. * (v * 0.006).sin()).abs() > 147.
            && (v - u * 0.29).abs() > 134.
            && (V(u, v)).len() > 342.
            && (v + SITES[9].1 .1).abs() > 145.
        {
            add(9, u, v, 2, r);
        }
    }
    for j in 0..10 {
        let a = j as f32 * 0.63;
        add(2, a.sin() * 572., a.cos() * 517., 3, 630 + j);
    }
    // Freight crane in the station yard, sunken bell in the reeds and
    // a derelict logging camp in the central cut of Black Pines.
    add(6, -221., -129., 12, 93);
    add(2, -124., -151., 13, 124);
    add(9, -85., -112., 14, 332);
    add(9, 218., 149., 14, 213);
    add(3, 0., -253., 4, 2);
    add(3, 719., -197., 5, 1);
    add(3, -799., -321., 5, 2);
    add(3, 462., -416., 6, 10);
    add(3, -445., -653., 7, 2);
    for i in 0..3 {
        for s in [-1., 1.] {
            add(3, s * (274. + i as f32 * 213.), 418., 8, i);
        }
    }
    add(5, -63., -147., 9, 80);
    add(5, 259., -318., 6, 22);
    add(5, -526., -472., 5, 5);
    add(5, 800., -589., 7, 1);
    add(4, 0., -195., 10, 34);
    add(4, -155., 140., 11, 1);
    add(4, 157., 241., 11, 2);
    // Long open yards and staggered doors leave cross-alleys for riding.
    for (place, layout) in [
        (
            10,
            &[
                (0, -88, 15),
                (-525, -118, 7),
                (502, -332, 19),
                (632, 179, 8),
                (425, 34, 10),
            ][..],
        ),
        (
            11,
            &[
                (77, -95, 16),
                (-380, -61, 17),
                (566, -261, 17),
                (309, 210, 14),
                (-152, 243, 11),
                (-510, 330, 11),
                (556, 109, 12),
            ][..],
        ),
        (
            12,
            &[
                (0, -130, 18),
                (568, -236, 19),
                (382, 391, 7),
                (-451, -98, 14),
                (-273, 346, 10),
            ][..],
        ),
        (
            13,
            &[
                (0, -254, 4),
                (-732, -126, 5),
                (762, -215, 5),
                (-354, 191, 6),
                (470, 282, 7),
                (-860, -600, 7),
                (97, -772, 10),
                (684, -885, 4),
                (-690, -967, 19),
            ][..],
        ),
        (
            14,
            &[
                (0, -127, 19),
                (557, 7, 4),
                (-544, -81, 19),
                (411, 540, 19),
                (-292, 398, 10),
                (-201, -660, 7),
                (802, -592, 12),
            ][..],
        ),
        (
            15,
            &[
                (17, -182, 9),
                (-579, -132, 6),
                (633, -185, 19),
                (410, -641, 7),
                (-352, 117, 11),
                (129, -705, 4),
            ][..],
        ),
        (
            16,
            &[
                (0, -165, 19),
                (309, -156, 13),
                (-348, 126, 11),
                (190, 244, 8),
            ][..],
        ),
        (
            17,
            &[
                (0, -98, 15),
                (-404, -36, 6),
                (498, -319, 4),
                (-445, 299, 10),
            ][..],
        ),
        (
            18,
            &[
                (9, -117, 18),
                (-585, -269, 7),
                (437, 8, 12),
                (-263, 426, 17),
                (457, -437, 5),
            ][..],
        ),
        (
            19,
            &[
                (0, -179, 19),
                (-408, 71, 19),
                (399, 211, 14),
                (367, -311, 2),
                (-234, -519, 2),
                (535, -65, 2),
            ][..],
        ),
    ] {
        for &(x, y, k) in layout {
            add(
                place,
                x as f32,
                y as f32,
                k,
                place as u32 * 71 + (x as i32).unsigned_abs(),
            );
        }
    }
    for i in [13, 15] {
        for side in [-1., 1.] {
            for k in 0..5 {
                add(i, side * (280. + 205. * k as f32), 398., 8, k + 34);
            }
        }
    }
}
pub fn solids(i: i32, j: i32, put: &mut impl FnMut(V, f32, f32)) {
    if !(-4..=4).contains(&i) || !(-3..=3).contains(&j) {
        return;
    }
    district(|piece| {
        let a = piece.at;
        let b = a - START;
        if (b.0 / 1710.).round() as i32 != i || (b.1 / 2050.).round() as i32 != j {
            return;
        }
        match piece.kind {
            0 => {
                put(a - V(0., 95.), 236., 72.);
                for d in [-1., 1.] {
                    put(a + V(169. * d, -19.), 72., 43.);
                }
            }
            1 => put(a - V(0., 28.), 65., 36.),
            2 | 3 => put(a, 17., 14.),
            4 => put(a - V(0., 89.), 193., 96.),
            5 => put(a - V(0., 94.), 212., 92.),
            6 => put(a, 40., 37.),
            7 => put(a, 64., 58.),
            8 => put(a, 103., 9.),
            9 => put(a - V(0., 76.), 174., 84.),
            10 => put(a - V(0., 47.), 151., 68.),
            11 => put(a, 82. * size(piece.seed), 27. * size(piece.seed)),
            12 => put(a, 35., 28.),
            13 => put(a, 72., 39.),
            14 => put(a, 89., 29.),
            15 => put(a - V(0., 83.), 174., 76.),
            16 => put(a - V(0., 46.), 189., 56.),
            17 => put(a - V(0., 49.), 152., 63.),
            18 => put(a - V(0., 91.), 212., 71.),
            19 => {
                put(a - V(0., 138.), 159., 21.);
                for s in [-1., 1.] {
                    put(a + V(s * 149., -69.), 16., 61.);
                }
            }
            _ => {}
        }
    })
}
pub fn visible(cam: V, mut emit: impl FnMut(Piece)) {
    district(|a| {
        let d = a.at - cam;
        if d.0.abs() < HALF_X + if a.kind == 2 { 166. } else { 390. }
            && d.1 > -HALF_Y - 147.
            && d.1 < HALF_Y + 638.
        {
            emit(a)
        }
    });
}
pub fn fields(cam: V, emit: &mut impl FnMut(V, f32, u32)) {
    for i in [13, 15] {
        let a = START + SITES[i].1;
        if !a.on_screen(cam, 2400.) {
            continue;
        }
        for side in [-1., 1.] {
            for bed in 0..if i == 13 { 3 } else { 2 } {
                for row in 0..if i == 13 { 32 } else { 21 } {
                    if row % 11 >= 9 {
                        continue;
                    }
                    let b = a + V(
                        (376. + bed as f32 * 489. + row as f32 * 3.) * side,
                        521. + row as f32 * 51. + bed as f32 * 29.,
                    );
                    if b.on_screen(cam, 350.) {
                        emit(b, side, 9547 * row + 411 * bed + 33 * i as u32);
                    }
                }
            }
        }
    }
    for i in [3, 5] {
        let a = START + SITES[i].1;
        if !a.on_screen(cam, 1720.) {
            continue;
        }
        for side in [-1., 1.] {
            for bed in 0..2 {
                for row in 0..15 {
                    let y = row as f32 * 51. + if i == 3 { 544. } else { 50. };
                    let x = if i == 3 { 422. } else { 416. } + bed as f32 * 492. + y * 0.074;
                    let b = a + V(x * side, y + bed as f32 * 37.);
                    if (b - START - SITES[9].1).len() < 1170. || (b.1 - START.1).abs() < 150. {
                        continue;
                    }
                    if b.on_screen(cam, 350.)
                        && !(6..=8).contains(&row)
                        && (i != 3 || side < 0. || bed == 0)
                    {
                        emit(b, side, 3517 * row + 413 * bed + 45 * i as u32);
                    }
                }
            }
        }
    }
}
pub fn stalks(p: &mut Pen, f: &Fight, at: V, s: f32, seed: u32) {
    fire_row(p, f, at, s, seed, -1., 0., 0.)
}

// Project whole plants even when the fire front crosses a row. The spread
// is measured at the roots in world space, before perspective and wind.
pub fn fire_row(p: &mut Pen, f: &Fight, at: V, s: f32, seed: u32, age: f32, origin: f32, units: f32) {
    // Leaves are folded ribbons attached to a wind-bent stalk in three-space.
    for j in 0..10 {
        let n = seed + j * 73;
        let a = at + V(s * (j as f32 * 30. + 12. * rnd(n)), rnd(n + 11) * 19.);
        if !a.on_screen(f.camera, 116.) || rnd(n + 23) < 0.075 {
            continue;
        }
        let diff = a - f.hero - crate::plant::BOOTS;
        let part = 1. - crate::graphite::smooth(25., 119., diff.len());
        let wind = (f.time * 2.14 + a.0 * 0.007 + a.1 * 0.01).sin() * 10.
            + (f.time * 4.5 + a.0 * 0.024).sin() * 3.;
        let heat = age - ((a.0-at.0)*units-origin).abs()/128.;
        let fall = crate::graphite::smooth(0.08, 0.86 + 0.31*rnd(n+7), heat);
        let height = (107. + rnd(n + 27) * 54.) * (1. - part * 0.69);
        let h = height*(1.-fall) + (6.+rnd(n+8)*20.)*fall;
        let side = if rnd(n+9)>0.5 { 1. }else{ -1. };
        let dx = (wind + 35. * part * diff.0.signum())*(1.-fall)
            + side*fall*(6.+rnd(n+6)*17.+47.*(1.-fall));
        let v = View {
            base: a,
            eye: f.camera,
            turn: s * 0.26,
            bend: 0.,
            sketch: false,
        };
        v.line(p, (0., 0., 0.), (44.-34.*fall, -27.+22.*fall, 0.), 2.4, 0xff777578);
        v.line(p, (0., 0., 0.), (dx * 0.31, 0., 0.57 * h), 4., TAR);
        v.line(p, (dx * 0.31, 0., 0.57 * h), (dx, 4., h), 3., TAR);
        if fall > 0.86 {
            v.line(p, (dx,4.,h), (dx+side*9.,6.,h+4.), 2., COAL);
            continue;
        }
        for k in 0..4 {
            let r = n + 49 * k;
            if fall > 0.08 + rnd(r+17)*0.71 {continue;}
            let u = k as f32 * 0.13 + 0.15;
            let d = if k % 2 == 0 { 1. } else { -1. };
            let origin = (dx * u * u, 0., h * u);
            let joint = (dx * u + d * 17., -9. + 18. * rnd(r + 42), h * (u + 0.21));
            let lip = (joint.0 + d * 1.5, joint.1 + 7., joint.2 - 7.);
            let end = (
                d * (31. + rnd(r) * 14.) + dx,
                joint.1 * 2.,
                joint.2 - rnd(9 + r) * 0.34 * h,
            );
            v.face(p, [origin, joint, lip], LEAD, 1.2);
            v.face(p, [lip, joint, end], COAL, 1.1);
        }
        if fall > 0.25 {continue;}
        for d in [-1., 0., 1.] {
            v.line(
                p,
                (dx, 4., h - 22.),
                (dx + d * 9., d * 3., h + 3. - d.abs() * 7.),
                2.6,
                COAL,
            );
        }
    }
}
fn lump(v: &View, p: &mut Pen, x: f32, y: f32, z: f32, w: f32, h: f32, k: u32) {
    let u = x + w * (rnd(k + 12) - 0.45);
    let top = z + h;
    let a = (x - w, y, z);
    let b = (x - 0.27 * w, y + w * 0.47, z);
    let c = (x + w * 0.66, y + w * 0.3, z);
    let d = (x + w, y - w * 0.35, z);
    let e = (
        u - w * (0.30 + 0.44 * rnd(k + 314)),
        y,
        z + h * (0.64 + 0.33 * rnd(k + 247)),
    );
    let g = (u, y + w * 0.17, top);
    let j = (
        u + (0.31 + 0.23 * rnd(k + 323)) * w,
        y + w * 0.24,
        z + h * (0.55 + 0.35 * rnd(k + 412)),
    );
    v.face(p, [a, b, g, e], 0xff8e8b8a, 2.5);
    v.face(p, [b, c, j, g], LEAD, 2.7);
    v.face(p, [c, d, j], COAL, 3.);
    v.face(
        p,
        [
            e,
            g,
            j,
            (u + w * 0.95, y - w * 0.4, top * 0.74),
            (
                u - 0.23 * w,
                y - w * 0.55,
                top * (0.90 + 0.19 * rnd(k + 44)),
            ),
        ],
        [0xff999695, 0xffb8b4af, 0xffa7a5a3][k as usize % 3],
        2.,
    );
    v.face(p, [j, d, (u + w * 0.95, y - w * 0.4, top * 0.74)], TAR, 2.);
    let mix = |a: XYZ, b: XYZ, u: f32| {
        (
            a.0 + (b.0 - a.0) * u,
            a.1 + (b.1 - a.1) * u,
            a.2 + (b.2 - a.2) * u,
        )
    };
    if w > 48. {
        let spine = mix(b, g, 0.47 + 0.21 * rnd(k + 322));
        let chip = mix(mix(a, e, 0.52), spine, 0.63);
        v.face(p, [chip, spine, mix(b, g, 0.27)], 0xff58565a, 1.3);
        let ridge = mix(mix(a, e, 0.52), spine, 0.34);
        v.line(p, chip, ridge, 2., TAR);
        v.line(p, ridge, mix(a, e, 0.38), 1., TAR);
        for t in 0..18 {
            let r = rnd(t + 13 * k);
            let tip = mix(e, g, r);
            v.line(
                p,
                tip,
                mix(tip, mix(a, b, r + 0.016), 0.032 + 0.14 * rnd(778 + t + k)),
                1.5,
                LEAD,
            );
            let cut = mix(a, b, r);
            v.line(
                p,
                cut,
                mix(cut, tip, 0.04 + 0.19 * rnd(99 + t + k)),
                1.2,
                COAL,
            );
        }
    }
    for t in 0..14 {
        let r = rnd(k + t);
        v.line(
            p,
            (g.0 + r * w * 0.34, g.1, top * (0.97 - 0.28 * r)),
            (b.0 + r * w * 0.91, b.1, top * rnd(t + 87) * 0.53),
            1.4,
            COAL,
        );
    }
}
fn timber(v: &View, p: &mut Pen, x: f32, y: f32, h: f32) {
    v.wood(p, (x - 12., y - 13., 0.), (x + 12., y + 13., h), 0xff68635f);
    for j in 0..5 {
        let a = x - 10. + j as f32 * 4.;
        v.line(
            p,
            (a, y + 14., 8.),
            (a + 2., y + 14., h - rnd(j) * 55.),
            1.2,
            COAL,
        );
    }
}
fn shaft(v: &View, p: &mut Pen, id: usize) {
    for i in 0..7 {
        let x = (i as f32 - 3.) * 80.;
        lump(
            v,
            p,
            x,
            -153.,
            0.,
            114.,
            308. - x.abs() * 0.65 + 32. * rnd(6 + i),
            82 + i,
        );
    }
    for i in 0..3 {
        for s in [-1., 1.] {
            lump(
                v,
                p,
                (157. + 65. * i as f32) * s,
                -40.,
                0.,
                78.,
                209. - 46. * i as f32,
                49 + i,
            )
        }
    }
    v.face(
        p,
        [
            (-94., -83., 0.),
            (94., -83., 0.),
            (96., -83., 179.),
            (-96., -83., 180.),
        ],
        K,
        4.,
    );
    v.face(
        p,
        [
            (-94., -83., 0.),
            (94., -83., 0.),
            (104., 35., 0.),
            (-104., 35., 0.),
        ],
        TAR,
        2.,
    );
    for s in [-1., 1.] {
        v.face(
            p,
            [
                (s * 94., -83., 0.),
                (s * 94., -83., 180.),
                (s * 102., 36., 182.),
                (s * 102., 36., 0.),
            ],
            COAL,
            1.,
        );
        for i in 0..9 {
            let z = i as f32 * 19.;
            v.line(p, (s * 93., -83., z), (s * 102., 30., z), 1.8, K);
        }
    }
    for i in 0..4 {
        let y = -67. + i as f32 * 31.;
        for s in [-1., 1.] {
            timber(v, p, 99. * s, y, 197.);
        }
        v.wood(p, (-123., y - 13., 178.), (124., y + 16., 207.), COAL);
    }
    for d in [-1., 1.] {
        v.line(p, (d * 153., 56., 5.), (d * 97., 51., 173.), 14., TAR);
        v.line(p, (d * 150., 56., 8.), (d * 95., 51., 174.), 4., LEAD);
        v.line(p, (d * 94., 55., 117.), (d * 47., 55., 180.), 13., COAL);
        v.line(p, (d * 37., -83., 1.), (d * 37., 94., 1.), 7., LEAD);
    }
    v.wood(p, (-126., 39., 181.), (128., 54., 225.), TAR);
    let (x, y) = v.pt((0., 55., 203.));
    p.pose(x, y, 1., 1., 0.093)
        .word(0., 0., 24., 220., SITES[id].0, W);
    lamp(v, p, 70., 61., 146.);
}
fn lamp(v: &View, p: &mut Pen, x: f32, y: f32, z: f32) {
    v.line(p, (x, y, z + 37.), (x, y, z + 13.), 2.8, TAR);
    v.wood(p, (x - 10., y - 6., z - 10.), (x + 10., y + 6., z + 11.), W);
    let (a, b) = v.pt((x, y, z));
    crate::action::glow(p, a, b, 49., 0.52);
}
fn fir(v: &View, p: &mut Pen, k: u32, dead: bool, time: f32) {
    let h = 174. + rnd(k + 4) * 197.;
    let move_x = 8. * (time * 1.6 + v.base.0 * 0.015).sin();
    v.wood(p, (-9., -7., 0.), (10., 8., h * 0.73), COAL);
    for i in 0..if dead { 9 } else { 36 } {
        let t = i as f32 / if dead { 10. } else { 36. };
        let angle = t * 43. + k as f32;
        let x = t * t * move_x;
        let len = if dead {
            100. - 34. * t
        } else {
            17. + (1. - t) * 71.
        };
        let z = h * (0.93 - 0.65 * t);
        let u = h - z + h * 0.16;
        let tip = (
            x + len * angle.cos(),
            len * angle.sin(),
            u + if dead { 61. } else { -43. * (1. - t) },
        );
        let b = (x, 0., u + 18.);
        if dead {
            v.line(p, b, tip, 5.8, TAR);
            v.line(p, tip, (tip.0 * 1.32, tip.1 * 1.15, tip.2 + 41.), 2.8, TAR);
            continue;
        }
        let mid = (tip.0 * 0.53, tip.1 * 0.53, u + 10.);
        let shade = if i % 4 == 0 { 0xff343336 } else { TAR };
        v.face(
            p,
            [
                (x, 0., u + 47.),
                tip,
                (mid.0, mid.1, u - 14.),
                (x, 0., u - 25.),
            ],
            shade,
            1.,
        );
        for j in 0..4 {
            let r = 0.22 + rnd(k + i * 18 + j) * 0.72;
            v.line(
                p,
                (tip.0 * r, tip.1 * r, u + 28. - 42. * r),
                (tip.0 * r * 1.2, tip.1 * r, u - 32. - 21. * r),
                1.8,
                shade,
            )
        }
    }
}
fn barn(v: &View, p: &mut Pen, destroyed: bool) {
    let h = 191.;
    let w = if destroyed { 161. } else { 211. };
    let len = 201.;
    v.face(
        p,
        [(-w, -len, 0.), (w, -len, 0.), (w, -len, h), (-w, -len, h)],
        COAL,
        3.,
    );
    for d in [-1., 1.] {
        v.face(
            p,
            [
                (w * d, -len, 0.),
                (w * d, 0., 0.),
                (w * d, 0., h * 0.76),
                (w * d, -len, h),
            ],
            TAR,
            3.,
        );
        for i in 0..4 {
            timber(v, p, d * w, -len + i as f32 * 65., h);
        }
        v.line(p, (0., -len, 300.), (d * w, -len, h), 12., K);
        v.line(p, (0., 0., 300.), (d * w, 0., h), 12., K);
        v.line(p, (0., -len, 301.), (0., 0., 301.), 9., K);
    }
    if !destroyed {
        v.face(p, [(-w, 0., h), (0., 0., 301.), (w, 0., h)], LEAD, 4.);
    }
    for i in 0..26 {
        let x = (i as f32 / 13. - 1.) * w;
        if (x.abs() < 56. && !destroyed) || (destroyed && i % 4 == 0) {
            continue;
        }
        let l = if destroyed {
            29. + rnd(413 + i) * 130.
        } else {
            h
        };
        v.wood(
            p,
            (x, -21., 0.),
            (x + w / 13., 1., l),
            if i % 4 == 0 { LEAD } else { 0xff373535 },
        );
        v.line(p, (x + 4., 2., 3.), (x + 6., 2., l), 1.9, 0xff79777a);
    }
    for d in [-1., 1.] {
        for i in 0..17 {
            if destroyed && (i % 3 != 0 || d > 0.) {
                continue;
            }
            let a = i as f32 * len / 17.;
            v.face(
                p,
                [
                    (0., -a - 14., 305.),
                    (d * (w + 18.), -a - 14., 185.),
                    (d * (w + 18.), -a, 185.),
                    (0., -a, 305.),
                ],
                if i % 3 == 0 { COAL } else { 0xff555359 },
                1.7,
            );
        }
        v.line(p, (d * w, 15., 187.), (0., 15., 306.), 12., K);
        if !destroyed {
            v.wood(p, (d * 58. - 6., 0., 0.), (d * 58. + 6., 12., 185.), LEAD);
            v.line(
                p,
                (d * 55., 14., 14.),
                (d * 167., 14., 167.),
                6.,
                0xffafab9f,
            );
            v.line(
                p,
                (d * 55., 14., 167.),
                (d * 167., 14., 14.),
                6.,
                0xffafab9f,
            );
        }
    }
    if destroyed {
        v.line(p, (-w, 12., 4.), (83., -72., 100.), 15., COAL);
        v.line(p, (-137., 12., 119.), (96., 21., 4.), 13., LEAD);
    } else {
        v.wood(p, (-25., 12., 212.), (25., 19., 256.), K);
        v.line(p, (0., 22., 214.), (0., 22., 253.), 3., LIME);
    }
}

fn wagon(v: &View, p: &mut Pen) {
    v.wood(p, (-138., -102., 44.), (138., 0., 101.), LEAD);
    for i in 0..6 {
        let z = 51. + 9. * i as f32;
        v.line(p, (-138., 2., z), (138., 2., z), 2.4, TAR);
    }
    for x in [-95., 93.] {
        for y in [7., 16.] {
            let mut a = v.pt((x + 42., y, 44.));
            for j in 1..=18 {
                let t = j as f32 * std::f32::consts::TAU / 18.;
                let b = v.pt((x + 42. * t.cos(), y, 44. + 42. * t.sin()));
                p.line(a, b, 6., if y == 7. { TAR } else { COAL });
                if j % 2 == 0 {
                    p.line(v.pt((x, y, 44.)), b, 3.1, K);
                }
                a = b;
            }
        }
    }
    for i in 0..6 {
        let x = -136. + 54. * i as f32;
        let mut a = (x, -101., 104.);
        for j in 1..=9 {
            let t = j as f32 * std::f32::consts::PI / 9.;
            let b = (x, -50. - 50. * t.cos(), 104. + 93. * t.sin());
            if i != 5 && (i < 3 || j < 4) {
                v.face(
                    p,
                    [a, b, (b.0 + 54., b.1, b.2), (a.0 + 54., a.1, a.2)],
                    if j == 5 { 0xffefefe7 } else { LIME },
                    1.5,
                );
            }
            v.line(p, a, b, 3.7, TAR);
            a = b;
        }
    }
}
fn fallen(v: &View, p: &mut Pen, seed: u32) {
    use crate::graphite::{Model, FUR, P, REED, RIDGE, SOOT};
    let side = if seed == 1 { 1. } else { -1. };
    let mut body = Model::new();
    let tipped = seed % 2 == 0;
    let mut link = |a: XYZ, b: XYZ, r, s, mat| {
        let shape = |(x, y, z): XYZ| {
            if tipped {
                P(-x + y * 0.18, -y * 0.73 - x * 0.25, z * 0.75)
            } else {
                P(x * side, y, z)
            }
        };
        body.rod(shape(a), shape(b), r, s, mat)
    };
    link((-61., 0., 34.), (46., 5., 33.), 38., 36., FUR);
    link((-39., 0., 39.), (21., 11., 39.), 39., 42., SOOT);
    link((-54., 1., 39.), (-92., 28., 25.), 32., 20., FUR);
    link((-92., 28., 23.), (-122., 7., 14.), 19., 10., RIDGE);
    link((-93., 28., 27.), (-96., 57., 17.), 6., 0.4, SOOT);
    link((56., 9., 29.), (121., 55., 6.), 12., 0.4, SOOT);
    for i in 0..4 {
        let x = if i < 2 { -51. } else { 54. };
        let a = x * 1.35 + 29. * (i % 2) as f32;
        let b = if tipped && i % 2 == 1 {
            -36.
        } else {
            -65. - 19. * (i % 2) as f32
        };
        let a = if tipped { a * 0.71 } else { a };
        link((x, 0., 25.), (a, b, 17.), 14., 6., FUR);
        link((a, b, 17.), (a - 29., b - 54., 7.), 6., 4., RIDGE);
        link((a - 29., b - 54., 7.), (a - 16., b - 59., 5.), 6., 5., SOOT);
    }
    if tipped {
        for i in 0..7 {
            let x = i as f32 * 10. - 31.;
            link((x, 27., 53.), (x - 4., 12., 82.), 2.4, 3., REED);
            link((x - 4., 12., 82.), (x + 4., -16., 64.), 3., 1.4, REED);
        }
    } else {
        for i in 0..9 {
            let a = i as f32;
            link(
                (48., 10., 27.),
                (99. + a * 4., 38. + a * 5., 4.),
                5.,
                0.3,
                SOOT,
            );
        }
    }
    body.lean = (v.base - v.eye) * 0.00017;
    body.draw(&mut p.at(v.base.0, v.base.1, 1.), seed, 0., false, 0.);
}
mod north;
fn size(n: u32) -> f32 {
    if n <= 2 {
        1.
    } else {
        0.69 + 0.61 * rnd(n)
    }
}
pub fn draw(p: &mut Pen, f: &Fight, a: Piece) {
    let k = a.kind;
    let at = a.at;
    let v = View {
        base: at,
        eye: f.camera,
        turn: match k {
            0 => 0.225,
            16 | 18 => 0.112,
            17 if a.seed % 2 == 1 => -0.49,
            _ => 0.34,
        },
        bend: 0.,
        sketch: !matches!(k, 2 | 3),
    };
    let w = [
        312., 89., 85., 96., 242., 289., 82., 105., 110., 249., 162., 136., 149., 117., 127., 260.,
        241., 214., 283., 204.,
    ][k as usize];
    if k == 11 || k == 14 {
        for j in 0..64 {
            let x = at.0 + (rnd(a.seed + j) - 0.5) * 149.;
            let y = at.1
                + 5.
                + (rnd(a.seed + j + 75) - 0.5) * 32.
                + if a.seed % 2 == 0 { -0.25 } else { 0.1 } * (x - at.0);
            p.l(x - 12., y, x + 17., y - 2., 1.5, LEAD);
        }
    } else if k != 8 {
        graphite(p, f, at, w * 0.52, if k == 11 { 36. } else { 143. }, a.seed);
    }
    through(p, f, at, w, |p| match k {
        0 => shaft(&v, p, a.seed as usize),
        1 => lump(&v, p, 0., -32., 0., 91., 86. + rnd(a.seed) * 119., a.seed),
        2 | 3 => fir(&v, p, a.seed, k == 3, f.time),
        4 => house(p, at, f.camera, f.time, 2),
        5 => barn(&v, p, false),
        6 => windmill(p, f, at),
        7 => tank(p, &v),
        8 => fence(p, f, at, 1.),
        9 => barn(&v, p, true),
        10 => wagon(&v, p),
        12 => derrick(&v, p, f.time),
        13 => bell_frame(&v, p, f.time),
        14 => timber_stack(&v, p, a.seed),
        15..=19 => north::paint(&v, p, k, a.seed, f.time),
        _ => {
            let scale = size(a.seed);
            let view = View {
                base: ZERO,
                eye: f.camera - at,
                ..v
            };
            fallen(&view, &mut p.at(at.0, at.1, scale), a.seed)
        }
    });
}
// Cutaway sides leave the navigable strip visible. Prop depth is measured
// in the same world units as the grid in basin, including through junctions.
pub fn tunnel(p: &mut Pen, f: &Fight, a: V, n: u32, walls: [bool; 4], stairs: bool, ore: bool) {
    let v = View {
        base: a,
        eye: f.camera,
        turn: 0.,
        bend: 0.,
        sketch: false,
    };
    if walls[0] {
        for i in 0..6 {
            let x = i as f32 * 64. - 157.;
            lump(&v, p, x, -206., 0., 53., 81. + rnd(n + i) * 48., i + n);
        }
        for x in [-152., 145.] {
            timber(&v, p, x, -190., 109.);
        }
        v.wood(p, (-185., -191., 92.), (184., -157., 116.), LEAD);
        v.line(p, (-172., -151., 107.), (180., -152., 106.), 2., LIME);
        lamp(&v, p, 72., -163., 58.);
    }
    for (k, s) in [(1, 1.), (3, -1.)] {
        if walls[k] {
            for i in 0..5 {
                let y = -188. + i as f32 * 88.;
                lump(
                    &v,
                    p,
                    179. * s,
                    y,
                    0.,
                    38.,
                    74. + rnd(n + 51 + i) * 55.,
                    i + n,
                );
            }
            for y in [-166., 28., 204.] {
                timber(&v, p, 157. * s, y, 97.);
            }
            let x = s * 157.;
            v.wood(p, (x - 10., -225., 94.), (x + 10., 236., 111.), LEAD);
            v.line(p, (x, -201., 119.), (x, 226., 119.), 1.7, LIME);
            if n % 3 == 0 {
                lamp(&v, p, s * 135., 12., 73.)
            }
        }
    }
    if walls[2] {
        v.wood(p, (-185., 216., 0.), (188., 245., 33.), LEAD);
    }
    // Ore cages swaying in the braced side alcoves near the deep junction.
    if walls[0] && matches!(n, 13 | 17 | 37 | 39 | 43 | 81 | 85) {
        let v = View { turn: 0.18, ..v };
        let cx = -91. + 7. * (f.time * 1.55 + n as f32).sin();
        let z = 41. + 2. * (f.time * 2.8).sin();
        v.line(p, (-91., -161., 111.), (cx, -119., z + 50.), 3., TAR);
        for h in [z, z + 47.] {
            v.wood(p, (cx - 27., -137., h), (cx + 25., -93., h + 6.), COAL);
        }
        for j in 0..6 {
            let x = cx - 24. + j as f32 * 9.;
            v.line(p, (x, -94., z), (x, -94., z + 48.), 2.9, TAR);
        }
        for x in [-9., 0.] {
            let eye = v.pt((cx + x, -92., z + 30.));
            p.dot(eye.0, eye.1, 1.9, W);
        }
    }
    if stairs {
        let v = View { turn: 0.24, ..v };
        v.wood(p, (-67., -87., 0.), (72., 45., 13.), TAR);
        for x in [-42., 42.] {
            v.line(p, (x, 29., 7.), (x, -44., 157.), 9., LEAD);
        }
        for j in 0..8 {
            let u = j as f32 / 7.;
            v.line(
                p,
                (-44., 29. - u * 73., 7. + u * 150.),
                (44., 29. - u * 73., 7. + u * 150.),
                6.,
                LIME,
            );
        }
        p.word(
            a.0,
            a.1 + 76.,
            26.,
            238.,
            if n == 78 { "WEST SHAFT" } else { "IRON RIDGE" },
            K,
        );
    }
    if ore {
        let v = View { turn: 0.28, ..v };
        v.wood(p, (-67., -48., 18.), (67., 11., 59.), LEAD);
        for j in 0..8 {
            lump(&v, p, -53. + j as f32 * 14., -19., 49., 15., 19., j + 52);
        }
        for s in [-1., 1.] {
            let (x, y) = v.pt((43. * s, 17., 17.));
            p.dot(x, y, 17., K);
            p.ring(x, y, 11., 2., LIME);
        }
    }
}

fn derrick(v: &View, p: &mut Pen, t: f32) {
    for x in [-24., 20.] {
        v.wood(p, (x - 7., -17., 0.), (x + 7., 17., 237.), COAL);
        v.line(p, (x, 18., 48.), (-x, 18., 164.), 8., TAR);
    }
    v.wood(p, (-97., -11., 218.), (67., 14., 233.), TAR);
    v.line(p, (-13., 14., 117.), (-83., 14., 219.), 13., COAL);
    for n in 0..4 {
        let z = n as f32 * 14.;
        v.wood(p, (31., -16., 160. + z), (66., 17., 173. + z), LEAD);
    }
    let x = -83. + (t * 1.24).sin() * 6.;
    for i in [-1., 1.] {
        v.line(p, (-83., 0., 220.), (x, 0., 103.), 2., TAR);
        v.line(p, (x, 0., 103.), (x + 26. * i, 0., 67.), 1.5, TAR);
    }
    v.wood(p, (x - 31., -23., 32.), (x + 30., 24., 69.), COAL);
    for z in [37., 59.] {
        v.wood(p, (x - 33., -25., z), (x + 32., 26., z + 4.), LEAD);
    }
    lamp(v, p, 0., 0., 251.);
}
fn bell_frame(v: &View, p: &mut Pen, t: f32) {
    for x in [-57., 57.] {
        v.wood(p, (x - 9., -8., 0.), (x + 9., 9., 172.), COAL);
        v.line(p, (x, -36., 0.), (x, 0., 101.), 10., TAR);
        v.line(p, (x, 52., 0.), (x, 0., 109.), 9., COAL);
    }
    v.wood(p, (-88., -11., 157.), (79., 12., 176.), COAL);
    let swing = (t * 1.58).sin() * 6.;
    let rim = |j: usize, r: f32, z: f32| {
        let u = j as f32 * 0.5235988;
        (swing * (156. - z) * 0.017 + u.cos() * r, u.sin() * r, z)
    };
    v.line(p, (0., 0., 160.), (swing, 0., 63.), 9., TAR);
    for (r, a, h, b) in [
        (19., 37., 115., 85.),
        (37., 39., 85., 78.),
        (11., 19., 133., 115.),
    ] {
        for j in (6..12).chain(0..6) {
            v.face(
                p,
                [
                    rim(j, r, h),
                    rim(j + 1, r, h),
                    rim(j + 1, a, b),
                    rim(j, a, b),
                ],
                if j == 4 { LEAD } else { COAL },
                1.,
            );
        }
    }
    lamp(v, p, 0., 0., 199.);
}
fn timber_stack(v: &View, p: &mut Pen, seed: u32) {
    for (j, (y, z)) in [
        (-24., 17.),
        (9., 17.),
        (42., 17.),
        (-6., 46.),
        (25., 46.),
        (11., 74.),
    ]
    .into_iter()
    .enumerate()
    {
        if seed % 2 == 1 && j > 3 {
            break;
        }
        let x = 79. + 21. * rnd(seed + j as u32);
        let round = |a: f32, k: usize| {
            let b = k as f32 * 0.785398;
            (a, y + 17. * b.cos(), z + 17. * b.sin())
        };
        for k in 0..8 {
            v.face(
                p,
                [round(-x, k), round(x, k), round(x, k + 1), round(-x, k + 1)],
                if k % 3 == 0 { LEAD } else { COAL },
                0.85,
            );
        }
        v.face(
            p,
            std::array::from_fn::<_, 8, _>(|k| round(x, k)),
            LEAD,
            1.2,
        );
        v.line(p, (x, y - 10., z + 5.), (x, y + 3., z - 1.), 1.6, TAR);
    }
}

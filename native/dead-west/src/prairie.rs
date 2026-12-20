//! The three shelters and the last telegraph line. Locations are in boot space.
use crate::{
    dusk::{stroke, EMBER, PITCH},
    ink::*,
    plant::BOOTS,
    range::*,
};
pub const RANCH: [V; 6] = [
    V(360., 1744.),
    V(5470., -1236.),
    V(-6460., 814.),
    V(3780., 814.),
    V(360., 4914.),
    V(-3060., -3286.),
];
pub const NAMES: [&str; 6] = [
    "SUNDOWN RANCH",
    "THE NARROWS",
    "CROW HOUSE",
    "WINDROW",
    "GREY ACRES",
    "THISTLE BANK",
];
pub fn nearest(p: V) -> (usize, V) {
    RANCH
        .into_iter()
        .enumerate()
        .min_by(|a, b| (a.1 - p).len().total_cmp(&(b.1 - p).len()))
        .unwrap()
}
// A stop is optional in the yard, automatic at the porch.
pub fn pasture(p: V) -> Option<usize> {
    RANCH.into_iter().position(|a| {
        let d = p - a;
        let width = 548. + (d.1 - 180.).max(0.) * 0.46;
        d.0.abs() < width && (a != RANCH[1] || d.0 <= 456.) && (-317.0..705.0).contains(&d.1)
    })
}
pub fn gate(p: V) -> Option<usize> {
    let (i, at) = nearest(p);
    let v = p - at;
    (v.0.abs() < 82. && v.1 >= -199. && v.1 <= 181.).then_some(i)
}
pub fn compass(p: &mut Pen, f: &Fight, y: f32) {
    let pos = f.hero + BOOTS;
    let mut q = p.pose(602., y + 13., 1.31, 1.27, -0.038);
    q.wash = 0;
    q.solid(
        "-68 -54 -7 -62 28 -58 68 -63 72 59 17 65 -16 59 -69 66 Z",
        K,
    );
    q.path("-72 -62 -41 -63 -39 -60 -7 -68 23 -61 66 -67 66 -34 62 -28 67 -30 69 54 16 60 -13 56 -68 62 -66 41 -70 38 -68 20 -72 19 Z",0xffe0deda,1.7,K);
    q.solid("-6 -66 21 -60 16 58 -13 54 Z", 0xffcfccca);
    q.stroke(
        "-65 -55 -20 -59 M -56 55 -15 50 19 54 66 50 M 61 -56 62 40 M -61 -49 -63 17",
        0.7,
        G,
    );
    for i in 0..107 {
        let x = rnd(i * 19) * 119. - 58.;
        let y = rnd(i + 5) * 103. - 52.;
        q.l(x, y, x + 2., y - rnd(i + 27) * 2., 0.7, 0xffb3b1ae);
    }
    q.stroke(
        "-58 -39 -57 -53 -51 -41 -50 -54 M -55 -34 -57 -28 -53 -30 -51 -28 -55 -34",
        1.4,
        K,
    );
    // Registered contour fragments and telegraph tracks in world coordinates.
    let tile = 336.;
    for a in -4..=4 {
        for b in -4..=4 {
            let ix = (pos.0 / tile).floor() as i32 + a;
            let iy = (pos.1 / tile).floor() as i32 + b;
            let key = (ix as u32).wrapping_mul(337) ^ (iy as u32).rotate_left(7);
            let pt = (V(ix as f32, iy as f32) * tile - pos) * 0.035;
            if pt.len() > 49. || rnd(key) < 0.43 {
                continue;
            }
            let mut pencil = q.pose(pt.0, pt.1, 1., 1., rnd(key ^ 64) * 1.5 - 0.95);
            pencil.stroke(
                "-5 -2 -1 -3 4 -2 M -6 0 0 -1 5 0 M -1 1 4 2",
                0.75,
                0xffadabae,
            );
        }
    }
    line_map(&mut q, pos, 0.035, 46., 46.);
    let (_, d) = crate::trail::closest(f);
    let goal = d * 0.035;
    for i in 1..(goal.len() / 7.).min(7.) as i32 {
        let a = goal.unit() * (i as f32 * 7.);
        q.dot(a.0, a.1, 1.4, G);
    }
    crate::trail::near(pos, |a| {
        if ((35..38).contains(&a.id.2) && (f.t.ambush || f.t.horde))
            || (4..64).contains(&a.kind)
            || f.bag.opened.contains(&a.id)
        {
            return;
        }
        let v = (a.at - pos) * 0.035;
        if v.len() < 51. && v.len() > 10. {
            crate::trail::sign(
                &mut q.at(
                    v.0,
                    v.1,
                    if (35..38).contains(&a.id.2) {
                        0.41
                    } else {
                        0.26
                    },
                ),
                crate::trail::symbol(a),
            )
        }
    });
    for at in RANCH {
        let v = (at - pos) * 0.035;
        if v.len() < 56. && v.len() > 11. {
            crate::trail::sign(&mut q.at(v.0, v.1, 0.39), 4)
        }
    }
    let d = (nearest(pos).1 - pos) * 0.035;
    if d.len() >= 56. {
        let v = d.unit() * 51.;
        crate::trail::sign(&mut q.at(v.0, v.1, 0.47), 4);
        q.pose(v.0, v.1, 1., 1., d.angle())
            .solid("12 -5 23 0 12 5 Z", K);
    }
    for i in 0..3 {
        let (loc, k) = crate::basin::pin(i);
        let v = (loc - pos) * 0.035;
        if v.len() > 10. && v.len() < 52. {
            q.dot(v.0, v.1, 8., W);
            crate::trail::sign(&mut q.at(v.0, v.1, 0.33), k);
        }
    }
    let v = goal.unit() * goal.len().min(51.);
    if v.len() > 12. {
        q.ring(v.0, v.1, 11., 1.75, K)
    }
    for e in &f.foes {
        let v = (e.p - pos) * 0.035;
        if v.len() < 50. && f.revealed(e.p) && e.active() {
            let r = if e.k >= 7 { 4.6 } else { 2.75 };
            q.dot(v.0, v.1, r + 0.8, W);
            q.dot(v.0, v.1, r, K);
            if e.outlaw == 0 {
                q.dot(v.0, v.1, r * 0.45, W);
            }
        }
    }
    q.dot(0., 0., 7., W);
    q.dot(0., 0., 4.7, K);
    q.pose(0., 0., 1., 1., f.aim.angle())
        .solid("3 -4 12 0 3 4 Z", K);
}
// Wind pump, bent vanes, a chain of wire and a dry porch. The same drawing is
// seen over the grass and behind the shelter menu.
pub fn house(p: &mut Pen, id: usize, t: f32) {
    let dark = 0xff101115;
    let board = 0xff242629;
    let lead = 0xff606268;
    p.cel = 1 + (t * 6.) as u8 % 3;
    let mut mill = p.at(
        if id == 1 { -145. } else { 149. },
        -56.,
        if id == 2 { 0.78 } else { 1. },
    );
    mill.stroke("-27 3 0 -178 22 0 M -4 -143 10 -85 -17 -45 18 -17 M 12 -74 -10 -94 M 3 -162 39 -175 41 -153 14 -160",3.7,dark);
    mill.solid("24 -169 46 -179 45 -155 27 -160 Z", dark);
    let mut wheel = mill.at(0., -166., 1.);
    wheel.ring(0., 0., 39., 1.2, dark);
    for j in 0..15 {
        if (id == 2 && j % 4 == 0) || j == 3 {
            continue;
        }
        let mut r = wheel.pose(
            0.,
            0.,
            1.,
            1.,
            j as f32 * 0.41888 + t * 0.32 + 0.16 * (t * 0.87).sin(),
        );
        r.l(0., 0., 43., 0., 1.1, dark);
        r.path("18 -1 47 -5 48 6 22 3 Z", board, 1.1, dark);
        r.l(27., 0., 45., -2., 1., lead);
    }
    wheel.dot(0., 0., 5., PITCH);
    p.solid(
        "-119 -32 -117 -90 -46 -134 33 -130 117 -95 115 -32 -65 -7 Z",
        dark,
    );
    p.path(
        "-111 -35 -112 -90 -61 -135 -15 -83 -16 -14 -64 -9 Z",
        board,
        3.,
        PITCH,
    );
    for j in 0..18 {
        let x = j as f32 * 5. - 108.;
        let y = -95. - (46. - (x + 62.).abs()) * 0.75;
        p.l(x, y, x - 1., -36. + rnd(27 * j) * 9., 1.1, 0xff414248);
    }
    p.path(
        "-132 -84 -64 -154 47 -144 128 -87 -6 -76 -65 -134 Z",
        dark,
        2.,
        PITCH,
    );
    for j in 0..15 {
        let x = j as f32 * 7.2;
        stroke(
            p,
            (-61. + x, -149. + x * 0.071),
            (-4. + x * 1.06, -82. - x * 0.1),
            1.45,
            0.38,
            if j % 3 == 0 { lead } else { board },
        );
    }
    p.stroke(
        "-131 -84 -65 -151 -5 -78 128 -88 M -73 -82 -47 -81 -46 -53 -72 -53 Z",
        2.,
        0xff828487,
    );
    p.solid(
        "42 -132 42 -170 39 -170 40 -177 58 -176 59 -170 56 -169 57 -128 Z",
        PITCH,
    );
    for j in 0..6 {
        let a = (t * 0.22 + j as f32 / 6.).fract();
        let x = 48. - a * 69. + (9. * a + t).sin() * 6.;
        stroke(
            p,
            (x, -171. - a * 67.),
            (x - 14., -191. - a * 66.),
            3. * (1. - a),
            0.,
            lead,
        );
    }
    p.solid(
        "-58 -55 113 -77 140 -61 -47 -33 Z M -55 -14 139 -39 141 -29 -53 -4 Z",
        dark,
    );
    p.stroke("-51 -36 128 -59 M -49 -11 135 -36 M -45 -36 -45 -11 M -8 -40 -8 -15 M 75 -53 75 -28 M 126 -59 126 -34",3.,0xff47474b);
    for (i, (x, y)) in [(-60., -68.), (-91., -43.), (60., -38.), (94., -43.)]
        .into_iter()
        .enumerate()
    {
        let mut w = p.at(x, y, if i == 0 { 1. } else { 0.74 });
        w.path(
            "-9 -11 9 -12 9 11 -9 12 Z",
            if id == i { 0xff443f38 } else { EMBER },
            2.4,
            dark,
        );
        w.stroke("-10 0 11 0 M 0 -12 0 11", 2.1, dark);
    }
    p.path("12 -19 12 -41 36 -44 36 -21 Z", EMBER, 2., PITCH);
    p.solid("13 -40 29 -35 29 -14 12 -18 Z", dark);
    p.solid("33 -22 37 -21 68 0 27 -8 Z", 0xffda995d);
    for d in [-1., 1.] {
        for j in 0..5 {
            let x = d * (61. + j as f32 * 39.);
            let y = 9. - j as f32 * 3.;
            p.l(x, y, x + d * (rnd(j * 21) * 6.), y - 31., 5., PITCH);
            if j != 4 {
                for h in [-21., -10.] {
                    p.l(x, y + h, x + 39. * d, y + h - 3., 3.2, PITCH)
                }
            }
            for k in 0..8 {
                let a = x + 17. * rnd(j * 8 + k);
                stroke(
                    p,
                    (a, y + 4.),
                    (a + 7., y - rnd(37 * k + j) * 18.),
                    1.9,
                    0.,
                    dark,
                );
            }
        }
    }
    for j in 0..22 {
        let x = rnd(j * 17) * 205. - 100.;
        let y = rnd(j * 27) * 14. - 10.;
        p.l(x, y, x + 31., y - 4., 1.6, board)
    }
}
pub fn horizon(p: &mut Pen, id: usize, t: f32) {
    p.wash = 0;
    p.dot(335., 480., 204., 0xffc9c7bb);
    for layer in 0..3 {
        for j in 0..165 {
            let x = j as f32 * 4.5;
            let y = 515.
                + layer as f32 * 51.
                + 38. * (x * 0.012 + layer as f32 * 4.).sin()
                + rnd(j * 91) * 8.;
            let color = [0xff87888a, 0xff54575a, 0xff2f3136][layer];
            p.l(x, y, x, 679., 5.4, color);
            if j % 11 == 0 {
                p.l(x, y, x - 1., y - 19., 1.5, color)
            }
        }
    }
    p.solid("0 678 720 676 720 782 0 782 Z", PITCH);
    house(&mut p.at(360., 712., 1.46), id, t);
    for j in 0..144 {
        let x = rnd(j * 17) * 720.;
        let y = 675. + rnd(j * 34) * 44.;
        stroke(
            p,
            (x, y),
            (
                x + 8. + (t + x).sin() * 5.,
                y - 12. - rnd(75 * j) * 53. * ((x - 360.).abs() / 360.),
            ),
            2.6,
            0.,
            PITCH,
        )
    }
    p.wash = 4;
}
// Same coordinates drive ties, both maps and the mine approaches. Both
// branches turn out of a level platform and meet the mouths vertically.
fn railway(mut section: impl FnMut(V, V, usize)) {
    use crate::basin::SITES;
    let middle = START + SITES[6].1;
    // A branch from the west shaft to the junction, wreck, and two platforms.
    let junction = START + SITES[10].1 + V(0., 242.);
    let line = [
        START + SITES[0].1 + V(29., 354.),
        START + V(-669., -1450.),
        junction,
        START + SITES[11].1 + V(-670., -145.),
        START + SITES[11].1 + V(610., -92.),
        START + SITES[12].1 + V(0., 75.),
    ];
    for route in [
        &line[..],
        &[
            junction,
            junction + V(-460., -600.),
            START + SITES[18].1 + V(-542., 135.),
            START + SITES[18].1 + V(310., 111.),
        ][..],
    ] {
        for edge in route.windows(2) {
            let count = ((edge[1] - edge[0]).len() / 62.).ceil() as usize;
            let step = (edge[1] - edge[0]) * (1. / count as f32);
            for k in 1..=count {
                section(
                    edge[0] + step * ((k - 1) as f32),
                    edge[0] + step * k as f32,
                    k,
                );
            }
        }
    }
    for idx in 0..2 {
        let s = if idx == 0 { -1. } else { 1. };
        let end = START + SITES[idx].1 + V(29., 354.);
        let c = middle + V(s * (end - middle).0.abs() * 0.72, 0.);
        let d = end + V(12., 181.);
        let mut prev = middle;
        for k in 1..=32 {
            let u = k as f32 / 32.;
            let t = 1. - u;
            let next =
                middle * (t * t * t) + c * (3. * u * t * t) + d * (3. * u * u * t) + end * (u * u * u);
            section(prev, next, k);
            prev = next;
        }
    }
}
pub fn line_map(p: &mut Pen, pos: V, scale: f32, w: f32, h: f32) {
    railway(|a, b, k| {
        let r = (a - pos) * scale;
        let t = (b - pos) * scale;
        if r.0.abs() > w || r.1.abs() > h || t.0.abs() > w || t.1.abs() > h {
            return;
        }
        let m = (t - r).unit().normal() * if scale < 0.05 { 1.55 } else { 3.4 };
        if k % 3 == 1 {
            p.l(r.0 - m.0, r.1 - m.1, r.0 + m.0, r.1 + m.1, 1.3, G)
        }
        p.l(r.0, r.1, t.0, t.1, 1.5, G)
    })
}
pub fn rail(p: &mut Pen, f: &Fight) {
    // Sleepers at equal arc lengths even at the two tight bends.
    let mut left = 0f32;
    railway(|a, b, k| {
        if k == 1 {
            left = 18.;
        }
        if !a.on_screen(f.camera, 180.) {
            left = (left - (b - a).len()).rem_euclid(37.);
            return;
        }
        let stride = b - a;
        let t = stride.unit();
        let n = t.normal();
        while left < stride.len() {
            let mid = a + t * left;
            let l = mid - n * (44. + rnd(k as u32) * 6.);
            let r = mid + n * 47.;
            p.l(l.0, l.1 + 4., r.0, r.1 + 4., 12., 0xff3b3a3c);
            p.l(l.0, l.1, r.0, r.1, 10., 0xff656467);
            p.l(l.0, l.1 - 4., r.0, r.1 - 4., 1.25, 0xffaba8ab);
            left += 37.;
        }
        left -= stride.len();
    });
    let mut last = ZERO;
    railway(|a, b, k| {
        let n = (b - a).unit().normal() * 31.;
        if !a.on_screen(f.camera, 180.) {
            last = n;
            return;
        }
        if k == 1 {
            last = n;
        }
        for s in [-1., 1.] {
            let x = a + last * s;
            let y = b + n * s;
            p.l(x.0, x.1 + 2., y.0, y.1 + 2., 7., K);
            p.l(x.0, x.1 - 1., y.0, y.1 - 1., 2.3, 0xff9e9da2);
        }
        last = n
    });
}
pub fn farmland(i: i32, j: i32) -> bool {
    (i, j) == (0, 1)
        || RANCH[1..].iter().any(|&v| {
            let d = v - START;
            (i, j) == ((d.0 / 1710.).round() as i32, (d.1 / 2050.).round() as i32)
        })
}

//! Fixtures in local timber space. Wheels, verandas, siding, rafters and
//! telegraph boards all project through the district's common ink camera.
use super::*;
use std::f32::consts::TAU;
const ASH: u32 = 0xff77757a;
fn plaque(v: &View, p: &mut Pen, text: &str, z: f32, y: f32) {
    v.wood(p, (-143., y - 14., z - 30.), (143., y, z + 30.), TAR);
    for h in [-23., 24.] {
        v.line(p, (-137., y, z + h), (139., y, z + h), 1.6, ASH)
    }
    let (x, b) = v.pt((0., y, z));
    let mut q = p.pose(x, b, 1., 1., v.turn * 0.41);
    q.word(0., 0., 31., 249., text, LIME);
}
fn housefront(v: &View, p: &mut Pen, station: bool, seed: u32) {
    let width = if station { 212. } else { 168. };
    v.wood(p, (-width, -205., 0.), (width, 5., 24.), COAL);
    for j in 0..6 {
        let b = 5. - j as f32 * 9.;
        v.line(p, (-width, b, 24.), (width, b, 24.), 2., TAR)
    }
    v.wood(p, (-width, -213., 21.), (width, -66., 204.), COAL);
    for j in 0..21 {
        let x = width * (j as f32 / 10. - 1.);
        v.line(p, (x, -66., 23.), (x, -66., 202.), 2.7, TAR);
        let z = rnd(j + seed) * 85. + 28.;
        v.line(p, (x + 4., -66., z), (x + 5., -66., z + 63.), 1.1, LEAD);
    }
    for x in [-99., 102.] {
        v.wood(p, (x - 36., -69., 63.), (x + 36., -59., 153.), TAR);
        for dx in [-30., 4.] {
            for z in [70., 112.] {
                v.face(
                    p,
                    [
                        (x + dx, -57., z),
                        (x + dx + 26., -57., z),
                        (x + dx + 26., -57., z + 35.),
                        (x + dx, -57., z + 35.),
                    ],
                    if station && dx > 0. { LEAD } else { LIME },
                    2.,
                );
            }
        }
        v.line(p, (x - 40., -50., 64.), (x + 42., -50., 64.), 6., TAR);
        v.line(p, (x - 32., -56., 99.), (x + 38., -51., 81.), 9., COAL);
    }
    v.wood(p, (-42., -72., 24.), (42., -49., 151.), TAR);
    for side in [-1., 1.] {
        for n in 0..6 {
            let z = 57. + n as f32 * 10.;
            v.line(
                p,
                (side * 41., -44., z),
                (side * 5., -32., z + 3.),
                8.,
                LEAD,
            );
        }
        v.wood(
            p,
            (side * 152. - 6., -12., 24.),
            (side * 152. + 6., 1., 169.),
            TAR,
        );
        v.line(
            p,
            (side * 152., -7., 109.),
            (side * 92., -7., 164.),
            7.,
            TAR,
        );
        lamp(v, p, side * 151., 0., 115.);
    }
    let e = width + 12.;
    v.face(
        p,
        [
            (-e, -87., 197.),
            (e, -87., 197.),
            (e, 19., 158.),
            (-e, 19., 158.),
        ],
        LEAD,
        4.,
    );
    for j in 0..18 {
        let a = e * (j as f32 / 9. - 1.);
        v.line(p, (a, -87., 197.), (a, 19., 158.), 2., COAL);
    }
    v.line(p, (-e, 19., 156.), (e, 19., 156.), 10., TAR);
    if station {
        v.face(
            p,
            [
                (-e, -217., 253.),
                (e, -217., 253.),
                (e, -77., 191.),
                (-e, -77., 191.),
            ],
            COAL,
            5.,
        );
        for j in 0..15 {
            let x = e * (j as f32 / 7.5 - 1.);
            v.line(p, (x, -217., 253.), (x, -80., 193.), 1.7, LEAD);
        }
        plaque(
            v,
            p,
            if seed == 12 * 71 {
                "ASH  STATION"
            } else {
                "NORTH  DEPOT"
            },
            223.,
            -64.,
        );
        let c = v.pt((0., -115., 296.));
        p.dot(c.0, c.1, 37., TAR);
        p.dot(c.0, c.1, 29., LIME);
        p.l(c.0, c.1, c.0 + 19., c.1 - 5., 3., TAR);
        p.l(c.0, c.1, c.0 - 10., c.1 - 21., 3., TAR);
    } else {
        v.wood(p, (-e, -223., 198.), (e, -73., 209.), TAR);
        for j in 0..23 {
            let x = j as f32 * 14. - 161.;
            let z = 289. + (1. - x.abs() / 165.) * 30. + 3. * rnd(seed + j);
            v.wood(p, (x, -87., 198.), (x + 14., -71., z), COAL);
        }
        plaque(
            v,
            p,
            if seed == 10 * 71 {
                "LAST DROP"
            } else {
                "DRY WELL"
            },
            250.,
            -63.,
        );
    }
}
fn wheel(v: &View, p: &mut Pen, x: f32, y: f32, r: f32) {
    let rim = |u: f32, h: f32, r: f32| (x + r * u.cos(), y + h, r + 2. + r * u.sin());
    for n in 0..20 {
        let a = n as f32 * TAU / 20.;
        let b = a + TAU / 20.;
        v.face(
            p,
            [
                rim(a, -14., r),
                rim(b, -14., r),
                rim(b, 0., r),
                rim(a, 0., r),
            ],
            COAL,
            1.,
        );
        v.line(p, rim(a, 0., r), rim(b, 0., r), 7., TAR);
        if n % 2 == 0 {
            v.line(p, rim(a, 0., r), (x, y, r + 2.), 4., TAR);
        }
    }
    let c = v.pt((x, y, r + 2.));
    p.dot(c.0, c.1, 9., LEAD);
    p.ring(c.0, c.1, 9., 3., TAR)
}
fn wreck(v: &View, p: &mut Pen, engine: bool, seed: u32, t: f32) {
    let width = if engine { 192. } else { 148. };
    v.wood(p, (-width, -124., 43.), (width, -9., 68.), TAR);
    if engine {
        // Torn cab. Leave the window open so ash drifts through.
        v.wood(p, (-185., -124., 68.), (-75., -17., 127.), COAL);
        for x in [-178., -87.] {
            for y in [-124., -22.] {
                v.wood(p, (x, y, 120.), (x + 11., y + 9., 205.), TAR);
            }
        }
        v.wood(p, (-199., -134., 202.), (-61., -5., 217.), COAL);
        let (x, y) = v.pt((-133., -15., 97.));
        p.word(x, y, 31., 57., "09", LIME);
        let flank = |x: f32, a: f32| (x, -69. + a.cos() * 54., 119. + a.sin() * 53.);
        for n in 0..18 {
            let a = n as f32 * TAU / 18.;
            let b = a + TAU / 18.;
            let col = match n {
                1..=3 => LEAD,
                4..=5 => ASH,
                _ => COAL,
            };
            if n < 6 || n > 13 {
                v.face(
                    p,
                    [
                        flank(-72., a),
                        flank(161., a),
                        flank(161., b),
                        flank(-72., b),
                    ],
                    col,
                    1.4,
                );
                for x in [-45., 41., 130.] {
                    v.line(p, flank(x, a), flank(x, b), 7., TAR);
                }
            }
            v.face(
                p,
                [(161., -69., 119.), flank(161., a), flank(161., b)],
                TAR,
                0.,
            );
        }
        for (x, h) in [(-19., 202.), (95., 248.)] {
            v.wood(p, (x - 16., -85., 166.), (x + 16., -51., h), COAL);
            v.wood(p, (x - 27., -94., h - 13.), (x + 24., -45., h), TAR);
        }
        for n in 0..7 {
            let u = (t * 0.21 + n as f32 / 7.).fract();
            let (x, y) = v.pt((95. + u * 85. + (u * 8.).sin() * 18., -64., 251. + u * 214.));
            let mut q = p.at(x, y, 0.44 + u);
            q.l(-13., 1., 12., -18., 3. * (1. - u), ASH);
        }
        for n in 0..8 {
            let y = -109. + n as f32 * 14.;
            v.line(p, (172., y, 82.), (227., y, 16.), 7., TAR);
        }
        for x in [-138., -52., 34., 117.] {
            wheel(v, p, x, 0., 38.)
        }
        v.line(p, (-130., 6., 46.), (116., 6., 30.), 8., ASH);
        lamp(v, p, 164., -61., 134.);
    } else {
        v.wood(p, (-144., -121., 68.), (142., -115., 175.), COAL);
        for j in 0..23 {
            let x = j as f32 * 12.7 - 144.;
            if j > 8 && j < 15 {
                continue;
            }
            let z = 179.
                - if j > 4 && j < 18 {
                    rnd(seed + j) * 58.
                } else {
                    0.
                };
            v.wood(
                p,
                (x, -20., 65.),
                (x + 12., -10., z),
                if j % 4 == 0 { LEAD } else { COAL },
            );
        }
        v.face(
            p,
            [
                (-154., -134., 190.),
                (-35., -120., 191.),
                (-60., -3., 169.),
                (-159., -3., 179.),
            ],
            LEAD,
            4.,
        );
        v.line(p, (-132., 1., 165.), (-8., 25., 68.), 11., TAR);
        v.line(p, (21., 5., 63.), (143., 5., 179.), 12., TAR);
        for x in [-118., -67., 73., 124.] {
            wheel(v, p, x, 0., 22.)
        }
    }
}
fn ruin(v: &View, p: &mut Pen, seed: u32) {
    for j in 0..24 {
        let x = j as f32 * 13. - 154.;
        let h = 135. + 43. * rnd(seed + j) - if (7..=13).contains(&j) { 98. } else { 0. };
        v.wood(
            p,
            (x, -182., 0.),
            (x + 12., -168., h),
            if j % 4 == 0 { LEAD } else { COAL },
        );
    }
    v.wood(p, (79., -182., 0.), (118., -143., 242.), TAR);
    for j in 0..13 {
        let h = 228. - j as f32 * 16.;
        v.line(p, (79., -141., h), (118., -141., h), 1., LEAD);
    }
    for side in [-1., 1.] {
        let x = side * 151.;
        for j in 0..13 {
            let y = -163. + j as f32 * 13.;
            let z = (135. - j as f32 * 8.) * (0.3 + rnd(seed + j * 5));
            v.wood(p, (x - 6., y, 0.), (x + 6., y + 11., z), COAL);
        }
        v.line(p, (x, -176., 151.), (x, -5., 80.), 11., TAR);
        v.line(p, (x, -174., 144.), (side * 37., -167., 206.), 12., TAR);
        v.line(p, (x, -11., 74.), (x * 0.6, -100., 0.), 8., COAL);
    }
    v.face(
        p,
        [
            (-165., -187., 144.),
            (-69., -184., 203.),
            (-110., -48., 138.),
            (-160., -9., 90.),
        ],
        LEAD,
        4.,
    );
    for j in 0..7 {
        let x = -158. + j as f32 * 12.;
        v.line(
            p,
            (x, -185., 150. + (x + 158.) * 0.6),
            (x * 0.7 - 47., -19. - j as f32 * 4., 90. + j as f32 * 8.),
            2.,
            COAL,
        );
    }
}
pub(super) fn paint(v: &View, p: &mut Pen, k: u8, seed: u32, t: f32) {
    match k {
        15 | 18 => housefront(v, p, k == 18, seed),
        16 | 17 => wreck(v, p, k == 16, seed, t),
        _ => ruin(v, p, seed),
    }
}

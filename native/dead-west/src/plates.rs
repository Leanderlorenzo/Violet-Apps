//! Offline concept prints and marker comparison. This module only exists
//! in the local proof renderer. Nothing here registers game equipment.
use crate::arsenal::draw_piece;
use crate::{ink::*, pulse};
use std::{fs, io::Write};
use violet::Canvas;

const R: u32 = 0xff333333;
const D: u32 = 0xff242424;
const P: u32 = 0xffe1e1e1;
const B: u32 = 0xfffafafa;
const M: u32 = 0xffa3a3a3;
const T: u32 = 0xff606060;
const NAMES: [&str; 20] = [
    "PALE RIDER",
    "UNDERTAKER",
    "HALF MOON",
    "SNAKE EYES",
    "SUNDOWN",
    "CHURCH BELL",
    "LONGHORN",
    "WIDOWMAKER",
    "IRON HORSE",
    "HAILSTORM",
    "HORNET",
    "MILLSTONE",
    "LAST RITES",
    "FERRYMAN",
    "LAMPLIGHTER",
    "BLACKTHORN",
    "NIGHTJAR",
    "JACKAL",
    "WITNESS",
    "RED SUN",
];
fn bytes(c: &Canvas) -> &[u8] {
    unsafe { std::slice::from_raw_parts(c.px.as_ptr().cast::<u8>(), c.w * c.h * 4) }
}
fn sheet(w: usize, h: usize) -> Canvas {
    let mut c = Canvas::new(w, h);
    for (i, t) in c.px.iter_mut().enumerate() {
        let s = noise(i as u32);
        *t = if s % 1200 == 1 {
            0xffb3aba0
        } else {
            P - 0x070707 + 0x010101 * (s >> 28)
        };
    }
    c
}
fn crescent(p: &mut Pen) {
    p.dot(0., 0., 39., R);
    p.solid(
        "-15 -36 Q -39 -2 -6 20 Q 17 34 38 4 Q 33 37 1 41 Q -35 42 -40 5 Q -44 -22 -15 -36 Z",
        K,
    );
    p.star(8., -7., 20., 4, 0.22, 0., B, 0.);
    p.stroke("-37 16 Q -24 42 6 42 M 11 39 24 33", 1.6, K);
}
fn line(p: &mut Pen, x: f32, y: f32, l: f32, w: f32, c: u32) {
    p.quad((x, y + 1.), (x + 0.58 * l, y - 2.), (x + l, y), w, c);
    p.l(x + 0.06 * l, y + 3., x + 0.76 * l, y - 0.7, w * 0.4, c);
}
fn tag(p: &mut Pen, id: usize, x: f32, y: f32, s: f32) {
    let mut q = p.at(x, y, s);
    q.solid(
        "-35 -25 -8 -22 28 -24 24 -19 34 -20 30 14 36 19 -19 23 -34 19 -28 16 Z",
        R,
    );
    q.stroke("-35 19 -40 -14 M 35 -11 37 14 M -26 25 18 22", 1.6, R);
    q.word(0., -1., 28., 41., &format!("{:02}", id + 1), B);
}
fn cell(p: &mut Pen, id: usize) {
    tag(p, id, -154., 142., 0.96);
    p.text(41., 141., 39., 282., NAMES[id], K, 0., 1.88);
    // A second, relieved edge gives the dark shapes the tooth of worn type.
    let tilt = [
        -0.12, -0.16, -0.09, 0., -0.16, -0.13, -0.16, -0.2, -0.11, -0.08, -0.1, -0.13, -0.17, -0.16,
        -0.14, -0.07, -0.1, -0.11, -0.06, -0.07,
    ][id];
    let mut q = p.pose(0., -8., 2.19, 2.19, tilt);
    draw_piece(&mut q, id);
}
fn distress(c: &mut Canvas) {
    let w = c.w;
    // Break the edges slightly in paper space. This pass affects print
    // proofs only. In-game outlines are evaluated at their own size.
    for px in c.px.iter_mut() {
        let l = ((*px >> 8) & 255) * 2 + ((*px >> 16) & 255) + (*px & 255);
        *px = 0xff000000 + (l >> 2) * 0x10101;
    }
    let pixels = c.px.to_vec();
    let q = if w == 1280 { 2.67 } else { 1. };
    for y in 4..c.h - 4 {
        let a = y as f32 / q;
        let dx = (a * 0.127).sin() * 0.33 + (a * 0.48).sin() * 0.20;
        for x in 4..w - 4 {
            let i = y * w + x;
            let b = x as f32 / q;
            let dy = (b * 0.159).sin() * 0.3 + (b * 0.41).sin() * 0.22;
            let u = (q * (dx + 0.58 * (rnd(i as u32) - 0.5))).round() as isize;
            let v = (q * (dy + 0.50 * (rnd(i as u32 + 781) - 0.5))).round() as isize;
            c.px[i] = pixels[(i as isize + u + v * w as isize) as usize];
        }
    }
    for j in 1..c.h - 1 {
        for i in j * w + 1..j * w + w - 1 {
            let s = noise(i as u32);
            let k = c.px[i];
            if k & 255 < 155 && (k >> 16) & 255 < 180 {
                let lift = if (s & 511) == 0 {
                    66
                } else if (s & 31) == 0 {
                    23
                } else {
                    s >> 29
                };
                c.px[i] += lift * 0x010101;
                if (s >> 28) < 3 && c.px[i + 1] & 255 > 180 {
                    c.px[i + 1] = M;
                }
            }
        }
    }
}
pub fn draw() {
    if std::env::var_os("BLEEDS").is_some() {
        return contacts();
    }
    shelf();
    let mut labels = Canvas::new(1000, 900);
    labels.px.fill(0xffffffff);
    let mut pen = Pen::new(&mut labels);
    pen.script = true;
    crescent(&mut pen.at(64., 58., 1.1));
    pen.text(140., 56., 77., 850., "HIGH MOON   /   ARMORY", K, -1., 1.8);
    pen.left(24., 161., 43., 958., "TAP TO PICK   /   LENS FOR DETAIL", K);
    for (i, s) in [
        "COPY PICKS",
        "COPIED",
        "YOUR PICKS",
        "CHOOSE A STUDY",
        "CLEAR",
        "SAVE PICKS",
    ]
    .iter()
    .enumerate()
    {
        pen.word(250., 250. + i as f32 * 100., 59., 456., s, K);
    }
    for n in 0..20 {
        pen.word(
            565. + (n % 4) as f32 * 120.,
            260. + (n / 4) as f32 * 100.,
            66.,
            103.,
            &format!("{:02}", n + 1),
            K,
        );
    }
    fs::write("labels.raw", bytes(&labels)).unwrap();
    let mut c = sheet(2000, 2100);
    let mut p = Pen::new(&mut c);
    p.script = true;
    crescent(&mut p.at(120., 102., 1.28));
    p.text(213., 98., 86., 570., "HIGH MOON", K, -1., 2.2);
    p.text(
        1920.,
        97.,
        59.,
        1150.,
        "ARMORY   /   TWENTY STUDIES",
        K,
        1.,
        1.5,
    );
    line(&mut p, 72., 189., 1856., 4., K);
    for n in 0..20 {
        let x = 280. + (n % 4) as f32 * 480.;
        let y = 341. + (n / 4) as f32 * 366.;
        cell(&mut p.at(x, y, 1.), n);
        if n % 4 == 0 && n < 16 {
            line(&mut p, 70., y + 202., 1860., 1.3, M);
        }
        let mut d = sheet(1280, 960);
        let mut a = Pen::new(&mut d);
        a.script = true;
        cell(&mut a.at(640., 415., 2.67), n);
        distress(&mut d);
        fs::write(format!("study{:02}.raw", n + 1), bytes(&d)).unwrap();
    }
    line(&mut p, 72., 2013., 1856., 3., K);
    p.left(80., 2056., 28., 980., "FIELD NOTES   /   PERCH COUNTY", T);
    p.text(
        1920.,
        2056.,
        28.,
        760.,
        "CONCEPT ART   /   01 TO 20",
        R,
        1.,
        1.4,
    );
    distress(&mut c);
    fs::write("armory.raw", bytes(&c)).unwrap();
}
fn contacts() {
    let mut c = sheet(1000, 1380);
    let mut p = Pen::new(&mut c);
    p.script = true;
    crescent(&mut p.at(83., 73., 0.82));
    p.left(152., 70., 49., 800., "HIGH MOON   /   RED INK", K);
    line(&mut p, 53., 130., 897., 3., K);
    for (x, s) in [(143., "FLOW"), (437., "NORMAL"), (782., "CRITICAL")] {
        p.word(x, 183., 31., 220., s, R)
    }
    for n in 0..5 {
        let y = 324. + n as f32 * 221.;
        p.word(145., y, 44., 206., pulse::MARKERS[n + 6], K);
        line(&mut p, 51., y + 112., 898., 1.3, M);
    }
    let paper = c.px.to_vec();
    let mut out = std::io::stdout().lock();
    for i in 0..300 {
        c.px.copy_from_slice(&paper);
        let mut p = Pen::new(&mut c);
        p.script = true;
        let slow = i >= 120;
        let frame = if slow { (i - 120) % 90 } else { i % 30 };
        let age = frame as f32 / if slow { 120. } else { 30. };
        p.word(
            500.,
            1352.,
            25.,
            912.,
            if slow { "QUARTER SPEED" } else { "LIVE SPEED" },
            T,
        );
        for n in 0..5 {
            for cr in [false, true] {
                let mut q = p.at(if cr { 790. } else { 448. }, 324. + n as f32 * 221., 1.48);
                let salt = if slow { 3214 + i / 90 } else { 312 + i / 30 };
                let z = crate::range::Fx {
                    a: crate::range::Art::Spray(false, cr, crate::range::InkLoad::Creature),
                    p: crate::range::ZERO,
                    d: crate::range::V(1., -0.18),
                    time: age,
                    life: 0.53,
                    salt,
                };
                let mut q = q.at(-19., 0., 0.80);
                pulse::spill(&mut q, &z, false, cr, 2, 6 + n);
            }
        }
        if i == 133 {
            fs::write("red.raw", bytes(&c)).unwrap()
        }
        out.write_all(bytes(&c)).unwrap();
    }
}

// Repeat the same simulated encounter so only the fluid changes.
// Playback uses two 120 Hz ticks per 30 fps frame.
pub fn wet_reel() {
    use crate::{action, book::*, range::*, rig, sound::Music, stride};
    let mut page = sheet(1080, 960);
    let mut pen = Pen::new(&mut page);
    pen.script = true;
    line(&mut pen, 44., 116., 992., 2.4, K);
    line(&mut pen, 44., 856., 992., 2.4, K);
    pen.left(54., 906., 31., 676., "DESERT EAGLE   /   HALF SPEED", K);
    pen.text(1024., 906., 31., 222., "HIGH MOON", G, 1., 1.45);
    for n in 0..121 {
        let x = 44. + rnd(160 + n) * 992.;
        let y = 168. + rnd(451 + n) * 651.;
        let d = rnd(88 + n) * 8.;
        let mut q = pen.pose(x, y, 1., 1., -0.17);
        q.l(0., 0., d, 0., 1.18, M);
        if n % 9 == 1 {
            q.ink("-5 -7 0 0 1 -5 M 3 1 8 -5 M -7 3 4 2", 1.3);
        }
    }
    let paper = page.px.to_vec();
    let mut out = std::io::stdout().lock();
    let mut sound = std::io::BufWriter::new(std::fs::File::create("ink.s16").unwrap());
    for n in 0..6 {
        let mut save = Save::default();
        save.buy(19);
        let mut f = Fight::new(save.fresh(1008));
        let mut music = Music::new();
        f.foes.clear();
        f.next = 300.;
        f.cool = 0.17;
        f.muzzle = 9;
        f.style = 2;
        f.print.dye = 2;
        f.marker = if n == 0 { 0 } else { n + 5 };
        f.spawn(2);
        let e = &mut f.foes[0];
        e.born = 0.;
        e.p = START + V(309., -9.);
        e.dir = V(-1., 0.);
        e.wait = 20.;
        e.breed = Breed::Common;
        e.max = 142.;
        e.hp = e.max;
        for frame in 0..120 {
            f.update(ZERO);
            f.update(ZERO);
            for cue in f.cues.drain(..) {
                music.cue(cue)
            }
            let mut buf = [0i16; 3200];
            music.render(&mut buf, 2);
            sound
                .write_all(unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), 6400) })
                .unwrap();
            page.px.copy_from_slice(&paper);
            let mut p = Pen::new(&mut page);
            p.script = true;
            p.left(
                52.,
                64.,
                53.,
                572.,
                if n == 0 {
                    "ORIGINAL   /   FAN"
                } else {
                    pulse::MARKERS[f.marker as usize]
                },
                K,
            );
            p.text(
                1026.,
                63.,
                30.,
                380.,
                if n == 0 { "REFERENCE" } else { "WET INK" },
                K,
                1.,
                1.5,
            );
            let mut q = p.at(224. - START.0 * 1.53, 416. - START.1 * 1.53, 1.53);
            for s in &f.stains {
                s.paint(&mut q, 2);
            }
            for fall in &f.falls {
                fall.paint(&mut q, f.style, ZERO);
            }
            crate::boots::cast(&mut q, &f, 1.);
            action::hero(&mut q, &f);
            for e in &f.foes {
                let b = rig::live(e, f.time);
                let origin = stride::foot_origin(e);
                let mesh = rig::skin(&b, ZERO);
                mesh.shadow(&mut q.at(origin.0, origin.1, e.scale()), b.id, 0.);
                action::foe(&mut q, e, &b, &mesh, f.style);
            }
            pulse::flight(&mut q, &f);
            for fx in &f.fx {
                action::effect(&mut q, fx, f.marker, 2);
            }
            for px in page.px.iter_mut() {
                if !pulse::pigment(*px) && !crate::carmine::wash(*px) {
                    let grey = ((*px >> 8) & 255) * 2 + (*px & 255) + ((*px >> 16) & 255);
                    *px = 0xff000000 + (grey >> 2) * 0x10101;
                }
            }
            if n == 1 && matches!(frame, 7 | 13 | 25 | 30 | 60 | 92 | 114) {
                fs::write(format!("still-{frame}.raw"), bytes(&page)).unwrap();
            }
            out.write_all(bytes(&page)).unwrap();
        }
        eprintln!(
            "flow {n}, {} shots, {} standing, {} falls",
            f.fired,
            f.foes.len(),
            f.falls.len()
        );
    }
}

// The three western silhouettes are catalogue enlargements of familiar
// pieces. The other thirteen share their pen strokes with the live Armory.
fn western(p: &mut Pen, id: usize) {
    p.shape(
        "-90 -8 -41 -10 -26 -6 -33 4 -47 9 -51 6 Q -65 12 -90 25 Z",
        T,
        2.6,
    );
    p.solid(
        "-91 -9 -85 -8 -83 22 -91 26 Z M -81 15 Q -62 -1 -38 -2 -64 11 Z",
        K,
    );
    p.stroke(
        "-81 -4 Q -58 -6 -49 -4 M -80 2 Q -70 -1 -66 -1 M -83 11 -67 6",
        1.,
        P,
    );
    p.ink(
        "-36 0 Q -40 13 -24 12 -10 11 -9 3 M -28 3 Q -29 6 -25 8",
        2.1,
    );
    match id {
        1 => {
            p.shape(
                "-43 -6 -29 -17 90 -18 93 -13 92 -3 -1 -1 -10 6 -34 3 Z",
                D,
                2.,
            );
            p.shape("-39 -8 -30 -16 -4 -14 -5 -2 -13 4 -32 3 Z", M, 1.7);
            p.ink(
                "-30 -10 -26 -22 -32 -26 M -19 -13 -14 -21 -19 -25 M 84 -16 86 -20",
                2.4,
            );
            p.stroke(
                "2 -14 89 -15 M -4 -10 89 -11 M 37 -6 85 -7 M 90 -16 89 -5",
                1.2,
                B,
            );
            p.shape("-4 -7 46 -7 Q 44 4 4 3 -5 2 Z", T, 1.6);
            for j in 0..10 {
                let x = 3. + j as f32 * 3.4;
                p.l(x, -5., x - 2., 0., 0.8, P);
            }
            p.ink(
                "-33 -7 -29 -3 M -23 -8 Q -20 -5 -15 -9 M -12 4 -17 10",
                1.25,
            );
        }
        9 => {
            p.ink("-44 3 C -65 32 -18 26 -11 8 M -46 9 Q -57 26 -21 16", 2.8);
            p.shape(
                "-45 -9 -32 -13 92 -14 93 -8 81 -8 80 -4 11 -2 3 4 -32 4 Z",
                D,
                2.,
            );
            p.stroke(
                "-33 -9 89 -11 M 49 -6 78 -6 M -30 1 -11 0 M -28 -5 -15 -6",
                1.1,
                B,
            );
            p.shape("2 -8 55 -10 54 -3 4 1 Z", T, 1.7);
            p.ink(
                "-33 -11 -39 -19 -45 -18 M 84 -14 85 -18 M 14 -13 10 -17",
                2.75,
            );
            p.stroke(
                "7 -5 48 -6 M 10 -2 33 -4 M -5 -11 -6 2 M 48 -12 47 -4 M 51 -12 50 -4",
                1.,
                B,
            );
        }
        _ => {
            p.shape(
                "-45 -9 -35 -15 5 -14 10 -10 95 -12 95 -7 43 -6 41 -3 -7 -1 -10 4 -34 4 Z",
                D,
                2.2,
            );
            p.ink(
                "-28 -14 -33 -23 -40 -26 M 86 -12 88 -18 M -7 -12 -6 -24 M -12 -24 -3 -24",
                2.5,
            );
            p.shape("-32 -13 -10 -14 -9 1 -32 1 Z", M, 1.25);
            p.stroke("-25 2 Q 2 14 11 1 M -28 4 Q -5 16 9 4", 2., K);
            p.stroke("13 -8 89 -10 M -37 -11 -35 1 M -14 -4 35 -6", 1.2, B);
            p.ink("-26 -10 -18 -10 M -21 -8 -16 -5", 1.3);
        }
    }
    for (x, y) in [(-47., -3.), (-15., -3.)] {
        p.dot(x, y, 2.4, K);
        p.dot(x - 0.3, y, 1., B);
    }
}
fn shelf() {
    let mut c = sheet(2000, 1720);
    let mut p = Pen::new(&mut c);
    p.script = true;
    crescent(&mut p.at(120., 102., 1.28));
    p.text(213., 98., 86., 570., "HIGH MOON", K, -1., 2.2);
    p.text(
        1920.,
        97.,
        57.,
        1040.,
        "PERCH COUNTY   /   ARMORY",
        K,
        1.,
        1.5,
    );
    line(&mut p, 72., 189., 1856., 4., K);
    for (n, id) in [
        19usize, 20, 21, 22, 23, 1, 9, 3, 24, 25, 26, 27, 28, 29, 30, 31,
    ]
    .into_iter()
    .enumerate()
    {
        let x = 280. + (n % 4) as f32 * 480.;
        let y = 345. + (n / 4) as f32 * 356.;
        let tilt = if id == 25 {
            -0.08
        } else if id == 23 {
            -0.10
        } else {
            -0.16
        };
        let size = if id == 19 { 2.07 } else { 2.17 };
        let mut q = p.pose(x, y - if id == 19 { 21. } else { 9. }, size, size, tilt);
        if id >= 24 {
            draw_piece(&mut q, crate::arsenal::SPECIAL[id - 24])
        } else if id >= 19 {
            crate::arsenal::plain(&mut q, id)
        } else {
            western(&mut q, id)
        }
        p.word(x, y + 132., 36., 409., crate::book::GUNS[id].name, K);
        if n % 4 == 0 && n < 12 {
            line(
                &mut p,
                73.,
                y + 194.,
                1853.,
                if n == 4 { 2.8 } else { 1.3 },
                if n == 4 { K } else { M },
            );
        }
    }
    line(&mut p, 72., 1605., 1856., 3., K);
    p.left(80., 1657., 30., 946., "FIELD NOTES   /   DEAD RUN", T);
    p.text(
        1920.,
        1657.,
        30.,
        920.,
        "THIRTEEN NEW   /   THREE CLASSIC",
        T,
        1.,
        1.4,
    );
    distress(&mut c);
    fs::write("Shelf.raw", bytes(&c)).unwrap();
}

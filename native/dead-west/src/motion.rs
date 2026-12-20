//! Close views of the same actor, stride and fall code used on the field.
//! Two controlled paths make floor slip and the order of contacts visible.
use crate::{
    action,
    book::Save,
    fall::{stepping, Fall},
    ink::*,
    land::Atlas,
    plant::BOOTS,
    range::*,
    tread,
};
use std::io::Write;
use violet::Canvas;

pub fn reel() {
    let mut canvas = Canvas::new(720, 840);
    let mut stock = Canvas::new(720, 1600);
    let mut atlas = Atlas::default();
    let mut output = std::io::BufWriter::new(std::io::stdout().lock());
    let mut frame = Vec::with_capacity(720 * 840 * 4);
    for (n, pair) in [[1u8, 4], [2, 7], [3, 6], [5, 8]].into_iter().enumerate() {
        let mut f = Fight::new(Save::default().fresh(77));
        f.foes.clear();
        for role in pair {
            f.spawn(1);
            let e = f.foes.last_mut().unwrap();
            e.born = 0.;
            e.outlaw = role;
            e.wait = 3.;
            e.step = 1.;
            e.dir = V(1., 0.);
            e.side = 1.;
        }
        let ground = 2;
        atlas.blit(&mut stock, ground, 55172 + n as u32 * 377, 319, 327);
        let slow = n == 1 || n == 3;
        let mut falls = [None, None];
        let mut prints = Vec::new();
        let mut now = 0.;
        for _ in 0..if slow { 318 } else { 252 } {
            for _ in 0..if slow && now >= 2.45 { 1 } else { 2 } {
                now += STEP;
                for tr in &mut prints {
                    let tr: &mut crate::stride::Trace = tr;
                    tr.age += STEP
                }
                prints.retain(|t| t.age < 1.58);
                for (i, e) in f.foes.iter_mut().enumerate() {
                    let sign = if i == 0 { 1. } else { -1. };
                    let hit = if i == 0 { 2.60 } else { 2.92 };
                    if let Some(ref mut body) = falls[i] {
                        let body: &mut Fall = body;
                        body.age += STEP;
                        continue;
                    }
                    let u = now / hit;
                    let diagonal = n == 1 || n == 2;
                    let bob = if e.outlaw >= 4 {
                        1.9 * (18. * u).sin()
                    } else {
                        0.
                    };
                    let x = (if i == 0 { 48. } else { 402. }) + sign * (249. * u + bob);
                    let y = 241. + i as f32 * 236. + if diagonal { (u - 0.5) * sign * 66. } else { 0. };
                    e.dir = V(sign, if diagonal { sign * 0.265 } else { 0. }).unit();
                    e.side = sign;
                    e.p = V(x, y) - BOOTS;
                    e.cycle = now * 1.17 + (249. * u + bob) * 0.074;
                    tread::step(e, STEP, &mut prints);
                    if now >= hit {
                        let push = V(-sign, if n == 1 { 0.48 } else { -0.13 });
                        falls[i] = Some(Fall::start(e, push, now, ground));
                    }
                }
            }
            canvas.px.copy_from_slice(&stock.px[..720 * 840]);
            let mut pen = Pen::new(&mut canvas);
            pen.script = true;
            pen.word(
                360.,
                52.,
                43.,
                620.,
                if slow {
                    "HALF SPEED FALL"
                } else {
                    "FULL SPEED"
                },
                K,
            );
            let mut p = pen.at(0., 0., 1.6);
            for tr in &prints {
                stepping(&mut p, tr, ground)
            }
            for (i, e) in f.foes.iter().enumerate() {
                if let Some(b) = falls[i] {
                    if b.age >= b.contact() {
                        let mut pool = b.pool();
                        pool.age = b.age - b.contact();
                        pool.paint(&mut p, 1);
                    }

                    let spray = Fx {
                        a: Art::Spray(true, false, b.ink),
                        p: e.p,
                        d: b.push.flat().unit(),
                        time: b.age,
                        life: 0.71,
                        salt: e.id * 669 + 193 * n as u32,
                    };
                    action::effect(&mut p, &spray, 0, 1);
                    b.paint(&mut p, 0, ZERO);
                } else {
                    let a = tread::Figure::live(e, now);
                    a.shadow(&mut p, e.p + BOOTS, ground, 0.);
                    a.paint(&mut p, e.p + BOOTS, None, 0.);
                }
            }

            frame.clear();
            for px in canvas.px.iter() {
                frame.extend_from_slice(&px.to_le_bytes())
            }
            output.write_all(&frame).unwrap();
        }
    }
}

// A locked, identical encounter in each panel. Only the amount setting differs.
// Output is uncompressed BGRA. See media/blot.sh for the encoder invocation.
pub fn splatter() {
    const WIDE: usize = 440;
    const HIGH: usize = 620;
    let mut stock = Canvas::new(720, 1600);
    let mut canvas = Canvas::new(WIDE * 3, HIGH);
    let mut atlas = Atlas::default();
    atlas.blit(&mut stock, 2, 55172, 319, 327);
    let mut output = std::io::BufWriter::new(std::io::stdout().lock());
    let mut frame = Vec::with_capacity(WIDE * HIGH * 12);
    let mut fights = Vec::new();
    for level in 0..3 {
        let mut f = Fight::new(Save::default().fresh(1008));
        f.people_ink = level;
        f.ground = 2;
        f.foes.clear();
        f.next = 99.;
        f.cool = 99.;
        f.marker = 0;
        f.print.dye = 1;
        f.spawn(1);
        let e = &mut f.foes[0];
        e.p = START + V(294., 0.);
        e.dir = V(-1., 0.);
        e.side = -1.;
        e.outlaw = 1;
        e.born = 0.;
        e.hp = 20.;
        e.max = 20.;
        e.wait = 90.;
        fights.push(f);
    }
    let mut tick = 0;
    let mut contact = None;
    while tick < 2240 {
        let speed = match tick {
            36..=78 | 138..=203 => 1,
            474.. => 10,
            _ => 2,
        };
        for _ in 0..speed {
            for f in &mut fights {
                if tick == 36 || tick == 138 {
                    let point = f.foes[0].p;
                    f.shots.push(Shot {
                        volley: tick as u32,
                        track: Default::default(),
                        origin: f.hero,
                        p: point,
                        v: V(1300., -140.),
                        power: if tick == 36 { 4. } else { 32. },
                        crit: false,
                        left: 0,
                        bounce: 0,
                        life: 0.3,
                        hits: vec![],
                    });
                }
                f.update(ZERO);
                if f.stains.len() >= 2 && contact.is_none() {
                    contact = Some(tick);
                }
            }
            tick += 1;
        }
        for (i, f) in fights.iter().enumerate() {
            // Tiled paper keeps the same grain behind each print.
            for y in 0..HIGH {
                let offset = y * WIDE * 3 + i * WIDE;
                let from = (y + 388) * 720 + 94;
                canvas.px[offset..offset + WIDE].copy_from_slice(&stock.px[from..from + WIDE]);
            }
            let mut q = Pen::new(&mut canvas);
            let x = (i * WIDE) as f32;
            let mut p = q.at(
                x + 222. - (START.0 + 294.) * 1.32,
                201. - START.1 * 1.32,
                1.32,
            );
            for mark in &f.stains {
                mark.paint(&mut p, f.print.dye);
            }
            for z in &f.fx {
                if matches!(z.a, Art::Spray(true, _, _)) {
                    action::effect(&mut p, z, f.marker, f.print.dye);
                }
            }
            for b in &f.falls {
                b.paint(&mut p, f.style, ZERO);
            }
            for e in &f.foes {
                let a = tread::Figure::live(e, f.time);
                a.shadow(&mut p, e.p + BOOTS, f.ground, 0.);
                crate::posse::draw(&mut p, e, &a);
            }
            for z in &f.fx {
                if matches!(z.a, Art::Spray(false, _, _) | Art::Impact(..)) {
                    action::effect(&mut p, z, f.marker, f.print.dye);
                }
            }
            q.script = true;
            q.word(x + 220., 43., 36., 376., ["LIGHT", "MEDIUM", "FULL"][i], K);
            if i != 0 {
                q.l(x, 22., x + 0.5, 517., 1.7, G);
            }
        }
        let mut pen = Pen::new(&mut canvas);
        pen.script = true;
        let caption = match contact {
            Some(start) if tick >= 474 => format!("GROUND     {} SEC", (tick - start) / 120),
            Some(_) => "GROUND".to_owned(),
            None if tick >= 138 => "FALL".to_owned(),
            None => "HIT".to_owned(),
        };
        pen.c.px[WIDE * 3 * 540..].fill(K);
        pen.word(218., 581., 22., 380., "HIGH MOON", S);
        pen.word(660., 581., 26., 398., &caption, W);
        pen.word(
            1100.,
            581.,
            22.,
            380.,
            match speed {
                1 => "HALF SPEED",
                10 => "5X SPEED",
                _ => "REAL TIME",
            },
            S,
        );
        frame.clear();
        for px in canvas.px.iter() {
            frame.extend_from_slice(&px.to_le_bytes())
        }
        output.write_all(&frame).unwrap();
    }
    assert!(contact.is_some());
}

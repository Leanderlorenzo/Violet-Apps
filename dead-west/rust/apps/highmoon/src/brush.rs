//! Sable lettering. Press a flat, wet brush down a spine and cache its
//! coverage on the paper. Lettering stays still across animation frames.
use crate::ink::{rnd, strokes, Pen};
use std::{cell::RefCell, collections::HashMap};

const N: usize = 128;
const EDGE: f32 = 12.;
type Page = Vec<u8>;
thread_local! {static LETTERS: RefCell<HashMap<(char,u8),Page>> = RefCell::new(HashMap::new());}

fn width(c: char) -> f32 {
    match c {
        ' ' => 0.30,
        'I' | '!' | '.' | ',' | ':' | '\'' | '·' => 0.245,
        '1' | '(' | ')' | '[' | ']' => 0.44,
        'M' | 'W' => 0.88,
        'L' | 'T' | 'J' | 'F' | 'E' | 'S' => 0.61,
        'N' | 'H' | 'O' | 'R' | 'U' | 'G' | 'D' => 0.72,
        'A' | 'V' => 0.77,
        _ => 0.66,
    }
}
// Brush paths use the entire working area between the edges of the nib.
#[rustfmt::skip]
fn bones(c:char)->&'static[&'static[(u8,u8)]]{
    match c {
        '%'=>&[&[(6,98),(94,1)],&[(16,1),(3,9),(4,25),(18,31),(32,24),(33,8),(16,1)],&[(79,68),(65,76),(67,92),(80,99),(95,92),(96,75),(79,68)]],
        'A'=>&[&[(2,99),(35,34),(58,1),(73,0),(99,99)],&[(25,72),(84,69)]],
        'B'=>&[&[(5,2),(1,100)],&[(2,4),(35,0),(75,4),(91,14),(90,30),(78,41),(19,48),(66,49),(89,57),(99,72),(95,87),(72,96),(1,100)]],
        'C'=>&[&[(96,10),(75,2),(46,0),(23,8),(6,30),(1,60),(8,85),(31,98),(65,100),(98,89)]],
        'D'=>&[&[(10,3),(1,100)],&[(9,0),(56,6),(86,20),(98,40),(94,63),(75,81),(50,94),(2,100)]],
        'E'=>&[&[(96,5),(44,1),(5,2),(0,99),(94,95)],&[(8,49),(95,51)]],
        'F'=>&[&[(100,3),(48,0),(5,3),(1,99)],&[(7,47),(86,43)]],
        'G'=>&[&[(91,14),(75,5),(54,1),(30,6),(9,22),(0,53),(4,78),(18,93),(41,100),(70,97),(93,86),(98,56),(57,58)]],
        'h'=>&[&[(0,0),(4,43),(1,97)],&[(99,2),(93,57),(91,100)],&[(4,47),(51,43),(95,45)]],
        'H'=>&[&[(5,2),(2,51),(0,99)],&[(98,0),(96,49),(100,98)],&[(2,55),(52,51),(96,49)]],
        'I'=>&[&[(58,0),(40,53),(36,100)]],
        'J'=>&[&[(98,1),(94,52),(91,77),(83,94),(65,99),(40,100),(2,94)]],
        'K'=>&[&[(3,0),(0,100)],&[(97,0),(10,52),(97,98)]],
        'L'=>&[&[(10,2),(3,54),(0,99),(64,96),(98,94)]],
        'M'=>&[&[(1,100),(1,33),(6,2),(50,62),(92,0),(98,57),(100,99)]],
        'N'=>&[&[(0,99),(2,2),(36,34),(95,99),(99,4)]],
        'o'=>&[&[(42,2),(17,13),(5,32),(2,63),(15,87),(32,98),(57,100),(83,88),(97,67),(98,37),(85,13),(62,1),(36,3)]],
        'O'|'0'=>&[&[(52,1),(29,4),(9,20),(0,47),(4,78),(21,94),(41,100),(71,97),(90,82),(99,56),(94,24),(79,8),(48,0)]],
        'P'=>&[&[(4,1),(0,100)],&[(2,2),(47,2),(80,8),(98,24),(94,40),(72,54),(6,57)]],
        'R'=>&[&[(5,1),(1,58),(0,100)],&[(1,0),(54,3),(83,11),(96,25),(91,38),(70,48),(11,50)],&[(36,50),(68,76),(99,99)]],
        'S'=>&[&[(94,8),(68,1),(28,2),(10,12),(12,29),(33,42),(72,54),(88,67),(91,82),(77,96),(44,100),(2,94)]],
        'T'=>&[&[(0,4),(55,0),(100,2)],&[(52,4),(48,100)]],
        'U'=>&[&[(3,0),(0,65),(7,86),(26,99),(64,99),(87,86),(95,65),(100,2)]],
        'V'=>&[&[(0,0),(47,99),(59,97),(100,0)]],
        'W'=>&[&[(0,0),(19,100),(49,41),(77,99),(100,1)]],
        'X'=>&[&[(0,0),(99,99)],&[(99,0),(1,100)]],
        'Y'=>&[&[(0,1),(50,52),(100,0)],&[(50,52),(46,99)]],
        'Z'=>&[&[(1,3),(98,0),(1,99),(98,95)]],
        _=>strokes(c),
    }
}
fn stamp(c: char, cut: u8) -> Page {
    let mut paper = vec![0u8; N * N];
    let w = 100. * width(c.to_ascii_uppercase());
    let seed = c as u32 * 5791;
    let r = [6.85, 8.7, 11.5][cut as usize];
    let h = r * 0.84;
    let point = |(a, b): (u8, u8)| {
        (
            EDGE + r + (w - 2. * r) * a as f32 * 0.01,
            EDGE + h + (100. - 2. * h) * b as f32 * 0.01,
        )
    };
    for (i, stroke) in bones(c).iter().enumerate() {
        let salt = seed + i as u32 * 586;
        let mut length = 0.;
        for pair in stroke.windows(2) {
            let (x, y) = point(pair[0]);
            let (xx, yy) = point(pair[1]);
            let (dx, dy) = (xx - x, yy - y);
            let d = (dx * dx + dy * dy).sqrt().max(0.1);
            let count = (d * 0.77).ceil() as usize;
            for j in 0..=count {
                let u = j as f32 / count as f32;
                let at = length + u * d;
                let wobble =
                    (at * 0.156 + i as f32).sin() * 0.52 + (rnd(salt + at as u32) - 0.5) * 0.78;
                let cx = x + dx * u + wobble * dy / d;
                let cy = y + dy * u - wobble * dx / d;
                let pressure = 0.9 + 0.12 * (at * 0.049 + salt as f32).sin() + rnd(salt + 71) * 0.11;
                let taper = if c == 'E' && i == 1 {
                    1. - u * 0.57
                } else {
                    1.
                };
                let rx = r * pressure * taper;
                let ry = h * (0.58 + 0.42 * pressure) * taper;
                let twist = 0.18 * (rnd(salt + 29) - 0.3) + 0.052 * (at * 0.072).sin();
                let rim = rx.max(ry) * 1.32 + 2.;
                for py in (cy - rim) as usize..=((cy + rim) as usize).min(N - 1) {
                    for px in (cx - rim) as usize..=((cx + rim) as usize).min(N - 1) {
                        let x = px as f32 - cx;
                        let y = py as f32 - cy;
                        let a = (x + y * twist) / rx;
                        let b = (y - x * twist) / ry;
                        let q = a * a * a * a + b * b * b * b;
                        if q > 2.5 {
                            continue;
                        }
                        let index = py * N + px;
                        let noise = rnd(seed + index as u32 * 23);
                        let wet = (0.58 + (1. - q) * 0.26 * rx + (noise - 0.5) * 0.64).clamp(0., 1.);
                        let alpha = if wet > 0. {
                            wet
                        } else {
                            (noise - 0.80).max(0.) * 1.7
                        };
                        paper[index] = paper[index].max((255. * alpha) as u8);
                    }
                }
            }
            length += d;
        }
    }
    // A ragged outer wash and dry longitudinal bristle marks. No animated noise.
    let dry = paper.clone();
    for y in 2..N - 2 {
        for x in 2..N - 2 {
            let j = y * N + x;
            let fibre = rnd(seed + ((x as f32 + 1.4 * (y as f32 * 0.05).sin()) as u32) * 53);
            let k = rnd(seed + 101 * j as u32);
            let fringe = dry[j - N].max(dry[j + 1]).max(dry[j - 1]).max(dry[j + N]) as f32;
            let a = dry[j] as f32;
            let drag = (fibre - 0.87).max(0.) * (0.26 + k) * 0.9;
            paper[j] = (a.max(fringe * (0.06 + 0.22 * k)) * (0.99 - drag - 0.059 * k)) as u8;
        }
    }
    paper
}

fn dab(p: &mut Pen, page: &[u8], w: f32, col: u32) {
    // Invert the pen transform, including title-card slant and animated button poses.
    let (x, y) = p.pt(0., 0.);
    let (ax, ay) = p.pt(100., 0.);
    let (bx, by) = p.pt(0., 100.);
    let (a, b, d, e) = (
        (ax - x) * 0.01,
        (bx - x) * 0.01,
        (ay - y) * 0.01,
        (by - y) * 0.01,
    );
    let det = a * e - b * d;
    if det.abs() < 0.0000001 {
        return;
    }
    let dx = (-(w * 0.5) - EDGE) * a + (-50. - EDGE) * b;
    let dy = (-(w * 0.5) - EDGE) * d + (-50. - EDGE) * e;
    let half_w = (w * 0.5 + 8.) * a.abs() + 58. * b.abs() + 1.;
    let half_h = (w * 0.5 + 8.) * d.abs() + 58. * e.abs() + 1.;
    let xmax = ((x + half_w).ceil() as i32).min(p.c.w as i32);
    let ymax = ((y + half_h).ceil() as i32).min(p.c.h as i32);
    let step = (0.27 / det.abs().sqrt()).clamp(0.35, 3.);
    let sample = |u: f32, v: f32| -> u32 {
        if u < 0. || v < 0. || u >= N as f32 || v >= N as f32 {
            return 0;
        }
        page[v as usize * N + u as usize] as u32
    };
    for j in ((y - half_h) as i32).max(0)..ymax {
        let ry = j as f32 + 0.5 - y - dy;
        for i in ((x - half_w) as i32).max(0)..xmax {
            let rx = i as f32 + 0.5 - x - dx;
            let u = (rx * e - ry * b) / det + 0.5;
            let v = (ry * a - rx * d) / det + 0.5;
            let ink = sample(u - step, v - step)
                + sample(u + step, v - step)
                + sample(u - step, v + step)
                + sample(u + step, v + step);
            if ink > 0 {
                p.c.blend(
                    i,
                    j,
                    col,
                    (ink as f32 / 1020. + ((ink as f32 - 955.) / 570.).max(0.)).min(1.),
                )
            }
        }
    }
}
pub fn letters(
    p: &mut Pen,
    x: f32,
    y: f32,
    h: f32,
    max: f32,
    s: &str,
    c: u32,
    align: f32,
    weight: f32,
) {
    if c == 0 || h <= 0. || max <= 0. || s.is_empty() {
        return;
    }
    let display = h >= 39.;
    let gap = if display { 0.125 } else { 0.166 };
    let units = (s
        .chars()
        .map(|l| width(l.to_ascii_uppercase()) + gap)
        .sum::<f32>()
        - gap)
        .max(0.1);
    let sx = (max / units).min(h);
    let height = h.min(sx * 1.54);
    let cut = if height >= 56. || (height >= 37. && weight > 1.64) {
        2
    } else if height >= 24. || weight > 1.54 {
        1
    } else {
        0
    };
    let ink = p.tone(c);
    let mut left = x - (align + 1.) * units * sx * 0.5;
    LETTERS.with(|memo| {
        let mut cache = memo.borrow_mut();
        for (i, ch) in s.chars().enumerate() {
            let ch = ch.to_ascii_uppercase();
            let w = width(ch);
            let seed = ch as u32 * 713 + i as u32 * 191;
            if ch != ' ' {
                let size = height * (1. + (rnd(seed + 1) - 0.5) * if display { 0.125 } else { 0.04 });
                let y = y + height * (rnd(seed) - 0.5) * if display { 0.091 } else { 0.035 };
                let tilt = (rnd(seed + 3) - 0.37) * if display { 0.178 } else { 0.063 };
                let form = if display && i % 2 == 1 && matches!(ch, 'H' | 'O') {
                    ch.to_ascii_lowercase()
                } else {
                    ch
                };
                let page = cache.entry((form, cut)).or_insert_with(|| stamp(form, cut));
                let mut q = p.pose(left + w * sx * 0.5, y, sx * 0.01, size * 0.01, tilt);
                dab(&mut q, page, w * 100., ink);
            }
            left += sx * (w + gap);
        }
    });
}

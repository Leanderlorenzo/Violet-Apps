//! Landmarks persist in world space. A trail claim is (cell, local slot).
//! Ranch checkpoints retain visited caches. Extraction starts a fresh trail.
use crate::{
    graphite::{smooth, Model, FUR, HOLE, LAMP, P, REED, RIDGE, SOOT, Z},
    ink::*,
    plant::BOOTS,
    range::*,
};
use std::collections::BTreeSet;
type Id = (i32, i32, u8);
#[derive(Default)]
pub struct Bag {
    pub(crate) watching: Option<Id>,
    cleared: BTreeSet<Id>,
    pub reveal: u8,
    pub from: V,
    pub coins: u32,
    pub guns: u32,
    pub parts: u16,
    pub opened: BTreeSet<Id>,
    pub owned: u32,
    pub fitted: u16,
    pub focus: u8,
    pub pin: Option<(V, u8)>,
    pub timer: f32,
    pub(crate) last: Option<Id>,
}
impl Bag {
    pub fn count(&self) -> u32 {
        self.guns.count_ones() + self.parts.count_ones()
    }
}
#[derive(Clone, Copy)]
pub struct Place {
    pub at: V,
    pub id: Id,
    pub kind: u8,
}
// Each landmark has one source of truth for depth, solidity and its map sign.
pub const HORN: V = V(-84., -980.);
pub const GRAVES: V = V(701., 318.);
pub const RIBS: V = V(-675., -314.);
pub const SIGNS: [&str; 4] = ["CACHE", "LONGHORN", "NINE GRAVES", "WHALE FALL"];
fn district(i: i32, j: i32, mut emit: impl FnMut(Place)) {
    crate::perch::scatter(i, j, |v| {
        if !crate::basin::reserved(v.at) {
            emit(v)
        }
    });
    let origin = START + V(i as f32 * 1710., j as f32 * 2050.);
    let start = i == 0 && j == 0;
    let salt = noise((i as u32).wrapping_mul(1729) ^ (j as u32).wrapping_mul(859));
    let mut add = |offset: V, slot: u8, kind: u8| {
        if slot < 35 && !start && crate::basin::reserved(origin + offset) {
            return;
        }
        emit(Place {
            at: origin + offset,
            id: (i, j, slot),
            kind,
        })
    };
    // The ambush belongs to the clearing, the drowned miners to the bell.
    // Reserve each encounter's existing map key for save compatibility.
    if (i, j) == (-2, 0) {
        add(crate::basin::pin(9).0 - origin, 37, 0);
    }
    if (i, j) == (1, -1) {
        add(crate::basin::pin(2).0 - origin + V(-92., -36.), 36, 0);
    }
    if (i, j) == (-1, 0) {
        add(crate::basin::pin(3).0 - origin, 35, 0);
    }
    if (i, j) == (1, 0) {
        add(crate::basin::pin(4).0 - origin, 36, 0);
    }
    if (i, j) == (-2, 0) {
        return;
    }
    if let Some(id) = crate::homestead::town(i, j) {
        add(
            crate::homestead::centre(id) - origin,
            40 + id as u8,
            1 + (id % 3) as u8,
        );
        return;
    }
    if crate::prairie::farmland(i, j) {
        if salt % 2 == 1 {
            add(V(-485., 341.), 0, 0);
        }
        return;
    }
    // Sparse expeditions. Only a few tiles have a second destination.
    if !(i.abs() == 1 && j == 0) && !start && salt % 9 == 0 {
        let k = ((i - j + 5).rem_euclid(3)) as u8;
        let at = V(
            if i > 0 { -215. } else { 218. },
            if j < 0 { 526. } else { -437. },
        );
        if !crate::basin::reserved(origin + at)
            && (crate::prairie::nearest(origin + at).1 - origin - at).len() > 415.
        {
            add(at, 35 + k, 0);
            if k == 2 {
                for (l, &(x, y)) in GROVE.iter().enumerate() {
                    add(at + V(x, y), 15 + l as u8, 15);
                }
            } else if k == 1 {
                for (l, (x, y)) in [
                    (-126., 17.),
                    (-82., -73.),
                    (72., -121.),
                    (99., -56.),
                    (190., 29.),
                ]
                .into_iter()
                .enumerate()
                {
                    add(at + V(x, y), 15 + l as u8, 11 + l as u8 % 3);
                }
                add(at + V(-45., -196.), 22, 14);
            } else {
                add(at + V(14., -146.), 15, 10);
            }
        }
    }
    if start || salt % 11 == 1 {
        add(V(314., -9.), 0, 0);
    }
    for (n, delta) in [HORN, GRAVES, RIBS].iter().enumerate() {
        if !start && (salt % 9 == 0 || salt % 4 < 2 || salt as usize % 3 != n) {
            continue;
        }
        let kind = if start {
            n as u8 + 1
        } else {
            ((i + 2 * j + n as i32).rem_euclid(3)) as u8 + 1
        };
        let mut at = *delta;
        if !start {
            if n == 1 {
                at.1 += 270.;
            }
            at = at + V((rnd(salt ^ 172) - 0.5) * 62., (rnd(salt ^ 53) - 0.5) * 96.);
        }
        add(at, n as u8 + 1, kind);
        match kind {
            1 => add(at + V(0., -169.), 10, 10),
            2 => {
                for (idx, (x, y)) in [
                    (-158., -88.),
                    (-120., -24.),
                    (-113., -136.),
                    (-64., -130.),
                    (10., -182.),
                    (84., -71.),
                    (124., -128.),
                    (158., -49.),
                    (139., 64.),
                ]
                .into_iter()
                .enumerate()
                {
                    add(at + V(x, y), 20 + idx as u8, 11 + (idx % 3) as u8)
                }
            }
            _ => add(at + V(0., -132.), 30, 14),
        }
    }
}
pub fn solids(i: i32, j: i32, hunters: bool, mut put: impl FnMut(V, f32, f32)) {
    crate::homestead::solids(i, j, &mut put);
    district(i, j, |a| match a.kind {
        64.. => put(a.at - V(0., 36.), crate::perch::width(a.kind), 42.),
        10 => put(a.at - V(0., 78.), 148., 72.),
        2 if hunters && a.id.2 < 40 => put(a.at - V(0., 104.), 202., 119.),
        11..=13 if !hunters => put(a.at - V(0., 31.), 19., 34.),
        15 => put(a.at - V(0., 51.), 39., 32.),
        14 => put(a.at - V(0., 69.), 154., 49.),
        _ => {}
    });
}
pub fn near(pos: V, emit: impl FnMut(Place)) {
    survey(pos, 1, emit)
}
fn survey(pos: V, span: i32, mut emit: impl FnMut(Place)) {
    let d = pos - START;
    let x = (d.0 / 1710.).round() as i32;
    let y = (d.1 / 2050.).round() as i32;
    for i in x - span..=x + span {
        for j in y - span..=y + span {
            district(i, j, &mut emit);
        }
    }
}
pub fn symbol(a: Place) -> u8 {
    if watch(a) {
        return 20 + a.id.2;
    }
    if a.kind >= 64 {
        return a.kind;
    }
    if a.id.2 >= 40 {
        a.id.2 - 30
    } else {
        a.kind
    }
}
fn place_name(a: Place) -> &'static str {
    if watch(a) {
        return CLAIMS[(a.id.2 - 35) as usize];
    }
    if a.kind >= 64 {
        return crate::perch::entry(a).0;
    }
    if a.id.2 >= 40 {
        crate::homestead::TOWNS[(a.id.2 - 40) as usize].2
    } else {
        SIGNS[a.kind as usize]
    }
}
pub fn closest(f: &Fight) -> (&'static str, V) {
    let p = f.hero + BOOTS;
    if let Some((at, k)) = f.bag.pin {
        let name = if k >= 96 {
            crate::basin::SITES[(k - 96) as usize].0
        } else if k >= 64 {
            crate::perch::BOOK[(k - 64) as usize].0
        } else if (55..58).contains(&k) {
            CLAIMS[(k - 55) as usize]
        } else if k >= 10 {
            crate::homestead::TOWNS[(k - 10) as usize].2
        } else if k >= 4 {
            crate::prairie::NAMES[k as usize - 4]
        } else {
            SIGNS[k as usize]
        };
        return (name, at - p);
    }
    if f.bag.focus >= 5 {
        let i = (f.bag.focus - 5) as usize;
        return (
            crate::homestead::TOWNS[i].2,
            crate::homestead::centre(i) - p,
        );
    }
    if f.bag.focus == 4 {
        let (i, at) = crate::prairie::nearest(p);
        return (crate::prairie::NAMES[i], at - p);
    }
    let mut best = V(90000., 0.);
    let mut fallback = ("CACHE", best);
    let mut name = "CACHE";
    survey(p, 3, |a| {
        let d = a.at - p;
        if (4..64).contains(&a.kind)
            || (watch(a) && (f.t.ambush || f.t.horde))
            || f.bag.opened.contains(&a.id)
        {
            return;
        }
        if d.len() < fallback.1.len() {
            fallback = (place_name(a), d);
        }
        if (f.bag.focus == 0 || (a.id.2 < 40 && a.kind == f.bag.focus)) && d.len() < best.len() {
            best = d;
            name = place_name(a);
        }
    });
    if best.0 == 90000. {
        fallback
    } else {
        (name, best)
    }
}
fn find(mask: u32, count: usize, start: usize) -> Option<usize> {
    (0..count)
        .map(|i| (i + start) % count)
        .find(|&i| mask & (1 << i) == 0)
}
impl Bag {
    // The top six district slots record live and cleared guard details. Use the
    // existing list so a checkpoint from an earlier build can still be read.
    pub fn journal(&self) -> Vec<Id> {
        self.watching
            .into_iter()
            .map(|(x, y, z)| (x, y, z + 200))
            .chain(
                self.cleared
                    .iter()
                    .filter(|id| !self.opened.contains(id))
                    .map(|&(x, y, z)| (x, y, z + 205)),
            )
            .chain(self.opened.iter().copied())
            .take(8192)
            .collect()
    }
    pub fn restore(&mut self, places: &[Id]) {
        for &(x, y, z) in places {
            match z {
                235..=237 => self.watching = Some((x, y, z - 200)),
                240..=242 => {
                    self.cleared.insert((x, y, z - 205));
                }
                _ => {
                    self.opened.insert((x, y, z));
                }
            }
        }
    }
}
pub fn scavenge(f: &mut Fight, dt: f32) {
    if let Some(id) = f.bag.watching {
        if !f.foes.iter().any(|e| e.id >= SENTRY && e.hp > 0.) {
            f.bag.cleared.insert(id);
            f.bag.watching = None;
        }
    }
    f.bag.timer = (f.bag.timer - dt).max(0.);
    let pos = f.hero + BOOTS;
    let mut candidate = None;
    let mut best = 1190f32;
    near(pos, |place| {
        if watch(place) && (f.t.ambush || f.t.horde) {
            return;
        }
        if watch(place) && !f.bag.opened.contains(&place.id) {
            // Reaching the strongbox first cannot bypass its defenders.
            if !f.bag.cleared.contains(&place.id) {
                if f.bag.watching.is_none()
                    && (place.at - pos).len() < best.min(638.)
                    && f.foes.len() < 19
                    && f.boss == 0
                    && !f.t.horde
                    && !f.t.ambush
                {
                    candidate = Some(place);
                    best = (place.at - pos).len();
                }
                return;
            }
        }
        if place.kind >= 10 || (place.at - pos).len() > 82. || !f.bag.opened.insert(place.id) {
            return;
        }
        let (x, y, z) = place.id;
        let roll = noise(
            f.t.seed
                ^ (x as u32).wrapping_mul(3923)
                ^ (y as u32).wrapping_mul(853)
                ^ (z as u32 * 73)
                ^ ((f.t.wave - 1) / 10),
        );
        let mut gold = 2 + roll % 4;
        let bag = &mut f.bag;
        // Distinct field rewards survive the walk back. Only gear and gold
        // go in the bag. A bone shrine restores one heart or grants a guard.
        if place.kind == 3 {
            if f.t.hp < f.t.max() {
                f.t.hp += 1;
            } else {
                f.shield = f.shield.saturating_add(1);
            }
        }

        if bag.pin.is_some_and(|(v, _)| (v - place.at).len() < 2.) {
            bag.pin = None;
            bag.focus = 0;
        }
        bag.from = place.at;
        bag.reveal = 0;
        match place.kind {
            0 if watch(place) => gold = bounty((place.id.2 - 35) as usize, f.t.wave),
            0 if roll % 5 != 0 && f.t.trinkets != 15 => {
                if let Some(j) = find(f.t.trinkets as u32, 4, (roll >> 12) as usize % 4) {
                    f.t.trinkets |= 1 << j;
                    bag.reveal = j as u8 + 1;
                    gold = 0;
                    f.g = f.t.stat();
                }
            }
            1 => {
                if let Some(i) = find(
                    bag.guns | bag.owned | !crate::book::STOCK,
                    crate::book::GUNS.len(),
                    roll as usize % crate::book::GUNS.len(),
                ) {
                    bag.guns |= 1 << i;
                    bag.reveal = 5 + i as u8;
                } else {
                    gold += 6
                }
            }
            2 => {
                if let Some(i) = find((bag.parts | bag.fitted) as u32, 8, roll as usize % 8) {
                    bag.parts |= 1 << i;
                    bag.reveal = 37 + i as u8;
                } else {
                    gold += 4
                }
            }
            _ => gold += 3,
        }
        bag.coins += gold;
        f.t.cash += gold;

        bag.last = Some(place.id);
        bag.timer = 2.3;
        f.award(5);
        f.cues.push(Cue::Gift);
    });
    if let Some(site) = candidate {
        defend(f, site);
    }
}
// Tilted, broken surfaces built with the same volume brush as Gravebloom.
fn stone(m: &mut Model, x: P, y: P, w: f32, h: f32, mat: u8) {
    m.rod(x, y, w, h, mat);
    let side = P(-0.51, -0.38, 0.12);
    m.rod(x + side * w, y + side * h, w * 0.56, h * 0.53, FUR);
}
fn relic(m: &mut Model, k: u8, seed: u32, t: f32) {
    let o = P(0., 0., 0.);
    let x = P(1., 0., 0.);
    let y = P(0., 1., 0.);
    match k {
        15 => {
            let h = 128. + rnd(seed) * 118.;
            stone(m, o, P(-12., 1., h * 0.63), 39., 34., SOOT);
            stone(m, P(-12., 1., h * 0.61), P(1., 3., h), 35., 14., HOLE);
            stone(m, P(30., -3., 0.), P(37., 0., h * 0.36), 17., 3., RIDGE);
        }
        10 => {
            // A wind-buried steer. Branches of the horns recede in depth.
            let brow = P(0., -14., 94.);
            m.rod(brow, P(-3., 58., 15.), 44., 17., RIDGE);
            m.brush(
                P(-46., -16., 83.),
                P(3., -28., 145.),
                P(47., -11., 80.),
                19.,
                36.,
                18.,
                FUR,
            );
            for d in [-1., 1.] {
                let a = P(d * 35., -7., 99.);
                let b = P(d * 112., -25., 119.);
                let c = P(d * 151., -41., 175. + d * 11.);
                m.brush(a, P(d * 83., -9., 81.), b, 22., 17., 11., FUR);
                m.brush(b, P(d * 145., -29., 136.), c, 12., 8., 0.4, SOOT);
                m.brush(
                    a + Z * 16.,
                    P(d * 82., -7., 92.),
                    b + Z * 8.,
                    3.,
                    1.,
                    0.5,
                    REED,
                );
                m.brush(b + Z * 7., P(d * 145., -29., 141.), c, 1.5, 0.8, 0.2, REED);
                let socket = P(31. * d, 22., 83.);
                m.rod(socket, socket + P(-10. * d, 3., -14.), 14., 10., HOLE);
                m.brush(
                    socket + Z * 14.,
                    socket + x * (d * 18.) + Z * 7.,
                    socket + x * (20. * d) - Z * 18.,
                    5.,
                    2.,
                    0.32,
                    REED,
                );
                m.brush(
                    socket + x * (d * 11.) - Z * 4.,
                    P(51. * d, 31., 52.),
                    P(d * 9., 52., 21.),
                    8.,
                    5.,
                    4.,
                    FUR,
                );
                m.rod(P(d * 11., 40., 59.), P(8. * d, 65., 12.), 7., 9., REED);
                m.rod(P(2. * d, 68., 36.), P(d * 3., 75., 9.), 4., 6., HOLE);
                for j in 0..11 {
                    let i = j as f32;
                    let pt = P(d * (25. + i * 6.), rnd(seed + j * 81) * 37., 1.);
                    m.rod(
                        pt,
                        pt + P(7. * d, 2., 7. + rnd(530 * j + seed) * 17.),
                        1.7,
                        0.18,
                        FUR,
                    );
                }
                for j in 0..5 {
                    let a = P(
                        d * (18. + j as f32 * 4.),
                        56. - j as f32 * 5.,
                        12. + j as f32 * 4.,
                    );
                    m.rod(a, a - Z * 8., 1.7, 0.9, REED);
                }
            }
            let _ = t;
        }
        11..=13 => {
            let top = P(rnd(seed) * 17. - 8., -3., 49. + rnd(seed + 31) * 26.);
            if k == 11 {
                stone(m, o, top, 6., 3., SOOT);
                let c = top * 0.71;
                m.rod(c - x * 18. - Z * 1., c + x * 19. + Z * 3., 4., 3., FUR);
                m.rod(o - x * 12., o + x * 13., 6., 9., SOOT);
            } else {
                let top = top * 0.71;
                for i in 0..5 {
                    let w = i as f32 - 2.;
                    stone(
                        m,
                        x * (w * 6.),
                        top + x * w * 6. - Z * w * w * 1.7,
                        6.,
                        5.,
                        if i == 0 { RIDGE } else { FUR },
                    );
                }
                let at = top * 0.66 + y * 6.;
                for j in 0..3 {
                    m.rod(
                        at - x * 8. - Z * j as f32 * 4.,
                        at + x * (9. - j as f32 * 3.) - Z * j as f32 * 4.,
                        0.83,
                        0.64,
                        REED,
                    );
                }
            }
            for i in 0..7 {
                let n = seed + i * 13;
                let a = x * (rnd(n) - 0.5) * 49. + y * 13.;
                m.rod(
                    a,
                    a + Z * (7. + 20. * rnd(n + 2)) + x * (rnd(n + 3) - 0.5) * 11.,
                    1.8,
                    0.14,
                    SOOT,
                );
            }
        }
        _ => {
            // Whale fall. Paired ribs curl away from a segmented spine.
            for i in 0..12 {
                let u = i as f32 / 11.;
                let at = x * (u * 241. - 128.) + y * (u * 66. - 33.) + Z * 6.;
                let h = (std::f32::consts::PI * u).sin() * (0.8 + 0.17 * rnd(seed + i * 53));
                m.rod(at, at + x * 20. + y * 3., 11., 7., FUR);
                for d in [-1., 1.] {
                    let rib = at + y * d * 62. + Z * (16. + h * 32.);
                    let tip =
                        at + y * d * 21. + Z * (26. + h * 87.) - x * (8. + rnd(seed + i * 7) * 33.);
                    if (i == 4 || i == 7) && d > 0. {
                        m.rod(at, rib, 8., 3., SOOT);
                        continue;
                    }
                    m.brush(at, rib - Z * 27., rib, 8., 7., 5., SOOT);
                    m.brush(rib, rib + Z * (29. + h * 53.), tip, 5., 4., 0.22, FUR);
                }
            }
            stone(m, x * 119. + Z * 9., x * 175. + y * 13., 29., 7., FUR);
            m.ball(P(136., 20., 25.), 9., HOLE);
            m.brush(
                P(109., 29., 5.),
                P(156., 72., 3.),
                P(187., 53., 2.),
                7.,
                4.,
                1.,
                RIDGE,
            );
            for i in 0..8 {
                let a = P(124. + i as f32 * 6., 51., 4.);
                m.rod(a, a + Z * (5. + rnd(seed + i) * 9.), 1.5, 0.12, FUR);
            }
        }
    }
}
// A coffin-sized lockbox, wrapped in black roots. Its lid rotates around
// one fixed hinge. The hot glint is the only bright mark at rest.
fn coffer(m: &mut Model, k: u8, open: f32) {
    let w = [28., 38., 34., 25.][k as usize];
    let x = P(1., 0., 0.);
    let y = P(0., 1., 0.);
    for i in 0..5 {
        let a = P(0., -10. + i as f32 * 5., 10.);
        m.rod(a - x * w, a + x * w, 9., 8., FUR);
    }
    let theta = open * 1.89;
    let lift = y * theta.cos() + Z * theta.sin();
    let up = Z * theta.cos() - y * theta.sin();
    let hinge = P(0., -13., 21.);
    for i in 0..7 {
        let u = i as f32 / 6.;
        let a = hinge + lift * (u * 26.) + up * ((u * std::f32::consts::PI).sin() * 6.);
        m.rod(
            a - x * w,
            a + x * w,
            4.,
            4.,
            if i == 2 { RIDGE } else { SOOT },
        );
    }
    for d in [-1., 1.] {
        let edge = x * (d * w * 0.68);
        let a = hinge + edge;
        m.rod(edge + y * 19., edge + y * 19. + Z * 18., 2., 2.2, REED);
        m.brush(
            a + up * 3.,
            a + lift * 15. + up * 17.,
            a + lift * 28. + up * 2.,
            2.6,
            2.,
            2.,
            RIDGE,
        );
        for j in 0..4 {
            let r = j as f32 * 7.;
            m.brush(
                edge + y * (r - 12.) + Z * 8.,
                x * (w * d * 1.37) + y * r,
                x * d * (w + 11. + r) + y * (r * 1.4),
                3.,
                1.9,
                0.12,
                FUR,
            );
        }
    }
    for d in [-1., 1.] {
        let b = x * d * w * 0.61 + y * 20.;
        m.rod(b, b + Z * 19., 1.8, 1.53, REED);
        for h in [4., 15.] {
            m.ball(b + y * 2. + Z * h, 1., REED);
        }
    }
    m.rod(P(-w, 20., 18.), P(w, 20., 18.), 0.8, 1.3, REED);
    let a = hinge + lift * 27.;
    m.rod(a, a - up * 8., 4., 3., REED);
    if open < 0.5 {
        m.ball(a + y * 6. - Z * 2., 2.6, LAMP);
    }
}
pub fn box_art(q: &mut Pen, kind: u8, open: f32) {
    let mut m = Model::new();
    coffer(&mut m, kind, open);
    m.shadow(q, 123, 0.);
    m.draw(q, 123, 0., false, 0.);
}
pub fn draw(p: &mut Pen, f: &Fight, place: Place) {
    if watch(place) && (f.t.ambush || f.t.horde) {
        return;
    }
    if place.kind >= 64 {
        return crate::homestead::outpost(p, f, place);
    }
    let a = place.at;
    let mut q = p.at(a.0, a.1, if place.kind < 4 { 1.16 } else { 1. });
    let seed = noise((a.0 as i32 as u32) ^ a.1.to_bits()) & 0xffff;
    let mut m = Model::new();
    m.lean = (a - f.camera) * 0.000083;
    let k = place.kind;
    if watch(place) && !f.bag.opened.contains(&place.id) {
        let mut flag = q.at(38., -16., 1.);
        flag.stroke("0 8 -2 -91 M 2 2 0 -67", 2., K);
        flag.solid("-2 -88 57 -91 45 -78 51 -66 -2 -61 Z", K);
        if !f.bag.cleared.contains(&place.id) {
            sign(&mut flag.at(20., -75., 0.52), symbol(place));
        } else {
            crate::action::coin(&mut flag.at(20., -75., 0.73));
        }
    }
    let elapsed = if f.bag.last == Some(place.id) {
        2.3 - f.bag.timer
    } else {
        3.
    };
    let got = f.bag.opened.contains(&place.id);
    if watch(place) && matches!(place.id, (-2, 0, 37) | (1, -1, 36)) {
        if !got {
            for j in 0..7 {
                let pos = P(rnd(91 + j) * 51. - 25., rnd(j + 19) * 27. - 13., 3.);
                m.rod(pos, pos + Z * 5., 6., 5., REED);
                m.ball(pos + Z * 6., 2.1, LAMP);
            }
        }
        m.draw(&mut q, seed, f.time, false, 0.);
        return;
    }
    if k >= 10 {
        relic(&mut m, k, seed, f.time);
    } else {
        coffer(&mut m, k, if got { smooth(0., 0.41, elapsed) } else { 0. });
    }
    m.shadow(&mut q, seed, 0.);
    m.draw(&mut q, seed, f.time, false, 0.);
    if k < 4 {
        let w = [28., 38., 34., 25.][k as usize];
        for d in [-1., 1.] {
            let x = w * d * 0.67;
            q.l(x, -5., x + 0.4, 8., 1.31, 0xff606572);
            q.dot(x, 3., 0.92, 0xffabb3ba);
        }
        q.l(-w, -5., w, -6., 1.1, 0xff484d54);
        if !got {
            q.l(-w * 0.73, -19., w * 0.46, -20., 1.22, 0xff5e6066);
        }
    }
    if k == 10 {
        q.stroke(
            "-2 -116 1 -101 -5 -91 -1 -88 -5 -71 M -33 -109 -18 -104 -17 -95 M 27 -91 20 -84 21 -79",
            1.1,
            0xff787971,
        );
        for j in 0..24 {
            let x = 80. * (rnd(seed + j) - 0.5);
            let y = 12. + 33. * rnd(seed + 156 * j);
            q.l(x, y, x - 7., y + 1.7, 1.05, 0xff52595c);
        }
    }
    if k < 4 && !got {
        let r = (0.5 + 0.5 * (f.time * 3. + k as f32).sin()).powi(4);
        q.star(0., -9., 4. + r * 12., 4, 0.16, 0.13, 0xffffffff, 0.);
    }
    if k < 4 && got && elapsed < 1.05 {
        let t = smooth(0.05, 1.05, elapsed);
        let away = f.hero - a;
        for i in 0..5 {
            let v = (t * 1.45 - i as f32 * 0.1).clamp(0., 1.);
            let m = away * v + V((rnd(i) - 0.5) * 60., -76.) * (v * std::f32::consts::PI).sin();
            q.star(m.0, m.1 - 17., (1. - v) * 9., 4, 0.32, v * 2., W, 1.);
        }
    }
}
// The pocket sheet and the full sheet share scale-independent pen signs.
pub fn sign(p: &mut Pen, k: u8) {
    if k >= 96 {
        return crate::basin::symbol(p, (k - 96) as usize, K);
    }
    if (55..58).contains(&k) {
        p.path("-21 17 -20 -14 -8 -21 19 -16 22 17 Z", W, 2., K);
        match k {
            55 => p.solid(
                "-19 -1 -11 -4 -7 -15 5 -12 11 -5 20 -3 9 1 7 10 -5 12 -11 3 Z",
                K,
            ),
            56 => p.stroke("-13 11 11 10 M 0 10 1 -14 M -9 -6 11 -7", 5., K),
            _ => p.solid("-16 11 -12 -5 -7 7 -2 -16 4 -14 7 9 12 -7 16 11 Z", K),
        }
        p.stroke("-15 20 19 18", 4., K);
        return;
    }
    if k >= 64 {
        match k % 8 {
            0 => {
                p.shape("-17 12 -15 -14 Q 1 -23 15 -14 17 12 Z", W, 3.);
                p.solid("-12 -11 12 -11 12 -2 -12 -2 Z", K);
                p.dot(0., 5., 4., K);
                p.ink("-11 12 -18 21 M 11 12 18 21 M -20 18 21 18", 3.)
            }
            1 => {
                p.shape("-18 -15 14 -15 16 17 -18 17 Z", W, 3.);
                p.ink("15 8 23 6 24 -13 M -12 10 9 10", 3.);
                p.dot(24., -14., 4., K);
                for x in [-11., -2., 7.] {
                    p.l(x, -7., x + 1., 2., 4., K)
                }
            }
            2 => {
                p.ink("-15 12 -15 -10 15 -10 15 12 M 0 -10 0 4", 3.);
                p.shape("-10 3 10 3 6 17 -7 17 Z", K, 2.)
            }
            3 => p.solid(
                "0 20 -4 9 -18 -3 -6 1 -10 -9 -2 -3 1 -23 7 -6 14 -11 6 4 18 0 4 15 Z",
                K,
            ),
            4 => p.ink(
                "-14 -14 14 -14 M -11 -6 12 -6 M 0 -20 0 21 M -12 20 12 21",
                4.,
            ),
            5 => {
                p.solid("-19 16 -17 -13 -8 -2 -2 -15 6 -5 17 -14 18 16 Z", K);
                p.l(2., 9., 4., 0., 5., W)
            }
            6 => p.ink("-13 -8 13 -8 M 0 -20 0 17 M -12 17 11 18", 4.),
            _ => {
                p.shape("-23 -10 23 -10 21 9 -22 9 Z", W, 3.);
                p.ink("-18 -5 17 4 M 16 -5 -17 4", 2.5);
                for x in [-14., 14.] {
                    p.dot(x, 13., 5., K)
                }
            }
        }
        return;
    }
    if k >= 13 {
        p.solid(
            "-19 17 -18 -9 -7 -20 -2 -15 2 -29 11 -25 13 -6 21 -1 19 17 Z",
            K,
        );
        p.oval(-7., -3., 3., 4., W, 0., 0);
        p.oval(6., -4., 3., 4., W, 0., 0);
        p.l(-2., 9., -2., 18., 5., W);
        p.ink("-24 16 26 16", 2.3);
        return;
    }
    if k >= 10 {
        p.path(
            "-24 14 -24 -6 -14 -16 -6 -8 -6 -15 1 -27 7 -14 7 -2 13 -9 22 -9 22 14 Z",
            K,
            1.8,
            K,
        );
        for (x, y) in [(-16., -4.), (0., -11.), (14., 0.)] {
            p.l(x, y, x, y + 6., 3.5, W)
        }
        p.l(-28., 17., 27., 16., 2., K);
        return;
    }
    match k {
        0 => {
            p.path(
                "-21 -5 Q -20 -16 -11 -15 12 -15 Q 20 -15 20 -5 19 12 -19 13 Z",
                W,
                3.,
                K,
            );
            p.solid("-19 -2 18 -3 17 11 -19 11 Z", K);
            p.ink("-11 -14 -12 4 M 12 -14 12 6", 2.3);
            p.l(-2., 0., 2., 0., 4., W)
        }
        1 => {
            p.solid("-28 -23 Q -23 -6 -8 -10 Q 0 -14 8 -10 Q 21 -6 28 -26 Q 30 -7 11 -1 5 19 0 23 -6 19 -10 0 Q -28 -4 -28 -23 Z",K);
            p.stroke("-6 -5 -4 0 M 6 -6 4 0 M 0 12 0 19", 2.7, W)
        }
        2 => {
            p.ink("0 17 -2 -24 M -14 -12 11 -13 M -21 16 -18 -6 M -25 1 -12 2 M 19 15 17 -9 M 10 -1 25 -3",4.);
            p.ink("-26 18 Q 0 14 24 18", 2.3)
        }
        3 => {
            p.ink("-25 4 Q 0 -16 26 -5", 4.);
            for j in 0..5 {
                let x = j as f32 * 9. - 17.;
                p.quad(
                    (x - 4., -4.),
                    (x - 8., 14.),
                    (x + 3., 16. - (x * 0.16).abs()),
                    3.,
                    K,
                )
            }
        }
        _ => {
            p.solid(
                "-28 -4 -18 -15 -13 -16 -13 -25 -7 -25 -7 -18 1 -22 24 -10 25 13 -21 17 -22 -4 Z",
                K,
            );
            p.stroke("-27 -3 -10 -13 2 -5 23 -7 M 1 -6 0 14", 2.3, W);
            p.solid("-14 16 -15 1 -9 0 -8 15 Z M 8 -2 15 -3 15 4 8 5 Z", W)
        }
    }
}
fn sheet(q: &mut Pen) {
    let paper = 0xffe7e7ea;
    q.solid("-313 -355 -194 -359 -186 -336 -184 -359 -26 -354 171 -361 298 -350 316 -300 312 -114 297 -100 312 -105 315 160 309 349 98 356 -44 351 -53 327 -52 354 -245 360 -318 338 -309 149 -316 -16 -294 -31 -313 -27 Z",paper);
    for y in -349..349 {
        let n = noise((y + 350) as u32) & 65535;
        let x = 303. + rnd(n) * 9.;
        let side = if n % 2 == 0 { 1. } else { -1. };
        q.l(
            side * (x - 1.),
            y as f32,
            side * (x + 5.),
            y as f32 - 2.,
            1.5,
            if n % 5 == 1 { G } else { paper },
        );
    }
    for k in 0..3600 {
        let x = (rnd(k * 151) - 0.5) * 606.;
        let y = (rnd(k * 71) - 0.5) * 683.;
        q.l(
            x,
            y,
            x + rnd(k + 47) * 3.,
            y - 0.5,
            1.2,
            crate::land::tint(paper, (k % 57) as i32 - 33),
        );
    }
    for k in [-124., 116.] {
        q.l(k - 4., -344., k + 2., 345., 4., 0xffb8b8b9);
        q.l(k, -344., k + 6., 345., 2., 0xffd6d6d6)
    }
    let mut c = q.at(-255., -281., 1.);
    c.word(0., -36., 19., 32., "N", K);
    c.ring(0., 0., 18., 1.3, G);
    c.ink("-25 0 25 0 M 0 -21 0 27", 1.4);
    c.solid("-6 4 0 -27 6 4 0 -3 Z", K);
}
pub fn chart(p: &mut Pen, f: &Fight, time: f32) -> Vec<(V, crate::game::Key)> {
    let pos = f.hero + BOOTS;
    let origin = V(360., 635.);
    if f.below {
        crate::basin::plan(&mut p.at(360., 635., 1.13), f);
        p.word(360., 973., 26., 481., "WEST AND EAST LADDERS", W);
        return vec![];
    }
    let mut q = p.at(origin.0, origin.1, 1.);
    q.wash = 0;
    let (name, goal) = closest(f);
    let scale = (263. / goal.0.abs().max(goal.1.abs() * 0.86).max(1.)).min(0.135);
    let end = goal * scale;
    let mut sites = Vec::new();
    sheet(&mut q);
    crate::prairie::line_map(&mut q, pos, scale, 275., 316.);
    for i in 0..31 {
        let x = rnd(554 + i) * 498. - 249.;
        let y = rnd(712 + i) * 588. - 294.;
        for j in 0..11 {
            let a = x + rnd(84 * i + j) * 28.;
            let h = y + rnd(38 * i + j) * 5.;
            q.l(a, h, a + 2., h - rnd(801 * i + j) * 6., 1., 0xff888888)
        }
    }
    for (j, cabin) in crate::prairie::RANCH.into_iter().enumerate() {
        let a = (cabin - pos) * scale;
        if a.0.abs() > 240. || a.1.abs() > 277. || scale < 0.12 {
            continue;
        }
        for s in [-1., 1.] {
            for k in 0..6 {
                let x = a.0 + s * (30. + 4.8 * k as f32);
                let y = a.1 + 12.;
                q.l(x, y, x + 9. * s, y + 31., 1.3, 0xff808080)
            }
        }
        let name = [
            "SUNDOWN",
            "NARROWS",
            "CROW HOUSE",
            "WINDROW",
            "GREY ACRES",
            "THISTLE",
        ][j];
        if (a - end).len() > 2. && a.len() > 85. && a.0.abs() < 219. && a.1.abs() < 254. {
            q.word(a.0, a.1 - 33., 16., 116., name, G)
        }
    }
    let dist = end.len();
    let dir = end.unit();
    for i in 2..((dist - 36.) / 10.) as i32 {
        let t = i as f32 * 10.;
        let v = dir * t + dir.normal() * (t * 0.032).sin() * 3.;
        q.l(v.0, v.1, v.0 + dir.0 * 4., v.1 + dir.1 * 4., 3., K)
    }
    let mut locate = |at: V, id: u8, found: bool| {
        let v = (at - pos) * scale;
        if v.0.abs() > 270. || v.1.abs() > 308. {
            return;
        }
        let target = (v - end).len() < 0.5;
        if found || (scale < 0.058 && !target) || v.len() < 12. {
            return;
        }
        let mut h = q.at(v.0, v.1, if target { 1.09 } else { 0.89 });
        if target {
            let radius = 33. + 1.52 * (time * 3.).sin();
            h.oval(0., 0., radius, radius - 0.8, 0xffeaeaed, 2.9, K);
            h.stroke(
                "-27 18 Q -9 46 24 26 Q 40 6 29 -12 M -34 1 Q -31 -35 7 -36",
                1.8,
                K,
            )
        }
        sign(&mut h, id);
        if (55..58).contains(&id) && !target && v.len() > 65. {
            q.word(
                v.0.clamp(-190., 190.),
                v.1 + if v.1 > 0. { -33. } else { 33. },
                15.,
                137.,
                CLAIMS[(id - 55) as usize],
                K,
            );
        }
        if (10..55).contains(&id) && scale > 0.11 && v.len() > 92. && !target {
            let text = crate::homestead::TOWNS[(id - 10) as usize].2;
            let y = if v.1 < -233. { 36. } else { -36. };
            let x = v.0.clamp(-218., 218.);
            q.word(x, v.1 + y, 17., 118., text, K);
        }
        sites.push((
            origin + v,
            crate::game::Key::Pin(at.0.round() as i32, at.1.round() as i32, id),
        ))
    };
    survey(pos, 3, |a| {
        if watch(a) && (f.t.ambush || f.t.horde) {
            return;
        }
        if a.kind < 4 || a.kind >= 64 {
            locate(
                a.at,
                symbol(a),
                (a.id.2 < 40 || a.kind >= 64) && f.bag.opened.contains(&a.id),
            )
        }
    });
    for (i, r) in crate::prairie::RANCH.into_iter().enumerate() {
        locate(r, 4 + i as u8, false)
    }
    for i in 0..8 {
        let (a, k) = crate::basin::pin(i);
        locate(a, k, false);
    }
    // Edge arrows keep distant homesteads reachable without shrinking
    // the local survey. Leave the nearest sign when bearings coincide.
    let mut edge: Vec<V> = vec![];
    let mut ranches = crate::prairie::RANCH.map(|v| ((v - pos).len(), v));
    ranches.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, ranch) in ranches {
        let d = (ranch - pos) * scale;
        if d.0.abs() <= 270. && d.1.abs() <= 308. {
            continue;
        }
        let v = d * (262. / d.0.abs().max(d.1.abs() * 0.88));
        if edge.iter().any(|&e| (e - v).len() < 52.) {
            continue;
        }
        edge.push(v);
        let j = crate::prairie::nearest(ranch).0;
        sign(&mut q.at(v.0, v.1, 0.74), 4);
        q.pose(v.0, v.1, 1., 1., d.angle())
            .solid("17 -5 28 0 17 5 Z", K);
        sites.push((
            origin + v,
            crate::game::Key::Pin(ranch.0 as i32, ranch.1 as i32, 4 + j as u8),
        ));
    }
    for e in &f.foes {
        let v = (e.p - pos) * scale;
        if v.0.abs() < 270. && v.1.abs() < 308. && f.revealed(e.p) && e.active() {
            q.dot(v.0, v.1, 4., K);
            q.dot(v.0, v.1, 1., W)
        }
    }
    q.dot(0., 0., 13.5, W);
    q.dot(0., 0., 9.3, K);
    let dy = if end.1 > 0. && end.0.abs() < 37. {
        -32.
    } else {
        32.
    };
    q.word(0., dy, 19., 66., "YOU", K);
    q.text(0., 479., 33., 443., name, crate::dusk::BONE, 0., 1.9);
    let direction = ["E", "SE", "S", "SW", "W", "NW", "N", "NE"]
        [((goal.angle() / 0.785398).round() as i32).rem_euclid(8) as usize];
    q.word(
        0.,
        531.,
        23.,
        431.,
        &format!(
            "{} PACES   /   {}",
            (goal.len() / 20.).ceil() as u32,
            direction
        ),
        crate::dusk::FOG,
    );
    let hint = if f.bag.pin.is_some() {
        "TRAIL MARKED"
    } else {
        "TAP A LANDMARK TO MARK THE TRAIL"
    };
    q.word(0., 651., 21., 570., hint, crate::dusk::FOG);
    let spent = crate::homestead::TOWNS
        .iter()
        .enumerate()
        .any(|(id, &(i, j, n))| n == name && f.bag.opened.contains(&(i, j, 40 + id as u8)));
    let find = watch_label(name, f.t.wave);
    let reward = if let Some(label) = find.as_deref() {
        label
    } else if let Some(e) = crate::perch::BOOK.iter().find(|e| e.0 == name) {
        crate::perch::BENEFIT[e.1 as usize]
    } else if spent {
        "TOWN SEARCHED"
    } else {
        match name {
            "RATTLE END" => "HAUNTED DEPOT  /  WEAPONS",
            "VEIL" => "GHOST MILL  /  ATTACHMENTS",
            "LAST PSALM" => "RUINED CHAPEL  /  HEALING",
            "BLACK PIT" => "COAL MINE  /  WEAPONS",
            "DEAD AIR" => "RELAY  /  ATTACHMENTS",
            "MERCY" => "INFIRMARY  /  HEALING",
            "CINDER" => "DEPOT  /  WEAPONS",
            "LOW BELL" => "WORKSHOP  /  ATTACHMENTS",
            "SALT CREEK" => "APOTHECARY  /  HEALING",
            "CACHE" => "GOLD OR A KEEPSAKE",
            "NINE GRAVES" => "ATTACHMENTS",
            "LONGHORN" => "WEAPONS",
            "WHALE FALL" => "HEALING",
            _ => "SHELTER AND SAVING",
        }
    };
    q.word(0., 588., 24., 492., reward, crate::dusk::BONE);

    sites
}
pub fn vista(p: &mut Pen, t: f32, n: u32) {
    let mut m = Model::new();
    let i = n.saturating_sub(1) as usize % 3;
    match i {
        1 => {
            for j in 0..7 {
                let mut stone = Model::new();
                relic(&mut stone, 11 + j % 3, j as u32 + 31, t);
                let mut q = p.at(j as f32 * 83. - 248., (j as f32 * 5.).sin() * 52., 1.97);
                stone.shadow(&mut q, 323, 0.);
                stone.draw(&mut q, j as u32 + 82, t, false, 0.);
            }
        }
        _ => {
            relic(&mut m, if i == 0 { 10 } else { 14 }, 107, t);
            let mut q = p.at(0., 0., 1.79);
            m.shadow(&mut q, 717, 0.);
            m.draw(&mut q, 717, t, false, 0.);
        }
    }
}

pub const BONUS: [&str; 4] = [
    "SOCK  +12% SPEED",
    "HAT  +12% DAMAGE",
    "CIGAR  -16% RELOAD",
    "COIN  +25% GOLD",
];

// Two offset pencil passes. The cuff and heel are drawn on the sock,
// the brim overlaps the crown, and ash breaks off the rolled leaf.
pub fn keepsake(p: &mut Pen, k: u8, angle: f32) {
    let a = angle.sin();
    let tilt = (angle * 0.53).sin();
    let mut q = p.pose(0., 0., 0.88 + 0.12 * angle.cos().abs(), 1., a * 0.18 - 0.18);
    let p = &mut q;
    let mut draw = |body: &str, detail: &str| {
        let mut offset = p.at(-1.3 + tilt * 0.7, 0.82, 1.02);
        offset.stroke(body, 1.46, G);
        p.path(body, W, 2.85, K);
        p.ink(detail, 1.84);
    };
    match k {
        1 => {
            draw("-20 -35 Q -6 -29 8 -36 10 -24 8 -22 Q 4 -6 10 6 25 7 Q 38 10 31 23 Q 26 30 14 30 -6 30 Q -25 33 -20 13 -17 -22 -20 -24 Z","-18 -24 Q -6 -19 9 -25 M -16 -19 Q 0 -15 6 -21 M -14 -32 -13 -24 M -9 -32 -8 -23 M -4 -32 -3 -24 M 1 -32 1 -23 M 5 -32 5 -26 M 18 8 Q 12 17 18 29 M -19 9 Q -5 11 -9 29 M -4 2 2 -4 M -3 8 3 1 M -13 2 -11 -9");
            p.solid(
                "-18 12 Q -7 12 -10 29 Q -22 28 -18 12 M 21 9 Q 38 11 29 23 Q 25 28 19 28 Q 15 17 21 9",
                K,
            );
            p.stroke("20 19 25 13 M 21 23 29 15 M -16 22 -11 15", 1.36, W)
        }
        2 => {
            draw(
                "-24 5 Q -23 -13 -16 -23 Q -13 -29 -3 -21 Q 12 -31 17 -22 Q 22 -10 23 8 Q 0 27 -24 5 Z",
                "-16 -16 Q -12 -10 -13 -2 M -8 -21 Q 3 -13 12 -21 M 13 -13 17 -4",
            );
            p.solid("-23 -2 Q -9 4 21 -2 23 10 -24 9 Z", K);
            p.path(
                "-46 -2 Q -29 10 -1 6 Q 28 10 43 -4 Q 45 11 32 17 Q 4 27 -27 18 Q -45 15 -46 -2 Z",
                W,
                2.73,
                K,
            );
            p.ink(
                "-41 7 Q -33 12 -16 12 M 0 17 Q 28 16 38 7 M -32 13 -29 10 M -27 15 -24 11",
                1.53,
            )
        }
        3 => {
            draw("-37 1 Q -29 -3 17 -10 33 -10 Q 39 -6 33 7 Q -10 16 -28 15 -37 10 Z","-29 1 -26 14 M -24 1 -14 13 M -18 -1 -10 8 M 7 -7 15 9 M 21 -9 28 6 M 29 -9 Q 23 -6 29 7 M 31 -5 32 4");
            p.solid("-9 -3 2 -6 7 11 -4 13 Z M 29 -8 Q 38 -7 33 6 29 6 Z", K);
            p.stroke("-6 3 -2 8 1 1 -3 0 Z", 1.2, W);
            p.quad((33., -13.), (48. + tilt * 5., -25.), (26., -27.), 1.95, G);
            p.quad((26., -27.), (17., -32.), (35. + tilt * 9., -41.), 1.7, G);
            p.ink("37 -9 40 -13 M 40 -5 46 -7 M 37 6 44 9", 1.93)
        }
        _ => {
            for j in 0..if k == 0 { 3 } else { 1 } {
                let mut coin = p.pose(
                    if k == 0 { [-11., 12., 2.][j] } else { 0. },
                    if k == 0 { [7., 7., -10.][j] } else { 0. },
                    if k == 0 { 0.7 } else { 1. },
                    if k == 0 { 0.7 } else { 1. },
                    j as f32 * 0.37,
                );
                coin.path(
                    "-25 1 C -26 -35 26 -37 30 -2 Q 33 23 10 28 Q -20 33 -25 1 Z",
                    K,
                    2.,
                    K,
                );
                coin.path(
                    "-29 -2 C -31 -36 22 -42 25 -7 C 31 27 -20 40 -29 -2 Z",
                    W,
                    2.33,
                    K,
                );
                coin.ink(
                    "-22 -1 Q -23 -20 -3 -24 M 1 -25 Q 19 -22 20 -4 M -21 6 Q -18 21 1 20 Q 12 18 18 7",
                    1.69,
                );
                coin.solid(
                    "-3 -19 2 -7 16 -7 6 2 10 14 -2 7 -14 15 -10 1 -20 -6 -7 -7 Z",
                    K,
                );
                coin.stroke(
                    "25 5 28 8 M 23 10 26 13 M 19 15 22 18 M 15 20 17 23 M 9 23 10 25",
                    1.36,
                    W,
                )
            }
        }
    }
}
pub fn reveal(p: &mut Pen, f: &Fight) {
    let b = &f.bag;
    if b.timer <= 0. {
        return;
    }
    let t = 2.3 - b.timer;
    let launch = smooth(0.11, 0.69, t);
    if launch < 0.03 {
        return;
    }
    let leave = smooth(1.8, 2.3, t);
    let travel = smooth(0.2, 1.57, t) * 0.94 + 0.06 * leave;
    let lift = launch * 246. + (launch * std::f32::consts::PI).sin() * 42. + (t * 6.).sin() * 5.;
    let v = b.from + (f.hero + BOOTS - b.from) * travel - V(0., lift * (1. - 0.84 * leave));
    let mut q = p.at(v.0, v.1, launch * (1. - leave * 0.94));
    let spin = 0.23 + (1. - smooth(0.12, 1.04, t)) * 5.6 + (t * 5.).sin() * 0.08;
    let k = b.reveal;
    if t < 1.21 {
        let v = (1. - smooth(0.62, 1.21, t)) * launch;
        for sign in [-1., 1.] {
            let mut r = q.pose(sign * 70., -23., sign * v, v, -0.12 * sign);
            r.ink("0 -7 9 -22 M 5 -1 26 -9 M 5 5 16 9", 2.74);
        }
    }
    let name = match k {
        5..=36 => {
            let i = k as usize - 5;
            crate::cast::gun(
                &mut q.pose(-20., 0., 2., 2., -0.15 + spin.sin() * 0.24),
                i,
                0.,
                0,
            );
            crate::book::GUNS[i].name
        }
        37.. => {
            let i = k as usize - 37;
            crate::props::part(&mut q.pose(0., 0., 2., 2., spin), i);
            crate::book::PARTS[i].0
        }
        _ => {
            keepsake(&mut q.at(0., 0., 1.6), k, spin);
            if k == 0 {
                ""
            } else {
                BONUS[k as usize - 1]
            }
        }
    };
    if t > 0.5 && t < 1.97 && name != "" {
        let w = (name.len() as f32 * 8. + 14.).min(196.);
        for j in 0..4 {
            q.l(
                -w + j as f32 * 4.,
                -94. + 9. * j as f32,
                w - 9. + rnd(j) * 9.,
                -96. + 9. * j as f32,
                16.,
                K,
            );
        }
        q.word(0., -82., 23., w * 1.81, name, W);
    }
}

fn bounty(find: usize, wave: u32) -> u32 {
    [19, 23, 27][find] + (wave / 3).min(10) * 2
}
pub(crate) fn watch_label(name: &str, wave: u32) -> Option<String> {
    let j = CLAIMS.iter().position(|&s| s == name)?;
    let threat = ["OUTLAW GANG", "THE TURNED", "WIREWORMS"][j];
    Some(format!("{threat}   /   {} GOLD", bounty(j, wave)))
}
const CLAIMS: [&str; 3] = ["PAYROLL", "BURIED GOLD", "WORM WOOD"];
const GROVE: [(f32, f32); 5] = [
    (-185., 62.),
    (-83., -141.),
    (159., -101.),
    (207., 94.),
    (-21., 209.),
];
pub const SENTRY: u32 = 800;
fn watch(a: Place) -> bool {
    (35..=37).contains(&a.id.2)
}
fn defend(f: &mut Fight, site: Place) {
    let n = f.foes.len();
    let seq = f.spawned;
    let toll = site.id == (1, -1, 36);
    if toll {
        f.cues.push(Cue::Snarl(-42, 8));
    }
    match site.id.2 {
        35 => f.posse(3),
        36 => {
            for j in 0..8 {
                f.turned(4 + (j % crate::revenant::COUNT) as u8)
            }
        }
        _ => {
            for _ in 0..GROVE.len() {
                f.spawn(1)
            }
        }
    }
    f.spawned = seq;
    for (i, e) in f.foes[n..].iter_mut().enumerate() {
        let a = i as f32 * 2.4;
        let offset = if site.id.2 == 37 {
            let (x, y) = GROVE[i];
            let r = V(x, y);
            r + (site.at + r - f.hero).unit() * 74.
        } else {
            V(a.cos(), a.sin()) * (142. + i as f32 * 10.)
        };
        e.id = SENTRY + i as u32 * 8 + if site.id.2 == 37 { 7 } else { i as u32 % 6 };
        e.p = f.hunt.slide(site.at + offset - BOOTS, e.radius());
        e.checkpoint = e.p;
        e.cuts = [[e.p; 2]; 10];
        e.dir = (f.hero - e.p).unit();
        e.max *= if site.id.2 == 35 { 1.85 } else { 1.17 };
        e.hp = e.max;
        e.born = 0.36 + i as f32 * 0.057;
        e.lurk = if site.id.2 == 37 {
            5.8 + i as f32 * 0.25
        } else {
            0.
        };
    }
    f.bag.watching = Some(site.id);
}

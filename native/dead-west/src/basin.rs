//! A navigable region. The atlas and the world share landmarks and coordinates.
use crate::{ink::*, plant::BOOTS, range::*};
pub const SITES: [(&str, V); 20] = [
    ("WEST SHAFT", V(-680., -1120.)),
    ("IRON RIDGE", V(950., -1340.)),
    ("BLACKWATER", V(2040., -502.)),
    ("CROW RANCH", V(-2080., -940.)),
    ("GOLD WAGON", V(1560., 885.)),
    ("BURNT ACRES", V(-1840., 1710.)),
    ("THE CROSSING", V(-10., -546.)),
    ("SUNDOWN", V(0., 930.)),
    ("THE DEEP", V(135., -1640.)),
    ("BLACK PINES", V(-3370., 180.)),
    ("RUSTWATER", V(-1360., -2670.)),
    ("WRECK NO 9", V(1290., -2860.)),
    ("ASH STATION", V(4350., -3160.)),
    ("LONG HORN", V(-4310., -2120.)),
    ("DEAD AIR", V(4340., 2880.)),
    ("PALE ROW", V(-4120., 3290.)),
    ("TIN CHAPEL", V(2430., -1560.)),
    ("HOLLOW TREE", V(620., 2890.)),
    ("NORTH DEPOT", V(-830., -4940.)),
    ("COLD HEARTH", V(-3520., 1470.)),
];
pub const DETAIL: [&str; 20] = [
    "WEST ENTRANCE / FOLLOW THE RAIL",
    "EAST SHAFT / HIGH COUNTRY",
    "FLOODED GROUND / REED BEDS",
    "OUTLAWS GUARD THE FARM PAYROLL",
    "TWO DEAD HORSES / GUARDED GOLD",
    "A BROKEN MILL IN THE CORN",
    "PERCH STATION / TWO MINE LINES",
    "HOME RANCH / BANK YOUR GOLD",
    "UNDERGROUND / TWO WAYS OUT",
    "OLD TIMBER / FOLLOW THE WESTERN ROAD",
    "THE LAST DROP / DRINKS FOR GOLD",
    "DERAILED / CLEAR THE DEAD FOR GEAR",
    "EAST PLATFORM / ABANDONED FREIGHT",
    "OUTLAW RANGE / CORN AND PAYROLL",
    "BURNT TOWN / RAID THE LOCKER",
    "SOUTHERN CORN / HAUNTED FARM",
    "BROKEN BELFRY / TURNED CHOIR",
    "THE DRY WELL / DRINKS FOR GOLD",
    "THE END OF THE LINE / LOST KIT",
    "CHARRED CABINS / WATCH THE PINES",
];
fn point(i: usize) -> V {
    START + SITES[i].1
}
pub fn pin(i: usize) -> (V, u8) {
    let i = if i == 8 { 0 } else { i };
    (point(i), 96 + i as u8)
}
pub fn landing(w: u32) -> V {
    match ((w - 1) / 10) % 3 {
        0 => START,
        1 => point(2) + V(-55., 111.),
        _ => point(1) + V(-104., 120.),
    }
}
pub fn seen(f: &Fight) -> u32 {
    if f.below {
        return 1 << 8;
    }
    (0..SITES.len())
        .filter(|i| *i != 8)
        .filter(|&i| (point(i) - f.hero - BOOTS).len() < 258.)
        .fold(0, |m, i| m | 1 << i)
}
const ROADS: [(usize, usize); 10] = [
    (0, 3),
    (3, 9),
    (9, 5),
    (5, 7),
    (7, 4),
    (4, 2),
    (2, 1),
    (1, 6),
    (0, 6),
    (6, 7),
];
pub fn symbol(q: &mut Pen, i: usize, c: u32) {
    if i == 9 {
        q.stroke(
            "0 -20 -9 -7 -4 -8 -15 7 0 5 14 7 5 -8 10 -7 0 -20 M 0 4 0 16",
            3.,
            c,
        );
        return;
    }
    q.stroke(
        match i {
            0 | 1 | 8 => "-16 14 -11 -12 12 -12 16 15 M -17 -6 18 -6 M -6 16 -4 2 4 2 7 16",
            2 => "-18 2 Q -9 -4 0 2 Q 8 8 17 2 M -15 12 12 12 M -7 -1 -9 -16 M -2 -2 5 -14",
            4 => "-18 -10 -13 5 13 5 18 -9 -18 -10 M -10 8 -10 14 M 10 8 10 14",
            6 => "-14 -14 13 14 M -13 14 14 -14 M 0 18 0 0",
            _ => "-18 -2 0 -17 17 -1 M -12 -5 -12 13 12 13 12 -5 M -3 12 -4 1 4 1 4 12",
        },
        3.7,
        c,
    )
}
// Each open cell spans a little over four rider widths. Route planning and
// collision use exactly the same floor plan as the printed lamp map.
const PLAN: [&[u8; 11]; 9] = [
    b"###########",
    b"#...#....E#",
    b"#.#.#.###.#",
    b"#.#.......#",
    b"#.#.....#.#",
    b"#.......#.#",
    b"###.#.###.#",
    b"#W....#...#",
    b"###########",
];
const T: f32 = 368.;
const GATES: [usize; 2] = [78, 20];
fn wall(i: usize) -> bool {
    i >= 99 || PLAN[i / 11][i % 11] == b'#'
}
fn mid(i: usize) -> V {
    START + V((i % 11) as f32 - 5., (i / 11) as f32 - 4.) * T
}
fn cell(a: V) -> usize {
    let d = (a - START) * (1. / T);
    ((d.1.round() + 4.).clamp(0., 8.) as usize) * 11 + (d.0.round() + 5.).clamp(0., 10.) as usize
}
pub fn slide(mut a: V, pad: f32, half: f32) -> V {
    let i = cell(a);
    if wall(i) {
        return mid((12..87)
            .filter(|&j| !wall(j))
            .min_by_key(|&j| (mid(j) - a).len() as u32)
            .unwrap());
    }
    for j in [i - 11, i + 11, i - 1, i + 1, i - 12, i + 12, i - 10, i + 10] {
        if !wall(j) {
            continue;
        }
        let v = a - mid(j);
        let dx = T * 0.5 + pad - v.0.abs();
        let dy = T * 0.5 + pad + half - v.1.abs();
        if dx > 0. && dy > 0. {
            if dx < dy {
                a.0 += v.0.signum() * dx
            } else {
                a.1 += v.1.signum() * dy
            }
        }
    }
    a
}
pub fn trace(a: V, b: V, pad: f32) -> Option<V> {
    let mut hit = 1.01f32;
    let d = b - a;
    let lo = cell(V(a.0.min(b.0) - pad, a.1.min(b.1) - pad));
    let hi = cell(V(a.0.max(b.0) + pad, a.1.max(b.1) + pad));
    for y in lo / 11..=hi / 11 {
        for x in lo % 11..=hi % 11 {
            let j = y * 11 + x;
            if !wall(j) {
                continue;
            }
            let r = a - mid(j);
            let h = T * 0.5 + pad - 0.02;
            let (mut near, mut far) = (0f32, 1f32);
            for (p, v) in [(r.0, d.0), (r.1, d.1)] {
                if v.abs() < 0.00001 {
                    if p.abs() > h {
                        far = -1.
                    }
                    continue;
                }
                let (s, e) = ((-h - p) / v, (h - p) / v);
                near = near.max(s.min(e));
                far = far.min(s.max(e));
            }
            if near <= far {
                hit = hit.min(near)
            }
        }
    }
    (hit <= 1.).then_some(a + d * hit)
}
pub fn path(a: V, b: V, pad: f32) -> Option<V> {
    if trace(a, b, pad).is_none() {
        return None;
    }
    let (start, dest) = (cell(a), cell(b));
    if start == dest || wall(start) || wall(dest) {
        return None;
    }
    let mut parent = [0; 99];
    let mut q = [0usize; 99];
    q[0] = dest;
    parent[dest] = dest;
    let mut end = 1;
    let mut k = 0;
    while k < end {
        let i = q[k];
        k += 1;
        for j in [i - 11, i + 11, i + 1, i - 1] {
            if parent[j] > 0 || wall(j) {
                continue;
            }
            parent[j] = i;
            if j == start {
                let next = mid(i);
                return Some(if trace(a, next, pad).is_some() {
                    mid(start)
                } else {
                    next
                });
            }
            q[end] = j;
            end += 1;
        }
    }
    None
}
#[cfg(feature = "proof")]
pub fn proof_tile(i: usize) -> V {
    mid(i)
}
pub fn gate(f: &Fight) -> Option<usize> {
    if guardian(f).is_some()
        || f.caught.is_some()
        || f.done > 0.
        || f.dead > 0.
        || f.t.horde
        || f.t.ambush
        || f.bag.watching.is_some()
    {
        return None;
    }
    (0..2).find(|&i| ((if f.below { mid(GATES[i]) } else { point(i) }) - f.hero - BOOTS).len() < 208.)
}
pub fn floor(f: &mut Fight, below: bool) {
    f.below = below;
    f.terrain = Default::default();
    f.hunt = Default::default();
    f.terrain.below = below;
    f.hunt.below = below;
}
pub fn spawn(cam: V, n: u32) -> V {
    let mut best = (1e9f32, mid(16));
    for i in 12..87 {
        if wall(i) || mid(i).on_screen(cam, 205.) {
            continue;
        }
        let score = (mid(i) - cam).len() + rnd(n.wrapping_add(i as u32)) * 652.;
        if score < best.0 {
            best = (score, mid(i))
        }
    }
    best.1 + V(rnd(n) * 98. - 49., rnd(n ^ 93) * 108. - 54.)
}
pub fn travel(f: &mut Fight, i: usize) {
    let below = !f.below;
    floor(f, below);
    let goal = if below {
        mid(GATES[i]) - BOOTS
    } else {
        point(i) + V(0., 116.) - BOOTS
    };
    f.terrain.refresh(goal, &f.t, f.ground);
    f.hunt.build(goal, &f.t, f.ground, true);
    f.hero = f.terrain.rider(goal);
    f.stable();
    f.camera = f.hero;
    f.push = ZERO;
    f.velocity = ZERO;
    f.target = None;
    f.rooks.clear();
    f.loose.clear();
    f.bag.timer = 0.;
    if f.bag.pin.is_some_and(|(_, k)| k == 96 + i as u8) {
        f.bag.pin = None;
    }
    f.shots.clear();
    f.incoming.clear();
    f.fx.clear();
    f.falls.clear();
    f.traces.clear();
    f.stains.clear();
    f.nests.clear();
    f.last_pose.clear();
    f.meal = None;
    f.settle_roots();
    for e in &mut f.foes {
        let at = if below {
            spawn(f.hero, e.id)
        } else {
            f.hunt.slide(f.hero + V::dir(rnd(e.id) * 6.28) * 1320., 75.)
        };
        e.saddle = None;
        e.p = at;
        e.checkpoint = at;
        e.vel = ZERO;
        e.motion = Default::default();
        e.soles = Default::default();
        e.cuts = [[at; 2]; 10];
        e.samples = 0;
        e.lurk = 0.;
        e.dir = (f.hero - at).unit();
    }
}

const LODES: [usize; 3] = [14, 34, 84];
pub fn treasure(f: &mut Fight, d: f32) {
    if !f.bag.opened.contains(&DEEPCLEAR)
        && (f.hero + BOOTS - START).len() < 560.
        && f.boss == 0
        && !f.t.horde
        && !f.t.ambush
        && !f.foes.iter().any(|e| e.id == KEEPER)
    {
        let n = f.spawned;
        f.spawn(7 + ((f.t.wave - 1) / 10 % 3) as usize);
        f.spawned = n;
        let e = f.foes.last_mut().unwrap();
        let bearing = if (f.hero - START).len() < 1. {
            V(0., 1.)
        } else {
            (f.hero - START).unit()
        };
        place(e, KEEPER, START - bearing * 390., f.hero);
        e.hp *= 0.76;
        e.max = e.hp;
        e.wait = 1.4;
        f.cues.push(Cue::Voice(0, e.timbre(), 1));
    }
    if f.bag.opened.contains(&DEEPCLEAR) && (f.hero + BOOTS - START).len() < 125. {
        claim(f, START, 231, true);
    }

    f.bag.timer = (f.bag.timer - d).max(0.);
    for i in LODES {
        let key = (0, 0, 100 + i as u8);
        if (f.hero + BOOTS - mid(i)).len() < 104. && f.bag.opened.insert(key) {
            let amount = 6 + f.t.wave / 5;
            f.bag.coins += amount;
            f.t.cash += amount;
            f.cues.push(Cue::Gift);
            f.bag.from = mid(i);
            f.bag.last = Some(key);
            f.bag.reveal = 0;
            f.bag.timer = 1.6;
        }
    }
}
pub fn plan(p: &mut Pen, f: &Fight) {
    p.path("-268 -218 258 -224 263 211 -259 222 Z", K, 6., W);
    for i in 12..87 {
        if wall(i) {
            continue;
        }
        let v = (mid(i) - START) * (52. / T);
        for j in [i + 1, i + 11] {
            if !wall(j) {
                let b = (mid(j) - START) * (52. / T);
                p.line((v.0, v.1), (b.0, b.1), 25., 0xffbcbaba);
            }
        }
    }
    for i in GATES {
        let v = (mid(i) - START) * (52. / T);
        let mut r = p.at(v.0, v.1, 1.);
        r.dot(0., 0., 24., W);
        symbol(&mut r, 0, K);
    }
    for i in LODES {
        if !f.bag.opened.contains(&(0, 0, 100 + i as u8)) {
            let a = (mid(i) - START) * (52. / T);
            p.ring(a.0, a.1, 14., 6., W)
        }
    }
    if !f.bag.opened.contains(&DEEPCLEAR) {
        p.solid("-16 -8 -8 -2 0 -18 9 -2 17 -8 12 11 -12 11 Z", K);
    }
    let a = (f.hero + BOOTS - START) * (52. / T);
    p.dot(a.0, a.1, 17., K);
    p.dot(a.0, a.1, 11., W);
}
fn track(p: &mut Pen, a: V, b: V) {
    let axis = (b - a).unit();
    let perp = axis.normal();
    for i in 0..((b - a).len() / 42.) as usize {
        let v = a + axis * (42. * i as f32);
        let l = v - perp * 48.;
        let r = v + perp * 50.;
        p.l(l.0, l.1, r.0, r.1, 11., 0xff5d5b5d);
        p.l(l.0, l.1 - 3., r.0, r.1 - 3., 1.5, 0xffaba9a7);
    }
    for d in [-31., 31.] {
        let v = a + perp * d;
        let u = b + perp * d;
        p.l(v.0, v.1, u.0, u.1, 6., K);
        p.l(v.0 - 2., v.1, u.0 - 2., u.1, 2., 0xffaaa9ab)
    }
}
pub fn mine(p: &mut Pen, f: &Fight) {
    for i in 0..99 {
        let a = mid(i);
        if !a.on_screen(f.camera, 255.) {
            continue;
        }
        let mut q = p.at(a.0, a.1, 1.);
        if wall(i) {
            q.solid("-186 -186 186 -186 186 186 -186 186 Z", 0xff131417);
            for j in 0..52u32 {
                let n = i as u32 * 79 + j;
                let x = rnd(n) * 344. - 172.;
                let y = rnd(n + 302) * 315. - 158.;
                q.l(
                    x - 19.,
                    y + 31.,
                    x + 26.,
                    y - 35.,
                    rnd(n + 53) * 5.,
                    0xff27272b,
                )
            }
            continue;
        }
        let gallery = |n: usize| (3..=5).contains(&(n / 11)) && (4..=6).contains(&(n % 11));
        for j in [i + 1, i + 11] {
            if !wall(j) && !(gallery(i) && gallery(j)) {
                track(p, a, mid(j));
            }
        }
        if i == 49 {
            for j in 0..73 {
                let d = V::dir(j as f32 * 0.086);
                let pt = d * (155. + rnd(45 + j) * 88.);
                let t = pt + d.normal() * (14. + rnd(j) * 14.);
                p.l(
                    a.0 + pt.0,
                    a.1 + pt.1,
                    a.0 + t.0,
                    a.1 + t.1,
                    1.5 + 3. * rnd(j),
                    0xff48464b,
                );
            }
            if !f.bag.opened.contains(&DEEPCLEAR) {
                let mut q = p.at(a.0, a.1, 1.);
                q.solid("-58 -36 -13 -4 0 -69 20 -13 60 -41 43 26 11 49 -27 32 Z", K);
                for j in [-1., 1.] {
                    q.dot(j * 15., 9., 4. + (f.time * 4.).sin(), W)
                }
            } else {
                cache(p, f, START, 231, true)
            }
        }
        crate::homestead::wild::tunnel(
            p,
            f,
            a,
            i as u32,
            [wall(i - 11), wall(i + 1), wall(i + 11), wall(i - 1)],
            GATES.contains(&i),
            LODES.contains(&i) && !f.bag.opened.contains(&(0, 0, 100 + i as u8)),
        );
    }
}
pub fn reserved(a: V) -> bool {
    [
        (0, 635.),
        (1, 566.),
        (2, 725.),
        (3, 1060.),
        (4, 540.),
        (5, 1080.),
        (9, 860.),
        (10, 650.),
        (11, 923.),
        (12, 770.),
        (13, 1530.),
        (14, 948.),
        (15, 1230.),
        (16, 615.),
        (17, 600.),
        (18, 795.),
        (19, 630.),
    ]
    .iter()
    .any(|&(i, r)| (a - point(i)).len() < r)
}
pub fn surface(p: &mut Pen, f: &Fight) {
    relief(p, f);
    for (i, _, kit) in GUARDS {
        if point(i).on_screen(f.camera, 150.)
            && f.bag.opened.contains(&(0, 0, 191 + i as u8))
            && !defended(f, i)
        {
            cache(p, f, point(i), 210 + i as u8, kit)
        }
    }
    for (a, b) in ROADS {
        let v = point(a);
        let w = point(b);
        for j in 0..65 {
            let u = j as f32 / 65.;
            let pt = v + (w - v) * u;
            if !pt.on_screen(f.camera, 55.) {
                continue;
            }
            for s in [-1., 1.] {
                let q = pt + (w - v).unit().normal() * (s * 25. + 4. * rnd(j));
                let r = q + (w - v) * 0.013;
                p.l(q.0, q.1, r.0, r.1, 1.6, 0xff868484)
            }
        }
    }
    for i in 0..7 {
        let a = point(i);
        if !a.on_screen(f.camera, 1070.) {
            continue;
        }
        let mut q = p.at(a.0, a.1, 1.);
        match i {
            0 | 1 => track(&mut q, V(0., -78.), V(29., 354.)),
            2 => {
                for j in 0..37 {
                    let x = rnd(j) * 1540. - 770.;
                    let y = rnd(j + 488) * 1530. - 765.;
                    if (a + V(x, y) - point(1)).len() < 428. || !(a + V(x, y)).on_screen(f.camera, 235.)
                    {
                        continue;
                    }
                    let mut c = q.at(x, y, 0.8 + rnd(j + 25));
                    // Thread bare earth between the reeds. No opaque flat water decal.
                    for k in 0..45 {
                        let z = j * 93 + k;
                        let x = (rnd(z) - 0.5) * 188.;
                        let y = (rnd(z + 120) - 0.5) * 48. * (1. - x.abs() / 110.).sqrt();
                        c.l(
                            x - 7.,
                            y,
                            x + 7. + rnd(z + 73) * 13.,
                            y + 1.5 - rnd(z) * 3.,
                            0.9 + rnd(z + 7) * 2.6,
                            if k % 3 == 1 { 0xff878688 } else { 0xffa3a1a0 },
                        )
                    }
                    for k in 0..12 {
                        let l = rnd(j * 25 + k) * 154. - 78.;
                        let h = rnd(j * 95 + k) * 37. - 17.;
                        c.l(l - 13., h, l + 23., h - 1., 1., 0xffc8c8c8)
                    }
                    for k in 0..14 {
                        let n = j * 41 + k;
                        let x = 45. + rnd(n) * 65.;
                        let d = (f.time * 1.7 + x * 0.07).sin() * 7.;
                        let h = rnd(54 + n) * 71. + 24.;
                        c.quad((x, 4.), (x + 12., -16.), (x + d, -h), 2.6, K);
                    }
                }
            }
            _ => {}
        }
    }
}

// Only the isolated reed beds slow movement. The road south is dry.
pub fn wet(feet: V) -> bool {
    let b = feet - point(2);
    if b.len() > 883. {
        return false;
    }
    for j in 0..37 {
        let x = rnd(j) * 1540. - 770.;
        let y = rnd(j + 488) * 1530. - 765.;
        if (point(2) + V(x, y) - point(1)).len() < 428. {
            continue;
        }
        let scale = 0.8 + rnd(j + 25);
        let u = (b.0 - x) / (105. * scale);
        let v = (b.1 - y) / (26. * scale);
        if u * u + v * v < 1. {
            return true;
        }
    }
    false
}
fn relief(p: &mut Pen, f: &Fight) {
    if f.hero.on_screen(f.camera, 100.) && wet(f.hero + BOOTS) && f.run > 0.1 {
        let foot = f.hero + BOOTS;
        for j in 0..3 {
            let z = (f.time * 1.75 + j as f32 / 3.).fract();
            let x = foot - f.velocity * (z * 0.143);
            let mut r = p.pose(x.0, x.1, 1. + z, 0.28 + 0.29 * z, 0.);
            r.stroke(
                "-26 -8 Q -30 15 7 19 Q 19 18 23 12 M 22 -12 Q 12 -20 -5 -15",
                2.7 * (1. - z),
                W,
            )
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        book::Save,
        game::{Game, Key as B, Scene},
    };
    #[test]
    fn routes_are_connected_and_walls_stop_movement_and_sight() {
        for i in 0..99 {
            if wall(i) {
                continue;
            }
            for target in [78, 20, 14, 34, 84] {
                let mut p = mid(i);
                for _ in 0..60 {
                    if p == mid(target) {
                        break;
                    }
                    let next = path(p, mid(target), 61.).unwrap_or(mid(target));
                    assert!(trace(p, next, 61.).is_none());
                    assert_ne!(p, next);
                    p = next
                }
                assert_eq!(p, mid(target));
            }
        }
        let p = mid(12);
        assert!(trace(p, mid(16), 1.).is_some());
        assert_ne!(slide(p - V(126., 135.), 34., 39.), p - V(126., 135.));
    }
    #[test]
    fn shaft_buttons_work_both_ways_and_preserve_combat_and_loot() {
        for entry in 0..2 {
            let mut g = Game::new(Save::default(), 222);
            g.act(B::Ride);
            g.f.hero = point(entry) - BOOTS;
            g.f.spawn(2);
            let hp = g.f.foes[0].hp;
            let tap = V(360., 1372.);
            g.down(tap);
            g.up(tap);
            assert!(g.f.below);
            assert_eq!(gate(&g.f), Some(entry));
            for i in LODES {
                g.f.hero = mid(i) - BOOTS;
                treasure(&mut g.f, STEP);
                treasure(&mut g.f, STEP)
            }
            assert_eq!(g.f.bag.coins, 18);
            g.f.hero = mid(GATES[1 - entry]) - BOOTS;
            g.down(tap);
            g.up(tap);
            assert!(!g.f.below);
            assert!((g.f.hero - point(1 - entry)).len() < 158.);
            assert_eq!(g.f.foes[0].hp, hp);
            assert_eq!(g.f.bag.coins, 18);
        }
    }
    #[test]
    fn exploration_survives_saves_and_tabs_navigate() {
        let mut g = Game::new(Save::default(), 104);
        let mut page = crate::ui::Page::new();
        let mut c = violet::Canvas::new(720, 1600);
        for i in [0, 1, 4, 3, 2, 3] {
            page.draw(&mut c, &mut g);
            let v = V(72. + 144. * i as f32, 1512.);
            assert_eq!(g.hit(v), Some(B::Tab(i)));
            g.down(v);
            g.up(v);
            assert_eq!(g.tab, i);
        }
        g.act(B::Location(0));
        g.act(B::Trail);
        g.act(B::Ride);
        assert_eq!(g.f.bag.pin, Some(pin(0)));
        g.f.hero = point(0) - BOOTS;
        g.update(STEP);
        travel(&mut g.f, 0);
        g.update(STEP);
        assert_eq!(Save::decode(&g.save.encode()).unwrap().lore & 257, 257);
        g.f.done = 2.2;
        g.update(STEP);
        assert!(g.f.below && g.f.terrain.below && g.f.hunt.below);
        assert_eq!(g.f.t.wave, 2);
    }
    #[test]
    fn regular_waves_and_boss_departures_need_no_continue_tap() {
        let mut g = Game::new(Save::default(), 3);
        g.act(B::Ride);
        for wave in 1..=20 {
            assert_eq!(g.scene, Scene::Play);
            assert_eq!(g.f.t.wave, wave);
            assert_eq!(g.f.boss > 0, wave % 10 == 0);
            g.f.done = 2.2;
            g.update(STEP);
            if wave % 3 == 0 {
                assert_eq!(g.scene, Scene::Choice);
                g.age = 1.;
                g.act(B::Pick(0))
            }
            if wave % 10 == 0 {
                assert!(g.can_bank());
                for _ in 0..37 {
                    g.update(0.1)
                }
                assert_eq!(g.scene, Scene::Arrival);
                for _ in 0..22 {
                    g.update(0.1)
                }
                assert_eq!(g.f.region(), (wave / 10) as usize);
            }
        }
    }
}

const KEEPER: u32 = 770;
pub fn guardian(f: &Fight) -> Option<&Enemy> {
    f.foes.iter().find(|e| e.id == KEEPER && e.hp > 0.)
}
const DEEPCLEAR: (i32, i32, u8) = (0, 0, 230);
const GUARDS: [(usize, u8, bool); 8] = [
    (11, 6, true),
    (12, 2, false),
    (13, 3, false),
    (14, 5, true),
    (15, 4, false),
    (16, 3, true),
    (18, 3, true),
    (19, 2, false),
];
fn defended(f: &Fight, i: usize) -> bool {
    let id = 300 + i as u32 * 10;
    f.foes
        .iter()
        .any(|e| e.hp > 0. && (id..id + 10).contains(&e.id))
}
fn place(e: &mut Enemy, id: u32, a: V, hero: V) {
    e.id = id;
    e.p = a;
    e.checkpoint = a;
    e.dir = (hero - a).unit();
    e.side = e.dir.side();
    e.cuts = [[a; 2]; 10];
    e.born = 0.25;
    if let Some(h) = e.saddle.as_mut() {
        *h = crate::horse::Horse::new(a + BOOTS);
        h.mounted = true;
        h.high = 1.
    }
}
pub fn fell(f: &mut Fight, id: u32) {
    if id == KEEPER {
        f.bag.opened.insert(DEEPCLEAR);
    }
}
pub fn bar(f: &Fight) -> bool {
    !f.below
        && f.caught.is_none()
        && f.dead == 0.
        && f.done == 0.
        && [10, 17]
            .iter()
            .any(|&i| (point(i) - f.hero - BOOTS).len() < 203.)
}
pub fn drink(f: &mut Fight, horse: bool) {
    let price = if horse { 2 } else { 4 };
    if !bar(f) || f.bag.coins < price {
        return;
    }
    if horse {
        if f.horse.energy >= 0.99 || f.bag.opened.contains(&crate::horse::LOST) {
            return;
        }
        f.horse.energy = 1.;
        f.horse.spent = false;
    } else {
        if f.t.hp >= f.t.max() {
            return;
        }
        f.t.hp += 1;
    }
    f.bag.coins -= price;
    f.cues.push(Cue::Gift);
}
fn cache(p: &mut Pen, f: &Fight, a: V, key: u8, kit: bool) {
    if f.bag.opened.contains(&(0, 0, key)) {
        return;
    }
    let mut q = p.at(a.0, a.1, 1.);
    q.solid("-41 13 -6 8 39 9 24 16 -32 17 Z", 0xff4b494d);
    let mut r = q.at(0., (f.time * 3.).sin() * 3., 1.);
    r.path("-33 -20 22 -21 34 -11 32 8 -28 10 Z", K, 2., W);
    r.stroke("-28 -11 32 -10 M -13 -20 -12 7 M 14 -20 14 7", 2., W);
    r.word(0., -43., 18., 113., if kit { "GEAR" } else { "GOLD" }, W);
}
fn claim(f: &mut Fight, a: V, key: u8, kit: bool) {
    let k = (0, 0, key);
    if !f.bag.opened.insert(k) {
        return;
    }
    let b = &mut f.bag;
    let ids = crate::book::RACK;
    let next = (0..ids.len())
        .map(|j| ids[(j + key as usize) % ids.len()])
        .find(|&id| (b.guns | b.owned) & (1 << id) == 0);
    if let Some(i) = next.filter(|_| kit) {
        b.guns |= 1 << i;
        b.reveal = 5 + i as u8;
    } else {
        let gold = if kit { 11 } else { 6 } + f.t.wave / 4;
        b.coins += gold;
        f.t.cash += gold;
        b.reveal = 0;
    }
    b.from = a;
    b.last = Some(k);
    b.timer = 2.3;
    f.cues.push(Cue::Gift);
}
pub fn outlands(f: &mut Fight) {
    if f.t.ambush || f.t.horde || f.below {
        return;
    }
    for (i, count, kit) in GUARDS {
        let a = point(i);
        let dist = (f.hero + BOOTS - a).len();
        if dist > 1090. || f.bag.opened.contains(&(0, 0, 210 + i as u8)) {
            continue;
        }
        // Keep site defenders out of the timed wave's spawn budget.
        if !f.bag.opened.contains(&(0, 0, 191 + i as u8)) {
            if f.boss != 0 || f.foes.len() > 18 {
                continue;
            }
            f.bag.opened.insert((0, 0, 191 + i as u8));
            f.cues.push(Cue::Stop(i as u8));
            let first = f.foes.len();
            let n = f.spawned;
            if i == 13 {
                f.posse(3);
            } else {
                for j in 0..count {
                    f.turned(4 + (j + i as u8) % 5);
                }
            }
            f.spawned = n;
            for (j, e) in f.foes[first..].iter_mut().enumerate() {
                let q =
                    a + V::dir(0.58 + j as f32 * 6.283 / count as f32) * (188. + 55. * (j % 3) as f32);
                let at = f.hunt.slide(q, 35.);
                place(e, 300 + i as u32 * 10 + j as u32, at, f.hero);
            }
        }
        if dist < 101. && !defended(f, i) {
            claim(f, a, 210 + i as u8, kit);
        }
    }
}

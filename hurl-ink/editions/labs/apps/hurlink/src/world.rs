use crate::math::*;

pub struct Wall {
    pub points: Vec<V>,
    pub normals: Vec<V>,
    pub lo: V,
    pub hi: V,
}
impl Wall {
    fn new(points: Vec<V>) -> Self {
        let mut lo = v(1e5, 1e5);
        let mut hi = -lo;
        let mut normals = vec![];
        for (i, &p) in points.iter().enumerate() {
            lo = v(lo.x.min(p.x), lo.y.min(p.y));
            hi = v(hi.x.max(p.x), hi.y.max(p.y));
            normals.push((p - points[(i + 1) % points.len()]).perp().unit());
        }
        Self {
            points,
            normals,
            lo,
            hi,
        }
    }
    pub fn push(&self, p: V, r: f32) -> V {
        if p.x < self.lo.x - r || p.x > self.hi.x + r || p.y < self.lo.y - r || p.y > self.hi.y + r
        {
            return O;
        }
        let mut dep = r + 1e5;
        let mut edge = 0;
        for (i, n) in self.normals.iter().enumerate() {
            let inside = r - (p - self.points[i]).dot(*n);
            if inside <= 0. {
                return O;
            }
            if inside < dep {
                dep = inside;
                edge = i
            }
        }
        if dep >= r {
            return self.normals[edge] * dep;
        }
        let closest = near_seg(
            p,
            self.points[edge],
            self.points[(edge + 1) % self.points.len()],
        );
        let d = p - closest;
        d.unit() * (r - d.len()).max(0.)
    }
    pub fn ray(&self, p: V, d: V, max: f32) -> f32 {
        // Cull the many distant cells before clipping the ray against each plane.
        let end_pt = p + d * max;
        if p.x.min(end_pt.x) > self.hi.x
            || p.y.min(end_pt.y) > self.hi.y
            || p.x.max(end_pt.x) < self.lo.x
            || p.y.max(end_pt.y) < self.lo.y
        {
            return max;
        }
        let mut t: f32 = 0.;
        let mut end = max;
        for (&a, &n) in self.points.iter().zip(self.normals.iter()) {
            let s = (p - a).dot(n);
            let vel = d.dot(n);
            if vel.abs() < 0.00001 {
                if s > 0. {
                    return max;
                }
            } else if vel > 0. {
                end = end.min(-s / vel)
            } else {
                t = t.max(-s / vel)
            }
            if t > end {
                return max;
            }
        }
        t
    }
}
pub struct Door {
    pub pivot: V,
    pub len: f32,
    pub closed: V,
    pub angle: f32,
    pub speed: f32,
}
impl Door {
    pub fn end(&self) -> V {
        self.pivot + self.closed.rot(V::dir(self.angle)) * self.len
    }
    pub fn kick(&mut self, p: V, vel: V) {
        let arm = self.end() - self.pivot;
        let sign = arm.perp().unit().dot(vel);
        if sign.abs() > 1. {
            self.speed = (self.speed
                + sign * 0.058 * ((p - self.pivot).len() / self.len).clamp(0.42, 1.))
            .clamp(-19., 19.)
        }
    }
    pub fn tick(&mut self, dt: f32) {
        self.angle += self.speed * dt;
        self.speed *= 1. - dt * 6.2;
        if self.angle.abs() > 1.535 {
            self.angle = self.angle.signum() * 1.535;
            self.speed *= -0.27
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixture {
    Drum,
    Console,
    Still,
    Bench,
    Glass,
}
pub struct Rock {
    pub kind: Fixture,
    pub cracked: bool,
    pub broken_at: f32,
    pub fuel: bool,
    pub p: V,
    pub radius: f32,
    pub seed: u32,
    pub live: bool,
}
pub const MAPS: u8 = 6;

// Endpoints are column boundaries in the existing 108-unit floor plan.
// Gaskets mark the change of material even during a blackout.
pub fn white_bay(stage: u8, p: V) -> bool {
    let x = p.x;
    match stage {
        3 => (1115.0..1655.).contains(&x) || (2519.0..2843.).contains(&x),
        4 => (575.0..1007.).contains(&x) || (2195.0..2519.).contains(&x),
        5 => (1547.0..2087.).contains(&x) || (2843.0..3167.).contains(&x),
        _ => false,
    }
}

#[derive(Clone, Copy)]
pub struct Routine {
    pub home: V,
    pub away: V,
    pub returning: bool,
    pub pause: f32,
    pub alarm: f32,
}

pub struct World {
    pub exit: V,
    pub walls: Vec<Wall>,
    pub doors: Vec<Door>,
    pub rocks: Vec<Rock>,
    pub staff: Vec<Routine>,
    pub units: Vec<(V, V, u8)>,
}
impl World {
    fn rect(&mut self, x: i32, y: i32, x1: i32, y1: i32) {
        self.poly(&[(x, y), (x1, y), (x1, y1), (x, y1)])
    }
    fn poly(&mut self, verts: &[(i32, i32)]) {
        self.walls.push(Wall::new(
            verts.iter().map(|&(x, y)| v(x as f32, y as f32)).collect(),
        ))
    }
    fn door(&mut self, x: f32, y: f32, dx: f32, dy: f32) {
        let arm = v(dx, dy);
        self.doors.push(Door {
            pivot: v(x, y),
            closed: arm.unit(),
            len: arm.len(),
            angle: 0.,
            speed: 0.,
        })
    }
    fn guard(&mut self, x: f32, y: f32, angle: f32, kind: u8) {
        self.units.push((v(x, y), V::dir(angle), kind))
    }
    pub fn new(stage: u8) -> Self {
        let mut w = World {
            exit: O,
            walls: vec![],
            doors: vec![],
            rocks: vec![],
            units: vec![],
            staff: vec![],
        };
        if stage >= 3 {
            w.laboratory(stage);
        } else if stage == 2 {
            // Vault opens onto a long gallery. Stagger the stone piers
            // so the middle lane and both flanking routes stay connected.
            w.pier(407, 38, 491, 106);
            w.pier(482, 275, 550, 342);
            w.pier(738, 92, 806, 154);
            w.pier(941, 221, 1004, 305);
            w.guard(618., 183., 3.09, 0);
            w.guard(777., 257., -2.95, 1);
            w.guard(949., 111., 2.79, 0);
            w.maze(
                143,
                136,
                2,
                &[
                    "#############################",
                    "#........g.......g..#...b...#",
                    "#.........g.#.#####.#.###.###",
                    "#.........#g..#...#...#.....#",
                    "#.#g#...###...#.g.#####..##.#",
                    "#.#..g..gb.....g.....g.g..#.#",
                    "#.###...###g#.#..#..#.....#.#",
                    "#...#..g#...Dg#.......g..g.g#",
                    "###.#.###.#####.#.g.#######.#",
                    "#...#g#...#.....#...b...#...#",
                    "#.....#.###.###.#..#.....g.##",
                    "#..g.g......#.#......g..#.ggE",
                    "##..#.....###.#.###..#......#",
                    "#.......#..........g....D...#",
                    "#.#####.###....#..###.###.###",
                    "#...b...#...g.......g...#.g.#",
                    "#############################",
                ],
            );
        } else if stage == 1 {
            // West junction and the two divided cells.
            w.rect(-600, -650, 150, 820);
            w.rect(-600, -650, 1400, -135);
            w.rect(136, -220, 192, 159);
            w.rect(190, 66, 235, 159);
            w.rect(125, 150, 222, 256);
            w.rect(130, 339, 310, 860);

            w.rect(221, 337, 285, 348);

            w.rect(303, -31, 320, 75);
            w.rect(231, -131, 466, -27);
            w.rect(401, 62, 493, 159);
            w.rect(443, -170, 493, 68);
            w.rect(490, -130, 514, 114);
            w.rect(298, 221, 431, 224);
            w.rect(300, 222, 431, 600);
            w.rect(285, 293, 310, 600);
            w.door(292., 285., 0., -58.);
            // East hall and two swinging partitions.
            w.rect(420, 244, 567, 636);
            w.rect(599, -170, 701, 39);
            w.door(689., 44., -78., 0.);
            w.rect(561, 344, 696, 608);
            w.door(570., 248., 66., 0.);
            w.rect(639, 242, 696, 347);
            w.rect(865, -155, 925, 362);

            w.rect(620, 574, 1060, 860);
            w.rect(903, -150, 1060, 362);
            w.pier(750, 184, 810, 244);
            w.pier(944, 512, 1024, 578);

            w.guard(354., 160., 2.82, 0);
            w.guard(351., 33., 3.54, 0);
            w.guard(272., -21., 0.48, 1);
            w.guard(664., 194., 2.88, 0);
            w.guard(700., 130., 2.24, 0);
            w.guard(548., -24., 1.16, 0);
            w.guard(810., 414., -1.81, 0);
            w.guard(926., 462., 3.13, 1);
            w.barrel(895., 390.);
            w.maze(
                1060,
                410,
                7,
                &[
                    "#######################",
                    "#....b.g#..g....#.....#",
                    "#.###...#..#..#.#.###.#",
                    "#..g..........#..g#.g.#",
                    "#####..##.#..######...#",
                    "#g...g..g.D.g..g#...#.#",
                    "#..#....###...#.#.....#",
                    "...g..g.#...#.#.#..b#.#",
                    "###.#.###.#.#.#g#..##.#",
                    "#....g..#.#......g.g#.#",
                    "#........g..#...#...#.#",
                    "#.g.D......g.........gE",
                    "#.#g#.#####.#########.#",
                    "#.#.b....g..#.....g...#",
                    "#######################",
                ],
            );
        } else {
            // High wall, narrow neck, and the two sides of the opening passage.
            w.rect(-470, -690, 1750, 164);
            w.rect(-410, 154, -12, 990);
            w.poly(&[
                (-50, 248),
                (29, 248),
                (59, 278),
                (59, 329),
                (23, 365),
                (-50, 365),
            ]);
            w.poly(&[(296, 245), (311, 230), (352, 230), (352, 573), (296, 573)]);
            w.rect(205, 345, 325, 605);
            w.poly(&[
                (167, 391),
                (209, 333),
                (226, 317),
                (240, 317),
                (240, 386),
                (208, 416),
            ]);
            w.rect(-130, 442, 314, 740);
            w.rect(118, 657, 925, 970);
            w.poly(&[
                (516, 324),
                (536, 303),
                (587, 303),
                (609, 322),
                (609, 382),
                (586, 405),
                (531, 405),
                (516, 376),
            ]);
            w.rect(705, 154, 816, 410);
            w.poly(&[
                (790, 164),
                (1088, 164),
                (1088, 351),
                (1031, 410),
                (790, 410),
            ]);
            w.poly(&[
                (696, 664),
                (728, 633),
                (989, 633),
                (1015, 661),
                (1015, 834),
                (696, 834),
            ]);
            w.rect(950, 713, 1750, 964);
            w.poly(&[
                (1194, 441),
                (1222, 413),
                (1530, 413),
                (1530, 740),
                (1194, 740),
            ]);
            w.rect(1296, 154, 1750, 224);
            w.rect(1432, 405, 1750, 530);
            for &(x, y, r) in &[
                (273, 249, 20),
                (67, 313, 20),
                (80, 305, 19),
                (369, 329, 19),
                (370, 373, 19),
                (368, 536, 19),
                (523, 640, 22),
                (549, 636, 21),
                (686, 595, 20),
                (682, 378, 19),
                (632, 382, 19),
                (842, 597, 17),
                (990, 606, 19),
                (1026, 427, 18),
                (1212, 402, 19),
                (1238, 399, 17),
                (1170, 605, 21),
                (1130, 691, 19),
                (1487, 241, 19),
                (1513, 246, 20),
            ] {
                w.rocks.push(Rock {
                    kind: Fixture::Console,
                    cracked: false,
                    broken_at: 0.,
                    fuel: x == 990,
                    p: v(x as f32, y as f32),
                    radius: r as f32,
                    seed: ((x * y * 103) as u32) | 1,
                    live: true,
                });
            }
            w.guard(382., 205., 2.97, 0);
            w.guard(494., 214., 2.48, 0);
            w.guard(451., 398., -1.94, 1);
            w.guard(461., 599., -1.5, 1);
            w.guard(650., 409., 1.9, 0);
            w.guard(969., 515., 3.04, 0);
            w.guard(1125., 464., 2.94, 0);
            w.pier(791, 397, 862, 462);
            w.guard(1132., 659., -1.67, 1);
            w.guard(1155., 220., 1.73, 1);
            w.guard(1433., 339., 3.02, 0);
            w.guard(1543., 361., 3.2, 0);
            w.rect(1530, 529, 1750, 756);
            w.rect(1648, 90, 1750, 227);
            w.barrel(565., 183.);
            w.maze(
                1750,
                292,
                5,
                &[
                    "#####################",
                    "#...g...#...#..g..#.#",
                    "#.###.#.#.#.#.###.#.#",
                    "#.....g.#g#.......#.#",
                    "#.#.....#.#...#.#.#.#",
                    "..g.....#.....b.#.g.#",
                    "#.#####.#...#.#####.#",
                    "#g...g.gD..g#..g..#.#",
                    "#.#.....#...#...#.#.#",
                    "#.g...g.#...g......gE",
                    "###.#####.#####g.g###",
                    "#.g.D..g......#.....#",
                    "#.###.......#.#..##.#",
                    "#...#..b....#...g..g#",
                    "#####################",
                ],
            );
        }
        w
    }

    fn equipment(&mut self, x: f32, y: f32, kind: Fixture) {
        let radius = match kind {
            Fixture::Bench => 23.,
            Fixture::Still => 21.,
            Fixture::Glass => 13.2,
            _ => 17.,
        };
        self.rocks.push(Rock {
            kind,
            cracked: false,
            broken_at: 0.,
            p: v(x, y),
            radius,
            seed: (x.to_bits().rotate_left(11) ^ y.to_bits()) | 1,
            live: true,
            fuel: false,
        });
    }
    fn scientist(&mut self, x: f32, y: f32) {
        let p = v(x, y);
        self.staff.push(Routine {
            home: p,
            away: p,
            returning: false,
            pause: 0.,
            alarm: 0.,
        });
    }
    fn laboratory(&mut self, stage: u8) {
        // Each cell is 108 units. The first bay is dressed separately to keep
        // the aisles wide enough to slip past an occupied station.
        match stage {
            3 => self.maze(
                143,
                136,
                5,
                &[
                    "############################",
                    "#...tl...#...m....#...t..b.#",
                    "#..c...g.#.c..g...#..c..g..#",
                    "#.###....#...ll...D....m...#",
                    "#.......g#..#####.#..#####.#",
                    "......g....|...c..#.......gE",
                    "#......ll..#....g.#.m...t..#",
                    "#...t....g.#.t..t....g..t..#",
                    "####.###.###......#........#",
                    "#.b....#...#.##..###.##..###",
                    "#..c...D.g...g....#..g....m#",
                    "#.m..g.#..l..c..t.|...c.t..#",
                    "############################",
                ],
            ),
            4 => self.maze(
                143,
                136,
                6,
                &[
                    "##############################",
                    "#t...t...t...t...t....g....b.#",
                    "#...c..g.....c.....m..#..g...#",
                    "#...####...#####...####..###.#",
                    "#...#..#.........g....#.c..#.#",
                    "#...#..#.l..t...t..l..#...m#.#",
                    "......g..c....g...c...D....#.#",
                    "#...#..#..g...........#..g...#",
                    "#...#..#.l..t...t..l..#...l..#",
                    "#.g.#..#.c.....b...g..#.####.#",
                    "#...#..####..##..###..#..g...E",
                    "#.t...c....g...c..m...|.....t#",
                    "#....g..t....t....t..g#...c..#",
                    "##############################",
                ],
            ),
            _ => self.maze(
                143,
                136,
                6,
                &[
                    "################################",
                    "#..g....m....#...gc..D.....g..m#",
                    "#.ll..#..c.g.#..m....#..l....c.#",
                    "#..c..#..t...D...g...#....###..#",
                    "#.....#.###..##.###..#....#..g.#",
                    "#..t..#.g..c.....b...#..t.#....#",
                    "......g...m..#....g..|....D.c..E",
                    "#..l..#.g....#..t....#.g..#....#",
                    "#.....#..t...#....c..#....#..m.#",
                    "#.###.#....g.D..l....#.t..##.###",
                    "#...c.#..c...#....g..#.......g.#",
                    "#.m.g.#..m...#..m....#.l..c....#",
                    "#..b.....g...|...c..g......g..t#",
                    "################################",
                ],
            ),
        }
        // The entry airlock gives a few steps of retreat before the first bay.
        self.rect(-8, 134, 73, 246);
        self.rect(60, 84, 144, 136);
        self.rect(60, 244, 144, 294);
        self.door(196., 137., 0., 83.);
        use Fixture::*;
        let entry = match stage {
            3 => [
                (355., 100., Console),
                (401., 100., Bench),
                (502., 269., Still),
                (562., 108., Console),
                (339., 302., Bench),
            ],
            4 => [
                (382., 277., Still),
                (463., 99., Still),
                (532., 268., Still),
                (634., 205., Console),
                (344., 74., Console),
            ],
            _ => [
                (384., 105., Bench),
                (447., 257., Console),
                (486., 260., Bench),
                (553., 113., Still),
                (337., 240., Bench),
            ],
        };
        for (x, y, kind) in entry {
            self.equipment(x, y, kind);
        }
        self.scientist(446., 163.);
        match stage {
            3 => {
                self.scientist(576., 239.);
                self.equipment(506., 315., Console);
                self.equipment(610., 107., Bench);
                self.barrel(645., 291.);
                self.guard(658., 176., 3.11, 0);
            }
            4 => {
                self.equipment(428., 277., Console);
                self.equipment(388., 95., Still);
                self.scientist(510., 220.);
            }
            _ => {
                self.scientist(515., 154.);
                self.equipment(383., 285., Console);
            }
        }
        if stage == 5 {
            for j in 0..3 {
                self.equipment(589., 192. + 30. * j as f32, Glass);
            }
        }
        for i in 0..self.staff.len() {
            let p = self.staff[i].home;
            let dir = if i % 2 == 0 { v(0., 1.) } else { v(1., 0.) };
            let mut best = O;
            for axis in [dir, -dir, dir.perp(), -dir.perp()] {
                let available = (self.ray(p, axis, 164.).0 - 22.).min(127.);
                if available > best.len() {
                    best = axis * available;
                }
            }
            self.staff[i].away = p + best;
        }
    }
    fn pier(&mut self, a: i32, b: i32, x: i32, y: i32) {
        self.poly(&[
            (a + 12, b),
            (x - 8, b),
            (x, b + 8),
            (x, y - 12),
            (x - 12, y),
            (a + 8, y),
            (a, y - 8),
            (a, b + 12),
        ]);
    }
    fn barrel(&mut self, x: f32, y: f32) {
        self.rocks.push(Rock {
            kind: Fixture::Drum,
            cracked: false,
            broken_at: 0.,
            p: v(x, y),
            radius: 14.5,
            live: true,
            fuel: true,
            seed: (x.to_bits() ^ y.to_bits()) | 1,
        });
    }
    // Contiguous rows of masonry become individual beveled solids. The
    // openings connect directly to the hand-built entrance, without a cut.
    fn maze(&mut self, left: i32, at: i32, inlet: i32, rows: &[&str]) {
        const S: i32 = 108;
        let y0 = at - inlet * S;
        let right = left + rows[0].len() as i32 * S;
        for (row, line) in rows.iter().enumerate() {
            assert_eq!(line.len(), rows[0].len());
            let y = y0 + row as i32 * S;
            let mut start = None;
            for (i, mark) in line.bytes().chain([0]).enumerate() {
                let x = left + i as i32 * S;
                if mark == b'#' {
                    if start.is_none() {
                        start = Some(x);
                    }
                    continue;
                }
                if let Some(a) = start.take() {
                    let bevel = if row == 0 || row == rows.len() - 1 {
                        0
                    } else {
                        10
                    };
                    if bevel == 0 {
                        self.rect(a, y, x, y + S)
                    } else {
                        self.poly(&[
                            (a + bevel, y),
                            (x - bevel, y),
                            (x, y + bevel),
                            (x, y + S - bevel),
                            (x - bevel, y + S),
                            (a + bevel, y + S),
                            (a, y + S - bevel),
                            (a, y + bevel),
                        ])
                    }
                }
                let cx = (x + S / 2) as f32;
                let cy = (y + S / 2) as f32;
                match mark {
                    b't' => self.equipment(cx, cy, Fixture::Still),
                    b'm' => self.equipment(cx, cy, Fixture::Console),
                    b'l' => self.equipment(cx, cy, Fixture::Bench),
                    b'c' => self.scientist(cx, cy),
                    b'|' => {
                        for j in -1..=1 {
                            self.equipment(cx, cy + j as f32 * 30., Fixture::Glass)
                        }
                    }
                    b'g' => self.guard(
                        cx,
                        cy,
                        if i % 3 == 0 {
                            3.06
                        } else if row % 4 == 1 {
                            -2.14
                        } else {
                            2.53
                        },
                        ((i + row) % 3 == 0) as u8,
                    ),
                    b'b' => {
                        let sign = if i % 3 == 0 { 1. } else { -1. };
                        self.barrel(cx, cy + sign * 22.);
                    }
                    b'D' => {
                        // Some enlarged rooms open onto the back of a
                        // doorway. Keep its hinge on the remaining jamb.
                        if rows[row - 1].as_bytes()[i] == b'#' {
                            self.door(cx, y as f32 + 2., 0., 76.)
                        } else {
                            debug_assert_eq!(rows[row + 1].as_bytes()[i], b'#');
                            self.door(cx, (y + S - 2) as f32, 0., -76.)
                        }
                    }
                    b'E' => self.exit = v(right as f32 - 19., cy),
                    _ => (),
                }
            }
        }
        self.rect(right, y0 - 500, right + 610, self.exit.y as i32 - S / 2);
        self.rect(
            right,
            self.exit.y as i32 + S / 2,
            right + 610,
            y0 + rows.len() as i32 * S + 500,
        );
    }
    pub fn resolve(&self, mut p: V, r: f32) -> V {
        for _ in 0..2 {
            for wall in &self.walls {
                p += wall.push(p, r)
            }
            for rock in &self.rocks {
                if rock.live {
                    let d = p - rock.p;
                    if d.len2() < (r + rock.radius).powi(2) {
                        p += d.unit() * (r + rock.radius - d.len())
                    }
                }
            }
        }
        p
    }
    pub fn ray(&self, p: V, d: V, mut t: f32) -> (f32, Option<usize>) {
        for wall in &self.walls {
            t = wall.ray(p, d, t)
        }
        for door in &self.doors {
            t = door_ray(p, d, t, door.pivot, door.end() - door.pivot);
        }
        let mut item = None;
        for (i, rock) in self.rocks.iter().enumerate() {
            if rock.live {
                let dist = ray_circle(p, d, rock.p, rock.radius);
                if dist < t {
                    t = dist;
                    item = Some(i)
                }
            }
        }
        (t, item)
    }
    pub fn clear(&self, a: V, b: V) -> bool {
        let d = b - a;
        self.ray(a, d.unit(), d.len()).0 > d.len() - 1.
    }
}

pub fn door_ray(p: V, d: V, limit: f32, pivot: V, b: V) -> f32 {
    let n = b.perp().unit();
    let k = n.dot(d);
    if k.abs() > 0.001 {
        let hit = n.dot(pivot - p) / k;
        let s = (p + d * hit - pivot).dot(b);
        if hit > 0. && s >= 0. && s < b.len2() {
            return hit.min(limit);
        }
    }
    limit
}

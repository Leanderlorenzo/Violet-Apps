//! A trio enters as part of the wave budget. The same feet, hurt poses,
//! local-space aim and firing cels as the Kid keep the scale consistent.
use crate::{boots::SIZE, cast::*, ink::*, plant::BOOTS, range::*};
pub const NAMES: [&str; 6] = ["THE KID", "VESPER", "DEACON", "ROOK", "JUNE", "SILAS"];
pub fn dress(rider: u8) -> u8 {
    if rider == 0 {
        0
    } else {
        3 + rider
    }
}
pub fn brim(p: &mut Pen, costume: u8) {
    match costume {
        1 => {
            p.shape("-16 -6 Q -15 -24 -5 -24 Q 15 -25 16 -5 Z", K, 1.8);
            p.ink("-22 -9 Q -16 -4 22 -6", 2.6);
            p.stroke("-13 -12 Q 3 -9 13 -11 M -8 -19 -4 -21", 1.75, W);
            p.ink("-11 -5 -14 4 M -14 -3 -18 2", 1.7)
        }
        2 => {
            p.shape("-14 -7 -11 -20 -4 -18 -1 -24 10 -20 13 -7 Z", K, 2.);
            p.stroke("-10 -12 9 -11", 1.85, W);
            p.solid("-31 -9 10 -8 29 -11 22 -7 2 -4 -24 -5 Z", K);
            p.shape("-11 -11 Q -23 -16 -23 -31 Q -11 -28 -11 -11 Z", W, 1.4);
            p.ink("-13 -14 -20 -26 M -18 -23 -15 -21", 1.2)
        }
        3 => {
            p.shape("-13 -8 -16 -33 Q -9 -37 11 -34 12 -8 Z", K, 1.7);
            p.stroke("-12 -15 10 -14 M -11 -31 -4 -32", 1.8, W);
            p.ink("-21 -10 Q 0 -5 21 -10", 3.3);
            p.ink("-12 1 -12 6 -8 4", 2.)
        }
        4 => {
            p.solid("-15 -4 Q -28 -6 -24 -14 Q -18 -9 -14 -11 Q -13 -30 2 -26 Q 14 -25 15 -9 Q 21 -6 26 -12 24 -7 17 -5 Z",K);
            p.stroke("-11 -16 Q 0 -13 12 -13", 2.4, W);

            p.shape("-11 -10 -9 -23 -4 -18 -5 -11 Z", W, 1.2);
            p.dot(-7., -16., 1., K)
        }
        5 => {
            p.shape("-14 -7 -9 -28 10 -29 14 -7 Z", W, 2.);
            p.ink("-25 -8 Q 1 -5 24 -10 M -11 -13 12 -15", 3.6);
            p.ink("-5 -23 2 -23 M -2 -26 -2 -18", 1.6)
        }
        6 => {
            p.shape("-16 -5 Q -18 -24 -1 -22 14 -19 16 -7 25 -6 23 -3 Z", K, 1.9);
            p.stroke("-13 -10 12 -10 M -7 -16 -3 -19", 1.6, W);
        }
        7 => {
            p.shape("-14 -7 Q -12 -31 1 -21 11 -26 16 -7 Z", W, 1.89);
            p.ink("-12 -13 14 -12 M -25 -13 Q -20 -1 0 -6 22 -6 25 -12", 2.65);
            p.ink("2 -12 13 -25", 1.6)
        }
        8 => {
            p.solid(
                "-15 -6 Q -14 -25 -10 -26 8 -28 14 -10 27 -8 23 -5 -24 -3 -28 -9 Z",
                K,
            );
            p.stroke("-13 -11 12 -14 M -8 -23 0 -24", 1.65, W)
        }
        _ => sheriff(p, false),
    }
}
pub fn collar(p: &mut Pen, c: u8, _t: f32, _s: f32, _run: f32) {
    match c {
        1 | 2 | 3 => {
            p.solid("-8 -3 -3 7 -8 21 0 17 7 24 5 -2 Z", K);
            p.stroke("-4 2 -1 7 3 2 M -2 12 0 11", 1.25, W);
            if c == 2 {
                p.ink("-9 -11 Q -22 -4 -14 18 M -12 -10 -18 5 -18 14", 2.6)
            }
            if c == 3 {
                p.ink("-11 2 -10 9 0 6 9 7 10 1", 2.3)
            }
        }
        _ => {}
    }
}
#[derive(Clone, Copy)]
pub struct Spur {
    pub p: V,
    pub v: V,
    pub role: u8,
    pub life: f32,
}
pub(crate) const ARMS: [usize; 3] = [4, 8, 14];
pub(crate) const FIRE: [u8; 3] = [8, 5, 6];
impl Fight {
    pub fn gang(&mut self) {
        self.posse(3)
    }
    pub fn posse(&mut self, count: u8) {
        let mut anchor = ZERO;
        for n in 0..count {
            let role = if count == 2 {
                1 + ((self.t.wave - 1 + n as u32) % 3) as u8
            } else {
                n + 1
            };
            self.spawn(1);
            let e = self.foes.last_mut().unwrap();
            if n == 0 {
                anchor = e.p;
            } else {
                let sign = if role == 2 { -1. } else { 1. };
                for i in 0..6 {
                    let b = anchor + V(22. * (i % 3) as f32, sign * (153. + i as f32 * 38.));
                    if !b.on_screen(self.camera, 154.)
                        && self.hunt.slide(b, 39.) == b
                        && (b - self.camera).1.abs() <= HALF_Y + 367.
                    {
                        e.p = b;
                        break;
                    }
                }
            }
            e.outlaw = role;
            if self.t.midnight {
                e.badge = if (self.spawned + self.t.wave) % 2 == 0 {
                    role
                } else {
                    0
                };
            } else if self.t.wave > 5 && (e.id % 3) == 0 {
                e.badge = role;
            }
            if n == 0 && !self.below && self.t.wave >= 4 && !self.t.ambush && !self.t.horde {
                let mut h = crate::horse::Horse::new(e.p + BOOTS);
                h.high = 1.;
                h.mounted = true;
                e.saddle = Some(h);
            }
            e.dir = (self.hero - e.p).unit();
            e.max = [46., 62., 52.][role as usize - 1] * (1. + 0.061 * (self.t.wave - 1) as f32);
            e.hp = e.max;
            e.wait = 0.12 + 0.42 * role as f32;
        }
    }
    pub(crate) fn gunslinger(&mut self, e: &mut Enemy, d: f32, dt: f32, pace: f32) {
        let k = e.outlaw as usize - 1;
        let delta = self.hero - e.p;
        let dist = delta.len();
        let toward = delta.unit();
        let visible = e.p.on_screen(self.camera, -26.) && self.revealed(e.p);
        let direct = self.terrain.trace(e.p, self.hero, 3.).is_none();
        // Long-range outlaws have to advance between volleys. They cannot
        // stay outside the player's engagement distance indefinitely.
        let advancing = k == 2 && e.pattern > 0 && dist > 323.;
        let can = visible && direct && !advancing && dist < [366., 268., 515.][k];
        // A staggered volley leaves a dodge window. A second outlaw can
        // start preparing a shot just after the first one fires.
        let other_aim = self.foes.iter().any(|a| {
            a.id != e.id
                && (1..=3).contains(&a.outlaw)
                && (a.wind > 0.
                    || a.recoil > 0.35
                    || (a.outlaw == 1 && a.pattern % 2 == 1 && a.recoil > 0. && self.revealed(a.p)))
                && a.hp > 0.
        });
        let second = (k == 0 || e.badge == 3) && e.pattern % 2 == 1;
        e.wait = (e.wait - dt).max(0.);
        if e.stagger > 0.06 && e.wind > 0. {
            e.wind = 0.;
            e.wait = 0.31;
        }
        let mut walk = ZERO;
        if e.wind > 0. {
            // Commit to the aim early enough for a sidestep.
            if e.wind > [0.27, 0.35, 0.51][k] {
                e.dir = toward;
            }
            let u = e.aim();
            if k == 1 && u < 0.53 && dist > 132. {
                walk = e.dir * crate::fall::bump(u, 0., 0.22, 0.54) * 2.65;
            }
            if k == 0 && !second && u < 0.56 {
                walk = e.dir.normal() * (e.side * (1. - u * 1.7) * 1.34);
            }
            e.wind = (e.wind - dt).max(0.);
            if e.wind == 0. {
                if visible && direct {
                    let arm = ARMS[k];
                    let v = e.dir;
                    let side = v.side();
                    let (x, y) = grasp(arm, v.local_angle());
                    let (a, b) = crate::cast::socket(arm, v.local_angle());
                    let tip = e.p
                        + (V(side * (x + 1.), y - 16.) + v * (3. + a) + v.normal() * ((b - 3.) * side))
                            * SIZE;
                    if self.terrain.trace(e.p, tip, 1.).is_none() {
                        let aim = if dist > 94. {
                            (e.p + v * dist - tip).unit()
                        } else {
                            v
                        };
                        for j in 0..if k == 1 { 3 } else { 1 } {
                            let spread = if k == 1 { (j as f32 - 1.) * 0.26 } else { 0. };
                            self.incoming.push(Spur {
                                p: if dist < 93. { e.p } else { tip },
                                v: V::dir(aim.angle() + spread) * [485., 375., 634.][k],
                                role: e.outlaw,
                                life: 1.62,
                            });
                        }
                        e.recoil = 1.;
                        self.scatter_rooks(e.p);
                        self.cues.push(Cue::Distant(
                            arm,
                            (e.p - self.hero).bearing(),
                            (dist * 0.40) as u8,
                        ));
                    }
                    e.pattern += 1;
                }
                e.wait = if (k == 0 || e.badge == 3) && e.pattern % 2 == 1 {
                    0.092
                } else {
                    if e.badge > 0 {
                        [1.94, 2.15, 2.65][k]
                    } else {
                        [1.69, 1.74, 2.12][k]
                    }
                };
                e.side = -e.side;
            }
        } else if e.recoil < 0.15 {
            e.dir = toward;
            if can && e.wait == 0. && e.stagger <= 0. && !other_aim {
                e.charge = (if second {
                    0.33
                } else if e.badge > 0 {
                    [0.47, 1.05, 1.28][k]
                } else {
                    [0.64, 0.85, 1.12][k]
                }) * (1. + self.t.buffs[19] as f32 * 0.14);
                e.wind = e.charge;
                self.cues.push(Cue::Click)
            } else {
                let bounds = &self.terrain;
                let straight = bounds.trace(e.p, self.hero, 24.).is_none();
                if straight
                    || e.detour.is_some_and(|pt| {
                        (pt - e.p).len() < 11. || bounds.trace(e.p, pt, 23.).is_some()
                    })
                {
                    e.detour = None;
                }
                e.path_cooldown -= dt;
                if !straight && e.detour.is_none() && e.path_cooldown <= 0. {
                    e.detour = bounds.waypoint(e.p, self.hero, 26.);
                    e.path_cooldown = 0.22;
                }
                walk = if can {
                    let desired = if e.badge > 0 {
                        [254., 82., 306.][k]
                    } else {
                        [218., 138., 286.][k]
                    };
                    let step = ((dist - desired) * 0.013).clamp(-0.76, 0.70);
                    // Keep a flanking lane instead of reversing whenever facing changes.
                    let orbit = if (e.outlaw as u32 + self.t.wave) % 2 == 0 {
                        1.
                    } else {
                        -1.
                    };
                    toward * step
                        + toward.normal()
                            * orbit
                            * if e.badge > 0 {
                                [1.32, 0.09, 0.36][k]
                            } else {
                                [0.82, 0.54, 0.18][k]
                            }
                } else {
                    (e.detour.unwrap_or(self.hero) - e.p).unit()
                };
                if walk.len() > 0.025 {
                    e.dir = walk.unit()
                }
            }
        }
        if e.wind <= 0. && e.recoil < 0.1 {
            for a in &self.foes {
                if a.id != e.id && a.outlaw > 0 {
                    let diff = e.p - a.p;
                    walk = walk + diff.unit() * ((96. - diff.len()) / 96.).max(0.);
                }
            }
        }
        let old = e.p;
        let flank = if e.wind <= 0.
            && !can
            && direct
            && dist > 315.
            && self
                .foes
                .iter()
                .any(|a| a.id != e.id && (1..=3).contains(&a.outlaw))
        {
            let side = if (e.outlaw as u32 + self.t.wave) % 2 == 0 {
                1.
            } else {
                -1.
            };
            toward.normal() * (0.38 * side) + self.velocity * 0.0008
        } else {
            ZERO
        };
        let rush = (walk + flank)
            * if e.saddle.is_some() { 1.6 } else { 1. }
            * ([154., 126., 110.][k] * pace * e.drag_factor());
        e.p = self.terrain.slide(
            old + if e.wind > 0. {
                rush * dt
            } else {
                let desired = rush * (dt * e.soles.drive(e.outlaw, e.id));
                let prev = e.vel * d;
                prev + (desired - prev) * (1. - (-d * 21.).exp())
            },
            25.,
        );
        e.vel = (e.p - old) * (1. / d);
        e.step += ((e.vel.len() / 133.).min(1.) - e.step) * (d * 22.);
        e.cycle += (e.p - old).len() * 0.082;
        if let Some(h) = &mut e.saddle {
            h.advance(e.p + BOOTS, d, &mut self.cues, dist < 580.);
            return;
        }
        if crate::tread::step(e, d, &mut self.traces) && dist < 630. && self.boot_wait <= 0. {
            self.boot_wait = 0.076;
            self.cues.push(Cue::Tread(
                (e.p - self.hero).bearing(),
                (dist * 0.39) as u8,
                0,
            ));
        }
    }
    pub(crate) fn spurs(&mut self, d: f32) {
        for i in (0..self.incoming.len()).rev() {
            let mut b = self.incoming[i];
            let next = b.p + b.v * d;
            b.life -= d;
            if let Some(point) = self.terrain.trace(b.p, next, 2.) {
                self.fx(Art::Chip, point, b.v.unit() * (-1.), 0.29);
            } else if (self.hero - next).len() < 26. {
                self.hurt(16 + b.role as usize, b.v);
            } else if b.life > 0. {
                b.p = next;
                self.incoming[i] = b;
                continue;
            }
            self.incoming.swap_remove(i);
        }
    }
}
pub fn draw(p: &mut Pen, e: &Enemy, a: &crate::tread::Figure) {
    let feet = e.p + BOOTS;
    let feet = if let Some(h) = e.saddle {
        h.paint(p, a.clock);
        let mut seated = *a;
        for i in 0..2 {
            seated.toe[i] = seated.hip;
            seated.knee[i] = seated.hip;
            seated.ankle[i] = seated.hip;
        }
        let at = feet + h.rider_offset();
        seated.paint(p, at, None, 0.);
        at
    } else {
        a.paint(p, feet, None, 0.);
        feet
    };
    if e.outlaw >= 4 {
        return;
    }
    let role = e.outlaw as usize - 1;
    let mut q = p.pose(feet.0, feet.1, SIZE * a.side, SIZE, 0.);
    if e.wind > 0. {
        let u = e.aim();
        let r = 3. + 4. * u;
        let mut f = q.pose(0., -61., 1., 1., e.dir.local_angle());
        let x = 63. + 8. * (1. - u);
        f.star(x, 0., r, 4, 0.22, 1. - u, W, 1.);
        if role == 2 && u > 0.32 {
            f.ring(x, 0., (1. - u) * 14. + 5., 1.4, K);
            f.stroke("54 -2 60 -1 M 72 -1 77 -2", 1.3, W);
        } else if role == 1 {
            for a in [-0.24, 0., 0.24] {
                let mut j = f.pose(x + 3., 0., 1., 1., a);
                j.l(4., 0., 9. + u * 12., 0., 1.4, K)
            }
        } else if role == 0 && e.pattern % 2 == 1 {
            f.dot(x + 9., 0., 1.9, W);
        }
    }
}
pub fn shots(p: &mut Pen, f: &Fight) {
    for b in &f.incoming {
        let mut q = p.pose(b.p.0, b.p.1, 1., 1., b.v.angle());
        q.solid("-36 1 -2 -6 8 -1 -7 6 Z", 0xffb6b6be);
        q.solid("-33 0 -5 -4 8 0 -5 4 Z", 0xffffffff);
        q.dot(0., 0., 2.1, W);
    }
    if f.charged {
        p.star(
            f.hero.0 + 24.,
            f.hero.1 - 61.,
            6. + (f.time * 9.).sin(),
            4,
            0.34,
            0.,
            W,
            1.,
        );
    }
}

pub fn hat(p: &mut Pen, role: u8, badge: u8) {
    match badge {
        1 => {
            // Split crown and a loose wind string
            p.shape("-16 -9 -10 -27 -4 -20 5 -25 14 -10 Q 20 -8 30 -18 Q 29 -4 0 -6 -27 -8 -34 -16 Q -23 -8 -16 -9 Z",W,2.3);
            p.ink(
                "-14 -15 Q -1 -10 11 -15 M -15 -8 Q -20 2 -30 6 M -19 -6 -28 -1",
                2.5,
            );
        }
        2 => {
            p.shape(
                "-15 -6 Q -21 -27 -5 -27 Q 11 -31 17 -13 25 -11 17 -8 -5 -5 Z",
                K,
                1.6,
            );
            p.stroke("-14 -10 16 -14 M -7 -23 -3 -17 1 -24", 2.1, W);
            p.ink("-12 -8 Q -11 12 -19 16 M -12 -3 -21 11", 3.5);
        }
        3 => {
            p.shape(
                "-17 -5 -12 -32 3 -40 12 -36 15 -10 24 -14 28 -12 15 -6 -10 -4 -25 -5 -28 -9 Z",
                W,
                2.2,
            );
            p.ink("-13 -10 13 -14 M -7 -31 -5 -21 M 4 -36 8 -24", 3.3);
            p.solid("-13 -16 14 -20 14 -12 -14 -8 Z", K);
        }
        _ => brim(p, role),
    }
}

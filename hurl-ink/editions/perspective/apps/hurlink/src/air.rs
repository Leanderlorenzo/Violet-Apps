use super::*;
#[derive(Clone, Copy, Default)]
struct Plume {
    p: V,
    vel: V,
    t: f32,
    lift: f32,
    r: f32,
}
#[derive(Default)]
pub(super) struct Trail {
    p: V,
    when: f32,
    was_up: bool,
    stamp: i32,
    smoke: Vec<Plume>,
    stage: u8,
}
impl View {
    fn beam(&mut self, world: &World, b: Beam, warning: f32, own: bool) {
        if self.lens.dist(b.tip) > 465. || !self.inside(b.tip, 300.) {
            return;
        }
        let lens = self.lens;
        let a = b.tip;
        let near = if own { 39. } else { 32. };
        let slope = b.slope;
        let side = b.face.perp() * slope;
        let span = b.range;
        let mut prev = a;
        let depth = 0.68 * warning + 0.24;
        let mut old_len = 0.;
        for j in 0..=32 {
            let f = j as f32 / 16. - 1.;
            let ray = b.face + side * f;
            let dist = world.ray(a, ray, span).0;
            let end = a + ray * dist;
            if j > 0 {
                // Penumbra on sand and in the suspended dust at the tip.
                let l = prev;
                let r = end;
                let intensity = (1. - f.abs().powi(3)) * depth;
                let apex = lens.map(pt(a, near));
                let mut left = apex;
                let mut right = apex;
                for k in 1..=9 {
                    let t = k as f32 / 9.;
                    let q = pt(a.to(l, t), near * (1. - t).powi(2));
                    let s = pt(a.to(r, t), near * (1. - t).powi(2));
                    let u = lens.map(q);
                    let v = lens.map(s);
                    let op = intensity * (1. - ease(t)) * 0.91;
                    let c = paint(0xfffee6, 0xff5733, warning * 0.77);
                    self.fog(left, right, u, c, op);
                    self.fog(u, right, v, c, op);
                    left = u;
                    right = v;
                }
                if (old_len - dist).abs() > 54. {
                    prev = end;
                    old_len = dist;
                    continue;
                }
            }
            prev = end;
            old_len = dist;
        }
        if warning > 0.32 {
            let end = a + b.face * world.ray(a, b.face, span * 0.95).0;
            self.pen(pt(a, near), pt(end, 0.), 0.7, 0xff5528, warning * 0.96);
        }
    }
    fn fog(&mut self, a: Screen, b: Screen, c: Screen, color: u32, amt: f32) {
        if amt < 0.004 {
            return;
        }
        let (mut a, mut b, mut c) = (a.q, b.q, c.q);
        if a.y > b.y {
            std::mem::swap(&mut a, &mut b)
        }
        if a.y > c.y {
            std::mem::swap(&mut a, &mut c)
        }
        if b.y > c.y {
            std::mem::swap(&mut b, &mut c)
        }
        for y in (a.y + 0.5) as usize..((c.y + 0.5) as usize).min(self.m) {
            let row = y as f32 + 0.5;
            let at = |p: V, q: V| p.x + (q.x - p.x) * (row - p.y) / (q.y - p.y).max(0.0001);
            let l = at(a, c);
            let r = if row < b.y { at(a, b) } else { at(b, c) };
            let off = y * self.n;
            for x in (l.min(r) + 0.5) as usize..((l.max(r) + 0.5) as usize).min(self.n) {
                self.pixels[off + x] = paint(self.pixels[off + x], color, amt)
            }
        }
    }
    pub(super) fn ground_effects(&mut self, g: &Game) {
        for s in &g.splashes {
            if !self.inside(s.p, 102.) || self.lens.dist(s.p) > 441. {
                continue;
            }
            let mut rng = Rng(s.seed | 1);
            let grow = ease((s.age + 0.014) / 0.12).sqrt();
            let rad = grow * s.size;
            for j in 0..42 {
                let d = rng.dir();
                let k = if j < 13 {
                    rng.range(2., 14.)
                } else {
                    rng.range(18., 82.)
                };
                let n = s.dir * rng.range(-0.1, 0.85) + d;
                let a = s.p + n * k * rad;
                let r = if j < 13 {
                    rng.range(9., 19.)
                } else {
                    rng.range(0.35, 2.91)
                };
                let w = self.view(pt(a, 0.)).w;
                let color = if j % 3 == 0 { 0xb01d26 } else { 0x931624 };
                self.pen(
                    pt(a - n * (rad * r * 0.59), 0.),
                    pt(a, 0.),
                    r * w * rad,
                    color,
                    0.93,
                );
                if j >= 13 {
                    let blot = s.p + n * k * rad * rng.range(0.42, 0.94);
                    let tail = blot.to(s.p, rng.range(0.22, 0.87));
                    self.pen(
                        pt(tail, 0.),
                        pt(blot, 0.),
                        rng.range(0.23, 1.15) * w * rad,
                        0x9e1823,
                        0.92,
                    );
                    if j % 2 == 1 {
                        self.pen(
                            pt(s.p, 0.),
                            pt(tail, 0.),
                            rng.range(1.5, 4.4) * w * rad,
                            0x9e1823,
                            0.91,
                        );
                    }
                    for _ in 0..3 {
                        let bead = pt(a + rng.dir() * rng.range(0.9, 8.8) * rad, 0.);
                        self.pen(bead, bead, rng.range(0.44, 2.41) * w * rad, color, 1.);
                    }
                }
            }
        }
        for f in &g.fires {
            if !self.inside(f.p, 148.) {
                continue;
            }
            let mut r = Rng(f.seed | 1);
            for _ in 0..21 {
                let a = f.p + r.dir() * r.range(4., 40.);
                let s = self.view(pt(a, 0.)).w;
                self.pen(pt(a, 0.), pt(f.p, 0.), s * r.range(7., 18.), SLATE, 0.29);
            }
        }
        if g.active && !g.player.beast && g.death == 0. && g.time > 0.14 {
            self.beam(&g.world, g.player.lamp(&g.world), 0., true);
        }
        for b in &g.guards {
            if b.state == State::Patrol
                && self.inside(b.p, 246.)
                && self.lens.dist(b.p) < 387.
                && g.world.clear(g.player.p, b.p)
            {
                self.beam(&g.world, b.lamp(&g.world), b.warning(), false);
            }
        }
        let end = g.world.exit;
        if self.inside(end, 46.) && self.lens.dist(end) < 467. {
            for side in [-1., 1.] {
                let q = pt(end + v(0., side * 46.), 0.);
                self.pen(q, q.shift(O, 57.), 4.28, INK, 1.);
                self.pen(q.shift(O, 42.), q.shift(O, 57.), 2.43, WHITE, 1.);
                self.pen(q.shift(O, 50.), q.shift(O, 57.), 8.43, 0xffe1a1, 0.62);
            }
        }
    }
    fn sand_wake(&mut self, g: &Game) {
        let tr = &mut self.trail;
        if tr.when > g.time || tr.stage != g.stage || !g.active {
            *tr = Trail {
                p: g.player.p,
                stage: g.stage,
                ..Default::default()
            };
            if !g.active {
                return;
            }
        }
        let p = &g.player;
        let t = g.time;
        let stamp = (t * 20.) as i32;
        let flying = p.leap.lift > 0.12;
        if stamp > tr.stamp {
            let mut rng = Rng(random(stamp, 27) | 1);
            let dir = p.vel.unit();
            let landing = tr.was_up && !flying;
            if (p.p - tr.p).len() > 2.5 && !flying || landing {
                for side in [-1., 1.] {
                    let foot =
                        p.p - dir * 4. + dir.perp() * (if p.beast { 12. } else { 6. }) * side;
                    let power = if landing {
                        2.45
                    } else if p.beast {
                        1.8
                    } else {
                        1.31
                    };
                    for j in 0..if landing { 9 } else { 2 } {
                        let q = foot + rng.dir() * rng.range(0., 4.);
                        let vel = if landing {
                            rng.dir() * rng.range(26., 77.)
                        } else {
                            -dir * rng.range(0., 29.) + dir.perp() * (side * rng.range(6., 28.))
                        };
                        tr.smoke.push(Plume {
                            p: q,
                            vel,
                            t: stamp as f32 * 0.05,
                            lift: rng.range(7., 21.),
                            r: power
                                * if j == 1 {
                                    rng.range(0.76, 1.91)
                                } else {
                                    rng.range(2.1, 5.74)
                                },
                        });
                    }
                }
            }
            tr.p = p.p;
            tr.was_up = flying;
            tr.stamp = stamp;
        }
        tr.when = t;
        tr.smoke.retain(|z| t - z.t < 0.54);
        let smoke = std::mem::take(&mut tr.smoke);
        for z in &smoke {
            let age = ((stamp as f32 * 0.05 - z.t) / 0.54).clamp(0., 1.);
            let pos = pt(z.p + z.vel * (age * 0.52), 0.73 + z.lift * age);
            if !self.inside(pos.p, 22.) {
                continue;
            }
            let r = z.r * (0.73 + 0.75 * age) * (1. - ease((age - 0.54) * 2.2));
            let fade = 1. - ease((age - 0.28) / 0.72);
            self.puff(pos, r, paint(HONEY, 0xffe4ac, age), fade * 0.88);
        }
        self.trail.smoke = smoke;
    }
    // A rounded clump has an irregular, expanding contour and a light top.
    fn puff(&mut self, at: Pt, r: f32, dye: u32, op: f32) {
        let a = self.view(at);
        let size = a.w * r * self.d;
        if size < 0.5 || op < 0.04 {
            return;
        }
        let outline = 0.53 * self.d;
        for y in (a.q.y - size - 1.) as usize..((a.q.y + size + 1.) as usize).min(self.m) {
            let dy = y as f32 + 0.5 - a.q.y;
            for x in (a.q.x - size - 1.) as usize..((a.q.x + size + 1.) as usize).min(self.n) {
                let dx = x as f32 + 0.5 - a.q.x;
                let idx = y * self.n + x;
                let dist = dx * dx + dy * dy;
                if dist > size * size || self.depth[idx] > a.w + 0.002 {
                    continue;
                }
                let rim = size - dist.sqrt();
                let face = if dy - dx * 0.3 > 0.41 * size {
                    paint(dye, 0xa65f44, 0.26)
                } else {
                    dye
                };
                let color = if rim < outline {
                    paint(face, 0x642f2a, 0.64)
                } else {
                    face
                };
                self.pixels[idx] = paint(self.pixels[idx], color, op);
            }
        }
    }
    fn burst(&mut self, f: &Fire) {
        let mut r = Rng(f.seed | 1);
        let t = (f.age * 20.).floor() * 0.05;
        let h = ease(t / 0.43);
        let fade = 1. - ease((t - 0.53) / 0.87);
        for i in 0..32 {
            let d = r.dir();
            let radius = r.range(9., 22.) * (0.65 + h * 0.48);
            let rise = r.range(5., 91.);
            let p = pt(f.p + d * r.range(4., 49.) * h, 5. + h * rise + t * 22.);
            let col = paint(
                if i % 3 == 0 { 0xffc97d } else { 0xfef0cd },
                0x9a7980,
                ease((t - 0.18) * 1.66),
            );
            self.puff(p, radius, col, fade);
        }
        if t < 0.42 {
            for _ in 0..28 {
                let d = r.dir();
                let q = pt(f.p, 8.);
                let spot = q.shift(d * r.range(22., 98.), r.range(5., 88.));
                self.pen(
                    q.to(spot, h * 0.82),
                    q.to(spot, 0.37 + 0.63 * h),
                    1.18,
                    INK,
                    1. - h,
                );
                self.pen(
                    q.to(spot, h * 0.82).shift(O, 1.),
                    q.to(spot, 0.37 + 0.63 * h).shift(O, 1.),
                    1.76,
                    0xffdb85,
                    1. - h,
                );
            }
        }
    }
    fn streak(&mut self, a: Pt, b: Pt, w: f32, fade: f32) {
        self.pen(a, b, w + 1.2, 0x6a1521, fade * 0.87);
        self.pen(a, b, w, 0xff2d13, fade);
        self.pen(a.shift(O, 1.68), b.shift(O, 1.68), 0.84, 0xfffee6, fade);
    }
    fn glint(&mut self, p: Pt, dir: V, life: f32) {
        let a = self.view(p);
        let size = a.w * life;
        self.pen(p, p, 33. * size, 0xff7029, 0.23);
        self.pen(p, p, 17. * size, 0xffb833, 0.69);
        for k in 0..8 {
            let n = V::dir(k as f32 * TAU / 8.);
            let end = p.shift(
                dir * (if k == 0 { 17. } else { 3. }) * life + dir.perp() * (n.x * 9.3 * life),
                n.y * 10. * life,
            );
            self.pen(p, end, 2.53 * size, 0xffd348, 0.88);
            self.pen(p, end, 1.21 * size, WHITE, 1.);
        }
        self.pen(p, p, 8.6 * size, WHITE, 1.);
    }
    pub(super) fn cues(&mut self, g: &Game) {
        self.sand_wake(g);
        for c in &g.chips {
            if !self.inside(c.p, 27.) || self.lens.dist(c.p) > 479. {
                continue;
            }
            let p = pt(c.p, 0.62 + c.height * 1.5);
            let f = V::dir(c.angle);
            if c.color == 1 || c.color == 3 {
                self.begin();
                let end = p.shift(f * 7. + f.perp() * 4., 1.);
                self.part(p.shift(-f * 7., 1.), p, 3.15, 2.63, 0x716475, 4);
                self.part(p, end, 2.7, 1.88, 0xa4948b, 5);
                self.ball(end, 2.8, INK, 6);
                self.finish();
            } else {
                let b = p.shift(-c.speed * 0.019, if c.height > 0. { 0.2 } else { 0. });
                let dye = match c.color {
                    0 => 0xb01523,
                    4 => GOLD,
                    5 => 0x603738,
                    _ => SLATE,
                };
                self.pen(b, p, c.r * self.view(p).w * 1.48, dye, 1.);
            }
        }
        for f in &g.fires {
            if self.inside(f.p, 158.) && self.lens.dist(f.p) < 524. {
                self.burst(f);
            }
        }
        for t in &g.traces {
            let d = (t.end - t.start).unit();
            let life = 1. - ease(t.age / 0.174);
            let a = pt(
                t.start,
                if (t.start - g.player.p).len() < 35. {
                    41.
                } else {
                    33.
                },
            );
            let b = pt(t.end, 33.);
            self.streak(a.to(b, ease(t.age / 0.213)), b, 2.18 * life, life);
            if t.flash && t.age < 0.066 {
                self.glint(a, d, 1. - t.age / 0.074);
            }
        }
        for b in &g.incoming {
            let start = b.p - b.d * b.distance.min(36.);
            self.streak(
                pt(start, 34.),
                pt(b.p, 34.),
                if b.fan { 1.96 } else { 3.11 },
                1.,
            );
            self.pen(pt(b.p, 34.), pt(b.p, 34.), 3.4, WHITE, 1.);
        }
    }
    pub(super) fn hud(&mut self, g: &Game) {
        if !g.active {
            for i in 0..3 {
                let q = v(180. + (i as f32 - 1.) * 11.4, MAP_Y);
                self.ui(q, q, 5.85, 0x3f2231, 0.92);
                self.ui(q, q, 4.19, if i == g.stage { WHITE } else { 0xab726a }, 1.);
            }
        }
        let p = &g.player;
        if p.beast || g.death > 0. {
            return;
        }
        for j in 0..CAPACITY {
            let active = if p.reload > 0. {
                (j as f32) < (1. - p.reload / REFILL) * CAPACITY as f32
            } else {
                j < p.ammo
            };
            let a = v(
                180. + (j as f32 - 4.) * 8.62,
                self.height as f32 - AMMO_INSET,
            );
            let b = a + v(0., 4.1);
            let nose = a - v(0., 4.1);
            self.ui(nose, b, 5.98, 0x261922, 0.91);
            if active {
                self.ui(nose, b, 4.31, GOLD, 1.);
                self.ui(nose, a - v(0., 1.84), 3.92, WHITE, 1.);
                self.ui(a - v(2.2, 1.23), a + v(2.2, -1.23), 0.81, INK, 0.95);
                self.ui(b - v(1.69, 0.), b + v(1.69, 0.), 0.81, INK, 0.95);
            }
        }
    }
}

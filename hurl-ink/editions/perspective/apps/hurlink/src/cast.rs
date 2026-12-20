use super::*;
const GLASS: u32 = 0x1f202a;
const BLACK: u32 = 0x251b25;
const METAL: u32 = 0x91899b;
const BONE: u32 = 0xfef0da;
const COPPER: u32 = 0xbe7147;
// Surface depth and material IDs keep each nib line attached to the moving rig.
// Integrate a tapered series of cross-sections along the projected bone.
impl View {
    pub(super) fn begin(&mut self) {
        self.bounds = [self.n, self.m, 0, 0];
    }
    pub(super) fn ball(&mut self, p: Pt, r: f32, c: u32, id: u8) {
        self.part(p, p, r, r, c, id)
    }
    pub(super) fn part(&mut self, a: Pt, b: Pt, ra: f32, rb: f32, c: u32, id: u8) {
        let sa = self.view(a);
        let sb = self.view(b);
        let o = sa.q;
        let delta = sb.q - o;
        let d = self.d;
        let ar = ra * sa.w * d;
        let br = rb * sb.w * d;
        let r = ar.max(br) + 0.53;
        let x0 = (o.x.min(sb.q.x) - r).max(0.) as usize;
        let x1 = ((o.x.max(sb.q.x) + r + 1.) as usize).min(self.n);
        let y0 = (o.y.min(sb.q.y) - r).max(0.) as usize;
        let y1 = ((o.y.max(sb.q.y) + r + 1.) as usize).min(self.m);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        self.bounds[0] = self.bounds[0].min(x0);
        self.bounds[1] = self.bounds[1].min(y0);
        self.bounds[2] = self.bounds[2].max(x1);
        self.bounds[3] = self.bounds[3].max(y1);
        let inv = 1. / delta.len2().max(0.0001);
        let scale = 0.92 / (self.lens.f * d);
        let bright = paint(c, 0xffdfaf, if c == RED { 0.07 } else { 0.21 });
        let dark = if c == GLASS {
            INK
        } else {
            paint(c, 0x351f39, if c == RED { 0.36 } else { 0.45 })
        };
        let half = paint(c, dark, 0.49);
        let deepest = paint(dark, 0x1f1326, 0.49);
        for y in y0..y1 {
            let dy = y as f32 + 0.5 - o.y;
            for x in x0..x1 {
                let off = v(x as f32 + 0.5 - o.x, dy);
                let t = (off.dot(delta) * inv).clamp(0., 1.);
                let dv = off - delta * t;
                let radius = (ar + (br - ar) * t).max(0.35);
                let z2 = radius * radius - dv.len2();
                if z2 < 0. {
                    continue;
                }
                let rise = z2.sqrt();
                let w = sa.w + (sb.w - sa.w) * t;
                let zi = w * (1. + rise * scale);
                let idx = y * self.n + x;
                if self.depth[idx] > zi {
                    continue;
                }
                let grain = self.pigment
                    [((y - y0 + id as usize * 19) & 511) * 512 + ((x - x0) & 511)]
                    as f32;
                let f = 1. / radius;
                let l = (-0.71 * dv.x - 0.57 * dv.y + 0.24 * rise) * f + grain * 0.009;
                let mut dye = if l < -0.56 {
                    deepest
                } else if l < -0.22 {
                    dark
                } else if l < -0.07 {
                    half
                } else if l < 0.61 {
                    c
                } else {
                    bright
                };
                if c == GLASS {
                    let nx = dv.x * f;
                    let ny = dv.y * f + 0.19 * nx * nx + 0.023 * nx;
                    dye = if ny > 0.49 && ny < 0.85 && nx.abs() < 0.77 {
                        0xe3c3ac
                    } else if ny > 0.36 {
                        0x534044
                    } else if ny < -0.51 {
                        0x464453
                    } else if ny < -0.05 {
                        0x343345
                    } else {
                        0x1b1520
                    };
                    if (nx + 0.49).powi(2) * 4.1 + (ny - 0.07).powi(2) < 0.111
                        || ((nx - 0.1).powi(2) + 2.14 * (ny - 0.63 + 0.07 * nx).powi(2) < 0.21)
                        || ((nx + 0.17).powi(2) + (ny - 0.37).powi(2) < 0.008)
                    {
                        dye = if ny < 0.37 { 0xfffbe6 } else { 0xe9d1bd }
                    }
                    if nx > 0.64 && nx < 0.72 && ny < 0.39 && ny > 0.05 {
                        dye = WHITE
                    }
                } else if l < -0.23
                    && c != INK
                    && (x as i32 - x0 as i32 + ((y - y0) as f32 * 0.74) as i32)
                        % (3 * self.density) as i32
                        == 0
                {
                    dye = paint(dye, INK, 0.38)
                }
                self.pixels[idx] = tone(dye, grain * 0.83 + (rise * f - 0.5) * 6.5);
                self.depth[idx] = zi;
                self.edges[idx] = id;
            }
        }
    }
    pub(super) fn finish(&mut self) {
        let [x0, y0, x1, y1] = self.bounds;
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let width = if self.density > 2 { 2 } else { 1 };
        let n = self.n;
        for y in y0.max(width)..y1.min(self.m - width) {
            for x in x0.max(width)..x1.min(n - width) {
                let i = y * n + x;
                let id = self.edges[i];
                if id == 0 {
                    continue;
                }
                let mut strength = 0f32;
                for j in [i - width, i + width, i - n * width, i + n * width] {
                    if self.edges[j] == 0 {
                        strength = 1.;
                        break;
                    }
                    if self.edges[j] != id && self.depth[j] < self.depth[i] {
                        strength = strength.max(if id > 90 { 0.38 } else { 0.81 });
                    }
                }
                if strength > 0. {
                    self.pixels[i] = paint(self.pixels[i], 0x241620, strength);
                }
            }
        }
        for y in y0..y1 {
            self.edges[(y * n + x0)..(y * n + x1)].fill(0);
        }
    }
    fn shade_limb(&mut self, a: Pt, b: Pt, ra: f32, rb: f32) {
        let a = a.floor();
        let b = b.floor();
        let axis = if (b.p - a.p).len2() < 0.0001 {
            v(1., 0.)
        } else {
            (b.p - a.p).unit()
        };
        let off = axis.perp();
        let c = 0x483448;
        self.facet(
            a.shift(off * ra, 0.),
            a.shift(-off * ra, 0.),
            b.shift(off * rb, 0.),
            c,
            0.53,
        );
        self.facet(
            b.shift(off * rb, 0.),
            b.shift(-off * rb, 0.),
            a.shift(-off * ra, 0.),
            c,
            0.53,
        );
        for (o, r, along) in [(a, ra, -axis), (b, rb, axis)] {
            let mut p = o.shift(off * r, 0.);
            for (u, t) in [
                (0.5, 0.866),
                (0.866, 0.5),
                (1., 0.),
                (0.866, -0.5),
                (0.5, -0.866),
                (0., -1.),
            ] {
                let next = o.shift((off * t + along * u) * r, 0.);
                self.facet(o, p, next, c, 0.53);
                p = next;
            }
        }
    }
    // The helmet follows gaze independently of torso yaw. Curved material bands
    // are rings of actual geometry so the visor can disappear behind the shell.
    fn helmet(&mut self, h: Pt, f: V, s: f32, hero: bool) {
        let d = f * s;
        let n = d.perp();
        let shell = if hero { 0xfff0de } else { 0xafaab0 };
        let at = |x: f32, y: f32, z: f32| h.shift(d * x + n * y, z * s);
        self.ball(h, 9.6 * s, shell, 30);
        self.part(
            at(0., 0., -6.2),
            at(-0.5, 0., -7.3),
            7.3 * s,
            6.8 * s,
            INK,
            31,
        );
        self.ball(at(4.6, 0., -1.8), 8.48 * s, BLACK, 32);
        self.ball(at(6.74, 0., -2.25), 7.6 * s, GLASS, 33);
        for side in [-1., 1.] {
            self.ball(at(-0.8, 8.9 * side, -0.8), 2.91 * s, INK, 36);
            self.ball(at(-0.8, 10.2 * side, -0.8), 2.1 * s, METAL, 37);
            self.ball(at(-0.8, 11.5 * side, -0.8), 0.85 * s, GOLD, 94);
        }
        for (rad, z, radius, col, tag) in [
            (9.4, 2.2, 1.03, INK, 35),
            (8.61, 4., 1.41, if hero { 0xfa372a } else { 0xcf843e }, 38),
            (7.44, 5.62, 0.56, BONE, 94),
        ] {
            for i in 0..16 {
                let point = |j: i32| {
                    let u = V::dir(j as f32 * TAU / 16.);
                    at(rad * u.x + u.x.max(0.) * 2.04, rad * u.y, z + 0.68 * u.x)
                };
                self.part(point(i), point(i + 1), radius * s, radius * s, col, tag);
            }
        }
        self.part(
            at(-4., 0., 8.25),
            at(0.7, 0., 9.33),
            1.46 * s,
            1.17 * s,
            SLATE,
            39,
        );
        self.ball(at(1.4, 0., 9.3), 0.61 * s, WHITE, 98);
        for k in [-1., 1.] {
            self.ball(at(-7., k * 3.3, 6.05), 0.63 * s, BLACK, 96);
        }
    }
    fn walker(
        &mut self,
        p: V,
        face: V,
        vel: V,
        phase: f32,
        pace: f32,
        hero: bool,
        kind: u8,
        recoil: f32,
        stun: f32,
        load: f32,
        ready: f32,
        wounds: u8,
        tip: V,
    ) {
        let s = if hero {
            1.105
        } else if kind == 1 {
            0.94
        } else {
            0.87
        };
        let f = face;
        let n = f.perp();
        let run = vel.unit();
        let beat = phase.cos();
        let compression = (phase * 2.).cos() * pace;
        let clock = (self.clock * 20.).floor() * 0.05;
        let breath = (clock * 3.63 + p.y * 0.09).sin();
        let p0 = p + run * (pace * 0.6);
        let hips = pt(
            p0 + n * (1.04 * beat * pace),
            s * (26. + compression * 1.32 - stun * 4.2),
        );
        let bust = hips.shift(
            f * (1.13 + pace * 1.38 - stun * 4.5 - recoil * 1.6) + run * (pace * 1.4)
                - n * (1.3 * pace * beat),
            s * (16.5 + breath * 0.43 - pace * 1.05 - stun * 2.2),
        );
        let aim = if hero {
            f.rot(V::dir(
                0.57 * ready + 0.075 * breath * ready + 0.16 * pace * beat,
            ))
        } else {
            f
        };
        let skull = bust.shift(
            f * (1.94 - recoil * 1.4 + 0.76 * pace) + n * (0.57 * stun),
            s * (13.56 - 2.83 * load + recoil * 1.6),
        );
        let hip_dir = if pace > 0.03 {
            f.turn(run, pace * 0.85)
        } else {
            f
        };
        let sideways = hip_dir.perp();
        let cloth = if hero {
            0xe7ded6
        } else if kind == 1 {
            0x956052
        } else {
            0x656274
        };
        let vest = if hero { 0xeee0d3 } else { 0x40323d };
        let knee_pad = if hero { 0xb9aeb6 } else { 0x5a5160 };
        let n = n * s;
        let f = f * s;
        let mut legs = [(hips, hips, hips, hips); 2];
        for (j, side) in [-1., 1.].into_iter().enumerate() {
            let angle = phase + if j == 0 { 0. } else { TAU * 0.5 };
            let u = (angle / TAU + 0.249).rem_euclid(1.);
            let contact = if hero { 0.376 } else { 0.48 };
            let swing = ((u - contact) / (1. - contact)).clamp(0., 1.);
            let travel = if u < contact {
                0.5 - u / contact
            } else {
                ease(swing) - 0.5
            };
            let lift = (swing * TAU * 0.5).sin().max(0.) * pace;
            let step = run * (travel * pace * if hero { 30.5 } else { 23. });
            let foot = pt(
                p + sideways * side * (6.9 + lift * 1.25) * s
                    + hip_dir * side * (-5.81 * (1. - pace))
                    + step,
                s * (3.75 + lift * 9.8),
            );
            let root = hips.shift(sideways * 5.23 * side * s, 0.);
            let mid = root.to(foot, 0.51);
            let knee = mid.shift(
                hip_dir * (4.43 + lift * 7.4 + stun * 1.2) * s + sideways * 1.28 * side,
                0.87 * lift,
            );
            let toe = foot.shift(hip_dir * 5.4 + sideways * side * 1.21, -0.57 - lift * 1.83);
            legs[j] = (root, knee, foot, toe);
        }
        self.shadows = true;
        self.shade_limb(hips, bust, 8.5 * s, 12.3 * s);
        self.shade_limb(bust, skull, 12. * s, 9.3 * s);
        self.shade_limb(skull, skull.shift(v(-5., 4.), 0.), 9.3 * s, 7. * s);
        self.shade_limb(bust, pt(tip, 34. * s), 6. * s, 1.92 * s);
        for (a, b, c, t) in legs {
            self.shade_limb(a, b, 4.8 * s, 4.4 * s);
            self.shade_limb(b, c.shift(O, -3.), 4. * s, 3.2 * s);
            self.shade_limb(c.shift(O, -3.), t.shift(O, -3.), 3.4 * s, 3.83 * s);
        }
        self.shadows = false;
        self.begin();
        for (j, (root, knee, foot, toe)) in legs.into_iter().enumerate() {
            let k = (j * 8) as u8 + 1;
            self.part(root, knee, 5.52 * s, 4.32 * s, cloth, k);
            self.part(knee, foot, 4.03 * s, 3.02 * s, SLATE, k + 1);
            self.part(knee.to(foot, 0.39), foot, 4.2 * s, 3.63 * s, cloth, k + 2);
            self.part(foot, toe, 3.78 * s, 3.39 * s, BLACK, k + 3);
            self.part(
                foot.to(knee, 0.19),
                foot.to(knee, 0.31),
                3.82 * s,
                3.94 * s,
                METAL,
                k + 2,
            );
            let plate = root
                .to(knee, 0.34)
                .shift(sideways * (if j == 0 { -4.6 } else { 4.6 }) * s, 0.);
            self.part(
                plate,
                plate.shift(O, -3. * s),
                2.92 * s,
                2.73 * s,
                SLATE,
                81,
            );
            self.ball(
                plate.shift(sideways * if j == 0 { -2.66 } else { 2.66 }, 0.),
                0.67 * s,
                GOLD,
                89,
            );
            self.part(
                foot.shift(O, -2.),
                toe.shift(O, -2.),
                3.1 * s,
                3.55 * s,
                INK,
                k + 3,
            );
            self.part(
                knee,
                knee.shift(hip_dir * 1.85, 0.),
                4.3 * s,
                3.74 * s,
                knee_pad,
                k + 4,
            );
            self.part(
                knee.to(foot, 0.34),
                knee.to(foot, 0.39),
                4.51 * s,
                4.48 * s,
                INK,
                k + 5,
            );
            self.ball(
                root.to(knee, 0.41).shift(hip_dir * 3.15, 0.),
                2.75 * s,
                vest,
                k + 6,
            );
        }
        self.part(hips, bust, 8.35 * s, 11.1 * s, SLATE, 17);
        self.part(
            hips.shift(-f * 0.7, 1.),
            bust.shift(-f * 1.8, -0.44),
            8.8 * s,
            10.3 * s,
            vest,
            18,
        );
        self.part(
            hips.to(bust, 0.52).shift(f * 3., 0.),
            bust.shift(f * 1.1, 0.),
            7.68 * s,
            9.23 * s,
            BLACK,
            19,
        );
        self.part(
            hips.shift(-n * 5., 2.),
            hips.shift(n * 5., 2.),
            6.13 * s,
            6.13 * s,
            INK,
            21,
        );
        self.part(bust, skull, 7. * s, 6.8 * s, BLACK, 22);
        for side in [-1., 1.] {
            let hook = hips.shift(n * side * 9., 1.9);
            self.part(hook, hook.shift(-f, -5.1 * s), 3.2 * s, 3.81 * s, vest, 23);
            self.ball(hook.shift(n * side * 3.3, 0.), 1.1 * s, GOLD, 95);
            for k in 0..5 {
                let at = bust.shift(
                    f * (9.37 - k as f32 * 0.21) + n * side * (4.7 - k as f32 * 0.46),
                    1. - k as f32 * 2.4 * s,
                );
                self.part(
                    at,
                    at.shift(n * side * 1.81, 0.7),
                    0.87 * s,
                    1.07 * s,
                    GOLD,
                    74,
                );
            }
        }
        // Boxy pressure pack with a folded hood, recessed vents and clasp.
        let pack = bust.shift(-f * 10.7, -0.7 * s + 0.58 * compression);
        for j in -2..=2 {
            let a = pack.shift(n * (j as f32 * 2.22), 5. * s);
            self.part(
                a,
                a.shift(-f * 0.73, -18.52 * s),
                4.7 * s,
                4.38 * s,
                if hero { BODY } else { METAL },
                24,
            );
        }
        self.part(
            pack.shift(-n * 5., 6.98 * s),
            pack.shift(n * 5., 6.98 * s),
            2.85 * s,
            2.85 * s,
            vest,
            25,
        );
        for side in [-1., 1.] {
            let edge = pack.shift(n * side * 6.5 - f * 3., 2.2 * s);
            self.part(
                edge,
                edge.shift(-f, -15. * s),
                1.44 * s,
                1.57 * s,
                METAL,
                26,
            );
        }
        for k in 0..4 {
            let a = pack.shift(-f * 5.32 - n * 2.41, (-6.4 - 1.8 * k as f32) * s);
            self.part(a, a.shift(n * 4.9, 0.), 0.52 * s, 0.52 * s, SLATE, 96);
        }
        let strip = pack.shift(-f * 4.85, 1.7 * s);
        self.part(
            strip,
            strip.shift(n * 3.91, 0.),
            1.1 * s,
            1.1 * s,
            if hero { RED } else { GOLD },
            27,
        );
        for side in [-1., 1.] {
            let tab = pack.shift(n * side * 8.52, 1.8 * s);
            self.part(
                tab,
                tab.shift(-f * 0.14, -7. * s),
                1.74 * s,
                1.92 * s,
                SLATE,
                68,
            );
            self.part(
                tab,
                tab.shift(-f * 0.14, -5.9 * s),
                1.82 * s,
                1.93 * s,
                BONE,
                69,
            );
            for j in 0..3 {
                let latch = tab.shift(n * side * 1.86, -(1.8 * j as f32 + 1.) * s);
                self.part(
                    latch,
                    latch.shift(-f * 0.95, -0.12),
                    0.41 * s,
                    0.4 * s,
                    INK,
                    97,
                );
            }
            let base = pack.shift(n * side * 6.8, 2.6 * s);
            let mut last = base;
            for k in 1..=10 {
                let t = k as f32 / 10.;
                let angle = t * TAU * 0.5;
                let j = base
                    .to(bust.shift(n * side * 6.8 + f * 5.72, 3.9 * s), t)
                    .shift(n * side * 0.17, 6.68 * angle.sin() * s);
                self.part(
                    last,
                    j,
                    1.31 * s,
                    1.31 * s,
                    if k % 2 == 0 { COPPER } else { GOLD },
                    71,
                );
                last = j;
            }
        }
        self.helmet(skull, aim, s, hero);
        let z = 38. * s + compression * 0.44 + recoil * 3.76 - 5.1 * ready - load * 9. - stun * 6.;
        let flare = pt(tip, z - 3.8 * ready + recoil * 3.4);
        let hand = pt(tip - f * 11.6 + n * 0.7, z);
        for (j, side) in [-1., 1.].into_iter().enumerate() {
            if wounds >= 2 && j == 1 {
                continue;
            }
            let k = j as u8 * 7 + 42;
            let upper = bust.shift(n * (9.7 * side) - f * (1.2 * side + 0.61), -0.4);
            let wrist = hand.shift(
                n * side * 1.91 - f * (0.81 + side * 1.73 + load * 4.),
                -1. - side * 0.55 - load * side * 3.41,
            );
            let elbow = upper.to(wrist, 0.46).shift(
                n * side * (5.16 + load * 0.81) - f * 2.7,
                -7.5 * s + 0.59 * beat * side * pace,
            );
            self.part(upper, elbow, 5.7 * s, 4.13 * s, cloth, k);
            self.ball(upper, 5.82 * s, vest, k + 1);
            let badge = upper.shift(n * (side * 5.48), 0.);
            self.part(
                badge,
                badge.shift(f * 1.7, 0.33),
                1.18 * s,
                1.1 * s,
                if hero { RED } else { GOLD },
                k + 2,
            );
            self.part(elbow, wrist, 4.49 * s, 3.33 * s, cloth, k + 3);
            self.part(
                elbow.to(wrist, 0.48),
                elbow.to(wrist, 0.66),
                4.02 * s,
                4.11 * s,
                BLACK,
                k + 4,
            );
            self.ball(wrist, 3.61 * s, COPPER, k + 5);
            self.part(
                wrist,
                hand,
                2.94 * s,
                2.97 * s,
                if hero { 0xda955c } else { INK },
                k + 5,
            );
        }
        let stock = hand.shift(-f * 5.28, 1.49 * s);
        self.part(
            stock,
            hand.shift(f * 4., 1.5 * s),
            2.81 * s,
            2.46 * s,
            INK,
            65,
        );
        self.part(
            stock.shift(O, 1.85 * s),
            hand.shift(f * 4., 3. * s),
            1.22 * s,
            1.4 * s,
            GOLD,
            66,
        );
        self.part(
            hand.shift(f * 3., 2. * s),
            flare,
            1.62 * s,
            1.81 * s,
            BLACK,
            67,
        );
        self.ball(flare, 1.12 * s, BONE, 92);
        self.finish();
        // Pressure seams and worn fasteners, inked on the surface of the pack.
        for side in [-1., 1.] {
            let da = pack.shift(n * side * 8.88, 2.3 * s);
            for j in 0..5 {
                let q = da.shift(-f * 2.0, (-j as f32 * 2.1 - 5.1) * s);
                self.pen(q, q.shift(f * 1.82, 0.58 * s), 0.38, INK, 0.84);
            }
        }
    }
    pub(super) fn action(&mut self, g: &Game) {
        let w = &g.world;
        for r in &w.rocks {
            if r.live
                && self.inside(r.p, 45.)
                && self.lens.dist(r.p) < 568.
                && w.clear(
                    g.player.p,
                    r.p - (r.p - g.player.p).unit() * (r.radius + 0.42),
                )
            {
                self.object(r)
            }
        }
        for d in &w.doors {
            if self.inside(d.pivot, 108.) && self.lens.dist(d.pivot) < 516. {
                self.gate(d)
            }
        }
        for b in &g.guards {
            if b.state != State::Patrol || !self.inside(b.p, 48.) || self.lens.dist(b.p) > 545. {
                continue;
            }
            if !w.clear(g.player.p, b.p) && (b.p - g.player.p).len() > 122. {
                continue;
            }
            self.walker(
                b.p,
                b.face,
                b.vel,
                b.stride,
                (b.vel.len() / 55.).min(1.),
                false,
                b.kind,
                b.recoil * 6.5,
                (b.stun * 8.).min(1.),
                0.,
                0.,
                b.wounds,
                b.lamp(w).tip,
            );
        }
        if g.death > 0. {
            return;
        }
        let p = &g.player;
        if p.beast {
            self.beast(p, 1. - ease(g.time / 0.23));
            return;
        }
        let ready = 1. - ease(g.time / 0.195);
        let face = p.face.rot(V::dir(ready * 1.99));
        let tip = p.p + face * ((p.lamp(w).tip - p.p).len() + 5.1 * ready);
        let load = (p.reload / REFILL * TAU * 0.5).sin();
        self.walker(
            p.p, face, p.vel, p.stride, p.pace, true, 0, p.recoil, 0., load, ready, 0, tip,
        );
    }
    fn beast(&mut self, p: &Player, ready: f32) {
        let a = p.leap;
        let active = p.pace;
        let beat = (p.stride - 0.5).sin() * active;
        let sit = ((p.stride * 2.).sin() * 0.5 + 0.5) * active;
        let scale = a.lift * 43.;
        let stretch = a.reach;
        let bend = a.curl;
        let f = p.face.rot(V::dir(ready * 1.93));
        let n = f.perp();
        let h = p.hips.rot(V::dir(ready * 1.42));
        let b = h.perp();
        let slash = (a.slice * TAU * 0.5).sin().max(0.);
        let tilt = a.hand * slash * (1. - 2. * a.slice);
        let back = pt(
            p.p - h * (9. + stretch * 6. - bend * 3.) - b * (beat * 2.77),
            scale + 15. - bend * 6. + sit * 4. + stretch * 5.,
        );
        let neck = pt(
            p.p + f * (5.6 + stretch * 6.9 - bend * 3.1) - n * (beat * 2.2 - tilt * 6.),
            scale + 26. - bend * 11. - sit * 4.4 - a.crush * 6.
                + 1.18 * (self.clock * 3.8).sin()
                + a.grip * 7.,
        );
        let gaze = neck.shift(
            f.rot(V::dir(0.5 * ready)) * (8.8 + stretch * 3.) + n * (tilt * 2.5),
            4.1 - 3. * stretch,
        );
        self.shadows = true;
        self.shade_limb(back, neck, 10., 16.);
        self.shade_limb(neck, gaze, 15., 10.);
        self.shadows = false;
        self.begin();
        let coat = 0xfff2e0;
        self.part(back, neck, 9., 13.5, 0xcabfbe, 1);
        self.part(back.shift(O, 2.), neck.shift(O, 1.), 7.6, 13., coat, 1);
        for side in [-1., 1.] {
            let j = usize::from(side > 0.);
            let tag = if j == 0 { 5 } else { 27 };
            let foot = &p.paws[j + 2];
            let palm = &p.paws[j];
            let hip = back.shift(b * side * 5.2, 0.);
            let mut heel = pt(
                (p.p - h * (15. + stretch * 11. - bend * 4.) + b * side * 7.6)
                    .to(foot.at, foot.weight),
                3. + foot.up * 9. + scale + stretch * 4.,
            );
            let mut fist = pt(
                (p.p + f * (14. + stretch * 21. - bend * 2.) + n * side * (17. - 8. * stretch))
                    .to(palm.at, palm.weight),
                4.1 + palm.up * 10. + scale + stretch * 18.,
            );
            if let Some(w) = a.wall {
                let axis = w.normal.perp();
                let dir = if axis.dot(f) < 0. { -axis } else { axis };
                let brace = (-side * w.normal.dot(n) * 2.).clamp(0., 1.) * a.brace;
                heel = heel.to(pt(w.plant - w.normal * 17. + dir * (-8.), 18.), brace);
                fist = fist.to(pt(w.plant - w.normal * 17. + dir * 7.7, 37.), brace);
            }
            let kick = hip.to(heel, 0.51).shift(
                h * (6.5 + bend * 4. + foot.up * 2.) + b * side * 4.,
                0.7 + foot.up * 4.5,
            );
            let shoulder = neck.shift(
                n * (side * 10.) + f * (beat * side * 2. + tilt * side * 8.),
                1.3,
            );
            let swing = if a.paired || a.hand == side {
                slash
            } else {
                0.
            };
            let swipe = f.rot(V::dir(side * (1.27 - a.slice * 2.64)));
            fist = fist.to(
                shoulder.shift(swipe * 24., -3.6 + 8. * a.slice),
                swing.sqrt(),
            );
            let elbow = shoulder
                .to(fist, 0.55)
                .shift(n * side * (6.6 - 2.8 * stretch) - f * 5., 3.2 + 6. * swing);
            self.shadows = true;
            self.shade_limb(hip, heel, 5., 3.1);
            self.shade_limb(shoulder, elbow, 6.6, 5.);
            self.shade_limb(elbow, fist, 4.9, 4.2);
            self.shadows = false;
            self.part(hip, kick, 6.1, 5.2, 0xded9d8, tag);
            self.part(kick, heel, 4.1, 3., SLATE, tag + 1);
            self.part(heel, heel.shift(h * 4.2, 0.), 3.5, 3.14, INK, tag + 2);
            self.part(shoulder, elbow, 8.7, 5.33, coat, tag + 3);
            self.part(elbow, fist, 5.91, 4.1, 0xdbcfc6, tag + 4);
            self.ball(fist, 4.97, SLATE, tag + 5);
            self.part(neck, shoulder, 11.4, 8.2, coat, 3);
            let fingers = f.to(swipe, swing).unit();
            for k in -1..=1 {
                let m = k as f32;
                let base = fist.shift(fingers.perp() * (2.34 * m), 0.);
                let tip = base.shift(fingers * 5.42 + fingers.perp() * m, 0.);
                self.part(base, tip, 1.92, 1.36, BLACK, tag + 6);
                self.part(
                    tip,
                    tip.shift(fingers * (4.48 - m.abs()), -2.),
                    1.35,
                    0.19,
                    BONE,
                    tag + 7,
                );
                if swing > 0.3 {
                    let mut from = tip;
                    for l in 1..7 {
                        let u = l as f32 / 7.;
                        let q = shoulder.shift(
                            swipe.rot(V::dir(-u * side * 0.93)) * (29. + m * 2.7),
                            -3.6 + 8. * a.slice + u * 8.,
                        );
                        self.pen(from, q, (1. - u) * 1.62, WHITE, swing);
                        from = q;
                    }
                }
            }
            for k in 0..7 {
                let t = k as f32 / 6.;
                let a = neck.shift(n * side * (4.9 + 11.2 * t) + f * 1., 9.1 - 3.2 * t);
                let end = a.shift(
                    -f * (14.5 + 1.3 * (k as f32 * 2.9).cos() - t * 3.2) + n * side * 1.62,
                    1.34 - t * 4.8 + 0.94 * beat,
                );
                self.part(
                    a,
                    end,
                    3.35 - t,
                    0.29,
                    if k % 3 == 0 { 0xede2da } else { 0xfff7e2 },
                    80 + k,
                );
            }
        }
        self.ball(gaze, 8.66, WHITE, 59);
        let mask = gaze.shift(f * 5., -2.62);
        self.part(mask, mask.shift(f * 4.74, -2.), 6.37, 4.9, INK, 60);
        for side in [-1., 1.] {
            let eye = mask.shift(n * side * 4. + f * 3., 3.3);
            self.part(eye, eye.shift(n * side * 1.82, 0.77), 1.03, 0.6, RED, 62);
            self.part(
                gaze.shift(n * side * 4., 2.92),
                gaze.shift(n * side * 7.63 - f * 4.35, 8.71),
                2.61,
                0.52,
                SLATE,
                64,
            );
            self.part(
                mask.shift(f * 5.51 + n * side * 3., -4.),
                mask.shift(f * 6.7 + n * side * 3., -7.),
                1.1,
                0.22,
                BONE,
                67,
            );
        }
        self.finish();
    }
    fn gate(&mut self, d: &Door) {
        self.begin();
        let a = pt(d.pivot, 1.);
        let b = pt(d.end(), 1.);
        self.part(a, a.shift(O, 32.), 2.83, 2.7, SLATE, 1);
        for j in 0..5 {
            let z = 5.8 * j as f32 + 2.;
            self.part(
                a.shift(O, z),
                b.shift(O, z),
                3.4,
                3.25,
                if j == 3 { GOLD } else { 0xa78a7b },
                2 + j,
            );
        }
        self.part(a.shift(O, 30.), b.shift(O, 30.), 2., 2., INK, 9);
        for t in [0.1, 0.92] {
            let k = a.to(b, t);
            self.part(k, k.shift(O, 31.), 4.1, 3.81, SLATE, 10);
        }
        self.finish();
    }
    fn object(&mut self, r: &Rock) {
        let p = pt(r.p, 0.);
        let s = r.radius;
        self.begin();
        self.shadows = true;
        self.shade_limb(
            p,
            p.shift(O, if r.fuel { 30. } else { s * 0.7 }),
            s,
            s * 0.89,
        );
        self.shadows = false;
        if r.fuel {
            self.part(
                p.shift(O, 6.),
                p.shift(O, 23.),
                s * 0.88,
                s * 0.88,
                0xd6382c,
                9,
            );
            for (j, z) in [4.1, 14.6, 26.9].into_iter().enumerate() {
                for k in 0..16 {
                    let ring = |a: i32| p.shift(V::dir(TAU * a as f32 / 16.) * (s * 0.87), z);
                    self.part(ring(k), ring(k + 1), 1.34, 1.34, INK, j as u8 + 10);
                }
            }
            self.ball(p.shift(O, 26.), s * 0.75, 0xb6342a, 14);
            self.part(
                p.shift(v(-5., 3.), 32.),
                p.shift(v(-5., 3.), 36.),
                2.4,
                2.37,
                GOLD,
                15,
            );
            let plate = p.shift(v(-s * 0.87, 0.), 20.);
            self.part(
                plate.shift(v(0., -3.), 0.),
                plate.shift(v(0., 3.), 0.),
                2.75,
                2.75,
                BONE,
                19,
            );
            self.ball(plate.shift(v(-2.55, 0.), 0.), 1.3, BLACK, 21);
        } else {
            let mut rng = Rng(r.seed | 1);
            self.ball(p, s * 0.88, 0x9e7973, 2);
            for _ in 0..5 {
                let q = p.shift(rng.dir() * (s * 0.49), rng.f() * s * 0.38);
                self.part(
                    q,
                    q.shift(rng.dir() * (s * 0.19), s * 0.18),
                    s * 0.55,
                    s * 0.39,
                    0xba917c,
                    3,
                );
            }
        }
        self.finish();
    }
}

use crate::{game::*, math::*, render::*};

impl View {
    pub fn runner(&mut self, p: &Player, time: f32, lamp: Beam) {
        if p.beast {
            self.creature(p, time);
        } else {
            self.person(p, time, lamp);
        }
    }

    // Keep the light tip on the simulated endpoint even when the
    // shoulders recoil or the hood turns toward the player.
    pub fn guard(&mut self, g: &Guard, id: usize, time: f32, world: &crate::world::World) {
        let lamp = g.lamp(world);
        let center = self.pos(g.p);
        let s = self.scale;
        let pace = (g.vel.len() / 105.).min(1.);
        let w = (g.stride * 1.1).sin() * pace;
        let age = g.hit_age;
        let gone = g.state == State::Gone;
        let fall = if gone { ease(age / 0.258) } else { 0. };
        let snap = g.stagger();
        let follow = ease((age - 0.007) / 0.055) * (1. - ease((age - 0.074) / 0.122));
        let balance = &g.balance;
        let sway = balance.sway.rot(self.axis) * s;
        let hood = balance.hood.rot(self.axis) * s;
        let recoil = ease(g.recoil / 0.13);
        let aim = lamp.face.rot(self.axis);
        let rest = aim.rot(V::dir((time * 4.2 + id as f32).sin() * 0.026 + w * 0.09));
        // The struck shoulder turns first. Weight transfers to the hips
        // later and stays there between hits, even after the impulse fades.
        let visible = g.visible_wounds();
        let transfer = |stage| {
            if g.previous_wounds >= stage {
                1.
            } else if g.wounds >= stage {
                ease((age - 0.012) / 0.10)
            } else {
                0.
            }
        };
        let fold = transfer(2);
        let sink = transfer(3);
        let buckle = transfer(4);
        let lean = g.hit_side(1) * (0.13 * fold) + g.hit_side(2) * (0.26 * sink + 0.22 * buckle);
        let struck = g.hit_side(g.wounds.saturating_sub(1).min(3) as usize);
        let chest = if g.wounds == 2 { snap } else { 0. };
        let twist = g.suit_angle(id) + lean + balance.turn + struck * chest * 0.10;
        let roll = balance.side * fall * 1.60;
        let heading = rest.rot(V::dir(lean * 0.34 + balance.hood_turn * 0.82 + roll));
        let f = heading.rot(V::dir(twist)) * s;
        let n = f.perp();
        let d = heading * s;
        let impact = g.shove.unit().rot(self.axis) * s;
        let throw = sway
            + impact * (chest * 1.7 + fall * 15.)
            + n * (lean * 6.5)
            + f * (fold * 1.1 + buckle * 2.);
        // Keep the shoulders out of the masonry. A diagonal hit can still
        // slide along the wall, even with no space behind the guard.
        let clip = |offset: V, radius| {
            let world_offset = offset.rot(v(self.axis.x, -self.axis.y)) * (1. / s);
            let clipped = world.resolve(g.p + world_offset, radius);
            (clipped - g.p).rot(self.axis) * s
        };
        let throw = if throw.len2() > 0.001 {
            clip(throw, 10.)
        } else {
            O
        };
        let p = d * 0.8 + d.perp() * 0.06 - f * (ease(g.recoil / 0.13) * 2.1) + throw;
        let shape = 0.94;
        let ink = if g.kind == 1 { 0xffffbf20 } else { 0xffffdb32 };
        let cloth = if g.kind == 1 { 0xffe6a11b } else { 0xfff3c02b };
        // The upper sleeve gives first. The cuff trails the elbow, then
        // hangs lower after the first impact, even in the next idle pose.
        let damage = |side: f32| {
            if g.wounds > 0 && g.hit_side(0) == side {
                if g.wounds == 1 {
                    ease((age + 0.018) / 0.112)
                } else {
                    1.
                }
            } else {
                0.
            }
        };
        let missing = |side| visible >= SLEEVE_HIT && g.lost_arm(side);
        let local = |side| {
            if matches!(g.wounds, 1 | SLEEVE_HIT) && side == struck {
                1.
            } else {
                0.
            }
        };
        let hit = |side| local(side) * snap;
        let loose = |side| local(side) * follow;
        let shoulder = |side: f32| {
            p + n * side * (9.2 * shape - 2.5 * chest + 0.8 * damage(side))
                - f * (if side > 0. { 2.8 } else { 2.5 })
                + impact * (hit(side) * 4.7)
                + f * (damage(side) * 1.55)
        };
        let left = shoulder(1.);
        let right = shoulder(-1.);
        let crown = p - f * (6.6 - 0.6 * w) + n * 0.55;
        let tip = (self.pos(lamp.tip) - center).to(p + d * 10., fall);
        let offset = if g.kind == 1 {
            0.7
        } else {
            5.1 + (id as f32 * 1.8).sin() * 2.18
        };
        // The torso hit pulls both hands in. The sleeve impacts
        // instead swing a single elbow out and let the cuff follow.
        let hand = p - throw * (0.44 * (1. - fall))
            + d * (14. - recoil * 4. - chest * 5.).min((tip.len() / s - 4.).max(6.))
            + d.perp() * (offset * 0.46);
        let elbow = p + f * (chest * 3.6) - n * (chest * 2.)
            + f * (1.1 + w * 1.1 + damage(1.) * 3.)
            + n * (10.52 * shape + hit(1.) * 5.6 + damage(1.) * 2.)
            + impact * (loose(1.) * 6.8);
        let arm = p + f * (5.5 + damage(-1.) * 2. + chest * 2.) + n * (chest * 2.)
            - n * (10.5 * shape + hit(-1.) * 5.6 + damage(-1.) * 2.)
            + impact * (loose(-1.) * 6.8);
        let wrist = |side: f32, joint: V| {
            if missing(-side) {
                return hand;
            }
            let low = joint + f * (6. + loose(side) * 1.65) + n * side * (1. + loose(side) * 3.6);
            hand.to(
                low,
                (damage(side) * 0.72 + loose(side) * 0.78).min(1.) * (1. - 0.8 * chest),
            )
        };
        let glove_l = wrist(1., elbow);
        let glove_r = wrist(-1., arm);
        let exposure = self.exposure(center);
        let m = &mut self.figure;
        let base = m.bounds(
            center,
            tip,
            self.density,
            (24. + 8. * snap
                + 12. * fall
                + sink * 5.
                + buckle * 5.
                + balance.sway.len()
                + balance.feet[0].len().max(balance.feet[1].len()))
                * s,
            &self.stock,
            heading,
        );
        m.fall = fall.max(fold * 0.07 + sink * 0.15 + buckle * 0.28 + balance.sway.len() * 0.036);
        if gone {
            m.opacity = 1. - ease((age - 0.164) / (REACTION_TIME - 0.164));
        }
        m.fill = -0.025 + exposure * 0.041 + recoil * 0.034;
        m.key = v(-0.46, -0.65);
        let walk = g.vel.unit().rot(self.axis) * s;
        let hips = n.rot(V::dir(-balance.turn * 0.82 - balance.hood_turn * 0.44));
        let pelvis = p - throw * 0.79 + hood * 0.18;
        // Anchor the far boot first. The second foot makes a short
        // catching step as the hips take the weight of the impact.
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            // On the final hit the detached boots already have their own motion.
            if gone && visible == g.wounds {
                break;
            }
            // The knee kicks back on contact while the hips are still high.
            let kick = if g.wounds == 4 && side == g.hit_side(3) {
                snap
            } else {
                0.
            };
            let knee_hit = if side == g.hit_side(3) {
                (buckle + 0.52 * kick).min(1.)
            } else {
                0.
            };
            let catch = if side == g.hit_side(2) { sink } else { 0. };
            let thigh = pelvis + hips * (side * 4.3);
            let reach = balance.feet[i].rot(self.axis) * (s * (1. - 0.67 * knee_hit));
            let foot = thigh - sway * 0.21 - hood * 0.18
                + walk * (side * w * 9.7) * (1. - knee_hit)
                + reach
                + hips * side * (7.3 * knee_hit + 3. * catch)
                - f * (10.4 * knee_hit + 5.8 * catch * (1. - knee_hit));
            let foot = if reach.len2() > 0.01 {
                clip(foot, 3.)
            } else {
                foot
            };
            if knee_hit > 0. {
                let knee = thigh
                    + hips * side * 8.7 * knee_hit
                    + f * (5.3 * knee_hit)
                    + impact * (3.4 * kick);
                m.bone(thigh, knee, 9., 7., 4.2 * s, 4. * s, cloth);
                m.bone(knee, foot, 7., 4., 4. * s, 3.12 * s, cloth);
                if visible >= 4 {
                    m.bone(
                        knee - f * 1.5,
                        knee + hips * side * 1.9,
                        11.,
                        11.,
                        2.3 * s,
                        1.32 * s,
                        self.red,
                    );
                    m.bone(
                        knee - f * 2.,
                        knee - f * 4.,
                        10.,
                        10.,
                        1.23 * s,
                        0.42 * s,
                        0xff531821,
                    );
                }
            } else if balance.feet[i].len2() > 1. {
                let bend = ease(balance.feet[i].len() / 9.);
                let knee = thigh.to(foot, 0.46) + (hips * (side * 3.1) + d * 3.8) * bend;
                m.bone(thigh, knee, 9., 7., 4.1 * s, 3.7 * s, cloth);
                m.bone(knee, foot, 7., 4., 3.7 * s, 3.12 * s, cloth);
            } else {
                m.bone(thigh, foot, 7., 4., 4.1 * s, 3.12 * s, cloth);
            }
            m.bone(
                foot - d * 1.7,
                foot + d * 3.,
                5.,
                5.,
                2.78 * s,
                2.46 * s,
                0xff221f18,
            );
        }
        if snap > 0. || balance.sway.len2() > 0.5 || fold > 0. || gone {
            m.bone(pelvis, p - f * 2., 11., 17., 6.7 * s, 7.4 * s, cloth);
        }
        m.bone(
            left,
            crown,
            19.,
            20.,
            6.35 * s * shape,
            6.55 * s * shape,
            cloth,
        );
        m.bone(
            right,
            crown,
            19.,
            20.,
            6.2 * s * shape,
            6.65 * s * shape,
            cloth,
        );
        m.bone(
            left,
            right,
            19.,
            19.,
            4.68 * s * shape,
            5.2 * s * shape,
            cloth,
        );
        if g.kind == 1 {
            m.bone(
                left - f * 4.,
                right - f * 4.,
                19.,
                19.,
                5. * s,
                5. * s,
                cloth,
            );
            m.bone(
                p - n * 3. - f * 5.,
                p + n * 3. - f * 5.,
                22.,
                22.,
                6.2 * s,
                6.2 * s,
                ink,
            );
        }
        if !missing(1.) {
            m.bone(left, elbow, 19., 17., 5.95 * s * shape, 4.3 * s, ink);
            m.bone(elbow, glove_l + f * 1.5, 17., 20., 3.16 * s, 2.3 * s, ink);
        }
        if !missing(-1.) {
            m.bone(right, arm, 19., 17., 5.45 * s * shape, 3.4 * s, ink);
            m.bone(arm, glove_r - d * 1.9, 17., 20., 3.95 * s, 3.3 * s, ink);
        }
        // Puckered seams track the two shoulder joints independently.
        for (joint, lower, sign) in [(left, elbow, 1.), (right, arm, -1.)] {
            if missing(sign) {
                continue;
            }
            let fore = (lower - joint).unit() * s;
            let outer = fore.perp() * sign;
            let end = joint.to(lower, 0.42);
            m.bone(
                joint - fore * 2.73 + outer * 2.71,
                joint + outer * 3.5,
                24.35,
                24.,
                0.36 * s,
                0.22 * s,
                0xff594117,
            );
            m.bone(
                joint + outer * 3.5,
                end + outer * 2.97,
                24.,
                23.8,
                0.22 * s,
                0.31 * s,
                0xff996112,
            );
            m.bone(
                end + outer * 2.77,
                end - outer * 0.6 - fore * 0.85,
                23.86,
                24.8,
                0.48 * s,
                0.18 * s,
                0xff272331,
            );
            m.bone(
                end + fore * 0.68 + outer * 1.6,
                end + fore * 0.45 - outer * 1.12,
                24.29,
                24.24,
                0.31 * s,
                0.13 * s,
                0xfffff1a0,
            );
        }
        m.ball(p - f * 4., 27., 4.93 * s, ink);
        // Ragged edges wrap the local seams. They stay on the same arm
        // as it bends, staying below the raised hood in the depth buffer.
        if visible > 0 {
            let sign = g.hit_side(0);
            if !missing(sign) {
                let (joint, bend) = if sign > 0. {
                    (left, elbow)
                } else {
                    (right, arm)
                };
                let cut = joint.to(bend, 0.47) + n * sign * 1.22;
                let along = (bend - joint).unit() * s;
                let nick = along.perp();
                m.bone(
                    cut - nick * 2.9,
                    cut + nick * 2.5,
                    24.4,
                    24.6,
                    1.9 * s,
                    1.24 * s,
                    0xff4d2119,
                );
                m.bone(
                    cut - along * 1.3,
                    cut + along * 3.7,
                    25.,
                    24.7,
                    2.43 * s,
                    1.13 * s,
                    self.red,
                );
                m.bone(
                    cut + nick * 2.,
                    cut + nick * 3.75 - along * 2.,
                    25.,
                    24.,
                    0.91 * s,
                    0.22 * s,
                    0xffffda62,
                );
                m.ball(bend + n * sign * 1.9, 22., 1.28 * s, self.red);
            }
        }
        if visible >= 2 {
            let side = g.hit_side(1);
            let cut = p + f * 4.2 + n * side * 3.;
            m.bone(
                cut - f * 2.8,
                cut + f * 2.5,
                25.,
                24.,
                3.3 * s,
                2.35 * s,
                0xff591819,
            );
            m.bone(
                cut - n * 2.,
                cut + n * 2.9,
                26.,
                26.,
                2.1 * s,
                1.7 * s,
                self.red,
            );
            m.bone(
                cut,
                cut + f * 4.4 - n * side * 1.9,
                26.,
                23.,
                1.83 * s,
                0.47 * s,
                self.red,
            );
        }
        if visible >= SLEEVE_HIT {
            let side = g.hit_side(2);
            let socket = shoulder(side);
            m.bone(
                socket - n * side * 2.,
                socket + n * side * 2.,
                24.,
                24.,
                4.7 * s,
                3.65 * s,
                0xff441619,
            );
            m.bone(
                socket - f * 2.8,
                socket + f * 3.3,
                25.,
                25.,
                3.2 * s,
                2.5 * s,
                self.red,
            );
            m.bone(
                socket + n * side * 2.,
                socket + n * side * 4. - f * 3.,
                25.3,
                24.,
                1.48 * s,
                0.32 * s,
                cloth,
            );
        }
        let head = p - f * 3.85
            + n * 0.55
            + (hood - sway) * 0.78
            + hood * 0.32
            + impact * (4.1 * fall)
            + f * (chest * 3.1 + sink * 1.6 + buckle * 2.5)
            + n * (lean * 2.7);
        let side = d.perp();
        // Sealed hood, welded collar and the rubber lip of the faceplate.
        m.bone(
            head - side * 4.6 - d * 2.,
            head + side * 4.6 - d * 2.,
            31.,
            31.,
            4.45 * s,
            4.45 * s,
            0xff493619,
        );
        m.ball(head - d * 0.76, 35., 7.72 * s, cloth);
        m.ball(head - d * 1.1, 36.6, 7.2 * s, ink);
        m.bone(
            head - d * 5.4 - side * 2.1,
            head - d * 5.85 + side * 2.3,
            43.,
            43.,
            0.42 * s,
            0.22 * s,
            0xfffff8af,
        );
        let brow = head + d * 2.85;
        m.bone(
            brow - side * 3.88,
            brow + side * 3.88,
            41.,
            41.,
            3.7 * s,
            3.7 * s,
            0xff4c3217,
        );
        m.bone(
            brow - side * 3.55,
            brow + side * 3.55,
            42.,
            42.,
            3.22 * s,
            3.22 * s,
            0xff101827,
        );
        m.bone(
            brow - side * 3.32 - d * 0.83,
            brow + side * 2.38 - d * 0.83,
            45.2,
            45.3,
            0.52 * s,
            0.25 * s,
            0xff9dbac0,
        );
        m.ball(brow - side * 3.42 - d * 0.95, 45.7, 0.68 * s, 0xfffff8d2);
        let valve = brow + d * 3.58;
        m.ball(valve, 42., 2.21 * s, 0xff161b24);
        m.bone(
            valve - side * 1.06,
            valve + side * 1.06,
            44.2,
            44.2,
            0.49 * s,
            0.49 * s,
            0xffb39b61,
        );
        for sign in [-1., 1.] {
            let seal = head + side * (sign * 5.6);
            m.bone(
                seal - d * 3.22,
                seal + d * 0.44,
                42.,
                42.,
                0.36 * s,
                0.63 * s,
                0xff664813,
            );
            m.bone(
                seal - d * 3.32 - side * sign * 0.68,
                seal - d * 1.18 - side * sign * 0.53,
                42.4,
                42.4,
                0.4 * s,
                0.17 * s,
                0xffffefa3,
            );
            // Ribbed cuffs at the gauntlets.
            if !missing(sign) {
                let hand = if sign > 0. { glove_l } else { glove_r };
                let fore = if sign > 0. { elbow } else { arm };
                let cuff = fore.to(hand, 0.64);
                let dir = (hand - fore).unit() * s;
                m.bone(
                    cuff - dir * 0.51,
                    cuff + dir * 0.6,
                    21.,
                    21.,
                    2.69 * s,
                    2.53 * s,
                    0xff493819,
                );
                m.bone(cuff, hand, 21.5, 22., 2.11 * s, 2.2 * s, 0xff232126);
            }
        }
        let edge = 0xff0f1522;
        m.bone(
            p - f * 2.7
                + n * (if g.kind == 1 {
                    0.45
                } else if missing(1.) {
                    -5.76
                } else {
                    5.76
                }),
            hand,
            31.,
            25.,
            1.5 * s,
            0.94 * s,
            if g.kind == 1 { edge } else { 0xff1f334d },
        );
        m.bone(hand - d * 5.35, tip, 28., 25., 1.28 * s, 0.59 * s, edge);
        m.composite(
            &mut self.pixels,
            self.width * self.density,
            base,
            heading,
            crown,
            s,
            &self.lux,
            0.22,
            O,
        );
    }
}

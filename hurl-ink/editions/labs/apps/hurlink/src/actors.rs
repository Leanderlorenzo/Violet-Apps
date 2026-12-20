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
    pub fn guard(&mut self, g: &Guard, id: usize, time: f32, lamp: Beam) {
        let center = self.pos(g.p);
        let s = self.scale;
        let pace = (g.vel.len() / 105.).min(1.);
        let w = (g.stride * 1.1).sin() * pace;
        let snap = g.stagger();
        let flinch = ease(g.recoil / 0.13).max(snap);
        let aim = lamp.face.rot(self.axis);
        let heading = aim.rot(V::dir(
            (time * 4.2 + id as f32).sin() * 0.026
                + w * 0.09
                + snap * if g.wounds == 1 { 0.29 } else { -0.32 },
        ));
        let twist = if g.kind == 1 {
            -0.35
        } else {
            0.91 + 0.14 * (id as f32 * 2.1).sin()
        };
        let f = heading.rot(V::dir(twist)) * s;
        let n = f.perp();
        let d = heading * s;
        let p = d * 0.8 + d.perp() * 0.06 - f * (flinch * 2.1)
            + g.shove.unit().rot(self.axis) * snap * s * 3.4;
        let shape = 0.94;
        let ink = if g.kind == 1 { 0xffffbf20 } else { 0xffffdb32 };
        let cloth = if g.kind == 1 { 0xffe6a11b } else { 0xfff3c02b };
        let left = p + n * (9.2 * shape) - f * 2.8;
        let right = p - n * (9.2 * shape) - f * 2.5;
        let crown = p - f * (6.6 - 0.6 * w) + n * 0.55;
        let tip = self.pos(lamp.tip) - center;
        let offset = if g.kind == 1 {
            0.7
        } else {
            5.1 + (id as f32 * 1.8).sin() * 2.18
        };
        let hand = p
            + d * (14. - flinch * 4.).min((tip.len() / s - 4.).max(6.))
            + d.perp() * (offset * 0.46);
        let elbow = p + f * (1.1 + w * 1.1) + n * (10.52 * shape);
        let arm = p + f * 5.5 - n * (10.5 * shape);
        let exposure = self.exposure(center);
        let m = &mut self.figure;
        let base = m.bounds(center, tip, self.density, 23. * s, &self.stock, heading);
        m.fill = -0.025 + exposure * 0.041 + flinch * 0.034;
        m.key = v(-0.46, -0.65);
        let walk = g.vel.unit().rot(self.axis) * s;
        for side in [-1., 1.] {
            let thigh = p * (1. - snap * 0.65) + n * (side * 4.3);
            let foot = thigh + walk * (side * w * 9.7);
            m.bone(thigh, foot, 7., 4., 4.1 * s, 3.12 * s, cloth);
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
        m.bone(left, elbow, 19., 17., 5.95 * s * shape, 4.3 * s, ink);
        m.bone(elbow, hand + f * 1.5, 17., 20., 3.16 * s, 2.3 * s, ink);
        if g.wounds < 2 {
            m.bone(right, arm, 19., 17., 5.45 * s * shape, 3.4 * s, ink);
            m.bone(arm, hand - d * 1.9, 17., 20., 3.95 * s, 3.3 * s, ink);
        }
        // Puckered seams track the two shoulder joints independently.
        for (joint, lower, sign) in [(left, elbow, 1.), (right, arm, -1.)] {
            if sign < 0. && g.wounds > 0 {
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
        if g.wounds > 0 {
            m.bone(
                right - f * 2.,
                right + f * (1. + flinch * 2.),
                24.,
                24.,
                2.24 * s,
                3.93 * s,
                self.red,
            );
            m.ball(right + n * 3.5 - f * 3., 25., 1.36 * s, self.red);
        }
        // The crown stays over the spine while the visor tracks the lamp.
        // Short overlapping volumes keep the worn brim above the collar.
        let head = p - f * 3.85 + n * 0.55;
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
            if sign > 0. || g.wounds < 2 {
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
            p - f * 2.7 + n * (if g.kind == 1 { 0.45 } else { 5.76 }),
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
impl View {
    pub(crate) fn technician(&mut self, staff: &Guard, id: usize, time: f32, alarm: f32) {
        let c = self.pos(staff.p);
        let s = self.scale;
        let face = staff.face.rot(self.axis);
        let phase = time * 2.32 + id as f32 * 1.61;
        let pace = (staff.vel.len() / 30.).min(1.);
        let walk = staff.stride.sin() * pace;
        let snap = staff.stagger();
        let f = face.rot(V::dir(
            0.10 * walk + phase.cos() * 0.042 + snap * if staff.wounds == 1 { -0.32 } else { 0.36 },
        )) * s;
        let n = f.perp();
        let ink = 0xff292722;
        let glove = 0xff4b6661;
        let coat = 0xffffda38;
        let seam = 0xffcd8213;
        let m = &mut self.figure;
        let base = m.bounds(c, O, self.density, 26. * s, &self.stock, face);
        m.key = v(-0.68, -0.47);
        m.fill = 0.021;
        let lean = f * (1.5 + alarm * 1.8) + staff.shove.unit().rot(self.axis) * (snap * 4.7 * s);
        let head = lean + f * (0.75 + phase.sin() * 0.5);
        for side in [-1., 1.] {
            let hip = n * side * 4.3;
            let boot = hip + f * (walk * side * 10.6 - 1.);
            m.bone(hip, boot, 9., 5., 3.6 * s, 2.84 * s, 0xffeaae22);
            m.bone(
                boot - f * 1.2,
                boot + f * 3.9,
                4.,
                4.,
                2.6 * s,
                2.27 * s,
                ink,
            );
            let shoulder = lean + n * (side * 8.1);
            let tail = hip - f * (8.1 + side * walk * 1.95);
            m.bone(tail, shoulder, 10., 18., 4.8 * s, 4.71 * s, coat);
            m.bone(
                tail - f * 3.2,
                hip - f * 3.6,
                12.,
                15.,
                0.62 * s,
                0.22 * s,
                seam,
            );
            if side < 0. && staff.wounds > 0 {
                m.ball(shoulder + n * side * 1.6, 23., 3.4 * s, self.red);
                if staff.wounds >= 2 {
                    continue;
                }
            }
            let elbow = shoulder + n * side * (2.7 + snap * 4.) + f * (side * walk * 3.4 + 0.9);
            let wrist =
                lean + f * (side * walk * 5.8 + 7.6 - snap * 4.) + n * side * (8.8 + snap * 6.);
            m.bone(shoulder, elbow, 19., 15., 4.65 * s, 3.8 * s, coat);
            m.bone(elbow, wrist, 16., 17., 3.75 * s, 2.6 * s, coat);
            m.bone(wrist, wrist + f * 2., 18., 18., 2.52 * s, 1.93 * s, glove);
            if side > 0. {
                m.bone(
                    shoulder + n * 3.8,
                    shoulder + n * 4. + f * 2.4,
                    21.,
                    20.,
                    1.36 * s,
                    1.27 * s,
                    0xffc36b31,
                );
            } else {
                m.bone(
                    wrist + f * 2.6,
                    wrist + f * 2. - n * 4.,
                    16.,
                    16.,
                    2.57 * s,
                    2.44 * s,
                    0xff844325,
                );
                m.ball(wrist + f * 2. - n * 4., 19., 1.57 * s, coat);
            }
        }
        m.bone(
            lean - n * 6.,
            lean + n * 6.,
            20.,
            20.,
            5.6 * s,
            5.7 * s,
            coat,
        );
        m.bone(
            lean - f * 4.8 - n * 5.,
            lean - f * 5. + n * 5.,
            24.,
            24.,
            2.25 * s,
            2.83 * s,
            seam,
        );
        // A pale identification stripe and twin goggles distinguish
        // the laboratory suit from the guards' dark single visor.
        m.ball(head, 28., 7.8 * s, coat);
        m.bone(
            head - f * 4. - n * 4.7,
            head - f * 4. + n * 4.7,
            34.6,
            34.6,
            0.95 * s,
            0.9 * s,
            0xfffff4ce,
        );
        m.bone(
            head - f * 4. - n * 2.1,
            head - f * 4. + n * 2.1,
            35.6,
            35.6,
            0.7 * s,
            0.72 * s,
            0xff30302c,
        );
        m.bone(
            head - f * 5. - n * 3.,
            head - f * 5. + n * 3.,
            33.,
            33.,
            0.42 * s,
            0.51 * s,
            seam,
        );
        m.bone(
            head + f * 4.6 - n * 5.,
            head + f * 4.6 + n * 5.,
            31.,
            31.,
            2.95 * s,
            2.86 * s,
            ink,
        );
        for side in [-1., 1.] {
            let lens = head + f * 5.1 + n * side * 2.93;
            m.ball(lens, 33., 2.14 * s, glove);
            m.ball(lens - n * 0.57, 35., 0.71 * s, 0xfffffde5);
            m.ball(head + f * 7.1 + n * side * 3.7, 29., 1.89 * s, 0xff85775e);
        }
        m.ball(head + f * 7.8, 31., 2.4 * s, seam);
        m.composite(
            &mut self.pixels,
            self.width * self.density,
            base,
            face,
            head,
            s,
            &self.lux,
            0.2,
            O,
        );
    }
}

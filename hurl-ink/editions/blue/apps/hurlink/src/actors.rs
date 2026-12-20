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
        let flinch = ease(g.recoil / 0.13).max(ease(g.stun / 0.12));
        let aim = lamp.face.rot(self.axis);
        let heading = aim.rot(V::dir((time * 4.2 + id as f32).sin() * 0.026 + w * 0.09));
        let twist = if g.kind == 1 {
            -0.35
        } else {
            0.91 + 0.14 * (id as f32 * 2.1).sin()
        };
        let f = heading.rot(V::dir(twist)) * s;
        let n = f.perp();
        let d = heading * s;
        let p = d * 0.8 + d.perp() * 0.06 - f * (flinch * 3.7);
        let shape = 0.94;
        let ink = self.cream;
        let cloth = if g.kind == 1 { 0xff1d2537 } else { ink };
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
            let thigh = p + n * (side * 4.3);
            let foot = thigh + walk * (side * w * 9.7);
            m.bone(thigh, foot, 7., 4., 3.6 * s, 2.55 * s, cloth);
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
        m.bone(elbow, hand + f * 1.5, 17., 20., 2.1 * s, 1.45 * s, ink);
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
                0xff25314a,
            );
            m.bone(
                joint + outer * 3.5,
                end + outer * 2.97,
                24.,
                23.8,
                0.22 * s,
                0.31 * s,
                0xff4c6681,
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
                0xffd19465,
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
        let visor = head + d * 5.;
        if g.kind == 0 {
            m.bone(
                visor - side * 2.55,
                visor + side * 2.55,
                34.,
                34.,
                3.1 * s,
                3.1 * s,
                0xff111426,
            );
            m.ball(head, 34., 6.25 * s, 0xff91a1b4);
            m.ball(head - d * 0.55, 36., 5.8 * s, 0xff25324a);
            m.bone(
                head - d * 3.3 - side * 2.2,
                head - d * 3.8 + side * 1.25,
                41.,
                41.,
                1.4 * s,
                0.85 * s,
                0xff526280,
            );
            m.bone(
                head + d * 3.8 - side * 4.,
                head + d * 3.8 + side * 4.,
                42.,
                42.,
                0.62 * s,
                0.88 * s,
                0xffabb9cf,
            );
            m.ball(head + d * 3.4, 43., 1.03 * s, 0xfffff3de);
        } else {
            m.bone(
                head - side * 1.65,
                head + side * 1.65,
                33.,
                33.,
                6.3 * s,
                6.3 * s,
                0xffe2dacf,
            );
            m.ball(head - d * 0.45, 35., 5.8 * s, 0xff162241);
            m.ball(head - d * 1.2, 38., 4.92 * s, 0xff7491ac);
            m.bone(
                head - d * 3.4,
                head + d * 0.5,
                43.,
                43.,
                1.2 * s,
                0.62 * s,
                0xff476688,
            );
        }
        // Pale insulated hood folds down to a recessed, dark visor.
        m.ball(
            head - d * 0.9,
            36.6,
            6.7 * s,
            if g.kind == 0 { 0xffe4dcd2 } else { 0xff7890b4 },
        );
        m.bone(
            head + d * 2.3 - side * 3.7,
            head + d * 2.3 + side * 3.7,
            41.7,
            41.7,
            2.79 * s,
            2.8 * s,
            0xff0a1831,
        );
        m.bone(
            head + d * 1.4 - side * 3.8,
            head + d * 1.4 + side * 2.45,
            44.1,
            44.5,
            0.43 * s,
            0.21 * s,
            0xffa9e6ff,
        );
        for i in [-1., 1.] {
            let q = head + side * (4.8 * i);
            m.bone(
                q - d * 4.2,
                q - d * 0.82,
                42.,
                42.,
                0.62 * s,
                0.29 * s,
                0xffab432d,
            );
        }
        // The lip around the hood creases behind the visor.
        let hood = head - d * 0.9;
        for i in [-1., 1.] {
            let q = hood + side * (i * 3.5);
            m.bone(
                q - d * 3.12,
                q + side * (i * 0.86) - d,
                41.84,
                42.11,
                0.32 * s,
                0.19 * s,
                0xff384567,
            );
            m.bone(
                q - d * 2.66 - side * (i * 0.81),
                q - d * 1.3,
                42.8,
                42.6,
                0.28 * s,
                0.13 * s,
                0xfffff3d3,
            );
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

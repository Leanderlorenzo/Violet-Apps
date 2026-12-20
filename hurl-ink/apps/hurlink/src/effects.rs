use crate::{game::*, material::*, math::*, render::*};
impl View {
    pub fn chip(&mut self, c: &Chip) {
        if c.delay > 0. {
            return;
        }
        let p = self.pos(c.p) + (self.pos(c.p) - self.eye) * (c.height * 0.0014);
        if !self.on(p, 18.) {
            return;
        }
        let ink = match c.color {
            0 => self.red,
            1 => 0xffffdb32,
            2 => 0xff29314a,
            3 => 0xfff3c02b,
            4 => 0xffe3a061,
            RUNNER_BOOT => 0xff485875,
            CREATURE_PAW => 0xfff1eddc,
            _ => 0xff161825,
        };
        let incident = if self.on(p, 0.) {
            self.visibility[p.y as usize * self.width + p.x as usize] as u32
        } else {
            0
        };
        if c.color == 0 && c.height == 0. && incident == 0 {
            return;
        }
        let gain = if c.color == 0 {
            256
        } else if c.height > 0. {
            (incident + (33. * ease(c.height / 5.)) as u32).min(256)
        } else {
            ((0.14 + self.exposure(p)).min(1.) * 256.) as u32 * (incident * 6).min(256) / 256
        };
        let lit = |ink| mix(0xff000000, ink, gain);
        let ink = lit(ink);
        let d = V::dir(c.angle).rot(self.axis);
        if matches!(c.color, 1 | 3 | RUNNER_BOOT | CREATURE_PAW) {
            let leg = c.color != 1;
            let h = if leg { 1.02 } else { 0.86 };
            let a = p - d * (7.45 * h);
            let end = p + d * 5.6 * h + d.perp() * (4.0 + c.height * 0.53);
            let rim = lit(0xff251e16);
            self.volume(a, p, 3.58 * h, 3.1 * h, rim, 0.36);
            self.volume(p, end, 3.12 * h, 2.12 * h, rim, 0.36);
            let shade = mix(ink, lit(0xff1e2638), 80);
            self.volume(a, p, 3.02 * h, 2.54 * h, shade, 0.8);
            self.volume(p, end, 2.55 * h, 1.56 * h, ink, 0.66);
            self.volume(a + d * 1.8, p - d * 2., 2.85 * h, 2.55 * h, ink, 0.52);
            self.volume(
                a - d * 0.55,
                a + d * 0.82,
                2.38 * h,
                2.17 * h,
                mix(ink, lit(self.red), 224),
                0.37,
            );
            if leg {
                self.volume(
                    end - d.perp() * 0.7,
                    end + d.perp() * 3.74,
                    2.16,
                    1.87,
                    lit(0xff272336),
                    0.51,
                );
            } else {
                self.volume(
                    end,
                    end + d * 2.42 + d.perp() * 1.2,
                    1.84,
                    1.46,
                    mix(ink, lit(0xff8097ac), 136),
                    0.38,
                );
            }
        } else if c.color == 5 {
            let hot = mix(
                ink,
                lit(0xff567699),
                ((c.height * 0.066).min(1.) * 211.) as u32,
            );
            self.volume(
                p - d * (c.r * 1.27),
                p + d * c.r,
                c.r * 0.71,
                c.r * 0.31,
                hot,
                0.39,
            );
            self.volume(
                p - d * (c.r * 0.83),
                p + d.perp() * c.r,
                c.r * 0.46,
                c.r * 0.12,
                ink,
                0.3,
            );
        } else if c.color == 0 && c.speed.len2() > 5. {
            let tail = c.speed.rot(self.axis) * 0.022;
            self.volume(p - tail, p, c.r * 0.14, c.r * 0.88, ink, 0.44);
        } else {
            self.drop(p, c.r * self.scale, ink, 0.56)
        }
    }
    // A burst expands in two phases. The wet radial filaments pull apart
    // into narrower rays, with the outer beads left where they landed.
    pub fn splash(&mut self, s: &Splash) {
        let center = self.pos(s.p);
        if !self.on(center, 180.) {
            return;
        }
        let mut rng = Rng(s.seed);
        let age = s.age;
        let wet = 1. - ease((age - 0.076) / 0.105);
        let scale = self.scale * s.size;
        let grow = ease((age + 0.008) / 0.097).sqrt();
        let settle = ease((age - 0.078) / 0.11);
        let flow = s.dir.rot(self.axis);
        let radius = (13. + grow * (13. + wet * 3.2)) * scale;
        let ink = self.red;
        self.drop(center, radius * 0.78, ink, 2.5);
        for _ in 0..21 {
            let d = rng.dir().rot(self.axis);
            let offset = d * (radius * rng.range(0.22, 0.86));
            let size = radius * rng.range(0.21, 0.50);
            self.volume(
                center + offset * 0.72,
                center + offset + d * (size * 0.62),
                size,
                size * 0.59,
                ink,
                1.93,
            );
        }
        for j in 0..(34. + 40. * s.size) as usize {
            let d = rng.dir().rot(self.axis);
            let length =
                rng.range(38., if j < 21 { 95. } else { 70. }) * scale * (1. + 0.23 * d.dot(flow));
            let len = length * grow;
            let thickness = rng.range(0.92, 4.15) * scale;
            let limit = if j % 4 == 0 {
                0.44
            } else {
                rng.range(0.39, 0.83)
            };
            let tail = len * (1. - settle * (1. - limit));
            let a = center + d * radius * 0.52;
            let b = center + d * tail;
            let waist = a.to(b, 0.64) + d.perp() * ((j as f32 * 2.13).sin() * thickness * 0.45);
            self.volume(
                a,
                waist,
                thickness * (0.84 + wet * 0.05),
                thickness * 0.37,
                ink,
                1.6,
            );
            self.volume(waist, b, thickness * 0.37, 0.21 + wet * 0.06, ink, 1.74);
            for _ in 0..5 {
                let amt = rng.range(0.35, 1.22);
                let pt = center + d * (len * amt) + d.perp() * (rng.range(-8., 8.) * grow);
                let r = rng.range(0.32, 1.74) * scale * (0.68 + settle * 0.38);
                self.volume(pt - d * (wet * 3.4 + 0.83 * r), pt, r * 0.48, r, ink, 0.78)
            }
        }
        // Momentum carries small clusters beyond the radial stain. A quick
        // front breaks into beads, then a few slower drops catch up. Keep
        // each strand in world space, so recoil never drags it across the floor.
        // Small impacts break into a short fan. Only deeper hits throw long strands.
        let burst = s.size.sqrt() * self.scale * (0.65 + 0.35 * ease((s.size - 0.34) / 0.34));
        for strand in 0..9 {
            let fan = if strand < 6 { 0.89 } else { 1.76 };
            let axis = flow.rot(V::dir(rng.range(-fan, fan)));
            let arc = axis.perp() * rng.range(-6., 6.);
            let run = rng.range(64., 114.) * burst;
            let t = ease((age + 0.017) / rng.range(0.078, 0.142)).sqrt();
            let width = rng.range(0.87, 1.92) * burst;
            let thin = 1. - ease((age - 0.046) / 0.122);
            let front = center + axis * (run * t);
            if thin > 0. {
                self.volume(
                    front - axis * (run * 0.42 * thin),
                    front,
                    width * 0.33,
                    width * thin,
                    ink,
                    0.68,
                );
            }
            for j in 0..4 {
                let speed = 1. - j as f32 * 0.11;
                let reach = rng.range(0.93, 1.09) * speed * run;
                let point = center + axis * (t * reach) + arc * (t * t * j as f32 * 0.48);
                let r = width * rng.range(0.55, 1.29);
                self.volume(
                    point - axis * (r * (0.61 + thin * 4.6)),
                    point,
                    r * 0.42,
                    r,
                    ink,
                    0.61,
                );
            }
        }
    }
    // A hot moving core above the pool of light on the stone. The
    // exposure ends exactly at the collision point, even during hit lag.
    pub fn incoming(&mut self, shot: &Incoming) {
        let head = self.pos(shot.p);
        if !self.on(head, 40.) || shot.distance < 12. {
            return;
        }
        let r = if shot.fan { 0.77 } else { 1. };
        let axis = shot.d.rot(self.axis);
        let tail = head - axis * ((shot.distance - 12.).min(52. * r) * self.scale);
        self.volume(tail, head, 0.18, 2.55 * r, 0xff220c16, 1.12);
        self.volume(tail.to(head, 0.17), head, 0.22, 1.97 * r, 0xfff07346, 0.74);
        self.volume(tail.to(head, 0.39), head, 0.23, 1.4 * r, 0xfffff9cd, 0.48);
    }
    // Two exposures on different clocks. A short turbulent luminous plume
    // lights the surroundings. The fine streak remains after it dissipates.
    pub fn trace(&mut self, t: &Trace) {
        let start = self.pos(t.start);
        let finish = self.pos(t.end);
        let length = (finish - start).len();
        if length < 0.15 {
            return;
        }
        let axis = (finish - start).unit();
        let mut rng = Rng((t.start.x.to_bits() ^ t.end.y.to_bits()) | 1);
        let life = ease(1. - t.age / 0.21);
        let trail = start.to(finish, ease((t.age - 0.067) / 0.16) * 0.86);
        let tip = start.to(finish, (0.52 + t.age / 0.026).min(1.));
        let d = (tip - trail).len();
        let rate = self.density as f32;
        let stride = self.width * self.density;
        let steps = (d * rate).ceil() as usize;
        let side = axis.perp();
        let across_horizontal = axis.x.abs() > axis.y.abs();
        let major = if across_horizontal {
            axis.x.abs()
        } else {
            axis.y.abs()
        };
        let scan = if across_horizontal {
            v(0., 1.)
        } else {
            v(1., 0.)
        };
        let stride_len = (steps as f32 * major).ceil() as usize;
        let base = trail * rate;
        let base = if across_horizontal {
            v(base.x.floor() + 0.5, base.y)
        } else {
            v(base.x, base.y.floor() + 0.5)
        };
        for j in 0..stride_len {
            let q = base + axis * (j as f32 / major);
            let norm = j as f32 / (stride_len.max(1) as f32);
            let strength = life * (0.48 + 0.52 * norm);
            let width = (0.54 + strength * 0.66) * rate;
            let pad = (width * 2.8 / major).ceil() as i32;
            for i in -pad..=pad {
                let pt = q + scan * (i as f32);
                if pt.x < 0.
                    || pt.y < 0.
                    || pt.x >= stride as f32
                    || pt.y >= self.height as f32 * rate
                {
                    continue;
                }
                let px = &mut self.pixels[pt.y as usize * stride + pt.x as usize];
                let delta = (v(pt.x.floor() + 0.5, pt.y.floor() + 0.5) - trail * rate)
                    .dot(side)
                    .abs()
                    / width;
                let flare = ease((1.67 - delta) * 1.26);
                let thin = ease((0.83 - delta) * 1.9);
                let rim = mix(0xff120d26, 0xff964342, (flare.powi(3) * 256.) as u32);
                *px = mix(*px, rim, (flare * strength * 255.) as u32);
                *px = mix(*px, 0xfffff9d7, (thin * strength.sqrt() * 256.) as u32);
            }
        }
        let power = t.incandescence();
        if power <= 0.001 {
            return;
        }
        // Advect a handful of gas pockets. Their projected densities merge
        // on ignition, then thin at different rates, opening gaps of ink.
        let split = ease((t.age - 0.036) / 0.061);
        let size = rng.range(0.90, 1.08) * (0.8 + 0.20 * ease(t.age / 0.021));
        let mut pockets = [(O, 0.); 8];
        for (i, cell) in pockets.iter_mut().enumerate() {
            let x = 3. + i as f32 * 5.1 + rng.range(-1., 1.);
            let spread = if i == 0 { 0.9 } else { 3.4 };
            let y = rng.range(-spread, spread);
            let radius = [4.9, 8.1, 10.2, 9.2, 10.8, 8.3, 7.9, 5.3][i] * rng.range(0.87, 1.15);
            let burn = if i % 3 == 1 { 0.58 } else { 0.98 };
            let r = radius * (1. - split * burn);
            *cell = (
                v(x + split * (x * 0.23 + 4.), y * (1. + split * 1.26)),
                1. / (r * r),
            );
        }
        let seed = rng.range(1., 70.);
        let center = start + axis * (25. * size);
        let pad = v(axis.x.abs(), axis.y.abs()) * (32. * size)
            + v(side.x.abs(), side.y.abs()) * (17. * size);
        let lo = (center - pad) * rate;
        let hi = (center + pad) * rate;
        for y in lo.y as usize..(hi.y.ceil() as usize).min(self.height * self.density) {
            for x in lo.x as usize..(hi.x.ceil() as usize).min(stride) {
                let q = (v(x as f32 + 0.5, y as f32 + 0.5) - start * rate) * (1. / (size * rate));
                let local = v(q.dot(axis), q.dot(side));
                if local.y.abs() > 17. || local.x < -3. {
                    continue;
                }
                let mut mass = 0.;
                for &(p, inv) in &pockets {
                    let h = (1. - (local - p).len2() * inv).max(0.);
                    mass += h * h;
                }
                if mass < 0.007 {
                    continue;
                }
                let flow = local.x - t.age * 98.;
                let tooth = self.stock.tooth(flow + seed, local.y);
                let ripple = (flow * 1.86 + local.y * 0.8 + seed).sin()
                    * (local.y * 1.55 - flow * 0.35).cos();
                let depth = mass.sqrt() + 0.115 * ripple + 0.07 * tooth;
                let white = ease((depth - 0.84) * 1.75)
                    * (1. - split)
                    * (0.38 + 0.62 * ease(1. - local.y.abs() / 5.));
                let hot = mix(
                    0xffff6420,
                    0xffffdc56,
                    (ease((depth - 0.095) * 2.6) * 256.) as u32,
                );
                let color = mix(hot, 0xfffffff3, (white * 256.) as u32);
                let alpha = ease((depth - 0.045) * 6.4) * power.sqrt();
                let px = &mut self.pixels[y * stride + x];
                *px = mix(*px, color, (alpha * 256.) as u32);
            }
        }
        for i in 0..10 {
            let dir = axis.rot(V::dir(rng.range(-0.67, 0.67)));
            let far = rng.range(15., 41.) * size + t.age * rng.range(105., 205.);
            let r = rng.range(0.57, 1.75) * power.sqrt();
            let tip = start + dir * far;
            let tint = if i % 3 == 0 { 0xffff8930 } else { 0xffffdb70 };
            self.volume(
                tip - dir * rng.range(1.2, 5.9),
                tip,
                r * 0.24,
                r,
                tint,
                0.55,
            );
        }
    }
    // Accumulate optical thickness of expanding gas pockets first. The
    // temperature gradient is evaluated through the whole cloud to avoid
    // drawing a collection of intersecting opaque circles.
    pub fn fire(&mut self, t: &Fire) {
        let center = self.pos(t.p);
        let age = t.age;
        if !self.on(center, 167.) || age > 1.21 {
            return;
        }
        let mut rng = Rng(t.seed);
        const R: i32 = 115;
        const W: usize = 2 * R as usize;
        self.cloud.resize(W * W, 0.);
        self.cloud.fill(0.);
        for j in 0..62 {
            let dir = rng.dir().rot(self.axis);
            let radius = rng.range(11., 27.);
            let lag = if j < 11 { 0. } else { rng.range(0.005, 0.18) };
            let tau = age - lag;
            let travel = rng.range(6., if j < 11 { 48. } else { 77. });
            let height = rng.range(8., 35.);
            let strength = rng.range(0.62, 1.48);
            if tau < 0. {
                continue;
            }
            let r = radius
                * (0.18 + 0.82 * ease((tau + 0.035) / 0.157))
                * (1. - ease((tau - 0.55) / 0.66));
            if r < 0.8 {
                continue;
            }
            let p = dir * (travel * (1. - (-tau * 10.5).exp()))
                + v(R as f32, R as f32 - height * tau * tau);
            let inv = 1. / (r * r);
            let birth = ease((tau + 0.02) / 0.08);
            for y in (p.y - r) as usize..((p.y + r + 1.) as usize).min(W) {
                let dy = (y as f32 - p.y).powi(2);
                for x in (p.x - r) as usize..((p.x + r + 1.) as usize).min(W) {
                    let z = (1. - (dy + (x as f32 - p.x).powi(2)) * inv).max(0.);
                    self.cloud[y * W + x] += z * z * strength * birth;
                }
            }
        }
        let rate = self.density as f32;
        let stride = self.width * self.density;
        let inv = 1. / (rate * self.scale);
        let dim = ease((age - 0.325) / 0.59);
        let temp = 1.32 - 0.56 * ease(age / 0.42) - 0.8 * dim;
        let flash = 1. - ease(age / 0.20);
        let offset = center * rate;
        let size = (R - 1) as f32 / inv;
        for y in ((offset.y - size).max(0.) as usize)
            ..((offset.y + size) as usize).min(self.height * self.density)
        {
            let sy = (y as f32 - offset.y) * inv + R as f32;
            let row = (sy as usize).min(W - 2) * W;
            let v = sy.fract();
            for x in ((offset.x - size).max(0.) as usize)..((offset.x + size) as usize).min(stride)
            {
                let sx = (x as f32 - offset.x) * inv + R as f32;
                let u = sx.fract();
                let i = row + (sx as usize).min(W - 2);
                let a = self.cloud[i] * (1. - u) + self.cloud[i + 1] * u;
                let b = self.cloud[i + W] * (1. - u) + self.cloud[i + W + 1] * u;
                let density = a + (b - a) * v;
                if density < 0.014 {
                    continue;
                }
                let heat = temp * (density * 0.38 + 0.32).min(1.44) + flash * 0.23;
                let warm = mix(0xff852e33, 0xfff36231, (ease(heat * 1.96) * 256.) as u32);
                let gold = mix(warm, 0xffffb555, (ease((heat - 0.34) * 2.) * 256.) as u32);
                let core = mix(gold, 0xfffff5c1, (ease((heat - 0.96) * 1.5) * 256.) as u32);
                let smoke = tint(0xff29273b, (density.min(3.) * 5. + (b - a) * 64.) as i32);
                let ink = mix(core, smoke, (ease(dim * 1.41 - heat * 0.45) * 256.) as u32);
                let px = &mut self.pixels[y * stride + x];
                *px = mix(
                    *px,
                    ink,
                    (ease(density * 6.) * (1. - ease((age - 0.56) / 0.6)) * 256.) as u32,
                );
            }
        }
        // Flecks ride the fast leading edge and cool before the cloud.
        if age < 0.52 {
            for j in 0..70 {
                let axis = rng.dir().rot(self.axis);
                let len = rng.range(38., 146.) * (1. - (-7.8 * age).exp());
                let tip = center + axis * len + v(0., age * age * 55.);
                let r = (1. - ease(age / 0.52)) * rng.range(0.4, 2.);
                let col = if j % 3 == 0 { 0xffffed99 } else { 0xffff9146 };
                if r > 0.05 {
                    self.volume(tip - axis * (r * 5.), tip, r * 0.21, r, col, 0.45);
                }
            }
        }
    }
}

// Orthographic close-up of the articulated runner. Coordinates on the rig
// are relative to its drifting centre. Elevation is resolved per sample,
// so a raised arm crosses the chest, a knee passes under the hip, etc.
use crate::{game::*, material::*, math::*, render::*};

#[derive(Clone, Copy, Default)]
struct Sample {
    z: f32,
    coverage: u32,
    ink: u32,
    grain: f32,
}
pub struct Figure {
    samples: Vec<Sample>,
    cast: Vec<(V, V, f32, f32)>,
    umbra: Vec<u8>,
    origin: V,
    pub(super) key: V,
    density: usize,
    pitch: usize,
    rows: usize,
    pub(super) fill: f32,
    pub(super) fall: f32,
    pub(super) opacity: f32,
}
impl Default for Figure {
    fn default() -> Self {
        Self {
            samples: vec![],
            cast: vec![],
            umbra: vec![],
            density: 1,
            pitch: 0,
            rows: 0,
            origin: O,
            key: O,
            fill: 0.,
            fall: 0.,
            opacity: 1.,
        }
    }
}
impl Figure {
    pub(super) fn bounds(
        &mut self,
        center: V,
        tip: V,
        density: usize,
        extent: f32,
        stock: &Stock,
        heading: V,
    ) -> V {
        let k = density as f32;
        let corner = v(
            (center.x + (-extent).min(tip.x - 8.)) * k,
            (center.y + (-extent).min(tip.y - 8.)) * k,
        );
        let base = v(corner.x.floor(), corner.y.floor());
        self.origin = center - base * (1. / k);
        self.pitch = ((self.origin.x + extent.max(tip.x + 8.)) * k).ceil() as usize;
        self.rows = ((self.origin.y + extent.max(tip.y + 8.)) * k).ceil() as usize;
        self.density = density;
        self.cast.clear();
        self.fall = 0.;
        self.opacity = 1.;
        self.cast.push((v(-20., 8.), v(-10., 4.), 6.5, 5.5));
        self.samples
            .resize(self.pitch * self.rows, Sample::default());
        // Local pigment deforms the surface before the depth test. It
        // turns with the character and stays stable between animation frames.
        let step = v(heading.x, -heading.y) * (1. / k);
        let origin = (v(0.5, 0.5) - self.origin * k).rot(step);
        for (y, row) in self.samples.chunks_exact_mut(self.pitch).enumerate() {
            let mut st = origin + step.perp() * y as f32;
            for px in row {
                let grain = stock.tooth(st.x * 1.3, st.y * 1.3) * 0.88
                    + stock.tooth(st.x * 2.75 + 33., st.y * 2.75 - 14.) * 0.39;
                *px = Sample {
                    grain,
                    ..Sample::default()
                };
                st += step;
            }
        }

        base
    }
    // The front surface of a sequence of overlapping round cross sections.
    // The normal also carries through the round caps at the ends of the bone.
    pub(super) fn bone(&mut self, a: V, b: V, za: f32, zb: f32, ra: f32, rb: f32, color: u32) {
        self.surface(a, b, za, zb, ra, rb, color, &[]);
    }
    fn surface(
        &mut self,
        a: V,
        b: V,
        za: f32,
        zb: f32,
        ra: f32,
        rb: f32,
        color: u32,
        stains: &[(V, f32)],
    ) {
        if ra.max(rb) > 1.1 {
            let sun = v(-1.09, 0.43) * (1. - 0.84 * self.fall);
            self.cast.push((a + sun * za, b + sun * zb, ra, rb));
        }
        let delta = b - a;
        let inv = 1. / delta.len2().max(0.001);
        let rate = self.density as f32;
        let unit = 1. / rate;
        let pad = ra.max(rb) + 1.35 + 1.3 * unit;
        let a = a + self.origin;
        let b = a + delta;
        let x0 = ((a.x.min(b.x) - pad) * rate).max(0.) as usize;
        let x1 = (((a.x.max(b.x) + pad) * rate) as usize).min(self.pitch);
        for y in ((a.y.min(b.y) - pad) * rate).max(0.) as usize
            ..(((a.y.max(b.y) + pad) * rate) as usize).min(self.rows)
        {
            let py = (y as f32 + 0.5) * unit - a.y;
            for x in x0..x1 {
                let diff = v((x as f32 + 0.5) * unit - a.x, py);
                let t = (diff.dot(delta) * inv).clamp(0., 1.);
                let across = diff - delta * t;
                let px = &mut self.samples[y * self.pitch + x];
                let grain = px.grain;
                let radius = ra + (rb - ra) * t;
                let r = radius + grain * (0.14 * radius).min(0.56);
                let fringe = 0.21 + unit * 0.71;
                let depth = r * r - across.len2();
                if depth <= -r * fringe {
                    continue;
                }
                let coverage = ((0.5 + depth / (2. * r * fringe)).clamp(0., 1.) * 256.) as u32;
                let rise = depth.max(0.12 * r * unit).sqrt();
                let z = za + (zb - za) * t + rise;
                if px.z >= z {
                    continue;
                }
                let normal = across.dot(v(0.65, -0.73)) / r;
                let tone = (((color >> 16) & 255) * 76
                    + ((color >> 8) & 255) * 150
                    + (color & 255) * 30) as f32
                    / 256.;
                // A second contour follows the rounded part of a fold. Changes
                // in the local surface normal press the nib into the cloth.
                let light = self.fill * 60. + normal * 11. + grain * 21.;
                let crease = normal + 0.39 - 0.22 * grain;
                let edge = (1. - crease.abs() * r * 1.68).clamp(0., 1.);
                let stroke = if r > 2.1 && tone > 114. {
                    edge * (0.42 + 0.32 * grain)
                } else {
                    0.
                };
                let fold = if normal < -0.32 + 0.17 * grain {
                    0.58
                } else if rise < 0.45 * r {
                    0.79
                } else {
                    1.
                };
                let grade = if tone < 65. {
                    (tone * 0.68 + light).max(7.)
                } else {
                    tone * fold * (1. - stroke) + light
                };
                let ink = if color == BLOOD {
                    BLOOD
                } else if grade < tone {
                    // Darken the dyed folds without turning the warm cloth
                    // into the same saturated red as the liquid.
                    mix(0xff000000, color, (grade.max(0.) * 256. / tone) as u32)
                } else {
                    tint(color, (grade.min(255.) - tone).round() as i32)
                };
                // Dye the curved sleeve itself so the wet edge bends with
                // the elbow and disappears under the mask or crossing wrist.
                let mut ink = ink;
                for &(spot, amount) in stains {
                    if amount <= 0. {
                        continue;
                    }
                    let local = diff + a - self.origin - spot;
                    let wick = local.len2() / (radius * radius) + (1. - rise / r) * 0.23;
                    let wet =
                        ease((0.21 * amount.sqrt() + 0.16 * amount + grain * 0.21 - wick) * 9.);
                    let dye = mix(0xff58091b, BLOOD, (rise / r * 256.).min(256.) as u32);
                    ink = mix(ink, dye, (wet * 256.) as u32);
                }
                let (ink, coverage) = if coverage < 256 && px.z > 0. {
                    (mix(px.ink, ink, coverage), px.coverage.max(coverage))
                } else {
                    (ink, coverage)
                };
                *px = Sample {
                    z,
                    ink,
                    coverage,
                    grain,
                };
            }
        }
    }
    pub(super) fn ball(&mut self, p: V, z: f32, r: f32, c: u32) {
        self.bone(p, p, z, z, r, r, c)
    }
    // Project every limb onto the snow before inking the figure. A single
    // coverage buffer allows an unbroken hatch across the overlapping limbs.
    fn cast_shadow(&mut self, dst: &mut [u32], width: usize, base: V, elevation: V) {
        let d = self.density as f32;
        let sun = v(-0.61, 0.25) * elevation.len() - elevation;
        let start = base + (self.origin + sun) * d;
        let x0 = (start.x - 126. * d).max(0.) as usize;
        let x1 = ((start.x + 68. * d) as usize).min(width);
        let y0 = (start.y - 66. * d).max(0.) as usize;
        let y1 = ((start.y + 87. * d) as usize).min(dst.len() / width);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let pitch = x1 - x0;
        self.umbra.resize(pitch * (y1 - y0), 0);
        self.umbra.fill(0);
        for &(p, q, r0, r1) in &self.cast {
            let a = start + p * d;
            let b = start + q * d;
            let ab = b - a;
            let inv = 1. / ab.len2().max(0.001);
            let r = r0.max(r1) * d + 1.;
            let left = ((a.x.min(b.x) - r) as usize).max(x0);
            let right = ((a.x.max(b.x) + r) as usize).min(x1);
            for y in ((a.y.min(b.y) - r) as usize).max(y0)..((a.y.max(b.y) + r) as usize).min(y1) {
                for x in left..right {
                    let pt = v(x as f32 + 0.5, y as f32 + 0.5) - a;
                    let k = (pt.dot(ab) * inv).clamp(0., 1.);
                    let radius = (r0 + (r1 - r0) * k) * d;
                    let f = radius - (pt - ab * k).len();
                    let c = &mut self.umbra[(y - y0) * pitch + x - x0];
                    *c = (*c).max(((f + 0.96) * 126.).clamp(0., 255.) as u8);
                }
            }
        }
        for (r, row) in self.umbra.chunks(pitch).enumerate() {
            let y = r + y0;
            for (i, &coverage) in row.iter().enumerate() {
                if coverage == 0 {
                    continue;
                }
                let x = x0 + i;
                let u = (x as f32 - start.x) / d;
                let v = (y as f32 - start.y) / d;
                let line = ((u
                    + 0.76 * v
                    + 0.24 * (v * 0.7 + u * 0.4).sin()
                    + 0.066 * (u * 0.84 - v * 0.6).sin())
                    * 0.301)
                    .fract()
                    .abs();
                let tooth = (u * 1.197 + v * 0.552).sin() * (v * 1.932 - u * 0.611).sin();
                let strength = 1. - ease(((line - 0.5).abs() - 0.068 + tooth * 0.051) * 6.8);
                let near = ease(1. - (u * u + v * v) / 930.);
                let alpha = (self.opacity
                    * coverage as f32
                    * (0.14 + near * 0.097 + strength * (0.63 + tooth * 0.112)))
                    as u32;
                let col = &mut dst[y * width + x];
                if *col & 255 > 21 {
                    *col = mix(*col, 0xff050e1f, alpha);
                }
            }
        }
    }
    pub(super) fn composite(
        &mut self,
        dst: &mut [u32],
        width: usize,
        base: V,
        face: V,
        head: V,
        size: f32,
        lux: &[crate::light::Lux],
        ambient: f32,
        elevation: V,
    ) {
        let unit = 1. / self.density as f32;
        self.cast_shadow(dst, width, base, elevation);
        let x0 = base.x as i32;
        let y0 = base.y as i32;
        let rows = dst.len() / width;
        for y in 0..self.rows {
            let sy = y0 + y as i32;
            if sy < 0 || sy >= rows as i32 {
                continue;
            }
            for x in 0..self.pitch {
                let sx = x0 + x as i32;
                if sx < 0 || sx >= width as i32 {
                    continue;
                }
                let index = sy as usize * width + sx as usize;
                let ix = y * self.pitch + x;
                let point = v((x as f32 + 0.5) * unit, (y as f32 + 0.5) * unit) - self.origin;
                let under = dst[index];
                let px = self.samples[ix];
                if px.z == 0. {
                    dst[index] = under;
                    continue;
                }
                let z = px.z;
                // Sample the local beam at each visible surface point. In
                // particular, a shoulder can emerge before the whole body.
                let light = lux[sy as usize / self.density * (width / self.density)
                    + sx as usize / self.density];
                let key = (light.direct * 1.62 + light.spill * 1.06 + light.heat).min(1.);
                let offset = if self.density > 2 { 2 } else { 1 };
                let mut outline = 0.;
                for (nx, ny) in [
                    (x.saturating_sub(offset), y),
                    ((x + offset).min(self.pitch - 1), y),
                    (x, y.saturating_sub(offset)),
                    (x, (y + offset).min(self.rows - 1)),
                ] {
                    let other = self.samples[ny * self.pitch + nx];
                    if other.z == 0. || other.coverage < 86 {
                        outline = 1.;
                        break;
                    }
                    if z - other.z > 3.65
                        || (z - other.z > 0.95 && luma(other.ink).abs_diff(luma(px.ink)) > 97)
                    {
                        outline = 0.72;
                    }
                }
                let value = luma(px.ink) as f32;
                let fold = if z < 31.
                    && (point - head + self.key * size * 1.65).len2() < 73. * size * size
                {
                    0.68
                } else {
                    1.
                };
                let tone = if ambient < 0.5 {
                    0.16 + 0.84 * key
                } else {
                    1. + 0.055 * key
                };
                let g = (value * fold * tone).min(255.) as u32;
                // The same folds carry different reflected light from the
                // tile in shade and from the momentary amber flash.
                let mut dye = mix(0xff000000, px.ink, (256. * fold * tone).min(256.) as u32);
                if px.ink != BLOOD {
                    let sky = (1. - key)
                        * if ambient < 0.5 {
                            0.66
                        } else {
                            0.17 * (1. - ease((value - 108.) / 116.))
                        };
                    let cool = rgb(g, g, g * 9 / 10);
                    dye = mix(dye, cool, (sky * 256.) as u32);
                    if light.heat > 0. {
                        let warm = rgb((g * 5 / 4).min(255), g * 7 / 8, g * 5 / 8);
                        dye = mix(dye, warm, (light.heat * 234.).min(176.) as u32);
                    }
                }
                let u = point.dot(face);
                let v = point.dot(face.perp());
                if (49..196).contains(&g) {
                    // Taper each short stroke and wrap it around the volume.
                    let phase =
                        (u * 0.258 + v * 0.336 + px.grain * 0.085 + z * 0.036).rem_euclid(1.);
                    let nib = 0.09 + px.grain * 0.063;
                    let line = (0.5 + (nib - (phase - 0.5).abs()) * 4.2 * self.density as f32)
                        .clamp(0., 1.);
                    let pressure = ease((200. - g as f32) / 65.) * ease((px.grain + 0.62) * 2.3);
                    dye = mix(dye, 0xff171411, (line * pressure * 169.) as u32);
                }
                if outline > 0. {
                    dye = mix(
                        dye,
                        0xff131110,
                        (outline * (231. + px.grain * 53.).clamp(152., 256.)) as u32,
                    );
                }
                let ink = mix(
                    under,
                    dye,
                    ((px.coverage * 2).min(256) as f32 * self.opacity) as u32,
                );
                dst[index] = ink;
            }
        }
    }
}
impl View {
    pub fn person(&mut self, p: &Player, time: f32, lamp: Beam) {
        let s = self.scale;
        let center = self.pos(p.p);
        let face = lamp.face.rot(self.axis);
        let d = face * s;
        let n = d.perp();
        let tip = self.pos(lamp.tip) - center - n * 3.9;
        let draw = (lamp.tip - p.p).len();
        let reach = (draw - 6.7).clamp(10.2, 19.3);
        let kick = ease(p.recoil);
        let reload = (p.reload / REFILL * std::f32::consts::PI).sin();
        let stride = p.stride.sin() * p.pace;
        let lift = (p.stride * 2.).cos() * p.pace;
        let breath = (time * 3.8).sin() * (1. - p.pace);
        let walk = p.hips.rot(self.axis);

        let ambient = self.exposure(center);
        let model = &mut self.figure;
        let offset = model.bounds(center, tip, self.density, 27. * s, &self.stock, face);
        model.key = (v(0.35, -0.58) + face * (0.34 + kick * 0.55)).clamp(1.);
        model.fill = -0.004 + 0.055 * ambient + kick * 0.06;
        let trouser = 0xff485875;
        let shin = 0xff343e59;
        // With a vertical camera the crown occludes the spine and hips.
        // Feet move on opposite sides of the ground contact, independent
        // of the upper body's aim. At rest both heels sit under the shoulders.
        let sway = stride * 0.85;
        let rib = -d * (kick * 1.35 - 0.32 * lift - 0.23 * breath) + n * sway;
        let hips = -d * 1.85 + n * (stride * 0.46);
        let step_dir = walk * s;
        let travel = walk.dot(face).abs();
        for side in [-1., 1.] {
            let phase = p.stride.sin() * side;
            let recovery = (side * p.stride.cos()).max(0.) * p.pace;
            let footfall = phase * (1.28 - 0.28 * phase * phase);
            let stride_len = (5.8 + 5.4 * travel) * p.pace;
            let leg = hips + n * side * 4.0;
            let foot = hips + n * side * (6.7 + 0.6 * recovery)
                - d * (1.25 + 2.3 * side * (1. - p.pace) - p.pace * 2.45)
                + step_dir * (stride_len * footfall);
            let knee = leg.to(foot, 0.38) + d * (2.2 + 2.4 * recovery) + n * (side * 1.45);
            let heel = foot - d * (1.25 + 0.45 * recovery);
            let toe = foot + d * 3.1 + n * side * 0.82;
            let z = 3.1 + recovery * 2.2;
            let boot = 0xff2f2323;
            model.bone(heel - d * 0.68, toe, z, z, 2.82 * s, 2.52 * s, 0xff161520);
            model.bone(heel, toe, z + 0.86, z + 0.71, 2.58 * s, 2.38 * s, boot);
            model.bone(knee, foot, 11., z + 1., 3.34 * s, 2.28 * s, shin);
            model.bone(leg, knee, 15., 11.2, 4.07 * s, 3.63 * s, trouser);
        }
        // The supporting arm leads as the shoulders rotate about the spine.
        let shoulders = rib - d * 0.35;
        let sleeve = 0xfffff2dc;
        let lining = 0xffccc8b9;
        let leather = 0xff3d2720;
        let vest = 0xff995236;
        model.bone(hips, rib, 15., 19., 7.5 * s, 9.1 * s, trouser);
        model.bone(
            hips - n * 5.7,
            hips + n * 5.7,
            18.,
            18.,
            2.18 * s,
            2.18 * s,
            0xff151625,
        );
        let back = shoulders - d * 5.4;
        // The forearms cross in front of the mask. Separate elevations
        // keep the upper wrist continuous through the overlapping pose.
        let upper = d * reach - n * (4.35 - 2.9 * reload);
        let lower = d * (reach - 0.35 + 0.74 * kick - 3.6 * reload) + n * (5.32 - 9.5 * reload);
        // Relaxed shoulders counter-rotate across the hips. Individual
        // elbows bend when the arms come in and extend on the next beat.
        for side in [-1., 1.] {
            let shoulder = shoulders + n * (side * 11.22) - d * (side * (stride * 1.35 + 1.27));
            let hand = if side > 0. { upper } else { lower };
            let z = if side > 0. { 26. } else { 20. };
            let elbow = shoulder
                + d * (9.6 + side * 0.7 - kick * 1.4 + lift * 0.4 - reload * 2.3)
                + n * side * (0.6 + kick * 1.32);
            let cuff = shoulder.to(elbow, 0.84);
            model.surface(
                shoulder,
                elbow,
                22.,
                19.,
                5.4 * s,
                3.48 * s,
                sleeve,
                &[(shoulder.to(elbow, 0.30), p.stain(side))],
            );
            model.bone(
                elbow,
                hand,
                z - 1.8,
                z,
                3.45 * s,
                2.26 * s,
                if side > 0. {
                    lining
                } else {
                    mix(lining, 0xff352c27, 67)
                },
            );
            let sleeve_axis = (hand - elbow).unit() * s;
            let rim = sleeve_axis.perp();
            let fold = elbow.to(hand, 0.42);
            model.bone(
                elbow + rim * 0.72,
                fold + rim * 0.66,
                z + 0.15,
                z + 1.12,
                1.57 * s,
                1.21 * s,
                sleeve,
            );
            model.bone(
                fold - rim * 1.84,
                fold + rim * 2.31 + sleeve_axis * 0.75,
                z + 2.19,
                z + 2.3,
                0.22 * s,
                0.42 * s,
                0xff493932,
            );
            model.bone(
                hand - sleeve_axis * 4.6,
                hand - sleeve_axis * 3.24,
                z + 0.26,
                z + 0.67,
                2.62 * s,
                2.36 * s,
                0xff413a31,
            );
            model.bone(cuff, elbow, 21.8, 21.1, 3.62 * s, 3.42 * s, sleeve);
            let fore = (elbow - shoulder).unit() * s;
            let seam = fore.perp() * side;
            model.bone(
                shoulder - seam * 2.2 - fore * 1.54,
                shoulder - seam * 1.4 + fore * 0.95,
                26.8,
                27.13,
                0.42 * s,
                0.19 * s,
                0xff263146,
            );
            model.bone(
                shoulder + seam * 3.16 - fore * 1.7,
                shoulder + seam * 2.18 + fore * 1.82,
                26.1,
                26.32,
                0.26 * s,
                0.43 * s,
                0xff24293b,
            );
            model.bone(
                cuff + seam * 2.73 - fore * 0.92,
                cuff - seam * 2.7,
                25.36,
                25.83,
                0.31 * s,
                0.49 * s,
                0xff2f2323,
            );
            model.bone(
                cuff + seam * 2.22 - fore * 0.24,
                cuff - seam * 1.54 + fore * 0.65,
                25.62,
                25.88,
                0.31 * s,
                0.16 * s,
                0xfffdf0d1,
            );
            let wrist = hand.to(elbow, 0.20);
            model.bone(wrist, hand, z, z + 0.4, 2.09 * s, 2.55 * s, 0xff2f2323);
            model.ball(hand, z + 0.74, 2.64 * s, 0xff513830);
            model.bone(
                hand - d * 1.4 - n * side * 0.9,
                hand + d * 1.45 - n * side * 0.9,
                z + 2.,
                z + 2.35,
                1.19 * s,
                0.91 * s,
                0xff2f2323,
            );
        }
        let seam_l = shoulders - n * 10.6 + d * 1.2;
        let seam_r = shoulders + n * 10.6 - d * 1.2;
        model.surface(
            seam_l,
            seam_r,
            23.,
            23.,
            5.64 * s,
            5.64 * s,
            sleeve,
            &[
                (seam_l - n * 1.6 + d * 1.2, p.stain(-1.)),
                (seam_r + n * 1.6 + d * 1.2, p.stain(1.)),
            ],
        );
        model.bone(
            back - n * 3.9,
            back + n * 3.9,
            22.6,
            22.6,
            5.32 * s,
            5.32 * s,
            vest,
        );
        model.bone(
            shoulders - n * 5.4,
            shoulders + n * 5.4,
            24.2,
            24.2,
            5.56 * s,
            5.56 * s,
            vest,
        );
        for side in [-1., 1.] {
            let strap = shoulders + n * (side * 8.5) - d * (side * 1.0);
            model.bone(
                back - d * 0.72 + n * (side * 5.77),
                strap + d * 2.18,
                25.6,
                26.95,
                1.87 * s,
                1.47 * s,
                leather,
            );
            model.bone(
                strap - d * 1.35,
                strap + d * 0.24,
                28.,
                28.,
                0.93 * s,
                0.93 * s,
                0xffd79150,
            );
            model.bone(
                strap - d * 1.21,
                strap + d * 0.12,
                28.6,
                28.6,
                0.58 * s,
                0.58 * s,
                0xff343e59,
            );
        }
        // A high folded scarf frames the dark crown. The pack and its
        // buckles rotate with the shoulders, not with the walking direction.
        let pack = back - d * 1.42;
        model.bone(
            pack - n * 6.,
            pack + n * 6.,
            22.,
            22.,
            4.25 * s,
            4.1 * s,
            0xff161520,
        );
        model.bone(
            pack - n * 6.,
            pack + n * 6.,
            22.84,
            22.84,
            4. * s,
            3.9 * s,
            0xffc55134,
        );
        model.bone(
            pack - n * 6.4 - d * 2.,
            pack + n * 6.3 - d * 2.,
            26.69,
            26.69,
            0.62 * s,
            0.59 * s,
            0xffffbb70,
        );
        for side in [-1., 1.] {
            let at = pack + n * side * 5.6;
            model.bone(
                at - d * 3.6,
                at + d * 3.,
                27.,
                27.,
                0.74 * s,
                0.73 * s,
                0xff2f2323,
            );
            model.bone(
                at - d * 1.6,
                at - d * 0.58,
                28.,
                28.,
                0.86 * s,
                0.83 * s,
                0xffffe9a6,
            );
        }
        model.bone(
            rib - d * 3. - n * 4.,
            rib - d * 3. + n * 4.,
            29.,
            29.,
            5.34 * s,
            5.35 * s,
            0xffe74530,
        );
        // The head tracks the beam over the collar as the shoulders settle.
        let head = rib + d * (1.15 + 0.32 * lift + 0.21 * breath) + n * (0.33 + stride * 0.33);
        model.bone(
            head - d * 5. - n * 3.6,
            head - d * 5. + n * 3.6,
            28.,
            28.,
            3.3 * s,
            3.3 * s,
            sleeve,
        );
        {
            let crown = head - d * 1.38;
            model.ball(crown, 34.6, 6.65 * s, 0xff251921);
            // Tapering overlapping locks follow the curve of the crown.
            for j in -3i32..=3 {
                let lane = j as f32;
                let width = 1.66 - 0.07 * lane.abs();
                let l = lane * 1.34;
                let run = (29. - l * l).max(0.).sqrt();
                let height = 41.2 - l * l * 0.087;
                let root = crown - d * (run * 0.66) + n * (l - 0.74);
                let bend = crown + d * (0.5 + 0.38 * lane - 0.13 * lane * lane) + n * (l - 0.11);
                let fringe = crown + d * (run + 0.42 - lane * 0.19) + n * (l + 1.04);
                let ink = tint(0xff28171a, if j % 2 == 0 { 24 } else { 1 });
                model.bone(
                    root,
                    bend,
                    height - 2.15,
                    height - 1.25,
                    0.94 * s,
                    width * s,
                    ink,
                );
                model.bone(
                    bend,
                    fringe,
                    height - 1.20,
                    height - 3.12,
                    width * s,
                    0.94 * s,
                    ink,
                );
            }
        }
        for j in -3..4 {
            let x = j as f32;
            let root = head + n * (x * 1.5) - d * (3.4 - x * x * 0.25);
            model.bone(
                root,
                root + n * 0.57 + d * (1.1 + 0.5 * x.sin()),
                43.,
                43.3,
                0.41 * s,
                0.12 * s,
                if j % 3 == 0 { 0xffd18e59 } else { 0xff7d4233 },
            );
        }
        // Full-face respirator. The projected lenses sit proud of the
        // harness and the twin filter cartridges clear the jacket on turns.
        let seal = head + d * (4.3 + breath * 0.13);
        let rubber = 0xff151c22;
        model.bone(
            seal - n * 4.54,
            seal + n * 4.54,
            40.,
            40.,
            3.82 * s,
            3.82 * s,
            rubber,
        );
        for sign in [-1., 1.] {
            let side = n * sign;
            let strap = head + side * 5.85;
            model.bone(
                strap - d * 3.83,
                strap + d * 3.55,
                39.5,
                41.,
                1.15 * s,
                1.39 * s,
                0xff252d32,
            );
            model.bone(
                strap - d * 1.15,
                strap - d * 0.49,
                41.,
                41.,
                1.18 * s,
                1.1 * s,
                0xffa39373,
            );
            let lens = seal + side * 3.11;
            model.ball(lens, 43., 3.31 * s, 0xffa8b4ac);
            model.ball(lens + d * 0.25, 44., 2.69 * s, 0xff132635);
            model.bone(
                lens - side * 1.53 - d * 0.48,
                lens + side * 0.54 - d * 1.38,
                46.65,
                46.55,
                0.49 * s,
                0.74 * s,
                0xff9cc6ce,
            );
            model.ball(lens - n * 0.92 - d * 1.17, 47., 0.63 * s, 0xfffcfced);
            let mount = seal + side * 6.45 + d * 1.36;
            let cap = mount + side * 1.12 + d * 0.9;
            model.ball(mount, 39., 3.55 * s, rubber);
            model.ball(cap, 42., 3.05 * s, 0xffded4b7);
            model.ball(cap, 43.35, 2.16 * s, 0xff344245);
            for j in -1..=1 {
                let row = cap + d * (j as f32 * 0.97);
                model.bone(
                    row - n * 1.31,
                    row + n * 1.31,
                    45.65,
                    45.65,
                    0.23 * s,
                    0.2 * s,
                    0xffb7bba9,
                );
            }
        }
        let snout = seal + d * 4.15;
        model.bone(seal, snout, 42.4, 42.7, 1.38 * s, 2.77 * s, 0xff444c49);
        model.ball(snout, 44., 2.18 * s, 0xff161922);
        model.ball(snout, 45.55, 1.2 * s, 0xff969c8a);
        // The projected tip also anchors the light, including during a turn.
        let gun = p.gun;
        {
            // Compact two-hand pose, with a distinct light on the free wrist.
            let wrist = upper;
            let nose = tip - d * (draw * 0.18).min(4.95);
            let body = match gun {
                Gun::Whisper => 0xff263146,
                Gun::Fan => 0xff5c4537,
                Gun::Lance => 0xff43526c,
            };
            model.bone(wrist, nose, 28.2, 28.2, 2.28 * s, 2.11 * s, 0xff0e1420);
            model.bone(wrist, nose, 29.3, 29.5, 1.74 * s, 1.54 * s, body);
            model.bone(
                wrist - n * 1.24,
                nose - n * 1.08,
                30.1,
                30.35,
                0.46 * s,
                0.43 * s,
                0xff657892,
            );
            model.bone(
                nose + d * 0.45,
                tip,
                26.4,
                26.4,
                1.5 * s,
                1.43 * s,
                0xff131526,
            );
            model.bone(
                nose + d * 0.78 - n * 0.64,
                tip - n * 0.58,
                27.59,
                27.59,
                0.28 * s,
                0.32 * s,
                0xff93897b,
            );
            let lamp_end = lower + d * 4.1 - n * 0.59;
            model.bone(
                lower - d * 3.2,
                lower + d * 2.5,
                19.4,
                21.,
                1.52 * s,
                1.71 * s,
                0xff211f19,
            );
            model.bone(
                lamp_end - d * 3.1,
                lamp_end,
                22.3,
                22.5,
                1.82 * s,
                2.58 * s,
                0xff262636,
            );
            model.bone(
                lamp_end - n * 2.,
                lamp_end + n * 2.,
                24.,
                24.,
                0.74 * s,
                0.74 * s,
                0xffceae73,
            );
            model.ball(lamp_end + d * 0.6, 24.1, 1.86 * s, 0xfffff0cc);
            model.ball(lamp_end + d * 1.3, 25.2, 1.24 * s, 0xffffffff);
        }
        model.composite(
            &mut self.pixels,
            self.width * self.density,
            offset,
            face,
            head,
            s,
            &self.lux,
            0.68,
            O,
        );
    }
}

impl View {
    // The hands and feet are planted by the physics step. Shoulders
    // move over the leading knuckle and the pelvis follows the spine.
    pub fn creature(&mut self, p: &Player, time: f32) {
        let action = p.leap;
        let lift = action.lift;
        let compression = action.curl;
        let swiping = action.slice;
        let swing = if swiping > 0. {
            (swiping * std::f32::consts::PI).sin()
        } else {
            0.
        };
        let shadow = self.pos(p.p);
        let pace = p.pace.clamp(0., 1.);
        let stride = p.stride;
        let pulse = (stride + 0.38).sin() * pace;
        let coil = (0.5 + 0.5 * (stride * 2. - 1.2).cos()) * pace;
        let bound = (0.5 + 0.5 * (stride * 2. + 0.7).cos()) * pace;
        let wall = action.wall.map_or(O, |w| w.normal.rot(self.axis));
        let brace = action.brace;
        let handhold = action.grip;
        let extension = action.reach;
        let breath = (time * 3.3).sin() * (1. - pace);
        let torque = if action.paired {
            0.
        } else {
            action.hand * (swiping * 2. - 1.) * swing
        };
        let forward = p.face.rot(self.axis);
        let roll = -0.092 * pulse + action.lean * 0.27 + torque * 0.68;
        let axis = forward.rot(V::dir(roll));
        let hipdir = p.hips.rot(self.axis);
        let flex = axis.perp().dot(hipdir) * pace;
        let trail = axis.turn(hipdir, 0.45 + 0.31 * lift + 0.35 * pace);
        // The cast shadow stays on the floor. Most of the readable
        // height is in the outstretched spine and the folding hind legs.
        let height = (v(-1.65, -8.9) * lift + v(0., -0.88) * bound) * self.scale;
        // Sink towards the stone at impact, then unfold around fixed
        // contacts as the torso turns back out into the room.
        let contact = if action.bound.is_some() {
            (1.8 - 3.8 * action.crush) * self.scale
        } else {
            1.4
        };
        let center = shadow + height + wall * (brace * contact);
        let anchor = action
            .wall
            .filter(|_| action.bound.is_some() && brace > 0.)
            .map(|w| {
                let correction = (self.pos(w.plant) - shadow).clamp(10. * self.scale);
                shadow - center - wall * (17.5 * self.scale) + correction
            });
        let fac = self.scale * (1. + lift * 0.099 - compression * 0.028 + bound * 0.014);
        let s = fac * 0.89;
        let d = axis * s;
        let n = d.perp();
        let rump = trail * s;
        let waist = -rump * (13.4 + extension * 4.6 - compression * 3.9 - coil * 2.2 + bound * 1.9)
            + n * (1.81 * pulse - 4.8 * flex - action.lean * 3.5);
        let shoulder = d
            * (2.45 + 1.53 * bound - coil * 1.7 + 0.49 * breath + extension * 4.3
                - compression * 5.3
                + swing * 3.54
                + action.crush * 2.8)
            + n * (torque * 5.7 - pulse * 1.9 + flex * 1.6 + action.lean * 2.3);
        let angle = |phase: f32| {
            let travel = ease((1. - phase) * 1.42);
            if action.paired {
                1.16 - 1.07 * travel
            } else if action.attack == Attack::Hook {
                -0.95 + 2.33 * travel
            } else if action.attack == Attack::Pass {
                1.43 - 2.92 * travel
            } else {
                1.22 - 2.44 * travel
            }
        };
        let ambient = self.exposure(center);
        // Very short trails follow the actual three fingertips. Sample
        // recent orientations, with a separate turning radius per claw.
        if swiping > 0.19 && swiping < 0.91 {
            for side in [-1., 1.] {
                if !action.paired && side != action.hand {
                    continue;
                }
                for j in [-1., 0., 1.] {
                    let mut last = None;
                    for t in (0..=10).rev() {
                        let f = t as f32 * 0.1;
                        let phase = (swiping + f * 0.236).min(1.);
                        let past = angle(phase) * side;
                        let heading = axis.rot(V::dir(past));
                        let tip = center
                            + shoulder
                            + heading * s * (31.1 + 2.25 * j)
                            + heading.perp() * j * s;
                        if let Some(prior) = last {
                            let power = ease((swiping - 0.19) / 0.26);
                            let color = mix(0xff5779ab, 0xfffff9ef, ((1. - f) * 241.) as u32);
                            self.volume(
                                prior,
                                tip,
                                0.12 + 0.59 * power * (1. - f),
                                0.19 + 0.62 * power * (1. - f),
                                color,
                                0.35,
                            );
                        }
                        last = Some(tip);
                    }
                }
            }
        }
        let planted = p.paws.map(|paw| self.pos(paw.at) - center);
        let m = &mut self.figure;
        let base = m.bounds(center, O, self.density, 46. * fac, &self.stock, axis);
        m.key = v(-0.56, -0.82);
        m.fill = 0.01 * ambient + lift * 0.018;
        // Cold shadows beneath chalk-white shoulder tufts and dark pads.
        let hide = 0xffebebef;
        let mane = 0xfffffbf5;
        let shade = 0xff798bad;
        let leather = 0xff475677;
        let ivory = 0xfffff9ef;
        m.bone(waist, shoulder, 10., 15., 7.9 * s, 11.8 * s, shade);
        for side in [-1., 1.] {
            let j = usize::from(side > 0.);
            let hand = p.paws[j];
            let foot = p.paws[j + 2];
            let fore = hand.weight * (1. - extension) * (1. - handhold);
            let hind = foot.weight * (1. - extension) * (1. - handhold);
            let up = foot.up * hind;
            let raised = hand.up * fore;
            let palm = planted[j];
            let sole = planted[j + 2];
            let front = (palm.dot(axis) / s - 12.).clamp(-15., 15.) * fore;
            let back = (sole.dot(trail) / s + 16.).clamp(-13., 13.) * hind;
            let wallside = (-wall.dot(axis.perp()) * side * 2.).clamp(0., 1.) * brace;
            let hip = waist + rump.perp() * side * 3.36;
            let knee = hip
                + rump.perp() * side * (6.75 - lift * 1.62 + up * 1.91)
                + rump * (2.35 + back * 0.31 + compression * 3.6 + up * 4.2);
            let mut heel = rump.perp() * side * (6.41 + up * 3.)
                - rump
                    * (17.75 - back - 4.4 * up + extension * 8.7
                        - compression * 5.
                        - handhold * 5.);
            // The shins tuck on descent. One rear foot pushes off the wall.
            heel = heel.to(sole + rump * (up * 2.1), hind);
            let edge = if axis.dot(wall.perp()) > 0. {
                wall.perp()
            } else {
                -wall.perp()
            };
            let toe = anchor.map_or(-wall * 14.3 - axis * 10. - height, |pin| {
                pin + (wall * 0.64 - edge * 10.2) * self.scale
            });
            heel = heel.to(toe, wallside);
            m.bone(heel, knee, 4. + up * 4., 7.8, 3.1 * s, 5.3 * s, leather);
            m.bone(
                waist + n * side * 2.9,
                knee,
                9.4,
                9.,
                5.4 * s,
                4.8 * s,
                hide,
            );
            for j in [-1., 0., 1.] {
                m.bone(
                    heel + n * 1.64 * j,
                    heel - rump * 3.7 + rump.perp() * 2.1 * j,
                    5.,
                    4.,
                    1.22 * s,
                    0.84 * s,
                    0xffabb7ce,
                );
            }
            let joint = shoulder + n * side * (11.5 + breath * 0.37 - compression * 1.1)
                - d * (torque * side * 4. - front * 0.26);
            let arm = (action.paired || side == action.hand) && swiping > 0.;
            let tuck = handhold;
            let stem = joint
                + n * side * (6.8 + raised * 3.5 + compression * 2.1 - extension * 5.5)
                + d * (0.65 + front * 0.52 + extension * 9.6 - raised * 3.6 - tuck * 1.45);
            let mut grip = n
                * side
                * (17.6 - compression * 3.7 - extension * 7.7 - tuck * 6.3 + raised * 1.35)
                + d * (14.65 + front + extension * 14.2 - compression * 7.3 + tuck * 2.7
                    - raised * 5.5);
            grip = grip.to(palm - d * raised * 1.95, fore);
            let catch = anchor.map_or(-wall * 16.8 + edge * 7.8 - height, |pin| {
                pin + (edge * 8.2 - wall * 1.65) * self.scale
            });
            grip = grip.to(catch, wallside);
            let swipe_angle = angle(swiping) * side;
            let sweep = axis.rot(V::dir(swipe_angle));
            let arc = if arm { swing.sqrt() } else { 0. };
            let wrist = grip.to(shoulder + sweep * 24. * s, arc);
            let elbow = stem.to(joint + sweep * (11. * s) + n * side * 1.25, arc);
            let z = 5. + raised * 10. + extension * 12. + arc * 32. + tuck * 9. + wallside * 12.;
            m.bone(joint, elbow, 16., 13. + arc * 13., 7.4 * s, 5.6 * s, hide);
            m.bone(elbow, wrist, 13. + arc * 13., z, 5.94 * s, 4.7 * s, shade);
            m.bone(
                elbow.to(wrist, 0.14),
                wrist,
                15. + arc * 14.,
                z + 1.8,
                5.12 * s,
                3.36 * s,
                hide,
            );
            m.ball(wrist, z + 2.2, 4.91 * s, leather);
            let fingers = d
                .rot(V::dir(-side * (0.42 + tuck * 0.34)))
                .to(sweep * s, arc)
                .to(
                    if anchor.is_some() {
                        (edge - wall * 0.32).unit() * s
                    } else {
                        edge * s
                    },
                    wallside,
                );
            for j in [-1., 0., 1.] {
                let heading = fingers.rot(V::dir(0.18 * j));
                let base = wrist + fingers.perp() * j * 2.44;
                let knuckle = base + heading * 3.7;
                let fang = knuckle + heading * (3.74 - j.abs() * 0.7);
                m.bone(
                    base,
                    knuckle,
                    z + 4.,
                    z + 3.,
                    1.83 * s,
                    1.43 * s,
                    0xff9faec5,
                );
                m.bone(knuckle, fang, z + 3., z + 2.4, 1.22 * s, 0.64 * s, ivory);
                m.bone(
                    fang,
                    fang + heading * 1.33 - heading.perp() * side * 0.83,
                    z + 2.45,
                    z + 1.6,
                    0.71 * s,
                    0.18 * s,
                    ivory,
                );
            }
            m.surface(
                joint,
                shoulder + n * (side * 2.),
                19.7,
                18.6,
                7.6 * s,
                7.3 * s,
                mane,
                &[(joint, p.stain(side))],
            );
            m.bone(
                joint - d * 2.,
                waist + n * side * 5.,
                20.3,
                13.8,
                5.5 * s,
                3.62 * s,
                hide,
            );
            for j in 0..3 {
                let a = joint + n * side * (j as f32 - 1.) * 3.2 - d * (j as f32 * 0.65);
                let b = a - d * (8.7 - j as f32 * 1.57) + n * (side * 1.54);
                m.bone(
                    a,
                    b,
                    23.,
                    17.,
                    2.94 * s,
                    0.36 * s,
                    if j == 1 { ivory } else { hide },
                );
            }
        }
        m.bone(waist, shoulder - d * 3., 15., 22., 4. * s, 7. * s, hide);
        m.bone(
            waist - d * 2.,
            shoulder - d * 2.,
            17.2,
            23.6,
            1.9 * s,
            3.2 * s,
            mane,
        );
        let h = shoulder + d * (7.1 + breath * 0.5 - lift * 0.7 + action.crush * 1.85)
            - n * (torque * 2.4 + axis.perp().dot(trail) * 2.5 + roll * 4.9);
        m.ball(h, 24., 8.1 * s, leather);
        m.bone(
            h - d * 1.2,
            h - d * 9.,
            27.5,
            25.4,
            6.8 * s,
            2.46 * s,
            0xffb2b8d0,
        );
        // Broken, swept locks run back from the brow. They are volumes
        // on the same rig as the crown and lift with it during a pounce.
        for side in [-1., 1.] {
            for i in 0..4 {
                let f = i as f32;
                let a = h + n * side * (1. + f * 1.34) + d * (2.7 - f * 0.57);
                let b = a - d * (8.4 - 1.01 * f + breath * 0.26) + n * side * (1.18 + 0.48 * f);
                m.bone(
                    a,
                    b,
                    30.,
                    28. - 0.27 * f,
                    2.04 * s,
                    0.28 * s,
                    if i % 2 == 0 { mane } else { hide },
                );
            }
        }
        m.ball(h + d * 5.4, 28., 4.97 * s, 0xff32405a);
        for side in [-1., 1.] {
            let eye = h + d * 5.8 + n * 4.15 * side;
            m.ball(h + n * 7.43 * side, 25.4, 2.16 * s, shade);
            m.bone(
                eye - n * side * 0.95,
                eye + n * side * 0.89 - d * 0.49,
                32.,
                32.,
                0.93 * s,
                0.78 * s,
                0xff141728,
            );
            m.bone(
                h + d * 4.12 + n * side * 1.27,
                h + d * 1.44 + n * side * 6.,
                31.6,
                30.,
                1.63 * s,
                2.38 * s,
                0xffedf4ff,
            );
            m.ball(h + d * 8.12 + n * 1.17 * side, 32.6, 0.89 * s, 0xff070915);
            m.bone(
                h + d * 8.15 + n * side * 3.66,
                h + d * 11.1 + n * side * 2.65,
                29.,
                27.,
                1.1 * s,
                0.18 * s,
                ivory,
            );
        }
        m.composite(
            &mut self.pixels,
            self.width * self.density,
            base,
            axis,
            h,
            s,
            &self.lux,
            0.825,
            center - shadow,
        );
    }
}

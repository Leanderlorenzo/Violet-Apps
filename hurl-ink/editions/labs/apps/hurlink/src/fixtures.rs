use super::*;

impl View {
    // The joints are cut in world space. A dark hairline with a narrow raised
    // edge lets the reflection from a passing light follow the bevel.
    pub(super) fn tile_joints(&mut self) {
        let d = self.detail;
        let k = d as f32;
        let step = v(self.axis.x, -self.axis.y) * (1. / (k * self.scale));
        let stride = self.width * d;
        for y in 0..self.height * d {
            let (lo, hi) = self.spans[y / d];
            if lo >= hi {
                continue;
            }
            let mut pt =
                self.pivot + (v((lo * d) as f32 + 0.5, y as f32 + 0.5) - self.trans * k).rot(step);
            for px in &mut self.pixels[y * stride + lo * d..y * stride + hi * d] {
                let p = pt + v(7., 18.);
                pt += step;
                if *px == 0xff000000 || wet(*px) {
                    continue;
                }
                // Recessed guide tracks on the central aisle. The ribs in the
                // channel interrupt the two-part enamel safety stripe.
                if self.equipped.unwrap_or(0) >= 3 {
                    let rail = ((p.y - 208.).abs() - 53.).abs();
                    if rail < 4.5 && p.x > 263. {
                        let rough = self.stock.tooth(p.x * 0.36, p.y * 0.48);
                        let line = rail + rough * 0.53;
                        let slot = (p.x + rail * 0.87).rem_euclid(108.);
                        let value = luma(*px);
                        if line < 3.5 && slot > 3. && value > 6 {
                            let recess = if line > 2.85 {
                                0xff4e4b41
                            } else if line > 1.76 {
                                0xfff8f5e7
                            } else if slot < 27. && slot.rem_euclid(6.) < 3. {
                                0xff47423b
                            } else {
                                0xffd99e50
                            };
                            let enamel = mix(0xff000000, recess, value);
                            *px = mix(*px, enamel, (179. + rough * 53.).clamp(0., 251.) as u32);
                        }
                    }
                }
                let stage = self.equipped.unwrap_or(0);
                let seam_x = (p.x - 42. + 54.).rem_euclid(108.) - 54.;
                if stage >= 3
                    && seam_x.abs() < 5.
                    && white_bay(stage, p - v(12., 18.)) != white_bay(stage, p - v(2., 18.))
                {
                    // A recessed door sill at each change of floor covering.
                    let grit = self.stock.tooth(p.x * 0.57, p.y * 0.83);
                    let cut = seam_x + grit * 0.27;
                    let bevel = cut.abs();
                    let enamel = if bevel > 4.28 || (bevel - 3.04).abs() < 0.42 {
                        0xff242127
                    } else if bevel > 3.4 {
                        if cut < 0. {
                            0xffb7b3a5
                        } else {
                            0xfffcf9ed
                        }
                    } else if (p.y + cut * 0.72 + grit * 0.38).rem_euclid(13.) < 5. {
                        0xffcf9f56
                    } else {
                        0xff433e39
                    };
                    let value = (luma(*px) as f32 * (1.24 + grit * 0.17)).min(255.) as u32;
                    *px = mix(0xff000000, enamel, value);
                    continue;
                }
                if !white_bay(stage, p - v(7., 18.)) {
                    // Rolled anti-slip deck panels. Narrow opposing lips catch
                    // reflected light and cast a contact shadow into the channel.
                    let a = (p.x - 42.).rem_euclid(108.) - 54.;
                    let b = (p.y - 19.).rem_euclid(54.) - 27.;
                    let (across, along) = if a.abs() < b.abs() { (a, b) } else { (b, a) };
                    let key = luma(*px) as f32 / 148.;
                    let t = across.abs();
                    if t < 8.8 {
                        let grit = self.stock.tooth(p.x * 0.93, p.y * 0.93);
                        let joint = across + grit * 0.33;
                        let distance = joint.abs();
                        let groove = ease((1.24 - distance) * k);
                        let shoulder = ease((0.74 - (joint - 1.39).abs()) * k);
                        let pin = ((a.abs() - 5.5).powi(2) + (b.abs() - 5.5).powi(2)).sqrt();
                        let seal = (p.x - 42.).rem_euclid(324.);
                        let grille = (seal - 54.).abs() < 8. && b.abs() < 17.;
                        let mut ink = groove * 176. + ease((5. - distance) * 0.19) * 46.;
                        let mut shine =
                            shoulder * 78. + ease((0.81 - (joint + 1.98).abs()) * k) * 26.;
                        if pin < 2.1 {
                            ink += ease((2.1 - pin) * k) * 123.;
                            shine += ease((1.1 - pin) * k) * if a * b > 0. { 89. } else { 57. };
                        } else if grille {
                            let slot = (b + grit * 0.19).rem_euclid(3.25);
                            ink = if a.abs() < 6.8 && slot < 1.81 {
                                188.
                            } else {
                                45.
                            };
                            shine = if a.abs() < 6.9 && (slot - 2.).abs() < 0.41 {
                                67.
                            } else {
                                8.
                            };
                        } else if t > 2.
                            && (joint + along * 0.66 + grit * 0.2).rem_euclid(3.2) < 0.49
                        {
                            ink += ease((7. - t) * 0.2) * 52.;
                        }
                        let dose = (shine * key * (0.86 + grit * 0.46)) as i32;
                        *px = tint(mix(*px, 0xff000000, ink.min(253.) as u32), dose);
                    }
                    continue;
                }
                let a = (p.x + 27.).rem_euclid(54.) - 27.;
                let b = (p.y + 27.).rem_euclid(54.) - 27.;
                let seam = if a.abs() < b.abs() { a } else { b };
                let service = ((p.x / 54.).round() as i32 + 2 * (p.y / 54.).round() as i32)
                    .rem_euclid(9)
                    == 0;
                if seam.abs() > 2.6 && !(service && a.abs() < 6. && b.abs() < 6.) {
                    continue;
                }
                let rough = self.stock.tooth(p.x * 0.53, p.y * 0.53);
                let j = seam + 0.35 * rough;
                let nib = (0.5 + (0.31 + rough * 0.14 - j.abs()) * k).clamp(0., 1.);
                let shoulder = ease(1. - (j - 0.93).abs() * 1.25);
                let shade = (1. - j.abs() * 0.52).max(0.);
                let mut pressure = shade * 26. + nib * (69. + 22. * rough);
                if service {
                    let r = ((a.abs() - 3.7).powi(2) + (b.abs() - 3.7).powi(2)).sqrt();
                    pressure += ease((1.13 - r) * 2.5) * 95.;
                }
                let glint = (luma(*px) as f32 * shoulder * 0.088) as i32;
                *px = mix(tint(*px, glint), 0xff090a08, pressure.min(208.) as u32);
            }
        }
    }
    pub(super) fn fittings(&mut self, g: &Game) {
        if g.stage >= 3 {
            self.utilities(g);
        }
        for r in &g.world.rocks {
            if r.fuel || !r.live {
                continue;
            }
            let base = self.pos(r.p);
            if !self.on(base, 83.) || self.hidden(&g.world, r.p, 25.) {
                continue;
            }
            let s = self.scale;
            let top = (base - self.eye) * 0.03
                + v(
                    0.,
                    match r.kind {
                        Fixture::Glass => -26.,
                        Fixture::Bench => -7.,
                        Fixture::Still => -13.,
                        _ => -9.,
                    },
                ) * s;
            let rate = self.detail as f32;
            let w = self.width * self.detail;
            let radius = r.radius * s;
            let mut incident = self.exposure(base);
            for j in 0..12 {
                incident =
                    incident.max(self.exposure(base + V::dir(j as f32 * 0.5236) * (radius + 3.)));
            }
            if incident < 0.009 {
                continue;
            }
            let beam = (incident * 1.26).min(1.);
            let pad = (radius * 1.55 + top.len() + 22.) * s;
            let inv = v(-self.axis.y, -self.axis.x) * (1. / s);
            let dz = top.rot(inv);
            let width = match r.kind {
                Fixture::Glass => 14.4,
                Fixture::Bench => 21.4,
                Fixture::Console => 14.,
                _ => 20.,
            };
            let depth = match r.kind {
                Fixture::Glass => 3.3,
                Fixture::Bench => 13.5,
                Fixture::Console => 12.8,
                _ => 20.,
            };
            let round = if r.kind == Fixture::Still { 20. } else { 2.2 };
            let dist = |p: V| {
                let x = p.x.abs() - width + round;
                let y = p.y.abs() - depth + round;
                x.max(y).min(0.) + (x.max(0.).powi(2) + y.max(0.).powi(2)).sqrt() - round
            };
            let floor = base + top;
            let mut rng = Rng(r.seed);
            let crack = V::dir(rng.f() * 6.28);
            let phase = g.clock * 2.4 + rng.f() * 6.;
            let dial = V::dir(phase);
            for y in ((base.y - pad) * rate) as usize
                ..(((base.y + pad) * rate) as usize).min(self.height * self.detail)
            {
                let mut q = (v(0.5, (y as f32) + 0.5) * (1. / rate) - base).rot(inv);
                let lo = ((base.x - pad) * rate) as usize;
                q += inv * (lo as f32 / rate);
                for x in lo..(((base.x + pad) * rate) as usize).min(w) {
                    let p = q;
                    q += inv * (1. / rate);
                    let under = &mut self.pixels[y * w + x];
                    let st = p - dz;
                    let shadow = p - v(-17., 8.);
                    let rim = dist(shadow).min(dist(p - v(-8., 4.)));
                    let contact = dist(p);
                    let scratch = self.stock.tooth(p.x * 1.43, p.y * 1.43);
                    let hatched = (p.x * 0.31 + p.y * 0.24 + scratch * 0.13).rem_euclid(1.);
                    if rim < 1. || contact < 6. {
                        let occlusion = ease((6. - contact) / 8.);
                        let cast = ease((0.6 - rim + scratch) * 1.3);
                        *under = mix(
                            *under,
                            0xff000000,
                            ((occlusion * 131.).max(cast * if hatched < 0.35 { 164. } else { 73. }))
                                as u32,
                        );
                    }
                    // Project the front and cap of the sealed housing separately.
                    let lid = dist(st);
                    let along = (p.dot(dz) / dz.len2().max(0.01)).clamp(0., 1.);
                    let body = contact.min(lid).min(dist(p - dz * along));
                    if body > 1.5 {
                        continue;
                    }
                    let edge = body + 0.5 * scratch;
                    let metal = 0xffc1c1b3;
                    let bone = 0xfff4f1df;
                    let pen = 0xff1c211f;
                    let graphite = 0xff51534c;
                    let mut c = if lid > 0. {
                        let cycle = (p.x + scratch * 0.35).rem_euclid(11.);
                        if r.kind == Fixture::Glass {
                            let bar = (p.x + 0.43 * p.y + scratch * 0.4).rem_euclid(15.);
                            if lid < 1. || p.x.abs() > 13.2 || edge > -0.88 {
                                pen
                            } else if lid > 12. && lid < 15. {
                                if bar < 7. {
                                    0xffdca73f
                                } else {
                                    pen
                                }
                            } else if bar < 2.4 || (bar > 3.6 && bar < 4.1) {
                                bone
                            } else {
                                mix(*under, 0xff9cb4a6, 115)
                            }
                        } else if lid < 0.94 || edge > -0.86 || cycle < 0.86 {
                            pen
                        } else if lid < 2. || lid > 4. && lid < 5. {
                            metal
                        } else if hatched < 0.32 || st.x > 9. {
                            graphite
                        } else {
                            0xff92968e
                        }
                    } else if lid > -0.83 + scratch * 0.3 {
                        pen
                    } else if lid > -1.42 {
                        bone
                    } else if lid > -2.12 {
                        graphite
                    } else {
                        let a = st.x;
                        let b = st.y;
                        match r.kind {
                            Fixture::Still => {
                                // Pressure vessel with a gasket, a sight glass, impeller,
                                // bolts and two curved slashes of reflected strip light.
                                let radial = st.len() + scratch * 0.17;
                                let bolts = st.rot(V::dir(0.3927));
                                let bolt = bolts
                                    .x
                                    .abs()
                                    .min(bolts.y.abs())
                                    .min((bolts.x.abs() - bolts.y.abs()).abs() * 0.707);
                                let band = (a + b * 0.46).abs();
                                if radial > 14. && radial < 17. && bolt < 1.3 {
                                    if bolt < 0.43 {
                                        bone
                                    } else {
                                        pen
                                    }
                                } else if radial > 14. {
                                    if a < -6. {
                                        bone
                                    } else {
                                        metal
                                    }
                                } else if radial > 12.8 || radial < 3.1 {
                                    pen
                                } else if radial > 11.8 {
                                    0xffedab3a
                                } else if band > 5. && band < 6.1 || (a < -6. && radial > 9.9) {
                                    0xffefffed
                                } else if radial > 10.2 {
                                    0xff33433b
                                } else if st.dot(dial).abs() < 1.6
                                    || st.dot(dial.perp()).abs() < 1.6
                                {
                                    0xffadbda2
                                } else if b > 4. {
                                    0xffb5d0af
                                } else {
                                    0xff6b9786
                                }
                            }
                            Fixture::Bench => {
                                // Reagent bottles in a recessed carrier and a shallow steel tray.
                                let tx = (a + 17.3).rem_euclid(8.5) - 4.25;
                                let ty = (b + 9.).rem_euclid(9.) - 4.5;
                                let rho = (tx * tx + ty * ty).sqrt() + scratch * 0.24;
                                if a < 0. && b.abs() < 9. && a > -17.3 {
                                    if rho > 3.65 {
                                        graphite
                                    } else if rho > 2.9 {
                                        pen
                                    } else if tx < -1.3 {
                                        bone
                                    } else if rho > 2.1 {
                                        metal
                                    } else if b < 0. {
                                        0xffad5330
                                    } else {
                                        0xffdfb24b
                                    }
                                } else if a > 2. && a < 17. && b.abs() < 9. {
                                    if (r.p.x as i32) % 3 == 2 {
                                        if ((b + 0.24 * a).rem_euclid(4.1) < 1.4)
                                            && a > 4.
                                            && a < 14.
                                        {
                                            graphite
                                        } else if a < 3. {
                                            pen
                                        } else {
                                            metal
                                        }
                                    } else if a < 3.2 || b < -7.8 {
                                        pen
                                    } else if (b + 0.32 * a - 2.).abs() < 0.85 && a > 4. && a < 15.
                                    {
                                        graphite
                                    } else if b > 5. {
                                        bone
                                    } else {
                                        metal
                                    }
                                } else {
                                    bone
                                }
                            }
                            Fixture::Glass => {
                                if (a + b).rem_euclid(9.) < 2. {
                                    bone
                                } else {
                                    0xffa0c9be
                                }
                            }
                            _ => {
                                if b < 3. && a.abs() < 9.7 {
                                    if b > 1.8 || b < -9. || a.abs() > 8.8 {
                                        graphite
                                    } else if (b
                                        + 3.5
                                        + (1.72 + 0.5 * dial.y)
                                            * ease(1. - (a - dial.x * 4.).abs() * 0.35))
                                    .abs()
                                        < 0.64
                                    {
                                        0xffcaec99
                                    } else if a + b < -8. {
                                        0xff527369
                                    } else {
                                        pen
                                    }
                                } else if b > 5. && b < 9. && a.abs() < 9. {
                                    if a > 6. {
                                        0xffd2502b
                                    } else if a.rem_euclid(3.) < 2.1 {
                                        graphite
                                    } else {
                                        metal
                                    }
                                } else {
                                    bone
                                }
                            }
                        }
                    };
                    if r.cracked {
                        let u = st.dot(crack);
                        let t = st.dot(crack.perp());
                        let fissure =
                            (u + t.abs() * 0.47 + scratch * 1.13 + (t * 0.63).sin() * 1.3).abs();
                        if fissure < 0.86
                            || (t - u * 0.43 + 3. + scratch * 0.75).abs() < 0.66
                            || st.len2() < 8.
                        {
                            c = pen
                        } else if fissure < 1.58 {
                            c = bone
                        }
                    }
                    let tooth = self.stock.tooth(st.x * 0.3, st.y * 0.3);
                    let reflected = if r.kind == Fixture::Still {
                        let grazing = if lid > 0. {
                            p.x * 0.05
                        } else {
                            st.x * 0.041 + st.y * 0.023
                        };
                        37. * ease((0.28 - (grazing + 0.47).abs()) * 4.2)
                            - 56. * ease((grazing - 0.26) * 2.8)
                    } else if lid > 0. {
                        -32. + 18. * ease((5. - lid) * 0.67)
                    } else {
                        9. - 4. * (st.y * 0.63 + tooth).abs()
                    };
                    let pigment = tint(
                        c,
                        (tooth * 20. + scratch * 18. - st.x * 0.66 + reflected) as i32,
                    );
                    let lux = self.lux[(y / self.detail) * self.width + x / self.detail];
                    let ink = mix(pigment, 0xfff77236, (lux.alarm * 293.).min(125.) as u32);
                    let ink = mix(
                        0xff000000,
                        ink,
                        (256. * (0.23 * beam + 0.77 * beam.sqrt())) as u32,
                    );
                    *under = mix(
                        *under,
                        ink,
                        ((0.5 - edge * rate).clamp(0., 1.) * 256.) as u32,
                    );
                }
            }
            if r.kind == Fixture::Bench {
                let axis = self.axis.perp() * s;
                let n = axis.perp();
                let ink = |c| mix(0xff000000, c, (beam * 256.) as u32);
                // Raised necks and stoppers, with separate shoulders and
                // specular ticks. Empty slots remain recessed in the carrier.
                for j in 0..4 {
                    if ((r.p.x as i32) / 3 + j) % 6 == 0 {
                        continue;
                    }
                    let bottle = floor - axis * (13. - 8.5 * (j % 2) as f32)
                        + n * (4.5 - 9. * (j / 2) as f32);
                    let stop = bottle + top * (0.29 + 0.13 * (j % 2) as f32);
                    let glass = ink(if j > 1 { 0xffac5a30 } else { 0xffbcc5ab });
                    self.volume(bottle, stop, 3.6 * s, 2.6 * s, ink(0xff181b18), 0.38);
                    self.volume(bottle, stop, 2.94 * s, 2.1 * s, glass, 0.4);
                    self.volume(
                        bottle - axis * 1.8,
                        stop - axis * 1.4,
                        0.65 * s,
                        0.2 * s,
                        ink(0xfff7f4e1),
                        0.23,
                    );
                    self.drop(stop, 2.31 * s, ink(0xff1c2220), 0.23);
                    self.drop(
                        stop,
                        1.66 * s,
                        ink(if j == 1 { 0xffac4721 } else { 0xffffedcb }),
                        0.28,
                    );
                }
                if (r.p.x as i32) % 3 != 2 {
                    // A tilted optical tube on an articulated microscope arm.
                    let base = floor + axis * 10. + n * 2.;
                    let knee = base + axis * 4. - n * 5.;
                    let eye = knee - axis * 8. - n * 3.;
                    for (a, b, r0, r1) in [
                        (base, knee, 3.8, 2.6),
                        (knee, eye, 2.55, 3.2),
                        (eye, eye - n * 3., 2.31, 2.1),
                    ] {
                        self.volume(a, b, r0 * s, r1 * s, ink(0xff20231f), 0.27);
                        self.volume(
                            a - axis * 0.41,
                            b - axis * 0.41,
                            (r0 - 0.91) * s,
                            (r1 - 0.9) * s,
                            ink(0xff9e9e8e),
                            0.44,
                        );
                        self.volume(
                            a - axis * 1.3,
                            b - axis * 1.2,
                            0.76 * s,
                            0.38 * s,
                            ink(0xfff9f7de),
                            0.19,
                        );
                    }
                    self.drop(eye - n * 3., 2.37 * s, ink(0xff2c2e27), 0.23);
                    self.drop(eye - n * 3. - axis * 0.71, 0.61 * s, ink(0xfff8f3cd), 0.14);
                }
            }
            if r.kind == Fixture::Still {
                let glint = mix(0xff000000, 0xfffaffeb, (256. * beam) as u32);
                self.volume(
                    floor + v(-6., -6.),
                    floor + v(-2.7, -8.3),
                    0.92 * s,
                    0.38 * s,
                    glint,
                    0.29,
                );
            }
        }
    }
    pub(super) fn remnants(&mut self, g: &Game, air: bool) {
        for f in &g.fragments {
            if (f.z > 0.) != air {
                continue;
            }
            let foot = self.pos(f.p);
            if !self.on(foot, 62.) {
                continue;
            }
            let gain = (self.exposure(foot) * 1.7 + ease(1. - f.age * 1.9) * 0.65).min(1.);
            if gain < 0.045 {
                continue;
            }
            let p = foot + ((foot - self.eye) * 0.002 + v(0., -0.67)) * f.z;
            let u = V::dir(f.yaw).rot(self.axis) * (f.radius * self.scale);
            let n = u.perp() * f.roll.cos();
            let c = mix(0xff000000, f.paint, (gain * 256.) as u32);
            let a = p - u * 0.72;
            let b = p + u * 0.74;
            let t = 0.3 + n.len() * if f.glass { 0.26 } else { 0.44 };
            self.volume(a, b, t + 0.38, t * 0.6, 0xff141411, 0.54);
            self.volume(a + u * 0.08, b - u * 0.13, t * 0.87, t * 0.38, c, 0.39);
            if f.radius > 2.7 {
                self.volume(
                    a - n * 0.22,
                    p - n * 0.26,
                    0.37,
                    0.2,
                    mix(0xff000000, 0xfffffff9, (gain * 254.) as u32),
                    0.16,
                );
            }
        }
    }
}
impl View {
    fn utilities(&mut self, g: &Game) {
        // Flexible conduits sit below the shells. A severed end drops back
        // toward the floor port as the mounting plate breaks free.
        for (id, r) in g.world.rocks.iter().enumerate() {
            if !matches!(r.kind, Fixture::Still | Fixture::Console | Fixture::Bench) {
                continue;
            }
            let c = self.pos(r.p);
            if !self.on(c, 100.) || self.hidden(&g.world, r.p, 42.) {
                continue;
            }
            if r.kind == Fixture::Bench && id % 2 == 0 {
                continue;
            }
            let sign = if r.p.y < 190. { 1. } else { -1. };
            let axis = self.axis.perp() * self.scale * sign;
            let up = self.axis * self.scale;
            let light = self.exposure(c).max(self.exposure(c + axis * 25.)).min(1.);
            if light < 0.04 {
                continue;
            }
            let pigment = |color| mix(0xff000000, color, (light * 302.).min(256.) as u32);
            let port = c + axis * (32. + (id % 3) as f32 * 5.) - up * 14.;
            let edge = pigment(0xff23241f);
            let steel = pigment(0xffa1a69a);
            let rim = pigment(0xfff4f4e5);
            let s = self.scale;
            self.drop(port, 6.7 * s, edge, 0.41);
            self.drop(port, 5.75 * s, steel, 0.29);
            self.drop(port, 4.6 * s, edge, 0.28);
            let hit = r.broken_at;
            let release = if r.live { 0. } else { (g.clock - hit).max(0.) };
            for cable in 0..if r.kind == Fixture::Bench { 1 } else { 2 } {
                let offset = cable as f32;
                let loose = 1. - (-release * 8.).exp();
                let swing = (release * 23.).sin() * (-release * 4.1).exp();
                let a = port + up * (offset * 3. - 1.5);
                let b =
                    c + axis * (4. + loose * 14. + swing * 7.) + up * (offset * 9. - loose * 27.);
                let u = port + axis * (11. + offset * 6.) + up * (25. + offset * 15.);
                let w = c + axis * (29. + swing * 8.) + up * (6. + offset * 18. - loose * 30.);
                let mut prev = a;
                for j in 1..=19 {
                    let t = j as f32 / 19.;
                    let v = 1. - t;
                    let next = a * (v * v * v)
                        + u * (3. * v * v * t)
                        + w * (3. * v * t * t)
                        + b * (t * t * t);
                    let r = if j % 3 == 1 { 1.66 } else { 1.28 } * s;
                    self.volume(prev, next, r, r, edge, 0.27);
                    let brush = if cable == 0 {
                        steel
                    } else {
                        pigment(0xffcb672f)
                    };
                    self.volume(
                        prev + up * 0.36,
                        next + up * 0.36,
                        0.61 * s,
                        0.64 * s,
                        brush,
                        0.19,
                    );
                    prev = next;
                }
                if !r.live {
                    self.drop(b, 2.4 * s, edge, 0.44);
                    self.drop(b, 1.28 * s, rim, 0.18);
                }
            }
        }
    }
}

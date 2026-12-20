//! Gravebloom. A root is tied to a world cell, even as the camera crosses a seam.
//! The calyx and hinged sepals are projected from the same local ground plane.
use crate::{cast, ink::*, range::*};
use std::f32::consts::{PI, TAU};
pub const BOOTS: V = V(0., FEET * 1.34);
const ALERT: f32 = 202.;
const REACH: f32 = 86.;
const DELAY: f32 = 0.46;
const END: f32 = 2.63;
fn ease(a: f32, b: f32, x: f32) -> f32 {
    let u = ((x - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
#[derive(Clone, Copy, Default)]
pub struct Root {
    pub kind: u8,
    pub at: V,
    pub seed: u32,
    pub warning: f32,
    pub resting: bool,
}
#[derive(Default)]
pub struct Patch {
    cell: Option<(i32, i32)>,
    pub roots: Vec<Root>,
}
#[derive(Clone, Copy)]
pub struct Catch {
    pub root: Root,
    pub from: V,
    pub age: f32,
}
impl Patch {
    fn refresh(&mut self, hero: V, t: &crate::book::Ticket) {
        let d = hero - START;
        let cell = ((d.0 / 1710.).round() as i32, (d.1 / 2050.).round() as i32);
        if self.cell == Some(cell) {
            return;
        }
        self.cell = Some(cell);
        self.roots.clear();
        for j in cell.1 - 1..=cell.1 + 1 {
            for i in cell.0 - 1..=cell.0 + 1 {
                // The other side of the cell from its monument. Even the
                // largest plinth leaves a full run-up on every approach.
                let seed = crate::monument::site_seed(i, j, t);
                let sign = if seed % 2 == 0 { -1. } else { 1. };
                let at = if crate::homestead::town(i, j).is_some() || crate::prairie::farmland(i, j) {
                    START + V(1710. * i as f32 + sign * 589., 2050. * j as f32 - 551.)
                } else {
                    START
                        + V(
                            1710. * i as f32 + sign * (172. + rnd(seed + 39) * 82.),
                            2050. * j as f32 + 431. + rnd(seed + 110) * 89.,
                        )
                };
                // A flower and its approach must both fit on the walkable surface.
                // Choose once per cell, independently of the camera and load order.
                let mut at = at;
                let mut sites = Vec::new();
                crate::trail::solids(i, j, false, |v, x, y| sites.push((v, x + 109., y + 166.)));
                for n in 0..28 {
                    if sites
                        .iter()
                        .all(|&(v, x, y)| (v - at).0.abs() > x || (v - at).1.abs() > y)
                    {
                        break;
                    }
                    at = START
                        + V(
                            1710. * i as f32 + sign * (220. + 390. * rnd(seed.wrapping_add(11 * n))),
                            2050. * j as f32 + (rnd(seed.wrapping_add(17 * n + 34)) - 0.5) * 1460.,
                        );
                }
                self.roots.push(Root {
                    kind: (i + 2 * j + ((t.wave - 1) / 10) as i32).rem_euclid(3) as u8,
                    at,
                    seed,
                    ..Root::default()
                })
            }
        }
    }
}
impl Fight {
    pub fn settle_roots(&mut self) {
        if self.below {
            self.patch = Default::default();
            return;
        }
        self.patch.refresh(self.hero, &self.t);
        for r in &mut self.patch.roots {
            r.resting = (self.hero + BOOTS - r.at).len() < ALERT + 20.;
        }
    }
    pub fn check_roots(&mut self) -> bool {
        if self.below {
            return false;
        }
        self.patch.refresh(self.hero, &self.t);
        let feet = self.hero + BOOTS;
        for r in &mut self.patch.roots {
            let v = feet - r.at;
            if v.0.abs() > ALERT + 20. || v.1.abs() > ALERT + 20. || v.len() > ALERT + 20. {
                r.resting = false;
                r.warning = 0.;
                continue;
            }
            if r.resting {
                continue;
            }
            if v.len() > ALERT {
                r.warning = (r.warning - STEP * 3.).max(0.);
                continue;
            }
            if r.warning == 0. {
                self.cues.push(Cue::Rustle)
            }
            r.warning = (r.warning + STEP / DELAY).min(1.);
            if self.horse.mounted && v.len() < REACH && r.warning > 0.25 {
                let at = r.at;
                r.resting = true;
                r.warning = 0.;
                self.unseat(at, 0, true);
                return false;
            }
            if r.warning < 1. || v.len() > REACH || self.safe > 0. {
                continue;
            }
            if self.shield > 0 {
                self.shield -= 1;
                r.resting = true;
                r.warning = 0.;
                self.safe = 1.;
                self.push = v.unit() * 510.;
                self.cues.push(Cue::Block);
                self.fx(Art::Shield, self.hero, ZERO, 0.52);
                break;
            }
            self.caught = Some(Catch {
                root: *r,
                from: self.hero - r.at,
                age: 0.,
            });
            self.run = 0.;
            self.velocity = ZERO;
            self.reload = 0.;
            self.shots.clear();
            self.target = None;
            self.cues.push(Cue::Snare);
            self.shake = 5.;
            return true;
        }
        false
    }
    pub fn swallowed(&mut self) {
        let c = self.caught.as_mut().unwrap();
        let t = c.age + STEP;
        for (beat, cue, k) in [
            (0.54, Cue::Rustle, 1.),
            (0.98, Cue::Snare, 5.),
            (1.62, Cue::Rustle, 1.),
            (2.21, Cue::Gulp, 9.),
        ] {
            if c.age < beat && t >= beat {
                self.cues.push(cue);
                self.shake = k;
            }
        }
        c.age = t;
        self.hero = c.root.at + c.from * (1. - ease(0., 0.61, t)) + V(0., -91.) * ease(0., 0.61, t);
        self.camera = self.camera + (self.hero - self.camera) * (9.7 * STEP);
        if t >= END {
            self.t.hp = 0;
            self.dead = STEP;
            self.last = 10;
            self.cues.push(Cue::Death)
        }
    }
}
pub fn field(p: &mut Pen, f: &Fight, r: Root) {
    let lean = (r.at - f.camera) * 0.00014;
    let mut q = p.at(r.at.0, r.at.1, 1.);
    draw(&mut q, r, lean, f.time, None, f.hero + BOOTS - r.at)
}
// The darkening of the edges and the push-in happen only after contact.
// Rerasterize the flower and rider on top at full resolution for the close shot.
pub fn close(c: &mut violet::Canvas, buf: &mut Vec<u32>, f: &Fight, offset: V, motion: bool) {
    let Some(catch) = f.caught else { return };
    let t = catch.age + f.dead;
    let push = ease(0., 0.92, t);
    let zoom = 1. + push * if motion { 1.87 } else { 0.72 };
    let centre = V(360., 800.);
    let at = centre + (catch.root.at * ZOOM + offset - centre) * zoom;
    let z = zoom * ZOOM;
    buf.clear();
    buf.extend_from_slice(&c.px);
    let mut xs = [0usize; 720];
    for (i, x) in xs.iter_mut().enumerate() {
        *x = (360. + (i as f32 - 360.) / zoom).round() as usize;
    }
    for (j, row) in c.px.chunks_exact_mut(720).enumerate() {
        let y = (800. + (j as f32 - 800.) / zoom).round() as usize;
        let d = (j as f32 - 800.) / 800.;
        let v = d * d;
        for (i, x) in row.iter_mut().enumerate() {
            let u = (i as f32 - 360.) / 435.;
            let a = 1. - push * (0.56 * (u * u + v).powi(2)).min(0.81);
            let pix = buf[y * 720 + xs[i]];
            let level = (a * 256.) as u32;
            *x = 0xff000000
                | ((((pix & 0xff00ff) * level) >> 8) & 0xff00ff)
                | ((((pix & 0xff00) * level) >> 8) & 0xff00);
        }
    }
    let mut frame = Pen::new(c);
    let mut q = frame.at(at.0, at.1, z);
    draw(
        &mut q,
        catch.root,
        (catch.root.at - f.camera) * 0.00014,
        f.time,
        Some(catch),
        ZERO,
    );
}

use crate::graphite::{arc, Model, BONE, FUR, HOLE, P, REED, RIDGE, SOOT, Z};
const VEIN: u32 = 0xff969088;
const IVORY: u32 = 0xffe5e0cf;
fn mix(a: Pt, b: Pt, t: f32) -> Pt {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}
fn spoke(a: f32) -> P {
    P(a.cos(), a.sin(), 0.)
}
// A dry rosette with a large, dark negative space. The leaves are rooted in
// the same dirt as the walking contacts. Their far tips lag behind the stem.
fn rootstock(m: &mut Model, seed: u32, t: f32, wake: f32) {
    let offset = rnd(seed) * TAU;
    for i in 0..19 {
        let key = seed.wrapping_add(i * 301);
        let a = i as f32 * TAU / 19. + offset + rnd(key + 5) * 0.17;
        let f = spoke(a);
        let s = spoke(a + PI * 0.5);
        let base = f * 8. + Z * 6.;
        let bend = (rnd(key + 7) - 0.5) * 45.;
        let ripple = (t * 1.7 + a * 3.).sin() + wake * (11. * t + a).sin();
        let l = 40. + rnd(key + 2) * 42.;
        let curl = if i % 3 == 0 { 21. + wake * 13. } else { 2. };
        let end = f * l + s * bend + Z * (curl + ripple * 1.7);
        let mid = f * (l * 0.59) - s * bend * 0.6 + Z * (3. + rnd(key + 4) * 10. + wake * 3.);
        let thick = 3.6 + rnd(key + 1) * 4.;
        m.brush(
            base,
            mid,
            end,
            thick * 0.85,
            thick,
            0.29,
            if i % 3 == 0 { FUR } else { RIDGE },
        );
        m.brush(
            base + Z * thick,
            mid + Z * (thick * 0.93),
            end,
            0.88,
            0.61,
            0.11,
            REED,
        );
        for j in 0..3 {
            let u = 0.36 + 0.14 * j as f32;
            let b = arc(base, mid, end, u);
            let d = if j % 2 == 0 { 1. } else { -1. };
            m.rod(
                b,
                b + f * (9. + u * 6.) + s * d * 7. + Z * (7. + ripple * 2.),
                1.83,
                0.08,
                FUR,
            )
        }
        if i % 3 != 0 {
            let elbow = end + f * 6. - s * bend * 0.53;
            m.brush(end, elbow, end + f * 13. + s * 3., 0.89, 0.61, 0.16, SOOT)
        }
    }
}
fn draw(p: &mut Pen, r: Root, lean: V, t: f32, caught: Option<Catch>, feet: V) {
    p.cel = 1 + ((t * 12.) as u32 % 3) as u8;
    let age = caught.map_or(-1., |c| c.age);
    let bite = ease(0.85, 1.06, age) - ease(1.05, 1.24, age);
    let gulp = ease(1.83, 2.29, age);
    let shiver = (t * 3.4 + rnd(r.seed) * TAU).sin();
    let wake = if caught.is_some() {
        1.
    } else {
        ease(0., 1., r.warning)
    };
    let gnash = 0.082 * (age * 22.).sin() * ease(1.08, 1.25, age) * (1. - ease(1.72, 1.93, age));
    let open = ((0.20 + shiver * 0.043 + 0.8 * wake + gnash) * (1. - gulp) - 0.28 * bite).max(0.01);
    let bulge =
        ease(0.92, 1.22, age) - ease(1.28, 1.65, age) + ease(2.01, 2.27, age) - ease(2.27, 2.61, age);
    let h = if r.resting {
        21.
    } else {
        44. + shiver * 2. + wake * 17. + bite * 8. - gulp * 13.
    };
    let form = (1. - wake) * (1. - gulp);
    let pitcher = if r.kind == 1 { form } else { 0. };
    let thorn = if r.kind == 2 { form } else { 0. };
    let h = h + pitcher * 42. - thorn * 11.;
    let mut back = Model::new();
    let mut front = Model::new();
    back.lean = lean;
    front.lean = lean;
    rootstock(&mut back, r.seed, t, wake);
    let lip = 11. + open * 34. + 8. * thorn;
    let axis = P((t * 2.7).sin() * 2.1, shiver * 2., h - 6.);
    if r.kind != 0 {
        for i in 0..if r.kind == 1 { 5 } else { 9 } {
            let a = i as f32 * 2.4;
            let side = spoke(a);
            let end = side * (51. + thorn * 32. + 9. * (a + t).cos())
                + Z * (14. + pitcher * (52. + 18. * (t * 2. + a).sin()) + thorn * 21.);
            let mid = side * (78. + thorn * 12.) + Z * 6.;
            back.brush(Z * 7., mid, end, 5.4, 3.3, 0.34, FUR);
            if r.kind == 1 {
                back.brush(
                    end,
                    end + Z * 16.,
                    end - side * 11. + Z * 13.,
                    2.,
                    5.2,
                    0.1,
                    SOOT,
                );
            } else {
                back.rod(
                    end,
                    end + Z * (18. + 13. * (a + t).sin()) - side * 11.,
                    3.,
                    0.1,
                    SOOT,
                );
            }
        }
    }
    let throat = axis.project(lean);
    let mouth = (throat.0, throat.1);
    let base = Z * (15. + bulge * 7.);
    back.ball(base, 19. + bulge * 5., SOOT);
    let rot = rnd(r.seed) * TAU;
    // Alternating sepals and spine-bearing lobes curl outward as the trap
    // wakes. Their inner barbs point down the throat, away from the lip.
    for i in 0..16 {
        let n = r.seed.wrapping_add(i * 57);
        let a = rot + TAU * i as f32 / 16. + 0.054 * rnd(n);
        let f = spoke(a);
        let s = spoke(a + PI * 0.5);
        let pulse = (t * 3.1 + a * 2.).sin() + 0.45 * (t * 7.2 - a * 5.).cos();
        let tall = i % 2 == 0;
        let curl = 0.62 + 0.4 * rnd(n + 7);
        let rim = axis
            + f * (lip + 2.5 + pulse * 1.84 + thorn * 9. * (a * 2.).cos())
            + Z * (pulse * 2.6 + rnd(n + 3) * 4.);
        let belly = f * (lip + 14. + bulge * 13.) + Z * (h * 0.29 + shiver * 2.7) + s * 4.;
        let stem = base + f * 11.;
        let spine = rim + f * (if tall { 8. + open * 12. } else { 4. }) + s * (pulse * 4. + 5.);
        let length = if tall {
            22. + 8. * pulse + thorn * 23. - pitcher * 12.
        } else {
            11. + pulse * 2.
        };
        let tip = spine + f * (12. * open - 8.) + Z * ((length + 11. * (1. - open)) * curl);
        let part = if f.1 > 0. { &mut front } else { &mut back };
        let width = 6.4 + lip * 0.081;
        part.brush(
            stem,
            belly,
            rim,
            10.8 + bulge * 2.,
            14.,
            width,
            if tall { RIDGE } else { SOOT },
        );
        part.brush(
            belly.mix(rim, 0.19),
            spine,
            tip,
            width * 0.73,
            5.2,
            0.15,
            FUR,
        );
        // Rake marks, ribbing and the thin splinters of each outer petal.
        for d in [-1., 1.] {
            let rib = stem + f * 6. + s * (d * 3.);
            part.brush(
                rib,
                belly + f * 14. + s * (d * 3.),
                rim + f * (width - 1.) + s * d * 2.,
                0.95,
                1.98,
                0.44,
                if d > 0. { REED } else { SOOT },
            );
            if tall {
                let prong = arc(belly.mix(rim, 0.19), spine, tip, 0.52);
                part.rod(prong, tip + s * d * 4. - Z * 6. + f * 6., 1.93, 0.15, SOOT)
            }
        }
    }
    // Recess the throat behind the ring. A single core avoids stacking sixteen half-width caps.
    back.ball(axis - Z * 4., lip * 0.51, HOLE);
    for j in 0..16 {
        let a = rot + TAU * j as f32 / 16.;
        let inside = axis - Z * 4.;
        back.rod(
            inside + spoke(a) * lip * 0.85,
            inside + spoke(a + TAU / 16.) * lip * 0.85,
            lip * 0.24,
            lip * 0.24,
            HOLE,
        );
        if j % 2 == 0 {
            back.rod(
                inside + spoke(a) * lip * 0.4,
                inside + spoke(a) * lip * 0.63,
                lip * 0.2,
                lip * 0.255,
                HOLE,
            );
        }
    }
    for i in 0..31 {
        let n = r.seed.wrapping_add(i * 359);
        if rnd(n + 29) < 0.1 {
            continue;
        }
        let a = rot + TAU * (i as f32 + rnd(n) * 0.39) / 31.;
        let f = spoke(a);
        let side = spoke(a + PI * 0.5);
        let v = (t * 3.1 + a * 2.).sin() + 0.45 * (t * 7.2 - a * 5.).cos();
        let rr = lip - 2.8 + v * 1.7;
        let crown = axis + f * rr + Z * (6.1 + v * 2.6);
        let size = (4. + rnd(n + 8) * 10.) * (0.41 + open * 0.76);
        let tooth = crown - f * size + Z * (size * (if f.1 > 0. { 0.63 } else { -0.37 }));
        let socket = crown - f * 1.6 + Z;
        let part = if f.1 > 0. { &mut front } else { &mut back };
        part.rod(crown + f * 3., socket, 2.7, 1.82, SOOT);
        part.brush(
            socket,
            socket + Z * 4. - f * size * 0.46,
            tooth + side * 2.,
            1.33 + rnd(n + 7) * 0.91,
            1.18,
            0.13,
            BONE,
        );
    }
    if caught.is_none() && wake > 0.001 {
        let toward = feet.unit();
        for d in [-1., 1.] {
            let k = toward.normal() * d;
            let hand =
                P::ground((toward * (52. + wake * 32.) + k * 14.) * wake) + Z * (14. + wake * 4.);
            let elbow =
                P::ground((toward * 66. + k * (34. + (t * 13.).sin() * 7.)) * wake) + Z * (h + 6.);
            let tendril = if toward.1 > 0. { &mut front } else { &mut back };
            tendril.brush(base, elbow, hand, 3.9, 2.65, 1.53, FUR);
            for j in 0..3 {
                let tip = hand + P::ground(toward) * (8. + j as f32 * 3.);
                tendril.brush(
                    hand,
                    tip + P::ground(k) * (j as f32 * 5. - 5.),
                    tip - Z * 8.,
                    1.4,
                    1.,
                    0.2,
                    SOOT,
                )
            }
        }
    }
    back.shadow(p, r.seed, 0.);
    front.shadow(p, r.seed, 0.);
    back.draw(p, r.seed, t, false, 0.);
    if let Some(c) = caught {
        captive(p, c, mouth)
    }
    front.draw(p, r.seed, t, false, 0.);
}
pub fn specimen(p: &mut Pen, t: f32) {
    let root = Root {
        seed: 817,
        warning: 0.5 - 0.5 * (t * 2.4).cos(),
        ..Root::default()
    };
    draw(p, root, ZERO, t, None, V(27., -130.))
}

// Carry the rider by the waist. The head, wrists, knees and ankles continue
// their own arcs through inversion. The rim is a foreground occluder, so each
// joint passes behind the teeth at a different time, including the last boot.
fn captive(p: &mut Pen, c: Catch, mouth: Pt) {
    let t = c.age;
    if t > 2.25 {
        return;
    }
    let side = if c.from.0 > 0. { -1. } else { 1. };
    let a = ease(0.06, 0.69, t);
    let reach = ease(0., 0.23, t);
    let flip = ease(0.15, 0.71, t);
    let snap = ease(0.73, 1.14, t);
    let settle = ease(1.14, 1.25, t);
    let drop = ease(1.25, 1.81, t);
    let last = ease(1.74, 2.23, t);
    let beat = t * 18.3 + 0.46 * (t * 7.).sin();
    let yank = (t * 13.).sin() * (1. - last);
    let rattle = 4.3 * yank;
    let start = c.from + V(0., 16.);
    let hip = start * (1. - a)
        + V(mouth.0 + rattle, mouth.1 - 105.) * a
        + V(
            -side * (a * PI).sin() * 20.,
            -59. * (a * PI).sin() + 79. * snap - 4. * settle + 5. * drop + 100. * last,
        );
    let angle = side * (PI * flip + reach * (0.13 * yank - 0.25 * (1. - a)));
    let old = p.c.clip();
    if t > 0.60 {
        let mut window = old;
        window.y1 = window.y1.min(
            p.pt(mouth.0, mouth.1 + 13. - 15. * ease(0.88, 1.28, t))
                .1
                .round() as i32,
        );
        p.c.set_clip(window)
    }
    let loop_at = mix(mouth, (hip.0, hip.1), reach);
    let bow = (loop_at.0 + side * (53. + yank * 9.), loop_at.1 - 19.);
    p.quad(mouth, bow, loop_at, 5., K);
    for j in 1..9 {
        let u = j as f32 * 0.1;
        let point = |v| mix(mix(mouth, bow, v), mix(bow, loop_at, v), v);
        let b = point(u);
        p.poly(
            &[
                point(u - 0.06),
                point(u + 0.05),
                (b.0 + side * 7., b.1 - 7.),
            ],
            K,
            0.,
            K,
        )
    }
    p.quad(mouth, (bow.0 + 1., bow.1), loop_at, 0.96, VEIN);
    let mut q = p.pose(hip.0, hip.1, side * 1.34, 1.34, angle);
    let shoulder = (2. * yank, -28.);
    let neck = (3. * yank, -42.);
    q.quad((0., 0.), (-2. * yank, -17.), neck, 2.64, K);
    for d in [-1., 1.] {
        let wave = d * beat.sin();
        let out = 0.55 + 0.5 * d * (beat + 0.4).cos();
        let curl = 0.5 + 0.5 * (beat + 1.2 * d).sin();
        let elbow = (d * (17. + 3. * wave), -20. + out * 7.);
        let hand = (d * (24. + 6. * wave), -34. + 24. * out);
        q.line(shoulder, elbow, 2.45, K);
        q.line(elbow, hand, 2.4, K);
        // The legs pedal in opposition. Both segments keep their lengths.
        let knee_angle = d * (0.27 + 0.85 * out + 0.07 * yank);
        let knee = (knee_angle.sin() * 21., knee_angle.cos() * 21.);
        let toe_angle = knee_angle - d * (0.43 + 1.34 * curl);
        let toe = (
            knee.0 + toe_angle.sin() * 23.,
            knee.1 + toe_angle.cos() * 23.,
        );
        // A dry glint on the side facing the open rim keeps black legs
        // distinct during their last beats against the black throat.
        if t > 0.86 {
            let edge = |a: Pt| (a.0 + 1.09 * d, a.1);
            q.line(edge((0., 0.)), edge(knee), 1.78, IVORY);
            q.line(edge(knee), edge(toe), 1.73, IVORY)
        }
        q.line((0., 0.), knee, 2.75, K);
        q.line(knee, toe, 2.58, K);
        q.l(toe.0, toe.1, toe.0 + 4. * d, toe.1 + 1.2, 2.74, K);
        if t > 0.26 && out > 0.72 {
            let x = toe.0 + 4. * d;
            q.quad(
                (x, toe.1 + 3.),
                (x + 9. * d, toe.1),
                (x + 10. * d, toe.1 - 10.),
                1.17,
                K,
            );
            q.l(x + 12. * d, toe.1 - 3., x + 14. * d, toe.1 - 9., 0.88, K);
        }
    }
    if t < 1.57 {
        let mut h = q.pose(neck.0, neck.1, 1., 1., yank * 0.19);
        cast::head(&mut h, 0, false, true, yank);
    }
    if reach > 0.6 {
        q.oval(0., -4., 8.4, 3., 0, 2.7, K);
        q.oval(0., -0.1, 6., 2., 0, 2.5, K);
    }
    p.c.set_clip(old)
}

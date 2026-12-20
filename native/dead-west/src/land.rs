//! Sparse grass and cold watercolour paper. Only world data goes into the
//! cached patches. Crossing a patch boundary cannot change a mark or a blade.
use crate::{ink::*, range::*};
use violet::Canvas;
pub const PAPER: [u32; 8] = [
    0xffaaa9ac, 0xffa8a8ab, 0xffa1a1a3, 0xffababaf, 0xffa5a5a8, 0xffa2a2a6, 0xffaeadaf, 0xffa8a8aa,
];
const T: i32 = 384;
pub fn field(seed: u32, wave: u32) -> usize {
    // The step is coprime to eight. Every ride visits all eight sheets.
    ((seed & 7).wrapping_add((wave - 1).wrapping_mul(1 + 2 * ((seed >> 11) & 3))) & 7) as usize
}
fn key(x: i32, y: i32, seed: u32) -> u32 {
    noise((x as u32).wrapping_mul(73856093) ^ (y as u32).wrapping_mul(19349663) ^ seed) & 0xffffff
}
pub(crate) fn value(x: f32, y: f32, seed: u32) -> f32 {
    let u = x.floor() as i32;
    let v = y.floor() as i32;
    let fx = x - u as f32;
    let fy = y - v as f32;
    let a = fx * fx * (3. - 2. * fx);
    let b = fy * fy * (3. - 2. * fy);
    let n = |i, j| (key(u + i, v + j, seed) & 65535) as f32 / 65535. - 0.5;
    (n(0, 0) * (1. - a) + n(1, 0) * a) * (1. - b) + (n(0, 1) * (1. - a) + n(1, 1) * a) * b
}
pub fn tint(c: u32, d: i32) -> u32 {
    let ch = |s: u32| ((((c >> s) & 255) as i32 + d).clamp(0, 255) as u32) << s;
    0xff000000 | ch(16) | ch(8) | ch(0)
}
const SIDE: usize = (T / 8 + 1) as usize;
fn tone(c: &mut Canvas, k: usize, ox: i32, oy: i32, seed: u32) {
    let mut height = [0f32; SIDE * SIDE];
    for y in 0..SIDE {
        for x in 0..SIDE {
            let a = (ox + x as i32 * 8) as f32;
            let b = (oy + y as i32 * 8) as f32;
            let h = value(a / 445., b / 399., seed) * 1.17
                + value(a / 314., b / 85., seed ^ 532) * 0.41
                + value(a / 55., b / 38., seed ^ 85) * 0.12;
            height[y * SIDE + x] = h
        }
    }
    let pal = PAPER[k];
    let mut lut = [0u32; 256];
    for (i, v) in lut.iter_mut().enumerate() {
        *v = tint(pal, i as i32 - 128)
    }
    for (y, line) in c.px.chunks_exact_mut(T as usize).enumerate() {
        let j = y / 8 * SIDE;
        let v = (y % 8) as f32 * 0.125;
        let mut salt = key(ox, oy + y as i32, seed);
        for (i, span) in line.chunks_exact_mut(8).enumerate() {
            let a = height[j + i] * (1. - v) + height[j + SIDE + i] * v;
            let b = height[j + i + 1] * (1. - v) + height[j + SIDE + i + 1] * v;
            for (x, pix) in span.iter_mut().enumerate() {
                salt = salt.wrapping_mul(1664525).wrapping_add(1013904223);
                let grain = (salt >> 24) as i32 + ((salt >> 9) & 255) as i32 - 255;
                let f = a + (b - a) * x as f32 * 0.125;
                let d = 128 + (f * 29.) as i32 + grain / 8;
                *pix = lut[d.clamp(0, 255) as usize]
            }
        }
    }
}
#[derive(Default)]
pub struct Atlas {
    under: Vec<u32>,
    night_paper: Wash,
    cells: Vec<((i32, i32), Canvas)>,
    theme: Option<(usize, u32)>,
}
impl Atlas {
    pub fn paint(&mut self, c: &mut Canvas, f: &Fight, motion: bool) {
        let offset = crate::dirt::offset(f, motion);
        let seed = f.t.seed ^ ((f.t.wave - 1) / 10 + 1).wrapping_mul(31337);
        self.blit(c, f.ground, seed, -offset.0 as i32, -offset.1 as i32);
        let mut frame = Pen::new(c);
        let mut field = frame.at(offset.0, offset.1, ZOOM);
        if f.below {
            crate::basin::mine(&mut field, f);
        } else {
            crate::basin::surface(&mut field, f);
            crate::prairie::rail(&mut field, f);
            wind(&mut field, f);
            crate::homestead::fields(&mut field, f);
        }
        let stones = if f.below {
            Vec::new()
        } else {
            crate::monument::prepare(&mut field, f, motion)
        };
        let night = f.dark();
        if night > 0. {
            if !f.below {
                // Include permanent buildings in both paper passes. Their own
                // hatching must never print through the roof in the dark.
                for (id, a) in crate::prairie::RANCH.iter().enumerate() {
                    if a.on_screen(f.camera, 735.) {
                        crate::homestead::pump(&mut field, f, id);
                        crate::homestead::cabin(&mut field, f, id)
                    }
                }
                for site in &stones {
                    site.surface(&mut field)
                }
                crate::homestead::visible(f.camera, |lot| {
                    crate::homestead::building(&mut field, f, lot)
                });
            }
            self.under.clear();
            self.under.extend_from_slice(&c.px)
        }
        crate::action::compose(&mut Pen::new(c), f, motion, &stones);
        if night > 0. {
            veil_cached(c, &self.under, f, offset, &mut self.night_paper)
        }
        crate::plant::close(c, &mut self.under, f, offset, motion);
    }
    pub fn blit(&mut self, c: &mut Canvas, k: usize, seed: u32, x: i32, y: i32) {
        if self.theme != Some((k, seed)) {
            self.cells.clear();
            self.theme = Some((k, seed))
        }
        let a = x.div_euclid(T);
        let b = y.div_euclid(T);
        let dx = (x + 719).div_euclid(T);
        let dy = (y + 1599).div_euclid(T);
        self.cells
            .retain(|((u, v), _)| *u >= a && *v >= b && *u <= dx && *v <= dy);
        for j in b..=dy {
            for i in a..=dx {
                let id = (i, j);
                let slot = if let Some(n) = self.cells.iter().position(|(loc, _)| *loc == id) {
                    n
                } else {
                    let mut tile = Canvas::new(T as _, T as _);
                    tone(&mut tile, k, i * T, j * T, seed);
                    let mut q = Pen::new(&mut tile);
                    let mut p = q.at((-i * T) as f32, (-j * T) as f32, 1.);
                    relief(&mut p, k, i * T, j * T, seed);
                    self.cells.push((id, tile));
                    self.cells.len() - 1
                };
                let tile = &self.cells[slot].1;
                let left = i * T - x;
                let top = j * T - y;
                let u = left.max(0);
                let w = ((left + T).min(720) - u) as usize;
                for v in top.max(0)..(top + T).min(1600) {
                    let start = (v * 720 + u) as usize;
                    let off = ((v - top) * T + u - left) as usize;
                    c.px[start..start + w].copy_from_slice(&tile.px[off..off + w])
                }
            }
        }
    }
}
fn relief(p: &mut Pen, k: usize, ox: i32, oy: i32, seed: u32) {
    let base = PAPER[k];
    // Rows of interrupted graphite hatching, painted in loose tapering drifts.
    for j in (oy - 147).div_euclid(203)..=(oy + T + 147).div_euclid(203) {
        for i in (ox - 200).div_euclid(260)..=(ox + T + 200).div_euclid(260) {
            let n = key(i, j, seed);
            if n % 4 == 0 {
                continue;
            }
            let x = (i * 260) as f32 + rnd(n) * 203.;
            let y = (j * 203) as f32 + rnd(n + 1) * 174.;
            let w = 83. + rnd(n + 3) * 134.;
            let theta = (rnd(n + 4) - 0.52) * 0.48;
            let v = 3. + rnd(n + 12) * 19.;
            let col = tint(base, -(43 + (rnd(n + 22) * 51.) as i32));
            let mut q = p.pose(x, y, 1., 1., theta);
            for b in 0..(v * w / 29.) as u32 {
                let h = n + 15 + b * 7;
                let u = rnd(h) * 2. - 1.;
                let l = 1. - u.abs() * 0.76;
                let x = w * u * 0.62;
                let y = v * (rnd(h + 1) * 2. - 1.) * l + 3.3 * (x / 24.).sin();
                let size = 3.1 + (5. + rnd(h + 2) * 21.) * l;
                let tilt = (rnd(h + 3) * 0.74 + 0.05) * size;
                let c = if b % 4 == 0 { tint(base, -26) } else { col };
                q.poly(
                    &[(x - 1.32, y), (x + tilt, y - size), (x + 1.04, y - 1.)],
                    c,
                    0.,
                    0,
                );
                if b % 9 == 0 {
                    q.l(x - 4., y + 2., x - 7., y - size * 0.51, 1.24, col)
                }
            }
        }
    }
    for j in (oy - 50).div_euclid(110)..=(oy + T + 50).div_euclid(110) {
        for i in (ox - 50).div_euclid(110)..=(ox + T + 50).div_euclid(110) {
            let n = key(i, j, seed ^ 551);
            let x = (i * 110) as f32 + rnd(n) * 105.;
            let y = (j * 110) as f32 + rnd(n + 2) * 106.;
            for b in 0..n % 5 {
                let dx = x + 31. * rnd(n + b * 8);
                let dy = y - 16. * rnd(n + b * 8 + 3);
                p.l(
                    dx,
                    dy,
                    dx + rnd(n + b + 4) * 6.,
                    dy - 1.42,
                    0.89 + rnd(n + b + 35),
                    tint(base, -68),
                )
            }
        }
    }
}
pub fn wind(p: &mut Pen, f: &Fight) {
    let a = (f.camera.0 / 205.).floor() as i32;
    let b = (f.camera.1 / 205.).floor() as i32;
    for j in b - 6..=b + 6 {
        for i in a - 4..=a + 4 {
            let n = key(i, j, f.t.seed ^ 150);
            if n % 7 == 1 {
                continue;
            }
            let root = V(
                i as f32 * 205. + rnd(n) * 178.,
                j as f32 * 205. + rnd(n + 71) * 172.,
            );
            if !root.on_screen(f.camera, 78.) {
                continue;
            }
            let v = root - f.hero - crate::plant::BOOTS;
            let bend = (1. - v.len() / 89.).max(0.) * v.0.signum();
            let phase = f.time * 2.45 - root.0 * 0.015 + root.1 * 0.006;
            let gust = phase.sin() * 0.53 + (phase * 1.73 - 1.2).sin() * 0.18 + 0.17;
            let scale = 0.55 + 0.66 * rnd(n + 41);
            let count = 8 + n % 12;
            for k in 0..count {
                let h = n + 27 * k;
                let off = rnd(h + 21) - 0.5;
                let x = root.0 + off * 78. * scale;
                let y = root.1 - off * 9. + 6. * rnd(h + 43);
                let height = (16. + rnd(h + 27) * 26.) * scale * (1. - off.abs() * 0.77);
                let lean = gust + 0.71 * off + 0.13 * (phase * 2.3 + k as f32 * 0.66).sin() + bend;
                let tip = (x + lean * height, y - height * (1. - lean.abs() * 0.18));
                let center = (x + lean * height * 0.16, y - height * 0.57);
                let c = tint(PAPER[f.ground], -(36 + (h % 73) as i32));
                p.quad((x, y), center, tip, 1.42, c);
                if k % 3 == 0 {
                    p.quad((x - 1., y), center, (tip.0 + 1., tip.1 + 3.), 1.15, c);
                    p.l(tip.0, tip.1, tip.0 + lean * 4.4, tip.1 - 2.8, 2.3, c)
                }
            }
        }
    }
}

// An ink wash sampled on the terrain. Each cell includes the cast of nearby
// solid objects, reflected porch light and local paper tooth. The ground
// receives the light first. Figures use their own ink density at the edge.
use crate::graphite::smooth;
const NX: usize = 91;
const NY: usize = 201;
#[derive(Default)]
struct Wash {
    light: Vec<i32>,
    key: Option<[u32; 10]>,
}
pub fn cast_axis(f: &Fight, at: V) -> V {
    let delta = at - f.hero - V(0., 48.);
    let mut dir = delta * (1. / (delta.len() + 63.));
    for house in crate::prairie::RANCH {
        let v = at - house - V(0., 42.);
        let k = 0.64 * (1. - smooth(40., 272., v.len()));
        dir = dir * (1. - k) + v.unit() * k;
    }
    V(dir.0, dir.1 * 0.72) * 0.97
}
struct Cast {
    a: V,
    n: V,
    r: f32,
    length: f32,
}
fn fill_light(w: &mut Wash, f: &Fight, o: V) {
    let dusk = f.dark();
    let dread = f.dread();
    let r = f.light_radius() * (1. + 1.58 * (1. - dusk));
    let source = f.hero + V(0., 19.);
    // The camera settles at rest. Retain the occluded field between shots.
    let key = [
        o.0.to_bits(),
        o.1.to_bits(),
        r.to_bits(),
        dread.to_bits(),
        source.0.to_bits(),
        source.1.to_bits(),
        f.aim.0.to_bits(),
        f.aim.1.to_bits(),
        f.flash_age.min(0.22).to_bits(),
        f.t.seed ^ ((f.t.wave - 1) / 10 + 1),
    ];
    if w.key == Some(key) {
        return;
    }
    w.key = Some(key);
    let mut casts = Vec::with_capacity(11);
    f.terrain.screens(|a, radius, h| {
        let delta = a - source;
        let d = delta.len();
        if d < radius * 0.45 || d > r + radius + 130. {
            return;
        }
        casts.push(Cast {
            a,
            n: V(1., -0.41).unit(),
            r: radius,
            length: h * 0.79,
        });
    });
    let flash = 1.
        - smooth(
            0.01,
            [0.086, 0.136, 0.215][f.print.hold as usize],
            f.flash_age,
        );
    let mut lamps = vec![];
    crate::homestead::visible(f.camera, |lot| {
        if lot.kind != 2 {
            lamps.push(lot.at + V(0., 14.))
        }
    });
    let hot = f.hero + f.aim * 111.;
    let mut gates = [ZERO; 6];
    let mut count = 0;
    for gate in crate::prairie::RANCH {
        if gate.on_screen(f.camera, 355.) {
            gates[count] = gate;
            count += 1;
        }
    }
    w.light.resize(NX * NY, 0);
    for j in 0..NY {
        for i in 0..NX {
            let v = (V((8 * i) as f32, (8 * j) as f32) - o) * (1. / ZOOM);
            let d = v - source;
            let x = d.0 / r;
            let y = d.1 / r;
            let (rag, dist, mut light) = brush(v,x,y);
            // Diluted ink laid back into wet paper. The contour follows
            // fixed grass and grain instead of a geometrically perfect iris.
            if dread > 0. {
                let lip = dist + rag * 0.75 + 0.013 * value(v.0 / 55., v.1 / 15., 216);
                let pool = 0.58 * (1. - smooth(0.77, 1.04, lip))
                    + 0.23 * (1. - smooth(0.86, 0.944, lip + rag * 0.66))
                    + 0.19 * (1. - smooth(0.28, 1.19, dist));
                // Let the original dry-brush contour show through the tighter falloff.
                light += (pool - light) * dread * 0.49;
            }
            if light > 0.03 {
                let mut blocked = 0f32;
                for s in &casts {
                    let dx = v - s.a;
                    let forward = dx.0 * s.n.0 + dx.1 * s.n.1;
                    if forward < -17. || forward > s.length + 30. {
                        continue;
                    }
                    let width = s.r * (1. + 0.0021 * forward);
                    let across = (dx.0 * s.n.1 - dx.1 * s.n.0).abs();
                    let spread = 6. + 0.073 * forward;
                    let shade = (1. - smooth(width - spread, width + spread, across + rag * 130.))
                        * smooth(-16., 17., forward)
                        * (1. - smooth(0.43 * s.length, s.length + 29., forward));
                    blocked = blocked.max(shade);
                }
                light *= 1. - 0.64 * blocked;
            }
            for &at in &lamps {
                let delta = v - at;
                if delta.0.abs() < 192. && delta.1.abs() < 212. {
                    let val = V(delta.0, delta.1 * 0.85).len();
                    light = light
                        .max((1. - 0.87 * dread) * 0.62 * (1. - smooth(21., 157., val + rag * 291.)));
                }
            }
            for &gate in &gates[..count] {
                let v = v - gate;
                if v.0.abs() > 263. || v.1.abs() > 293. {
                    continue;
                }
                let a = V(v.0, (v.1 - 57.) * 0.79).len();
                let porch = (1. - smooth(33., 185., a + rag * 400.)) * 0.69;
                light = light.max(porch * (1. - 0.76 * dread));
            }
            if flash > 0. {
                let near = 1. - smooth(9., 177., (v - hot).len());
                light += flash * near * (1.18 - light * 0.86);
            }
            w.light[j * NX + i] = (light.clamp(0., 1.35) * 256.) as i32;
        }
    }
}
#[cfg(test)]
pub fn veil(c: &mut Canvas, under: &[u32], f: &Fight, offset: V) {
    veil_cached(c, under, f, offset, &mut Wash::default())
}
fn veil_cached(c: &mut Canvas, under: &[u32], f: &Fight, o: V, w: &mut Wash) {
    fill_light(w, f, o);
    let a = (f.dark() * 256.) as i32;
    let dread = (256. * f.dread()) as i32;
    let mut row = [0i32; NX];
    // Quantize tone curves once per frame. Interpolate only the paper light
    // per pixel. The tables retain exactly the original integer ink curves.
    let mut grade = [(0i32, 0i32, 0i32); 256];
    for (i, entry) in grade.iter_mut().enumerate() {
        let n = i as i32;
        let paper = if n < 101 {
            n * 36 / 101
        } else {
            42 + (n - 161) * 3 / 5
        };
        let wash = match n {
            0..=83 => n * 108 / 100,
            84..=184 => 190 + (n - 165) * 6 / 5,
            185..=251 => 213 + (n - 184) / 4,
            _ => 255,
        };
        let pale = match n {
            0..=81 => n * 7 / 8,
            82..=163 => n * 14 / 10 + 9,
            164..=251 => 237 + (n - 163) / 10,
            _ => 255,
        };
        *entry = (paper, wash, pale);
    }
    for y in 0..1600 {
        let k = (y >> 3) * NX;
        let v = (y & 7) as i32;
        for i in 0..NX {
            row[i] = w.light[k + i] * (8 - v) + w.light[k + i + NX] * v;
        }
        for (i, slab) in c.px[y * 720..(y + 1) * 720].chunks_exact_mut(8).enumerate() {
            let mut u = row[i] * 8;
            let step = row[i + 1] - row[i];
            let back = &under[y * 720 + i * 8..y * 720 + i * 8 + 8];
            // Fully dark outside Nightmare. Skip all work on the actor layer.
            if dread == 256 && a == 256 && u == 0 && step == 0 && f.print.dye == 0 {
                for (dst, &src) in slab.iter_mut().zip(back) {
                    let g = ((src >> 8) & 255) as i32;
                    let charcoal = (3 + ((g - 120) >> 4) + (((g & 15) - 7) >> 2)).clamp(2, 12) as u32;
                    *dst = 0xff000003 + charcoal * 0x010101;
                }
                continue;
            }
            for (px, &bg) in slab.iter_mut().zip(back) {
                let g = ((bg >> 8) & 255) as i32;
                let live = ((*px >> 8) & 255) as i32;
                // A warm carbon edge breaks along the paper tooth. It
                // leaves the black shape legible beyond the lit field.
                let raw = u >> 6;
                u += step;
                let tooth = (g & 15) - 7;
                let light = if raw > 23 && raw < 223 {
                    raw + tooth * 3
                } else {
                    raw
                };
                if (f.print.dye != 0 && crate::pulse::pigment(*px))
                    || (crate::carmine::red(f.marker) && crate::carmine::wash(*px))
                {
                    // Preserve spot colour under the same paper-light field as the ground.
                    let v = (256 - a + (a * light.clamp(0, 256) >> 8)).clamp(0, 256) as u32;
                    *px = 0xff000000
                        | (((*px & 0xff00ff) * v >> 8) & 0xff00ff)
                        | (((*px & 0xff00) * v >> 8) & 0xff00);
                    continue;
                }
                let wash = grade[live as usize];
                let ink = if dread == 0 {
                    0
                } else {
                    let base = (3 + ((g - 120) >> 4) + (tooth >> 2)).clamp(2, 12);
                    base + ((wash.2 - base) * light.clamp(0, 256) >> 8)
                };
                let tone = if dread == 256 {
                    ink
                } else {
                    let dark = (grade[g as usize].0 - (g - live).clamp(-60, 235) * 39 / 235).max(4);
                    let v = dark + ((wash.1 - dark) * light.min(256) >> 8);
                    if dread == 0 {
                        v
                    } else {
                        v + ((ink - v) * dread >> 8)
                    }
                };
                let silver = if a == 256 {
                    tone
                } else {
                    live + ((tone - live) * a >> 8)
                }
                .clamp(0, 255) as u32;
                *px = 0xff000000 + silver * 0x010101 + (255 - silver).min(3)
            }
        }
    }
}

// Shared Outlands dry brush for both the full field and the web light map.
pub fn brush(v:V,x:f32,y:f32)->(f32,f32,f32){
    // The low edge is wider than the top. Three different brush
    // scales are tied to field coordinates, not the viewport.
    let rag = value(v.0 / 228., v.1 / 178., 17) * 0.070
        + value(v.0 / 93., v.1 / 38., 75) * 0.029
        + value(v.0 / 34., v.1 / 21., 819) * 0.017;
    let dist = (x * x * (0.605 - 0.066 * y.clamp(-1., 1.)) + y * y * 0.739).sqrt() + rag;
    let mut light = 0.12 * (1. - smooth(0.24, 1.45, dist))
        + 0.17 * (1. - smooth(0.78, 1.24, dist))
        + 0.34 * (1. - smooth(0.895, 0.964, dist))
        + 0.11 * (1. - smooth(0.911, 0.934, dist + rag * 0.8))
        + 0.26 * (1. - smooth(0.965, 1.078, dist + rag * 0.64));
    // Overlapping, dry ends of two passes of the brush. Only
    // the exposed crescent picks up this second dark line.
    if (0.78..1.16).contains(&dist) {
        let wash = value(v.0 / 171., v.1 / 62., 917);
        let edge = (dist + rag * 0.28 + wash * 0.076 - 0.945).abs();
        light -= 0.15 * (1. - smooth(0., 0.023, edge)) * smooth(-0.29, 0.13, wash);
        light += 0.045 * value(v.0 / 51., v.1 / 12., 723);
    }
    (rag,dist,light)
}

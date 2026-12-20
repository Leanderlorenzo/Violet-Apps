use crate::{game::*, material::*, math::*, world::*};
const MAX_HEIGHT: usize = 960;
#[path = "hazard.rs"]
mod hazard;
#[path = "snow.rs"]
mod snow;
use self::snow::Snow;
const BLACK: u32 = 0x00000000;
pub struct View {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
    pub cloud: Vec<f32>,
    pub stock: Stock,
    pub lux: Vec<crate::light::Lux>,
    pub(crate) visibility: Vec<u16>,
    pub scale: f32,
    pub pivot: V,
    pub axis: V,
    pub trans: V,
    pub eye: V,
    pub density: usize,
    detail: usize,
    stains: Vec<(usize, usize)>,
    pooling: Option<u8>,
    freshness: Vec<u8>,
    lit_details: bool,
    field: Vec<u32>,
    pub(crate) spans: Vec<(usize, usize)>,
    pub figure: crate::figure::Figure,
    winter: Snow,
    stations: Vec<hazard::Station>,
    equipped: Option<u8>,
    pub cream: u32,
    pub red: u32,
}
impl View {
    pub fn new(height: usize) -> Self {
        let height = height.clamp(400, MAX_HEIGHT);
        Self {
            width: W,
            height,
            pixels: vec![0; W * height],
            cloud: Vec::new(),
            stock: Stock::new(),
            lux: vec![],
            visibility: vec![],
            scale: 1.,
            pivot: O,
            axis: v(1., 0.),
            trans: O,
            eye: O,
            density: 1,
            detail: 1,
            stains: vec![],
            pooling: None,
            freshness: vec![],
            lit_details: false,
            field: vec![],
            spans: vec![],
            figure: Default::default(),
            winter: Snow::default(),
            stations: vec![],
            equipped: None,
            cream: 0xffdbe4ee,
            red: BLOOD,
        }
    }
    pub fn pos(&self, p: V) -> V {
        (p - self.pivot).rot(self.axis) * self.scale + self.trans
    }
    pub fn on(&self, p: V, r: f32) -> bool {
        p.x >= -r && p.x < self.width as f32 + r && p.y >= -r && p.y < self.height as f32 + r
    }
    // Cull only complete convex occlusions. The last wall pass still clips
    // partially visible shoulders, lights and debris at the exact boundary.
    fn hidden(&self, w: &World, pos: V, extent: f32) -> bool {
        let eye = self.pivot
            + (self.eye - self.trans).rot(v(self.axis.x, -self.axis.y)) * (1. / self.scale);
        let d = pos - eye;
        if d.len2() < extent * extent * 2. {
            return false;
        }
        let r = v(extent, extent);
        let corners = [d + r, d - r, d + r.perp(), d - r.perp()];
        w.walls.iter().any(|wall| {
            wall.ray(eye, d, 1.) < 0.74 && corners.iter().all(|&v| wall.ray(eye, v, 1.) < 0.74)
        })
    }
    pub fn draw(&mut self, g: &Game) {
        self.density = self.density.clamp(1, 4);
        if self.detail > 1 {
            std::mem::swap(&mut self.pixels, &mut self.field);
        }
        self.detail = 1;
        self.pixels.resize(self.width * self.height, 0);
        let c = &g.cam;
        self.scale = 1. + c.zoom;
        self.pivot = c.pos + c.shock + c.jolt;
        self.axis = world_to_display(V::dir(c.tilt));
        self.trans = view_center(self.height as f32);
        self.eye = self.pos(g.player.p) + v(3., 0.);
        self.install_stations(g);
        self.light_scene(g);
        self.base();
        self.stamps(g);
        for r in &g.world.rocks {
            if r.live && !r.fuel {
                self.rock(r)
            }
        }
        for door in &g.world.doors {
            self.door(door)
        }
        self.expose_paper();
        // The original pools coalesce at the simulation scale. Interpolate
        // their edges together with the exposed ground, before airborne spray.
        if !g.splashes.is_empty() {
            self.freshness.resize(self.pixels.len(), 0);
            self.stains.resize(self.height * self.detail, (0, 0));
            self.stains.fill((usize::MAX, 0));
            for s in &g.splashes {
                if self.on(self.pos(s.p), 178. * s.size + 16.)
                    && !self.hidden(&g.world, s.p, 181. * s.size + 12.)
                {
                    self.pooling = Some((255. * ease((0.84 - s.age) / 0.43)) as u8);
                    self.splash(s);
                }
            }
            self.pooling = None;
            self.finish_stains(g);
        }
        self.resolve_light();
        self.etch_floor();
        self.lit_details = true;
        self.chips_of_ice(g);
        self.flurries(g);
        self.lit_details = false;
        for drum in g.world.rocks.iter().filter(|r| r.live && r.fuel) {
            if self.on(self.pos(drum.p), 54.) && !self.hidden(&g.world, drum.p, 48.) {
                self.drum(drum);
            }
        }
        for t in &g.chips {
            if t.height == 0. {
                self.chip(t)
            }
        }
        for f in &g.fires {
            if f.age > 0.34 {
                self.fire(f)
            }
        }
        self.vapour(g);
        self.beacons(g);
        for (i, b) in g.guards.iter().enumerate() {
            if b.state == State::Patrol
                && self.on(self.pos(b.p), 52.)
                && !self.hidden(&g.world, b.p, 44.)
            {
                self.guard(b, i, g.clock, b.lamp(&g.world));
            }
        }
        // Airborne paws can curl over the wall lip. Keep the ground
        // pose depth-tested against the same walls as every other actor.
        let above = g.player.beast
            && g.player.leap.wall.is_some()
            && (g.player.leap.brace > 0. || g.player.leap.lift > 0.16);
        if g.death == 0. && !above {
            self.runner(&g.player, g.clock, g.player.lamp(&g.world));
        }
        for t in &g.traces {
            self.trace(t)
        }
        for shot in &g.incoming {
            self.incoming(shot)
        }
        for t in &g.chips {
            if t.height > 0. {
                self.chip(t)
            }
        }
        for f in &g.fires {
            if f.age <= 0.34 {
                self.fire(f)
            }
        }
        for w in &g.world.walls {
            self.wall(w)
        }

        self.crags(g);
        if above && g.death == 0. {
            self.runner(&g.player, g.clock, g.player.lamp(&g.world));
        }
        if !g.active && g.death == 0. && g.win == 0. {
            self.switches(g);
        }
        if g.death == 0. && !g.player.beast {
            self.magazine(&g.player);
        }
        let hurt = (g.hurt / 0.136).powi(2) * 113.;
        let dark = if g.death > 0. {
            ease((g.death - 0.44) / 0.34)
        } else if g.win > 0. {
            ease((g.win - 0.12) / 0.245)
        } else {
            0.
        };
        // Preserve black outside the beam even during a hit.
        let blink = (hurt as u32).max((dark * 256.) as u32);
        if blink > 0 {
            for p in &mut self.pixels {
                *p = mix(*p, 0xff000000, blink.min(256));
            }
        }
    }
    // Use world coordinates to keep the pigments in place through turns,
    // zoom and camera recoil. Wall coverage is shaded after the last occlusion test.
    fn ground_row(&mut self, y: usize) {
        let (left, right) = self.spans[y];
        let row = &mut self.pixels[y * self.width..(y + 1) * self.width];
        if left >= right {
            row.fill(0xff000000);
            return;
        }
        row[..left].fill(0xff000000);
        row[right..].fill(0xff000000);
        let src = &self.stock.pixels[..AREA];
        let inv = v(self.axis.x, -self.axis.y) * (1. / self.scale);
        let origin = self.pivot + v(226., -56.) + (v(0., y as f32) - self.trans).rot(inv);
        // Preserve subpixel movement during the camera spring. All
        // three channels of the ground share one pigment value.
        let mut x = (origin.x * 16384.) as i32;
        let mut y = (origin.y * 16384.) as i32;
        let dx = (inv.x * 16384.) as i32;
        let dy = (inv.y * 16384.) as i32;
        x += dx * left as i32;
        y += dy * left as i32;
        for p in &mut row[left..right] {
            let u = (x >> 14) as usize & (STRIDE - 1);
            let a = ((y >> 14) as usize & (ROWS - 1)) * STRIDE;
            let b = (a + STRIDE) & (AREA - 1);
            let r = (u + 1) & (STRIDE - 1);
            let fx = ((x >> 6) & 255) as u32;
            let fy = ((y >> 6) & 255) as u32;
            let t = (src[a + u] & 255) * (256 - fx) + (src[a + r] & 255) * fx;
            let s = (src[b + u] & 255) * (256 - fx) + (src[b + r] & 255) * fx;
            let value = (t * (256 - fy) + s * fy + 32768) >> 16;
            *p = 0xff000000 + value * 0x10101;
            x += dx;
            y += dy;
        }
    }
    // Interpolate the continuous light field before rasterizing any actors,
    // moving objects, or architecture. Their coordinates stay in world units.
    fn resolve_light(&mut self) {
        self.detail = self.density;
        if self.detail == 1 {
            let inv = v(self.axis.x, -self.axis.y) * (1. / self.scale);
            for y in 0..self.height {
                let (lo, hi) = self.spans[y];
                let mut q = self.pivot + (v(lo as f32, y as f32) - self.trans).rot(inv);
                for x in lo..hi {
                    let px = &mut self.pixels[y * self.width + x];
                    *px = print_tone::<1>(
                        *px,
                        (q.x * 4096.) as i32,
                        (q.y * 4096.) as i32,
                        &self.stock,
                    );
                    q += inv;
                }
            }
            return;
        }
        std::mem::swap(&mut self.pixels, &mut self.field);
        let stride = self.width * self.detail;
        self.pixels.resize(stride * self.height * self.detail, 0);
        match self.detail {
            2 => self.expand::<2>(),
            3 => self.expand::<3>(),
            _ => self.expand::<4>(),
        }
    }
    fn expand<const D: usize>(&mut self) {
        let stride = self.width * D;
        let inv = v(self.axis.x, -self.axis.y) * (1. / self.scale);
        let delta = inv * (4096. / D as f32);
        let dx = delta.x.round() as i32;
        let dy = delta.y.round() as i32;
        // Use Hurl's two-axis interpolation for every wet edge.
        for y in 0..self.height {
            let (lo, hi) = self.spans[y];
            let top = &self.field[y.saturating_sub(1) * self.width..];
            let bottom = &self.field[y * self.width..];
            let out = &mut self.pixels[y * stride * D..(y + 1) * stride * D];
            if lo >= hi {
                out.fill(0xff000000);
                continue;
            }
            for (i, row) in out.chunks_exact_mut(stride).enumerate() {
                row[..lo * D].fill(0xff000000);
                row[hi * D..].fill(0xff000000);
                let t = ((i + 1) * 256 / D) as u32;
                let offset = v(
                    lo as f32 + (1. / D as f32) - 1.,
                    y as f32 + (i + 1) as f32 / D as f32 - 1.,
                );
                let coord = self.pivot + (offset - self.trans).rot(inv);
                let mut sx = (coord.x * 4096.) as i32;
                let mut sy = (coord.y * 4096.) as i32;
                let mut a = top[lo.saturating_sub(1)];
                let mut b = bottom[lo.saturating_sub(1)];
                for x in lo..hi {
                    let c = top[x];
                    let d = bottom[x];
                    if a | b | c | d == 0xff000000 {
                        row[x * D..x * D + D].fill(0xff000000);
                        sx += dx * D as i32;
                        sy += dy * D as i32;
                        continue;
                    }
                    for j in 0..D {
                        let k = ((j + 1) * 256 / D) as u32;
                        let pixel = if j + 1 == D {
                            if i + 1 == D {
                                d
                            } else {
                                mix(c, d, t)
                            }
                        } else if i + 1 == D {
                            mix(b, d, k)
                        } else {
                            mix(mix(a, c, k), mix(b, d, k), t)
                        };
                        row[x * D + j] = print_tone::<D>(pixel, sx, sy, &self.stock);
                        sx += dx;
                        sy += dy;
                    }
                    a = c;
                    b = d;
                }
            }
        }
    }
    fn base(&mut self) {
        for y in 0..self.height {
            self.ground_row(y)
        }
    }
    // Project an upright, closed convex solid from its floor ring to its roof.
    // A scanline through that volume has a single silhouette interval.
    fn wall(&mut self, w: &Wall) {
        // The walls are projected away from the eye. A solid entirely
        // outside the frustum cannot project back into the frame.
        if w.lo.x > self.pivot.x + self.trans.y + 55.
            || w.hi.x < self.pivot.x - (self.height as f32 - self.trans.y) - 55.
            || w.lo.y > self.pivot.y + 240.
            || w.hi.y < self.pivot.y - 240.
        {
            return;
        }
        let height = self.height * self.detail;
        let width = self.width * self.detail;
        let rate = self.detail as f32;
        let mut edges = [(f32::MAX, f32::MIN); MAX_HEIGHT * 4];
        let mut lo = height;
        let mut hi = 0;
        let mut edge = |a: V, b: V| {
            let (a, b) = (a * rate, b * rate);
            let (a, b) = if a.y <= b.y { (a, b) } else { (b, a) };
            let y0 = ((a.y - 0.5).ceil().max(0.) as usize).min(height);
            let y1 = ((b.y - 0.5).ceil().max(0.) as usize).min(height);
            if y1 <= y0 {
                return;
            }
            lo = lo.min(y0);
            hi = hi.max(y1);
            let slope = (b.x - a.x) / (b.y - a.y);
            let mut x = a.x + (y0 as f32 + 0.5 - a.y) * slope;
            for e in &mut edges[y0..y1] {
                e.0 = e.0.min(x);
                e.1 = e.1.max(x);
                x += slope
            }
        };
        let h = 4.55;
        let mut a = self.pos(*w.points.last().unwrap());
        for &p in &w.points {
            let b = self.pos(p);
            let top = self.eye + (b - self.eye) * h;
            edge(a, b);
            edge(b, top);
            edge(self.eye + (a - self.eye) * h, top);
            a = b
        }
        for y in lo..hi {
            let (l, r) = edges[y];
            if r <= 0. || l >= width as f32 || l >= r {
                continue;
            }
            let left = l.max(0.) as usize;
            let right = (r.ceil() as usize).min(width);
            if right <= left {
                continue;
            }
            let at = y * width;
            let a = self.pixels[at + left];
            let b = self.pixels[at + right - 1];
            self.pixels[at + left..at + right].fill(BLACK);
            if a != BLACK && l > 0. && l.fract() > 0.55 {
                self.pixels[at + left] = mix(self.pixels[at + left], a, (l.fract() * 256.) as u32);
            }
            if b != BLACK && r < width as f32 && (r.ceil() - r) > 0.55 {
                self.pixels[at + right - 1] = mix(
                    self.pixels[at + right - 1],
                    b,
                    ((r.ceil() - r) * 256.) as u32,
                );
            }
        }
    }
    fn rock(&mut self, r: &Rock) {
        let center = self.pos(r.p);
        if !self.on(center, 55.) {
            return;
        }
        let mut rng = Rng(r.seed);
        let size = r.radius * self.scale;
        let n = 11;
        let mut normals = [O; 11];
        let mut dist = [0.; 11];
        let offset = rng.f() * 6.28;
        let stretch = rng.range(0.92, 1.17);
        for j in 0..n {
            let d = V::dir(offset + j as f32 * std::f32::consts::TAU / n as f32);
            normals[j] = v(d.x / stretch, d.y);
            dist[j] = rng.range(0.88, 1.02) * size
        }
        let tilt = (center - self.eye) * 0.045;
        let radius = 1.35 * size + tilt.len();
        let x0 = (center.x - radius).max(0.) as usize;
        let x1 = ((center.x + radius) as usize).min(self.width);
        for y in
            (center.y - radius).max(0.) as usize..((center.y + radius) as usize).min(self.height)
        {
            for x in x0..x1 {
                let q = v(x as f32, y as f32) - center;
                let mut inner: f32 = 99.;
                for j in 0..n {
                    inner = inner.min(dist[j] - q.dot(normals[j]) + tilt.dot(normals[j]).max(0.))
                }
                let grain = self.stock.noise(q.x as i32, q.y as i32);
                let inner = inner + grain * 0.56;
                if inner <= -0.8 {
                    continue;
                }
                let zz = (inner * 0.3).clamp(0., 1.);
                let u = (r.p.x + q.x + zz * 5.) as i32;
                let b = (r.p.y + q.y - zz * 4.) as i32;
                let color = self.stock.pixels
                    [AREA + (b as usize & (ROWS - 1)) * STRIDE + (u as usize & (STRIDE - 1))];
                let pos = y * self.width + x;
                let key = self.lux[pos];
                let reflected = -19. + (key.direct + key.spill).min(1.) * 59. + key.heat * 71.;
                let cap = inner - size * 0.27 - q.dot(v(-0.25, 0.39)) + grain * 1.64;
                let ink = if inner < 1.4 {
                    0xff111111
                } else if cap > 0.5 {
                    tint(0xffededed, (grain * 12.) as i32)
                } else if cap > -0.7 {
                    0xff181818
                } else {
                    tint(color, ((1. - zz) * -7. + grain * 3. + reflected) as i32)
                };
                self.pixels[pos] = mix(
                    self.pixels[pos],
                    ink,
                    (ease((inner + 0.8) / 1.6) * 256.) as u32,
                );
            }
        }
    }
    fn door(&mut self, door: &Door) {
        let a = self.pos(door.pivot);
        let b = self.pos(door.end());
        if !self.on(a, 140.) {
            return;
        }
        let axis = (b - a).unit();
        let left = axis.perp();
        let thick = 7. * self.scale;
        let drift = ((a + b) * 0.5 - self.eye) * 0.083;
        for k in 0..=6 {
            let off = drift * (k as f32 / 6.);
            let mut p = a + off;
            let len = (b - a).len() as usize;
            for j in 0..=len {
                let shade = if k == 6 {
                    if j <= 5 || j >= len - 5 {
                        0xff7c7c7c
                    } else {
                        0xff333333
                    }
                } else if j >= len - 1 {
                    0xff878787
                } else {
                    0xff3d3d3d
                };
                self.volume(
                    p - left * (thick - 1.),
                    p + left * (thick - 1.),
                    1.31,
                    1.31,
                    mix(
                        0xff080808,
                        shade,
                        ((0.25 + 0.75 * self.exposure(p)) * 256.) as u32,
                    ),
                    0.18,
                );
                p += axis
            }
        }
        self.volume(
            a,
            a + drift,
            4.,
            3.,
            mix(
                0xff080808,
                0xff5d5d5d,
                ((0.25 + 0.75 * self.exposure(a)) * 256.) as u32,
            ),
            0.36,
        )
    }
    // Merge intersecting liquid volumes in the spare alpha byte. Shade a
    // single continuous surface so the component boundaries never show.
    fn finish_stains(&mut self, g: &Game) {
        let width = self.width * self.detail;
        let knee = if g.player.beast { 0.95 } else { 0.67 };
        let rim = (23 * self.detail) as u32;
        for (y, &(left, right)) in self.stains.iter().enumerate() {
            if right <= left {
                continue;
            }
            let row = &mut self.pixels[y * width + left..y * width + right];
            let uv = v(self.axis.x, -self.axis.y) * (1. / (self.detail as f32 * self.scale));
            let start = self.pivot
                + (v(left as f32 + 0.5, y as f32 + 0.5) - self.trans * self.detail as f32).rot(uv);
            let origin = self.pivot + v(226., -56.) + (v(0., y as f32) - self.trans).rot(uv);
            let dx = (uv.x * 16384.) as i32;
            let dy = (uv.y * 16384.) as i32;
            for (x, p) in row.iter_mut().enumerate() {
                let depth = 255 - (*p >> 24);
                if depth == 0 {
                    continue;
                }
                let index = y * width + left + x;
                let mut visible = (self.visibility[index] as u32 * 17).min(256);
                if visible < 256 {
                    let fresh = self.freshness[index] as u32;
                    visible = visible.max(fresh + (fresh >> 7));
                    if visible == 0 {
                        *p = 0xff000000;
                        continue;
                    }
                    for (lo, hi) in &mut self.spans[y..(y + 2).min(self.height)] {
                        *lo = (*lo).min(x + left);
                        *hi = (*hi).max((x + left + 2).min(width));
                    }
                }
                let l = crate::light::Lux::filtered(&self.lux, index, width);
                let energy = l.direct * 0.95 + l.spill;
                let key = (energy.min(knee) + (energy - knee).max(0.) * 0.16).min(knee + 0.18);
                let hot = l.heat;
                let pigment = self.stock.original_wash(origin, dx, dy, left + x) as f32 - 128.;
                let stone = 14. + pigment * (0.29 + key * 1.28) + key * 188.;
                let light = ((stone + hot * 215.).clamp(0., 255.) as u32
                    + (stone + hot * 131.).clamp(0., 255.) as u32)
                    .min(420);
                let edge = ((rim + 64).saturating_sub(depth) * 16) / rim;
                let ink = rgb(
                    39 + light * 93 / 256 + edge / 2,
                    light / 114 + edge / 6,
                    14 + light / 56 + edge / 5,
                );
                let q = start + uv * x as f32;
                let ink = tint(
                    ink,
                    (self.stock.wet_tooth(q.x * 1.25, q.y * 1.25) * 11.) as i32,
                );
                // Close the last few dark values at a beam boundary.
                let ink = mix(0xff000000, ink, visible);
                *p = if depth >= 64 {
                    ink
                } else {
                    mix(*p, ink, depth * 4)
                };
            }
        }
    }
    // The edge of a droplet or trail has a one-pixel footprint regardless
    // of the backing scale. Restrict long strokes to their active spans.
    pub fn volume(&mut self, a: V, b: V, r0: f32, r1: f32, c: u32, softness: f32) {
        let rate = self.detail as f32;
        let width = self.width * self.detail;
        let (a, b, r0, r1) = (a * rate, b * rate, r0 * rate, r1 * rate);
        let r = r0.max(r1) + 1.65 + rate * 1.2;
        let x0 = (a.x.min(b.x) - r).max(0.) as usize;
        let x1 = ((a.x.max(b.x) + r + 1.) as usize).min(width);
        let y0 = (a.y.min(b.y) - r).max(0.) as usize;
        let y1 = ((a.y.max(b.y) + r + 1.) as usize).min(self.height * self.detail);
        let axis = b - a;
        let inv = 1. / axis.len2().max(0.001);
        let dr = r1 - r0;
        let wet = self.pooling.is_some();
        let freshness = self.pooling.unwrap_or(0);
        let feather = (0.84 + 0.22 * softness).min(1.5) + rate * 0.23;
        let uv = v(self.axis.x, -self.axis.y) * (1. / (rate * self.scale));
        let zero = self.pivot - (self.trans * rate - v(0.5, 0.5)).rot(uv);
        let slope = axis.x / axis.y;
        let narrow = axis.y.abs() > r * 3.;
        let half = r * (1. + slope.abs());
        for y in y0..y1 {
            let dy = y as f32 + 0.5 - a.y;
            let (lo, hi) = if narrow {
                let mid = a.x + dy * slope;
                (
                    x0.max((mid - half) as usize),
                    x1.min((mid + half + 1.) as usize),
                )
            } else {
                (x0, x1)
            };
            if hi <= lo {
                continue;
            }
            if wet {
                let bounds = &mut self.stains[y];
                bounds.0 = bounds.0.min(lo);
                bounds.1 = bounds.1.max(hi);
            }
            let row = &mut self.pixels[y * width + lo..y * width + hi];
            for (j, px) in row.iter_mut().enumerate() {
                let p = v((lo + j) as f32 + 0.5 - a.x, dy);
                let t = (p.dot(axis) * inv).clamp(0., 1.);
                let q = p - axis * t;
                let radius = r0 + t * dr;
                let r2 = q.len2();
                // Use the same world-space fibre at every intersecting edge.
                // Skip fully covered samples in the middle of a pool.
                if r2 > (radius + rate * 1.35 + feather).powi(2) {
                    continue;
                }
                if wet && (*px >> 24) == 0 && self.freshness[y * width + lo + j] >= freshness {
                    continue;
                }
                let coord = zero + v((lo + j) as f32, y as f32).rot(uv);
                let grain = if wet || c == self.red {
                    self.stock.wet_tooth(coord.x * 1.25, coord.y * 1.25)
                } else {
                    self.stock.tooth(coord.x * 1.25, coord.y * 1.25)
                };
                let z = radius + grain * (softness * rate * 0.57).min(radius * 0.38);
                let depth = z * z - r2;
                if depth < -z * feather {
                    continue;
                }
                let alpha = (0.5 + depth / (2. * z.max(0.32) * feather)).clamp(0., 1.);
                if wet {
                    let dep = (32. + depth * 32. / (z * feather)).clamp(0., 255.) as u32;
                    if dep > 0 {
                        // A wet edge needs all three channels of the underlying
                        // paper. Only sample age once the depth is nonzero.
                        let prev = 255 - (*px >> 24);
                        let at = y * width + lo + j;
                        let old = if prev > 0 { self.freshness[at] } else { 0 };
                        self.freshness[at] = old.max(freshness);
                        *px = ((255 - prev.max(dep)) << 24) | (*px & 0xffffff);
                    }
                    continue;
                }
                let ink = if c == self.red {
                    let light = (((*px >> 16) & 255) + ((*px >> 8) & 255)).min(420);
                    rgb(47 + light * 93 / 256, light / 80, 16 + light / 54)
                } else {
                    let rise = depth.max(0.) / (z * z);
                    tint(c, ((rise - 0.54) * 4. + grain * 10.) as i32)
                };
                let ink = if self.lit_details {
                    let i = (y / self.detail) * self.width + (lo + j) / self.detail;
                    let gain = self.visibility[i] as u32;
                    if gain == 0 || crate::material::wet(*px) {
                        continue;
                    }
                    self.stock
                        .wash
                        .snow(((ink & 255) * gain >> 8) as usize, self.lux[i])
                } else {
                    ink
                };
                *px = if alpha > 0.997 {
                    ink
                } else {
                    mix(*px, ink, (alpha * 256.) as u32)
                };
            }
        }
    }
    pub fn drop(&mut self, p: V, r: f32, c: u32, g: f32) {
        self.volume(p, p, r, r, c, g)
    }
}

// A metal drum is a stack of circular cross sections projected along the
// elevation axis. Each sample chooses the highest visible section.
impl View {
    fn drum(&mut self, r: &Rock) {
        let ground = self.pos(r.p);
        if !self.on(ground, 55.) {
            return;
        }
        let drift = (ground - self.eye) * 0.026 + v(0., -8.7);
        let outer = r.radius * self.scale;
        let k = self.detail as f32;
        let width = self.width * self.detail;
        let pad = outer + drift.len() + 6.;
        let light = self
            .exposure(ground - drift.unit() * (outer + 2.))
            .max(self.exposure(ground));
        let inv_camera = v(self.axis.x, -self.axis.y) * (1. / self.scale);
        let cap = V::dir(r.seed as f32 * 0.013) * outer * 0.52;
        let inv = 1. / drift.len2().max(0.0001);
        for y in ((ground.y - pad) * k).max(0.) as usize
            ..(((ground.y + pad) * k) as usize).min(self.height * self.detail)
        {
            for x in ((ground.x - pad) * k).max(0.) as usize
                ..(((ground.x + pad) * k) as usize).min(width)
            {
                let q = v((x as f32 + 0.5) / k, (y as f32 + 0.5) / k) - ground;
                let rel = q - drift;
                let slot = (q.dot(drift) * inv).clamp(0., 1.);
                let dist = (q - drift * slot).len();
                if dist > outer + 2. {
                    continue;
                }
                // The rolled lip loses paint unevenly. The side band follows
                // the actual height along the drum, including in a turn.
                let uv = rel.rot(inv_camera) + r.p;
                let fibre = self.stock.tooth(uv.x, uv.y);
                let tooth = self.stock.tooth(uv.x * 2.1, uv.y * 2.1);
                let rough = 0.61 * fibre + 0.31 * tooth;
                let radius = outer + rough;
                if dist > radius + 0.7 {
                    continue;
                }
                let a = (rel.len() - rough) / outer;
                let bare = 0xff1b2436;
                let enamel = 0xffd45032;
                let worn = 0xffedba86;
                let ink = if a <= 1. {
                    let bung = (rel - cap).len() - rough * 0.63;
                    let small = (rel + cap).len() - rough * 0.65;
                    if bung < outer * 0.137 || small < outer * 0.066 {
                        bare
                    } else if bung < outer * 0.18 && fibre < 0.12 {
                        0xfffaf1d3
                    } else if a > 0.94 {
                        if fibre > 0.43 {
                            bare
                        } else {
                            worn
                        }
                    } else if a > 0.83 + 0.048 * tooth {
                        0xff752528
                    } else if fibre + tooth * 0.35 > 0.68 {
                        worn
                    } else {
                        enamel
                    }
                } else {
                    let t = (slot + ((radius * radius - dist * dist).max(0.) * inv).sqrt()).min(1.)
                        + rough * 0.06;
                    if (t - 0.47).abs() < 0.118 && tooth < 0.59 {
                        0xfff3d29f
                    } else if t < 0.115 || t > 0.9 {
                        0xff362132
                    } else {
                        0xff752528
                    }
                };
                let pigment = tint(ink, (fibre * 17. + tooth * 7. + light * 12.) as i32);
                let paint =
                    if a < 0.85 && ((rel.x + rel.y * 0.38).abs() - outer * 0.31).abs() < 0.64 {
                        0xff241c27
                    } else if a < 0.77 && rel.y < -0.41 * outer + rough * 1.77 {
                        0xffffa263
                    } else {
                        pigment
                    };
                let pigment = if radius - dist < 1.2 {
                    0xff0e0e1a
                } else {
                    paint
                };
                let pix = &mut self.pixels[y * width + x];
                let coverage = (0.5 + (radius - dist) * k.min(1.6)).clamp(0., 1.);
                let gain = self.visibility[(y / self.detail) * self.width + x / self.detail] as u32;
                *pix = mix(
                    *pix,
                    mix(0xff000000, pigment, gain),
                    (coverage * 256.) as u32,
                );
            }
        }
    }
    // Paper-white rounds with a dark rim. Keep them anchored to the display through
    // every recoil, and reveal each replacement in the reload animation.
    fn magazine(&mut self, player: &Player) {
        let k = self.detail as f32;
        let stride = self.width * self.detail;
        let center = self.width as f32 * 0.5;
        let reload = 1. - player.reload / REFILL;
        let rack = player.reload > 0.;
        for j in 0..CAPACITY {
            let progress = if rack {
                ease((reload * 1.43 - 0.19 - j as f32 * 0.117) * 6.)
            } else if j < player.ammo {
                1.
            } else {
                0.
            };
            let x0 = center + (j as f32 - 4.) * 8.;
            let y0 = self.height as f32 - AMMO_INSET;
            for y in ((y0 - 10.) * k) as usize..((y0 + 11.) * k) as usize {
                for x in ((x0 - 3.8) * k) as usize..((x0 + 3.8) * k) as usize {
                    let u = (x as f32 + 0.5) / k - x0;
                    let v = (y as f32 + 0.5) / k - y0;
                    let grain = self.stock.tooth(u * 1.2 + j as f32 * 11., v * 1.5);
                    let slot = (u * u + (v - v.clamp(-4.45, 5.)).powi(2)).sqrt();
                    let c = &mut self.pixels[y * stride + x];
                    *c = mix(*c, 0xff0b1222, (ease((3.25 - slot) * 1.8) * 220.) as u32);
                    if slot < 2.07 {
                        *c = mix(*c, 0xff566788, 121);
                    }
                    if progress <= 0. {
                        continue;
                    }
                    let v = v - 5. * (1. - progress);
                    let r = if v > 5.4 {
                        2.05
                    } else if v > 4.25 {
                        1.52
                    } else if v > -1.75 {
                        1.99
                    } else {
                        1.64 * (1. - ((v + 2.) / 4.9).powi(2)).max(0.).sqrt()
                    };
                    let edge = (r - u.abs()).min(6.45 - v).min(v + 6.8) + 0.26 * grain;
                    if edge < -0.5 || r <= 0. {
                        continue;
                    }
                    let gold = if v > 5.4 {
                        self.cream
                    } else if v > 4.25 {
                        0xff74483e
                    } else if v < -1.75 {
                        0xffe29559
                    } else {
                        0xffffe5a8
                    };
                    let material = tint(gold, (grain * 16. - 4. * u.abs()) as i32);
                    *c = mix(
                        *c,
                        material,
                        ((edge * k + 0.5).clamp(0., 1.) * progress * 256.) as u32,
                    );
                }
            }
        }
    }
}

impl View {
    // Leave the top system strip clear on Violet.
    fn switches(&mut self, g: &Game) {
        let rate = self.detail as f32;
        let stride = self.width * self.detail;
        for j in 0..3u8 {
            let cx = self.width as f32 * 0.5 + (j as f32 - 1.) * 11.;
            let cy = MAP_Y;
            let radius = if j == g.stage { 3.3 } else { 2.6 };
            for y in ((cy - radius - 2.) * rate) as usize..((cy + radius + 2.) * rate) as usize {
                for x in ((cx - radius - 2.) * rate) as usize..((cx + radius + 2.) * rate) as usize
                {
                    let a = ((x as f32 + 0.5) / rate - cx) / radius;
                    let b = ((y as f32 + 0.5) / rate - cy) / radius;
                    let rho = a * a + b * b;
                    if rho > 1.52 {
                        continue;
                    }
                    let tooth = self.stock.tooth(a * 10. + 12. * j as f32, b * 10.);
                    let rho = rho + tooth * 0.088;
                    let paint = if j == g.stage {
                        0xfffff0de
                    } else if rho > 0.43 {
                        0xff89a7c6
                    } else {
                        0xff0b1422
                    };
                    let ink = tint(paint, (tooth * 14. - 6. * rho) as i32);
                    let px = &mut self.pixels[y * stride + x];
                    let edge = (0.5 + (1. - rho) * radius * rate * 0.5).clamp(0., 1.);
                    *px = mix(*px, ink, (edge * 256.) as u32);
                }
            }
        }
    }
}

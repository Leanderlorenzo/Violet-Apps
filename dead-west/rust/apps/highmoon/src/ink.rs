//! The pen. All drawings use the same local coordinates for poses, shadows and props.
use std::f32::consts::TAU;
use violet::{Canvas, Color, Rect};
pub const K: u32 = 0xff111111;
pub const W: u32 = 0xfffafafd;
pub const G: u32 = 0xff494e57;
pub const S: u32 = 0xffdcd8ce;

pub type Pt = (f32, f32);
pub fn noise(mut x: u32) -> u32 {
    x = x.wrapping_add(12345);
    x ^= x >> 16;
    x = x.wrapping_mul(0x45d9f3b);
    x ^= x >> 16;
    x = x.wrapping_mul(0x45d9f3b);
    x ^ (x >> 16)
}
pub fn rnd(x: u32) -> f32 {
    (noise(x) & 65535) as f32 / 65536.
}
pub struct Pen<'a> {
    pub c: &'a mut Canvas,
    x: f32,
    y: f32,
    a: f32,
    b: f32,
    d: f32,
    e: f32,
    pub z: f32,
    pub cel: u8,
    pub script: bool,
    pub etch: u8,
    pub wash: u8, // 3 reversed HUD
}
impl<'a> Pen<'a> {
    pub fn new(c: &'a mut Canvas) -> Self {
        Self {
            c,
            x: 0.,
            y: 0.,
            a: 1.,
            b: 0.,
            d: 0.,
            e: 1.,
            z: 1.,
            cel: 0,
            script: false,
            etch: 0,
            wash: 0,
        }
    }
    pub fn pt(&self, x: f32, y: f32) -> Pt {
        (
            self.x + self.a * x + self.b * y,
            self.y + self.d * x + self.e * y,
        )
    }
    pub fn at(&mut self, x: f32, y: f32, s: f32) -> Pen<'_> {
        self.pose(x, y, s, s, 0.)
    }
    pub fn pose(&mut self, x: f32, y: f32, sx: f32, sy: f32, r: f32) -> Pen<'_> {
        let (x, y) = self.pt(x, y);
        let (u, v) = r.sin_cos();
        Pen {
            c: self.c,
            x,
            y,
            a: (self.a * v + self.b * u) * sx,
            b: (self.b * v - self.a * u) * sy,
            d: (self.d * v + self.e * u) * sx,
            e: (self.e * v - self.d * u) * sy,
            z: self.z * (sx * sy).abs().sqrt(),
            cel: self.cel,
            script: self.script,
            etch: self.etch,
            wash: self.wash,
        }
    }
    pub(crate) fn tone(&self, c: Color) -> Color {
        if c == 0 || self.wash == 0 {
            return c;
        }
        let g = (c >> 8) & 255;
        match self.wash {
            5 => {
                if g > 120 {
                    0xff87837c
                } else {
                    0xff171819
                }
            }
            4 => match c {
                K => 0xffe9e9ec,
                W => 0xff121617,
                G => 0xffb4b4aa,
                S => 0xff453f39,
                0xff626978 | 0xff414650 => 0xff545656,
                0xffc3c9d1 => 0xff1e2224,
                0xff9ca4ae | 0xff929ba8 => 0xff404546,
                0xffeceef0 => 0xff343637,
                _ if g < 115 => 0xffb9b9b2,
                _ => 0xff333739,
            },
            3 => {
                if g > 128 {
                    K
                } else {
                    W
                }
            }

            _ => c,
        }
    }
    pub fn dot(&mut self, x: f32, y: f32, r: f32, c: Color) {
        let (x, y) = self.pt(x, y);
        self.c.circle(x, y, r * self.z, self.tone(c))
    }
    pub fn ring(&mut self, x: f32, y: f32, r: f32, w: f32, c: Color) {
        let (x, y) = self.pt(x, y);
        self.c.ring(x, y, r * self.z, w * self.z, self.tone(c))
    }
    // An antialiased capsule. Walk only the narrow span crossed by the
    // nib on each row instead of evaluating a full box for every short dab.
    fn stroke_span(&mut self, a: Pt, b: Pt, w: f32, c: Color) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let d = dx * dx + dy * dy;
        let inv = if d > 0. { d.recip() } else { 0. };
        let r = 0.5 * (w + 1.);
        let area = self.c.clip();
        let x0 = area.x0.max((a.0.min(b.0) - r).floor() as i32);
        let x1 = area.x1.min((a.0.max(b.0) + r).ceil() as i32);
        let y0 = area.y0.max((a.1.min(b.1) - r).floor() as i32);
        let y1 = area.y1.min((a.1.max(b.1) + r).ceil() as i32);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let span = if dy.abs() > 0.1 {
            r * d.sqrt() / dy.abs()
        } else {
            1e9
        };
        let slope = if dy.abs() > 0.1 { dx / dy } else { 0. };
        for y in y0..y1 {
            let v = y as f32 + 0.5 - a.1;
            let m = a.0 + slope * v;
            let left = x0.max((m - span).floor() as i32);
            let right = x1.min((m + span).ceil() as i32);
            for x in left..right {
                let u = x as f32 + 0.5 - a.0;
                let t = ((u * dx + v * dy) * inv).clamp(0., 1.);
                let dist = (u - t * dx).powi(2) + (v - t * dy).powi(2);
                if dist < r * r {
                    let amt = r - dist.sqrt();
                    if amt >= 1. && c >> 24 == 255 {
                        self.c.px[y as usize * self.c.w + x as usize] = c
                    } else {
                        self.c.blend(x, y, c, amt.min(1.))
                    }
                }
            }
        }
    }
    fn seg(&mut self, p: Pt, q: Pt, w: f32, c: Color) {
        // Reject whole strokes before splitting them into small bent dabs.
        let rect = self.c.clip();
        let pad = 2. + w;
        if p.0.max(q.0) + pad < rect.x0 as f32
            || p.0.min(q.0) - pad > rect.x1 as f32
            || p.1.max(q.1) + pad < rect.y0 as f32
            || p.1.min(q.1) - pad > rect.y1 as f32
        {
            return;
        }
        let n = 1;
        // Slightly bowed long pen strokes. Three alternating contours give the
        // animated cels a pencil boil while the ends of the strokes stay pinned.
        let dx = q.0 - p.0;
        let dy = q.1 - p.1;
        let len = dx.abs() + dy.abs();
        // Dry split tip. Anchor the fibres along each segment so the grain follows
        // the art as the rack moves or pulses. The extra hairs taper at both ends.
        if self.cel >= 4 && len > 0.25 {
            let inv = (dx * dx + dy * dy).sqrt().recip();
            let nx = -dy * inv;
            let ny = dx * inv;
            let count = ((len / 4.7) as u32).clamp(2, 86);
            let seed = noise((len * 0.14) as u32 ^ ((dx * inv + 1.) * 5.) as u32) % 50000;
            let mut start = p;
            for i in 1..=count {
                let u = i as f32 / count as f32;
                let taper = 4. * u * (1. - u);
                let j = seed + i * 871;
                let jitter = taper
                    * ((u * 6.28 + seed as f32).sin() * 1.13
                        + 1.7 * (rnd(j) - 0.5)
                        + 0.47 * (rnd(j + u32::from(self.cel)) - 0.5));
                let end = (p.0 + dx * u + nx * jitter, p.1 + dy * u + ny * jitter);
                let size = (w * (0.59 + 0.48 * rnd(j + 22))).max(0.9);
                self.stroke_span(start, end, size, c);
                let gap = (size * 0.49 + 0.33 + rnd(j + 66) * 1.7) * if j % 3 == 0 { -1. } else { 1. };
                if rnd(j + 12) > 0.24 {
                    self.stroke_span(
                        (start.0 + nx * gap, start.1 + ny * gap),
                        (
                            end.0 + nx * gap * 0.75 + ny * 1.5,
                            end.1 + ny * gap * 0.75 - nx * 1.5,
                        ),
                        0.58 + 0.65 * rnd(j + 39),
                        c,
                    );
                }
                start = end;
            }
            return;
        }
        let bend = if self.cel > 0 && len > 10. {
            ((len - 9.) * 0.009).min(0.85) * [0., 1., -0.76, 0.29][self.cel as usize]
        } else {
            0.
        };
        if bend == 0. {
            self.stroke_span(p, q, w, c);
            return;
        }
        let n = n.max(2);
        let mut a = p;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let arc = if bend != 0. {
                4. * t * (1. - t) * bend / len
            } else {
                0.
            };
            let b = (p.0 + dx * t - arc * dy, p.1 + dy * t + arc * dx);
            self.stroke_span(a, b, w, c);
            a = b
        }
    }
    pub fn l(&mut self, x: f32, y: f32, u: f32, v: f32, w: f32, c: Color) {
        self.seg(self.pt(x, y), self.pt(u, v), w * self.z, self.tone(c))
    }
    pub fn line(&mut self, p: Pt, q: Pt, w: f32, c: Color) {
        self.l(p.0, p.1, q.0, q.1, w, c)
    }
    pub fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, fill: u32, w: f32, c: u32) {
        let n = ((rx.max(ry) * self.z * 4.).sqrt() as usize * 2 + 8).min(64);
        let mut a = [(0., 0.); 64];
        for (i, p) in a[..n].iter_mut().enumerate() {
            let (s, t) = (TAU * i as f32 / n as f32).sin_cos();
            *p = self.pt(x + rx * t, y + ry * s)
        }
        self.draw(&a[..n], fill, w, c, true)
    }
    pub fn poly(&mut self, pts: &[Pt], fill: u32, w: f32, c: u32) {
        let mut v = [(0., 0.); 64];
        if pts.len() <= v.len() {
            for (i, &(x, y)) in pts.iter().enumerate() {
                v[i] = self.pt(x, y)
            }
            self.draw(&v[..pts.len()], fill, w, c, true)
        } else {
            self.draw(
                &pts.iter().map(|&(x, y)| self.pt(x, y)).collect::<Vec<_>>(),
                fill,
                w,
                c,
                true,
            )
        }
    }
    fn draw(&mut self, pts: &[Pt], fill: u32, w: f32, c: u32, close: bool) {
        let fill = self.tone(fill);
        let c = self.tone(c);
        if pts.len() < 2 {
            return;
        }
        if fill != 0 {
            let clip = self.c.clip();
            let (lo, hi) = pts
                .iter()
                .fold((1e6f32, -1e6f32), |(l, h), p| (l.min(p.1), h.max(p.1)));
            let mut xs = [0f32; 64];
            for y in (lo.round() as i32).max(clip.y0)..(hi.round() as i32).min(clip.y1) {
                let mut a = pts[pts.len() - 1];
                let mut n = 0;
                let v = y as f32 + 0.5;
                for &b in pts {
                    if (a.1 > v) != (b.1 > v) && n < 64 {
                        xs[n] = a.0 + (b.0 - a.0) * ((v - a.1) / (b.1 - a.1));
                        n += 1
                    }
                    a = b;
                }
                if n == 2 {
                    if xs[0] > xs[1] {
                        xs.swap(0, 1)
                    }
                } else {
                    xs[..n].sort_unstable_by(f32::total_cmp)
                }
                for edge in xs[..n].chunks_exact(2) {
                    let (x0, x1) = (edge[0], edge[1]);
                    if w > 0. && c != 0 {
                        self.c.fill(
                            Rect::new(x0.round() as i32, y, x1.round() as i32, y + 1),
                            fill,
                        )
                    } else {
                        let (i, j) = (x0.floor() as i32, x1.floor() as i32);
                        if i == j {
                            self.c.blend(i, y, fill, x1 - x0)
                        } else {
                            self.c.blend(i, y, fill, 1. - x0.fract());
                            self.c.blend(j, y, fill, x1.fract());
                            if j > i + 1 {
                                self.c.fill(Rect::new(i + 1, y, j, y + 1), fill)
                            }
                        }
                    }
                }
            }
        }
        if w > 0. && c != 0 {
            let w = w * self.z;
            for a in pts.windows(2) {
                self.seg(a[0], a[1], w, c)
            }
            if close {
                self.seg(*pts.last().unwrap(), pts[0], w, c)
            }
        }
    }
    pub fn path(&mut self, s: &str, fill: u32, w: f32, c: u32) {
        let mut it = s.split_ascii_whitespace();
        let mut pts = Contour::new();
        let mut a = (0., 0.);
        while let Some(op) = it.next() {
            if op == "M" || op == "Z" {
                self.draw(&pts, fill, w, c, op == "Z");
                pts.clear();
                if op == "Z" {
                    continue;
                }
            }
            let mut f = || it.next().unwrap().parse::<f32>().unwrap();
            if op == "Q" || op == "C" {
                let b = self.pt(f(), f());
                let d = self.pt(f(), f());
                let e = if op == "C" { self.pt(f(), f()) } else { d };
                let n =
                    (((e.0 - a.0).abs() + (e.1 - a.1).abs() + (b.0 - a.0).abs() + (b.1 - a.1).abs())
                        .sqrt() as i32
                        + 1)
                    .clamp(4, 18);
                for i in 1..=n {
                    let t = i as f32 / n as f32;
                    let u = 1. - t;
                    let (aa, bb, dd, ee) = if op == "Q" {
                        (u * u, 2. * u * t, t * t, 0.)
                    } else {
                        (u * u * u, 3. * u * u * t, 3. * t * t * u, t * t * t)
                    };
                    pts.push((
                        aa * a.0 + bb * b.0 + dd * d.0 + ee * e.0,
                        aa * a.1 + bb * b.1 + dd * d.1 + ee * e.1,
                    ));
                }
                a = e;
            } else {
                a = self.pt(if op == "M" { f() } else { op.parse().unwrap() }, f());
                pts.push(a);
            }
        }
        self.draw(&pts, fill, w, c, false)
    }
    pub fn stroke(&mut self, s: &str, w: f32, c: u32) {
        self.path(s, 0, w, c)
    }
    pub fn ink(&mut self, s: &str, w: f32) {
        self.stroke(s, w, K)
    }
    pub fn shape(&mut self, s: &str, f: u32, w: f32) {
        self.path(s, f, w, K)
    }
    pub fn solid(&mut self, s: &str, c: u32) {
        self.path(s, c, 0., 0)
    }
    pub fn star(&mut self, x: f32, y: f32, r: f32, n: usize, inner: f32, ang: f32, c: u32, edge: f32) {
        let mut pts = [(0., 0.); 48];
        for i in 0..n * 2 {
            let (s, t) = (ang + TAU * i as f32 / (n * 2) as f32).sin_cos();
            let k = if i % 2 == 0 { r } else { r * inner };
            pts[i] = (x + t * k, y + s * k)
        }
        self.poly(&pts[..n * 2], c, edge, K)
    }
    pub fn dash(&mut self, a: Pt, b: Pt, len: f32, w: f32, c: u32) {
        let (x, y) = (b.0 - a.0, b.1 - a.1);
        let n = (x.hypot(y) / len).ceil().max(1.);
        for i in 0..n as usize {
            let u = i as f32 / n;
            let v = (i as f32 + 0.55) / n;
            self.l(a.0 + x * u, a.1 + y * u, a.0 + x * v, a.1 + y * v, w, c)
        }
    }
    pub fn word(&mut self, x: f32, y: f32, h: f32, max: f32, s: &str, c: u32) {
        self.text(x, y, h, max, s, c, 0., 1.48)
    }
    pub fn left(&mut self, x: f32, y: f32, h: f32, max: f32, s: &str, c: u32) {
        self.text(x, y, h, max, s, c, -1., 1.32)
    }
    // Two ink passes over Ink Circuit's hand-authored pen coordinates. No font engine.
    pub fn text(&mut self, x: f32, y: f32, h: f32, max: f32, s: &str, c: u32, align: f32, thick: f32) {
        if self.etch != 0 {
            crate::cinder::incise(self, x, y, h, max, s, c, align, thick);
            return;
        }
        if self.script || h >= 16. {
            crate::dusk::letters(self, x, y, h, max, s, c, align, thick);
            return;
        }
        let display = thick >= 1.46;
        let width = if display { 0.96 } else { 0.78 };
        let gap = if display { 0.14 } else { 0.115 };
        let units = (s.chars().map(|ch| advance(ch) * width + gap).sum::<f32>() - gap).max(0.1);
        let scale = (max / units).min(h);
        let mut left = x - (align + 1.) * 0.5 * units * scale;
        let weight = (if thick > 2. {
            0.1 * thick
        } else {
            (0.1 * thick).min(0.155)
        }) * (scale * h).sqrt();
        for (i, ch) in s.chars().enumerate() {
            let ch = ch.to_ascii_uppercase();
            let seed = (ch as u32) * 67 + i as u32 * 31;
            let cw = advance(ch) * width * scale;
            let tilt = (hash(seed + 1) - 0.5) * if display { 0.11 } else { 0.06 };
            let bounce = (hash(seed + 2) - 0.5) * h * if display { 0.085 } else { 0.045 };
            let sx = 0.96 + hash(seed + 4) * 0.08;
            let sy = 0.95 + hash(seed + 3) * 0.1;
            for echo in 0..if h >= 25. { 2 } else { 1 } {
                let e = echo as f32;
                let nib = weight * (1. - e * 0.56);
                let jitter = 0.95 + e * 0.8;
                let mut pen = self.pose(
                    left + cw * 0.5 + weight * 0.34 * e,
                    y + bounce + weight * 0.24 * e,
                    1.,
                    1.,
                    tilt + 0.018 * e,
                );
                pen.cel = 0;
                let wob = |m: u32| (2. * hash(m * 73) - 1.) * jitter;
                for (s, st) in strokes(ch).iter().enumerate() {
                    let j = s as u32;
                    let mut a = [(0., 0.); 16];
                    let n = st.len();
                    for (i, &(x, y)) in st.iter().enumerate() {
                        let mut dx = (x as f32 * 0.01 - 0.5
                            + 0.028 * wob(seed + j * 17 + i as u32 * 5) * scale / cw)
                            * cw;
                        let mut dy =
                            (y as f32 * 0.01 - 0.5 + 0.028 * wob(seed + j * 19 + i as u32 * 7 + 9)) * h;
                        if i == 0 || i == n - 1 {
                            let (u, v) = st[if i == 0 { 1 } else { n - 2 }];
                            let (vx, vy) = ((x as f32 - u as f32) * cw, (y as f32 - v as f32) * h);
                            let f = (0.025 + e * 0.02) * scale / (vx * vx + vy * vy).sqrt().max(0.1);
                            dx += vx * f;
                            dy += vy * f;
                        }
                        a[i] = (dx * sx, dy * sy);
                    }
                    let mid = |a: Pt, b: Pt| ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
                    let mut pt = a[0];
                    if n == 2 {
                        let m = mid(pt, a[1]);
                        let ctrl = (
                            m.0 + wob(seed + j * 41) * scale * 0.032,
                            m.1 + wob(seed + j * 43) * h * 0.032,
                        );
                        pen.quad(pt, ctrl, a[1], nib, c);
                    } else {
                        for k in 1..n - 1 {
                            let end = mid(a[k], a[k + 1]);
                            pen.quad(pt, a[k], end, nib, c);
                            pt = end;
                        }
                        pen.line(pt, a[n - 1], nib, c)
                    }
                }
            }
            left += cw + gap * scale;
        }
    }
    pub fn quad(&mut self, a: Pt, b: Pt, d: Pt, w: f32, c: u32) {
        let curv = (a.0 + d.0 - 2. * b.0).abs() + (a.1 + d.1 - 2. * b.1).abs();
        let n = ((curv * self.z * 0.48).sqrt().ceil() as i32).clamp(1, 12);
        let mut prev = a;
        for k in 1..=n {
            let t = k as f32 / n as f32;
            let u = 1. - t;
            let q = (
                a.0 * u * u + b.0 * 2. * u * t + d.0 * t * t,
                a.1 * u * u + b.1 * 2. * u * t + d.1 * t * t,
            );
            self.line(prev, q, w, c);
            prev = q;
        }
    }
}
fn hash(n: u32) -> f32 {
    let x = (n ^ 0x9e3779b9).wrapping_mul(0x85ebca6b);
    let y = (x ^ (x >> 13)).wrapping_mul(0xc2b2ae35);
    (y ^ (y >> 16)) as f32 / 4294967296.
}
pub fn advance(c: char) -> f32 {
    match c.to_ascii_uppercase() {
        ' ' => 0.42,
        'I' | '!' | '.' | ':' | '\'' | ',' | '·' => 0.34,
        '1' | '[' | ']' | '(' | ')' => 0.48,
        'M' | 'W' => 0.80,
        _ => 0.64,
    }
}
#[rustfmt::skip]
pub fn strokes(ch:char)->&'static [&'static [(u8,u8)]] {
    match ch{
 'A' => &[&[(6,98),(48,3),(94,98)],&[(22,64),(80,61)],],
 'B' => &[&[(10,4),(9,96)],&[(8,6),(68,5),(88,22),(78,44),(12,48)],&[(14,48),(76,49),(92,72),(74,95),(9,95)],],
 'C' => &[&[(88,20),(62,4),(24,12),(8,50),(24,89),(64,96),(90,80)],],
 'D' => &[&[(10,4),(10,96)],&[(8,5),(62,7),(90,34),(88,69),(60,94),(8,95)],],
 'E' => &[&[(12,5),(11,95)],&[(10,6),(88,4)],&[(12,49),(74,47)],&[(10,94),(90,93)],],
 'F' => &[&[(14,5),(13,96)],&[(12,6),(90,4)],&[(14,50),(74,48)],],
 'G' => &[&[(88,20),(60,4),(22,14),(8,52),(25,90),(68,95),(88,76),(88,52),(52,52)],],
 'H' => &[&[(11,4),(10,96)],&[(89,4),(88,96)],&[(10,49),(89,47)],],
 'I' => &[&[(18,6),(82,5)],&[(50,5),(49,95)],&[(18,94),(82,95)],],
 'J' => &[&[(26,6),(84,5)],&[(66,6),(64,76),(44,95),(16,88),(8,68)],],
 'K' => &[&[(12,4),(11,96)],&[(86,5),(14,52),(90,96)],],
 'L' => &[&[(14,4),(12,95),(88,93)],],
 'M' => &[&[(6,96),(10,4),(50,58),(90,4),(94,96)],],
 'N' => &[&[(10,96),(11,4),(89,95),(90,4)],],
 'O' => &[&[(50,4),(16,18),(8,52),(20,88),(52,96),(84,84),(92,48),(80,14),(48,4)],],
 'P' => &[&[(12,96),(12,5),(72,6),(90,25),(78,49),(13,52)],],
 'Q' => &[&[(50,4),(16,18),(8,52),(20,88),(52,95),(84,82),(92,48),(78,14),(48,4)],&[(58,66),(95,98)],],
 'R' => &[&[(11,96),(11,5),(70,6),(88,24),(74,48),(12,51)],&[(46,50),(90,96)],],
 'S' => &[&[(86,18),(62,4),(24,9),(12,29),(30,46),(74,56),(90,74),(74,94),(30,95),(10,80)],],
 'T' => &[&[(5,6),(95,5)],&[(50,6),(49,96)],],
 'U' => &[&[(11,5),(13,74),(34,95),(68,94),(87,72),(89,5)],],
 'V' => &[&[(8,5),(50,96),(92,5)],],
 'W' => &[&[(4,5),(24,95),(50,42),(76,95),(96,5)],],
 'X' => &[&[(9,5),(91,95)],&[(91,5),(9,95)],],
 'Y' => &[&[(8,5),(50,50),(92,5)],&[(50,50),(49,96)],],
 'Z' => &[&[(8,6),(92,5),(10,94),(92,93)],],
 '0' => &[&[(50,4),(18,20),(12,52),(22,86),(52,96),(82,82),(88,48),(76,16),(48,4)],&[(24,76),(76,24)],],
 '1' => &[&[(26,24),(52,5),(52,95)],&[(22,95),(82,94)],],
 '2' => &[&[(14,24),(38,5),(74,8),(88,28),(74,50),(12,94),(90,93)],],
 '3' => &[&[(14,14),(56,4),(86,20),(74,44),(40,48),(80,56),(90,78),(64,96),(16,88)],],
 '4' => &[&[(68,96),(68,5),(10,64),(92,62)],],
 '5' => &[&[(84,6),(18,6),(14,46),(64,42),(88,62),(78,88),(46,96),(14,86)],],
 '6' => &[&[(78,12),(44,5),(16,32),(12,72),(34,95),(72,94),(88,72),(72,48),(34,48),(14,64)],],
 '7' => &[&[(10,6),(90,5),(36,96)],],
 '8' => &[&[(50,46),(22,36),(20,14),(50,4),(80,16),(76,38),(50,46),(16,62),(18,86),(52,96),(84,84),(82,60),(50,46)],],
 '9' => &[&[(84,36),(64,52),(28,50),(14,28),(32,6),(68,6),(86,28),(80,74),(52,95),(22,90)],],
 '!' => &[&[(50,4),(49,68)],&[(47,87),(53,95)],],
 '?' => &[&[(18,24),(44,4),(78,10),(86,32),(66,50),(48,58),(48,72)],&[(47,88),(53,95)],],
 '.' => &[&[(44,85),(56,94)],],
 ',' => &[&[(54,80),(42,102)],],
 ':' => &[&[(46,26),(54,34)],&[(46,74),(54,82)],],
 '-' => &[&[(16,52),(84,50)],],
 '\'' => &[&[(52,5),(42,32)],],
 '/' => &[&[(82,6),(18,94)],],
 '%' => &[&[(84,8),(16,92)],&[(24,14),(12,26),(26,36),(36,22),(24,14)],&[(76,66),(64,78),(78,88),(88,74),(76,66)],],
 '+' => &[&[(50,18),(50,82)],&[(18,50),(82,50)],],
 '=' => &[&[(16,36),(84,35)],&[(16,64),(84,63)],],
 '·' => &[&[(44,46),(56,54)],],
 '&' => &[&[(88,88),(24,32),(28,10),(54,6),(68,22),(22,62),(16,84),(44,95),(88,56)],],
 '[' => &[&[(70,6),(32,6),(32,94),(70,94)],],
 ']' => &[&[(30,6),(68,6),(68,94),(30,94)],],
 '(' => &[&[(68,6),(34,34),(34,66),(68,94)],],
 ')' => &[&[(32,6),(66,34),(66,66),(32,94)],],
 '$' => &[&[(82,20),(56,8),(24,16),(18,34),(42,48),(76,58),(82,78),(58,90),(20,84)],&[(50,2),(48,98)],],
 _=>&[] } }

// Contours on the hot path fit on the stack. Long ornamental strokes can spill.
struct Contour {
    small: [Pt; 96],
    n: usize,
    long: Vec<Pt>,
}
impl Contour {
    fn new() -> Self {
        Self {
            small: [(0., 0.); 96],
            n: 0,
            long: Vec::new(),
        }
    }
    fn push(&mut self, v: Pt) {
        if self.n < 96 {
            self.small[self.n] = v
        } else {
            if self.n == 96 {
                self.long.extend_from_slice(&self.small)
            }
            self.long.push(v)
        }
        self.n += 1
    }
    fn clear(&mut self) {
        self.n = 0;
        self.long.clear()
    }
}
impl std::ops::Deref for Contour {
    type Target = [Pt];
    fn deref(&self) -> &[Pt] {
        if self.n > 96 {
            &self.long
        } else {
            &self.small[..self.n]
        }
    }
}

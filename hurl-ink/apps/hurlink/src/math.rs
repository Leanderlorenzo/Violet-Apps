use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V {
    pub x: f32,
    pub y: f32,
}
pub const fn v(x: f32, y: f32) -> V {
    V { x, y }
}
pub const O: V = v(0., 0.);
impl Add for V {
    type Output = V;
    fn add(self, b: V) -> V {
        v(self.x + b.x, self.y + b.y)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, b: V) -> V {
        v(self.x - b.x, self.y - b.y)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, b: f32) -> V {
        v(self.x * b, self.y * b)
    }
}
impl Neg for V {
    type Output = V;
    fn neg(self) -> V {
        v(-self.x, -self.y)
    }
}
impl AddAssign for V {
    fn add_assign(&mut self, b: V) {
        *self = *self + b
    }
}
impl SubAssign for V {
    fn sub_assign(&mut self, b: V) {
        *self = *self - b
    }
}
impl V {
    pub fn dot(self, b: V) -> f32 {
        self.x * b.x + self.y * b.y
    }
    pub fn len2(self) -> f32 {
        self.dot(self)
    }
    pub fn len(self) -> f32 {
        self.len2().sqrt()
    }
    pub fn unit(self) -> V {
        self * (1. / self.len().max(0.00001))
    }
    pub fn clamp(self, m: f32) -> V {
        if self.len2() > m * m {
            self.unit() * m
        } else {
            self
        }
    }
    pub fn perp(self) -> V {
        v(-self.y, self.x)
    }
    pub fn rot(self, a: V) -> V {
        self * a.x + self.perp() * a.y
    }
    pub fn dir(t: f32) -> V {
        let (s, c) = t.sin_cos();
        v(c, s)
    }
    pub fn to(self, t: V, f: f32) -> V {
        self + (t - self) * f
    }

    pub fn turn(self, t: V, r: f32) -> V {
        self.rot(V::dir(self.perp().dot(t).atan2(self.dot(t)).clamp(-r, r)))
    }
}
pub fn ease(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
pub fn near_seg(p: V, a: V, b: V) -> V {
    let ab = b - a;
    a + ab * ((p - a).dot(ab) / ab.len2().max(0.001)).clamp(0., 1.)
}
pub fn ray_circle(p: V, d: V, b: V, r: f32) -> f32 {
    let q = b - p;
    let t = q.dot(d);
    let h = r * r - q.perp().dot(d).powi(2);
    if h < 0. || t < -r {
        1e5
    } else {
        let h = h.sqrt();
        if t + h < 0. {
            1e5
        } else {
            (t - h).max(0.)
        }
    }
}
pub struct Rng(pub u32);
impl Rng {
    pub fn word(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    pub fn f(&mut self) -> f32 {
        (self.word() >> 8) as f32 * (1. / 16777216.)
    }
    pub fn range(&mut self, l: f32, r: f32) -> f32 {
        l + (r - l) * self.f()
    }
    pub fn dir(&mut self) -> V {
        V::dir(self.f() * std::f32::consts::TAU)
    }
}

// The maze's long axis (+x) runs up the phone. Keep all input and
// HUD locations in portrait coordinates, independent of pixel density.
pub const W: usize = 360;
pub const MAP_Y: f32 = 59.;
pub const AMMO_INSET: f32 = 44.;
pub fn view_center(height: f32) -> V {
    v(W as f32 * 0.5, height * 0.55)
}
pub fn world_to_display(d: V) -> V {
    -d.perp()
}
pub fn display_to_world(d: V) -> V {
    d.perp()
}

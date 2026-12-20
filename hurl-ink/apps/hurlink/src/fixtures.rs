use super::*;

impl View {
    // Sparse pencil seams at full resolution. The tiles have no light of
    // their own. A grazing beam picks out a narrow lip on the white side.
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
            let mut point =
                self.pivot + (v((lo * d) as f32 + 0.5, y as f32 + 0.5) - self.trans * k).rot(step);
            for px in &mut self.pixels[y * stride + lo * d..y * stride + hi * d] {
                let p = point;
                point += step;
                if *px == 0xff000000 || wet(*px) {
                    continue;
                }
                let white = white_bay(self.stage, p);
                let pitch = if white { 83. } else { 172. };
                let a = (p.x + 13.).rem_euclid(pitch) - pitch * 0.5;
                let b = (p.y - 14.).rem_euclid(pitch) - pitch * 0.5;
                let j = if a.abs() < b.abs() { a } else { b };
                if j.abs() > 2.1 {
                    continue;
                }
                let rough = self.stock.tooth(p.x * 0.44, p.y * 0.44);
                let offset = j + rough * if white { 0.14 } else { 0.38 };
                let edge = ease(0.5 + (0.41 - offset.abs()) * k);
                let lip = ease(0.5 + (0.32 - (offset - 0.85).abs()) * k);
                let value = luma(*px) as f32;
                let strength = if white { 0.26 } else { 0.155 + 0.08 * rough };
                *px = tint(*px, (value * strength * (0.35 * lip - edge)).round() as i32);
            }
        }
    }
}

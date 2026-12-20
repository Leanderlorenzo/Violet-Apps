//! Deterministic strafe controller. Only supplies movement directions.
use crate::range::*;
pub fn decide(f: &Fight) -> V {
    let cost = |p: V| {
        let mut risk = (p - f.camera).len() * 0.0004;
        if f.terrain.trace(f.hero, p, 34.).is_some() {
            risk += 12.
        }
        for r in &f.patch.roots {
            let v = p + crate::plant::BOOTS - r.at;
            if v.0.abs() < 195. && v.1.abs() < 195. && !r.resting {
                risk += ((195. - v.len()) / 19.).max(0.)
            }
        }
        for e in &f.foes {
            if !e.active() || !f.revealed(e.p) {
                continue;
            }
            let d = (p - e.p).len();
            let space = e.radius() + 53.;
            if e.wind > 0. || e.dash > 0. {
                let urgency = if e.wind > 0.45 { 0.22 } else { 1. };
                let mut near = d;
                for i in 1..=5 {
                    let step = i as f32 * (if e.dash > 0. { 36. } else { 48. });
                    near = near.min((p - e.p - e.dir * step).len())
                }
                let zone = if e.k >= 7 { space + 65. } else { space + 24. };
                risk += ((zone - near) / 36.).max(0.) * urgency;
                if e.k >= 7 {
                    risk += ((195. - d) / 60.).max(0.) * urgency
                }
            } else if f.reload > 0. {
                risk += ((space + 95. - d) / 88.).max(0.)
            }
        }
        risk
    };
    let mut best = cost(f.hero);
    let mut input = ZERO;
    if best < 0.06 || f.safe > 0.38 {
        return input;
    }
    for j in 0..12 {
        let dir = V::dir(j as f32 * 0.5236);
        let val = cost(f.hero + dir * 88.) + if f.reload > 0. { 0.07 } else { 0.74 };
        if val < best {
            best = val;
            input = dir
        }
    }
    input
}

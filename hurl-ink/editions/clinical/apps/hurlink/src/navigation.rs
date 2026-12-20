// A tap names a point in the scene. Reserve enough clearance for the whole
// body. Doors are hinged and open on contact, so only walls and intact
// stones take part in the search.
use crate::{game::*, math::*, world::*};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

const CELL: f32 = 8.;
fn open(w: &World, p: V, r: f32) -> bool {
    !w.walls.iter().any(|wall| wall.push(p, r).len2() > 0.001)
        && !w
            .rocks
            .iter()
            .any(|rock| rock.live && (rock.p - p).len2() < (rock.radius + r).powi(2))
}

fn clear(w: &World, a: V, b: V) -> bool {
    let count = ((a - b).len() / 4.).ceil().max(1.) as usize;
    (1..=count).all(|k| open(w, a.to(b, k as f32 / count as f32), 15.35))
}

#[derive(Default)]
pub struct Trip {
    // Last element is the next corner, so rounding one doesn't move memory.
    waypoints: Vec<V>,
    best: f32,
    stalled: f32,
}

impl Trip {
    pub fn clear(&mut self) {
        self.waypoints.clear();
        self.best = f32::MAX;
        self.stalled = 0.;
    }
    pub fn plan(&mut self, w: &World, start: V, dest: V) {
        self.clear();
        if clear(w, start, dest) {
            self.waypoints.push(dest);
            return;
        }
        // Eight-way Dijkstra search in a local rectangle. If the requested
        // point is inside rock or behind a sealed wall, retain the nearest
        // reachable point. Bound detours so taps can't send us off screen.
        let target = (dest - start).clamp(620.);
        let dx = (target.x / CELL).round() as i32;
        let dy = (target.y / CELL).round() as i32;
        let width = dx.unsigned_abs() as usize + 29;
        let height = dy.unsigned_abs() as usize + 29;
        let x0 = 14 + (-dx).max(0) as usize;
        let y0 = 14 + (-dy).max(0) as usize;
        let position = |k: usize| {
            start
                + v(
                    (k % width) as f32 - x0 as f32,
                    (k / width) as f32 - y0 as f32,
                ) * CELL
        };
        let source = y0 * width + x0;
        let mut costs = vec![u32::MAX; width * height];
        let mut parent = vec![source; width * height];
        let mut heap = BinaryHeap::new();
        let limit = ((target.len() * 1.85 + 75.) * 10. / CELL) as u32;
        costs[source] = 0;
        heap.push(Reverse((0u32, source)));
        let mut end = source;
        let mut nearest = target.len2();
        while let Some(Reverse((cost, k))) = heap.pop() {
            if cost != costs[k] || cost > limit {
                continue;
            }
            let a = position(k);
            let diff = (a - dest).len2();
            if diff < nearest {
                nearest = diff;
                end = k;
                if diff <= (CELL * 0.72).powi(2) {
                    break;
                }
            }
            if k % width == 0 || k % width == width - 1 || k < width || k >= width * (height - 1) {
                continue;
            }
            for j in [
                k - width - 1,
                k - width,
                k - width + 1,
                k - 1,
                k + 1,
                k + width - 1,
                k + width,
                k + width + 1,
            ] {
                let d = k.abs_diff(j);
                let next = cost + if d == 1 || d == width { 10 } else { 14 };
                if costs[j] <= next {
                    continue;
                }
                let b = position(j);
                if !open(w, b, 16.5) {
                    costs[j] = 0;
                    continue;
                }
                if !open(w, a.to(b, 0.5), 15.3) {
                    continue;
                }
                costs[j] = next;
                parent[j] = k;
                heap.push(Reverse((next, j)));
            }
        }
        // Straighten the recovered path to avoid grid-shaped footwork.
        let mut path = Vec::new();
        if nearest <= CELL * CELL * 4. && clear(w, position(end), dest) {
            path.push(dest);
        }
        while end != source {
            path.push(position(end));
            end = parent[end];
        }
        let mut at = start;
        while !path.is_empty() {
            let last = path.len() - 1;
            let j = (0..last).find(|&i| clear(w, at, path[i])).unwrap_or(last);
            at = path[j];
            self.waypoints.push(at);
            path.truncate(j);
        }
        self.waypoints.reverse();
    }
    pub fn follow(&mut self, g: &Game, dt: f32) -> V {
        let p = &g.player;
        while let Some(&goal) = self.waypoints.last() {
            let delta = goal - p.p;
            let dist = delta.len();
            let last = self.waypoints.len() == 1;
            let stop = if last { 3.1 } else { 8. };
            if dist <= stop {
                self.waypoints.pop();
                self.best = f32::MAX;
                self.stalled = 0.;
                continue;
            }
            if dist + 0.6 < self.best {
                self.best = dist;
                self.stalled = 0.;
            } else {
                self.stalled += dt;
            }
            if self.stalled > 0.42 {
                self.clear();
                return O;
            }
            // Brake into the final footfall, allowing for momentum and
            // the next display interval, without turning back at the end.
            let along = p.vel.dot(delta.unit()).max(0.);
            if last && dist <= 3.1 + along * (0.022 + dt * 0.33) {
                self.clear();
                return O;
            }
            let speed = if last {
                (dist / 27.).clamp(0.14, 1.)
            } else {
                (dist / 21.).clamp(0.47, 1.)
            };
            return delta.unit() * speed;
        }
        O
    }
}

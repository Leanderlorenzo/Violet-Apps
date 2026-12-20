use crate::{game::*, math::*, navigation::Trip};

#[derive(Default)]
struct Finger {
    id: Option<i32>,
    start: V,
    point: V,
    age: f32,
    pressed: bool,
    lifted: bool,
    dragged: bool,
}
impl Finger {
    fn down(&mut self, id: i32, pt: V) {
        *self = Self {
            id: Some(id),
            start: pt,
            point: pt,
            pressed: true,
            ..Default::default()
        };
    }
    fn update(&mut self, kind: i32, pt: V) {
        self.point = pt;
        self.dragged |= (pt - self.start).len2() > 10. * 10.;
        if kind == 3 {
            self.lifted = true;
            self.id = None;
        }
    }
    fn tracking(&self) -> bool {
        self.dragged || self.age >= 0.26
    }
    fn finish_frame(&mut self, dt: f32) {
        // The first frame can include an idle wait before touchdown. Don't
        // charge all of that time against the short tap window.
        self.age += if self.pressed { dt.min(0.008) } else { dt };
        self.pressed = false;
        self.lifted = false;
    }
}

#[derive(Default)]
pub struct Controls {
    primary: Finger,
    secondary: Finger,
    trip: Trip,
    action: u8,
    point: Option<V>,
    last_clock: f32,
    last_stage: u8,
}
pub fn scene_point(g: &Game, screen: V, height: f32) -> V {
    let c = &g.cam;
    c.pos
        + c.shock
        + c.jolt
        + display_to_world(screen - view_center(height)).rot(V::dir(-c.tilt)) * (1. / (1. + c.zoom))
}
impl Controls {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn touching(&self) -> bool {
        self.primary.id.is_some() || self.secondary.id.is_some()
    }
    pub fn event(&mut self, id: i32, kind: i32, p: V, height: f32) {
        let p = v(p.x.clamp(0., W as f32), p.y.clamp(0., height));
        if kind == 4 {
            *self = Self::default();
        } else if self.primary.id == Some(id) {
            self.primary.update(kind, p);
        } else if self.secondary.id == Some(id) {
            self.secondary.update(kind, p);
        } else if kind == 1 {
            if self.primary.id.is_none() {
                self.primary.down(id, p)
            } else if self.secondary.id.is_none() {
                self.secondary.down(id, p)
            }
        }
    }
    pub fn read(&mut self, g: &Game, dt: f32, height: f32) -> Input {
        if g.death > 0.
            || g.win > 0.
            || self.last_clock > g.clock
            || (self.last_clock > 0. && self.last_stage != g.stage)
        {
            *self = Self::default();
            return Input::default();
        }
        self.last_stage = g.stage;
        self.last_clock = g.clock;
        let center = view_center(height);
        let p = &mut self.primary;
        let mut input = Input::default();
        if p.pressed {
            // Invert exactly the view that was on screen at touchdown.
            // A tap keeps this world position even as the camera follows.
            let scene = scene_point(g, p.start, height);
            let wall = g.player.beast && g.on_wall(scene);
            self.action = if (p.start.y - MAP_Y).abs() < 21.
                && (p.start.x - center.x).abs() < 38.
                && !g.active
            {
                8
            } else if (p.start.y - (height - AMMO_INSET)).abs() < 26.
                && (p.start.x - center.x).abs() < 55.
            {
                5
            } else if (scene - g.player.p).len() < 20. && !wall {
                6
            } else {
                0
            };
            self.point = None;
            self.trip.clear();
            if self.action == 0 && !p.tracking() && !g.player.beast {
                // An explicit fixture tap stays in place to keep it usable on a phone.
                if let Some(item) = g.world.rocks.iter().find(|r| {
                    r.live
                        && {
                            // On tall fixtures a finger may land on the projected cap.
                            let high = match r.kind {
                                crate::world::Fixture::Glass => 26.,
                                crate::world::Fixture::Still => 14.,
                                _ => 9.,
                            };
                            let lid = r.p + (r.p - g.player.p) * 0.03 + v(high, 0.);
                            (near_seg(scene, r.p, lid) - scene).len() < r.radius + 3.
                        }
                        && (r.p - g.player.p).len() < g.player.gun.beam().2
                        && g.world.clear(
                            g.player.p,
                            r.p - (r.p - g.player.p).unit() * (r.radius + 0.5),
                        )
                }) {
                    self.point = Some(item.p);
                }
            }
            if self.action == 0 && g.player.beast && !p.tracking() && (wall || g.can_redirect()) {
                self.point = Some(scene);
            }
            if self.action == 0 && self.point.is_none() && !p.tracking() {
                self.trip.plan(&g.world, g.player.p, scene)
            }
        }
        if (p.id.is_some() || p.lifted) && p.tracking() && (p.dragged || self.action != 8) {
            self.trip.clear();
            if !p.lifted {
                // A sustained contact steers in screen space. Use only the
                // slow camera offset so impacts don't jolt the steering.
                let offset = display_to_world(p.point - center) + g.cam.bias;
                input.walk = offset.unit() * ((offset.len() - 11.) / 43.).clamp(0., 1.);
            }
        } else {
            input.choosing_landing = p.id.is_some() && self.point.is_some() && g.player.beast;
            if p.lifted {
                input.select = self.action;
                input.point = self.point.take();
                if g.player.beast && self.action == 5 {
                    input.trigger = true;
                }
            }
            if g.player.leap.victim.is_none() && !g.player.leap.hop {
                input.walk = self.trip.follow(g, dt);
            }
        }
        p.finish_frame(dt);

        // Optional second contact can look around without changing the
        // primary finger's destination. A quick second tap cycles equipment.
        let a = &mut self.secondary;
        if a.lifted && !a.tracking() {
            input.select = 4;
        }
        if a.id.is_some() && a.tracking() {
            if a.dragged {
                let movement = a.point - a.start;
                a.start = a.point - movement.clamp(44.);
                if movement.len() > 4. {
                    input.aim = display_to_world(movement.unit());
                }
            } else {
                input.aim = (display_to_world(a.point - center) + g.cam.bias).unit();
            }
        }
        a.finish_frame(dt);
        input
    }
}

// Some Violet emulator builds split an uninterrupted moving contact across
// consecutive samples. Merge only nearby continuations of the same slot.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub struct Contacts(Vec<(i32, V, f32)>);
#[cfg(not(target_arch = "wasm32"))]
impl Contacts {
    pub fn event(&mut self, c: &mut Controls, now: f32, id: i32, phase: i32, p: V, height: f32) {
        if let Some(j) = self.0.iter().position(|a| a.0 == id) {
            let (_, old, limit) = self.0.swap_remove(j);
            if phase < 3 && now < limit && (old - p).len() < 25. {
                c.event(id, 2, p, height);
                return;
            }
            c.event(id, 3, old, height);
        }
        if phase == 3 {
            self.0.push((id, p, now + 0.036))
        } else {
            c.event(id, phase, p, height)
        }
    }
    pub fn flush(&mut self, c: &mut Controls, now: f32, height: f32) {
        self.0.retain(|&(id, point, limit)| {
            if now < limit {
                return true;
            }
            c.event(id, 3, point, height);
            false
        })
    }
}

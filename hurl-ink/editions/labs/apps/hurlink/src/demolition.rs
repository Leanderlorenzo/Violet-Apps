use super::*;

// Rigid scraps keep their own vertical momentum, yaw and roll, even in hit stop.
pub struct Fragment {
    pub p: V,
    pub vel: V,
    pub z: f32,
    pub vz: f32,
    pub yaw: f32,
    pub spin: f32,
    pub roll: f32,
    pub radius: f32,
    pub glass: bool,
    pub paint: u32,
    pub age: f32,
}
impl Game {
    pub(super) fn fracture(&mut self, id: usize, d: V, force: bool) {
        let r = &mut self.world.rocks[id];
        if !r.live || r.fuel {
            return;
        }
        let glass = matches!(r.kind, Fixture::Glass | Fixture::Still | Fixture::Bench);
        let break_now = force || r.cracked || r.kind == Fixture::Glass;
        r.cracked = true;
        r.live = !break_now;
        if break_now {
            r.broken_at = self.clock;
        }
        let (p, rad) = (r.p, r.radius);
        let mut rand = Rng(r.seed ^ if break_now { 0x93740b37 } else { 0x37adcda8 });
        self.audio.at(
            if glass {
                Sound::Shatter
            } else {
                Sound::Clatter
            },
            p - self.player.p,
            if break_now { 0.95 } else { 0.57 },
        );
        self.cam.punch(d, if break_now { 0.123 } else { 0.042 });
        for i in 0..if break_now { 25 } else { 8 } {
            let plate = break_now && i < 4;
            let dir = rand.dir();
            let vel = (dir + d * if plate { 0.7 } else { 0.42 })
                * rand.range(54., if plate { 138. } else { 249. });
            let radius = if plate {
                rand.range(4.3, 8.6)
            } else {
                rand.range(0.9, 3.9)
            };
            let material = if glass && !plate {
                0xffd4eee3
            } else {
                [0xff3f4541, 0xfff9f6ea, 0xffaaa79a, 0xffcb6428][i % 4]
            };
            self.fragments.push(Fragment {
                p: if break_now {
                    p + dir * rand.range(0., rad * 0.68)
                } else {
                    p - d * (rad + 2.) + dir * 3.
                },
                vel,
                z: rand.range(6., 17.),
                vz: rand.range(38., if plate { 86. } else { 141. }),
                yaw: rand.range(-3., 3.),
                spin: rand.range(-19., 19.),
                roll: 0.,
                radius,
                glass: glass && !plate,
                paint: material,
                age: 0.,
            });
        }
        if self.fragments.len() > 400 {
            self.fragments.drain(..self.fragments.len() - 400);
        }
    }
    pub(super) fn shock_fittings(&mut self, p: V) {
        for id in 0..self.world.rocks.len() {
            let r = &self.world.rocks[id];
            let delta = r.p - p;
            if !r.live || r.fuel || delta.len() > 125. + r.radius {
                continue;
            }
            let dir = delta.unit();
            if self.world.clear(p, r.p - dir * (r.radius + 1.)) {
                self.fracture(id, dir, true);
            }
        }
        for door in &mut self.world.doors {
            let mid = door.pivot.to(door.end(), 0.5);
            if (mid - p).len() < 116. {
                door.kick(mid, (mid - p).unit() * 340.);
            }
        }
        for f in &mut self.fragments {
            let v = f.p - p;
            let force = ease(1. - v.len() / 138.);
            if force > 0. {
                f.vel += v.unit() * (143. * force);
                f.vz += 83. * force;
            }
        }
    }
    pub(super) fn settle_fragments(&mut self) {
        let mut ping = None;
        for f in &mut self.fragments {
            f.age += STEP;
            if f.vz == 0. && f.z == 0. && f.vel.len2() < 0.8 {
                continue;
            }
            let next = f.p + f.vel * STEP;
            let radius = f.radius * 0.42;
            let mut landed = self.world.resolve(next, radius);
            for door in &self.world.doors {
                let q = landed - near_seg(landed, door.pivot, door.end());
                if q.len2() < (radius + 1.).powi(2) {
                    landed += q.unit() * (radius + 1. - q.len());
                }
            }
            let n = (landed - next).unit();
            if f.vel.dot(n) < 0. {
                f.vel -= n * (1.46 * f.vel.dot(n));
                f.spin *= -0.58;
            }
            f.p = landed;
            f.yaw += f.spin * STEP;
            f.z += f.vz * STEP;
            if f.z > 0. {
                f.roll += f.spin * STEP * 1.21;
                f.vz -= 503. * STEP;
                f.vel = f.vel * (1. - STEP * 1.4);
            } else {
                f.z = 0.;
                if f.vz < -83. && f.radius > 4. {
                    ping = Some(f.p);
                }
                f.vz = if f.vz < -39. {
                    -f.vz * if f.glass { 0.38 } else { 0.27 }
                } else {
                    0.
                };
                f.vel = f.vel * (1. - STEP * 9.7);
                f.spin *= 0.87;
                f.roll *= 0.5;
            }
        }
        if let Some(at) = ping {
            self.audio.at(Sound::Stone, at - self.player.p, 0.22);
        }
    }
    // Lab staff shuttle between stations, then
    // retreat along the aisle when something breaks or the player rushes in.
    pub(super) fn staff_step(&mut self, dt: f32) {
        for j in 0..self.guards.len() {
            let mut s = self.guards[j];
            let Some(mut route) = s.routine else { continue };
            if s.state == State::Gone
                || s.stun > 0.
                || (self.player.beast
                    && self.player.leap.victim == Some(j)
                    && self.player.leap.timer >= self.player.leap.lock_time())
            {
                continue;
            }
            let away = s.p - self.player.p;
            let startled = self.active
                && (away.len() < 88.
                    || self
                        .traces
                        .iter()
                        .any(|t| (near_seg(s.p, t.start, t.end) - s.p).len() < 109.)
                    || self
                        .fragments
                        .iter()
                        .rev()
                        .take(24)
                        .any(|f| f.age < 0.14 && (s.p - f.p).len() < 142.));
            if startled {
                route.alarm = 1.32;
            }
            route.alarm = (route.alarm - dt).max(0.);
            route.pause = (route.pause - dt).max(0.);
            let goal = if route.returning {
                route.home
            } else {
                route.away
            };
            let offset = goal - s.p;
            if route.alarm <= 0. && offset.len() < 5. {
                route.returning = !route.returning;
                route.pause = 1.3 + 0.6 * (j as f32).sin();
            }
            let mut wanted = if route.alarm > 0. {
                away.unit() * 89.
            } else if route.pause > 0. {
                O
            } else {
                offset.unit() * ((27. + (j % 4) as f32 * 3.).min(offset.len() * 3.8))
            };
            for guard in &self.guards {
                let q = s.p - guard.p;
                if guard.routine.is_none() && guard.state != State::Gone && q.len2() < 38. * 38. {
                    wanted += q.unit() * (38. - q.len()) * 2.;
                }
            }
            // Pass on the right when two walking routes cross. A second,
            // shorter-range correction keeps stationary workers separate.
            for (k, peer) in self.guards.iter().enumerate() {
                if j == k || peer.state == State::Gone || peer.routine.is_none() {
                    continue;
                }
                let q = s.p - peer.p;
                if q.len2() > 55. * 55. {
                    continue;
                }
                let gap = q.len();
                wanted += q.unit() * ((35. - gap).max(0.) * 4.);
                if wanted.dot(q) < 0. {
                    wanted += q.unit().perp() * ((50. - gap).max(0.) * 1.27);
                }
            }
            let probe = s.p + wanted.unit() * 18.;
            let steer = self.world.resolve(probe, 12.) - probe;
            if steer.len2() > 0.01 {
                let n = steer.unit();
                let side = if n.perp().dot(wanted) > 0. { 1. } else { -1. };
                wanted += n.perp() * side * 33. + n * 18.;
            }
            s.vel = s.vel.to(wanted, ease((dt * 11.).sqrt()));
            let mut p = self.world.resolve(s.p + s.vel * dt, 11.);
            for door in &self.world.doors {
                let q = p - near_seg(p, door.pivot, door.end());
                if q.len2() < 144. {
                    p += q.unit() * (12. - q.len());
                }
            }
            for (k, peer) in self.guards.iter().enumerate() {
                if j == k || peer.state == State::Gone || peer.routine.is_none() {
                    continue;
                }
                let gap = p - peer.p;
                if gap.len2() < 26. * 26. {
                    p = self.world.resolve(p + gap.unit() * (26. - gap.len()), 11.);
                }
            }
            s.stride += (s.p - p).len() * 0.159;
            s.p = p;
            if s.vel.len() > 2. {
                s.face = s.face.turn(s.vel.unit(), dt * 5.6).unit();
            }
            s.routine = Some(route);
            self.guards[j] = s;
        }
    }
}

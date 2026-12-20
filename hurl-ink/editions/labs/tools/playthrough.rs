//! Capture a run using just the public player inputs. There are no game-state
//! edits, alternate camera moves or prerecorded images in this capture.
#![allow(dead_code)]
#[path = "../apps/hurlink/src/actors.rs"]
mod actors;
#[path = "../apps/hurlink/src/audio.rs"]
mod audio;
#[path = "../apps/hurlink/src/effects.rs"]
mod effects;
#[path = "../apps/hurlink/src/game.rs"]
mod game;
#[path = "../apps/hurlink/src/material.rs"]
mod material;
#[path = "../apps/hurlink/src/math.rs"]
mod math;
#[path = "../apps/hurlink/src/render.rs"]
mod render;
#[path = "../apps/hurlink/src/world.rs"]
mod world;
use game::*;
use math::*;
use render::*;
use std::io::Write;

#[path = "../apps/hurlink/src/controls.rs"]
mod controls;
#[path = "../apps/hurlink/src/figure.rs"]
mod figure;
#[path = "../apps/hurlink/src/light.rs"]
mod light;
#[path = "../apps/hurlink/src/navigation.rs"]
mod navigation;
use controls::Controls;
use std::collections::VecDeque;

// Mark a walking path for the tester. The actual run below uses the same
// touch events or movement keys as the game. No teleports or stat changes.
fn route(g: &Game) -> Vec<V> {
    const W: usize = 340;
    const H: usize = 194;
    let pt = |k: usize| v((k % W) as f32 * 13. - 130., (k / W) as f32 * 13. - 520.);
    let idx =
        |p: V| ((p.y + 520.) / 13.).round() as usize * W + ((p.x + 130.) / 13.).round() as usize;
    let open = |p: V| {
        (g.world.resolve(p, 18.) - p).len() < 0.05
            && !g.world.doors.iter().any(|d| (p - d.pivot).len() < 37.)
    };
    let origin = idx(g.player.p);
    let mut prev = vec![usize::MAX; W * H];
    let mut q = VecDeque::new();
    q.push_back(origin);
    prev[origin] = origin;
    while let Some(at) = q.pop_front() {
        let p = pt(at);
        if p.x > g.world.exit.x + 16. && (p.y - g.world.exit.y).abs() < 23. {
            let mut path = vec![p];
            let mut k = at;
            while k != origin {
                k = prev[k];
                path.push(pt(k));
            }
            path.reverse();
            return path;
        }
        if at < W || at >= W * (H - 1) || at % W == 0 || at % W == W - 1 {
            continue;
        }
        for k in [
            at + 1,
            at + W,
            at - W,
            at - 1,
            at + W + 1,
            at - W + 1,
            at + W - 1,
            at - W - 1,
        ] {
            if prev[k] != usize::MAX {
                continue;
            }
            let dest = pt(k);
            if !open(dest) {
                prev[k] = 0;
                continue;
            }
            if !open(p.to(dest, 0.5)) {
                continue;
            }
            prev[k] = at;
            q.push_back(k);
        }
    }
    panic!("no route to {:?}", g.world.exit);
}
fn capture(view: &mut View, g: &Game, buf: &mut Vec<u8>, out: &mut impl Write) {
    view.draw(g);
    buf.resize(view.pixels.len() * 4, 0);
    for (p, b) in view.pixels.iter().zip(buf.chunks_exact_mut(4)) {
        b.copy_from_slice(&p.to_le_bytes());
    }
    out.write_all(buf).unwrap();
}
fn main() {
    let has = |flag: &str| std::env::args().any(|s| s == flag);
    let one = has("--touch");
    let video = has("--video");
    let ape = has("--creature");
    let pcm_path = if ape {
        "target/Creature.pcm"
    } else {
        "target/Hurl.pcm"
    };
    let mut soundtrack =
        video.then(|| std::io::BufWriter::new(std::fs::File::create(pcm_path).unwrap()));
    let mut view = View::new(800);
    view.density = 3;
    let mut data = Vec::new();
    let mut out = std::io::stdout().lock();
    // Show the new laboratories first. Full runs follow the normal map order.
    let preview_only = video && !has("--full");
    for index in 0..world::MAPS {
        let level = if preview_only {
            (index + 3) % world::MAPS
        } else {
            index
        };
        let mut g = Game::new(level);
        let mut mixer = video.then(audio::mix::Mixer::new);
        let mut stereo = [0.; 1600];
        let mut bytes = [0u8; 3200];
        g.player.beast = ape;
        let mut c = Controls::default();
        let path = route(&g);
        // Show two taps on the first vessel and one on the glass partition.
        // Use the live camera at each tap, including recoil and parallax.
        if preview_only && one && !ape && (level == 3 || level == 5) {
            for frame in 0..if level == 3 { 113 } else { 70 } {
                if frame == 26 || (frame == 56 && level == 3) {
                    let at = if level == 3 {
                        v(502., 269.)
                    } else {
                        v(589., 192.)
                    };
                    let pos = view_center(800.)
                        + world_to_display(
                            (at - g.cam.pos - g.cam.shock - g.cam.jolt).rot(V::dir(g.cam.tilt)),
                        ) * (1. + g.cam.zoom);
                    c.event(2, 1, pos, 800.);
                    c.event(2, 3, pos, 800.);
                }
                let input = c.read(&g, 1. / 60., 800.);
                g.advance(1. / 60., input);
                let m = mixer.as_mut().unwrap();
                for &cue in &g.audio.cues {
                    m.play(cue);
                }
                m.pcm(&mut stereo, &mut bytes);
                soundtrack.as_mut().unwrap().write_all(&bytes).unwrap();
                capture(&mut view, &g, &mut data, &mut out);
            }
            assert!(g.fragments.len() >= 20);
        }
        let mut next = 0;
        let mut last = 0;
        let mut reloads = 0;
        let mut time = 0;
        let mut pointer_down = false;
        let mut dodge = O;
        let mut held = O;
        let mut until = 0;
        let mut sidesteps = 0;
        for f in 0..6000 {
            let pos = g.player.p;
            let mut i = Input::default();
            if f >= 24 {
                let closest = (next..(next + 12).min(path.len()))
                    .min_by_key(|&k| (path[k] - pos).len2() as i32)
                    .unwrap();
                if closest > next && (path[next] - pos).len() > 37. {
                    next = closest;
                    last = f;
                }
                while next + 1 < path.len() && (path[next] - pos).len() < 24. {
                    next += 1;
                    last = f;
                }
                let mut goal = path[next];
                for x in next + 1..(next + 7).min(path.len()) {
                    if (1..=9).any(|j| {
                        let p = pos.to(path[x], j as f32 / 9.);
                        (p - g.world.resolve(p, 15.)).len() > 1.3
                    }) {
                        break;
                    }
                    if (path[x] - pos).len() > 53. {
                        break;
                    }
                    goal = path[x];
                }
                let mut dir = (goal - pos).unit();
                // Walk into a visible encounter and keep the light aimed
                // while approaching. Resume the route once the lane is clear.
                let mut reach = 86.;
                if !ape {
                    let nearest = g
                        .guards
                        .iter()
                        .filter(|b| {
                            let q = b.p - pos;
                            b.state == State::Patrol
                                && q.len() < 165.
                                && (dir.dot(q.unit()) > 0.68
                                    || (q.len() < 96.
                                        && (q.unit().dot(g.player.face) > 0.36 || b.wounds > 0)))
                                && g.world.clear(pos, b.p)
                        })
                        .min_by_key(|b| (b.p - pos).len2() as u32);
                    if let Some(b) = nearest {
                        dir = (b.p - pos).unit();
                        reach = if g.player.reload > 0. { 16. } else { 34. };
                    }
                }
                // Follow the light cue like a player would. Make a
                // deliberate diagonal swipe, hold briefly, then cut back.
                // Do not read projectile trajectories or change game state.
                if ape && g.player.leap.victim.is_none() {
                    if f >= until + 18 {
                        if let Some(b) = g.guards.iter().find(|b| {
                            let q = pos - b.p;
                            b.state == State::Patrol
                                && b.warning() > 0.39
                                && q.len() > 122.
                                && q.len() < 310.
                                && q.unit().dot(b.face) > 0.953
                                && g.world.clear(pos, b.p)
                        }) {
                            let side = b.face.perp();
                            let clearance = |d: V| g.world.ray(pos, d, 98.).0;
                            let choose = if clearance(side) > clearance(-side) {
                                side
                            } else {
                                -side
                            };
                            if clearance(choose) > 47. {
                                dodge = (choose * 0.86 - b.face * 0.55).unit();
                                until = f + 19;
                                sidesteps += 1;
                            }
                        }
                    }
                    if f < until {
                        dir = dodge;
                    }
                }
                if ape && g.player.leap.victim.is_some() {
                    // Hold the approach during takeoff, then steer toward
                    // the next opening as the last hit comes through.
                    if g.player.leap.contact == 0 {
                        dir = held;
                    }
                } else {
                    held = dir;
                }
                if one {
                    let spot = view_center(800.) + world_to_display(dir * reach - g.cam.bias);
                    let phase = if pointer_down { 2 } else { 1 };
                    c.event(1, phase, spot, 800.);
                    pointer_down = true;
                    i = c.read(&g, 1. / 60., 800.);
                } else {
                    i.walk = dir * ((reach - 11.) / 43.0f32).min(1.);
                }
            }
            let charging = g.player.reload > 0.;
            g.advance(1. / 60., i);
            if !charging && g.player.reload > 0. {
                reloads += 1;
            }
            if f % 45 == 0 || g.death > 0. {
                eprintln!(
                    "{level}/{f}: {:?} -> {:?} {next}/{} hp{} ammo{} splashes{} fires{}",
                    g.player.p,
                    path[next],
                    path.len(),
                    g.player.hp,
                    g.player.ammo,
                    g.splashes.len(),
                    g.fires.len()
                );
            }
            let scene = match level {
                0 => 0..175,
                1 => 485..580,
                2 => 0..130,
                3 => 0..245,
                4 => 0..241,
                _ => 0..208,
            };
            // Run at exactly 800 stereo frames per game frame. Carry the
            // simulation through skipped scenes for natural ring-out at a cut.
            if let Some(m) = &mut mixer {
                for &cue in &g.audio.cues {
                    m.play(cue)
                }
                m.pcm(&mut stereo, &mut bytes);
            }
            if video && (scene.contains(&f) || !preview_only) {
                // Feather the few milliseconds either side of an edit to
                // avoid a click when the two room tones don't match.
                if preview_only && (scene.end - f == 1 || f == scene.start) {
                    for (j, sample) in bytes.chunks_exact_mut(2).enumerate() {
                        let a = i16::from_le_bytes([sample[0], sample[1]]);
                        let t = (j / 2) as f32 / 799.;
                        let gain = ease(if f == scene.start { t } else { 1. - t });
                        sample.copy_from_slice(&((a as f32 * gain) as i16).to_le_bytes());
                    }
                }
                soundtrack.as_mut().unwrap().write_all(&bytes).unwrap();
                let start = std::time::Instant::now();
                capture(&mut view, &g, &mut data, &mut out);
                time += start.elapsed().as_micros();
                if level == 0 && f == 0 {
                    let file = if ape {
                        "target/creature.bgra"
                    } else {
                        "target/opening.bgra"
                    };
                    std::fs::write(file, &data).unwrap();
                }
            }
            if g.stage != level {
                eprintln!(
                    "Map {} completed in {} frames with {} reloads and {sidesteps} sidesteps. Output {} ms.",
                    level + 1,
                    f + 1,
                    reloads,
                    time / 1000
                );
                break;
            }
            if g.death > 0. || f > last + 270 {
                eprintln!(
                    "Map {} stopped at {:?} facing {:?} trying to reach {:?}",
                    level + 1,
                    g.player.p,
                    g.player.face,
                    path[next]
                );
                break;
            }
        }
        if !has("--diagnose") && !preview_only {
            assert_ne!(g.stage, level);
        }
    }
}

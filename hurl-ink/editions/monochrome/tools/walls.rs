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
fn capture(view: &mut View, g: &Game, buf: &mut Vec<u8>, out: &mut impl Write) {
    view.draw(g);
    buf.resize(view.pixels.len() * 4, 0);
    for (p, b) in view.pixels.iter().zip(buf.chunks_exact_mut(4)) {
        b.copy_from_slice(&p.to_le_bytes());
    }
    out.write_all(buf).unwrap();
}
fn main() {
    let mut g = Game::new(2);
    g.player.beast = true;
    let mut c = Controls::default();
    let mut view = View::new(800);
    view.density = 3;
    let mut out = std::io::stdout().lock();
    let mut data = vec![];
    let mut mixer = audio::mix::Mixer::new();
    let mut stereo = [0.; 1600];
    let mut bytes = [0u8; 3200];
    let film = std::env::args().len() > 1;
    let mut track = film.then(|| std::fs::File::create("target/ride.pcm").unwrap());
    let mut spot = O;
    for f in 0..420 {
        for (when, target) in [
            (22, v(455., 86.)),
            (54, v(400., 185.)),
            (91, v(511., 282.)),
            (115, v(465., 97.)),
            (157, v(515., 289.)),
            (209, g.guards[0].p),
            (292, v(766., 126.)),
            (328, v(626., 244.)),
        ] {
            if f == when {
                let camera = &g.cam;
                spot = view_center(800.)
                    + world_to_display(
                        (target - camera.pos - camera.shock - camera.jolt).rot(V::dir(camera.tilt)),
                    ) * (1. + camera.zoom);
                eprintln!(
                    "src {target:?} actual {:?}",
                    controls::scene_point(&g, spot, 800.)
                );
                eprintln!(" TAP {f}: scene {target:?} => {spot:?}");
                c.event(17, 1, spot, 800.);
            }
            if f == when + 4 {
                c.event(17, 3, spot, 800.);
            }
        }
        let i = c.read(&g, 1. / 60., 800.);
        g.advance(1. / 60., i);
        let a = g.player.leap;
        if f % 18 == 0
            || g.audio.cues.iter().any(|c| {
                matches!(
                    c.sound,
                    audio::Sound::Stone | audio::Sound::Land | audio::Sound::Leap
                )
            })
        {
            eprintln!(
                "{f:3} ({:.1},{:.1}) z{:.2} br{:.2} hp{} face{:.2} guard({:.1},{:.1}) {:?} {:?}",
                g.player.p.x,
                g.player.p.y,
                a.lift,
                a.brace,
                g.player.hp,
                g.player.face.y.atan2(g.player.face.x),
                g.guards[0].p.x,
                g.guards[0].p.y,
                a.victim,
                g.audio.cues.iter().map(|c| c.sound).collect::<Vec<_>>()
            );
        }
        if let Some(track) = track.as_mut() {
            for &cue in &g.audio.cues {
                mixer.play(cue)
            }
            mixer.pcm(&mut stereo, &mut bytes);
            track.write_all(&bytes).unwrap();
            capture(&mut view, &g, &mut data, &mut out)
        }
    }
}

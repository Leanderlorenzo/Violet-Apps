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
fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let arg = |i: usize, n: usize| argv.get(i).and_then(|s| s.parse().ok()).unwrap_or(n);
    let mut g = Game::new(arg(1, 2) as u8);
    let mut vew = View::new(arg(2, 800));
    vew.density = arg(3, 2);
    g.player.beast = arg(4, 0) > 0;
    let mut out = std::io::stdout().lock();
    if arg(6, 0) > 0 {
        g.player.face = V::dir(arg(6, 0) as f32 / 10.);
    }
    let time = std::time::Instant::now();
    for i in 0..=arg(5, 0) {
        if i > 0 && arg(7, 0) == 0 {
            g.advance(
                1. / 60.,
                Input {
                    walk: v(1., 0.),
                    ..Default::default()
                },
            )
        }
        if i + 36 >= arg(5, 0) || arg(7, 0) > 0 {
            vew.draw(&g);
        }
    }
    eprintln!("{:?} player {:?}", time.elapsed(), g.player.p);
    let mut data = vec![];
    for &px in &vew.pixels {
        data.extend_from_slice(&px.to_le_bytes());
    }
    out.write_all(&data).unwrap();
}

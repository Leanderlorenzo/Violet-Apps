use crate::{audio::Sound, controls::*, game::*, math::*, render::*};
const DT: f32 = 1. / 60.;
fn tap(g: &mut Game, c: &mut Controls, h: f32, q: V) {
    c.event(71, 1, q, h);
    c.event(71, 3, q, h);
    let i = c.read(g, DT, h);
    g.advance(DT, i);
}
#[test]
fn ground_and_helmet_projection_invert_during_shake() {
    for stage in 0..3 {
        let mut g = Game::new(stage);
        g.cam.tilt = 0.049;
        g.cam.shock = v(-3., 4.);
        g.cam.zoom = 0.065;
        for h in [560., 800., 900.] {
            for d in [1., 2., 3.] {
                for time in [0., 0.21, 1.6] {
                    g.time = time;
                    let l = Lens::new(&g, h, d);
                    for z in [0., 49., 86.] {
                        for offset in [v(-30., -13.), v(102., 77.), v(455., -136.)] {
                            let p = g.player.p + offset;
                            let q = l.screen(p, z);
                            assert!((l.plane(q, z) - p).len() < 0.002);
                        }
                    }
                }
            }
        }
    }
}
#[test]
fn switch_on_the_suit_and_cycle_the_maps() {
    for h in [560., 800., 900.] {
        let mut g = Game::new(2);
        let mut c = Controls::default();
        let helmet = Lens::new(&g, h, 1.).screen(g.player.p, 51.);
        tap(&mut g, &mut c, h, helmet);
        assert!(g.player.beast);
        assert!(!g.active);
        tap(&mut g, &mut c, h, v(180., MAP_Y));
        assert_eq!(g.stage, 0);
        assert!(g.player.beast);
    }
}
#[test]
fn spire_tip_and_open_ground_are_distinct_targets() {
    let mut g = Game::new(2);
    g.player.beast = true;
    for h in [560., 800., 900.] {
        let l = Lens::new(&g, h, 1.);
        let pillar = l.target(&g, l.screen(v(455., 86.), 135.));
        assert!(
            g.on_wall(pillar) && pillar.x > 400. && pillar.y < 110.,
            "{pillar:?}"
        );
        let open = v(409., 193.);
        assert!((l.target(&g, l.screen(open, 0.)) - open).len() < 0.01);
    }
}
#[test]
fn switchbacks_use_visible_touch_points() {
    for h in [560., 800., 900.] {
        let mut g = Game::new(2);
        g.player.beast = true;
        let mut c = Controls::default();
        let mut places = vec![];
        let mut touch = O;
        for f in 0..230 {
            for (at, dest, z) in [
                (22, v(455., 86.), 45.),
                (54, v(400., 185.), 0.),
                (91, v(511., 282.), 45.),
                (115, v(465., 97.), 45.),
                (157, v(515., 289.), 45.),
            ] {
                if f == at {
                    touch = Lens::new(&g, h, 1.).screen(dest, z);
                    assert!(
                        (0.0..360.).contains(&touch.x) && (0.0..h).contains(&touch.y),
                        "{h} f{f} {touch:?}"
                    );
                    c.event(1, 1, touch, h);
                }
                if f == at + 4 {
                    c.event(1, 3, touch, h);
                }
            }
            let i = c.read(&g, DT, h);
            g.advance(DT, i);
            for cue in &g.audio.cues {
                match cue.sound {
                    Sound::Stone => places.push(if g.player.p.y < 170. { "left" } else { "right" }),
                    Sound::Land => places.push("ground"),
                    _ => {}
                }
            }
        }
        assert_eq!(
            places,
            ["left", "ground", "right", "left", "right"],
            "height {h}"
        );
    }
}
#[test]
fn idle_animation_does_not_move_the_paint_on_the_horizon() {
    let mut view = View::new(560);
    for stage in 0..3 {
        let mut g = Game::new(stage);
        view.draw(&g);
        let a = view.pixels.clone();
        let p = g.player.p;
        for _ in 0..47 {
            g.advance(DT, Input::default());
        }
        view.draw(&g);
        assert_eq!((g.player.p - p).len(), 0.);
        assert_eq!(view.pixels.len(), 360 * 560);
        assert!(view.pixels.iter().all(|p| p >> 24 == 255));
        assert!(!a[..360 * 125].iter().zip(&view.pixels).any(|(x, y)| x != y));
        assert!(a[360 * 310..]
            .iter()
            .zip(&view.pixels[360 * 310..])
            .any(|(x, y)| x != y));
    }
}

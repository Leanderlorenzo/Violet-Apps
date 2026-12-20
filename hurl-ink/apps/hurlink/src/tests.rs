use crate::{controls::*, game::*, math::*, render::*};

fn advance(g: &mut Game, n: usize, input: Input) {
    for _ in 0..n {
        g.advance(1. / 60., input)
    }
}
fn walk(d: V) -> Input {
    Input {
        walk: d,

        ..Default::default()
    }
}

#[test]
fn opening_waits_for_the_player() {
    let mut g = Game::new(0);
    advance(&mut g, 600, Input::default());
    assert_eq!(g.time, 0.);
    assert_eq!(g.player.gun, Gun::Whisper);
    assert!(!g.player.beast);
    assert_eq!(g.player.p, v(305., 190.));
    assert!(g.traces.is_empty());
}
#[test]
fn a_hit_at_a_hinge_swings_it_and_then_it_slows() {
    let mut g = Game::new(1);
    let d = &mut g.world.doors[0];
    let end = d.end();
    d.kick(end, v(320., 0.));
    for _ in 0..18 {
        d.tick(STEP)
    }
    assert!((d.end() - end).len() > 32.);
    for _ in 0..240 {
        d.tick(STEP)
    }
    assert!(d.speed.abs() < 0.01);
}
#[test]
fn walls_block_visibility_and_stop_runners() {
    let mut g = Game::new(1);
    let initial = g.player.p;
    assert!(!g.world.clear(initial, v(100., 189.)));
    assert!(g.world.clear(initial, g.guards[0].p));
    advance(&mut g, 29, walk(v(-1., 0.)));
    assert!((g.player.p.x - 237.).abs() < 0.2);
}
#[test]
fn retry_restores_the_same_scene() {
    for stage in [0, 1] {
        let mut g = Game::new(stage);
        let original = g.player.p;
        g.player.face = v(-1., 0.);
        g.player.desired = g.player.face;
        g.advance(
            1. / 60.,
            Input {
                aim: v(-1., 0.),
                ..Default::default()
            },
        );
        let mut died = false;
        for _ in 0..1300 {
            g.advance(1. / 60., Input::default());
            died |= g.death > 0.;
            if !g.active {
                break;
            }
        }
        assert!(died);
        assert_eq!(g.stage, stage);
        assert_eq!(g.player.hp, PLAYER_HEALTH);
        assert_eq!(g.player.p, original);
        assert!(g.splashes.is_empty())
    }
}
#[test]
fn physics_does_not_depend_on_the_refresh_rate() {
    let mut a = Game::new(0);
    let mut b = Game::new(0);
    for _ in 0..21 {
        a.advance(1. / 30., walk(v(1., 0.)))
    }
    for _ in 0..84 {
        b.advance(1. / 120., walk(v(1., 0.)))
    }
    assert!((a.player.p - b.player.p).len() < 0.1);
    assert_eq!(a.splashes.len(), b.splashes.len());
}

#[test]
fn walking_sweeps_the_light_and_clears_the_first_pair() {
    let mut g = Game::new(0);
    advance(&mut g, 9, walk(v(1., 0.)));
    assert_eq!(g.guards[0].state, State::Patrol);
    assert_eq!(g.guards[0].wounds, 1);
    assert!(g.player.recoil > 0.);
    assert!(g.traces[0].flash);
    let stain = g.splashes[0].p;
    let mut seen = 1;
    for _ in 0..180 {
        advance(&mut g, 1, walk(v(1., 0.)));
        let hits = g.splashes.len();
        if seen == hits {
            continue;
        }
        seen = hits;
        for (index, guard) in g.guards[..2].iter().enumerate() {
            let count = hits.saturating_sub(index * 3).min(3);
            assert_eq!(guard.wounds, [0, 1, 3, 5][count]);
            assert_eq!(guard.state == State::Gone, count == 3);
        }
        if hits < 3 {
            assert_eq!(
                g.chips.iter().filter(|c| c.color == 1).count(),
                usize::from(hits == 2)
            );
        }
        if hits == 6 {
            break;
        }
    }
    assert_eq!(seen, 6);
    for series in g.splashes.chunks_exact(3) {
        // Preserve the 20% reduction on the three retained impacts.
        for (splash, prior) in series.iter().zip([0.3648, 0.6336, 1.0656]) {
            assert!((splash.size - prior * 0.80).abs() < 0.00001);
        }
        assert!(series.windows(2).all(|p| p[0].size < p[1].size));
    }
    assert_eq!(g.guards[1].state, State::Gone);
    assert_eq!(g.splashes[0].p, stain);
    assert_eq!(g.player.ammo, CAPACITY - 6);
    assert_eq!(g.player.reload, 0.);
}
#[test]
fn one_finger_steering_brings_a_nearby_guard_into_the_light() {
    let mut g = Game::new(0);
    g.guards.truncate(1);
    g.guards[0].p = v(440., 260.);
    g.world.rocks.clear();
    assert!(!g.player.lamp(&g.world).contains(g.guards[0].p));
    let mut c = Controls::default();
    let spot = touch_point(&g, v(487., 190.), 800.);
    tap(&mut c, spot, 800.);
    touch_frames(&mut g, &mut c, 14, 1. / 60., 800.);
    assert!(g.player.face.y > 0.24, "{:?}", g.player.face);
    assert!(g.player.face.y < (g.guards[0].p - g.player.p).unit().y);
    assert!(g.player.ammo < CAPACITY);
    assert_eq!(g.guards[0].wounds, 1);
}
#[test]
fn the_outer_beam_does_not_snap_to_a_distant_guard() {
    let mut g = Game::new(0);
    g.guards.truncate(1);
    g.guards[0].p = v(506., 258.);
    g.world.rocks.clear();
    let aim = Input {
        aim: v(1., 0.),
        ..Default::default()
    };
    advance(&mut g, 12, aim);
    assert_eq!(g.player.ammo, CAPACITY - 1);
    assert!(g.traces.iter().any(|t| (t.start - t.end).len() > 205.));
    assert_eq!(g.guards[0].wounds, 0);
    assert!(g.player.face.y < 0.125);
    let directed = Input {
        aim: (g.guards[0].p - g.player.p).unit(),
        ..Default::default()
    };
    advance(&mut g, 20, directed);
    assert!(g.guards[0].wounds > 0);
}
#[test]
fn no_auto_fire_in_the_dark_or_through_a_wall() {
    let mut g = Game::new(0);
    g.player.face = v(-1., 0.);
    advance(
        &mut g,
        30,
        Input {
            aim: v(-1., 0.),
            ..Default::default()
        },
    );
    assert!(g.traces.is_empty() && g.splashes.is_empty());
    // Start the wall case with an idle guard, not a pending volley
    // from the first room that would follow the guard to its new position.
    let mut g = Game::new(0);
    g.guards.truncate(1);
    g.guards[0].p = v(305., 390.);
    g.player.face = v(0., 1.);
    assert!(!g.world.clear(g.player.p, g.guards[0].p));
    advance(
        &mut g,
        24,
        Input {
            aim: v(0., 1.),
            ..Default::default()
        },
    );
    assert!(g.traces.is_empty() && g.splashes.is_empty());
}
#[test]
fn light_stops_at_occluders_and_tracks_a_turn() {
    fn at(view: &View, x: f32, y: f32) -> usize {
        let q = view.pos(v(x, y));
        q.y.round() as usize * W + q.x.round() as usize
    }
    let mut g = Game::new(0);
    g.guards.clear();
    g.world.rocks.clear();
    let mut v1 = View::new(640);
    v1.draw(&g);
    assert!(v1.lux[at(&v1, 425., 194.)].direct > 0.55);
    assert!(v1.pixels[at(&v1, 425., 194.)] & 255 > 100);
    assert_eq!(v1.lux[at(&v1, 102., 180.)].direct, 0.);
    g.player.face = v(0., 1.);
    v1.draw(&g);
    assert_eq!(v1.lux[at(&v1, 425., 194.)].direct, 0.);
    assert_eq!(v1.lux[at(&v1, 305., 345.)].direct, 0.);
    assert_eq!(v1.pixels[at(&v1, 425., 194.)], 0xff000000);
    assert_eq!(v1.pixels[at(&v1, 305., 345.)], 0xff000000);
    assert!(v1.lux[at(&v1, 305., 225.)].direct > 0.);
}
#[test]
fn three_guns_have_distinct_patterns_and_switch_without_starting() {
    for (choice, gun, count) in [(1, Gun::Whisper, 1), (2, Gun::Fan, 9), (3, Gun::Lance, 1)] {
        let mut g = Game::new(0);
        g.advance(
            1. / 60.,
            Input {
                select: choice,
                ..Default::default()
            },
        );
        advance(&mut g, 14, Input::default());
        assert!(!g.active);
        assert_eq!(g.player.gun, gun);
        let first = g.guards[0].p;
        g.guards[1].p = g.player.p + (first - g.player.p) * 2.;
        g.player.face = (first - g.player.p).unit();
        g.advance(
            1. / 60.,
            Input {
                trigger: true,
                aim: g.player.face,
                ..Default::default()
            },
        );
        assert_eq!(g.traces.len(), count);
        assert_eq!(g.guards[0].state, State::Patrol);
        assert_eq!(g.guards[0].wounds, 1);
        assert_eq!(g.player.ammo, CAPACITY - 1);
        assert_eq!(g.guards[1].wounds, u8::from(gun == Gun::Lance));
        g.restart(1);
        assert_eq!(g.player.gun, gun)
    }
}
#[test]
fn second_tap_cycles_once_and_second_drag_aims_independently() {
    let mut c = Controls::default();
    let g = Game::new(0);
    c.event(1, 1, v(142., 310.), 800.);
    c.event(1, 2, v(142., 260.), 800.);
    c.event(2, 1, v(160., 170.), 800.);
    c.event(2, 3, v(160., 170.), 800.);
    assert_eq!(c.read(&g, 0.016, 800.).select, 4);
    assert_eq!(c.read(&g, 0.016, 800.).select, 0);
    c.event(3, 1, v(160., 170.), 800.);
    c.event(3, 2, v(217., 170.), 800.);
    let input = c.read(&g, 0.016, 800.);
    assert!(input.walk.x > 0.9 && input.aim.y > 0.9);
    c.event(3, 3, v(217., 170.), 800.);
    assert_eq!(c.read(&g, 0.016, 800.).select, 0);
    assert!(c.touching());
}
#[test]
fn split_touch_does_not_switch_weapons() {
    let mut slots = Contacts::default();
    let mut c = Controls::default();
    let g = Game::new(0);
    slots.event(&mut c, 0., 4, 1, v(160., 190.), 800.);
    slots.event(&mut c, 0.02, 4, 3, v(160., 190.), 800.);
    slots.event(&mut c, 0.04, 4, 1, v(160., 181.), 800.);
    slots.event(&mut c, 0.06, 4, 2, v(160., 138.), 800.);
    slots.flush(&mut c, 0.10, 800.);
    let input = c.read(&g, 0.016, 800.);
    assert!(input.walk.x > 0.9 && input.select == 0)
}
#[test]
fn the_lamps_have_distinct_reflections_and_keep_unlit_paper_black() {
    use crate::{
        light::Lux,
        material::{wet, Stock, BLOOD},
    };
    let stock = Stock::new();
    let mut last = [0; 3];
    for (i, light) in [
        Lux {
            spill: 0.75,
            ..Lux::default()
        },
        Lux {
            direct: 0.75,
            ..Lux::default()
        },
        Lux {
            heat: 0.75,
            ..Lux::default()
        },
    ]
    .into_iter()
    .enumerate()
    {
        for level in 0..=255 {
            let value = stock.wash.ceramic(level, light);
            if level == 0 {
                assert_eq!(value, 0xff000000);
            }
            let ch = [(value >> 16) & 255, (value >> 8) & 255, value & 255];
            if level > 0 {
                for j in 0..3 {
                    assert!(ch[j] >= last[j]);
                }
            }
            if i < 2 {
                assert!(!wet(value), "lamp reflection read as blood at {level}");
            }
            if level == 192 {
                let [r, g, b] = ch;
                match i {
                    0 => assert!(g.abs_diff(b) < 12 && g.abs_diff(r) < 5),
                    1 => assert!(b.abs_diff(r) < 9 && g > 225),
                    _ => assert!(r > g + 40 && g > b + 40),
                }
            }
            last = ch;
        }
    }
    assert!(wet(BLOOD));
}
#[test]
fn porcelain_and_ink_preserve_the_overhead_silhouette() {
    let mut view = View::new(800);
    for stage in 0..3 {
        let g = Game::new(stage);
        for height in [560, 640, 800, 900] {
            view.height = height;
            view.draw(&g);
            let mut paper = 0;
            let mut black = 0;
            let mut blue = 0;
            for &c in &view.pixels {
                let (r, g, b) = ((c >> 16) & 255, (c >> 8) & 255, c & 255);
                assert_eq!(c >> 24, 255);
                black += usize::from(c == 0xff000000);
                blue += usize::from(b > g + 12 && g > r + 9);
                paper += usize::from(crate::material::luma(c) > 100);
            }
            assert!(blue < 500, "blue shadow {blue} at {stage} / {height}");
            assert!(
                paper > 1500,
                "beam lost at stage {stage} / {height}: {paper}"
            );
            assert!(
                black > view.pixels.len() * 2 / 3,
                "unlit area {black} at stage {stage} / {height}"
            );
            let at = view.pos(g.player.p);
            let mut dark = 0;
            let mut mid = 0;
            let mut pale = 0;
            for y in at.y as usize - 16..=at.y as usize + 16 {
                for x in at.x as usize - 16..=at.x as usize + 16 {
                    match crate::material::luma(view.pixels[y * W + x]) {
                        0..=56 => dark += 1,
                        57..=186 => mid += 1,
                        _ => pale += 1,
                    }
                }
            }
            assert!(dark > 100 && mid > 60 && pale > 90, "{dark} {mid} {pale}");
        }
    }
}

fn touch_frames(g: &mut Game, c: &mut Controls, n: usize, dt: f32, height: f32) {
    for _ in 0..n {
        let input = c.read(g, dt, height);
        g.advance(dt, input)
    }
}

fn touch_point(g: &Game, dest: V, height: f32) -> V {
    view_center(height) + world_to_display(dest - g.cam.pos)
}

fn tap(c: &mut Controls, spot: V, height: f32) {
    c.event(17, 1, spot, height);
    c.event(17, 3, spot, height);
}

#[test]
fn floor_tap_walks_to_the_world_point_during_camera_motion() {
    for hz in [20, 30, 60, 90, 120] {
        for height in [560., 640., 800., 900.] {
            let mut c = Controls::default();
            let mut g = Game::new(0);
            // Keep the opening exchange, but isolate arrival from a later
            // hit by a guard in the next room.
            g.guards.truncate(2);
            let dest = v(483., 208.);
            tap(&mut c, touch_point(&g, dest, height), height);
            let dt = 1. / hz as f32;
            // Ten contacts with recoil and recovery before the final steps.
            touch_frames(&mut g, &mut c, hz * 3, dt, height);
            assert_eq!(g.player.gun, Gun::Whisper);
            assert_eq!(
                g.guards[1].state,
                State::Gone,
                "hz {hz} height {height} {:?}",
                g.player.p
            );
            assert!(
                (g.player.p - dest).len() < 4.5,
                "{} hz: {:?}",
                hz,
                g.player.p
            );
            assert!(g.player.vel.len() < 0.05);
        }
    }
}
#[test]
fn finger_tracks_past_initial_touch_and_stops_on_release() {
    let mut c = Controls::default();
    let mut g = Game::new(0);
    g.guards.clear();
    let above = touch_point(&g, v(370., 190.), 800.);
    c.event(7, 1, above, 800.);
    touch_frames(&mut g, &mut c, 60, 1. / 60., 800.);
    assert!(g.player.p.x > 421., "{:?}", g.player.p);
    c.event(7, 2, v(338., 440.), 800.);
    touch_frames(&mut g, &mut c, 53, 1. / 60., 800.);
    let lift = g.player.p;
    assert!(lift.y > 285., "{:?}", lift);
    c.event(7, 3, v(338., 440.), 800.);
    touch_frames(&mut g, &mut c, 30, 1. / 60., 800.);
    assert!((g.player.p - lift).len() < 9.);
    assert_eq!(g.player.gun, Gun::Whisper);
    assert!(g.player.vel.len() < 0.01);
}
#[test]
fn tap_around_corner_and_redirect_during_an_impact() {
    let mut c = Controls::default();
    let mut g = Game::new(0);
    let dest = v(423., 340.);
    tap(&mut c, touch_point(&g, v(570., 197.), 800.), 800.);
    touch_frames(&mut g, &mut c, 6, 1. / 60., 800.);
    assert!(!g.splashes.is_empty());
    tap(&mut c, touch_point(&g, dest, 800.), 800.);
    // Check the arrival itself. A later impact can knock the stationary
    // runner away from the point after the tap has already completed.
    for _ in 0..168 {
        touch_frames(&mut g, &mut c, 1, 1. / 60., 800.);
        if (g.player.p - dest).len() < 5. && g.player.vel.len() < 1. {
            return;
        }
    }
    panic!("did not settle at the redirected tap {:?}", g.player.p);
}
#[test]
fn tap_on_the_player_switches_without_moving() {
    let mut c = Controls::default();
    let mut g = Game::new(0);
    let start = g.player.p;
    for expected in [true, false, true] {
        tap(&mut c, touch_point(&g, start, 800.), 800.);
        touch_frames(&mut g, &mut c, 20, 1. / 60., 800.);
        assert_eq!(g.player.beast, expected);
        assert_eq!(start, g.player.p);
        assert!(!g.active);
    }
}
#[test]
fn cancellation_and_new_area_drop_the_old_route() {
    let mut c = Controls::default();
    let mut g = Game::new(0);
    c.event(2, 1, v(202., 190.), 800.);
    touch_frames(&mut g, &mut c, 6, 1. / 60., 800.);
    c.event(2, 4, O, 800.);
    assert_eq!(c.read(&g, 0.016, 800.).walk, O);
    tap(&mut c, v(190., 240.), 800.);
    touch_frames(&mut g, &mut c, 5, 1. / 60., 800.);
    g.restart(1);
    touch_frames(&mut g, &mut c, 3, 1. / 60., 800.);
    assert_eq!(g.player.p, v(285., 189.));
    assert!(!g.active);
}
#[test]
fn obstacle_tap_and_lower_half_taps_resolve_to_open_ground() {
    let mut g = Game::new(0);
    g.guards.clear();
    let mut c = Controls::default();
    tap(&mut c, touch_point(&g, v(152., 287.), 800.), 800.);
    touch_frames(&mut g, &mut c, 110, 1. / 60., 800.);
    assert!((g.player.p - v(152., 287.)).len() < 5., "{:?}", g.player.p);
    tap(&mut c, touch_point(&g, v(110., 130.), 800.), 800.);
    touch_frames(&mut g, &mut c, 100, 1. / 60., 800.);
    assert!(g.player.p.y >= 178.99 && g.player.p.y < 193.);
    assert!(g.player.vel.len() < 0.01);
}

#[test]
fn short_stationary_release_finishes_the_tap_even_after_idle() {
    let mut slots = Contacts::default();
    let mut c = Controls::default();
    let mut g = Game::new(0);
    g.guards.truncate(2);
    let spot = touch_point(&g, v(500., 189.), 800.);
    slots.event(&mut c, 0., 0, 1, spot, 800.);
    touch_frames(&mut g, &mut c, 1, 0.052, 800.);
    touch_frames(&mut g, &mut c, 11, 1. / 60., 800.);
    slots.event(&mut c, 0.187, 0, 3, spot, 800.);
    touch_frames(&mut g, &mut c, 2, 1. / 60., 800.);
    slots.flush(&mut c, 0.228, 800.);
    touch_frames(&mut g, &mut c, 168, 1. / 60., 800.);
    assert!((g.player.p - v(500., 189.)).len() < 4.5, "{:?}", g.player.p);
}

// These opaque samples come from the matching impact in the original
// Hurl renderer. Partial edges mix with the edition's own ground pigment.
#[test]
fn liquid_matches_hurl_during_spread_and_settling() {
    let mut g = Game::new(0);
    g.guards.clear();
    g.world.rocks.clear();
    let mut view = View::new(800);
    let at = g.player.p + v(137., 0.);
    g.splashes.push(Splash {
        p: at,
        dir: v(1., 0.),
        seed: 487,
        size: 0.72,
        age: 0.,
    });
    let points = [(0, 0), (6, 0), (-6, 4), (3, 5), (7, -6), (0, -9), (10, 8)];
    for (age, expected) in [
        (
            0.013,
            [
                0x950112, 0xa60719, 0x96000e, 0x900617, 0x940112, 0x920617, 0x970516,
            ],
        ),
        (
            0.087,
            [
                0x930112, 0xa40718, 0x93000e, 0x8f0616, 0x8c0010, 0x900617, 0x940516,
            ],
        ),
        (
            1.30,
            [
                0x850111, 0x960718, 0x83000d, 0x830616, 0x80000f, 0x820616, 0x890515,
            ],
        ),
    ] {
        g.splashes[0].age = age;
        for d in [1, 2, 3] {
            view.density = d;
            view.draw(&g);
            let p = view.pos(at);
            for ((dx, dy), color) in points.into_iter().zip(expected) {
                let x = (p.x as i32 + dx + 1) as usize * d - 1;
                let y = (p.y as i32 + dy + 1) as usize * d - 1;
                let pixel = view.pixels[y * W * d + x];
                for ch in [0u32, 8, 16] {
                    assert!(
                        ((pixel >> ch) & 255).abs_diff((color >> ch) & 255) <= 1,
                        "age={age}, {d}x at {x},{y}: {pixel:#x} vs {color:#x}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_new_hit_cannot_reveal_an_old_pool_outside_the_beam() {
    let mut g = Game::new(0);
    g.guards.clear();
    g.world.rocks.clear();
    let mut view = View::new(800);
    let dry = g.player.p - v(170., 0.);
    let fresh = dry + v(94., 0.);
    for (p, age) in [(dry, 1.4), (fresh, 0.11)] {
        g.splashes.push(Splash {
            p,
            dir: v(1., 0.),
            seed: 487,
            size: 0.92,
            age,
        });
    }
    view.draw(&g);
    let at = |q: V| {
        let p = view.pos(q);
        view.pixels[p.y as usize * W + p.x as usize]
    };
    assert_eq!(at(dry), 0xff000000);
    assert!((at(fresh) >> 16) & 255 > 30);
}

#[test]
fn blood_stays_crimson_and_settled_stains_need_light() {
    let mut g = Game::new(0);
    g.guards.clear();
    let mut view = View::new(800);
    let mut scan = |g: &Game| {
        view.draw(g);
        let mut crimson = 0;
        for &c in &view.pixels {
            let (r, g, b) = ((c >> 16) & 255, (c >> 8) & 255, c & 255);
            // Separate the original cool crimson pigment from the runner's
            // vermilion collar, the brass and the oxide enamel.
            if r > g + 85 && b > g && g < 15 && b < 32 {
                crimson += 1;
            }
        }
        crimson
    };
    assert_eq!(scan(&g), 0);
    g.splashes.push(Splash {
        p: g.player.p + v(137., 0.),
        dir: v(1., 0.),
        seed: 487,
        size: 0.72,
        age: 1.3,
    });
    let facing = g.player.face;
    let lit = scan(&g);
    assert!(lit > 400, "red coverage {lit}");
    g.player.face = v(-1., 0.);
    assert_eq!(scan(&g), 0);
    g.player.face = facing;
    assert_eq!(scan(&g), lit);
    for (beast, frames) in [(false, 27), (true, 126)] {
        let mut g = Game::new(if beast { 2 } else { 0 });
        g.player.beast = beast;
        advance(&mut g, frames, walk(v(1., 0.)));
        // A 20% reduction in radius leaves 64% of the old stain area.
        let pixels = scan(&g);
        assert!(pixels > 115, "crimson coverage {pixels}, beast={beast}");
    }
}

#[test]
fn resolution_switch_preserves_the_playfield_and_resolves_coverage() {
    let mut g = Game::new(0);
    advance(&mut g, 26, walk(v(1., 0.)));
    assert!(!g.splashes.is_empty());
    let mut view = View::new(640);
    view.draw(&g);
    let player = view.pos(g.player.p);
    let original = view.pixels.clone();
    for d in [4, 2, 3, 1] {
        view.density = d;
        view.draw(&g);
        assert_eq!(view.pixels.len(), 640 * W * d * d);
        assert!(view.pixels.iter().all(|pixel| pixel >> 24 == 255));
        assert_eq!(player, view.pos(g.player.p));
    }
    assert!(view.pixels == original);
}

#[test]
fn overhead_pose_keeps_the_heels_under_the_body() {
    let mut g = Game::new(0);
    let dir = V::dir(2.207);
    g.player.face = dir;
    g.player.hips = dir;
    let mut view = View::new(640);
    view.density = 4;
    view.draw(&g);
    let center = view.pos(g.player.p);
    // Use the shadow color as the background to isolate the silhouette.
    let background = 0xff151515;
    let mut farthest = 0.0f32;
    for phase in 0..=8 {
        g.player.pace = if phase == 0 { 0. } else { 1. };
        g.player.stride = phase as f32 * std::f32::consts::FRAC_PI_4;
        view.pixels.fill(background);
        view.runner(&g.player, g.clock, g.player.lamp(&g.world));
        let mut back = 0.0f32;
        for y in (center.y as usize - 32) * 4..(center.y as usize + 32) * 4 {
            for x in (center.x as usize - 32) * 4..(center.x as usize + 32) * 4 {
                if view.pixels[y * W * 4 + x] != background {
                    let delta = center - v(x as f32 + 0.5, y as f32 + 0.5) * 0.25;
                    back = back.max(delta.dot(world_to_display(dir)));
                }
            }
        }
        let limit = if phase == 0 { 12. } else { 17.5 };
        assert!(
            back > 8. && back < limit,
            "rear extent {back} at phase {phase}"
        );
        farthest = farthest.max(back);
    }
    assert!(farthest > 15., "expected a visible step");
}

#[test]
fn shot_cannot_bypass_reload_and_swapping_does_not_grant_ammo() {
    let mut g = Game::new(0);
    g.guards.clear();
    g.world.rocks.clear();
    let trigger = Input {
        trigger: true,
        ..Default::default()
    };
    for _ in 0..220 {
        g.advance(1. / 60., trigger);
        if g.player.reload > 0. {
            break;
        }
    }
    assert_eq!(g.player.ammo, 0);
    assert!(g.player.reload > 1.);
    advance(&mut g, 22, trigger);
    assert!(g.traces.is_empty());
    assert_eq!(g.player.ammo, 0);
    advance(&mut g, 50, Input::default());
    assert_eq!(g.player.ammo, CAPACITY);
    assert_eq!(g.player.reload, 0.);
    g.advance(0.02, trigger);
    let mut c = Controls::default();
    tap(&mut c, v(180., 640. - AMMO_INSET), 640.);
    touch_frames(&mut g, &mut c, 1, 0.02, 640.);
    assert!(g.player.reload > 0.);
    assert_eq!(g.player.ammo, CAPACITY - 1);
}
#[test]
fn barrel_tap_detonates_and_chains_without_moving_the_player() {
    let mut g = Game::new(0);
    let start = g.player.p;
    g.guards.clear();
    let pos = v(565., 183.);
    let mut next = g.world.rocks.len() - 1;
    while g.world.rocks[next].p != pos {
        next -= 1;
    }
    g.world.rocks[1].p = pos + v(43., 0.);
    g.world.rocks[1].fuel = true;
    let mut c = Controls::default();
    tap(&mut c, touch_point(&g, pos, 640.), 640.);
    touch_frames(&mut g, &mut c, 10, 1. / 60., 640.);
    assert_eq!(g.fires.len(), 1);
    let mut view = View::new(640);
    view.draw(&g);
    let center = view.pos(pos);
    let mut hot = 0;
    for (i, &c) in view.pixels.iter().enumerate() {
        let (r, g, b) = ((c >> 16) & 255, (c >> 8) & 255, c & 255);
        let offset = v((i % W) as f32, (i / W) as f32) - center;
        if offset.len2() < 90. * 90. && r > 200 && g > b + 25 {
            hot += 1;
        }
    }
    assert!(hot > 350, "missing amber light from fire: {hot}");
    assert!(!g.world.rocks[next].live);
    assert!(g.world.rocks[1].live);
    touch_frames(&mut g, &mut c, 20, 1. / 60., 640.);
    assert_eq!(g.fires.len(), 2);
    assert!(!g.world.rocks[1].live);
    assert_eq!(g.player.p, start);
}
#[test]
fn creature_vaults_above_the_guard_then_grips_and_swipes() {
    let mut g = Game::new(0);
    g.player.beast = true;
    g.guards.truncate(1);
    // Approach from behind. The new frontal catch lands on the near
    // shoulder instead of passing through and reversing in the air.
    g.guards[0].face = v(1., 0.);
    let mut peak = 0f32;
    let mut hands = Vec::new();
    let mut clung = false;
    let mut left_ground = false;
    for _ in 0..165 {
        g.advance(STEP, walk(v(1., 0.)));
        let l = g.player.leap;
        peak = peak.max(l.lift);
        left_ground |= l.curl > 0.83;
        if l.slice > 0. && hands.last() != Some(&l.hand) {
            hands.push(l.hand);
        }
        if l.contact == 1 {
            let b = g.guards[0];
            clung |= (g.player.p - b.p).dot(b.face) < -6.;
            assert!(g.traces.is_empty());
        }
    }
    assert!(left_ground && peak > 0.98 && clung);
    assert_eq!(hands, vec![1., -1., 1.]);
    assert_eq!(g.guards[0].state, State::Gone);
    assert_eq!(g.splashes.len(), 3);
    assert_eq!(g.player.ammo, CAPACITY);
}
#[test]
fn creature_does_not_cross_a_partition_to_attack() {
    let mut g = Game::new(0);
    g.player.beast = true;
    g.guards.truncate(1);
    g.guards[0].p = v(278., 281.);
    let d = (g.guards[0].p - g.player.p).unit();
    assert!(!g.world.clear(g.player.p, g.guards[0].p));
    advance(
        &mut g,
        7,
        Input {
            aim: d,
            trigger: true,
            ..Default::default()
        },
    );
    assert!(g.player.leap.victim.is_none());
}
#[test]
fn large_mazes_have_only_four_scattered_barrels() {
    let mut g = Game::new(0);
    for stage in 0..3 {
        g.restart(stage);
        assert!(g.guards.len() >= 22);
        assert!(g.world.exit.x > 3200.);
        let drums: Vec<_> = g.world.rocks.iter().filter(|r| r.fuel).collect();
        assert_eq!(drums.len(), 4, "stage {stage}");
        for (j, r) in drums.iter().enumerate() {
            for t in &drums[..j] {
                assert!((r.p - t.p).len() > 400.);
            }
        }
    }
}

#[test]
fn repeated_maze_select_on_violet_wraps_both_versions() {
    let mut g = Game::new(0);
    for beast in [false, true] {
        g.player.beast = beast;
        let mut c = Controls::default();
        for expected in [1, 2, 3, 4, 5, 0] {
            touch_frames(&mut g, &mut c, 5, 0.055, 800.);
            c.event(2, 1, v(180., MAP_Y), 800.);
            touch_frames(&mut g, &mut c, 6, 0.055, 800.);
            c.event(2, 3, v(180., MAP_Y), 800.);
            touch_frames(&mut g, &mut c, 4, 0.055, 800.);
            assert_eq!(g.stage, expected);
            assert_eq!(g.player.beast, beast);
            assert!(!g.active);
        }
    }
}

#[test]
fn lit_paper_stays_anchored_and_unlit_walls_stay_black_in_both_modes() {
    let mut view = View::new(800);
    for beast in [false, true] {
        let mut g = Game::new(0);
        g.player.beast = beast;
        let strip = |v: &View, offset: usize, x: usize| {
            (512..597)
                .flat_map(|y| {
                    v.pixels[(y + offset) * W + x..(y + offset) * W + x + 26]
                        .iter()
                        .copied()
                })
                .collect::<Vec<_>>()
        };
        view.draw(&g);
        let ground = strip(&view, 0, 142);
        let wall = strip(&view, 0, 80);
        assert!(wall.iter().all(|&c| c == 0xff000000));
        assert!(ground.iter().any(|&c| c & 255 > 40));
        assert_ne!(ground.iter().max(), ground.iter().min());
        g.cam.pos.x += 7.;
        view.draw(&g);
        for (a, b) in [(ground, strip(&view, 7, 142)), (wall, strip(&view, 7, 80))] {
            // Flakes at different elevations move in parallax above the field.
            let steady = a.iter().zip(&b).filter(|(x, y)| x == y).count();
            assert!(steady * 100 > a.len() * 97, "{} of {}", steady, a.len());
        }
    }
}

#[test]
fn a_guard_is_inked_in_shadow_and_brightened_by_the_beam() {
    let mut g = Game::new(0);
    let mut v = View::new(800);
    let mut tone = [0u32; 2];
    for (i, beast) in [false, true].into_iter().enumerate() {
        g.player.beast = beast;
        v.draw(&g);
        let p = v.pos(g.guards[0].p);
        let mut outline = 0;
        for y in p.y as usize - 10..p.y as usize + 10 {
            for x in p.x as usize - 10..p.x as usize + 10 {
                let n = crate::material::luma(v.pixels[y * W + x]);
                tone[i] += n;
                outline += usize::from(n < 36);
            }
        }
        assert!(outline > 42);
    }
    assert!(tone[0] > tone[1] + 1350, "{tone:?}");
}

#[test]
fn original_camera_is_the_inverse_of_touch_while_running() {
    let mut g = Game::new(2);
    let mut v = View::new(800);
    for i in 0..110 {
        g.advance(1. / 60., walk(crate::math::v(1., 0.)));
        if i % 7 == 0 {
            v.draw(&g);
            for pt in [g.player.p, g.world.walls[0].points[0], g.guards[0].p] {
                let project = v.pos(pt);
                let actual = scene_point(&g, project, 800.);
                assert!((actual - pt).len() < 0.001);
            }
        }
    }
}
#[test]
fn idle_is_quiet_and_reload_cues_fire_once_per_phase() {
    use crate::audio::Sound::*;
    let mut g = Game::new(0);
    g.guards.clear();
    for _ in 0..20 {
        g.advance(1. / 60., Input::default());
        assert!(g.audio.cues.is_empty());
    }
    g.advance(
        1. / 60.,
        Input {
            trigger: true,
            ..Default::default()
        },
    );
    assert!(g.audio.cues.iter().any(|c| c.sound == Whisper));
    let mut events = vec![];
    for j in 0..130 {
        g.advance(
            STEP,
            Input {
                select: if j == 0 { 5 } else { 0 },
                ..Default::default()
            },
        );
        for cue in &g.audio.cues {
            events.push(cue.sound)
        }
    }
    assert_eq!(events, [Eject, Insert, Ready]);
}
#[test]
fn the_creature_whoosh_precedes_each_of_three_contacts() {
    use crate::audio::Sound::*;
    let mut g = Game::new(0);
    g.guards.truncate(1);
    g.player.beast = true;
    let mut heard = vec![];
    for _ in 0..165 {
        g.advance(STEP, walk(v(1., 0.)));
        for cue in &g.audio.cues {
            if matches!(cue.sound, Leap | Land | Slash | Hit | Tear | Finish) {
                heard.push(cue.sound)
            }
        }
    }
    assert_eq!(heard, [Leap, Land, Slash, Hit, Slash, Tear, Slash, Finish]);
}
#[test]
fn audio_is_stereo_bounded_and_stops_with_the_game() {
    use crate::audio::{bank, mix::Mixer, Cue, Sound, Track};
    assert_eq!(std::mem::size_of::<Cue>(), 20);
    for clip in bank() {
        assert!(clip.iter().all(|v| v.is_finite() && v.abs() <= 1.));
        assert!(clip.iter().any(|v| v.abs() > 0.05));
        assert_eq!(clip.last(), Some(&0.));
    }
    let mut track = Track::new();
    let mut mix = Mixer::new();
    track.at(Sound::Guard, v(0., 160.), 1.);
    mix.play(track.cues[0]);
    let mut data = vec![0.; 9600];
    mix.render(&mut data);
    let energy = |side: usize| data.chunks_exact(2).map(|x| x[side] * x[side]).sum::<f32>();
    assert!(energy(0) > 0.01 && energy(1) > energy(0) * 3.);
    track.play(Sound::Blast);
    for _ in 0..64 {
        mix.play(track.cues[1]);
    }
    mix.render(&mut data);
    assert!(data.iter().all(|x| x.is_finite() && x.abs() <= 0.98));
    mix.stop();
    assert!(!mix.active());
    let mut pcm = vec![1; data.len() * 2];
    mix.pcm(&mut data, &mut pcm);
    assert!(pcm.iter().all(|x| *x == 0));
    assert!(data.iter().all(|x| *x == 0.));
}

#[test]
fn pounce_has_a_load_flight_landing_and_recovery() {
    let mut g = Game::new(0);
    g.player.beast = true;
    g.guards.truncate(1);
    let from = g.player.p;
    let mut left = 0.;
    let mut landed = 0.;
    let mut first = 0.;
    let mut last = 0.;
    for tick in 1..=160 {
        let old = g.player.p;
        g.advance(STEP, walk(v(1., 0.)));
        let a = g.player.leap;
        let time = tick as f32 * STEP;
        if time < 0.14 {
            assert!((from - g.player.p).len() < 6.);
        }
        assert!(
            (old - g.player.p).len() < 5.,
            "discontinuous pounce at {time}"
        );
        if a.lift > 0. && left == 0. {
            left = time;
        }
        if a.landed && landed == 0. {
            landed = time;
        }
        if !g.splashes.is_empty() && first == 0. {
            first = time;
        }
        if g.guards[0].state == State::Gone {
            last = time;
            break;
        }
    }
    assert!((0.15..0.195).contains(&left));
    assert!((0.48..0.56).contains(&landed));
    assert!((0.083..0.12).contains(&(first - landed)));
    assert!((1.0..1.19).contains(&last));
}

#[test]
fn wall_tap_plants_then_rebounds_without_passing_through_the_wall() {
    for hz in [30, 60, 120] {
        let mut g = Game::new(0);
        g.player.beast = true;
        g.guards.truncate(1);
        let mut c = Controls::default();
        let pt = touch_point(&g, v(338., 151.), 800.);
        tap(&mut c, pt, 800.);
        let mut braced = 0;
        let mut sprang = false;
        for _ in 0..hz * 2 {
            let old = g.player.p;
            touch_frames(&mut g, &mut c, 1, 1. / hz as f32, 800.);
            let a = g.player.leap;
            assert!((g.world.resolve(g.player.p, 13.95) - g.player.p).len() < 0.05);
            assert!((g.player.p - old).len() < 490. / hz as f32);
            if a.brace >= 0.99 {
                let pin = a.wall.unwrap();
                if (g.player.p - pin.plant).len() < 0.3 {
                    braced += 1
                }
            }
            if braced > 0 && a.lift > 0.9 && g.player.p.y > 187. {
                sprang = true
            }
        }
        assert!(braced >= hz / 12 && sprang);
        assert_eq!(g.guards[0].state, State::Gone);
        assert_eq!(g.splashes.len(), 3);
        assert!(g.player.bank_rest > 0.);
    }
}

#[test]
fn a_straight_drag_can_chain_into_a_wall_jump() {
    let mut g = Game::new(0);
    g.player.beast = true;
    g.guards.truncate(2);
    let mut c = Controls::default();
    c.event(1, 1, v(145., 240.), 800.);
    let mut direct = false;
    let mut wall = false;
    for _ in 0..190 {
        touch_frames(&mut g, &mut c, 1, 1. / 60., 800.);
        let a = g.player.leap;
        direct |= a.victim == Some(0) && a.wall.is_none();
        wall |= a.victim == Some(1) && a.brace > 0.95;
    }
    assert!(direct && wall);
    assert!(g.guards.iter().all(|b| b.state == State::Gone));
}

#[test]
fn bottom_tap_can_jump_in_open_space_and_land_on_the_same_side_of_a_wall() {
    let mut g = Game::new(0);
    g.player.beast = true;
    g.guards.clear();
    let mut c = Controls::default();
    let start = g.player.p;
    tap(&mut c, v(180., 800. - AMMO_INSET), 800.);
    let mut peak = 0f32;
    for _ in 0..50 {
        touch_frames(&mut g, &mut c, 1, 1. / 60., 800.);
        peak = peak.max(g.player.leap.lift);
    }
    assert!(!g.player.leap.hop && peak > 0.71);
    assert!((78.0..95.).contains(&(g.player.p - start).len()));
    g.player.p = v(320., 211.);
    g.player.face = v(0., 1.);
    g.player.desired = g.player.face;
    g.advance(
        0.02,
        Input {
            trigger: true,
            ..Default::default()
        },
    );
    advance(&mut g, 41, Input::default());
    assert!(g.player.p.y < 216.);
}

#[test]
fn white_coat_stays_readable_in_shadow() {
    let mut g = Game::new(0);
    g.player.beast = true;
    g.guards.clear();
    let mut view = View::new(800);
    view.density = 2;
    view.draw(&g);
    let p = view.pos(g.player.p) * 2.;
    let mut fur = 0;
    for y in p.y as usize - 42..p.y as usize + 42 {
        for x in p.x as usize - 48..p.x as usize + 48 {
            let c = view.pixels[y * 720 + x];
            let (r, b) = ((c >> 16) & 255, c & 255);
            assert!(r <= b + 30);
            if r > 165 && r.abs_diff(b) < 16 {
                fur += 1;
            }
        }
    }
    assert!(fur > 1350, "white fur pixels {fur}");
}

#[test]
fn ground_pace_on_a_long_straight_is_controlled_in_both_forms() {
    for (beast, min, max) in [(false, 134.4, 144.8), (true, 182., 204.)] {
        let mut g = Game::new(2);
        g.guards.clear();
        g.player.beast = beast;
        let start = g.player.p;
        advance(&mut g, 60, walk(v(1., 0.)));
        let distance = g.player.p.x - start.x;
        assert!((min..=max).contains(&distance), "{beast} {distance}");
        let lift = g.player.p;
        advance(&mut g, 18, Input::default());
        assert!((g.player.p - lift).len() < 8.);
    }
}

#[test]
fn each_maze_has_open_crossings_and_a_long_run_with_room_to_turn() {
    for (stage, x0, x1, y0, y1) in [
        (0, 720, 1100, 482, 560),
        (1, 548, 840, 69, 156),
        (2, 280, 925, 170, 245),
    ] {
        let g = Game::new(stage);
        for y in (y0..=y1).step_by(6) {
            let from = v(x0 as f32, y as f32);
            let to = v(x1 as f32, y as f32);
            assert!(g.world.clear(from, to), "stage {stage}, y {y}");
            for n in 0..=60 {
                let p = from.to(to, n as f32 / 60.);
                assert!(
                    (g.world.resolve(p, 15.) - p).len() < 0.01,
                    "stage {stage} {:?}",
                    p
                );
            }
        }
        // Full side-to-side changes of direction in the wider rooms.
        let (a, b) = match stage {
            0 => (v(470., 200.), v(470., 630.)),
            1 => (v(840., 40.), v(840., 548.)),
            _ => (v(603., 49.), v(603., 330.)),
        };
        assert!(g.world.clear(a, b), "stage {stage}");
    }
}

#[test]
fn vault_charge_takes_a_hit_but_a_late_swipe_clears_both_streaks() {
    use crate::audio::Sound;
    for sidestep in [false, true] {
        let mut g = Game::new(2);
        g.player.beast = true;
        let mut c = Controls::default();
        let mut warning = None;
        let mut launch = None;
        let mut first = None;
        let mut pass = false;
        let forward = v(180., 200.);
        c.event(1, 1, forward, 800.);
        for f in 0..95 {
            if sidestep && g.guards[0].warning() > 0.72 && launch.is_none() {
                c.event(1, 2, v(292., 303.), 800.);
            }
            let i = c.read(&g, 1. / 60., 800.);
            g.advance(1. / 60., i);
            if g.audio.cues.iter().any(|a| a.sound == Sound::Focus) && warning.is_none() {
                warning = Some(f)
            }
            if g.audio.cues.iter().any(|a| a.sound == Sound::Pass) {
                pass = true
            }
            if launch.is_none() && !g.incoming.is_empty() {
                launch = Some(f);
                assert!(g.guards[0].lamp(&g.world).slope < 0.1);
                assert!(f - warning.unwrap() >= 20);
                assert!(g.incoming[0].distance < 9.);
                assert_eq!(g.player.hp, PLAYER_HEALTH);
            }
            if g.player.hp < PLAYER_HEALTH && first.is_none() {
                first = Some(f)
            }
        }
        let fired = launch.unwrap();
        if sidestep {
            assert!(pass);
            assert_eq!(g.guards[0].salvo, 2);
            assert_eq!(g.player.hp, PLAYER_HEALTH);
        } else {
            assert!(first.unwrap() >= fired + 8);
            assert_eq!(g.player.hp, PLAYER_HEALTH - 1);
        }
    }
}

#[test]
fn both_forms_bleed_on_each_hit_and_fall_on_the_fifth() {
    for beast in [false, true] {
        let mut g = Game::new(0);
        g.guards.clear();
        g.player.beast = beast;
        g.active = true;
        assert_eq!(g.player.hp, 5);
        for hit in 1..=5 {
            let before = g.player.p;
            let ray = -g.player.face;
            let shot = Incoming {
                p: before - ray * 14.,
                d: ray,
                shooter: 0,
                distance: 0.,
                fan: false,
            };
            g.incoming.push(shot);
            advance(&mut g, 1, Input::default());
            assert_eq!(g.player.hp, 5 - hit);
            assert_eq!(g.player.blood.len(), hit as usize);
            assert_eq!(g.death > 0., hit == 5);
            let mark = g.player.blood.last().unwrap();
            assert!((mark.p - before).len() < 13.);
            assert!(g.splashes.is_empty());
            if hit < 5 {
                advance(&mut g, 74, Input::default());
                assert!((g.player.stain(1.) + g.player.stain(-1.) - hit as f32).abs() < 0.01);
                assert!(g.player.inv == 0.);
            }
        }
        assert!(g
            .player
            .blood
            .windows(2)
            .all(|pair| pair[0].size < pair[1].size));
        advance(&mut g, 60, Input::default());
        assert_eq!(g.player.hp, 5);
        assert_eq!(g.player.stain(1.) + g.player.stain(-1.), 0.);
        assert!(g.player.blood.is_empty());
    }
}

#[test]
fn a_hit_leaves_a_trail_until_health_recovers() {
    let mut g = Game::new(0);
    g.guards.clear();
    g.active = true;
    g.incoming.push(Incoming {
        p: g.player.p + v(14., 0.),
        d: v(-1., 0.),
        shooter: 0,
        distance: 0.,
        fan: false,
    });
    advance(&mut g, 1, Input::default());
    let initial = g.chips.len();
    advance(&mut g, 22, walk(v(1., 0.)));
    assert!(g.chips.len() > initial);
    assert!(g.player.stain(1.) > 0.);
    advance(&mut g, 340, Input::default());
    assert_eq!(g.player.hp, 5);
    assert_eq!(g.player.stain(1.), 0.);
    assert_eq!(g.player.blood.len(), 1);
    let healed = g.chips.len();
    advance(&mut g, 22, walk(v(1., 0.)));
    assert_eq!(g.chips.len(), healed);
}

#[test]
fn incoming_streak_hits_the_pier_before_the_creature() {
    let mut g = Game::new(2);
    g.guards.clear();
    g.player.beast = true;
    g.player.p = v(340., 75.);
    g.active = true;
    g.incoming.push(Incoming {
        p: v(620., 75.),
        d: v(-1., 0.),
        shooter: 0,
        distance: 0.,
        fan: false,
    });
    advance(&mut g, 12, Input::default());
    assert_eq!(g.incoming.len(), 1);
    assert!(g.incoming[0].p.x > 491.);
    advance(&mut g, 8, Input::default());
    assert!(g.incoming.is_empty());
    assert!(!g.chips.is_empty());
    advance(&mut g, 30, Input::default());
    assert_eq!(g.player.hp, PLAYER_HEALTH);
}

#[test]
fn creature_selects_different_attacks_by_entry_and_changes_the_follow_up() {
    use Attack::*;
    for (mode, prev, speed, range, side, hits) in [
        (Catch, None, 0., 80., 0., 3),
        (Drive, None, 181., 98., 0., 2),
        (Pass, None, 180., 98., 0.44, 3),
        (Hook, None, 0., 37., 0., 2),
        (Pass, Some(Drive), 181., 98., 0., 3),
    ] {
        let mut g = Game::new(2);
        let motion = V::dir(side);
        g.guards.truncate(1);
        g.guards[0].p = g.player.p + v(range, 0.);
        g.player.beast = true;
        g.player.vel = motion * speed;
        g.player.previous_attack = prev;
        let mut top = 0f32;
        let mut paired = false;
        let mut time_to_first = None;
        for frame in 0..170 {
            let before = g.player.p;
            g.advance(STEP, walk(motion));
            let a = g.player.leap;
            if frame == 0 {
                assert_eq!(a.attack, mode);
            }
            assert!((before - g.player.p).len() < 6.4, "{mode:?} frame {frame}");
            if a.lift > 0.33 {
                assert!(g.player.face.x > 0.93, "{mode:?} spun around")
            }
            paired |= a.paired && a.slice > 0.;
            top = top.max(a.lift);
            if time_to_first.is_none() && g.guards[0].wounds > 0 {
                time_to_first = Some(frame);
            }
            if g.guards[0].state == State::Gone {
                break;
            }
        }
        assert_eq!(g.guards[0].state, State::Gone, "{mode:?}");
        assert_eq!(g.splashes.len(), hits, "{mode:?}");
        assert_eq!(g.player.previous_attack, Some(mode));
        assert_eq!(top > 0.5, mode == Catch);
        assert_eq!(paired, mode == Drive);
        match mode {
            Catch => assert!(time_to_first.unwrap() > 60),
            Hook => assert!(time_to_first.unwrap() < 21),
            _ => assert!(time_to_first.unwrap() < 50),
        }
    }
}

#[test]
fn reversing_before_launch_breaks_the_catch_without_damaging_the_guard() {
    let mut g = Game::new(0);
    g.player.beast = true;
    g.guards.truncate(1);
    advance(&mut g, 6, walk(v(1., 0.)));
    assert!(g.player.leap.victim.is_some());
    advance(&mut g, 18, walk(v(-1., 0.)));
    assert_eq!(g.player.leap.victim, None);
    assert!(g.player.p.x < 277.);
    assert_eq!(g.guards[0].wounds, 0);
}

#[test]
fn losing_a_target_in_flight_keeps_the_arc_and_landing() {
    let mut g = Game::new(0);
    g.player.beast = true;
    g.guards.truncate(1);
    advance(&mut g, 20, walk(v(1., 0.)));
    assert!(g.player.leap.lift > 0.92);
    g.guards[0].state = State::Gone;
    for _ in 0..46 {
        let lift = g.player.leap.lift;
        g.advance(STEP, Input::default());
        assert!((g.player.leap.lift - lift).abs() < 0.115);
    }
    assert!(g.player.leap.victim.is_none());
    assert!(g.player.p.x > 354.);
    assert_eq!(g.player.leap.lift, 0.);
    assert!(g.splashes.is_empty());
}

#[test]
fn bent_finish_follows_the_last_drag_and_the_next_stride() {
    let run = |turn: f32| {
        let mut g = Game::new(2);
        g.guards.truncate(1);
        g.guards[0].p = g.player.p + v(80., 0.);
        g.player.beast = true;
        for _ in 0..170 {
            let dir = if g.player.leap.landed {
                v(0., turn)
            } else {
                v(1., 0.)
            };
            g.advance(STEP, walk(dir));
            if g.guards[0].state == State::Gone {
                break;
            }
        }
        assert_eq!(g.guards[0].state, State::Gone);
        assert!(g.player.vel.y * turn > 60.);
        g.guards[0].p.y
    };
    assert!(run(1.) - run(-1.) > 20.);
}

#[test]
fn paws_hold_the_floor_on_straight_runs() {
    let mut g = Game::new(2);
    g.guards.clear();
    g.player.beast = true;
    let mut held = [0; 4];
    for tick in 0..200 {
        let old = g.player.paws;
        g.advance(STEP, walk(v(1., 0.)));
        if tick > 40 {
            for (j, paw) in g.player.paws.iter().enumerate() {
                if paw.up == 0. && old[j].up == 0. && (paw.at - old[j].at).len() < 0.01 {
                    held[j] += 1;
                }
            }
        }
    }
    assert!(held.iter().all(|&n| n > 19), "{held:?}");
}

#[test]
fn pistol_cone_and_limb_throw_are_reduced_but_the_shot_still_lands() {
    let mut g = Game::new(0);
    let mut view = View::new(800);
    view.draw(&g);
    let direct = view.lux.iter().map(|l| l.direct).fold(0f32, f32::max);
    assert!(direct > 0.61 && direct <= 1.13, "{direct}");
    let mut seen = 0;
    g.guards.truncate(1);
    for _ in 0..160 {
        g.advance(STEP, walk(v(1., 0.)));
        for c in &g.chips[seen..] {
            if c.color == 1 || c.color == 3 {
                assert!(c.speed.len() < 139. && c.vz < 21. && c.spin.abs() < 5.);
            }
        }
        seen = g.chips.len();
    }
    assert_eq!(g.guards[0].state, State::Gone);
    assert!(
        g.chips
            .iter()
            .filter(|c| c.color == 1 || c.color == 3)
            .count()
            == 4
    );
}

#[test]
fn a_wall_tap_in_an_empty_gallery_grips_then_pushes_back_to_ground() {
    use crate::audio::Sound;
    let mut g = Game::new(2);
    g.guards.clear();
    g.player.beast = true;
    let mut c = Controls::default();
    let mut sounds = vec![];
    let mut brace = 0;
    let mut palm = None;
    let mut peaks = [0f32; 2];
    tap(&mut c, touch_point(&g, v(455., 86.), 800.), 800.);
    for _ in 0..240 {
        let last = g.player.p;
        touch_frames(&mut g, &mut c, 1, STEP, 800.);
        let a = g.player.leap;
        assert!((g.player.p - last).len() < 5.4);
        assert!((g.world.resolve(g.player.p, 14.8) - g.player.p).len() < 0.05);
        peaks[usize::from(brace > 0)] = peaks[usize::from(brace > 0)].max(a.lift);
        if a.landed && a.brace > 0.999 {
            let wall = a.wall.unwrap();
            assert!(wall.normal.y > 0.999);
            assert!((wall.plant - v(455., 123.5)).len() < 0.2);
            assert!((g.player.p - wall.plant).len() < 0.15);
            palm = Some(g.player.p);
            brace += 1;
        }
        for cue in &g.audio.cues {
            if matches!(cue.sound, Sound::Leap | Sound::Stone | Sound::Land) {
                sounds.push(cue.sound);
            }
        }
    }
    assert_eq!(
        sounds,
        vec![Sound::Leap, Sound::Stone, Sound::Leap, Sound::Land]
    );
    assert!((65..=75).contains(&brace));
    assert!(peaks.iter().all(|&p| p > 0.67));
    assert!(g.player.p.y > palm.unwrap().y + 25.);
    assert!(!g.player.leap.hop && g.player.leap.lift == 0.);
}

#[test]
fn fast_taps_chain_wall_floor_wall_and_opposite_wall_at_phone_rates() {
    use crate::audio::Sound;
    for hz in [20, 30, 60, 120] {
        let mut g = Game::new(2);
        g.guards.clear();
        g.player.beast = true;
        let mut c = Controls::default();
        let mut landed = Vec::new();
        let mut sounds = Vec::new();
        let points = [v(455., 86.), v(400., 185.), v(515., 293.), v(455., 84.)];
        for frame in 0..hz * 4 {
            for (n, pt) in points.iter().enumerate() {
                if frame == [0, hz / 5, hz * 2 / 5, hz * 4 / 5][n] {
                    let pos = touch_point(&g, *pt, 800.);
                    assert!(
                        (0. ..360.).contains(&pos.x) && (0. ..800.).contains(&pos.y),
                        "{pos:?}"
                    );
                    tap(&mut c, pos, 800.);
                }
            }
            let old = g.player.p;
            touch_frames(&mut g, &mut c, 1, 1. / hz as f32, 800.);
            assert!(
                (g.world.resolve(g.player.p, 14.85) - g.player.p).len() < 0.05,
                "{:?}",
                g.player.p
            );
            assert!((old - g.player.p).len() < 485. / hz as f32);
            for cue in &g.audio.cues {
                if matches!(cue.sound, Sound::Land | Sound::Stone) {
                    sounds.push(cue.sound);
                    landed.push(g.player.p)
                }
            }
        }
        assert_eq!(
            sounds,
            [
                Sound::Stone,
                Sound::Land,
                Sound::Stone,
                Sound::Stone,
                Sound::Land
            ],
            "{hz} {landed:?}"
        );
        for (actual, goal) in landed.iter().zip([
            v(455., 123.5),
            v(400., 185.),
            v(515., 257.5),
            v(455., 123.5),
        ]) {
            assert!((*actual - goal).len() < 0.6, "{hz} {landed:?}");
        }
    }
}

#[test]
fn guard_side_wall_jump_can_be_redirected_to_safety_in_flight() {
    let mut g = Game::new(0);
    g.player.beast = true;
    g.guards.truncate(1);
    let mut c = Controls::default();
    tap(&mut c, touch_point(&g, v(338., 151.), 800.), 800.);
    touch_frames(&mut g, &mut c, 15, 1. / 60., 800.);
    assert!(g.can_redirect());
    let floor = v(240., 197.);
    tap(&mut c, touch_point(&g, floor, 800.), 800.);
    touch_frames(&mut g, &mut c, 48, 1. / 60., 800.);
    assert!(!g.player.leap.hop);
    assert!((g.player.p - floor).len() < 3., "{:?}", g.player.p);
    assert!(g.player.leap.victim.is_none());
    assert_eq!(g.guards[0].wounds, 0);
}

#[test]
fn a_change_of_form_clears_every_buffered_landing() {
    let mut g = Game::new(2);
    g.guards.clear();
    g.player.beast = true;
    for tap in [v(455., 86.), v(400., 185.), v(515., 293.)] {
        g.advance(
            1. / 60.,
            Input {
                point: Some(tap),
                ..Default::default()
            },
        );
    }
    let pos = g.player.p;
    for _ in 0..2 {
        g.advance(
            1. / 60.,
            Input {
                select: 6,
                ..Default::default()
            },
        );
    }
    advance(&mut g, 140, Input::default());
    assert!((g.player.p - pos).len() < 0.05);
    assert!(!g.player.leap.hop);
}

fn catch_vault_pier() -> (Game, Controls) {
    let mut g = Game::new(2);
    g.guards.clear();
    g.player.beast = true;
    let mut c = Controls::default();
    tap(&mut c, touch_point(&g, v(455., 86.), 800.), 800.);
    for _ in 0..120 {
        touch_frames(&mut g, &mut c, 1, STEP, 800.);
        if g.player.leap.landed && g.player.leap.hop {
            return (g, c);
        }
    }
    panic!("missed pillar")
}

#[test]
fn a_touch_started_just_before_release_holds_the_wall_until_liftoff() {
    let (mut g, mut c) = catch_vault_pier();
    touch_frames(&mut g, &mut c, 65, STEP, 800.);
    let expected = v(403., 198.);
    let pt = touch_point(&g, expected, 800.);
    c.event(1, 1, pt, 800.);
    touch_frames(&mut g, &mut c, 15, STEP, 800.);
    assert!(g.player.leap.landed && g.player.leap.brace == 1.);
    c.event(1, 3, pt, 800.);
    touch_frames(&mut g, &mut c, 80, STEP, 800.);
    assert!(!g.player.leap.hop);
    assert!((g.player.p - expected).len() < 0.2);
}

#[test]
fn a_second_floor_tap_is_saved_behind_the_next_wall() {
    let (mut g, mut c) = catch_vault_pier();
    let goal = v(562., 191.);
    for (p, dt) in [(v(400., 185.), 20), (v(515., 293.), 8), (goal, 228)] {
        tap(&mut c, touch_point(&g, p, 800.), 800.);
        touch_frames(&mut g, &mut c, dt, STEP, 800.);
    }
    assert!(!g.player.leap.hop);
    assert!((g.player.p - goal).len() < 0.2, "{:?}", g.player.p);
}

#[test]
fn a_door_between_the_wall_and_the_tap_stops_the_rebound() {
    let (mut g, mut c) = catch_vault_pier();
    g.world.doors.push(crate::world::Door {
        pivot: v(418., 180.),
        len: 80.,
        closed: v(1., 0.),
        angle: 0.,
        speed: 0.,
    });
    tap(&mut c, touch_point(&g, v(455., 242.), 800.), 800.);
    for _ in 0..115 {
        touch_frames(&mut g, &mut c, 1, STEP, 800.);
        assert!(g.player.p.y < 180.);
    }
    assert!(g.player.p.y > 160. && !g.player.leap.hop);
}

#[test]
fn yellow_suit_stays_visible_and_air_is_clear_at_phone_scale() {
    let mut g = Game::new(0);
    let mut view = View::new(800);
    view.density = 2;
    view.draw(&g);
    let yellow = view
        .pixels
        .iter()
        .filter(|&&c| {
            let (r, g, b) = ((c >> 16) & 255, (c >> 8) & 255, c & 255);
            r > 165 && g > 117 && b + 72 < g && r > g + 9
        })
        .count();
    assert!(yellow > 440, "yellow suit {yellow}");
    let mist = |v: &View| {
        let at = v.pos(crate::math::v(450., 235.)) * 2.;
        (at.y as usize - 41..at.y as usize + 56)
            .flat_map(|y| {
                let start = y * 720 + at.x as usize - 39;
                v.pixels[start..start + 66].iter().copied()
            })
            .collect::<Vec<_>>()
    };
    let before = mist(&view);
    view.draw(&g);
    assert_eq!(mist(&view), before);
    g.clock += 2. * std::f32::consts::PI / 2.86;
    view.draw(&g);
    let changed = mist(&view)
        .iter()
        .zip(&before)
        .filter(|&(&a, &b)| (a & 255).abs_diff(b & 255) > 14)
        .count();
    assert!(changed < 50, "unexpected particles {changed}");
}

#[test]
fn pigment_stays_on_the_floor_and_detached_parts_stop_nearby() {
    let mut g = Game::new(0);
    g.guards.truncate(1);
    for _ in 0..115 {
        advance(&mut g, 1, walk(v(1., 0.)));
        for c in &g.chips {
            if c.color == 0 {
                assert_eq!((c.height, c.vz), (0., 0.));
            } else if matches!(c.color, 1 | 3) {
                assert!(c.height < 3.5);
            }
        }
    }
    let parts: Vec<_> = g
        .chips
        .iter()
        .filter(|c| matches!(c.color, 1 | 3))
        .collect();
    assert_eq!(parts.len(), 4);
    for c in parts {
        assert_eq!(c.height, 0.);
        assert_eq!(c.speed, O);
        assert!(g.splashes.iter().any(|s| (s.p - c.p).len() < 32.));
    }
}

#[test]
fn all_six_interiors_go_black_with_the_lamps_off() {
    let mut view = View::new(800);
    for stage in 0..crate::world::MAPS {
        let mut g = Game::new(stage);
        g.guards.clear();
        g.death = 0.1;
        for p in [g.player.p, g.world.exit, v(560., 190.), v(1320., 200.)] {
            g.cam.pos = p;
            view.draw(&g);
            assert!(
                view.visibility.iter().all(|&v| v == 0),
                "light in room {stage} at {p:?}"
            );
        }
    }
}

#[test]
fn narrow_approaches_open_into_wide_halls() {
    for (stage, neck, hall) in [
        (3, v(365., 190.), v(550., 190.)),
        (4, v(878., 70.), v(660., 190.)),
        (5, v(316., 190.), v(686., 190.)),
    ] {
        let g = Game::new(stage);
        let span = |at| g.world.ray(at, v(0., 1.), 800.).0 + g.world.ray(at, v(0., -1.), 800.).0;
        assert!((62.0..85.).contains(&span(neck)), "neck {stage}");
        assert!(span(hall) > 340., "hall {stage}");
        assert!(g.world.rocks.iter().all(|r| r.fuel));
        assert!(g.guards.len() >= 14);
        for guard in &g.guards {
            assert!(
                (g.world.resolve(guard.p, 12.) - guard.p).len() < 0.01,
                "guard inside a wall {stage} {:?}",
                guard.p
            );
        }
    }
}

#[test]
fn the_white_floor_only_appears_in_the_sweeping_beam() {
    let mut view = View::new(800);
    let mut g = Game::new(4);
    g.guards.clear();
    g.player.face = v(1., 0.);
    let sample = |view: &View, p: V| {
        let a = view.pos(p);
        crate::material::luma(view.pixels[a.y as usize * W + a.x as usize])
    };
    let white = v(520., 190.);
    let black = v(416., 190.);
    view.draw(&g);
    assert!(sample(&view, white) > sample(&view, black) + 55);
    g.player.face = v(-1., 0.);
    view.draw(&g);
    assert_eq!(sample(&view, white), 0);
    assert_eq!(sample(&view, black), 0);
}

#[test]
fn guards_flinch_on_both_nonlethal_hits() {
    let mut g = Game::new(3);
    let mut peaks = [0f32; 3];
    for _ in 0..75 {
        advance(&mut g, 1, walk(v(1., 0.)));
        let guard = g.guards[0];
        if guard.state == State::Patrol {
            let peak = &mut peaks[g.splashes.len()];
            *peak = peak.max(guard.stagger());
        }
    }
    assert!(
        peaks[1] > 0.85 && peaks.windows(2).all(|p| p[1] > p[0]),
        "{peaks:?}"
    );
    assert_eq!(g.guards[0].state, State::Gone);
}

#[test]
fn each_of_three_hits_spreads_more_pigment_and_leaves_the_pose_visible() {
    let mut g = Game::new(3);
    g.guards.truncate(1);
    let mut view = View::new(800);
    let mut points = vec![];
    for _ in 0..110 {
        advance(&mut g, 1, walk(v(1., 0.)));
        if g.splashes.len() <= points.len() || g.splashes.last().unwrap().age < 0.072 {
            continue;
        }
        view.draw(&g);
        let center = view.pos(g.guards[0].p);
        let mut red = 0;
        let mut yellow = 0;
        for (i, &c) in view.pixels.iter().enumerate() {
            let r = (c >> 16) & 255;
            let green = (c >> 8) & 255;
            let blue = c & 255;
            let d = v((i % W) as f32, (i / W) as f32) - center;
            if d.len2() > 140. * 140. {
                continue;
            }
            if r > 58 && r > green * 2 && r > blue * 2 {
                red += 1;
            }
            if d.len2() < 24. * 24. && r > 130 && green > 70 && green > blue + 32 {
                yellow += 1;
            }
        }
        points.push(red);
        if points.len() < 3 {
            assert!(
                yellow > 45,
                "suit obscured after hit {}: {yellow}",
                points.len()
            );
        }
        if points.len() == 3 {
            break;
        }
    }
    assert_eq!(points.len(), 3);
    assert!(
        (205..=320).contains(&points[0]) && points.windows(2).all(|p| p[1] > p[0]),
        "{points:?}"
    );
}

#[test]
fn a_guard_can_answer_after_two_hits_during_a_reload() {
    let mut g = Game::new(3);
    g.guards.truncate(1);
    let mut warned = None;
    let mut releases = vec![];
    g.player.ammo = 2;
    for frame in 0..140 {
        advance(&mut g, 1, walk(v(1., 0.)));
        let guard = g.guards[0];
        if guard.warning() > 0.05 && warned.is_none() {
            warned = Some(frame);
        }
        if guard.salvo as usize > releases.len() {
            assert_eq!(guard.wounds, SLEEVE_HIT);
            assert!(g.player.reload > 0.);
            assert!(frame - warned.unwrap() >= 14);
            assert!(g
                .incoming
                .iter()
                .any(|s| s.shooter == 0 && s.distance < 10.));
            assert!(g
                .traces
                .iter()
                .any(|t| t.incandescence() > 0.6 && (t.start - guard.p).len() < 30.));
            releases.push(frame);
        }
        if guard.state == State::Gone {
            break;
        }
    }
    assert_eq!(g.guards[0].state, State::Gone);
    assert_eq!(releases.len(), 2);
    assert!(releases[1] - releases[0] >= 9);
}
#[test]
fn flash_is_blocked_by_the_wall_and_cools_before_the_streak() {
    let mut g = Game::new(0);
    g.guards.clear();
    g.world.rocks.clear();
    let mut view = View::new(800);
    let start = v(305., 225.);
    let near = v(331., 225.);
    let hidden = v(305., 340.);
    assert!(!g.world.clear(start, hidden) && g.world.clear(start, near));
    let heat = |view: &View, p: V| {
        let q = view.pos(p);
        view.lux[q.y as usize * view.width + q.x as usize].heat
    };
    let mut pulse = Trace {
        start,
        end: start + v(50., 0.),
        age: 0.02,
        flash: true,
    };
    for (age, lit) in [(0.02, true), (0.08, true), (0.125, false)] {
        pulse.age = age;
        g.traces = vec![pulse];
        view.draw(&g);
        assert_eq!(heat(&view, hidden), 0.);
        assert_eq!(heat(&view, near) > 0.2, lit);
        if age == 0.02 {
            assert!(heat(&view, near) > 1.);
        }
    }
    pulse.age = 0.02;
    pulse.flash = false;
    g.traces = vec![pulse];
    view.draw(&g);
    assert_eq!(heat(&view, near), 0.);
}

#[test]
fn hit_motion_continues_during_contact_pause_then_recovers() {
    let mut g = Game::new(3);
    g.guards.truncate(1);
    for _ in 0..120 {
        g.advance(STEP, walk(v(1., 0.)));
        if g.guards[0].wounds > 0 {
            break;
        }
    }
    let first = g.guards[0];
    let frozen_at = g.time;
    assert!(first.stagger() > 0.3);
    g.advance(STEP, walk(v(1., 0.)));
    assert_eq!(g.time, frozen_at);
    assert_eq!(g.guards[0].p, first.p);
    assert!(g.guards[0].stagger() > first.stagger());
    let mut pose = first;
    pose.hit_age = 0.04;
    assert!(pose.stagger() > 0.94);
    pose.hit_age = REACTION_TIME;
    assert_eq!(pose.stagger(), 0.);
}
#[test]
fn final_hit_has_follow_through_but_no_extra_turn_or_collision() {
    let mut g = Game::new(3);
    g.guards.truncate(1);
    for _ in 0..100 {
        advance(&mut g, 1, walk(v(1., 0.)));
        if g.guards[0].state == State::Gone {
            break;
        }
    }
    let b = g.guards[0];
    assert!(b.state == State::Gone && b.stagger() > 0.);
    assert_eq!(g.splashes.len(), 3);
    let mut view = View::new(800);
    view.draw(&g);
    let shown = view.pixels.clone();
    g.guards[0].hit_age = REACTION_TIME;
    view.draw(&g);
    assert!(
        view.pixels
            .iter()
            .zip(shown)
            .filter(|(a, b)| **a != *b)
            .count()
            > 100
    );
    g.guards[0] = b;
    advance(&mut g, 14, walk(v(1., 0.)));
    assert_eq!(g.guards[0].stagger(), 0.);
    assert_eq!(g.guards[0].salvo, b.salvo);
    assert_eq!(g.player.ammo, CAPACITY - 3);
}

#[test]
fn stationary_exchange_keeps_wall_pixels_fixed_through_the_last_hit() {
    let mut g = Game::new(3);
    g.guards.truncate(1);
    let start = g.player.p;
    let anchor = g.cam.pos;
    let mut view = View::new(800);
    view.draw(&g);
    let corner = g.world.walls[0].points[0];
    let pixel = view.pos(corner);
    let mut returned = false;
    for _ in 0..95 {
        advance(
            &mut g,
            1,
            Input {
                trigger: true,
                ..Default::default()
            },
        );
        returned |= !g.incoming.is_empty();
        assert_eq!(g.player.p, start);
        assert_eq!(g.cam.pos, anchor);
        if !g.traces.is_empty() || g.guards[0].state == State::Gone {
            view.draw(&g);
            assert_eq!(view.pos(corner), pixel);
            assert_eq!(scene_point(&g, pixel, 800.), corner);
        }
        if g.guards[0].state == State::Gone && g.guards[0].hit_age >= REACTION_TIME {
            break;
        }
    }
    assert!(returned);
    assert_eq!(g.guards[0].state, State::Gone);
}

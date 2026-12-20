use super::*;
use crate::{book::*, game::*, range::*, sound::Music};

fn fresh(wave: u32, id: usize) -> Fight {
    let mut t = Save::default().fresh(32467);
    t.wave = wave;
    t.gun = id;
    Fight::new(t)
}
// Ensure there is a live, visible target in release-to-fire input tests.
// Opening waves can now have a gap between visitors.
fn expose(f: &mut Fight) {
    f.spawn(1);
    let e = f.foes.last_mut().unwrap();
    e.born = 0.;
    for i in 0..8 {
        let p = f.hero + V::dir(i as f32 * 0.785398) * 185.;
        if f.terrain.trace(f.hero, p, 16.).is_none() && f.terrain.slide(p, 40.) == p {
            e.p = p;
            return;
        }
    }
    panic!("No room to place a target")
}
fn still(n: u32, f: &mut Fight) {
    for _ in 0..n {
        f.update(ZERO)
    }
}
#[test]
fn moving_never_fires_even_after_an_automatic_reload() {
    for gun in RACK {
        let mut f = fresh(1, gun);
        still(420, &mut f);
        assert!(f.fired > 0);
        let shots = f.fired;
        for _ in 0..285 {
            f.update(V(1., 0.))
        }
        assert_eq!(shots, f.fired);
        assert_eq!(f.ammo, f.g.cap);
        assert!(f.hero.0 > 720.);
        expose(&mut f);
        still(135, &mut f);
        assert!(f.fired > shots);
    }
}
#[test]
fn empty_and_manual_reload_obey_timers() {
    let mut f = fresh(5, 0);
    f.ammo = 2;
    f.start_reload();
    let old = f.reload;
    still(40, &mut f);
    f.start_reload();
    assert!(f.reload < old);
    still(97, &mut f);
    assert_eq!(f.reload, 0.);
    assert_eq!(f.ammo + f.fired as i32, 6);
    for _ in 0..450 {
        f.update(ZERO);
        if f.ammo == 0 {
            break;
        }
    }
    assert_eq!(f.fired, 6);
    assert!(f.reload > 0.);
    for _ in 0..200 {
        f.update(V(-1., 0.))
    }
    assert_eq!(f.fired, 6);
    assert_eq!(f.ammo, 6)
}
#[test]
fn loadouts_are_independent_and_cannot_overspend() {
    let mut s = Save::default();
    assert!(!s.buy(8));
    assert!(s.fit(3).is_err());
    assert_eq!(s, Save::default());
    s.coins = 750 + GUNS[7..].iter().map(|g| g.price).sum::<u32>();
    assert_eq!(s.fit(0), Ok(true));
    assert_eq!(s.fit(1), Ok(true));
    assert_eq!(s.load[4], 2);
    assert_eq!(s.fit(2), Ok(true));
    assert_eq!(s.fit(4), Ok(true));
    assert_eq!(points(s.load[4]), 100);
    let prior = s.clone();
    assert_eq!(s.fit(7), Err("OVER 100 POINTS"));
    assert_eq!(prior, s);
    assert!(s.buy(8));
    let before = s.coins;
    s.fit(0).unwrap();
    assert_eq!(s.coins, before);
    assert_eq!(s.load[8], 1);
    assert_eq!(s.load[4], 22);
    for id in RACK {
        assert!(s.buy(id));
        for mask in 0u16..256 {
            if (mask & (mask >> 1) & 85) != 0 || points(mask) > 100 {
                continue;
            }
            let mut t = s.fresh(0);
            t.mods = mask;
            let g = t.stat();
            assert!(g.dmg > 0. && g.reload > 0. && g.cap > 0 && g.gap > 0.);
            if mask & 1 != 0 {
                assert!(g.spread < GUNS[id].spread)
            }
            if mask & 4 != 0 {
                assert!(g.dmg > GUNS[id].dmg)
            }
            if mask & 8 != 0 {
                assert!(g.gap < GUNS[id].gap)
            }
            if mask & 16 != 0 {
                assert!(g.cap > GUNS[id].cap)
            }
            if mask & 32 != 0 {
                assert!(g.reload < GUNS[id].reload)
            }
            if mask & 64 != 0 {
                assert!(g.pierce > GUNS[id].pierce)
            }
        }
    }
}
#[test]
fn saves_are_small_and_reject_corruption() {
    let mut s = Save::default();
    s.coins = 10000;
    assert!(s.buy(4));
    s.fit(7).unwrap();
    let mut t = s.fresh(9182);
    t.pick(0);
    t.pick(6);
    s.ticket = Some(t);
    let a = s.encode();
    assert_eq!(Save::decode(&a), Some(s.clone()));
    assert!(a.len() < 4096);
    for text in [
        "",
        "nope",
        "1 2 3",
        "4 20 1 0 0 0 0 0 0 1 1 7 0 0 0 0",
        "5 20 1 0 0 0 0 0 0 1 1 0 0 0 0 0",
    ] {
        assert!(Save::decode(text).is_none())
    }
    let dir = std::env::temp_dir().join(format!("highmoon-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("highmoon");
    persist(&path, &s).unwrap();
    let prev = s.clone();
    s.coins += 2;
    persist(&path, &s).unwrap();
    assert_eq!(read(&path), Some(s));
    assert_eq!(read(&path.with_extension("bak")), Some(prev));
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_file(path.with_extension("bak")).unwrap();
    std::fs::remove_dir(dir).unwrap()
}
#[test]
fn saddlebag_carries_through_choices_and_drops_on_death_or_abandon() {
    let mut g = Game::new(Save::default(), 12);
    let bank = g.save.coins;
    g.act(Key::Start);
    for _ in 0..1800 {
        g.update(0.02);
        if g.f.t.wave == 2 || g.scene != Scene::Play {
            break;
        }
    }
    assert_eq!(g.scene, Scene::Play);
    assert_eq!(g.save.coins, bank);
    assert!(g.save.ticket.is_none());
    let risk = g.f.bag.coins;
    assert!(risk > 0);
    g.act(Key::Camp);
    assert_eq!(g.scene, Scene::Play);
    assert_eq!(g.f.t.wave, 2);
    assert_eq!(g.f.t.wave, 2);
    assert_eq!(g.f.bag.coins, risk);
    assert_eq!(g.f.t.max(), 5);
    g.act(Key::Pause);
    let t = g.f.time;
    for _ in 0..60 {
        g.update(0.1)
    }
    assert_eq!(g.f.time, t);
    g.act(Key::Camp);
    assert_eq!(g.scene, Scene::Pause);
    g.act(Key::Continue);
    g.f.t.hp = 0;
    for _ in 0..190 {
        g.update(0.01)
    }
    assert_eq!(g.scene, Scene::Over);
    assert_eq!(g.save.coins, bank);
    assert_eq!(g.lost, risk);
    assert_eq!(g.f.bag.coins, 0);
    g.act(Key::Start);
    assert_eq!(g.f.t.max(), 5);
    g.f.bag.guns = 4;
    g.f.bag.coins = 53;
    g.act(Key::Pause);
    g.act(Key::Abandon);
    g.act(Key::End);
    assert_eq!(g.scene, Scene::Cover);
    assert!(g.save.ticket.is_none());
    assert_eq!(g.save.coins, bank);
    assert_eq!(g.save.owned, Save::default().owned);
    assert_eq!(g.f.bag.count(), 0);
}
#[test]
fn looting_routes_claim_once_then_extract_on_ten() {
    let mut g = Game::new(Save::default(), 932);
    g.act(Key::Ride);
    let bank = g.save.coins;
    for shift in [V(314., -9.), trail::HORN, trail::GRAVES] {
        g.f.hero = START + shift - plant::BOOTS;
        g.f.terrain.refresh(g.f.hero, &g.f.t, g.f.ground);
        assert_eq!(g.f.terrain.rider(g.f.hero), g.f.hero);
        trail::scavenge(&mut g.f, STEP);
        let paid = g.f.bag.coins;
        trail::scavenge(&mut g.f, STEP);
        assert_eq!(paid, g.f.bag.coins);
    }
    assert_eq!(g.f.bag.opened.len(), 3);
    let (guns, parts, gold) = (g.f.bag.guns, g.f.bag.parts, g.f.bag.coins);
    assert!(guns > 1 && parts > 0 && gold > 0);
    assert_eq!(g.save.coins, bank);
    assert_eq!(g.save.owned, Save::default().owned);
    g.f.done = 2.1;
    g.f.t.wave = 9;
    g.update(STEP);
    g.act(Key::Camp);
    assert!(g.save.ticket.is_none());
    g.age = 1.;
    g.act(Key::Pick(0));
    assert_eq!(g.f.t.wave, 10);
    assert_eq!(g.f.bag.opened.len(), 3);
    trail::scavenge(&mut g.f, STEP);
    assert_eq!(gold, g.f.bag.coins);
    g.act(Key::Pause);
    g.act(Key::Camp);
    assert_eq!(g.scene, Scene::Pause);
    g.act(Key::Continue);
    g.f.done = 2.1;
    g.update(STEP);
    assert!(g.can_bank());
    let hand = g.hand;
    let mut c = Canvas::new(720, 1600);
    let mut page = Page::new();
    g.age = 1.;
    page.draw(&mut c, &mut g);
    let tap = V(482., 1432.);
    g.down(tap);
    g.up(tap);
    assert_eq!(g.scene, Scene::Cover);
    assert_eq!(
        g.save.owned,
        guns | Save::default().owned | (1 << GRANTS[0]) | (1 << GRANTS[1])
    );
    assert_eq!(g.save.parts, parts | 4);
    let s = Save::decode(&g.save.encode()).unwrap();
    let mut g = Game::new(s, 12);
    g.save.equip = guns.trailing_zeros() as usize;
    g.act(Key::Ride);
    assert_eq!(g.scene, Scene::Choice);
    assert_eq!(hand, g.hand);
    assert_eq!(g.f.bag.coins, 0);
    assert_eq!(g.save.coins, bank + gold);
    assert!(!g.can_bank());
    assert!(g.save.ticket.is_none());
    g.age = 1.;
    g.act(Key::Pick(0));
    g.act(Key::Continue);
    assert_eq!(g.f.t.wave, 11);
    assert_eq!(g.f.t.gun, g.save.equip);
    assert_eq!(g.save.coins, bank + gold);
}
#[test]
fn monuments_and_cache_access_share_geometry() {
    for where_to in [trail::HORN, trail::GRAVES, trail::RIBS] {
        let mut f = fresh(1, 0);
        let p = START + where_to;
        let boot = p - plant::BOOTS;
        f.terrain.refresh(boot, &f.t, f.ground);
        assert_eq!(f.terrain.rider(boot), boot);
        assert!(f
            .terrain
            .trace(p + V(0., 190.), p - V(0., 280.), 2.)
            .is_some());
        trail::scavenge(&mut f, STEP);
        assert!(f.bag.opened.is_empty());
        f.hero = boot;
        trail::scavenge(&mut f, STEP);
        assert_eq!(f.bag.opened.len(), 1);
    }
}
#[test]
fn all_bosses_and_regions_repeat() {
    for i in 1..35 {
        let f = fresh(i * 10, 0);
        assert_eq!(f.boss, 7 + ((i - 1) % 3) as usize);
        assert_eq!(f.boss - 7, f.region());
        let mut f = fresh(i * 10, 0);
        f.t.hp = 1000;
        for _ in 0..3800 {
            f.update(V(0.02, 0.))
        }
        assert!(f.foes.iter().any(|e| e.k == f.boss && e.pattern > 2));
        assert_eq!(f.fired, 0);
        assert!(f.t.hp < 1000)
    }
}
#[test]
fn cards_are_unique_and_legal() {
    for n in 0..128 {
        let mut t = Save::default().fresh(n);
        for wave in 1..=600 {
            t.wave = wave;
            let hand = draft(&t);
            assert!(hand[0] != hand[1] && hand[0] != hand[2] && hand[1] != hand[2]);
            for k in hand {
                if k < 20 {
                    assert!(t.buffs[k] < CARDS[k].2)
                }
            }
            let which = hand[n as usize % 3];
            if which < 20 {
                t.pick(which)
            }
        }
    }
}
#[test]
fn synthesized_cues_are_bounded() {
    let mut m = Music::new();
    let mut s = [0; 1920];
    for k in 0..5 {
        m.cue(Cue::Shot(k));
        m.render(&mut s, 2);
        assert!(s.iter().any(|&v| v != 0));
        assert!(s.iter().all(|&v| v.abs_diff(0) < 32767))
    }
    m.render(&mut s, 0);
    assert!(s.iter().all(|&v| v == 0));
}
#[test]
fn tap_navigation_and_drag() {
    let mut g = Game::new(Save::default(), 748);
    let mut c = Canvas::new(720, 1600);
    let mut page = Page::new();
    for (x, y, scene) in [
        (72., 1512., Scene::Cover),
        (194., 399., Scene::Store),
        (521., 389., Scene::Store),
        (196., 1060., Scene::Store),
        (360., 1286., Scene::Store),
        (80., 147., Scene::Cover),
        (360., 1512., Scene::Cover),
        (360., 1195., Scene::Play),
    ] {
        g.age = 2.;
        page.draw(&mut c, &mut g);
        let p = V(x, y);
        g.down(p);
        g.up(p);
        assert_eq!(g.scene, scene)
    }
    assert_eq!(g.save.coins, 5);
    g.age = 1.;
    page.draw(&mut c, &mut g);
    g.down(V(360., 1342.));
    g.drag(V(446., 1342.));
    for _ in 0..110 {
        g.update(1. / 60.)
    }
    assert_eq!(g.f.fired, 0);
    assert!(g.f.hero.0 > 619.);
    expose(&mut g.f);
    g.up(ZERO);
    for _ in 0..50 {
        g.update(1. / 60.)
    }
    assert!(g.f.fired > 0);
    g.blur();
    assert_eq!(g.scene, Scene::Pause)
}
#[test]
fn render_every_pose_and_symbol() {
    let mut c = Canvas::new(720, 1600);
    let mut p = ink::Pen::new(&mut c);
    for k in 0..10 {
        for i in 0..8 {
            let t = i as f32 * 0.125;
            cast::actor(
                &mut p.at(311., 1104., 1.3),
                &cast::Actor {
                    seat: false,
                    rein: None,
                    acting: None,
                    costume: 0,
                    boots: None,
                    style: 0,
                    kind: k,
                    hold: 1,
                    flash_age: t,
                    weapon: k % 5,
                    mods: 85,
                    angle: -1.42,
                    hit: t,
                    dead: t,
                    cycle: t * 8.,
                    atk: t,
                    run: 1.,
                    time: t,
                    reload: t,
                    recoil: t,
                    lunge: t,
                    variation: 1,
                },
            );
        }
    }
    for i in 0..23 {
        for n in 0..24 {
            props::trick(&mut p.at(111., 310., 1.), i, n as f32 * 0.1);
        }
        props::perk(&mut p.at(355., 802., 1.3), i, 0.5)
    }
    for i in 0..8 {
        props::part(&mut p.at(502., 852., 1.4), i)
    }
    for n in 0..3 {
        dirt::cast(&mut p, START, 1., n % 2, 12, 1., 1.)
    }
}
#[test]
fn simulate_stationary_campaign() {
    for id in RACK {
        let mut wave = vec![];
        for seed in 1..=24 {
            let mut t = Save::default().fresh(seed);
            t.gun = id;
            for _ in 0..40 {
                let mut f = Fight::new(t);
                still(120 * 120, &mut f);
                if f.done <= 0. && f.t.hp > 0 {
                    eprintln!(
                        "blocked {} wave {} at {:?} {:?}",
                        seed,
                        f.t.wave,
                        f.hero,
                        f.foes
                            .iter()
                            .map(|e| (e.k, e.p, e.vel, e.hp, e.max, e.breed, e.lurk, e.injured))
                            .collect::<Vec<_>>()
                    );
                }
                t = f.t;
                if t.hp <= 0 {
                    break;
                }
                assert!(f.done > 0.);
                let cards = draft(&t);
                let k = if t.hp < 3 && cards.contains(&11) {
                    11
                } else {
                    *[6, 13, 9, 2, 0, 3, 14, 4, 5, 16, 1]
                        .iter()
                        .find(|i| cards.contains(i))
                        .unwrap_or(&cards[0])
                };
                if t.wave % 3 == 0 {
                    t.pick(k);
                }
                t.wave += 1
            }
            wave.push(t.wave)
        }
        wave.sort();
        println!("{} stationary loss waves {:?}", GUNS[id].name, wave);
        assert!(wave[0] > 1)
    }
}

// A simple timed strafe policy. No privileged health, speed or attack changes.
#[test]
fn trail_run() {
    for id in RACK {
        let mut outcomes = vec![];
        for seed in 0..16 {
            let mut t = Save::default().fresh(631 + seed);
            t.gun = id;
            for _ in 0..31 {
                let mut f = Fight::new(t);
                let mut input = ZERO;
                for i in 0..120 * 150 {
                    if f.t.hp <= 0 || f.done > 0. {
                        break;
                    }
                    if i % 12 == 0 {
                        input = crate::rider::decide(&f);
                    }
                    f.update(input)
                }
                t = f.t;
                if t.hp <= 0 || f.done <= 0. {
                    break;
                }
                let cards = draft(&t);
                let k = if t.hp < 3 && cards.contains(&11) {
                    11
                } else {
                    *[6, 13, 9, 2, 14, 3, 4, 0, 5, 16, 12]
                        .iter()
                        .find(|i| cards.contains(i))
                        .unwrap_or(&cards[0])
                };
                if t.wave % 3 == 0 {
                    t.pick(k);
                }
                t.wave += 1
            }
            outcomes.push(t.wave)
        }
        outcomes.sort();
        println!("{} active loss waves {:?}", GUNS[id].name, outcomes);
        assert!(outcomes[14] > 5)
    }
}

#[test]
fn every_legal_attachment_set_can_complete_a_live_wave() {
    let mut combinations = 0;
    for gun in RACK {
        for mask in 0..=255u16 {
            if (mask & (mask >> 1) & 85) != 0 || points(mask) > 100 {
                continue;
            }
            let mut ticket = Save::default().fresh(501 + mask as u32);
            ticket.gun = gun;
            ticket.mods = mask;
            let mut f = Fight::new(ticket);
            let mut direction = ZERO;
            for step in 0..120 * 75 {
                if step % 12 == 0 {
                    direction = crate::rider::decide(&f);
                }
                f.update(direction);
                if f.done > 0. || f.dead > 0. {
                    break;
                }
            }
            assert!(
                f.done > 0.,
                "gun={gun} mask={mask} at {:?} hp={} foes {:?}",
                f.hero,
                f.t.hp,
                f.foes
                    .iter()
                    .map(|e| (e.k, e.p, e.vel, e.hp, e.max, e.breed, e.lurk, e.injured))
                    .collect::<Vec<_>>()
            );
            combinations += 1
        }
    }
    println!("{combinations} legal builds completed Dry Creek wave one.");
    assert!(combinations > 200)
}

#[test]
fn first_boss_to_second_region_keeps_loot_at_risk() {
    let mut g = Game::new(Save::default(), 931);
    g.act(Key::Start);
    g.f = Fight::new(Ticket {
        wave: 10,
        hp: 2,
        ..g.save.fresh(6)
    });
    g.f.pending = 0;
    g.f.spawn(7);
    g.f.foes[0].hp = 0.;
    for _ in 0..180 {
        g.update(STEP)
    }
    assert_eq!(g.scene, Scene::Play);
    assert!(!g.f.falls.is_empty());
    for _ in 0..78 {
        g.update(STEP)
    }
    assert_eq!(g.scene, Scene::Choice);
    assert_eq!(g.f.t.hp, 3);
    assert_eq!(g.save.bosses, 1);
    let bank = g.save.coins;
    assert!(g.save.ticket.is_none());
    assert!(g.f.bag.coins > 0);
    g.age = 1.;
    g.act(Key::Pick(2));
    assert_eq!(g.scene, Scene::Arrival);
    assert_eq!(g.save.coins, bank);
    g.act(Key::Continue);
    assert_eq!(g.f.t.wave, 11);
    assert_eq!(g.f.region(), 1)
}

#[test]
fn moving_past_old_corner_never_auto_fires() {
    let mut f = fresh(2, 0);
    for _ in 0..240 {
        f.update(V(1., -1.))
    }
    assert_eq!(f.fired, 0);
    assert!(f.hero.0 > 720. && f.hero.1 < 420.);
    expose(&mut f);
    f.update(ZERO);
    assert_eq!(f.fired, 1)
}

#[test]
fn double_pass_letters_and_drawings_animate_without_bitmap_assets() {
    let mut g = Game::new(Save::default(), 999);
    let mut c = Canvas::new(720, 1600);
    let mut page = Page::new();
    g.t = 0.6;
    page.draw(&mut c, &mut g);
    let before = c.px.to_vec();
    g.t = 3.2;
    page.draw(&mut c, &mut g);
    for y in 180..335 {
        let a = 720 * y + 130..720 * y + 590;
        assert!(
            c.px[a.clone()]
                .iter()
                .zip(&before[a])
                .filter(|(l, r)| l != r)
                .count()
                < 164
        );
    }
    let area = 720 * 453..720 * 975;
    let changed = before[area.clone()]
        .iter()
        .zip(&c.px[area])
        .filter(|(a, b)| a != b)
        .count();
    assert!(changed > 2200);
    let mut glyphs = Canvas::new(88, 95);
    for ch in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!'.,-?/%+".chars() {
        glyphs.px.fill(ink::W);
        ink::Pen::new(&mut glyphs).word(44., 49., 62., 70., &ch.to_string(), ink::K);
        assert!(
            glyphs.px.iter().any(|p| *p == ink::K),
            "missing stroke {ch}"
        );
    }
}

#[test]
fn muted_profile_and_swipe_shop_survive_relaunch() {
    let mut g = Game::new(Save::default(), 777);
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    g.age = 1.;
    page.draw(&mut c, &mut g);
    let sound = V(524., 102.);
    g.down(sound);
    g.up(sound);
    assert!(!g.save.audio);
    g.save.coins = 200;
    g.act(Key::Shop);
    g.age = 1.;
    page.draw(&mut c, &mut g);
    g.down(V(470., 480.));
    g.drag(V(188., 468.));
    g.up(V(188., 468.));
    assert_eq!(g.sel, 2);
    g.act(Key::Buy);
    g.act(Key::Buy);
    assert_eq!(g.scene, Scene::Store);
    g.act(Key::Part(0));
    let s = Save::decode(&g.save.encode()).unwrap();
    assert!(!s.audio);
    assert_eq!((s.equip, s.load[2], s.load[4]), (2, 1, 0));
    assert_eq!(s.coins, 200 - GUNS[2].price - PARTS[0].2)
}

#[test]
fn fully_upgraded_rides_keep_three_spendable_choices() {
    let mut t = Save::default().fresh(11);
    t.wave = 486;
    for i in 0..20 {
        if i != 11 {
            t.buffs[i] = CARDS[i].2
        }
    }
    t.hp = t.max();
    assert_eq!(draft(&t), [20, 21, 22]);
    t.hp -= 1;
    let mut options = draft(&t);
    options.sort_unstable();
    assert_eq!(options, [11, 21, 22]);
}

#[test]
fn burst_impacts_are_readable_on_all_three_bosses() {
    for w in [5, 10, 15] {
        let mut f = fresh(w, 1);
        let mut hit = false;
        for _ in 0..350 {
            f.update(ZERO);
            let mut count = 0;
            for fx in &f.fx {
                if let Art::Impact(n, _) = fx.a {
                    count += 1;
                    hit |= n > 0;
                }
            }
            assert!(count <= 1);
            if hit {
                break;
            }
        }
        assert!(hit)
    }
}

#[test]
fn every_arrival_and_each_knockout_can_be_drawn() {
    let mut c = Canvas::new(720, 1600);
    let mut p = ink::Pen::new(&mut c);
    for n in 2..=4 {
        for t in [0., 0.66, 1.25, 2.5, 3.14, 4.1, 12.] {
            stop::scene(&mut p, t, n);
        }
    }
    let mut f = fresh(5, 0);
    for k in 1..=9 {
        f.spawn(k);
        let mut e = f.foes.pop().unwrap();
        e.p = V(90. + k as f32 * 52., 720.);
        f.falls.push(fall::Fall::start(&e, V(-1., 0.), 1.4, 1));
    }
    for i in 0..18 {
        f.dead = i as f32 / 12.;
        for z in &mut f.falls {
            z.age = f.dead
        }
        action::draw_world(&mut p, &f, true);
    }
}

#[test]
fn touch_starts_at_any_height_and_only_a_tap_on_the_hearts_pauses() {
    for x in [1., 123., 360., 718.] {
        for y in [3., 110., 745., 1553., 1599.] {
            let mut g = Game::new(Save::default(), 744);
            g.act(Key::Ride);
            assert_eq!(g.scene, Scene::Play);
            let at = V(x, y);
            let d = V(if x < 360. { 1. } else { -1. }, 0.);
            g.down(at);
            assert_eq!(g.dir, ZERO);
            g.drag(at + d * 68.);
            g.update(0.092);
            assert!(g.f.velocity.0 * d.0 > 280.);
            g.drag(at);
            g.up(at);
            assert_eq!(g.dir, ZERO);
            assert_eq!(g.scene, Scene::Play);
            g.down(V(87., 106.));
            g.up(ZERO);
            assert_eq!(g.scene, Scene::Pause);
        }
    }
}
#[test]
fn camera_crosses_many_old_screens_and_enemies_keep_up() {
    let mut f = fresh(1, 0);
    for _ in 0..1200 {
        f.update(V(-1., 0.))
    }
    assert!(
        f.camera.0 < -2230.,
        "westbound camera {:?}, hero {:?}, dead {}",
        f.camera,
        f.hero,
        f.dead
    );
    assert!((f.hero - f.camera).len() < 90.);
    assert_eq!(f.fired, 0);
    assert!(f.foes.iter().all(|e| e.p.on_screen(f.camera, 400.)));
    let at = f.hero;
    for _ in 0..30 {
        f.update(ZERO)
    }
    assert_eq!(f.hero, at);
    assert!(f.fired > 0);
    assert!((f.camera - f.hero).len() < 11.)
}
#[test]
fn underfoot_grain_stays_fixed_across_tile_and_origin_seams() {
    let mut c = Canvas::new(720, 1600);
    let mut atlas = land::Atlas::default();
    for k in 0..8 {
        atlas.blit(&mut c, k, 0x3456, -359, 18);
        let here = c.px.to_vec();
        atlas.blit(&mut c, k, 0x3456, -343, 7);
        for row in 0..1589 {
            assert!(
                here[720 * row + 16..720 * row + 720] == c.px[720 * (row + 11)..720 * (row + 11) + 704]
            );
        }
        atlas.blit(&mut c, k, 0x3456, -1358, 1193);
        atlas.blit(&mut c, k, 0x3456, -359, 18);
        assert!(here == c.px[..]);
    }
}
#[test]
fn first_boss_changes_light_and_moves_to_the_wetlands() {
    let mut g = Game::new(Save::default(), 75);
    g.act(Key::Ride);
    assert_eq!(g.f.ground, land::field(g.f.t.seed, 1));
    let mut t = g.save.fresh(375);
    t.wave = 10;
    g.f = Fight::new(t);
    g.f.hero = V(-1621., 3103.);
    g.f.done = 1.94;
    g.update(0.03);
    assert_eq!(g.scene, Scene::Choice);
    g.age = 0.9;
    g.act(Key::Pick(0));
    assert_eq!(g.scene, Scene::Arrival);
    g.act(Key::Continue);
    assert_eq!(g.scene, Scene::Play);
    assert_eq!(g.f.ground, land::field(375, 2));
    assert!((g.f.hero - basin::landing(11)).len() < 110.);
    assert_eq!(g.f.camera, g.f.hero)
}
#[test]
fn every_attack_and_fall_can_be_drawn() {
    let mut c = Canvas::new(720, 1600);
    let mut p = ink::Pen::new(&mut c);
    for wave in [4, 5, 10, 15] {
        let mut f = fresh(wave, 0);
        let mut saw_hit = false;
        for n in 0..3450 {
            f.update(ZERO);
            if n % 13 == 0 || f.hurt > 0.95 {
                action::draw_world(&mut p, &f, true);
                saw_hit |= f.hurt > 0.
            }
            if f.done > 0.2 || f.dead > 1.4 {
                break;
            }
        }
        assert!(saw_hit, "wave {}", wave)
    }
}

#[test]
fn night_shrinks_and_dawn_resets_without_resetting_between_waves() {
    let mut f = fresh(3, 0);
    f.t.clock = 120 * 40;
    assert_eq!(f.dark(), 1.);
    let r = f.light_radius();
    let probe = f.hero + V(0., 600.);
    assert!(f.revealed(probe));
    f.t.clock = 120 * 74;
    assert!(!f.revealed(probe));
    assert!((0.76..0.79).contains(&(f.light_radius() / r)));
    f.t.clock = DAY - 1;
    f.update(ZERO);
    assert_eq!(f.t.clock, 0);
    assert_eq!(f.dark(), 0.);
    assert!(f.revealed(probe));
    let mut g = Game::new(Save::default(), 127);
    g.act(Key::Sky(true));
    g.act(Key::Ride);
    assert_eq!(g.f.dark(), 1.);
    let mut s = g.save.clone();
    s.choosing = true;
    s.ticket = Some(g.f.t.clone());
    s.ticket.as_mut().unwrap().clock = 120 * 34;
    let encoded = s.encode();
    let mut next = Game::new(Save::decode(&encoded).unwrap(), 128);
    next.act(Key::Ride);
    next.age = 1.;
    next.act(Key::Pick(1));
    assert_eq!(next.f.t.wave, 2);
    assert_eq!(next.f.t.clock, 120 * 34);
    // A save produced before the light cycle still opens in daylight.
    let mut fields = encoded.split_whitespace().take(44).collect::<Vec<_>>();
    fields[0] = "5";
    fields[2] = "17"; // Only the first 19 ownership bits existed then.
    let old = fields.join(" ");
    let v11 = old.as_str();
    assert_eq!(Save::decode(v11).unwrap().ticket.unwrap().clock, 0)
}
#[test]
fn a_hidden_foe_neither_attacks_nor_draws_fire() {
    let mut f = fresh(1, 0);
    f.t.clock = 120 * 52;
    f.pending = 0;
    f.spawn(3);
    let e = &mut f.foes[0];
    e.p = f.hero + V(0., -834.);
    e.born = 0.;
    e.wait = 0.;
    e.connected = false;
    still(3, &mut f);
    assert_eq!(f.foes[0].wind, 0.);
    assert_eq!(f.fired, 0);
    assert_eq!(f.target, None);
    f.foes[0].p = f.hero + V(220., 0.);
    f.foes[0].wind = STEP;
    still(1, &mut f);
    assert_eq!(f.fired, 1);
    assert!(f.foes[0].dash > 0.);
}
#[test]
fn night_mask_leaves_faint_silhouettes_and_moves_with_the_kid() {
    let mut f = fresh(1, 0);
    f.t.clock = 51 * 120;
    let mut atlas = land::Atlas::default();
    let mut c = Canvas::new(720, 1600);
    atlas.paint(&mut c, &f, true);
    let clean = c.px.to_vec();
    f.spawn(1);
    f.foes[0].p = f.hero + V(0., -885.);
    f.foes[0].born = 0.;
    atlas.paint(&mut c, &f, true);
    let changed =
        c.px.iter()
            .zip(&clean)
            .map(|(a, b)| (a & 255).abs_diff(b & 255))
            .collect::<Vec<_>>();
    assert!(changed.iter().filter(|v| **v > 2).count() > 120);
    assert!(*changed.iter().max().unwrap() < 44);
    let old = clean[277 * 720 + 360] & 255;
    f.hero.1 -= 203.;
    atlas.paint(&mut c, &f, true);
    assert!(
        (c.px[277 * 720 + 360] & 255) > old + 90,
        "light before {} and after {}",
        old,
        c.px[277 * 720 + 360] & 255
    );
    f.foes[0].p = f.hero + V(0., -176.);
    atlas.paint(&mut c, &f, true);
    assert!(
        c.px[384 * 720..565 * 720]
            .iter()
            .filter(|p| (**p & 255) < 80)
            .count()
            > 260
    )
}
#[test]
fn reload_only_marks_the_ground_and_fills_monotonically() {
    let mut f = fresh(1, 0);
    let mut c = Canvas::new(720, 1600);
    let mut count = |f: &Fight| {
        c.px.fill(ink::W);
        action::reload_mark(&mut ink::Pen::new(&mut c), f, true);
        assert!(c.px[..720 * 831].iter().all(|x| *x == ink::W));
        c.px.iter().filter(|x| **x & 255 < 95).count()
    };
    assert_eq!(count(&f), 0);
    f.ammo = 2;
    f.start_reload();
    let a = count(&f);
    f.reload = f.g.reload * 0.51;
    let b = count(&f);
    f.reload = f.g.reload * 0.02;
    let c = count(&f);
    assert!(a > 0 && b > a && c > b);
}
#[test]
fn all_nine_creatures_commit_to_contact() {
    for k in 1..=9 {
        let mut f = fresh(4, 0);
        f.cool = 60.;
        f.pending = 0;
        f.spawn(k);
        let e = &mut f.foes[0];
        e.p = f.hero + V(-117., 0.);
        e.born = 0.;
        e.wait = 0.;
        assert!(e.scale() > 1.34);
        let mut t = false;
        let mut dash = false;
        for _ in 0..240 {
            f.update(ZERO);
            let e = &f.foes[0];
            t |= e.wind > 0.;
            dash |= e.dash > 0.;
            assert!(f.shots.is_empty())
        }
        assert!(t && dash, "{k} did not attack");
        assert!(f.t.hp < 5, "{k} never made contact");
    }
}
#[test]
fn pen_shadows_transfer_weight_and_the_stone_has_parallax() {
    let mut c = Canvas::new(720, 1600);
    let mut f = fresh(1, 0);
    f.ground = 0;
    let draw = |c: &mut Canvas, f: &Fight| {
        c.px.fill(ink::W);
        let mut p = ink::Pen::new(c);
        let offset = dirt::offset(f, false);
        monument::draw(&mut p.at(offset.0, offset.1, ZOOM), f, false);
        c.px.to_vec()
    };
    let a = draw(&mut c, &f);
    f.camera.0 += 60.;
    let b = draw(&mut c, &f);
    let diff = a
        .chunks_exact(720)
        .zip(b.chunks_exact(720))
        .map(|(a, b)| {
            a[48..]
                .iter()
                .zip(&b[..672])
                .filter(|(a, b)| a != b)
                .count()
        })
        .sum::<usize>();
    assert!(diff > 780);
    let mut shadow = |stride, time| {
        c.px.fill(ink::W);
        dirt::shadow_pose(
            &mut ink::Pen::new(&mut c),
            V(200., 330.),
            1.6,
            0,
            15,
            stride,
            1.,
            time,
            false,
        );
        c.px[260 * 720..380 * 720].to_vec()
    };
    assert!(shadow(0., 0.) != shadow(0., 0.25));
    assert!(shadow(0., 0.) != shadow(12., 0.));
}
#[test]
fn sky_and_each_shop_drawing_are_live_touch_targets() {
    let mut g = Game::new(Save::default(), 1010);
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    let mut tap = |g: &mut Game, p: V| {
        g.age = 1.;
        page.draw(&mut c, g);
        g.down(p);
        g.up(p)
    };
    tap(&mut g, V(324., 1060.));
    assert!(g.night_start);
    tap(&mut g, V(72., 1512.));
    assert_eq!(g.sel, RACK[0]);
    for tab in [0, 1] {
        tap(&mut g, V(72. + tab as f32 * 144., 1512.));
        for (j, i) in RACK.into_iter().enumerate() {
            let y = if tab == 0 {
                371. + (j / 2) as f32 * 228.
            } else {
                761. + (j / 2) as f32 * 142.
            };
            tap(&mut g, V(194. + (j % 2) as f32 * 332., y));
            assert_eq!((i, Scene::Store, Panel::Fitting), (g.sel, g.scene, g.panel));
            tap(&mut g, V(78., 148.));
            assert_eq!((g.scene, g.tab), (Scene::Cover, tab));
        }
    }
    tap(&mut g, V(360., 1512.));
    tap(&mut g, V(360., 1200.));
    assert_eq!(g.f.dark(), 1.);
    assert_eq!(g.scene, Scene::Play)
}

#[test]
fn quiet_opening_gathers_into_a_pack_and_night_changes_the_cast() {
    for night in [false, true] {
        let mut f = fresh(1, 0);
        if night {
            f.t.clock = 40 * 120
        }
        f.cool = 80.;
        still(172, &mut f);
        assert_eq!(f.foes.len(), 1);
        assert_eq!(f.foes[0].k, if night { 3 } else { 1 });
        assert!(f.foes[0].hp > f.g.dmg * 2.);
        still(459, &mut f);
        assert_eq!(f.spawned, 6);
        // The single human in this group can now be eaten in daylight.
        assert!((5..=6).contains(&f.foes.len()));
        if f.foes.len() == 5 {
            assert!(f.foes.iter().all(|e| e.outlaw == 0));
        }
        assert_eq!(f.foes.iter().any(|e| e.k == 5), night)
    }
}
#[test]
fn same_hunter_moves_faster_at_night() {
    let distance = |clock| {
        let mut f = fresh(1, 0);
        f.pending = 0;
        f.t.clock = clock;
        f.spawn(1);
        let start = f.hero + V(343., 0.);
        f.foes[0].p = start;
        f.foes[0].born = 0.;
        f.cool = 99.;
        still(43, &mut f);
        (start - f.foes[0].p).len()
    };
    assert!(distance(6000) > distance(0) * 1.12)
}
#[test]
fn sixteen_second_twilight_and_graded_paper_edge() {
    let mut f = fresh(1, 0);
    let mut prev = 0.;
    for sec in 24..=40 {
        f.t.clock = sec * 120;
        let a = f.dark();
        assert!(a >= prev && a - prev < 0.095);
        prev = a;
    }
    assert_eq!(prev, 1.);
    let mut c = Canvas::new(720, 1600);
    c.px.fill(0xffb8b8b8);
    let under = c.px.to_vec();
    land::veil(&mut c, &under, &f, dirt::offset(&f, false));
    let tones = (50..750)
        .map(|y| c.px[720 * y + 360] & 255)
        .collect::<std::collections::HashSet<_>>();
    assert!(tones.len() > 80);
}
#[test]
fn every_actor_has_eight_views_at_the_same_stride() {
    let mut c = Canvas::new(352, 352);
    for kind in 0..10 {
        let mut seen = std::collections::HashSet::new();
        for j in 0..8 {
            let dir = V::dir(j as f32 * std::f32::consts::FRAC_PI_4);
            c.px.fill(ink::W);
            cast::actor(
                &mut ink::Pen::new(&mut c).pose(172., 266., dir.side() * 1.7, 1.7, 0.),
                &cast::Actor {
                    angle: dir.local_angle(),
                    kind,
                    cycle: 0.84,
                    run: 1.,
                    time: 1.2,
                    ..Default::default()
                },
            );
            let hash =
                c.px.iter()
                    .fold(0u64, |a, &b| a.wrapping_mul(31).wrapping_add(b as u64));
            assert!(seen.insert(hash), "view {j} repeated for {kind}")
        }
    }
}
#[test]
fn hits_are_selectable_without_unpausing_and_score_survives_camp() {
    let mut g = Game::new(Save::default(), 392);
    g.act(Key::Ride);
    g.f = fresh(10, 0);
    g.f.pending = 0;
    expose(&mut g.f);
    g.f.foes[0].hp = 1.;
    let mut c = Canvas::new(720, 1600);
    let mut page = Page::new();
    g.act(Key::Pause);
    g.act(Key::Options);
    for (x, i) in [(160., 0), (360., 1), (560., 2)] {
        g.age = 2.;
        page.draw(&mut c, &mut g);
        let pos = V(x, 1202.);
        g.down(pos);
        g.up(pos);
        assert_eq!(g.f.style, i);
        assert_eq!(g.save.style, i);
        assert_eq!(g.scene, Scene::Options);
    }
    g.act(Key::Back);
    assert_eq!(g.scene, Scene::Pause);
    g.act(Key::Continue);
    for _ in 0..300 {
        g.update(STEP)
    }
    assert_eq!(g.scene, Scene::Choice);
    assert!(g.f.t.score >= 100);
    assert_eq!(g.f.t.wave, 10);
    g.act(Key::Camp);
    let saved = Save::decode(&g.save.encode()).unwrap();
    assert_eq!(saved.style, 2);
    assert_eq!(saved.high, g.f.t.score);
    let mut resumed = Game::new(saved, 193);
    resumed.act(Key::Ride);
    assert_eq!(resumed.f.t.score, g.f.t.score);
    assert_eq!(resumed.f.style, 2);
    let old = Save::decode("4 20 1 0 0 0 0 0 0 1 1 0 0 0 0 0").unwrap();
    assert_eq!(old.style, 0);
    assert_eq!(old.high, 0)
}

fn near_flower() -> Fight {
    let mut f = fresh(1, 0);
    f.next = 100.;
    f.hero = f.patch.roots[4].at - plant::BOOTS - V(0., 80.);
    f.camera = f.hero;
    f
}
#[test]
fn roots_are_reachable_clear_of_monuments_and_stationary_across_seams() {
    for n in 0..128 {
        let mut t = Save::default().fresh(ink::noise(n));
        t.wave = n + 1;
        let mut f = Fight::new(t);
        let root = f.patch.roots[4].at;
        assert!((root - START - plant::BOOTS).len() > 350.);
        assert!(root.on_screen(START, -125.));
        assert!(f.terrain.trace(START, root - plant::BOOTS, 74.).is_none());
        assert_eq!(f.terrain.slide(root, 146.), root);
        f.hero = START + V(879., 1050.);
        f.settle_roots();
        assert_eq!(root, f.patch.roots[0].at);
        f.hero = START;
        f.settle_roots();
        assert_eq!(root, f.patch.roots[4].at);
    }
}
#[test]
fn opening_sounds_once_and_backing_away_cancels_it() {
    let mut f = near_flower();
    still(32, &mut f);
    assert!(f.patch.roots[4].warning > 0.4 && f.caught.is_none());
    for _ in 0..94 {
        f.update(V(0., -1.))
    }
    assert!(f.caught.is_none() && f.dead == 0.);
    assert_eq!(f.patch.roots[4].warning, 0.);
    assert_eq!(f.cues.iter().filter(|c| **c == Cue::Rustle).count(), 1)
}
#[test]
fn a_shield_saves_the_rider_and_the_plant_rearms_only_after_exit() {
    let mut f = near_flower();
    f.shield = 2;
    let hp = f.t.hp;
    still(300, &mut f);
    assert!(f.caught.is_none() && f.patch.roots[4].resting);
    assert_eq!((f.shield, f.t.hp), (1, hp));
    f.hero = START;
    still(4, &mut f);
    assert!(!f.patch.roots[4].resting);
    f.hero = f.patch.roots[4].at - plant::BOOTS;
    still(76, &mut f);
    assert_eq!(f.shield, 0);
    assert!(f.caught.is_none())
}
#[test]
fn a_new_wave_does_not_arm_a_bloom_under_the_rider() {
    let mut f = near_flower();
    f.settle_roots();
    still(301, &mut f);
    assert!(f.caught.is_none() && f.patch.roots[4].resting);
    f.hero = START;
    still(2, &mut f);
    assert!(!f.patch.roots[4].resting);
}
#[test]
fn full_swallow_locks_fire_and_movement_and_loses_unbanked_loot() {
    let mut g = Game::new(Save::default(), 411);
    g.act(Key::Ride);
    let v = g.f.patch.roots[4].at - plant::BOOTS - START;
    g.down(V(360., 930.));
    g.drag(V(360., 930.) + v.unit() * 149.);
    for _ in 0..340 {
        g.update(STEP);
        if g.f.caught.is_some() {
            break;
        }
    }
    assert!(g.f.caught.is_some());
    let fired = g.f.fired;
    let coins = g.save.coins;
    g.f.bag.coins += 37;
    assert_eq!(g.f.reload, 0.);
    g.f.ammo = 0;
    g.f.start_reload();
    assert_eq!(g.f.reload, 0.);
    for _ in 0..128 {
        g.update(STEP)
    }
    let before = g.f.caught.unwrap().age;
    g.blur();
    g.update(0.1);
    assert_eq!(before, g.f.caught.unwrap().age);
    g.act(Key::Continue);
    for _ in 0..160 {
        g.update(STEP)
    }
    assert_eq!(g.f.dead, 0.);
    assert!(g.f.t.hp > 0);
    for _ in 0..62 {
        g.update(STEP)
    }
    assert_eq!(g.f.fired, fired);
    assert!(g.f.dead > 0. && g.f.foes.len() < 3);
    assert_eq!(g.f.last, 10);
    assert!(g.f.caught.is_some() && g.f.falls.is_empty());
    for _ in 0..210 {
        g.update(STEP)
    }
    assert_eq!(g.scene, Scene::Over);
    assert_eq!(g.save.coins, coins);
    assert_eq!(g.cues.iter().filter(|c| **c == Cue::Death).count(), 1);
    assert!(g.save.ticket.is_none())
}
#[test]
fn only_the_coal_tooth_boils_on_a_fixed_drawing() {
    let mut c = Canvas::new(320, 320);
    let mut cel = |n| {
        c.px.fill(ink::W);
        use crate::graphite::*;
        let mut m = Model::new();
        m.rod(Z * 25., Z * 46., 23., 23., SOOT);
        let front = P(0., UP, DEPTH) * 23. + Z * 35.64;
        m.ball(front, 3., LAMP);
        m.draw(
            &mut ink::Pen::new(&mut c).at(160., 190., 1.6),
            91,
            n as f32 * 0.1,
            false,
            0.,
        );
        c.px.to_vec()
    };
    let a = cel(46);
    let b = cel(47);
    assert_eq!(a, cel(46));
    assert_eq!(a[142 * 320 + 173], b[142 * 320 + 173]);
    assert!((a[142 * 320 + 160] & 255) > 220);
    assert!((a[142 * 320 + 173] & 255) < 25);
    let changed = a.iter().zip(&b).filter(|(x, y)| x != y).count();
    assert!(changed > 210 && changed < 6500, "{changed}")
}
#[test]
fn night_and_day_show_different_kicking_poses_before_the_last_toe_disappears() {
    for night in [false, true] {
        let mut f = near_flower();
        if night {
            f.t.clock = 49 * 120;
        }
        let mut atlas = land::Atlas::default();
        let mut c = Canvas::new(720, 1600);
        let mut legs = vec![];
        for step in 0..440 {
            f.update(ZERO);
            if [209, 222, 245, 260, 389].contains(&step) {
                atlas.paint(&mut c, &f, true);
                let black: Vec<_> = (425..751)
                    .flat_map(|_| 280..440)
                    .enumerate()
                    .filter_map(|(n, x)| {
                        let pixel = c.px[(425 + n / 160) * 720 + x];
                        if pixel & 255 < 55 {
                            Some(n)
                        } else {
                            None
                        }
                    })
                    .collect();
                legs.push(black);
            }
        }
        assert!(legs[..4].iter().all(|v| v.len() > 120));
        assert!(legs[..4].windows(2).all(|a| a[0] != a[1]));
        assert_eq!(legs[4].len(), 0)
    }
}
#[test]
fn field_guide_wraps_through_the_new_broods_and_trap() {
    let mut g = Game::new(Save::default(), 33);
    g.act(Key::Journal);
    g.act(Key::Left);
    assert_eq!(g.info, revenant::GUIDE_END);
    let mut album = Page::new();
    let mut proof = Canvas::new(720, 1600);
    for _ in 0..revenant::COUNT {
        album.draw(&mut proof, &mut g);
        g.act(Key::Left);
    }
    for id in [29, 28] {
        assert_eq!(g.info, id);
        album.draw(&mut proof, &mut g);
        g.act(Key::Left);
    }
    assert_eq!(g.info, 16);
    for _ in 0..4 {
        g.act(Key::Left);
    }
    assert_eq!(g.info, 12);
    g.act(Key::Left);
    g.act(Key::Left);
    assert_eq!(NAMES[g.info], "GRAVEBLOOM");
    g.act(Key::Right);
    g.act(Key::Right);
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    page.draw(&mut c, &mut g);
    g.act(Key::Right);
    for _ in 0..6 + revenant::COUNT {
        g.act(Key::Right);
    }
    assert_eq!(g.info, 1);
}

#[test]
fn grounded_paws_hold_the_same_point_through_a_curved_approach() {
    for k in [1, 2, 3, 4, 5, 7, 8] {
        let mut f = fresh(1, 0);
        f.spawn(k);
        let mut e = f.foes.pop().unwrap();
        e.wind = 0.;
        e.dash = 0.;
        e.recoil = 0.;
        let terrain = monument::Terrain::default();
        let mut paths = vec![];
        let n = stride::contacts(k);
        let mut lifted = [false; 8];
        for i in 0..420 {
            let yaw = i as f32 * 0.006;
            e.dir = V::dir(yaw);
            e.p = e.p + e.dir * (STEP * 106.);
            let last = e.motion;
            stride::advance(&mut e, STEP, &mut paths, &terrain);
            let mut stable = 0;
            for j in 0..n {
                let a = last.feet[j];
                let b = e.motion.feet[j];
                if last.ready && a.z == 0. && b.z == 0. {
                    assert!(
                        (a.spot - b.spot).len() < 0.001,
                        "{k} contact {j} slipped at {i}"
                    );
                    stable += 1;
                }
                if b.z > 3. {
                    lifted[j] = true
                }
                let origin = stride::foot_origin(&e);
                let local = graphite::P::ground((b.spot - origin) * (1. / e.scale()));
                assert!(local.length() < 136., "{k} out of reach at {i}");
            }
            if last.ready {
                assert!(stable >= n / 2)
            }
        }
        assert!(lifted[..n].iter().all(|v| *v));
        assert!(paths.len() > 5);
    }
}
#[test]
fn boots_place_prints_at_the_touchdown_point_and_rest_when_stopped() {
    let mut f = fresh(1, 0);
    f.pending = 1;
    f.next = 100.;
    let mut prints = 0;
    for _ in 0..85 {
        f.update(V(1., 0.));
        for x in
            f.fx.iter()
                .filter(|a| matches!(a.a, Art::Print) && a.time == 0.)
        {
            assert!(f.boots.feet.contains(&x.p));
            prints += 1
        }
    }
    assert!(prints >= 3);
    for _ in 0..66 {
        f.update(ZERO)
    }
    for v in f.boots.joints(f.hero + plant::BOOTS) {
        assert!(v.2 < 0.01 && (v.0.abs() - 20.).abs() < 0.5)
    }
}
#[test]
fn depth_buffer_resolves_front_and_back_independently_of_draw_order() {
    use graphite::*;
    let mut c = Canvas::new(120, 120);
    let view = P(0., UP, DEPTH);
    for behind in [true, false] {
        for reverse in [true, false] {
            let mut m = Model::new();
            let centre = Z * 40.;
            let light = centre + view * (if behind { -31. } else { 31. });
            if reverse {
                m.ball(light, 7., LAMP)
            }
            m.ball(centre, 16., SOOT);
            if !reverse {
                m.ball(light, 7., LAMP)
            }
            c.px.fill(ink::W);
            m.draw(
                &mut ink::Pen::new(&mut c).at(60., 94., 1.),
                0,
                0.,
                false,
                0.,
            );
            assert_eq!((c.px[60 * 120 + 60] & 255) > 180, !behind)
        }
    }
}
#[test]
fn all_nine_falls_inherit_the_live_pose_and_come_to_rest() {
    let mut signatures = std::collections::HashSet::new();
    for k in 1..=9 {
        let mut f = fresh(2, 0);
        f.spawn(k);
        let mut e = f.foes.pop().unwrap();
        e.dir = V(0.67, 0.74);
        e.born = 0.;
        e.dash = e.span() * 0.63;
        let live = rig::live(&e, 1.352);
        let d = fall::Fall::start(&e, V(0.66, -0.33), 1.352, 1);
        let start = d.sample(0.);
        assert!((start.head - live.head).length() < 0.01);
        assert!((start.hip - live.hip).length() < 0.01);
        assert!((start.chest - live.chest).length() < 0.01);
        for (a, b) in start.limbs.iter().zip(live.limbs) {
            assert!(
                (a.tip - b.tip).length() < 0.01,
                "{k} tip {:?} -> {:?}",
                b.tip,
                a.tip
            );
            assert!((a.wrist - b.wrist).length() < 0.01);
        }
        let mut prev = start;
        let mut signature = Vec::new();
        for i in 1..=190 {
            let b = d.sample(i as f32 * d.duration() / 120.);
            assert!(b.hip.2 >= 0. && b.chest.2 >= 0. && b.head.2 >= 0.);
            for l in b.limbs {
                assert!(l.tip.2 >= 0. && l.tip.length().is_finite());
            }
            assert!(
                (b.head - prev.head).length() < 14.,
                "{k} head popped on step {i}"
            );
            if i % 20 == 0 {
                signature.push((b.hip.2 as i32, b.chest.2 as i32, b.head.2 as i32))
            }
            prev = b;
        }
        assert!(signatures.insert(signature));
        let end = d.sample(d.life());
        assert!(end.head.2 <= 13. && end.chest.2 < 23. && end.eyes < 0.01);
        assert!((prev.head - end.head).length() < 0.1);
        assert!((prev.limbs[2].tip - end.limbs[2].tip).length() < 0.1);
    }
}
#[test]
fn rear_feet_stay_in_place_through_a_planted_rake() {
    for k in 1..=9 {
        let mut f = fresh(1, 0);
        f.spawn(k);
        let mut e = f.foes.pop().unwrap();
        e.dir = V(0., 1.);
        stride::advance(&mut e, STEP, &mut f.traces, &f.terrain);
        let feet = e.motion.feet;
        let n = stride::contacts(k);
        let mut max = 0f32;
        for i in 0..=96 {
            e.dash = e.span() * (1. - i as f32 / 96.);
            stride::advance(&mut e, STEP, &mut f.traces, &f.terrain);
            let pose = rig::live(&e, i as f32 / 96.);
            for j in 0..n - 2 {
                assert_eq!(feet[j].spot, e.motion.feet[j].spot);
            }
            let v = pose.limbs[n - 1].tip;
            max = max.max(v.2);
        }
        assert!(max > 48.);
    }
}
#[test]
fn silhouettes_spawn_outside_all_four_edges() {
    for n in 1..=20 {
        let mut f = fresh(n, 0);
        for k in 1..=9 {
            f.spawn(k);
            let e = f.foes.last().unwrap();
            assert!(!e.p.on_screen(f.camera, if k >= 7 { 270. } else { 210. }));
            assert!(e.active());
        }
    }
}
#[test]
fn map_and_loadout_are_live_pause_views_in_both_directions() {
    let mut g = Game::new(Save::default(), 39);
    g.act(Key::Ride);
    g.act(Key::Pause);
    let before = g.f.t.clock;
    let mut p = Page::new();
    let mut c = Canvas::new(720, 1600);
    for (x, y, scene, bag) in [
        (360., 948., Scene::Pack, 0),
        (365., 1430., Scene::Pack, 2),
        (353., 1430., Scene::Pack, 0),
        (138., 1430., Scene::Pack, 1),
        (77., 148., Scene::Pack, 0),
        (574., 1430., Scene::Pause, 0),
    ] {
        g.update(0.12);
        p.draw(&mut c, &mut g);
        let pt = V(x, y);
        g.down(pt);
        g.up(pt);
        assert_eq!((g.scene, g.bag_page), (scene, bag));
        assert_eq!(before, g.f.t.clock);
    }
}
#[test]
fn every_spider_has_front_contacts_and_an_offset_step() {
    for k in 1..=9 {
        let n = stride::contacts(k);
        assert_eq!(
            n,
            match k {
                1 | 2 | 5 => 6,
                _ => 8,
            }
        );
        let mut f = fresh(1, 0);
        f.spawn(k);
        let e = &mut f.foes[0];
        e.p = START;
        e.dir = V(1., 0.);
        let mut split = false;
        for _ in 0..120 {
            e.p.0 += 0.83;
            stride::advance(e, STEP, &mut f.traces, &f.terrain);
            let high = e.motion.feet[..n].iter().filter(|v| v.z > 0.15).count();
            assert!(high <= n / 2);
            split |= high > 0 && high < n / 2;
        }
        assert!(split, "no rolling transfer for {k}");
    }
}
#[test]
fn both_other_plants_have_working_jaws() {
    for kind in [1, 2] {
        let mut f = fresh(1, 0);
        let root = *f.patch.roots.iter().find(|r| r.kind == kind).unwrap();
        f.hero = root.at - plant::BOOTS;
        f.terrain.refresh(f.hero, &f.t, f.ground);
        f.next = 20.;
        for _ in 0..75 {
            f.update(ZERO)
        }

        assert_eq!(f.caught.unwrap().root.kind, kind);
        for _ in 0..345 {
            f.update(ZERO)
        }
        assert_eq!(f.last, 10);
        assert!(f.dead > 0.);
    }
}
#[test]
fn night_cache_tracks_ground_changes_and_preserves_the_ink() {
    let mut f = fresh(3, 0);
    f.t.clock = 49 * 120;
    let mut cache = land::Atlas::default();
    let mut c = Canvas::new(720, 1600);
    f.spawn(5);
    f.foes[0].p = f.hero + V(36., -241.);
    f.foes[0].born = 0.;
    f.foes[0].hit = 1.;
    for ground in [3, 0, 5, 2, 7, 1, 4, 6, 3] {
        f.ground = ground;
        cache.paint(&mut c, &f, true);
        let mut next = Canvas::new(720, 1600);
        land::Atlas::default().paint(&mut next, &f, true);
        assert!(
            c.px[..] == next.px[..],
            "stale wash after switching to {ground}"
        );
    }
}

#[test]
fn field_map_tracks_the_three_rewards_and_the_next_unopened_site() {
    let mut g = Game::new(Save::default(), 99);
    g.act(Key::Ride);
    g.act(Key::Pause);
    g.act(Key::Atlas);
    assert_eq!(g.bag_page, 2);
    assert_eq!(trail::closest(&g.f).0, "CACHE");
    for (i, name) in ["LONGHORN", "NINE GRAVES", "WHALE FALL"].iter().enumerate() {
        g.act(Key::Right);
        let (target, d) = trail::closest(&g.f);
        assert_eq!(*name, target);
        let goal = g.f.hero + d;
        g.f.hero = goal;
        g.f.terrain.refresh(goal, &g.f.t, g.f.ground);
        assert_eq!(g.f.terrain.rider(goal), goal);
        let prev = g.f.bag.coins;
        trail::scavenge(&mut g.f, STEP);
        assert!(g.f.bag.coins > prev, "{name}");
        match i {
            0 => assert!(g.f.bag.guns > 0),
            1 => assert!(g.f.bag.parts > 0),
            _ => assert_eq!(g.f.shield, 1),
        }
        assert!(trail::closest(&g.f).1.len() > 150.);
    }
    g.act(Key::Back);
    g.act(Key::Back);
    assert_eq!(g.scene, Scene::Pause);
}
#[test]
fn slot_taps_only_preview_and_purchases_need_a_separate_touch() {
    let mut g = Game::new(Save::default(), 119);
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    g.act(Key::Shop);
    g.act(Key::Buy);
    let coins = g.save.coins;
    for i in [3, 2, 1, 0] {
        g.age = 1.;
        page.draw(&mut c, &mut g);
        let tap = [V(521., 389.), V(157., 783.), V(529., 783.), V(174., 389.)][i];
        g.down(tap);
        g.up(tap);
        assert_eq!(g.slot, i);
        assert_eq!(coins, g.save.coins);
        assert_eq!(g.save.load[4], 0);
    }
    g.age = 1.;
    page.draw(&mut c, &mut g);
    g.down(V(196., 1060.));
    g.up(V(196., 1060.));
    assert_eq!(g.save.coins, coins);
    for _ in 0..2 {
        page.draw(&mut c, &mut g);
        g.down(V(360., 1286.));
        g.up(V(360., 1286.));
    }
    assert_eq!(g.save.coins, coins - PARTS[0].2);
    assert_eq!(g.save.load[4], 0);
}
#[test]
fn all_landmarks_allow_an_approach_from_behind_cover() {
    for place in [trail::HORN, trail::GRAVES, trail::RIBS] {
        let mut f = fresh(1, 0);
        f.hero = START + place - plant::BOOTS;
        f.camera = f.hero;
        f.settle_roots();
        f.pending = 0;
        f.spawn(2);
        f.foes[0].p = f.hero - V(0., 450.);
        for _ in 0..120 * 21 {
            f.update(ZERO);
            if f.done > 0. {
                break;
            }
        }
        assert!(
            f.done > 0.,
            "foe failed to round {:?}, hero {:?} hp {} fired {} target {:?} position {:?}",
            place,
            f.hero,
            f.t.hp,
            f.fired,
            f.target,
            f.foes
                .iter()
                .map(|e| (e.id, e.k, e.p, e.vel, e.detour, e.hp, e.lurk))
                .collect::<Vec<_>>()
        );
    }
}
#[test]
fn the_two_small_broods_have_distinct_scales_and_live_cut_windows() {
    for (kind, id) in [(1, 3), (2, 4)] {
        let mut f = fresh(1, 0);
        f.spawn(kind);
        let e = &mut f.foes[0];
        let large = e.scale();
        e.id = id;
        assert!(e.scale() < large * 0.73);
        assert_ne!(rig::brood(e.k, e.id), 0);
        let mut contacts = 0;
        for n in 1..=100 {
            let phase = n as f32 / 100.;
            e.dash = e.span() * (1. - phase);
            let tips = rig::claws(e, phase);
            for j in 0..2 {
                if rig::cutting(e, j, phase)
                    && (tips[j] - e.p).len() > rig::reach(kind, id) * e.scale() * 0.82
                {
                    contacts += 1;
                }
            }
        }
        assert!(contacts >= 10, "{kind}");
    }
}

#[test]
fn drags_pay_nothing_and_only_a_valid_owned_drop_equips() {
    let mut g = Game::new(Save::default(), 37);
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    g.act(Key::Shop);
    g.age = 1.;
    page.draw(&mut c, &mut g);
    let drag = |g: &mut Game, x: f32, end: V| {
        g.down(V(x, 1056.));
        g.drag(end);
        g.up(ZERO);
    };
    drag(&mut g, 196., V(695., 755.));
    assert_eq!(g.save.load[4], 0);
    drag(&mut g, 196., V(320., 595.));
    assert_eq!(g.save.load[4], 4);
    assert_eq!(g.save.coins, 20);
    g.act(Key::Slot(0));
    page.draw(&mut c, &mut g);
    drag(&mut g, 196., V(361., 555.));
    assert_eq!(g.preview, Some(0));
    assert_eq!(g.save.coins, 20);
    assert_eq!(g.save.load[4], 4);
    g.act(Key::Right);
    assert!(g.preview.is_none());
    g.act(Key::Part(0));
    assert_eq!(g.save.coins, 20);
}

#[test]
fn each_illustration_has_four_distinct_tappable_seals() {
    let mut g = Game::new(Save::default(), 91);
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    g.save.owned = u32::MAX;
    for id in RACK {
        g.save.equip = id;
        g.act(Key::Shop);
        g.age = 1.;
        page.draw(&mut c, &mut g);
        for i in 0..4 {
            let marker = g
                .buttons
                .iter()
                .rev()
                .find(|b| b.key == Key::Slot(i))
                .unwrap()
                .origin;
            for off in [ZERO, V(-28., 0.), V(28., 0.), V(0., -26.), V(0., 26.)] {
                assert_eq!(g.hit(marker + off), Some(Key::Slot(i)), "{id} {i}");
            }
            g.down(marker);
            g.up(marker);
            assert_eq!(g.slot, i);
        }
        assert_eq!(g.save.coins, 20);
        assert_eq!(g.save.load[id], 0);
    }
}
#[test]
fn an_over_budget_drop_keeps_the_previous_seal_and_shows_the_preview() {
    let mut g = Game::new(Save::default(), 91);
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    g.save.parts = 255;
    g.save.load[4] = 0xa9;
    g.act(Key::Shop);
    g.act(Key::Slot(0));
    g.age = 1.;
    page.draw(&mut c, &mut g);
    g.down(V(524., 1060.));
    g.drag(V(340., 570.));
    g.up(ZERO);
    page.draw(&mut c, &mut g);
    assert_eq!(g.preview, Some(1));
    assert_eq!(g.save.load[4], 0xa9);
    assert_eq!(g.hit(V(360., 1286.)), None);
    assert_eq!(g.save.coins, 20);
}

#[test]
fn upward_stride_keeps_boot_depth_bounded_through_fast_turns() {
    let mut w = boots::Walk::default();
    let mut at = START;
    let mut contacts = 0;
    for i in 0..950 {
        let v = V(
            (i as f32 * 0.3).sin() * 0.045,
            if i % 312 < 156 { -1. } else { 1. },
        );
        at = at + v * (STEP * (230. + (i % 350) as f32));
        if w.step(at, STEP).is_some() {
            contacts += 1
        }
        for pt in w.joints(at) {
            assert!(pt.flat().1.abs() <= 12.51 && pt.0.abs() < 30. && pt.2 >= 0.);
        }
    }
    assert!(contacts > 41);
}
#[test]
fn the_two_new_starters_have_distinct_rhythms_without_shoving_the_kid() {
    let s = Save::default();
    assert_eq!(s.owned & STOCK, (1 << 4) | (1 << 20));
    for id in [4, 20] {
        let mut f = fresh(1, id);
        f.pending = 0;
        expose(&mut f);
        f.foes[0].hp = 800.;
        f.foes[0].max = 800.;
        f.foes[0].wait = 10.;
        still(47, &mut f);
        assert_eq!(f.fired, if id == 4 { 1 } else { 4 });
        assert_eq!(f.hero, START);
        let n = f.fired;
        for _ in 0..65 {
            f.update(V(0., -1.));
        }
        assert_eq!(n, f.fired);
    }
}
#[test]
fn harvest_is_once_per_body_and_night_boosts_rare_bounties() {
    for (clock, reward) in [(0, 0), (5200, 1)] {
        let mut f = fresh(1, 0);
        f.t.clock = clock;
        f.t.seed = (0..500)
            .find(|x| (31..44).contains(&(crate::ink::noise(x ^ 0x9e3779b9) % 100)))
            .unwrap();
        f.next = 100.;
        expose(&mut f);
        f.foes[0].hp = 0.;
        f.cool = 50.;
        still(1, &mut f);
        assert_eq!(f.bag.coins, reward);
        assert_eq!(f.t.xp, 5);
        f.hero = f.falls[0].at - plant::BOOTS;
        still(99, &mut f);
        assert!(f.falls[0].claimed);
        assert_eq!(f.t.xp, 12);
        let old = f.g.dmg;
        f.award(38);
        assert!(f.g.dmg > old);
        still(912, &mut f);
        assert!(f.falls.is_empty());
        assert_eq!(f.t.xp, 50);
    }
}
#[test]
fn regular_caches_yield_all_four_keepsakes_or_cash_once() {
    let mut found = 0;
    for seed in 1..=140 {
        let mut f = fresh(1, 0);
        f.t.seed = seed;
        f.hero = START + V(314., -9.) - plant::BOOTS;
        trail::scavenge(&mut f, STEP);
        let k = f.bag.reveal;
        found |= 1 << k;
        assert_eq!(f.bag.coins > 0, k == 0);
        assert_eq!(f.t.xp, 5);
        if k > 0 {
            assert_eq!(f.t.trinkets, 1 << (k - 1));
        }
        trail::scavenge(&mut f, STEP);
        assert_eq!(f.t.xp, 5);
        assert_eq!(f.bag.opened.len(), 1);
    }
    assert_eq!(found, 31);
}
#[test]
fn gold_only_deposit_works_at_every_wave_and_leaves_gear_in_bag() {
    for wave in 1..=11 {
        let mut g = Game::new(Save::default(), 22);
        g.act(Key::Ride);
        g.f.t.wave = wave;
        g.f.done = 1.;
        let bank = g.save.coins;
        g.f.bag.parts = 4;
        g.f.bag.coins = 28;
        g.goto(Scene::Choice);
        g.act(Key::Deposit);
        g.act(Key::Deposit);
        assert_eq!(g.scene, Scene::Choice);
        assert_eq!(g.save.coins, bank + 28);
        assert_eq!(g.f.bag.coins, 0);
        assert_eq!(g.f.bag.parts, 4);
    }
}
#[test]
fn each_ranch_suspends_and_restores_a_wounded_boss_then_releases_once() {
    for (i, gate) in prairie::RANCH.into_iter().enumerate() {
        let mut g = Game::new(Save::default(), 2);
        g.act(Key::Ride);
        g.f = fresh(10, 0);
        g.f.pending = 0;
        g.f.spawn(7);
        let boss = &mut g.f.foes[0];
        boss.hp = boss.max * 0.4;
        boss.injured = 1;
        boss.brood_call = 1;
        let hp = boss.hp;
        g.f.spawn(6);
        g.f.foes[1].breed = Breed::Hopper;
        g.f.hero = gate - plant::BOOTS - V(0., 186.);
        g.f.camera = g.f.hero;
        g.f.t.xp = 152;
        g.f.t.trinkets = 12;
        g.f.shield = 1;
        g.f.bag.coins = 93;
        g.f.bag.opened.insert((-2, 3, 1));
        g.update(0.03);
        assert_eq!(g.scene, Scene::Ranch);
        assert_eq!(g.ranch, i);
        let time = g.f.t.clock;
        g.update(0.1);
        assert_eq!(g.f.t.clock, time);
        let bank = g.save.coins;
        g.act(Key::Rest);
        assert_eq!(g.scene, Scene::Cover);
        let data = g.save.encode();
        assert!(Save::decode(&data).is_some());
        let mut h = Game::new(Save::decode(&data).unwrap(), 333);
        h.act(Key::Ride);
        assert_eq!(h.scene, Scene::Ranch);
        assert_eq!(h.save.coins, bank + 93);
        assert_eq!(h.f.t.xp, 152);
        assert_eq!(h.f.t.trinkets, 12);
        assert_eq!(h.f.shield, 1);
        assert!(h.f.bag.opened.contains(&(-2, 3, 1)));
        assert_eq!(h.f.foes.len(), 2);
        assert_eq!(h.f.foes[0].hp, hp);
        assert_eq!(h.f.foes[0].brood_call, 1);
        assert_eq!(h.f.foes[1].breed, Breed::Hopper);
        assert_eq!(h.f.pending, 0);
        h.act(Key::Shop);
        h.save.equip = 6;
        h.act(Key::Back);
        assert_eq!(h.scene, Scene::Ranch);
        h.act(Key::Ride);
        h.update(0.048);
        assert_eq!(h.scene, Scene::Play);
        assert_eq!(h.f.t.gun, 6);
        assert_eq!(h.f.foes.len(), 2);
        h.f.foes[0].hp *= 0.5;
        h.update(0.048);
        assert_eq!(h.f.foes.len(), 5);
    }
}
#[test]
fn three_specialists_spawn_and_only_a_close_shade_is_exposed() {
    let mut f = fresh(3, 0);
    for _ in 0..6 {
        f.spawn(0);
    }
    for k in [Breed::Matron, Breed::Weaver, Breed::Hopper] {
        assert!(f.foes.iter().any(|e| e.breed == k));
    }
    let mut f = fresh(1, 0);
    f.t.clock = 5500;
    f.next = 8.;
    f.spawn(0);
    f.spawn(0);
    let e = &f.foes[1];
    assert_eq!(e.breed, Breed::Shade);
    assert!(e.lurk > 0. && !e.active());
    f.hero = e.p - V(219., 0.);
    still(1, &mut f);
    assert_eq!(f.foes[1].lurk, 0.);
    still(80, &mut f);
    assert!(f.foes[1].active());
}

#[test]
fn map_tap_opens_a_safe_chart_and_returns_directly() {
    let mut g = Game::new(Save::default(), 6);
    g.act(Key::Ride);
    g.update(0.08);
    let at = V(622., 177.);
    g.down(at);
    g.up(at);
    assert_eq!(g.scene, Scene::Pack);
    assert_eq!(g.bag_page, 2);
    let clock = g.f.t.clock;
    g.update(0.14);
    Page::new().draw(&mut Canvas::new(720, 1600), &mut g);
    let key = V(537., 1430.);
    g.down(key);
    g.up(key);
    assert_eq!(g.scene, Scene::Play);
    assert_eq!(g.f.t.clock, clock);
}
#[test]
fn injured_leg_on_a_live_foe_and_higher_critical_exposure() {
    for critical in [true, false] {
        let mut f = fresh(1, 0);
        f.pending = 0;
        expose(&mut f);
        f.foes[0].hp = 35.;
        f.foes[0].max = 45.;
        f.foes[0].wait = 10.;
        f.fired = if critical { 5 } else { 0 };
        if critical {
            f.g.dmg = 12.5;
        }
        for _ in 0..60 {
            f.update(ZERO);
            if f.foes[0].injured > 0 {
                break;
            }
        }
        let e = &f.foes[0];
        assert_ne!(e.injured, 0);
        assert!(e.stagger > 0. && e.fury > 0.6);
        assert_eq!(e.critical, critical);
        assert_eq!(e.flare > 0.13, critical);
    }
}
#[test]
fn launched_attack_has_a_windup_and_silk_expires() {
    for (breed, k) in [(Breed::Weaver, 2), (Breed::Hopper, 6)] {
        let mut f = fresh(1, 0);
        f.pending = 0;
        f.cool = 12.;
        expose(&mut f);
        let e = &mut f.foes[0];
        e.breed = breed;
        e.k = k;
        e.wait = 0.;
        e.dir = (START - e.p).unit();
        let start = e.p;
        still(3, &mut f);
        assert!(f.foes[0].wind > 0.);
        assert!((f.foes[0].p - start).len() < 18.);
        still(105, &mut f);
        if k == 6 {
            assert!((f.foes[0].p - start).len() > 90.)
        } else {
            assert!(!f.nests.is_empty() && f.silk > 0.);
            f.foes.clear();
            f.pending = 2;
            f.next = 12.;
            still(494, &mut f);
            assert!(f.nests.is_empty() && f.silk <= 0.);
        }
    }
}

#[test]
fn cabins_have_cover_and_their_entrances_are_reachable_from_both_sides() {
    for seed in 0..24 {
        let t = Save::default().fresh(seed);
        for gate in prairie::RANCH {
            let mut field = monument::Terrain::default();
            field.refresh(gate, &t, land::field(seed, 1));
            assert!(field
                .trace(gate - V(0., 244.), gate + V(0., 93.), 0.)
                .is_some());
            let middle = gate - plant::BOOTS;
            assert_ne!(middle, field.rider(middle));
            for dy in [-192., 176.] {
                let entry = middle + V(0., dy);
                assert!(prairie::gate(entry + plant::BOOTS).is_some());
                assert_eq!(entry, field.rider(entry));
            }
        }
    }
}

#[test]
fn ash_north_up_selection_and_unpin_when_searching() {
    let mut g = Game::new(Save::default(), 99);
    g.act(Key::Start);
    g.down(V(622., 177.));
    g.up(V(622., 177.));
    g.update(0.2);
    let mut c = Canvas::new(720, 1600);
    let mut page = Page::new();
    page.draw(&mut c, &mut g);
    for k in [4, 6, 5, 3, 1, 2, 0] {
        let b = g
            .buttons
            .iter()
            .find(|b| matches!(b.key,Key::Pin(_,_,n) if n==k))
            .unwrap();
        let pos = b.origin;
        let Key::Pin(x, y, _) = b.key else {
            unreachable!()
        };
        g.down(pos);
        g.up(pos);
        let target = trail::closest(&g.f).1 + g.f.hero + plant::BOOTS;
        assert!((target - V(x as f32, y as f32)).len() < 1.);
    }
    let d = trail::closest(&g.f).1;
    g.f.hero = g.f.hero + d;
    trail::scavenge(&mut g.f, 0.);
    assert!(g.f.bag.pin.is_none());
    assert!(trail::closest(&g.f).1.len() > 85.);
}
#[test]
fn ash_grade_and_wind_on_the_same_paper() {
    let mut g = Game::new(
        Save {
            paper: 0,
            ..Save::default()
        },
        73,
    );
    g.act(Key::Start);
    let mut c = Canvas::new(720, 1600);
    let mut page = Page::new();
    for scene in [
        Scene::Play,
        Scene::Cover,
        Scene::Store,
        Scene::Ranch,
        Scene::Options,
        Scene::Pack,
    ] {
        g.goto(scene);
        if scene == Scene::Options {
            g.act(Key::Effects(4));
        }
        page.draw(&mut c, &mut g);
        let mut tint = 0;
        for (idx, &pixel) in c.px.iter().enumerate() {
            let y = idx / 720;
            if scene == Scene::Options
                && (1311..1329).contains(&y)
                && (0..4).any(|j| (idx % 720).abs_diff(128 + 155 * j + (y - 1311) / 3) <= 38)
            {
                // The four dedicated daylight paint chips intentionally retain their tints.
                let slot = (idx % 720 - 70) / 155;
                assert_eq!(
                    pixel,
                    [0xffb0b0b0, 0xffbfb5a4, 0xffc8a89d, 0xffb8ac9f][slot]
                );
            } else if scene == Scene::Cover {
                // The printed menu keeps its red brush accents even in ash mode.
                if ((pixel >> 16) & 255) > ((pixel >> 8) & 255) + 65 {
                    tint += 1;
                }
            } else if scene == Scene::Options && pulse::pigment(pixel) {
                assert!((738..815).contains(&(idx / 720)), "tint at {}", idx / 720);
                tint += 1;
            } else {
                assert_eq!((pixel >> 16) & 255, (pixel >> 8) & 255);
                assert_eq!(pixel & 255, (pixel >> 8) & 255);
            }
        }
        assert_eq!(tint > 0, matches!(scene, Scene::Options));
    }
    let mut render = |t: f32| {
        c.px.fill(0xffffffff);
        g.f.time = t;
        let mut q = ink::Pen::new(&mut c);
        land::wind(&mut q, &g.f);
        c.px.to_vec()
    };
    let a = render(0.);
    let b = render(0.51);
    assert!(a.iter().zip(b).filter(|(l, r)| **l != *r).count() > 1600);
}
#[test]
fn ash_two_sides_of_both_rails_and_pole_reaction() {
    let f = fresh(1, 0);
    let mut f2 = fresh(1, 0);
    for i in [0, 1] {
        let a = homestead::post(i, 0);
        assert_ne!(f.terrain.rider(a), a);
        let contact = f.terrain.trace(a - V(60., 0.), a + V(60., 0.), 1.).unwrap();
        assert!((contact - a).len() < 18.);
        f2.camera = a;
        let mut c = Canvas::new(720, 1600);
        let paint = |c: &mut Canvas, f: &Fight| {
            c.px.fill(0xffaaaaaa);
            let mut q = ink::Pen::new(c);
            homestead::pole(&mut q.at(360. - a.0, 800. - a.1, 1.), f, i, 0)
        };
        paint(&mut c, &f2);
        let old = c.px.to_vec();
        f2.fx.push(Fx {
            a: Art::Chip,
            p: contact,
            d: V(-1., 0.),
            time: 0.041,
            life: 0.29,
            salt: 3,
        });
        paint(&mut c, &f2);
        assert!(
            old[..720 * 540]
                .iter()
                .zip(&c.px)
                .filter(|(l, r)| l != r)
                .count()
                > 300
        );
        // Edge antialiasing can change by a few pixels while the base stays in place.
        let mask = |data: &[u32]| {
            data[720 * 800..]
                .iter()
                .filter(|px| **px & 255 < 128)
                .count()
        };
        assert!(mask(&old).abs_diff(mask(&c.px)) <= 4);
    }
}
#[test]
fn ash_riders_and_hunters_share_the_pasture() {
    for at in prairie::RANCH {
        let mut f = fresh(1, 0);
        f.hero = at + V(0., 319.) - plant::BOOTS;
        f.camera = f.hero;
        f.terrain.refresh(f.hero, &f.t, f.ground);
        f.hunt.build(f.hero, &f.t, f.ground, true);
        let path = at + V(0., 517.);
        assert!(prairie::gate(f.hero + plant::BOOTS).is_none());
        assert!(f.hunt.trace(path, f.hero, 28.).is_none());
        assert!(f.terrain.trace(path, f.hero, 28.).is_none());
        assert!(f.terrain.trace(f.hero, at - V(0., 222.), 1.).is_some());
        assert!(prairie::gate(at + V(0., 140.)).is_some());
    }
}
#[test]
fn ash_last_support_gives_way_without_a_lingering_body() {
    let mut f = fresh(1, 0);
    f.next = 200.;
    f.cool = 200.;
    expose(&mut f);
    let e = &mut f.foes[0];
    e.hp = e.max * 0.57;
    assert_eq!(e.wounds(), 1);
    e.hp = e.max * 0.35;
    assert_eq!(e.wounds(), 2);
    e.hp = e.max * 0.15;
    assert_eq!(e.wounds(), 3);
    assert!(e.drag_factor() < 0.26);
    e.wait = 30.;
    e.injured = 1;
    still(600, &mut f);
    assert!(f.foes.is_empty());
    assert_eq!(f.falls.len(), 1);
    assert!(f.falls[0].life() < 2.25);
    assert!(f.cues.iter().any(|c| matches!(c, Cue::Rupture(..))));
    still(273, &mut f);
    assert!(f.falls.is_empty());
}
#[test]
fn ash_flight_persists_only_to_the_first_solid() {
    let mut f = fresh(1, 0);
    f.next = 500.;
    f.cool = 500.;
    let pole = homestead::post(0, 0);
    f.camera = pole;
    let origin = pole + V(61., 0.);
    f.shots.push(Shot {
        volley: 1,
        track: Default::default(),
        p: origin,
        origin,
        v: V(-1250., 0.),
        power: 1.,
        crit: false,
        left: 1,
        bounce: 0,
        life: 2.,
        hits: vec![],
    });
    still(6, &mut f);
    let mark =
        f.fx.iter()
            .find(|v| matches!(v.a, Art::Wake(_, false)))
            .unwrap();
    assert!((mark.p - mark.d - origin).len() < 0.05);
    assert!(mark.p.0 > pole.0 && mark.p.0 < pole.0 + 19.);
    assert!(f.shots.is_empty());
    still(12, &mut f);
    assert!(f.fx.iter().all(|v| !matches!(v.a, Art::Wake(..))));
}

#[test]
fn flint_option_pairs_survive_a_cold_start() {
    let mut g = Game::new(Save::default(), 491);
    g.act(Key::Options);
    for m in 0..5 {
        for h in 0..3 {
            g.act(Key::Flame(m));
            g.act(Key::Ink(h));
            let mut next = Game::new(Save::decode(&g.save.encode()).unwrap(), 931);
            next.act(Key::Start);
            assert_eq!((next.f.muzzle, next.f.style), (m, h))
        }
    }
}
#[test]
fn flint_exposures_are_distinct_and_short() {
    let mut c = Canvas::new(240, 160);
    let mut seen = std::collections::HashSet::new();
    for m in 0..5 {
        for t in [0.013, 0.085] {
            c.px.fill(0xff303035);
            cast::flame(&mut ink::Pen::new(&mut c).at(64., 80., 1.8), m, t);
            if t < 0.02 {
                assert!(c.px[80 * 240 + 66] & 255 > 205);
                assert!(seen.insert(c.px.to_vec()));
            } else {
                assert!(c.px.iter().all(|&p| p == 0xff303035))
            }
        }
    }
}
#[test]
fn flint_responses_change_the_attacker_without_extra_damage() {
    let mut pushes = [0.; 3];
    for style in 0..3 {
        let mut f = fresh(1, 0);
        f.next = 300.;
        f.cool = 90.;
        f.style = style;
        expose(&mut f);
        let e = &mut f.foes[0];
        e.max = 500.;
        e.hp = 500.;
        e.wind = 0.45;
        e.lurk = 0.;
        let dir = (e.p - f.hero).unit();
        f.shots.push(Shot {
            volley: 1,
            track: Default::default(),
            origin: f.hero,
            p: e.p - dir * 4.,
            v: dir * 2700.,
            power: 9.,
            crit: false,
            left: 0,
            bounce: 0,
            life: 0.32,
            hits: vec![],
        });
        f.update(ZERO);
        let e = &f.foes[0];
        assert_eq!(e.hp, 491.);
        assert_eq!(e.response, style);
        assert_eq!(e.wind <= 0., style == 0);
        pushes[style as usize] = e.knock.len();
        assert_eq!(e.second > 0., style == 1);
        if style == 1 {
            still(26, &mut f);
            assert!(f.cues.iter().any(|v| matches!(v, Cue::Weight(1))));
            assert_eq!(f.foes[0].hp, 491.);
        }
    }
    assert!(pushes[0] < pushes[1] && pushes[1] < pushes[2])
}
#[test]
fn flint_large_death_has_one_delayed_ground_contact() {
    for k in [7, 8, 9] {
        let mut f = fresh(5, 0);
        f.next = 90.;
        f.cool = 90.;
        f.spawn(k);
        let e = f.foes.last_mut().unwrap();
        e.p = START + V(176., -160.);
        e.hp = 0.;
        e.born = 0.;
        f.update(ZERO);
        assert!(f.falls[0].large() && f.falls[0].contact() > 0.2);
        let mut count = 0;
        for _ in 0..180 {
            f.update(ZERO);
            for c in f.cues.drain(..) {
                if matches!(c, Cue::Groundfall) {
                    let body = &f.falls[0];
                    assert!((body.age - body.contact()).abs() <= STEP + 0.0001);
                    count += 1;
                }
            }
        }
        assert_eq!(count, 1);
    }
}
#[test]
fn flint_pasture_action_is_optional_across_every_field() {
    for (id, a) in prairie::RANCH.into_iter().enumerate() {
        for d in [V(0., 643.), V(-428., 357.), V(410., 223.), V(159., -273.)] {
            let mut g = Game::new(Save::default(), 421);
            g.act(Key::Start);
            g.f.hero = a + d - plant::BOOTS;
            assert_eq!(g.shelter(), Some(id));
            let key = V(360., 1372.);
            g.down(key);
            g.up(key);
            assert_eq!(g.scene, Scene::Ranch);
            assert_eq!(g.ranch, id);
            let clock = g.f.t.clock;
            g.update(0.2);
            assert_eq!(clock, g.f.t.clock);
            g.act(Key::Ride);
            assert_eq!(g.scene, Scene::Play);
            assert!(!g.sheltered);
        }
    }
    assert_eq!(prairie::pasture(START + plant::BOOTS), None);
}
#[test]
fn flint_town_streets_have_room_and_one_claim() {
    for (id, &(i, j, name)) in homestead::TOWNS.iter().enumerate() {
        let mut f = fresh(1, 0);
        let at = homestead::centre(id);
        f.bag.focus = id as u8 + 5;
        assert_eq!(trail::closest(&f).0, name);
        f.hero = at - plant::BOOTS;
        f.terrain.refresh(f.hero, &f.t, f.ground);
        f.hunt.build(f.hero, &f.t, f.ground, true);
        for map in [&f.terrain, &f.hunt] {
            assert!(
                map.trace(at - V(369., 0.), at + V(369., 0.), 28.).is_none(),
                "{name}"
            );
            let mut lots = 0;
            homestead::visible(at, |l| {
                assert!(
                    map.trace(l.at + V(0., 57.), l.at - V(0., 69.), 1.)
                        .is_some(),
                    "{name}"
                );
                lots += 1
            });
            assert!(lots >= 4)
        }
        trail::scavenge(&mut f, STEP);
        assert!(f.bag.opened.contains(&(i, j, 40 + id as u8)));
        let earned = f.bag.coins;
        assert!(earned > 0);
        trail::scavenge(&mut f, STEP);
        assert_eq!(earned, f.bag.coins)
    }
}

#[test]
fn flint_back_lane_reveals_ink_without_moving_the_building() {
    let at = prairie::RANCH[0];
    let mut f = fresh(1, 0);
    f.camera = at - V(0., 230.);
    f.hero = at - V(0., 213.) - plant::BOOTS;
    f.terrain.refresh(f.hero, &f.t, f.ground);
    let collision = f.terrain.trace(at + V(0., 130.), at - V(0., 222.), 1.);
    let render = |f: &Fight| {
        let mut c = Canvas::new(720, 800);
        c.px.fill(0xffadadae);
        homestead::cabin(
            &mut ink::Pen::new(&mut c).at(360. - at.0, 610. - at.1, 1.),
            f,
            0,
        );
        c.px.to_vec()
    };
    let rear = render(&f);
    f.hero = at + V(0., 269.);
    let front = render(&f);
    let tone = |a: &[u32]| {
        a[720 * 258..720 * 390]
            .iter()
            .map(|p| (p >> 8) & 255)
            .sum::<u32>()
    };
    assert!(tone(&rear) > tone(&front));
    assert_eq!(&front[720 * 551..], &rear[720 * 551..]);
    assert!(collision.is_some());
    assert_eq!(
        collision,
        f.terrain.trace(at + V(0., 130.), at - V(0., 222.), 1.)
    )
}

#[test]
fn gallows_rider_arsenal_and_muzzle_save_independently() {
    assert_eq!(RACK.len(), 9);
    for k in RACK {
        let mut s = Save::default();
        s.coins = 5000;
        s.rider = (k % 4) as u8;
        s.muzzle = 5 + s.rider;
        assert!(s.buy(k));
        let t = Save::decode(&s.encode()).unwrap();
        assert_eq!((t.equip, t.rider, t.muzzle), (k, s.rider, s.muzzle));
        assert_ne!(t.owned & (1 << k), 0);
    }
}
#[test]
fn gallows_new_flash_shapes_are_visible_different_and_brief() {
    let mut c = Canvas::new(440, 300);
    let mut shapes = std::collections::HashSet::new();
    for m in 5..9 {
        c.px.fill(0xff787878);
        cast::flame(&mut ink::Pen::new(&mut c).at(76., 150., 1.9), m, 0.023);
        assert!(c.px.iter().filter(|&&v| v & 255 > 226).count() > 300);
        assert!(shapes.insert(c.px.to_vec()));
        c.px.fill(0xff787878);
        cast::flame(&mut ink::Pen::new(&mut c).at(76., 150., 1.9), m, 0.135);
        assert!(c.px.iter().all(|&v| v == 0xff787878));
    }
}
#[test]
fn gallows_small_packs_dominate_the_day_and_night() {
    for night in [0, 40] {
        let mut small = 0;
        for wave in 1..10 {
            let mut f = fresh(wave, 0);
            f.t.clock = 120 * night;
            for _ in 0..15 {
                f.spawn(0)
            }
            small += f.foes.iter().filter(|e| e.scale() < 1.3).count();
        }
        assert!(small > 90, "{small} of 135");
    }
}
#[test]
fn gallows_gang_at_farm_keeps_roles_and_damage_after_rest() {
    let mut s = Save::default();
    s.rider = 3;
    let mut g = Game::new(s, 42);
    g.act(Key::Ride);
    g.f.t.wave = 2;
    g.f.pending = 0;
    g.f.gang();
    assert_eq!(g.f.foes.len(), 3);
    assert!(g.f.foes.iter().all(|e| !e.p.on_screen(g.f.camera, 136.)));
    for i in 4..=revenant::LAST {
        g.f.turned(i)
    }
    g.f.foes[1].hp = 32.;
    g.f.hero = prairie::RANCH[4] - plant::BOOTS - V(0., 186.);
    g.f.camera = g.f.hero;
    g.update(0.03);
    assert_eq!(g.scene, Scene::Ranch);
    g.act(Key::Rest);
    let mut next = Game::new(Save::decode(&g.save.encode()).unwrap(), 2);
    next.act(Key::Ride);
    assert_eq!(next.f.rider, 3);
    assert_eq!(
        next.f.foes.iter().map(|e| e.outlaw).collect::<Vec<_>>(),
        vec![1, 2, 3, 4, 5, 6, 7, 8]
    );
    assert_eq!(next.f.foes[1].hp, 32.);
}
#[test]
fn gallows_blood_lingers_after_the_pose_and_pickup_are_gone() {
    for man in [0, 1] {
        let mut f = fresh(2, 0);
        f.next = 200.;
        f.cool = 90.;
        expose(&mut f);
        f.foes[0].outlaw = man;
        f.foes[0].hp = 0.;
        f.update(ZERO);
        assert_eq!(f.falls.len(), 1);
        assert!(f.stains.is_empty());
        still(310, &mut f);
        assert!(f.falls.is_empty());
        assert_eq!(f.stains.len(), 1);
        still(680, &mut f);
        assert_eq!(f.stains.len(), 1);
        still(532, &mut f);
        if man != 0 {
            assert_eq!(f.stains.len(), 1);
            still(520, &mut f);
        }
        assert!(f.stains.is_empty());
    }
}
#[test]
fn gallows_directional_camera_settles_and_motion_toggle_works() {
    let mut f = fresh(1, 0);
    f.next = 99.;
    f.cool = 999.;
    f.beat_left = 0.138;
    f.pulse = V(-10., 4.);
    let a = dirt::offset(&f, false);
    assert!((dirt::offset(&f, true) - a).0 > 8.);
    still(24, &mut f);
    assert_eq!(dirt::offset(&f, true), dirt::offset(&f, false));
}

#[test]
fn gallows_hopper_rounds_the_shale_on_the_left_approach() {
    let mut t = Save::default().fresh(6);
    t.wave = 4;
    for side in [-1., 1.] {
        let mut f = Fight::new(t.clone());
        f.pending = 0;
        f.next = 120.;
        f.spawn(6);
        let e = &mut f.foes[0];
        e.breed = Breed::Hopper;
        e.p = V(-152.71207, 974.1548);
        e.side = side;
        e.born = 0.;
        for _ in 0..900 {
            f.update(ZERO);
            if f.foes.is_empty() {
                break;
            }
        }
        assert!(f.foes.is_empty(), "unreachable from {side}");
    }
}

#[test]
fn nightfall_contact_is_ink_first_pool_later() {
    for kill in [false, true] {
        let mut f = fresh(1, 0);
        f.next = 99.;
        f.cool = 99.;
        expose(&mut f);
        f.foes[0].hp = if kill { 4. } else { 38. };
        f.foes[0].max = 38.;
        let point = f.foes[0].p;
        let dir = (point - f.hero).unit();
        f.shots.push(Shot {
            volley: 1,
            track: Default::default(),
            origin: f.hero,
            p: point - dir * 4.,
            v: dir * 1500.,
            power: 9.,
            crit: false,
            left: 0,
            bounce: 0,
            life: 0.32,
            hits: vec![],
        });
        f.update(ZERO);
        assert!(f.fx.iter().any(|z| matches!(z.a, Art::Impact(_, false))));
        assert!(f
            .fx
            .iter()
            .any(|z| matches!(z.a,Art::Spray(dead,_,_) if dead==kill)));
        assert!(f.pulse.len() <= 2.61);
        assert_eq!(f.falls.len(), kill as usize);
        assert!(f.stains.is_empty());
        assert!(f.frozen > 0.);
        let time = f.time;
        f.update(ZERO);
        assert_eq!(time, f.time);
        assert!(f
            .fx
            .iter()
            .any(|z| matches!(z.a, Art::Spray(..)) && z.time > 0.));
        if kill {
            still(144, &mut f);
            assert_eq!(f.stains.len(), 1);
            assert!(!f.fx.iter().any(|z| matches!(z.a, Art::Spray(..))));
        }
    }
}

#[test]
fn nightfall_towns_boss_and_dread_override_sunlight() {
    let mut f = fresh(1, 0);
    assert_eq!(f.dread(), 0.);
    let open = f.light_radius();
    for i in 3..homestead::TOWNS.len() {
        f.hero = homestead::centre(i) - plant::BOOTS;
        assert_eq!(f.dread(), 1.);
        assert!(f.light_radius() < open);
        f.hero.0 += 760.;
        assert!(f.dread() > 0. && f.dread() < 1.);
    }
    for wave in [10, 20, 30, 40] {
        assert_eq!(fresh(wave, 0).dread(), 1.)
    }
    let mut g = Game::new(Save::default(), 1234);
    g.act(Key::Dread);
    g.act(Key::Marker(3));
    let mut g = Game::new(Save::decode(&g.save.encode()).unwrap(), 32);
    g.act(Key::Ride);
    assert_eq!((g.f.marker, g.f.muzzle, g.f.dread()), (3, 9, 1.));
    g.act(Key::Sky(false));
    g.act(Key::Start);
    assert_eq!((g.f.marker, g.f.dread()), (3, 0.));
}

#[test]
fn nightfall_turned_warn_then_reach_and_can_be_dodged() {
    for role in 4..=revenant::LAST {
        for dodge in [false, true] {
            let mut f = fresh(1, 0);
            f.turned(role);
            let mut e = f.foes.pop().unwrap();
            e.p = f.hero + V(75., 0.);
            e.wait = 0.;
            e.born = 0.;
            f.safe = 0.;
            let health = f.t.hp;
            f.shamble(&mut e, STEP, STEP, 1.);
            assert!(e.wind > 0.);
            assert_eq!(f.t.hp, health);
            if dodge {
                f.hero.1 += 190.;
            }
            for _ in 0..145 {
                f.shamble(&mut e, STEP, STEP, 1.)
            }
            assert_eq!(
                f.t.hp,
                if dodge { health } else { health - 1 },
                "role {role} dodge {dodge}"
            );
            if !dodge {
                assert_eq!(f.last, 16 + role as usize)
            }
        }
    }
}

#[test]
fn nightfall_crew_waits_for_a_gap_in_the_volley() {
    let mut f = fresh(2, 0);
    f.gang();
    let mut e = f.foes.pop().unwrap();
    e.p = f.hero + V(205., 0.);
    e.born = 0.;
    e.wait = 0.;
    f.foes[0].wind = 0.41;
    f.gunslinger(&mut e, STEP, STEP, 1.);
    assert_eq!(e.wind, 0.);
    f.foes[0].wind = 0.;
    f.gunslinger(&mut e, STEP, STEP, 1.);
    assert!(e.wind > 1.);
    e.stagger = 0.19;
    f.gunslinger(&mut e, STEP, STEP, 1.);
    assert_eq!(e.wind, 0.);
    assert!(f.incoming.is_empty());
}

#[test]
fn nightfall_marker_exposures_and_sound_are_distinct() {
    let mut c = Canvas::new(200, 200);
    let mut samples = std::collections::HashSet::new();
    let z = Fx {
        a: Art::Impact(1, false),
        time: 0.084,
        life: 0.25,
        p: ZERO,
        d: V(1., 0.),
        salt: 88,
    };
    for i in 0..pulse::MARKERS.len() {
        c.px.fill(0xff8e8e8e);
        pulse::contact(
            &mut ink::Pen::new(&mut c).at(100., 100., 1.4),
            &z,
            i as u8,
            false,
        );
        // The wet styles live in Spray. Exercise the same pair of effects as a real hit.
        pulse::spill(
            &mut ink::Pen::new(&mut c).at(100., 100., 1.4),
            &z,
            false,
            false,
            0,
            i as u8,
        );
        assert!(samples.insert(c.px.to_vec()));
    }
    let ring = |cue| {
        let mut m = Music::new();
        m.cue(cue);
        let mut buf = vec![0i16; 9600];
        m.render(&mut buf, 2);
        assert!(buf.iter().filter(|v| v.unsigned_abs() > 128).count() > 320);
        buf
    };
    assert_ne!(ring(Cue::Hit(0)), ring(Cue::Crit(0)))
}

#[test]
fn nightfall_flight_follows_a_bend_and_breaks_on_a_bounce() {
    let mut c = Canvas::new(280, 230);
    let mut marks = std::collections::HashSet::new();
    let mut f = fresh(1, 0);
    let mut track = pulse::Track::default();
    for j in 0..10 {
        let d = j as f32 - 6.;
        track.push(V(40. + j as f32 * 17., 60. + d * d * 2.8));
    }
    f.shots.push(Shot {
        volley: 1,
        track,
        origin: V(40., 160.),
        p: V(210., 105.),
        v: V(1150., 850.),
        power: 6.,
        crit: false,
        left: 0,
        bounce: 0,
        life: 0.38,
        hits: vec![],
    });
    for i in 0..GUNS.len() {
        f.t.gun = i;
        c.px.fill(0xff8e8e8e);
        pulse::flight(&mut ink::Pen::new(&mut c), &f);
        assert!(marks.insert(c.px.to_vec()), "flight {i}");
        assert!((52..73).any(|y| c.px[y * 280 + 139..y * 280 + 151]
            .iter()
            .any(|&v| v != 0xff8e8e8e)));
    }
    for trail in 0..5 {
        f.print.trail = trail;
        c.px.fill(0xffacacac);
        pulse::flight(&mut ink::Pen::new(&mut c), &f);
        assert!(c.px.iter().any(|&x| x == 0xffffffff));
        assert!(
            c.px.iter().all(|&x| (x & 255) >= 165),
            "dark tracer {trail}"
        );
    }
    f.shots[0].track.clear();
    f.shots[0].origin = f.shots[0].p;
    c.px.fill(0xff8e8e8e);
    pulse::flight(&mut ink::Pen::new(&mut c), &f);
    assert!(c.px.iter().all(|&v| v == 0xff8e8e8e));
}

#[test]
fn whiteout_settings_round_trip_and_live_fight() {
    for dye in 0..4 {
        for trail in 0..5 {
            for hold in 0..3 {
                let mut s = Save::default();
                s.print = Print {
                    dye,
                    trail,
                    hold,
                    power: 1,
                };
                s.muzzle = 11;
                assert_eq!(Save::decode(&s.encode()), Some(s.clone()));
                let mut g = Game::new(s.clone(), 317);
                g.act(Key::Start);
                assert_eq!(g.f.print, s.print);
                assert_eq!(g.f.muzzle, 11);
            }
        }
    }
}
#[test]
fn whiteout_pigment_and_connected_sheets() {
    let mut c = Canvas::new(512, 512);
    let bg = 0xffbababa;
    let mut cells = std::collections::HashSet::new();
    for dye in 0..4 {
        for kill in [false, true] {
            c.px.fill(bg);
            let z = Fx {
                a: Art::Spray(kill, true, crate::range::InkLoad::Creature),
                time: 0.093,
                life: 0.8,
                salt: 123,
                p: ZERO,
                d: V(1., 0.),
            };
            pulse::spray(
                &mut ink::Pen::new(&mut c).at(200., 256., 1.),
                &z,
                kill,
                true,
                dye,
            );
            let n = c.px.iter().filter(|&&x| x != bg).count();
            assert!(n > if kill { 2400 } else { 500 }, "coverage {n}");
            assert_eq!(c.px.iter().any(|&x| pulse::pigment(x)), dye != 0);
            assert!(cells.insert(c.px.to_vec()));
        }
    }
}
#[test]
fn whiteout_hold_extends_only_the_light() {
    let render = |k, hold, age| {
        let mut c = Canvas::new(368, 300);
        c.px.fill(0xff777777);
        cast::firing(
            &mut ink::Pen::new(&mut c).at(54., 156., 1.),
            0,
            0.,
            0,
            0.,
            k,
            hold,
            age,
        );
        c.px.to_vec()
    };
    let still = render(0, 0, 1.);
    for k in 0..12 {
        for (h, d) in [(0, 0.093), (1, 0.155), (2, 0.236)] {
            assert!(render(k, h, d * 0.69) != still, "flash {k} hold {h}");
            assert!(render(k, h, d + 0.005) == still);
        }
    }
}
#[test]
fn whiteout_turned_role_and_stagger_cels() {
    let mut f = fresh(3, 0);
    let mut cells = std::collections::HashSet::new();
    for role in 4..=revenant::LAST {
        f.turned(role);
        let mut e = f.foes.pop().unwrap();
        e.p = V(160., 166.);
        e.dir = V(1., 0.);
        for hit in [0., 0.5, 0.86] {
            e.hit = hit;
            let mut c = Canvas::new(320, 320);
            revenant::draw(&mut ink::Pen::new(&mut c), &e, 1.05);
            assert!(cells.insert(c.px.to_vec()));
        }
    }
}

#[test]
fn dead_run_five_waves_are_exact_and_arrive_off_camera() {
    for seed in [14, 716, 33719, 50011] {
        let mut roles = [0usize; 9];
        for wave in 1..=5 {
            let mut t = Save::default().fresh(seed);
            t.wave = wave;
            t.ambush = true;
            let mut f = Fight::new(t);
            assert_eq!((f.boss, f.pending), (0, 10));
            while f.pending > 0 {
                f.dead_run_entry()
            }
            assert_eq!(f.foes.len(), 10);
            assert_eq!(f.foes.iter().filter(|e| e.rush < 0.).count(), 2);
            for e in &f.foes {
                roles[e.outlaw as usize] += 1;
                assert!(!e.p.on_screen(f.camera, 0.));
                assert_eq!(e.outlaw == 0, e.rush < 0.);
            }
        }
        assert_eq!(roles[0], 10);
        assert_eq!(&roles[1..4], &[5, 5, 5]);
        assert_eq!(roles[4..].iter().sum::<usize>(), 25);
        assert!(roles[4..].iter().all(|&x| x > 0));
    }
}
#[test]
fn dead_run_through_ranch_and_final_bank() {
    let mut g = Game::new(Save::default(), 777);
    g.act(Key::Ambush);
    for _ in 0..4 {
        g.f.dead_run_entry();
    }
    g.f.hero = prairie::RANCH[0] - plant::BOOTS - V(0., 186.);
    g.f.camera = g.f.hero;
    g.update(0.03);
    assert_eq!(g.scene, Scene::Ranch);
    let pending = g.f.pending;
    g.act(Key::Rest);
    let mut h = Game::new(Save::decode(&g.save.encode()).unwrap(), 333);
    h.act(Key::Ride);
    assert_eq!(h.scene, Scene::Ranch);
    assert!(h.f.t.ambush);
    assert_eq!(h.f.pending, pending);
    assert_eq!(h.f.foes.len(), 6);
    assert_eq!(h.f.foes.iter().filter(|e| e.rush < 0.).count(), 1);
    h.act(Key::Ride);
    let bank = h.save.coins;
    h.f.bag.coins = 38;
    h.f.bag.guns = 1 << 15;
    h.f.t.wave = 5;
    h.f.done = 2.;
    h.update(STEP);
    assert_eq!(h.scene, Scene::Over);
    assert_eq!(h.save.coins, bank + 38);
    assert_ne!(h.save.owned & (1 << 15), 0);
    assert!(h.save.ticket.is_none());
    h.act(Key::Start);
    assert!(h.f.t.ambush);
    assert_eq!(h.f.t.wave, 1);
}
#[test]
fn new_armory_and_all_trails_survive_restart() {
    let mut s = Save::default();
    s.owned = u32::MAX;
    s.load[13..16].copy_from_slice(&[4, 0, 4]);
    for gun in 13..16 {
        s.equip = gun;
        for i in 0..24 {
            s.print.power = i / 8;
            s.print.trail = i % 8;
            let t = Save::decode(&s.encode()).unwrap();
            assert_eq!(s.load, t.load);
            assert_eq!(s.print, t.print);
            assert_eq!(t.equip, gun);
        }
    }
}
#[test]
fn pausing_navigation_never_silently_banks_or_loses_loot() {
    let mut g = Game::new(Save::default(), 727);
    g.act(Key::Ambush);
    let bank = g.save.coins;
    g.f.bag.coins = 29;
    g.act(Key::Pause);
    g.act(Key::Pack);
    g.act(Key::FindRanch);
    assert_eq!((g.bag_page, g.f.bag.focus), (2, 4));
    g.act(Key::Back);
    g.act(Key::Back);
    assert_eq!(g.scene, Scene::Pause);
    g.act(Key::Abandon);
    g.act(Key::Continue);
    assert_eq!(g.scene, Scene::Play);
    assert_eq!(g.f.bag.coins, 29);
    g.f.t.wave = 3;
    g.f.done = 2.;
    g.update(STEP);
    g.act(Key::Pack);
    g.act(Key::Deposit);
    assert_eq!(g.save.coins, bank + 29);
    g.act(Key::Back);
    g.act(Key::Abandon);
    g.act(Key::End);
    assert_eq!(g.save.coins, bank + 29);
    assert_eq!(g.scene, Scene::Cover);
}
#[test]
fn reports_are_distinct_and_ambush_cues_are_directional() {
    let signal = |cue| {
        let mut m = Music::new();
        m.cue(cue);
        let mut b = vec![0i16; 12000];
        m.render(&mut b, 2);
        b
    };
    let mut seen = std::collections::HashSet::new();
    for i in RACK {
        let b = signal(Cue::Shot(i));
        assert!(b.iter().any(|s| s.unsigned_abs() > 512));
        assert!(seen.insert(b), "duplicate audio {i}");
    }
    for dir in [-1, 1] {
        let b = signal(Cue::Rush(dir));
        let energy = |i| {
            b.iter()
                .skip(i)
                .step_by(2)
                .map(|s| (*s as f64).powi(2))
                .sum::<f64>()
        };
        assert_eq!(energy(1) > energy(0), dir > 0);
    }
}
#[test]
fn nonlethal_marks_land_late_and_dry() {
    let mut f = fresh(1, 0);
    f.next = 99.;
    f.cool = 99.;
    f.fx(
        Art::Spray(false, false, crate::range::InkLoad::Creature),
        f.hero,
        V(1., 0.),
        0.45,
    );
    still(10, &mut f);
    assert!(f.stains.is_empty());
    still(14, &mut f);
    assert_eq!(f.stains.len(), 1);
    assert!(f.stains[0].at.0 > f.hero.0);
    still(600, &mut f);
    assert!(f.stains.is_empty());
}

#[test]
fn dead_run_accepts_top_middle_and_lower_edge_of_title_button() {
    let mut c = violet::Canvas::new(720, 1600);
    let mut page = ui::Page::new();
    for tap in [1290., 1333., 1377.] {
        let mut g = Game::new(Save::default(), 145);
        g.age = 0.82;
        page.draw(&mut c, &mut g);
        let p = V(360., tap);
        assert_eq!(g.hit(p), Some(Key::Briefing));
        g.down(p);
        g.up(p);
        assert_eq!(g.scene, Scene::Briefing);
        g.age = 0.75;
        page.draw(&mut c, &mut g);
        g.down(V(360., 1335.));
        g.up(ZERO);
        assert!(g.f.t.ambush);
        assert_eq!(g.scene, Scene::Play);
    }
}

#[test]
fn perch_high_noon_is_nine_outlaws_and_one_creature_per_wave() {
    let mut g = Game::new(Save::default(), 445);
    g.act(Key::Briefing);
    g.act(Key::Noon);
    assert_eq!(g.scene, Scene::Play);
    assert_eq!(g.f.dread(), 0.);
    for w in 1..=5 {
        let mut t = g.f.t.clone();
        t.wave = w;
        let mut f = Fight::new(t);
        assert!(f.t.noon && f.t.ambush);
        while f.pending > 0 {
            f.dead_run_entry()
        }
        assert_eq!(f.foes.len(), 10);
        for i in 1..=3 {
            assert_eq!(f.foes.iter().filter(|e| e.outlaw == i).count(), 3);
        }
        assert_eq!(
            f.foes
                .iter()
                .filter(|e| e.outlaw == 0 && e.rush < 0.)
                .count(),
            1
        );
    }
}

#[test]
fn perch_visits_by_touch_and_keeps_stops_at_the_wave_ten_checkpoint() {
    let mut g = Game::new(Save::default(), 73);
    g.act(Key::Ride);
    let mut all = 0u32;
    for i in -22..23 {
        for j in -22..23 {
            crate::perch::scatter(i, j, |a| all |= 1 << (a.kind - 64))
        }
    }
    assert_eq!(all, u32::MAX);
    crate::perch::scatter(0, 0, |a| {
        let enter = a.at + V(0., 211.) - crate::plant::BOOTS;
        g.f.hero = g.f.terrain.rider(enter);
        assert_eq!(g.f.hero, enter);
        g.f.camera = g.f.hero;
        g.update(STEP);
        if a.kind == 65 {
            let y = g.visit_y();
            g.down(V(360., y));
            g.up(ZERO);
            assert_eq!(g.scene, Scene::Discovery);
            g.act(Key::Spin);
            for _ in 0..23 {
                g.update(0.1);
            }
            g.act(Key::Back);
        }
        assert!(g.f.bag.opened.contains(&a.id));
        assert_eq!(g.scene, Scene::Play);
        assert!(crate::perch::approach(&g.f).is_none());
    });
    // Perch Station now sits at the Crossing, a surveyed stop.
    assert_eq!(g.save.lore, 1 << 6);
    assert!(g.f.bag.coins >= 6);
    g.f.t.wave = 10;
    g.f.boss = 7;
    g.f.done = 2.1;
    g.update(STEP);
    g.act(Key::Camp);
    let mut resumed = Game::new(Save::decode(&g.save.encode()).unwrap(), 123);
    resumed.act(Key::Ride);
    assert_eq!(resumed.scene, Scene::Choice);
    assert_eq!(resumed.f.bag.opened.len(), 2);
}

#[test]
fn perch_slots_settle_once_and_curse_the_following_wave_only() {
    for val in [1, 3, 4] {
        let mut g = Game::new(Save::default(), 47);
        g.act(Key::Ride);
        let f = &mut g.f;
        f.t.hp = 1;
        crate::perch::scatter(0, 0, |a| {
            if a.kind == 65 {
                f.hero = a.at + V(0., 183.) - crate::plant::BOOTS;
            }
        });
        g.act(Key::Visit);
        g.act(Key::Spin);
        assert!(g.roll > 0);
        g.roll = val;
        g.act(Key::Back);
        assert_eq!(g.scene, Scene::Discovery);
        for _ in 0..40 {
            g.update(0.1)
        }
        g.act(Key::Spin);
        assert_eq!(g.roll, val);
        assert!(g.settled);
        assert_eq!(g.f.bag.coins, [0, 8, 0, 0, 32][val as usize]);
        assert_eq!(g.f.t.hp, if val == 4 { g.f.t.max() } else { 1 });
        assert_eq!(g.f.t.curse, val == 3);
        g.act(Key::Back);
        g.f.done = 2.;
        g.update(STEP);
        g.age = 1.;
        g.act(Key::Pick(0));
        assert!(!g.f.t.curse);
        assert_eq!(g.f.pending, 8);
        assert_eq!(g.f.t.blackout, val == 3);
        if val == 3 {
            assert_eq!(g.f.dread(), 1.);
        }
        g.f.done = 2.;
        g.update(STEP);
        g.age = 1.;
        g.act(Key::Pick(0));
        assert!(!g.f.t.blackout);
    }
}

#[test]
fn rook_only_black_bosses_feed_permanent_growth() {
    let mut g = Game::new(Save::default(), 1234);
    g.act(Key::Ride);
    g.f.next = 99.;
    for _ in 0..4 {
        g.f.spawn(1)
    }
    g.f.gang();
    g.f.turned(4);
    for e in &mut g.f.foes {
        e.hp = 0.;
        e.born = 0.;
    }
    g.update(0.03);
    assert_eq!(g.save.hearts, 0);
    for k in [7, 8, 9, 7] {
        g.f.spawn(k);
        g.f.foes.last_mut().unwrap().hp = 0.;
    }
    g.update(0.03);
    assert_eq!(
        g.f.fx.iter().filter(|z| matches!(z.a, Art::Organ)).count(),
        4
    );
    assert_eq!(g.save.hearts, 4);
    g.act(Key::Abandon);
    g.act(Key::End);
    g.act(Key::Roster);
    g.act(Key::Growth);
    g.act(Key::Rank(0));
    g.act(Key::Rank(1));
    assert_eq!(g.save.hearts, 0);
    assert_eq!(g.save.ranks, [1, 0, 0]);
    assert_eq!(g.save.fresh(1).hp, 6);
}

#[test]
fn perch_save_extends_previous_layout_and_restores_all_options() {
    let mut s = Save::default();
    s.owned &= (1 << 19) - 1;
    s.coins = 300;
    let mut a = s
        .encode()
        .split_ascii_whitespace()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    a.truncate(a.len() - 31 - (GUNS.len() - 19));
    a[0] = "18".into();
    let old = Save::decode(&a.join(" ")).unwrap();
    assert_eq!(old.coins, s.coins);
    assert!(s.buy(18));
    s.rider = 5;
    s.seals[18] = 3;
    s.ranks = [1, 2, 5];
    s.hearts = 42;
    s.lore = 0x80400800;
    s.mix = 2;
    s.spatter = 2;
    s.paper = 3;
    let mut t = s.fresh(5);
    t.ambush = true;
    t.noon = true;
    t.curse = true;
    t.relic = true;
    s.ticket = Some(t);
    let r = Save::decode(&s.encode()).unwrap();
    assert_eq!(s.encode(), r.encode());
    assert_eq!(r.ticket.unwrap().seal, 3);
}

#[test]
fn perch_mix_profiles_and_contacts_are_audible_and_distinct() {
    let signal = |mix, cue| {
        let mut m = Music::new();
        m.mix = mix;
        m.cue(cue);
        let mut b = vec![0i16; 96000];
        m.render(&mut b, 2);
        assert!(b.iter().any(|s| s.unsigned_abs() > 370));
        assert!(b.iter().all(|s| s.unsigned_abs() < 32767));
        assert!(b[2500..].iter().any(|s| s.unsigned_abs() > 45));
        b
    };
    let mut heard = std::collections::HashSet::new();
    for mix in 0..3 {
        for gun in [0, 16, 17, 18] {
            assert!(
                heard.insert(signal(mix, Cue::Shot(gun))),
                "mix {mix} and gun {gun}"
            )
        }
        for c in [Cue::Human(0, false), Cue::Hit(0)] {
            assert!(heard.insert(signal(mix, c)))
        }
    }
    for c in [Cue::Claws(-61, 27, 1), Cue::Snarl(47, 3), Cue::Snarl(-7, 7)] {
        assert!(heard.insert(signal(0, c)))
    }
}
#[test]
fn perch_a_living_hunter_telegraphs_with_feet_then_voice() {
    for k in [1, 2, 4, 6, 7] {
        let mut f = fresh(1, 0);
        f.next = 30.;
        f.cool = 30.;
        f.spawn(k);
        let e = &mut f.foes[0];
        e.born = 0.;
        e.lurk = 0.;
        e.wait = 0.;
        e.p = f.hero + V(535., 0.);
        let mut contacts = 0;
        let mut growl = false;
        for _ in 0..1440 {
            f.update(ZERO);
            for c in f.cues.drain(..) {
                match c {
                    Cue::Claws(x, _, which) if which == k && x > 0 => contacts += 1,
                    Cue::Snarl(_, which) if which == k => growl = true,
                    _ => (),
                }
            }
            if growl {
                break;
            }
        }
        assert!(
            contacts > 0 && growl,
            "hunter {k} steps {contacts} growl {growl}"
        );
    }
}

#[test]
fn rook_sites_collect_without_interrupting_play() {
    let mut g = Game::new(Save::default(), 414);
    g.act(Key::Ride);
    let mut all = 0u32;
    for i in -22..23 {
        for j in -22..23 {
            crate::perch::scatter(i, j, |a| {
                let bit = 1u32 << (a.kind - 64);
                if all & bit != 0 {
                    return;
                }
                all |= bit;
                g.f.hero = a.at + V(0., 168.) - crate::plant::BOOTS;
                let machine = crate::perch::entry(a).1 == 0;
                assert_eq!(crate::perch::approach(&g.f).is_some(), machine);
                g.provisions();
                assert_eq!(g.f.bag.opened.contains(&a.id), !machine);
                let gold = g.f.bag.coins;
                g.provisions();
                assert_eq!(gold, g.f.bag.coins);
                assert_eq!(g.scene, Scene::Play);
                assert_eq!(g.save.hearts, 0);
            });
        }
    }
    assert_eq!(all, u32::MAX);
    let mut bins = [0; 5];
    for n in 0..500 {
        bins[crate::perch::outcome(n) as usize] += 1;
    }
    assert_eq!(bins, [0, 300, 0, 100, 100]);
}
#[test]
fn rook_tide_has_a_pair_a_shadow_and_seventeen_turned() {
    let mut g = Game::new(Save::default(), 411);
    g.act(Key::Briefing);
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    g.age = 1.;
    page.draw(&mut c, &mut g);
    let at = g
        .buttons
        .iter()
        .find(|b| b.key == Key::Horde)
        .unwrap()
        .origin;
    g.down(at);
    g.up(at);
    assert!(g.f.t.horde);
    for wave in [1, 2, 5, 6, 10, 33] {
        let mut t = g.f.t.clone();
        t.wave = wave;
        g.save.ticket = Some(t);
        let t = Save::decode(&g.save.encode()).unwrap().ticket.unwrap();
        assert!(t.horde);
        let mut f = Fight::new(t);
        assert_eq!(f.dark(), 1.);
        assert_eq!(f.boss, 0);
        while f.pending > 0 {
            f.dead_run_entry();
        }
        assert_eq!(f.foes.len(), 20);
        assert_eq!(f.foes.iter().filter(|e| e.outlaw >= 4).count(), 17);
        assert_eq!(f.foes.iter().filter(|e| e.outlaw == 0).count(), 1);
        assert!(f
            .foes
            .windows(2)
            .any(|a| a.iter().all(|e| (1..4).contains(&e.outlaw))));
    }
}
#[test]
fn rook_paths_require_two_ranks_and_close_the_other_branch() {
    for (i, base) in FORKS.into_iter().enumerate() {
        let mut s = Save::default();
        let mut t = s.fresh(411);
        t.wave = 3;
        t.pick(base);
        t.pick(23 + 2 * i);
        assert_eq!(t.paths, 0);
        assert!(draft(&t).contains(&base));
        t.pick(base);
        assert_eq!(draft(&t)[1..], [23 + 2 * i, 24 + 2 * i]);
        for choice in [0, 1] {
            let mut u = t.clone();
            u.pick(23 + 2 * i + choice);
            u.pick(24 + 2 * i - choice);
            assert_eq!(u.paths, 1 << (2 * i + choice));
            s.ticket = Some(u.clone());
            assert_eq!(
                Save::decode(&s.encode()).unwrap().ticket.unwrap().paths,
                u.paths
            );
        }
    }
}
#[test]
fn perch_controls_accept_an_actual_tap_on_each_audio_and_ink_choice() {
    let mut g = Game::new(Save::default(), 581);
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    g.act(Key::Options);
    for k in [
        Key::Effects(3),
        Key::Mix(1),
        Key::Mix(0),
        Key::Mix(2),
        Key::Effects(4),
        Key::Paper(2),
        Key::Spatter(1),
        Key::Dye(1),
    ] {
        g.update(0.12);
        page.draw(&mut c, &mut g);
        let center = g.buttons.iter().find(|b| b.key == k).unwrap().origin;
        g.down(center);
        g.up(center);
        if let Key::Mix(j) = k {
            assert_eq!(g.save.mix, j);
            assert!(g.audition > 0.);
        }
    }
    assert_eq!((g.save.paper, g.save.print.dye, g.save.spatter), (2, 1, 1));
    for _ in 0..10 {
        g.update(0.1);
        page.draw(&mut c, &mut g);
    }
}

#[test]
fn stillwater_focus_follows_bursts_without_cycling_through_faces() {
    for rider in 0..6 {
        for gap in [0.041, 0.088, 0.34, 0.96, 1.23] {
            let mut a = acting::Acting::default();
            let mut peak = 0.0f32;
            let mut previous = None;
            for _ in 0..3 {
                for cycle in 0..6 {
                    a.fire(rider, gap);
                    if cycle == 0 {
                        assert_ne!(previous, Some(a.look));
                        previous = Some(a.look);
                    }
                    assert_eq!(previous, Some(a.look));
                    for _ in 0..(gap / STEP).ceil() as u32 {
                        a.advance(STEP, 0.);
                        peak = peak.max(a.kick);
                        assert!((-0.16..=1.18).contains(&a.kick));
                        if cycle >= 3 {
                            assert_eq!(a.focus, 1.);
                        }
                    }
                }
                assert!(peak > 0.55);
                for _ in 0..160 {
                    a.advance(STEP, 0.);
                }
                assert_eq!(a.focus, 0.);
                assert!(a.kick.abs() < 0.001 && a.brace.abs() < 0.001);
            }
        }
    }
}
#[test]
fn stillwater_aim_noise_cannot_flicker_between_front_and_back() {
    let mut a = acting::Acting::default();
    for rear in [true, false] {
        a.advance(STEP, if rear { -0.85 } else { 0. });
        for v in [-0.5, -0.42, -0.52, -0.4] {
            a.advance(STEP, v);
            assert_eq!(a.rear, rear);
        }
    }
}
#[test]
fn stillwater_options_retain_the_marker_and_nightmare_independently() {
    for nightmare in [true, false] {
        for k in 0..pulse::MARKERS.len() as u8 {
            let mut g = Game::new(Save::default(), 32);
            g.save.horror = nightmare;
            g.act(Key::Marker(k));
            let r = Save::decode(&g.save.encode()).unwrap();
            assert_eq!((r.marker, r.horror, g.f.marker), (k, nightmare, k));
        }
    }
}
#[test]
fn stillwater_contact_is_per_volley_and_can_become_critical() {
    let mut f = fresh(1, 2);
    f.cool = 9.;
    f.next = 99.;
    expose(&mut f);
    f.foes[0].max = 300.;
    f.foes[0].hp = 300.;
    let p = f.foes[0].p;
    let s = Shot {
        volley: 4,
        track: Default::default(),
        p,
        origin: f.hero,
        v: (p - f.hero).unit() * 1100.,
        power: 2.,
        crit: false,
        left: 0,
        bounce: 0,
        life: 0.9,
        hits: vec![],
    };
    for _ in 0..5 {
        f.shots.push(s.clone());
    }
    f.update(ZERO);
    assert_eq!(f.foes[0].hp, 290.);
    assert_eq!(
        f.fx.iter()
            .filter(|fx| matches!(fx.a, Art::Spray(..)))
            .count(),
        1
    );
    still(4, &mut f);
    f.shots.push(Shot {
        volley: 5,
        crit: true,
        ..s
    });
    f.update(ZERO);
    assert_eq!(
        f.fx.iter()
            .filter(|fx| matches!(fx.a, Art::Impact(..)))
            .count(),
        1
    );
    assert!(f
        .fx
        .iter()
        .any(|fx| matches!(fx.a, Art::Impact(_, true)) && fx.time == 0.));
    assert_eq!(
        f.fx.iter()
            .filter(|fx| matches!(fx.a, Art::Spray(..)))
            .count(),
        2
    );
}
#[test]
fn stillwater_stain_lands_once_even_during_hit_stop() {
    let mut f = fresh(1, 0);
    f.fx(
        Art::Spray(false, true, crate::range::InkLoad::Creature),
        f.hero,
        V(1., 0.),
        0.4,
    );
    f.fx.last_mut().unwrap().time = 0.166;
    f.frozen = 0.048;
    still(2, &mut f);
    assert_eq!(f.stains.len(), 1);
    still(12, &mut f);
    assert_eq!(f.stains.len(), 1);
}
#[test]
fn stillwater_every_rider_keeps_its_own_silhouette_on_falling() {
    let mut f = fresh(1, 0);
    f.hero = V(180., 158.);
    let mut portraits = std::collections::HashSet::new();
    for rider in 0..6 {
        f.rider = rider;
        f.dead = 0.2;
        let mut c = Canvas::new(360, 360);
        boots::down(&mut ink::Pen::new(&mut c), &f);
        assert!(portraits.insert(c.px.to_vec()));
        let mut expected = Canvas::new(360, 360);
        boots::tumble(
            &mut ink::Pen::new(&mut expected),
            f.hero + plant::BOOTS,
            f.impact,
            f.aim,
            f.dead,
            f.boots,
            f.run,
            boots::Subject::Rider(posse::dress(rider)),
            0.,
        );
        assert!(c.px[..] == expected.px[..]);
    }
}

#[test]
fn stillwater_live_burst_stays_composed_and_the_last_shot_settles() {
    for gun in [2, 6, 13, 16, 17] {
        let mut f = fresh(1, gun);
        f.next = 90.;
        f.cool = 0.;
        f.safe = 12.;
        expose(&mut f);
        let p = f.foes[0].p;
        let mut first = None;
        for _ in 0..480 {
            let e = &mut f.foes[0];
            e.hp = 30000.;
            e.max = e.hp;
            e.p = p;
            e.knock = ZERO;
            e.vel = ZERO;
            e.wait = 10.;
            f.update(ZERO);
            if f.fired == 0 {
                continue;
            }
            assert_eq!(*first.get_or_insert(f.acting.look), f.acting.look);
            assert_eq!(f.acting.offhand, f.fired % 2 == 0);
            if f.fired >= 6 {
                break;
            }
        }
        assert!(f.fired >= 6, "{gun}");
        f.done = STEP;
        still(174, &mut f);
        assert_eq!(f.acting.focus, 0.);
        assert!(f.acting.kick.abs() < 0.001);
    }
}
#[test]
fn stillwater_light_preserves_paper_tint_and_has_no_hard_edge() {
    let mut c = Canvas::new(80, 80);
    let paper = 0xffa6adcd;
    c.px.fill(paper);
    action::glow(&mut ink::Pen::new(&mut c), 40., 40., 32., 0.97);
    assert_eq!(c.px[40 * 80 + 71], paper);
    let mid = c.px[40 * 80 + 56];
    assert!(mid > paper && mid < c.px[40 * 80 + 40]);
    assert!((mid & 255) > ((mid >> 8) & 255));
}
#[test]
fn stillwater_gaze_stays_until_the_next_shot_is_ready() {
    let mut f = fresh(1, 0);
    expose(&mut f);
    let offset = f.foes[0].p - f.hero;
    f.spawn(1);
    for e in &mut f.foes {
        e.born = 0.;
        e.wait = 3.;
    }
    f.foes[1].p = f.hero + offset * 0.96;
    f.cool = 1.;
    f.target = Some(f.foes[0].id);
    f.update(ZERO);
    assert_eq!(f.target, Some(f.foes[0].id));
    f.cool = 0.;
    f.foes[1].p = f.hero + offset * 0.73;
    f.update(ZERO);
    assert_eq!(f.target, Some(f.foes[1].id));
    assert_eq!(f.fired, 1);
}

#[test]
fn carmine_all_contacts_can_be_tapped_without_altering_splash_or_pose() {
    let mut g = Game::new(Save::default(), 581);
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    g.act(Key::Options);
    g.act(Key::Effects(0));
    let old = (g.save.print.dye, g.save.style, g.save.spatter);
    for k in 0..pulse::MARKERS.len() as u8 {
        g.age = 0.86;
        page.draw(&mut c, &mut g);
        let center = g
            .buttons
            .iter()
            .find(|b| b.key == Key::Marker(k))
            .unwrap()
            .origin;
        assert_eq!(g.hit(center), Some(Key::Marker(k)));
        g.down(center);
        g.up(center);
        assert_eq!(g.f.marker, k);
        assert_eq!(g.save.marker, k);
        assert_eq!((g.save.print.dye, g.save.style, g.save.spatter), old);
    }
}

#[test]
fn undertow_flow_tracks_the_shot_and_draws_no_glyph() {
    let mut c = Canvas::new(420, 420);
    for id in 6..=10 {
        let fx = Fx {
            a: Art::Spray(false, false, crate::range::InkLoad::Creature),
            time: 0.117,
            life: 0.53,
            p: ZERO,
            d: V(1., 0.),
            salt: 1158,
        };
        let paper = 0xffaaaaaa;
        c.px.fill(paper);
        pulse::contact(
            &mut ink::Pen::new(&mut c).at(210., 210., 1.),
            &fx,
            id,
            false,
        );
        assert!(c.px.iter().all(|&t| t == paper));
        let mut print = |d: f32, t: f32| {
            let mut z = fx.clone();
            z.d = V(d, 0.);
            z.time = t;
            c.px.fill(paper);
            pulse::spill(
                &mut ink::Pen::new(&mut c).at(210., 210., 1.5),
                &z,
                false,
                false,
                0,
                id,
            );
            c.px.iter()
                .enumerate()
                .filter(|(_, v)| pulse::pigment(**v))
                .map(|(i, _)| (i % 420) as i64 - 210)
                .sum::<i64>()
        };
        assert!(print(1., 0.137) > 0 && print(-1., 0.137) < 0, "{id}");
        assert_eq!(print(1., 0.52), 0);
    }
}
#[test]
fn undertow_new_gear_roundtrip_and_older_save() {
    let mut s = Save::default();
    s.owned &= (1 << 19) - 1;
    let mut fields: Vec<_> = s.encode().split_whitespace().map(str::to_owned).collect();
    fields.truncate(fields.len() - 13);
    fields[0] = "20".into();
    let r = Save::decode(&fields.join(" ")).unwrap();
    assert_eq!(r, s);
    s.coins = 9000;
    s.parts = 255;
    for id in RACK {
        assert!(s.buy(id));
        s.seals[id] = (id % 4) as u8;
        s.load[id] = 5;
        s.ticket = Some(s.fresh(144));
        assert_eq!(Save::decode(&s.encode()), Some(s.clone()));
    }
    assert_eq!(s.owned & STOCK, STOCK);
}
#[test]
fn undertow_draw_all_new_items_and_audition() {
    let mut c = Canvas::new(720, 1600);
    let mut music = Music::new();
    let mut seen = std::collections::HashSet::new();
    for id in RACK {
        c.px.fill(0xff808080);
        let mut p = ink::Pen::new(&mut c);
        cast::plate(&mut p.at(360., 360., 1.), id);
        cast::firing(&mut p.at(120., 810., 3.), id, 0., 0, 1., 9, 1, 0.018);
        pulse::jet(&mut p.at(120., 1200., 3.), id, 0.045);
        assert!(seen.insert(c.px.to_vec()));
        music.cue(Cue::Shot(id));
        let mut samples = [0i16; 4800];
        music.render(&mut samples, 2);
        assert!(samples.iter().any(|v| v.unsigned_abs() > 180));
    }
}
#[test]
fn undertow_desert_eagle_kick_is_transient() {
    let mut f = fresh(1, 19);
    expose(&mut f);
    f.cool = 0.;
    for _ in 0..25 {
        f.update(ZERO);
        if f.fired > 0 {
            break;
        }
    }
    assert!(f.push.len() > 45.);
    assert!(f.push.0 * f.aim.0 + f.push.1 * f.aim.1 < 0.);
    f.cool = 9.;
    for _ in 0..45 {
        f.update(ZERO)
    }
    assert!(f.push.len() < 6.);
}

#[test]
fn undertow_shelves_can_be_used_from_equipped_and_locked_items() {
    let mut game = Game::new(Save::default(), 102);
    let mut pg = Page::new();
    let mut c = Canvas::new(720, 1600);
    game.act(Key::Shop);
    for (id, x) in [(20, 255.), (15, 675.), (18, 605.), (4, 115.), (20, 255.)] {
        game.age = 0.4;
        game.flip = 0.;
        pg.draw(&mut c, &mut game);
        assert_eq!(game.hit(V(x, 340.)), Some(Key::Shelf(id)));
        game.down(V(x, 340.));
        game.up(V(x, 340.));
        assert_eq!(game.sel, id);
    }
    game.act(Key::Buy);
    assert_eq!(game.save.equip, 20);
    pg.draw(&mut c, &mut game);
    assert_eq!(game.hit(V(535., 340.)), Some(Key::Shelf(17)));
}
#[test]
fn undertow_wet_ink_keeps_its_colour_and_lands_once_at_night() {
    for id in 6..=10 {
        let mut g = Game::new(Save::default(), 442);
        g.act(Key::Marker(id));
        g.act(Key::Start);
        g.f.t.clock = 48 * 120;
        let pos = g.f.hero + V(55., -20.);
        g.f.fx(
            Art::Spray(false, false, crate::range::InkLoad::Creature),
            pos,
            V(1., 0.),
            0.53,
        );
        g.f.fx.last_mut().unwrap().time = 0.117;
        let mut c = Canvas::new(720, 1600);
        Page::new().draw(&mut c, &mut g);
        let red = c.px.iter().filter(|&&x| pulse::pigment(x)).count();
        assert!(red > 55, "{id} pigment lost ({red})");
        for _ in 0..12 {
            g.f.update(ZERO);
        }
        assert_eq!(g.f.stains.len(), 1);
    }
}

#[test]
fn undertow_ink_is_the_only_colour_on_ash_and_never_tints_the_armory() {
    let mut g = Game::new(Save::default(), 101);
    assert_eq!(
        (
            g.save.paper,
            g.save.marker,
            g.save.print.dye,
            g.save.spatter
        ),
        (0, 0, 2, 0)
    );
    let gray = |v: u32| (v & 255) * 0x010101 == v & 0xffffff;
    let mut pg = Page::new();
    let mut c = Canvas::new(720, 1600);
    g.act(Key::Shop);
    for id in RACK {
        g.act(Key::Shelf(id));
        g.save.paper = (id % 4) as u8;
        g.save.marker = 6 + (id % 5) as u8;
        g.flip = 0.;
        g.age = 1.;
        pg.draw(&mut c, &mut g);
        assert!(c.px.iter().all(|&px| gray(px)), "colour in catalogue {id}");
    }
    let mut g = Game::new(Save::default(), 101);
    g.act(Key::Start);
    pg.draw(&mut c, &mut g);
    assert!(c.px.iter().all(|&px| gray(px)), "fresh game on Ash paper");
    let pos = g.f.hero + V(60., 10.);
    g.f.fx(
        Art::Spray(false, false, crate::range::InkLoad::Creature),
        pos,
        V(1., 0.),
        0.53,
    );
    g.f.fx.last_mut().unwrap().time = 0.13;
    pg.draw(&mut c, &mut g);
    assert!(c.px.iter().any(|&px| pulse::pigment(px)));
    assert!(c.px.iter().all(|&px| gray(px) || pulse::pigment(px)));
}

#[test]
fn sable_planted_boot_holds_in_eight_directions() {
    for role in 1..=8 {
        let mut f = fresh(1, 0);
        f.spawn(1);
        let mut e = f.foes.pop().unwrap();
        e.outlaw = role;
        for oct in 0..8 {
            e.dir = V::dir(oct as f32 * std::f32::consts::FRAC_PI_4);
            e.soles = Default::default();
            e.side = e.dir.side();
            e.p = V(0., 0.);
            let mut planted = 0;
            let mut rise = [0f32; 2];
            let mut traces = vec![];
            for frame in 0..480 {
                e.p = e.p + e.dir * (STEP * 95.);
                let support = 1 - e.soles.swing;
                let previous = e.soles.feet[support];
                tread::step(&mut e, STEP, &mut traces);
                let a = tread::Figure::live(&e, frame as f32 * STEP);
                if frame > 60 && e.soles.swing != support {
                    let boot = a.ankle[support].flat();
                    let world = e.p + plant::BOOTS + V(boot.0 * a.side, boot.1) * boots::SIZE;
                    assert!(
                        (world - previous).len() < 0.045,
                        "role {role}, heading {oct}, {frame}: drift {}",
                        (world - previous).len()
                    );
                    assert!(a.ankle[support].2.abs() < 0.0001);
                    planted += 1;
                }
                for i in 0..2 {
                    rise[i] = rise[i].max(a.ankle[i].2)
                }
            }
            assert!(planted > 380 && traces.len() >= 7);
            assert!(rise.iter().all(|h| *h > 0.75));
            if role >= 4 {
                assert!(rise[e.id as usize % 2] < rise[1 - e.id as usize % 2] * 0.89)
            }
        }
    }
}
#[test]
fn sable_fall_keeps_live_joints_and_moves_during_hit_stop() {
    for role in 1..=8 {
        let mut f = fresh(1, 0);
        f.spawn(1);
        let mut e = f.foes.pop().unwrap();
        e.outlaw = role;
        e.side = -1.;
        e.dir = V(-0.8, 0.6);
        e.step = 1.;
        e.born = 0.;
        for _ in 0..89 {
            e.p = e.p + e.dir * (STEP * 111.);
            tread::step(&mut e, STEP, &mut f.traces);
        }
        let live = tread::Figure::live(&e, 0.77);
        let death = fall::Fall::start(&e, V(0.8, 0.35), 0.77, 0);
        let mut prev = live;
        let start = death.man.unwrap().fall(0., death.push);
        for (x, y) in [
            (start.hip, live.hip),
            (start.head, live.head),
            (start.chest, live.chest),
            (start.tool, live.tool),
        ] {
            assert!((x - y).length() < 0.001)
        }
        for i in 0..2 {
            assert!((start.knee[i] - live.knee[i]).length() < 0.001);
            assert!((start.wrists[i] - live.wrists[i]).length() < 0.001);
            assert!((start.ankle[i] - live.ankle[i]).length() < 0.001);
        }
        for n in 1..=125 {
            let a = live.fall(n as f32 * STEP, death.push);
            assert!((a.head - prev.head).length() < 10., "{role} {n}");
            assert!(a.hip.2 > 0. && a.chest.2 > 0. && a.head.2 > 0.);
            if n == 1 {
                assert!((a.head - live.head).length() > 0.3)
            }
            if n > 108 {
                assert!((a.head - prev.head).length() < 0.24)
            }
            prev = a;
        }
        assert!(prev.head.2 < 16. && prev.chest.2 < 10.);
        f.falls.push(death);
        f.frozen = 0.65;
        for _ in 0..60 {
            f.update(ZERO)
        }
        assert!(f.falls[0].age > 0.49);
        assert_eq!(f.stains.len(), 1);
        assert!((f.stains[0].at - death.pool().at).len() < 0.001);
    }
}
#[test]
fn sable_lettering_has_fixed_grain_and_tilt() {
    use violet::Canvas;
    let mut c = Canvas::new(420, 180);
    let mut paint = |cut: bool| {
        c.px.fill(ink::W);
        let mut p = ink::Pen::new(&mut c);
        p.script = true;
        p.text(210., 66., 73., 390., "HIGH MOON", ink::K, 0., 1.9);
        p.pose(210., 140., 1., 1., if cut { 0.06 } else { 0. })
            .text(0., 0., 27., 334., "RIDE OUT", ink::K, 0., 1.24);
        c.px.to_vec()
    };
    let a = paint(false);
    assert!(a == paint(false));
    assert!(a != paint(true));
    assert!(a.iter().filter(|v| **v & 255 < 85).count() > 6000);
    assert!(
        a.iter()
            .filter(|v| **v & 255 > 85 && **v & 255 < 234)
            .count()
            > 350
    );
}

#[test]
fn sable_sprint_pivot_and_stop() {
    for role in 1..=8 {
        let mut g = tread::Gait::default();
        let mut at = ZERO;
        let mut dir = V(1., 0.);
        for n in 0..400 {
            if n % 60 == 0 {
                dir = dir.normal()
            }
            if n == 232 {
                dir = dir * (-1.)
            }
            at = at + dir * (STEP * 244.);
            g.advance(at, STEP, role, 42, dir);
            for v in g.feet {
                assert!(graphite::P::ground(v - at).length() < 54., "{role} {n}");
            }
        }
        for _ in 0..120 {
            g.advance(at, STEP, role, 42, dir);
        }
        let rest = g.feet;
        for _ in 0..32 {
            assert!(g.advance(at, STEP, role, 42, dir).is_none());
            assert_eq!(g.feet, rest);
        }
        assert!(g.weight < 0.001);
    }
}
#[test]
fn sable_guide_tracks_the_same_feet_at_different_refresh_rates() {
    let mut f = fresh(1, 0);
    let mut c = violet::Canvas::new(104, 128);
    for role in 4..=8 {
        f.turned(role);
        let mut a = f.foes.pop().unwrap();
        let mut b = a;
        for tick in 0..=264 {
            let t = tick as f32 / 60.;
            let mut p = ink::Pen::new(&mut c);
            revenant::study(&mut p, &mut a, t);
            if tick % 4 == 0 {
                revenant::study(&mut p, &mut b, t);
                for i in 0..2 {
                    assert!((a.soles.feet[i] - b.soles.feet[i]).len() < 0.001);
                }
            }
        }
    }
}

#[test]
fn hollow_midnight_by_touch_five_waves_and_save() {
    let mut g = Game::new(Save::default(), 444);
    let mut p = ui::Page::new();
    let mut c = Canvas::new(720, 1600);
    for (y, key) in [(1333., Key::Briefing), (794., Key::Midnight)] {
        g.age = 1.;
        p.draw(&mut c, &mut g);
        let b = V(360., y);
        assert_eq!(g.hit(b), Some(key));
        g.down(b);
        g.up(b);
    }
    assert_eq!(g.scene, Scene::Play);
    let mut roles = [false; 4];
    for wave in 1..=5 {
        let mut t = g.f.t.clone();
        t.wave = wave;
        g.save.ticket = Some(t);
        let saved = Save::decode(&g.save.encode()).unwrap().ticket.unwrap();
        assert!(saved.midnight && saved.noon && saved.ambush);
        let mut f = Fight::new(saved);
        while f.pending > 0 {
            f.dead_run_entry();
        }
        assert_eq!(f.foes.len(), 10);
        assert_eq!(
            f.foes
                .iter()
                .filter(|e| (1..=3).contains(&e.outlaw))
                .count(),
            9
        );
        assert_eq!(f.foes.iter().filter(|e| e.outlaw == 0).count(), 1);
        for e in &f.foes {
            roles[e.badge as usize] = true;
        }
        for time in [0, 8799, DAY - 1] {
            f.t.clock = time;
            assert_eq!((f.dark(), f.dread()), (1., 0.));
        }
    }
    assert!(roles.into_iter().all(|x| x));
}
#[test]
fn hollow_held_drawings_ignore_burst_cadence() {
    use crate::acting::{cel, Acting};
    let mut faces = Vec::new();
    for id in RACK {
        let mut a = Acting::default();
        a.weapon = id;
        let mut sequence = Vec::new();
        for i in 0..300 {
            if i % 10 == 0 {
                a.fire(0, 0.09)
            }
            a.advance(STEP, -0.1);
            if i >= 10 {
                let c = cel(a, (i % 2) as f32, 0.);
                if sequence.last() != Some(&c) {
                    sequence.push(c);
                }
            }
        }
        assert_eq!(sequence.len(), 2, "{id}");
        if !faces.contains(&sequence[0]) {
            faces.push(sequence[0]);
        }
    }
    assert!(faces.len() >= 8);
}
#[test]
fn hollow_field_guide_draws_every_person_and_tab() {
    let mut g = Game::new(Save::default(), 274);
    let mut page = ui::Page::new();
    let mut c = Canvas::new(720, 1600);
    g.act(Key::Journal);
    for (x, n) in [(360., 17), (148., 1), (572., 22)] {
        g.age = 1.;
        page.draw(&mut c, &mut g);
        let at = V(x, 295.);
        assert_eq!(g.hit(at), Some(Key::GuidePage(n)));
        g.down(at);
        g.up(at);
        assert_eq!(g.info, n);
    }
    let mut studies = Vec::new();
    for n in 22..28 {
        assert_eq!(g.info, n);
        g.flip = 0.;
        g.t = 1.62;
        page.draw(&mut c, &mut g);
        let slice = &c.px[335 * 720..680 * 720];
        let key = slice.iter().fold(0u32, |a, b| a.rotate_left(5) ^ b);
        assert!(!studies.contains(&key));
        studies.push(key);
        g.act(Key::Right);
    }
    assert_eq!(g.info, 22);
    g.act(Key::Left);
    assert_eq!(g.info, 27);
}
#[test]
fn hollow_midnight_meal_priority_interrupt_and_swallow() {
    let pair = || {
        let mut f = fresh(1, 0);
        f.t.midnight = true;
        f.foes.clear();
        f.spawn(3);
        f.spawn(1);
        f.foes[1].outlaw = 1;
        for (i, e) in f.foes.iter_mut().enumerate() {
            e.p = f.hero + V(16. + 119. * i as f32, -245.);
            e.born = 0.;
            e.lurk = 0.;
            e.wait = 1.;
            e.wind = 0.;
            e.dash = 0.;
        }
        f
    };
    let mut f = pair();
    f.hero = f.foes[0].p;
    f.feed(STEP);
    assert!(f.meal.is_none());
    let mut f = pair();
    f.feed(STEP);
    assert!(f.meal.is_some());
    f.foes[0].hp = 0.;
    f.feed(STEP);
    assert!(f.meal.is_none() && f.foes[1].active());
    let mut f = pair();
    f.feed(STEP);
    let initial = f.bag.coins;
    f.foes.swap(0, 1);
    for _ in 0..160 {
        f.feed(STEP);
    }
    assert!(f.meal.is_none());
    assert_eq!(f.foes.len(), 1);
    assert_eq!(f.foes[0].outlaw, 0);
    assert_eq!(f.bag.coins, initial);
}
#[test]
fn hollow_voiced_attacks_and_footsteps() {
    let samples = |c| {
        let mut m = Music::new();
        m.cue(c);
        let mut b = vec![0i16; 72000];
        m.render(&mut b, 2);
        b
    };
    let mut waves = Vec::new();
    for c in [
        Cue::Snarl(66, 3),
        Cue::Cry(-60, 5),
        Cue::Tread(-21, 36, 0),
        Cue::Tread(66, 36, 2),
    ] {
        let b = samples(c);
        assert!(b.iter().any(|x| x.unsigned_abs() > 180));
        assert!(!waves.contains(&b));
        waves.push(b);
    }
}
#[test]
fn hollow_three_distinct_cover_prints() {
    let mut g = Game::new(Save::default(), 1);
    g.age = 1.;
    let mut p = ui::Page::new();
    let mut c = Canvas::new(720, 1600);
    let mut skies: Vec<Vec<u32>> = vec![];
    for k in [Key::Sky(false), Key::Sky(true), Key::Dread] {
        g.act(k);
        p.draw(&mut c, &mut g);
        let sky = &c.px[399 * 720..785 * 720];
        for other in &skies {
            let n = other
                .iter()
                .zip(sky)
                .filter(|(a, b)| (**a & 255).abs_diff(**b & 255) > 40)
                .count();
            assert!(n > 48000, "only {n} strongly changed pixels");
        }
        skies.push(sky.to_vec());
    }
}

#[test]
fn hollow_first_waves_have_natural_interceptions() {
    // Start through the real challenge path, with the default rider. No
    // positions or cooldowns are overridden. Count each grab only once,
    // including when hit stop stretches the last few frames.
    let mut encounters = 0;
    for seed in 8701..8741 {
        let mut g = Game::new(Save::default(), seed);
        g.act(Key::Midnight);
        let f = &mut g.f;
        for _ in 0..120 * 40 {
            let before = f.meal;
            f.update(ZERO);
            if let Some(m) = before {
                if m.age > 1.17
                    && f.meal.is_none()
                    && !f.foes.iter().any(|e| e.id == m.prey)
                    && f.foes.iter().any(|e| e.id == m.hunter && e.active())
                {
                    encounters += 1;
                    eprintln!("Feeding in {seed} at {:.2} s", f.time);
                    break;
                }
            }
            if f.done > 0. || f.dead > 0. {
                break;
            }
        }
    }
    assert!(
        encounters >= 10,
        "Only {encounters} of forty crossings completed."
    );
}

// Blot. Exercise both live hit paths and the hand-off to the ground layer.
#[test]
fn blot_options_survive_a_save_without_changing_shape_or_colour() {
    for shape in 0..3 {
        let mut old = Save::default();
        old.spatter = shape;
        assert_eq!(Save::decode(&old.encode()).unwrap().people_ink, 1);
        for amount in 0..3 {
            let mut g = Game::new(old.clone(), 444);
            g.act(Key::Options);
            g.act(Key::Effects(4));
            g.act(Key::Dye(1));
            let mut page = Page::new();
            let mut c = Canvas::new(720, 1600);
            g.age = 0.89;
            page.draw(&mut c, &mut g);
            let point = g
                .buttons
                .iter()
                .find(|b| b.key == Key::PeopleInk(amount))
                .unwrap()
                .origin;
            g.down(point);
            g.up(point);
            assert_eq!(g.f.people_ink, amount);
            let save = Save::decode(&g.save.encode()).unwrap();
            assert_eq!(
                (save.spatter, save.people_ink, save.print.dye),
                (shape, amount, 1)
            );
            let mut resumed = Game::new(save, 555);
            resumed.act(Key::Start);
            assert_eq!(resumed.f.people_ink, amount);
        }
    }
}
#[test]
fn blot_landing_is_stable_after_changing_the_amount() {
    for role in [0, 1, 5] {
        let mut sizes = [0.; 3];
        for level in 0..3 {
            let mut f = fresh(1, 0);
            f.next = 99.;
            f.cool = 99.;
            f.people_ink = level;
            expose(&mut f);
            let e = &mut f.foes[0];
            e.outlaw = role;
            e.hp = 0.;
            e.impulse = V(1., 0.);
            f.update(ZERO);
            let ink = InkLoad::for_role(role, level);
            assert!(f
                .fx
                .iter()
                .any(|z| matches!(z.a,Art::Spray(true,_,a) if a==ink)));
            let landing = f.falls[0].pool().at;
            f.people_ink = (level + 1) % 3;
            still(90, &mut f);
            let mut mark = f.stains[0];
            sizes[level as usize] = mark.size;
            assert_eq!(mark.advance(11.), role != 0);
            assert!((mark.at - landing).len() < 0.001);
            assert!(!mark.advance(6.));
        }
        if role == 0 {
            assert_eq!(sizes, [sizes[0]; 3])
        } else {
            assert!(sizes[0] < sizes[1] && sizes[1] < sizes[2])
        }
    }
}
#[test]
fn blot_person_hit_reaches_the_boot_line_and_lasts_six_seconds() {
    let mut f = fresh(1, 0);
    f.next = 99.;
    f.cool = 99.;
    f.people_ink = 0;
    expose(&mut f);
    f.foes[0].outlaw = 1;
    f.foes[0].hp = 100.;
    let p = f.foes[0].p;
    f.shots.push(Shot {
        volley: 1,
        track: Default::default(),
        origin: f.hero,
        p,
        v: V(1100., 0.),
        power: 2.,
        crit: false,
        left: 0,
        bounce: 0,
        life: 0.3,
        hits: vec![],
    });
    f.update(ZERO);
    let hit = *f
        .fx
        .iter()
        .find(|z| matches!(z.a, Art::Spray(false, _, InkLoad::Person(0))))
        .unwrap();
    f.people_ink = 2;
    still(30, &mut f);
    assert_eq!(f.stains.len(), 1);
    let mut mark = f.stains[0];
    assert!((mark.at.1 - hit.p.1 - crate::plant::BOOTS.1).abs() < 1.);
    assert!(mark.advance(5.8));
    assert!(!mark.advance(0.3));
}
#[test]
fn blot_actual_ink_coverage_increases_across_the_three_choices() {
    for kill in [false, true] {
        let mut previous = 0;
        for level in 0..3 {
            let mut c = Canvas::new(520, 520);
            let mut pen = crate::ink::Pen::new(&mut c);
            let z = Fx {
                a: Art::Spray(kill, false, InkLoad::Person(level)),
                p: V(220., 240.),
                d: V(1., 0.),
                time: if kill { 0.128 } else { 0.075 },
                life: 0.71,
                salt: 1158,
            };
            crate::action::effect(&mut pen, &z, 0, 2);
            let covered = c.px.iter().filter(|&&px| crate::pulse::pigment(px)).count();
            assert!(
                covered > previous,
                "level {level} ink {covered} vs {previous}"
            );
            previous = covered;
        }
    }
}

#[test]
fn rook_perches_recover_after_a_quiet_interval() {
    let mut f = fresh(1, 0);
    let p = crate::homestead::post(0, 0);
    f.scatter_rooks(p);
    f.scatter_rooks(p);
    assert_eq!(f.rooks.len(), 1);
    f.time += 25.;
    f.update(ZERO);
    assert!(f.rooks.is_empty());
}
#[test]
fn rook_corners_are_hidden_and_clear_of_walls() {
    let mut f = fresh(1, 0);
    let town = crate::homestead::centre(1);
    f.terrain.refresh(town, &f.t, 0);
    let a = f.terrain.corner(town).expect("a sheltered corner");
    assert!(f.terrain.trace(town, a, 3.).is_some());
    assert!((a - f.terrain.slide(a, 37.)).len() < 1.);
}

#[test]
fn rook_both_hunters_can_arrive_before_the_first_boss() {
    let mut f = fresh(2, 0);
    while f.spawned < 8 {
        f.spawn(0);
    }
    for (lineage, code) in [(3, 10), (4, 11)] {
        let mut encounter = fresh(2, 0);
        let index = f
            .foes
            .iter()
            .position(|e| rig::brood(e.k, e.id) == lineage)
            .expect("new hunter in the opening stretch");
        let mut e = f.foes.remove(index);
        e.p = encounter.hero + V(250., 0.);
        e.born = 0.;
        e.wait = 0.;
        encounter.pending = 0;
        encounter.cool = 50.;
        encounter.foes.push(e);
        for _ in 0..900 {
            encounter.update(ZERO);
            if encounter
                .cues
                .iter()
                .any(|cue| matches!(cue,Cue::Snarl(_,k) if *k==code))
            {
                break;
            }
        }
        assert!(
            encounter
                .cues
                .iter()
                .any(|cue| matches!(cue,Cue::Snarl(_,k) if *k==code)),
            "missing warning for {lineage}"
        );
    }
}

#[test]
fn cinder_studio_restores_profile_and_cannot_swallow_a_checkpoint() {
    let mut g = Game::new(Save::default(), 42);
    let before = g.save.clone();
    g.act(Key::Shop);
    g.act(Key::Studio);
    assert_eq!(g.original.as_ref(), Some(&before));
    for i in RACK {
        assert!(g.save.buy(i));
        assert_eq!(g.save.equip, i);
    }
    g.save.coins = 80000;
    g.act(Key::Studio);
    assert!(g.original.is_none());
    assert_eq!(g.save, before);
    g.save.ticket = Some(g.save.fresh(134));
    let saved = g.save.clone();
    g.act(Key::Studio);
    assert!(g.save.ticket.is_none());
    g.act(Key::Studio);
    assert_eq!(g.save, saved);
    assert!(g.original.is_none());
}
#[test]
fn cinder_perks_every_three_stages_every_five() {
    let mut g = Game::new(Save::default(), 43);
    for wave in 1..=6 {
        g.goto(Scene::Choice);
        g.f.t.wave = wave;
        g.age = 1.;
        g.hand = [0, 1, 9];
        g.act(Key::Pick(0));
        assert_eq!(g.f.t.wave, wave + 1);
        assert_eq!(g.f.t.buffs[0], (wave / 3) as u8);
    }
    for n in 1..=6 {
        let g = Game::new(
            Save {
                best: n * 5,
                ..Save::default()
            },
            0,
        );
        assert!(GRANTS[..n as usize]
            .iter()
            .all(|j| g.save.owned & (1 << j) != 0));
    }
}
#[test]
fn cinder_strongboxes_need_all_guards_dead_and_pay_only_once() {
    let mut sites = [None; 3];
    for i in -5..6 {
        for j in -5..6 {
            trail::near(START + V(i as f32 * 1710., j as f32 * 2050.), |p| {
                if (35..38).contains(&p.id.2) {
                    sites[(p.id.2 - 35) as usize] = Some(p);
                }
            });
        }
    }
    for (i, p) in sites.into_iter().enumerate() {
        let site = p.unwrap();
        let mut f = fresh(2, 0);
        f.hero = site.at - plant::BOOTS;
        f.camera = f.hero;
        f.bag.pin = Some((site.at, trail::symbol(site)));
        let (name, _) = trail::closest(&f);
        assert_eq!(
            trail::watch_label(name, f.t.wave).unwrap(),
            [
                "OUTLAW GANG   /   19 GOLD",
                "THE TURNED   /   23 GOLD",
                "WIREWORMS   /   27 GOLD"
            ][i]
        );
        let old = (f.pending, f.spawned);
        trail::scavenge(&mut f, STEP);
        assert_eq!((f.pending, f.spawned), old);
        assert_eq!(f.foes.len(), [3, 8, 5][i]);
        assert!(!f.bag.opened.contains(&site.id));
        f.foes.truncate(1);
        trail::scavenge(&mut f, STEP);
        assert!(!f.bag.opened.contains(&site.id));
        f.foes.clear();
        for _ in 0..5 {
            trail::scavenge(&mut f, STEP);
        }
        assert!(f.bag.opened.contains(&site.id));
        assert_eq!(f.bag.coins, [19, 23, 27][i]);
    }
}

#[test]
fn cinder_saving_at_ranch_does_not_double_the_payroll() {
    let mut g = Game::new(Save::default(), 129);
    g.act(Key::Ride);
    let mut target = None;
    for i in -4..5 {
        for j in -4..5 {
            trail::near(START + V(i as f32 * 1710., j as f32 * 2050.), |p| {
                if p.id.2 == 35 {
                    target = Some(p)
                }
            });
        }
    }
    let a = target.unwrap();
    g.f.hero = a.at - plant::BOOTS;
    trail::scavenge(&mut g.f, STEP);
    assert_eq!(g.f.foes.len(), 3);
    g.f.foes.pop();
    g.goto(Scene::Ranch);
    g.act(Key::Rest);
    let data = Save::decode(&g.save.encode()).expect("live camp checkpoint");
    let mut h = Game::new(data, 129);
    h.act(Key::Ride);
    h.f.hero = a.at - plant::BOOTS;
    trail::scavenge(&mut h.f, STEP);
    assert_eq!(h.f.foes.len(), 2);
    assert!(!h.f.bag.opened.contains(&a.id));
    h.f.foes.clear();
    trail::scavenge(&mut h.f, STEP);
    assert_eq!(h.f.bag.coins, 19);
}
#[test]
fn cinder_turns_before_an_opposite_shot() {
    let mut f = fresh(1, 0);
    f.next = 100.;
    expose(&mut f);
    f.aim = (f.hero - f.foes[0].p).unit();
    let before = f.aim;
    f.fired = 1;
    f.cool = 0.;
    f.update(ZERO);
    assert_eq!(f.fired, 1);
    assert!((before - f.aim).len() < 0.26);
    for _ in 0..30 {
        f.update(ZERO);
    }
    assert!(f.fired >= 2);
}

#[test]
fn shaft_hunters_reach_the_rider_around_a_bend() {
    for k in [1, 2, 3, 4, 5, 6, 7] {
        let mut f = fresh(if k == 7 { 10 } else { 1 }, 0);
        f.next = 200.;
        f.cool = 200.;
        f.t.hp = 200;
        basin::travel(&mut f, 0);
        f.spawn(k);
        let mut distance = f32::MAX;
        for _ in 0..4800 {
            f.update(ZERO);
            let e = &f.foes[0];
            distance = distance.min((e.p - f.hero).len());
            if distance < 230. {
                break;
            }
        }
        assert!(
            distance < 230.,
            "kind {k} stopped at {:?}, distance {distance}",
            f.foes[0].p
        )
    }
}
#[test]
fn a_step_sits_below_a_shot_and_environments_have_distinct_tails() {
    let audio = |cue, place| {
        let mut m = Music::new();
        let mut samples = vec![0; 48000];
        m.cue(cue);
        m.render(&mut samples, place);
        samples
    };
    let energy = |s: &[i16]| s.iter().map(|&x| (x as f64).powi(2)).sum::<f64>();
    let a = audio(Cue::Shot(4), 2);
    let b = audio(Cue::Shot(4), 5);
    let c = audio(Cue::Shot(4), 6);
    assert!(energy(&audio(Cue::Step, 2)) < 0.025 * energy(&a));
    assert!(energy(&b[30000..]) > energy(&a[30000..]));
    assert!(energy(&c[30000..]) < energy(&a[30000..]));
}
#[test]
fn ravine_legacy_loadout_keeps_the_ride_and_retires_only_the_equipment() {
    for id in 0..GUNS.len() {
        let mut s = Save::default();
        s.coins = 413;
        s.equip = id;
        s.owned = 1 | (1 << id);
        let mut t = s.fresh(5431);
        t.wave = 8;
        t.gun = id;
        s.ticket = Some(t);
        let g = Game::new(Save::decode(&s.encode()).unwrap(), 7777);
        let v = g.save.ticket.as_ref().unwrap();
        let want = if RACK.contains(&id) { id } else { 4 };
        assert_eq!(
            (v.gun, v.wave, g.save.equip, g.save.coins),
            (want, 8, want, 413)
        );
        let mut next = Save::decode(&g.save.encode()).unwrap();
        if !RACK.contains(&id) {
            assert!(!next.buy(id));
        }
    }
}
#[test]
fn ravine_grab_in_the_main_ride_keeps_human_and_shadow_targetable_until_the_bite() {
    for role in [1, 4] {
        let mut f = fresh(1, 4);
        f.spawn(3);
        if role == 1 {
            f.posse(1);
        } else {
            f.turned(4);
        }
        for (i, e) in f.foes.iter_mut().enumerate() {
            e.p = START + V(-81. + i as f32 * 177., -236.);
            e.born = 0.;
            e.lurk = 0.;
            e.wind = 0.;
            e.dash = 0.;
            e.wait = 1.;
        }
        f.cool = 15.;
        f.next = 10.;
        still(57, &mut f);
        assert!(f.meal.is_some() && f.foes.len() == 2);
        still(100, &mut f);
        assert_eq!(f.foes.len(), 1);
        assert!(f.meal.is_none() && f.foes[0].outlaw == 0);
    }
}
#[test]
fn ravine_a_real_loss_of_health_cuts_through_the_mix_once() {
    let mut f = fresh(1, 4);
    f.cues.clear();
    f.safe = 0.;
    f.hurt(1, V(-1., 0.));
    f.hurt(1, V(-1., 0.));
    assert_eq!(
        f.cues.iter().filter(|a| matches!(a, Cue::Damage)).count(),
        1
    );
    let mut music = Music::new();
    music.cue(Cue::Damage);
    let mut out = vec![0i16; 48000];
    music.render(&mut out, 2);
    for start in [0, 16400] {
        assert!(out[start..start + 11000]
            .iter()
            .any(|v| v.unsigned_abs() > 470));
    }
}

mod camp_navigation {
    use super::*;
    struct Pilot {
        g: Game,
        c: Canvas,
        p: Page,
    }
    impl Pilot {
        fn new(save: Save) -> Self {
            Self {
                g: Game::new(save, 7777),
                c: Canvas::new(720, 1600),
                p: Page::new(),
            }
        }
        fn tap(&mut self, x: f32, y: f32, expected: Key) {
            self.g.age = 1.;
            self.p.draw(&mut self.c, &mut self.g);
            let a = V(x, y);
            assert_eq!(self.g.hit(a), Some(expected), "tap at {x} {y}");
            self.g.down(a);
            self.g.up(a)
        }
    }
    #[test]
    fn shop_spends_only_after_confirmation_and_returns_to_the_equipped_item() {
        let mut r = Pilot::new(Save {
            coins: 999,
            ..Default::default()
        });
        r.tap(72., 1512., Key::Tab(0));
        assert_eq!(r.g.sel, 4);
        r.tap(526., 399., Key::Inspect(2));
        assert_eq!(r.g.panel, Panel::Fitting);
        assert_eq!(r.g.save.equip, 4);
        r.tap(360., 1286., Key::Browse(Panel::Purchase));
        assert!(!r.g.can_cycle());
        r.tap(360., 1343., Key::Browse(Panel::Fitting));
        assert_eq!(r.g.save.coins, 999);
        r.tap(360., 1286., Key::Browse(Panel::Purchase));
        r.tap(360., 1215., Key::Buy);
        assert_eq!(r.g.save.equip, 2);
        assert_eq!(r.g.save.coins, 999 - GUNS[2].price);
        r.tap(196., 1065., Key::Try(2));
        assert!(!r.g.can_cycle());
        assert_eq!(r.g.panel, Panel::Fitting);
        r.tap(360., 1512., Key::Tab(2));
        r.tap(537., 970., Key::Tab(0));
        assert_eq!((r.g.sel, r.g.panel), (2, Panel::Main));
    }
    #[test]
    fn all_landmarks_and_unseen_navigation_use_the_real_waypoints() {
        let mut r = Pilot::new(Save {
            lore: 7,
            ..Default::default()
        });
        r.tap(360., 855., Key::Tab(3));
        r.tap(359., 76., Key::Location(3));
        for (i, (x, y)) in crate::etching::LANDMARKS.into_iter().enumerate() {
            r.tap(x, y - 25., Key::Location(i));
            r.tap(x, y + 26., Key::Location(i));
            assert_eq!(r.g.location, i);
        }
        r.tap(360., 1324., Key::Trail);
        assert_eq!((r.g.tab, r.g.trail), (2, Some(9)));
        r.tap(360., 855., Key::Tab(3));
        r.tap(360., 1324., Key::Trail);
        assert_eq!(r.g.trail, None);
        r.tap(360., 855., Key::Tab(3));
        r.tap(337., 219., Key::Location(8));
        r.tap(360., 1324., Key::Trail);
        r.tap(360., 1222., Key::Ride);
        assert_eq!(r.g.f.bag.pin, Some(crate::basin::pin(0)));
    }
    #[test]
    fn swipe_only_previews_and_rider_changes_reach_the_run() {
        let mut r = Pilot::new(Save::default());
        r.tap(535., 970., Key::Tab(0));
        r.g.age = 1.;
        r.p.draw(&mut r.c, &mut r.g);
        r.g.down(V(517., 455.));
        r.g.drag(V(127., 460.));
        r.g.up(ZERO);
        assert_eq!((r.g.sel, r.g.save.equip), (4, 4));
        r.tap(213., 1505., Key::Tab(1));
        for i in 1..=6 {
            r.tap(607., 205., Key::Right);
            assert_eq!(r.g.save.rider, i % 6);
        }
        r.tap(113., 205., Key::Left);
        assert_eq!(r.g.save.rider, 5);
        r.tap(194., 778., Key::Inspect(4));
        r.tap(73., 139., Key::Back);
        assert_eq!(r.g.tab, 1);
        r.tap(360., 1510., Key::Tab(2));
        r.tap(360., 1222., Key::Ride);
        assert_eq!(r.g.f.t.gun, 4);
        assert_eq!(r.g.f.rider, 5);
    }
    #[test]
    fn route_planning_does_not_discard_a_saved_ride() {
        let mut s = Save::default();
        let mut t = s.fresh(17);
        t.wave = 6;
        s.ticket = Some(t);
        let mut r = Pilot::new(s);
        r.tap(360., 857., Key::Tab(3));
        r.tap(115., 567., Key::Location(3));
        r.tap(359., 1324., Key::Trail);
        assert_eq!(r.g.save.ticket.as_ref().unwrap().wave, 6);
        r.tap(360., 1222., Key::Ride);
        assert_eq!(r.g.f.t.wave, 6);
        assert_eq!(r.g.f.bag.pin, Some(crate::basin::pin(3)));
    }

    #[test]
    fn trinkets_inspect_and_return_without_changing_the_save() {
        let mut r = Pilot::new(Save::default());
        let snapshot = r.g.save.encode();
        r.tap(212., 1510., Key::Tab(1));
        r.tap(620., 406., Key::Trinkets);
        for j in 0..4 {
            r.tap(119. + j as f32 * 161., 1131., Key::Keepsake(j));
            assert_eq!(r.g.keepsake, j);
        }
        r.tap(360., 1510., Key::Tab(2));
        assert_eq!(r.g.scene, Scene::Cover);
        assert_eq!(snapshot, r.g.save.encode());
    }
    #[test]
    fn a_dry_southern_road_and_two_named_guard_sites() {
        for x in -22..22 {
            assert!(!crate::basin::wet(START + V(x as f32 * 56., 420.)));
        }
        for (k, key) in [(9, (-2, 0, 37)), (2, (1, -1, 36))] {
            let a = crate::basin::pin(k).0;
            let mut count = 0;
            crate::trail::near(a, |place| {
                if place.id == key {
                    assert!((place.at - a).len() < 180.);
                    count += 1;
                }
            });
            assert_eq!(count, 1);
        }
    }
}

#[test]
fn ride_starts_on_foot_and_mounts_without_firing_or_spending() {
    let mut g = Game::new(Save::default(), 91);
    g.act(Key::Ride);
    g.f.next = 50.;
    assert!(!g.f.horse.aboard());
    let tap = V(360., 1510.);
    g.down(tap);
    g.up(tap);
    assert!(g.f.horse.coming);
    still(180, &mut g.f);
    assert_eq!(g.f.horse.high, 1.);
    assert_eq!(g.f.fired, 0);
    assert_eq!(g.f.horse.at, g.f.hero + crate::plant::BOOTS);
    g.down(tap);
    g.up(tap);
    still(64, &mut g.f);
    assert!(!g.f.horse.aboard());
    assert!((g.f.hero + crate::plant::BOOTS - g.f.horse.at).len() > 4.);
}
#[test]
fn bracken_can_gallop_then_startle_and_settle() {
    let mut f = fresh(1, 4);
    f.next = 50.;
    f.saddle();
    still(190, &mut f);
    let at = f.hero;
    for _ in 0..24 {
        f.update(V(1., 0.))
    }
    // Ease into the canter, then accelerate on the following stride.
    let first = (f.hero - at).len();
    assert!((32.0..72.0).contains(&first), "{first}");
    let mid = f.hero;
    for _ in 0..24 {
        f.update(V(1., 0.));
    }
    assert!((f.hero - mid).len() > first);
    assert!(f.cues.iter().any(|v| matches!(v, Cue::Hoof(_))));
    assert!(f.horse.startle());
    assert!(!f.horse.startle());
    still(45, &mut f);
    assert!(f.horse.rear() > 0.8);
    still(120, &mut f);
    assert!(f.horse.rear() < 0.01);
    assert_eq!(f.horse.at, f.hero + crate::plant::BOOTS);
}
#[test]
fn mine_leaves_horse_above_ground() {
    let mut f = fresh(1, 4);
    f.next = 50.;
    f.saddle();
    still(180, &mut f);
    assert!(f.horse.mounted);
    crate::basin::travel(&mut f, 0);
    f.saddle();
    still(42, &mut f);
    assert!(!f.horse_ready() && !f.horse.aboard() && !f.horse.visible(&f));
    crate::basin::travel(&mut f, 1);
    assert!(f.horse_ready() && f.horse.visible(&f));
}

#[test]
fn gear_opens_on_the_actual_drawing_and_returns_to_the_ranch() {
    let mut g = Game::new(Save::default(), 91);
    g.act(Key::Ride);
    g.sheltered = true;
    g.goto(Scene::Ranch);
    g.act(Key::Shop);
    assert_eq!((g.scene, g.panel), (Scene::Store, Panel::Rack));
    g.act(Key::Inspect(4));
    assert_eq!(g.panel, Panel::Fitting);
    g.act(Key::Back);
    assert_eq!(g.panel, Panel::Rack);
    g.act(Key::Back);
    assert_eq!(g.scene, Scene::Ranch)
}
#[test]
fn the_mount_reacts_to_nearby_shadows_but_not_the_outlaws() {
    let mut f = fresh(1, 4);
    f.next = 50.;
    f.saddle();
    still(172, &mut f);
    f.cool = 16.;
    f.spawn(1);
    let p = f.hero + V(-166., -9.);
    let e = f.foes.last_mut().unwrap();
    e.p = p;
    e.outlaw = 1;
    f.cues.clear();
    f.mount_step(STEP);
    assert!(!f.cues.contains(&Cue::Nicker));
    f.horse = horse::Horse::new(f.hero + plant::BOOTS);
    f.foes.last_mut().unwrap().outlaw = 0;
    f.cues.clear();
    f.mount_step(STEP);
    assert!(f.cues.contains(&Cue::Nicker));
    assert!(!f.horse.startle());
}

#[test]
fn outlands_stamina_and_recall_are_timed() {
    let mut f = fresh(1, 4);
    f.next = 50.;
    f.saddle();
    still(196, &mut f);
    assert!(f.horse.aboard());
    f.velocity = V(394., 0.);
    for _ in 0..900 {
        f.mount_step(STEP);
    }
    assert!(f.horse.spent && f.horse.energy < 0.1 && f.horse.rate() < 1.);
    f.velocity = ZERO;
    for _ in 0..580 {
        f.mount_step(STEP);
    }
    assert!(f.horse.energy > 0.96 && !f.horse.spent);
    f.spawn(1);
    let e = f.foes.last_mut().unwrap();
    e.born = 0.;
    e.p = f.hero + V(62., 0.);
    f.mount_step(STEP);
    assert!(!f.horse.aboard() && f.horse.bolt > 7.8 && f.safe > 1.);
    f.saddle();
    assert!(!f.horse.coming);
    f.foes.clear();
    for _ in 0..972 {
        f.mount_step(STEP);
    }
    f.saddle();
    assert!(f.horse.coming);
}
#[test]
fn outlands_pack_and_bloom_take_the_mount_for_this_run_only() {
    for bloom in [false, true] {
        let mut f = fresh(1, 4);
        f.next = 50.;
        f.saddle();
        still(183, &mut f);
        let hp = f.t.hp;
        if bloom {
            f.check_roots();
            f.patch.roots.push(crate::plant::Root {
                at: f.hero + crate::plant::BOOTS,
                warning: 0.7,
                ..Default::default()
            });
            assert!(!f.check_roots());
        } else {
            for sign in [-1., 1.] {
                f.spawn(2);
                let e = f.foes.last_mut().unwrap();
                e.born = 0.;
                e.p = f.hero + V(sign * 72., 0.);
            }
            f.mount_step(STEP);
        }
        assert_eq!(f.t.hp, hp);
        assert!(!f.horse_ready() && f.horse.lost > 2.4 && f.caught.is_none());
        let mut resume = fresh(1, 4);
        assert!(resume.horse_ready());
        resume.bag.restore(&f.bag.journal());
        resume.stable();
        resume.saddle();
        assert!(!resume.horse_ready() && !resume.horse.visible(&resume));
    }
}
#[test]
fn outlands_no_free_drinks_and_no_charge_at_full_health() {
    let mut g = Game::new(Save::default(), 222);
    g.act(Key::Ride);
    g.f.hero = crate::basin::pin(10).0 - crate::plant::BOOTS;
    g.f.bag.coins = 6;
    let buy = |g: &mut Game, x| {
        let a = V(x, 1372.);
        g.down(a);
        g.up(a);
    };
    buy(&mut g, 204.);
    assert_eq!(g.f.bag.coins, 6);
    g.f.t.hp -= 1;
    buy(&mut g, 204.);
    assert_eq!(g.f.t.hp, g.f.t.max());
    assert_eq!(g.f.bag.coins, 2);
    g.f.horse.energy = 0.3;
    buy(&mut g, 516.);
    assert_eq!(g.f.horse.energy, 1.);
    assert_eq!(g.f.bag.coins, 0);
    g.f.t.hp -= 1;
    buy(&mut g, 204.);
    assert_eq!(g.f.t.hp, g.f.t.max() - 1);
}
#[test]
fn outlands_defenders_are_unique_and_gear_is_awarded_once() {
    let mut f = fresh(1, 4);
    f.hero = crate::basin::pin(11).0 - crate::plant::BOOTS;
    let before = f.spawned;
    f.bag.owned = 0;
    for _ in 0..4 {
        crate::basin::outlands(&mut f);
    }
    assert_eq!(f.spawned, before);
    assert_eq!(f.foes.len(), 6);
    assert_eq!(f.bag.guns, 0);
    assert!(f.foes.iter().all(|e| e.outlaw >= 4));
    f.foes.clear();
    for _ in 0..4 {
        crate::basin::outlands(&mut f);
    }
    assert!(f.foes.is_empty());
    assert_eq!(f.bag.guns.count_ones(), 1);
}
#[test]
fn outlands_keeper_only_rises_once_and_does_not_replace_the_wave() {
    let mut f = fresh(1, 4);
    crate::basin::travel(&mut f, 0);
    f.hero = START;
    let before = f.spawned;
    for _ in 0..3 {
        crate::basin::treasure(&mut f, STEP);
    }
    assert_eq!(f.spawned, before);
    assert_eq!(f.foes.len(), 1);
    let id = crate::basin::guardian(&f).unwrap().id;
    crate::basin::fell(&mut f, id);
    f.foes.clear();
    crate::basin::treasure(&mut f, STEP);
    assert!(f.foes.is_empty());
    assert!(f.bag.opened.contains(&(0, 0, 231)));
}
#[test]
fn outlands_fatal_attack_plays_three_bites_then_ends() {
    let mut f = fresh(1, 4);
    f.next = 40.;
    f.cool = 40.;
    f.spawn(3);
    let e = f.foes.last_mut().unwrap();
    e.p = f.hero + V(113., -40.);
    e.born = 0.;
    e.wait = 5.;
    f.t.hp = 1;
    f.shield = 0;
    f.safe = 0.;
    f.hurt(3, V(-1., 0.));
    still(302, &mut f);
    assert!(f.meal.is_some_and(|m| m.fatal && m.age > 1.));
    assert_eq!(f.cues.iter().filter(|e| matches!(e, Cue::Gulp)).count(), 3);
}
#[test]
fn outlands_routes_are_selectable_and_reachable() {
    let mut g = Game::new(Save::default(), 1);
    let mut page = crate::ui::Page::new();
    let mut c = violet::Canvas::new(720, 1600);
    g.act(Key::Tab(3));
    g.update(0.12);
    page.draw(&mut c, &mut g);
    let a = V(130., 104.);
    assert_eq!(g.hit(a), Some(Key::Location(10)));
    g.down(a);
    g.up(a);
    page.draw(&mut c, &mut g);
    for i in 10..20 {
        let (x, y) = crate::etching::LANDMARKS[i - 10];
        assert_eq!(g.hit(V(x, y - 30.)), Some(Key::Location(i)));
        let q = crate::basin::pin(i).0 - crate::plant::BOOTS;
        g.f.terrain.refresh(q, &g.f.t, g.f.ground);
        let shift = (g.f.terrain.rider(q) - q).len();
        assert!(shift < 92., "site {i} moved {shift}");
    }
}
#[test]
fn outlands_gang_leaders_ride_on_the_prairie() {
    let mut f = fresh(5, 4);
    f.posse(3);
    assert_eq!(f.foes.iter().filter(|e| e.saddle.is_some()).count(), 1);
    crate::basin::travel(&mut f, 0);
    assert!(f.foes.iter().all(|e| e.saddle.is_none()));
}

#[test]
fn outlands_checkpoint_keeps_enemy_riders_and_does_not_revive_bracken() {
    let mut g = Game::new(Save::default(), 42);
    g.act(Key::Ride);
    g.f = fresh(5, 4);
    g.f.posse(3);
    g.f.next = 77.;
    g.f.bag.opened.insert(crate::horse::LOST);
    g.f.hero = prairie::RANCH[0] - plant::BOOTS - V(0., 186.);
    g.f.camera = g.f.hero;
    g.update(0.03);
    assert_eq!(g.scene, Scene::Ranch);
    g.act(Key::Rest);
    let mut h = Game::new(Save::decode(&g.save.encode()).unwrap(), 23);
    h.act(Key::Ride);
    assert_eq!(h.scene, Scene::Ranch);
    assert!(!h.f.horse_ready());
    assert_eq!(h.f.foes.iter().filter(|e| e.saddle.is_some()).count(), 1);
    let e = h.f.foes.iter_mut().find(|e| e.saddle.is_some()).unwrap();
    e.hp = 0.;
    h.f.update(ZERO);
    assert_eq!(h.f.loose.len(), 1);
}

#[test]
fn tap_world_walks_to_destination_and_stops() {
    let mut g = Game::new(Save::default(), 744);
    g.act(Key::Ride);
    let start = g.f.hero;
    let goal = start + V(220.,0.);
    let offset = crate::dirt::offset(&g.f,g.save.motion);
    let tap=goal*ZOOM+offset;
    g.down(tap); g.up(tap);
    assert!(g.walk_to.is_some());
    for _ in 0..180 { g.update(1./120.); }
    assert!(g.f.hero.0>start.0+100.,"hero={:?} start={:?}",g.f.hero,start);
    assert!((g.f.hero-goal).len()<35.,"hero={:?} goal={:?}",g.f.hero,goal);
    assert!(g.walk_to.is_none());
}

#[test]
fn drag_cancels_destination_and_pause_clears_it() {
    let mut g = Game::new(Save::default(), 744);
    g.act(Key::Ride);
    g.walk_to=Some(g.f.hero+V(200.,0.));
    g.down(V(360.,900.));assert!(g.walk_to.is_none());
    g.drag(V(440.,900.));assert!(g.dir.0>0.9);
    g.up(V(440.,900.));assert_eq!(g.dir,ZERO);
    g.walk_to=Some(g.f.hero+V(200.,0.));g.blur();
    assert!(g.walk_to.is_none());
}

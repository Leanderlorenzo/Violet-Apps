use crate::{book::*, game::*, range::*, ui::*};
use violet::Canvas;
pub fn preview() {
    if std::env::var_os("CARRY").is_some() {
        return carry();
    }
    if std::env::var_os("TWIRL").is_some() {
        return twirl();
    }

    if std::env::var_os("BRACKEN").is_some() {
        return bracken();
    }

    if std::env::var_os("TOUR").is_some() {
        return tour();
    }
    if std::env::var_os("ROAM").is_some() {
        return roam();
    }
    if std::env::var_os("DEVOUR").is_some() {
        return devour();
    }
    if std::env::var_os("PASSAGE").is_some() {
        return passage();
    }
    if std::env::var_os("FOLIO").is_some() {
        return crate::folio::draw();
    }
    if std::env::var_os("BLOT").is_some() {
        return crate::motion::splatter();
    }
    if std::env::var_os("SABLE").is_some() {
        return crate::motion::reel();
    }
    if std::env::var_os("WET").is_some() {
        return crate::plates::wet_reel();
    }
    if std::env::var_os("PLATES").is_some() {
        return crate::plates::draw();
    }
    if std::env::var_os("SOUNDCHECK").is_some() {
        soundcheck();
        return;
    }

    if std::env::var_os("ARCH").is_some() {
        let mut c = Canvas::new(720, 1600);
        crate::monument::arch_proof(&mut c);
        std::fs::write(
            "arch.raw",
            c.px.iter()
                .flat_map(|x| x.to_le_bytes())
                .collect::<Vec<_>>(),
        )
        .unwrap();
        return;
    }
    if std::env::var_os("WHITEOUT").is_some() {
        return light_study();
    }
    if std::env::var_os("STUDY").is_some() {
        return study();
    }
    if std::env::var_os("NIGHTFALL").is_some() {
        return nightfall_reel();
    }
    let mut g = Game::new(Save::default(), 7777);
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    let mut shot = |g: &mut Game, name: &str| {
        if !matches!(name, "shots" | "paint") {
            g.age = g.age.max(0.82);
        }
        page.draw(&mut c, g);
        std::fs::write(
            format!("{name}.raw"),
            c.px.iter()
                .flat_map(|x| x.to_le_bytes())
                .collect::<Vec<_>>(),
        )
        .unwrap();
    };

    if std::env::var_os("AMBIENCE").is_some() {
        use std::io::Write;
        use Cue::*;
        let mut bus = crate::sound::Music::new();
        let mut out = std::io::BufWriter::new(std::io::stdout().lock());
        for j in 0..3000 {
            let level = match j {
                0..=649 => 1,
                650..=1449 => 2,
                1450..=2199 => 5,
                2200..=2699 => 6,
                _ => 3,
            };
            bus.night(j > 890);
            match j {
                729 | 823 | 909 | 992 | 1042 | 1091 => bus.cue(Claws(-45, ((1110 - j) / 2) as u8, 4)),
                1132 => bus.cue(Snarl(-51, 4)),
                1595 => bus.cue(Tread(48, 106, 1)),
                1686 => bus.cue(Tread(47, 78, 1)),
                1787 => bus.cue(Cry(47, 7)),
                1950 => bus.cue(Shot(4)),
                2431 => bus.cue(Claws(16, 141, 7)),
                2566 => bus.cue(Snarl(32, 7)),
                2730 => bus.cue(Boss),
                _ => {}
            }
            let mut data = [0i16; 960];
            bus.render(&mut data, level);
            for sample in data {
                out.write_all(&sample.to_le_bytes()).unwrap();
            }
        }
        return;
    }
    if std::env::var_os("SPUR_SCENES").is_some() {
        let mut page = Page::new();
        let mut c = Canvas::new(720, 1600);
        for i in 10..=22 {
            let mut g = Game::new(Save::default(), 91);
            if i == 21 {
                g.act(Key::Location(10));
                g.act(Key::Tab(3));
            } else {
                g.act(Key::Ride);
                let f = &mut g.f;
                f.next = 50.;
                f.t.clock = 1000;
                f.cool = 60.;
                f.bag.coins = 6;
                f.t.hp -= 1;
                f.horse.energy = 0.17;
                if i == 20 {
                    crate::basin::travel(f, 0);
                    f.hero = START + V(25., 90.);
                } else {
                    f.hero = crate::basin::pin(if i == 22 { 13 } else { i }).0 - crate::plant::BOOTS;
                    if i == 22 {
                        f.hero = f.hero + V(327., 995.)
                    }
                }
                f.camera = f.hero;
                f.terrain.refresh(f.hero, &f.t, f.ground);
                f.hunt.build(f.hero, &f.t, f.ground, true);
                f.stable();
                for _ in 0..if i == 20 { 69 } else { 16 } {
                    g.update(1. / 30.);
                }
            }
            page.draw(&mut c, &mut g);
            std::fs::write(
                format!("country{i}.raw"),
                c.px.iter()
                    .flat_map(|v| v.to_le_bytes())
                    .collect::<Vec<u8>>(),
            )
            .unwrap();
        }
        return;
    }
    if std::env::var_os("SPUR_AUDIO").is_some() {
        use std::io::Write;
        use Cue::*;
        let mut audio = crate::sound::Music::new();
        let mut out = std::io::BufWriter::new(std::io::stdout().lock());
        for i in 0..3480 {
            if i < 2000 {
                let k = crate::book::RACK[i / 250];
                match i % 250 {
                    5 | 62 => audio.cue(Shot(k)),
                    27 => audio.cue(Human(-29, false)),
                    86 => audio.cue(Hit(60)),
                    101 => audio.cue(Handle(k, 994)),
                    200 => audio.cue(Settle(k)),
                    _ => {}
                }
            } else {
                let j = (i - 2000) / 366;
                let k = [1, 4, 9, 10, 2][j];
                let p = if j % 2 == 0 { -49 } else { 53 };
                match (i - 2000) % 366 {
                    n @ (3 | 27 | 49) => audio.cue(Claws(p, 146 - 2 * n as u8, k + 1)),
                    76 => audio.cue(Snarl(p, k + 1)),
                    141 => audio.cue(Voice(p, k, 0)),
                    184 => audio.cue(Voice(p, k, 1)),
                    251 => audio.cue(Voice(p, k, 2)),
                    283 => audio.cue(Land(p, false)),
                    _ => {}
                }
            }
            let mut b = [0; 960];
            audio.render(&mut b, 2);
            for x in b {
                out.write_all(&x.to_le_bytes()).unwrap();
            }
        }
        return;
    }
    if std::env::var_os("ROOK_AUDIO").is_some() {
        use std::io::Write;
        use Cue::*;
        let mut audio = crate::sound::Music::new();
        let mut out = std::io::BufWriter::new(std::io::stdout().lock());
        for i in 0..1640 {
            match i {
                17 => audio.cue(Shot(4)),
                123 | 161 => audio.cue(Shot(16)),
                35 | 142 => audio.cue(Human(-45, false)),
                244 => audio.cue(Shot(8)),
                385 => audio.cue(Shot(14)),
                440 | 451 | 462 | 473 => audio.cue(Shot(20)),
                270 => audio.cue(Hit(43)),
                415 => audio.cue(Crit(-37)),
                511..=594 if i % 10 == 1 => audio.cue(Shot(2)),
                311 | 611 | 1580 => audio.cue(Damage),
                553 | 590 => audio.cue(Hit(14)),
                680..=840 if i % 32 == 0 => audio.cue(Claws(-55, (840 - i) as u8, 2)),
                848 => audio.cue(Snarl(-42, 2)),
                955 => audio.cue(Snarl(58, 5)),
                1056 => audio.cue(Snarl(14, 10)),
                1158 => audio.cue(Snarl(-52, 11)),
                1256..=1340 if i % 6 == 0 => audio.cue(Shot(17)),
                1362 => audio.cue(Snarl(43, 7)),
                1430..=1535 if i % 8 == 0 => audio.cue(Shot(18)),
                _ => {}
            }
            let mut b = [0i16; 960];
            audio.render(&mut b, 2);
            for x in b {
                out.write_all(&x.to_le_bytes()).unwrap();
            }
        }
        return;
    }
    if std::env::var_os("CLAIM").is_some() {
        let mut locations = [None; 3];
        let mut dist = [1e6; 3];
        for i in -4..=4 {
            for j in -4..=4 {
                crate::trail::near(START + V(i as f32 * 1710., j as f32 * 2050.), |site| {
                    if (35..=37).contains(&site.id.2) {
                        let k = (site.id.2 - 35) as usize;
                        if (site.at - START).len() < dist[k] {
                            dist[k] = (site.at - START).len();
                            locations[k] = Some(site);
                        }
                    }
                });
            }
        }
        for (i, a) in locations.into_iter().enumerate() {
            let site = a.unwrap();
            let mut g = Game::new(Save::default(), 7777);
            g.act(Key::Ride);
            let f = &mut g.f;
            f.hero = site.at + V(-56., 355.) - crate::plant::BOOTS;
            f.camera = f.hero;
            f.terrain.refresh(f.hero, &f.t, f.ground);
            f.hunt.build(f.hero, &f.t, f.ground, true);
            f.t.clock = if i == 2 { 5500 } else { 1000 };
            f.next = 60.;
            f.cool = 60.;
            f.settle_roots();
            for _ in 0..132 {
                f.update(ZERO);
            }
            shot(&mut g, ["gang", "burial", "grove"][i]);
        }
        return;
    }

    if std::env::var_os("HOLLOWAY").is_some() {
        g.save.lore = 141;
        g.save.coins = 1996;
        g.save.hearts = 82;
        g.save.rider = 3;
        g.save.equip = 17;
        g.save.owned = STOCK | 1;
        g.act(Key::Tab(0));
        shot(&mut g, "equipped");

        shot(&mut g, "jump");
        g.act(Key::Inspect(2));
        g.flip = 0.;
        shot(&mut g, "comparison");
        g.act(Key::Tab(1));
        shot(&mut g, "rook");
        g.act(Key::Tab(3));
        shot(&mut g, "explored");
        g.act(Key::Trail);
        shot(&mut g, "route");
        g.act(Key::Sky(true));
        shot(&mut g, "routeNight");
        g.act(Key::Dread);
        shot(&mut g, "routeDread");
        g.act(Key::Tab(0));
        g.act(Key::Inspect(17));
        shot(&mut g, "bench");
        g.act(Key::Try(2));
        shot(&mut g, "fitting");
        g.act(Key::Part(2));
        shot(&mut g, "fitted");
        g.act(Key::Back);
        g.act(Key::Tab(4));
        g.act(Key::Index(8));
        shot(&mut g, "widow");
        g.act(Key::Tab(1));
        g.act(Key::Trinkets);
        g.act(Key::Keepsake(1));
        shot(&mut g, "keepsakes");
        for (sc, name) in [
            (Scene::Growth, "growth"),
            (Scene::Seals, "seals"),
            (Scene::Options, "options"),
            (Scene::Pause, "pause"),
            (Scene::Guide, "help"),
            (Scene::Ranch, "home"),
            (Scene::Pack, "bag"),
            (Scene::Briefing, "modes"),
            (Scene::Over, "end"),
        ] {
            g.scene = sc;
            shot(&mut g, name);
        }
        return;
    }
    if std::env::var_os("BASIN").is_some() {
        for (i, label) in ["shop", "rider", "ride", "map", "field"]
            .into_iter()
            .enumerate()
        {
            g.act(Key::Tab(i));
            shot(&mut g, label);
        }
        g.act(Key::Tab(2));
        g.act(Key::Sky(true));
        shot(&mut g, "moon");
        g.act(Key::Dread);
        shot(&mut g, "eclipse");
        g.act(Key::Sky(false));
        g.act(Key::Tab(0));
        g.act(Key::Inspect(20));
        shot(&mut g, "ink13");
        g.act(Key::Back);
        g.act(Key::Tab(3));
        g.act(Key::Location(3));
        g.act(Key::Trail);
        g.act(Key::Ride);
        for (i, label) in [
            "shaft", "east", "fen", "ranch", "caravan", "mill", "crossing",
        ]
        .into_iter()
        .enumerate()
        {
            let v = crate::basin::pin(i).0;
            let f = &mut g.f;
            f.hero = v + V(34., if i <= 1 { 126. } else { 324. }) - crate::plant::BOOTS;
            f.camera = f.hero;
            f.terrain.refresh(f.hero, &f.t, f.ground);
            f.hunt.build(f.hero, &f.t, f.ground, true);
            f.t.clock = 1400;
            f.settle_roots();
            shot(&mut g, label);
        }
        for (k, label) in [(9, "forest"), (5, "harvest"), (3, "stead")] {
            let f = &mut g.f;
            f.hero = crate::basin::pin(k).0
                + V(
                    if k == 5 { 443. } else { 0. },
                    if k == 3 { 42. } else { 327. },
                );
            f.camera = f.hero;
            f.terrain.refresh(f.hero, &f.t, f.ground);
            f.hunt.build(f.hero, &f.t, f.ground, true);
            f.settle_roots();
            shot(&mut g, label);
        }
        crate::basin::travel(&mut g.f, 0);
        shot(&mut g, "under");
        g.f.camera = START;
        g.f.hero = START;
        shot(&mut g, "mine");
        return;
    }
    if std::env::var_os("CATALOG").is_some() {
        g.act(Key::Shop);
        for i in RACK {
            g.sel = i;
            shot(&mut g, &format!("cat{i:02}"));
            let mut stamp = Canvas::new(720, 460);
            stamp.px.fill(0xff090909);
            let mut nib = crate::ink::Pen::new(&mut stamp);
            nib.script = true;
            nib.etch = 1;
            crate::india::plate(&mut nib.pose(360., 196., 1.056, 1.056, -0.086), i, 0.);
            nib.word(360., 398., 35., 580., GUNS[i].name, 0xffefefef);
            std::fs::write(
                format!("study{i:02}.raw"),
                stamp
                    .px
                    .iter()
                    .flat_map(|x| x.to_le_bytes())
                    .collect::<Vec<_>>(),
            )
            .unwrap();
        }
        for i in 0..3 {
            let mut c = Canvas::new(720, 460);
            c.px.fill(0xffcccccc);
            let mut p = crate::ink::Pen::new(&mut c);
            crate::cinder::relic(&mut p.at(360., 230., 8.), [0.2, 0.48, 0.75][i]);
            std::fs::write(
                format!("organ{i}.raw"),
                c.px.iter()
                    .flat_map(|x| x.to_le_bytes())
                    .collect::<Vec<_>>(),
            )
            .unwrap();
        }
        return;
    }
    if std::env::var_os("CINDER").is_some() {
        shot(&mut g, "cover");
        g.act(Key::Roster);
        shot(&mut g, "cast");
        g.act(Key::Back);
        g.act(Key::Shop);
        shot(&mut g, "shelf");
        g.act(Key::Studio);
        g.sel = 13;
        shot(&mut g, "black");
        g.act(Key::Back);
        g.act(Key::Ride);
        for _ in 0..424 {
            g.update(STEP);
        }
        shot(&mut g, "riding");
        g.goto(Scene::Choice);
        shot(&mut g, "levels");
        return;
    }
    if std::env::var_os("ROOK").is_some() {
        g.act(Key::Briefing);
        shot(&mut g, "modes");
        g.act(Key::Horde);
        for _ in 0..342 {
            g.update(STEP);
        }
        shot(&mut g, "hud");
        g.goto(Scene::Choice);
        g.f.t.buffs[4] = 2;
        g.f.t.wave = 3;
        g.hand = draft(&g.f.t);
        shot(&mut g, "paths");
        g.goto(Scene::Play);
        crate::perch::scatter(0, 0, |a| {
            if a.kind == 65 {
                g.f.hero = a.at + V(0., 211.) - crate::plant::BOOTS;
                g.f.camera = g.f.hero;
                g.act(Key::Visit);
                shot(&mut g, "mule");
            }
        });
        g.act(Key::Journal);
        for (id, key) in [(28, "worm"), (29, "bellows")] {
            g.act(Key::GuidePage(id));
            shot(&mut g, key);
        }
        g.goto(Scene::Play);
        g.f.rooks.clear();
        g.f.hero = crate::homestead::post(0, 0) + V(120., -183.);
        g.f.camera = g.f.hero;
        shot(&mut g, "birds");
        g.f.scatter_rooks(g.f.hero);
        g.f.time += 0.88;
        shot(&mut g, "fly");
        return;
    }
    if std::env::var_os("INK_PAGE").is_some() {
        g.act(Key::Options);
        g.act(Key::Effects(4));
        g.act(Key::Dye(1));
        for (i, name) in ["light", "medium", "full"].into_iter().enumerate() {
            g.act(Key::PeopleInk(i as u8));
            g.age = 0.89;
            shot(&mut g, name);
        }
        return;
    }
    if std::env::var_os("HOLLOW").is_some() {
        poses();
        shot(&mut g, "day");
        g.act(Key::Sky(true));
        shot(&mut g, "night");
        g.act(Key::Dread);
        shot(&mut g, "terror");
        g.act(Key::Briefing);
        shot(&mut g, "more");
        g.act(Key::Journal);
        for (page, key) in [
            (1, "guide"),
            (17, "dead"),
            (22, "jackal"),
            (23, "sister"),
            (24, "smoke"),
            (25, "drifter"),
            (26, "annie"),
            (27, "coroner"),
        ] {
            g.info = page;
            g.t = 1.21;
            shot(&mut g, key);
        }
        return;
    }
    if std::env::var_os("LETTERING").is_some() {
        shot(&mut g, "title");
        g.act(Key::Options);
        shot(&mut g, "set");
        g = Game::new(Save::default(), 7777);
        g.act(Key::Shop);
        shot(&mut g, "shop");
        return;
    }
    if std::env::var_os("ACTING").is_some() {
        return acting_reel();
    }
    if std::env::var_os("WORKBENCH").is_some() {
        g.act(Key::Shop);
        for id in 0..GUNS.len() {
            g.act(Key::Shelf(id));
            g.flip = 0.;
            g.age = 1.;
            shot(&mut g, &format!("counter{id}"));
        }
        return;
    }
    if std::env::var_os("STILL").is_some() {
        g.act(Key::Journal);
        for i in 17..=crate::revenant::GUIDE_END {
            g.info = i;
            g.t = 1.54;
            shot(&mut g, &format!("turned{i}"));
        }
        g.act(Key::Options);
        g.act(Key::Effects(0));
        for k in 0..crate::pulse::MARKERS.len() as u8 {
            g.act(Key::Marker(k));
            g.age = 0.86;
            shot(&mut g, &format!("mark{k}"));
        }
        return;
    }
    if std::env::var_os("RAID").is_some() {
        return raid_reel();
    }
    if std::env::var_os("RUN").is_some() {
        shot(&mut g, "cover");
        g.act(Key::Briefing);
        shot(&mut g, "brief");
        g.act(Key::Ambush);
        g.update(STEP);
        shot(&mut g, "raid");
        g.f.bag.coins = 38;
        g.f.bag.guns = 4;
        g.act(Key::Pause);
        shot(&mut g, "pause");
        g.act(Key::Pack);
        shot(&mut g, "bag");
        g.act(Key::FindRanch);
        shot(&mut g, "map");
        g.act(Key::Back);
        g.act(Key::Back);
        g.act(Key::Abandon);
        shot(&mut g, "exit");
        g.act(Key::Back);
        g.act(Key::Options);
        g.act(Key::Effects(2));
        g.act(Key::Tail(5));
        g.act(Key::Strength(2));
        shot(&mut g, "trails");
        g.act(Key::Back);
        g.act(Key::Abandon);
        g.act(Key::End);
        g.act(Key::Shop);
        for i in 13..16 {
            g.sel = i;
            shot(&mut g, &format!("bench{i}"));
        }
        return;
    }
    if std::env::var_os("PERCH").is_some() {
        shot(&mut g, "cover");
        g.act(Key::Briefing);
        shot(&mut g, "modes");
        g.act(Key::Noon);
        for _ in 0..296 {
            g.update(STEP)
        }
        shot(&mut g, "noon");
        g.act(Key::Atlas);
        shot(&mut g, "map");
        g.goto(Scene::Cover);
        g.act(Key::Roster);
        shot(&mut g, "riders");
        g.save.hearts = 24;
        g.act(Key::Growth);
        shot(&mut g, "growth");
        g.goto(Scene::Cover);
        g.act(Key::Options);
        g.act(Key::Effects(3));
        shot(&mut g, "mix");
        g.act(Key::Effects(4));
        shot(&mut g, "paper");
        g.goto(Scene::Cover);
        g.act(Key::Shop);
        for i in 16..19 {
            g.sel = i;
            shot(&mut g, &format!("gun{i}"));
            g.act(Key::Buy);
        }
        g.act(Key::Seals);
        shot(&mut g, "seal");
        for i in 16..19 {
            g.save.equip = i;
            g.save.rider = if i == 16 { 4 } else { 5 };
            g.act(Key::Start);
            g.f.next = 50.;
            g.f.spawn(1);
            g.f.foes[0].p = START + V(272., 24.);
            g.f.foes[0].born = 0.;
            g.f.foes[0].hp = 600.;
            g.f.foes[0].max = 600.;
            g.f.cool = 0.01;
            for _ in 0..21 {
                g.update(STEP)
            }
            shot(&mut g, &format!("play{i}"));
        }
        g.act(Key::Start);
        let mut seen = [false; 8];
        for i in -6..=6 {
            for j in -5..=5 {
                crate::perch::scatter(i, j, |a| {
                    let k = (a.kind % 8) as usize;
                    if seen[k] {
                        return;
                    }
                    seen[k] = true;
                    g.f.hero = a.at + V(3., 290.);
                    g.f.camera = g.f.hero;
                    shot(&mut g, &format!("stop{k}"));
                })
            }
        }
        crate::perch::scatter(0, 0, |a| {
            let k = a.kind % 8;
            g.f.hero = a.at + V(0., 211.) - crate::plant::BOOTS;
            g.f.camera = g.f.hero;
            shot(&mut g, &format!("near{k}"));
            g.act(Key::Visit);
            shot(&mut g, &format!("note{k}"));
            if k == 1 {
                g.act(Key::Spin);
                for _ in 0..23 {
                    g.update(0.1)
                }
                shot(&mut g, "lucky");
            }
            g.act(Key::Back);
        });
        return;
    }
    if std::env::var_os("GALLOWS").is_some() {
        shot(&mut g, "cover");
        g.act(Key::Roster);
        shot(&mut g, "roster");
        g.act(Key::Choose(1));
        g.act(Key::Shop);
        for i in 7..13 {
            g.sel = i;
            shot(&mut g, &format!("bench{i}"))
        }
        g.act(Key::Back);
        g.act(Key::Options);
        shot(&mut g, "options");
        g.act(Key::Effects(1));
        g.act(Key::Flame(10));
        g.act(Key::Hold(2));
        g.act(Key::Tail(2));
        g.age = 0.55;
        shot(&mut g, "shots");
        g.act(Key::Effects(0));
        g.act(Key::Dye(2));
        g.age = 1.06;
        shot(&mut g, "paint");
        g.act(Key::Dye(0));
        g.act(Key::Back);
        g.act(Key::Start);
        g.f.next = 130.;
        g.f.gang();
        for (i, e) in g.f.foes.iter_mut().enumerate() {
            e.p = START + V(-264. + i as f32 * 249., -360. + i as f32 * 66.);
            e.dir = (START - e.p).unit();
            e.wait = 0.21 + i as f32 * 0.26;
        }
        for i in 0..370 {
            g.update(STEP);
            if i % 14 == 0 {
                shot(&mut g, &format!("band{}", i / 14));
            }
        }
        for i in 3..crate::homestead::TOWNS.len() {
            g.act(Key::Start);
            g.f.hero = crate::homestead::centre(i) - crate::plant::BOOTS;
            g.f.camera = g.f.hero;
            g.f.terrain.refresh(g.f.hero, &g.f.t, g.f.ground);
            g.f.settle_roots();
            g.f.time = 3.;
            shot(&mut g, &format!("lost{i}"));
            g.f.t.clock = 54 * 120;
            shot(&mut g, &format!("ghost{i}"));
            if i >= 6 {
                g.f.hero = g.f.hero + V(if i == 7 { 10. } else { -12. }, -304.);
                g.f.camera = g.f.hero;
                shot(&mut g, &format!("spire{i}"));
            }
        }
        for i in 3..crate::prairie::RANCH.len() {
            g.act(Key::Start);
            g.f.hero = crate::prairie::RANCH[i] + V(0., 315.);
            g.f.camera = g.f.hero;
            g.f.terrain.refresh(g.f.hero, &g.f.t, g.f.ground);
            g.f.settle_roots();
            shot(&mut g, &format!("maize{i}"));
        }
        return;
    }
    if std::env::var_os("FLINT").is_some() {
        g.act(Key::Start);
        g.f.next = 300.;
        for id in 0..3 {
            g.f.hero = crate::homestead::centre(id) + V(0., 78.);
            g.f.camera = g.f.hero;
            g.f.terrain.refresh(g.f.hero, &g.f.t, g.f.ground);
            g.f.settle_roots();
            for (n, t) in [("town", 0), ("street", 54)] {
                g.f.t.clock = t * 120;
                shot(&mut g, &format!("{n}{id}"));
            }
        }
        g.act(Key::Start);
        g.f.next = 300.;
        for (k, t) in [0, 54].into_iter().enumerate() {
            g.f.hero = crate::prairie::RANCH[0] - V(0., 213.) - crate::plant::BOOTS;
            g.f.camera = g.f.hero;
            g.f.t.clock = t * 120;
            g.f.terrain.refresh(g.f.hero, &g.f.t, g.f.ground);
            g.f.settle_roots();
            shot(&mut g, &format!("rear{k}"));
        }
        g.act(Key::Start);
        g.f.aim = V(239., -90.).unit();
        for id in 0..9 {
            g.f.muzzle = id;
            g.f.recoil = 0.886;
            shot(&mut g, &format!("flame{id}"));
        }
        g.act(Key::Start);
        g.f.next = 300.;
        g.f.spawn(7);
        let e = &mut g.f.foes[0];
        e.p = START + V(-126., -341.);
        e.born = 0.;
        e.lurk = 0.;
        e.hp = 1.;
        e.max = 240.;
        e.dir = (START - e.p).unit();
        for j in 0..201 {
            g.update(STEP);
            if j % 8 == 0 {
                shot(&mut g, &format!("drop{}", j / 8));
            }
        }
        g.act(Key::Start);
        g.down(V(622., 177.));
        g.up(V(622., 177.));
        g.update(0.2);
        shot(&mut g, "townmap");
        return;
    }
    if std::env::var_os("ASH").is_some() {
        g.act(Key::Start);
        g.f.next = 200.;
        for j in 0..11 {
            g.f.spawn([2, 6, 3, 4, 1][j % 5]);
            let v = [
                (-350., -605.),
                (-143., -748.),
                (216., -568.),
                (392., -340.),
                (-261., -388.),
                (66., -493.),
                (-381., 240.),
                (355., 167.),
                (296., 561.),
                (17., 744.),
                (-247., 535.),
            ][j];
            let e = g.f.foes.last_mut().unwrap();
            e.p = START + V(v.0, v.1);
            e.dir = (START - e.p).unit();
            e.born = 0.;
            e.lurk = 0.;
        }
        for (n, t) in [("grass", 0), ("dark", 53), ("dawn", 80)] {
            g.f.t.clock = 120 * t;
            shot(&mut g, n)
        }
        g.act(Key::Start);
        g.f.next = 300.;
        g.f.spawn(2);
        let e = &mut g.f.foes[0];
        e.p = START + V(-158., -339.);
        e.born = 0.;
        e.lurk = 0.;
        e.hp = 1.;
        e.max = 1.;
        e.dir = (START - e.p).unit();
        g.f.t.buffs[5] = 13;
        for j in 0..120 {
            g.update(STEP);
            if j % 4 == 0 {
                shot(&mut g, &format!("tear{}", j / 4));
            }
        }
        g.act(Key::Start);
        for j in 0..3 {
            g.f.hero = crate::prairie::RANCH[j] + V(-76., 213.);
            g.f.camera = g.f.hero;
            g.f.terrain.refresh(g.f.hero, &g.f.t, g.f.ground);
            g.f.settle_roots();
            g.f.t.clock = if j == 1 { 6480 } else { 0 };
            shot(&mut g, &format!("farm{j}"));
        }
        return;
    }
    if std::env::var_os("SPUR_ART").is_some() {
        for j in 13..=16 {
            g.goto(Scene::Journal);
            g.info = j;
            shot(&mut g, &format!("hunter{j}"))
        }
        g.act(Key::Shop);
        for n in [5, 6] {
            g.save.equip = n;
            g.sel = n;
            shot(&mut g, &format!("piece{n}"))
        }
        g.save.equip = 5;
        g.act(Key::Start);
        shot(&mut g, "start");
        let cache = START + V(314., -9.);
        g.f.hero = cache - crate::plant::BOOTS;
        g.f.camera = g.f.hero;
        crate::trail::scavenge(&mut g.f, 0.);
        for id in 0..5 {
            g.f.bag.reveal = id;
            g.f.bag.timer = 1.32;
            shot(&mut g, &format!("cache{id}"));
        }
        g.f.bag.timer = 0.;
        g.f.t.trinkets = 15;
        g.act(Key::Pause);
        g.act(Key::Pack);
        shot(&mut g, "satchel");
        g.act(Key::Back);
        g.act(Key::Continue);
        g.f.hero = crate::prairie::RANCH[0] - crate::plant::BOOTS - V(0., 383.);
        g.f.camera = g.f.hero;
        shot(&mut g, "rails");
        g.f.hero = crate::prairie::RANCH[0] - crate::plant::BOOTS - V(0., 185.);
        g.f.bag.coins = 46;
        g.update(0.02);
        shot(&mut g, "ranch");
        g.act(Key::Ride);
        g.act(Key::Pause);
        g.act(Key::Atlas);
        g.f.bag.focus = 4;
        shot(&mut g, "guide");
        g.goto(Scene::Choice);
        g.hand = [9, 7, 4];
        shot(&mut g, "wave");
        g.act(Key::Start);
        g.f.pending = 0;
        for j in 0..3 {
            g.f.spawn(2);
            g.f.foes[0].p = START + V(16., -245.);
            let e = &mut g.f.foes[0];
            e.hit = 1.;
            e.flare = 0.12;
            e.critical = j == 2;
            if j == 0 {
                e.hit = 0.;
                e.flare = 0.;
            }
            if j != 0 {
                g.f.fx.push(Fx {
                    a: Art::Impact(1, j == 2),
                    p: START + V(16., -241.),
                    d: V(0., -1.),
                    time: 0.042,
                    life: 0.3,
                    salt: 141,
                });
            }
            g.f.aim = V(0., -1.);
            g.f.recoil = 0.82;
            shot(&mut g, &format!("flash{j}"));
            g.f.foes.clear();
            g.f.fx.clear();
        }
        return;
    }
    if std::env::var_os("SPUR_TEST").is_some() {
        g.act(Key::Start);
        g.f.next = 200.;
        for i in 0..8 {
            let v = V::dir((i as f32 - 2.) * std::f32::consts::FRAC_PI_4);
            for _ in 0..35 {
                g.f.update(v);
            }
            g.f.camera = g.f.hero;
            shot(&mut g, &format!("stride{i}"));
            g.f.aim = v;
            g.f.run = 0.;
            g.f.recoil = 0.85;
            shot(&mut g, &format!("aim{i}"));
        }
        return;
    }
    if std::env::var_os("MOON_MENUS").is_some() {
        g.info = 4;
        g.f.last = 5;
        for (name, scene) in [
            ("front", Scene::Cover),
            ("opts", Scene::Options),
            ("gear", Scene::Store),
            ("slots", Scene::Store),
            ("field", Scene::Journal),
            ("hold", Scene::Pause),
            ("perksnew", Scene::Choice),
            ("halt", Scene::Abandon),
            ("lost", Scene::Over),
            ("things", Scene::Pack),
        ] {
            g.goto(scene);
            if name == "slots" {
                g.act(Key::Slot(0));
                g.act(Key::Try(0));
            }

            g.hand = [0, 4, 7];
            shot(&mut g, name);
        }
        g.goto(Scene::Cover);
        g.night_start = true;
        shot(&mut g, "duskcover");
        g.goto(Scene::Pause);
        g.act(Key::Atlas);
        for i in 0..4 {
            shot(&mut g, &format!("focus{i}"));
            g.act(Key::Right);
        }
        g.night_start = false;
        g.act(Key::Shop);
        g.act(Key::Slot(1));
        g.act(Key::Try(2));
        shot(&mut g, "tooth");
        g.act(Key::Part(2));
        g.snap = None;
        shot(&mut g, "linked");
        g.act(Key::Slot(0));
        g.act(Key::Part(0));
        g.snap = None;
        shot(&mut g, "pair");
        for i in 1..5 {
            g.sel = i;
            g.flip = 0.;
            shot(&mut g, &format!("case{i}"));
            g.save.equip = i;
            g.save.load[i] = 0xa9;
            shot(&mut g, &format!("fit{i}"));
        }
        return;
    }
    g.act(Key::Start);
    for (name, offset) in [
        ("horn", V(0., -581.)),
        ("graves", crate::trail::GRAVES + V(0., 173.)),
        ("found", crate::trail::HORN),
        ("bones", crate::trail::RIBS + V(0., 122.)),
        ("chest", V(314., -9.)),
        ("south", V(0., 2050.)),
        ("east", V(1710., 0.)),
    ] {
        g.f.hero = START + offset - crate::plant::BOOTS;
        g.f.camera = g.f.hero;
        g.f.terrain.refresh(g.f.hero, &g.f.t, g.f.ground);
        g.f.settle_roots();
        crate::trail::scavenge(&mut g.f, 0.1);
        g.f.bag.timer = if g.f.bag.timer > 0. { 1.65 } else { 0. };
        shot(&mut g, name);
    }
    g.f.hero = START + crate::trail::GRAVES - crate::plant::BOOTS;
    g.f.settle_roots();
    crate::trail::scavenge(&mut g.f, 0.);
    g.goto(Scene::Pause);
    g.act(Key::Pack);
    shot(&mut g, "haul");
    g.act(Key::Map);
    shot(&mut g, "chart");
    g.act(Key::Right);
    shot(&mut g, "huntmap");
    g.act(Key::Left);
    g.act(Key::Map);
    g.f.t.wave = 10;
    g.f.done = 2.;
    g.hand = draft(&g.f.t);
    g.goto(Scene::Choice);
    shot(&mut g, "extract");
    g = Game::new(Save::default(), 7777);
    for i in 0..4 {
        g.t = [0.7, 1.96, 3.71, 6.15][i];
        shot(&mut g, &format!("gag{i}"));
    }
    for k in 0..8 {
        let mut t = g.save.fresh(18592 + k);
        t.wave = 1;
        g.f = Fight::new(t);
        g.goto(Scene::Play);
        for _ in 0..103 {
            g.update(STEP)
        }
        shot(&mut g, &format!("land{k}"))
    }
    for (name, secs, steps) in [
        ("sunset", 31, 193),
        ("blue", 34, 757),
        ("moon", 40, 1074),
        ("midnight", 67, 1350),
        ("full", 40, 2),
    ] {
        let mut t = g.save.fresh(19643);
        t.clock = secs * 120;
        t.wave = 4;
        g.f = Fight::new(t);
        g.goto(Scene::Play);
        for _ in 0..steps {
            g.update(STEP)
        }
        shot(&mut g, name)
    }
    if std::env::var_os("DUSK_LAND").is_some() {
        return;
    }
    // Fixed-seed, real-time exposures of the same night and the reload stroke.
    let mut ticket = g.save.fresh(18593);
    ticket.clock = 40 * 120;
    g.f = Fight::new(ticket);
    g.goto(Scene::Play);
    for i in 0..590 {
        g.update(STEP);
        if [
            0, 30, 46, 51, 65, 116, 156, 209, 241, 271, 302, 334, 361, 447, 521, 568,
        ]
        .contains(&i)
        {
            shot(&mut g, &format!("six{i}"))
        }
    }
    g.f = Fight::new(g.save.fresh(18593));
    g.goto(Scene::Play);
    for i in 0..1360 {
        g.update(STEP);
        if i % 18 == 0 && g.f.reload > 0. {
            let l = (10. * g.f.reload / g.f.g.reload).round() as i32;
            shot(&mut g, &format!("load{l}"))
        }
        if [
            0, 13, 17, 25, 53, 94, 144, 205, 222, 253, 285, 312, 333, 355,
        ]
        .contains(&i)
        {
            shot(&mut g, &format!("chamber{i}"))
        }
    }
    g.goto(Scene::Cover);
    procession();
    lineup();
    reactions();
    motion_board();
    g.t = 2.3;
    g.age = 1.;
    shot(&mut g, "home");
    g.act(Key::Sky(true));
    shot(&mut g, "nightcover");
    g.act(Key::Sky(false));
    g.goto(Scene::Guide);
    shot(&mut g, "guide");
    g.act(Key::Ride);
    for _ in 0..8 {
        g.update(STEP)
    }
    shot(&mut g, "opening");
    g.f = Fight::new(Ticket {
        wave: 6,
        ..g.save.fresh(1229)
    });
    for i in 0..138 {
        g.update(STEP);
        if i == 40 {
            shot(&mut g, "silver")
        }
    }
    shot(&mut g, "silver2");
    g.f = Fight::new(g.save.fresh(18593));
    for i in 0..850 {
        if i == 74 {
            shot(&mut g, "advance")
        }
        g.update(1. / 120.);
        if i == 195 {
            shot(&mut g, "stage")
        }
    }
    g.f = Fight::new(Ticket {
        wave: 4,
        ..g.save.fresh(15188)
    });
    g.goto(Scene::Play);
    for i in 0..1150 {
        g.update(1. / 120.);
        if i % 12 == 0 && g.f.hurt > 0.5 {
            shot(&mut g, &format!("pain{i}"))
        }
        if i == 64 {
            shot(&mut g, "swarm")
        }
        if i == 189 {
            shot(&mut g, "stage2")
        }
        if [226, 256, 288, 301, 380, 391, 408, 466, 501, 712, 849].contains(&i) {
            shot(&mut g, &format!("hit{i}"))
        }
        if i == 401 {
            shot(&mut g, "stage3")
        }
        if i == 667 {
            shot(&mut g, "stage4")
        }
    }
    g.f = Fight::new(Ticket {
        wave: 5,
        ..g.save.fresh(1729)
    });
    g.goto(Scene::Play);
    for _ in 0..421 {
        g.update(1. / 120.)
    }
    shot(&mut g, "boss");
    for (n, w) in [5, 10, 15].into_iter().enumerate() {
        g.f = Fight::new(Ticket {
            wave: w,
            ..g.save.fresh(7654 + n as u32)
        });
        g.goto(Scene::Play);
        for i in 0..820 {
            g.update(STEP);
            if i % 120 == 0 && i > 0 {
                shot(&mut g, &format!("boss{w}_{i}"))
            }
        }
    }
    g.act(Key::Pause);
    shot(&mut g, "pause");
    g.act(Key::Options);
    shot(&mut g, "settings");
    g.act(Key::Back);
    g.act(Key::Abandon);
    shot(&mut g, "confirm");
    g.f.last = 9;
    g.goto(Scene::Over);
    shot(&mut g, "over");
    g.goto(Scene::Choice);
    g.hand = [0, 1, 9];
    g.age = 1.;
    shot(&mut g, "perks");
    for i in 0..7 {
        g.hand = [i * 3, i * 3 + 1, i * 3 + 2];
        shot(&mut g, &format!("trick{i}"))
    }
    g.f.t.wave = 6;
    g.goto(Scene::Arrival);
    g.age = 1.4;
    shot(&mut g, "district");
    g.f.t.wave = 11;
    g.age = 2.62;
    shot(&mut g, "tab");
    g.f.t.wave = 16;
    g.age = 1.58;
    shot(&mut g, "cow");
    g.age = 3.1;
    shot(&mut g, "homecoming");
    g.f.t.wave = 6;
    g.bag_page = 1;
    g.f.t.buffs = [1; 20];
    g.goto(Scene::Pack);
    g.age = 1.;
    shot(&mut g, "pack");
    g.act(Key::Journal);
    shot(&mut g, "journal");
    g.info = 10;
    shot(&mut g, "page10");
    g.act(Key::Shop);
    for i in 0..5 {
        g.sel = i;
        shot(&mut g, &format!("shop{i}"))
    }
    g.sel = 0;
    g.act(Key::Buy);
    g.save.fit(0).unwrap();
    shot(&mut g, "parts");
    g.act(Key::Slot(1));
    shot(&mut g, "slot1");
    for i in [4, 11, 12] {
        g.goto(Scene::Journal);
        g.info = i;
        shot(&mut g, &format!("kind{i}"));
    }
}

// Render an uncompressed 30 Hz BGRA stream to stdout and a synchronized soundtrack to disk.
// Gameplay footage is a selection from one normal run. The controller sends desired directions.
pub fn reel() {
    use std::io::Write;
    let mut g = Game::new(
        Save::default(),
        std::env::var("RIDE_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(161),
    );
    let mut c = Canvas::new(720, 1600);
    let mut page = Page::new();
    let mut music = crate::sound::Music::new();
    let mut audio = std::io::BufWriter::new(std::fs::File::create("reel.s16").unwrap());
    let mut out = std::io::stdout().lock();
    let mut count = 0;
    let start = std::time::Instant::now();
    let dry = std::env::var_os("MOON_DRY").is_some();
    if dry {
        page.draw(&mut c, &mut g)
    }
    let mut frame = |g: &mut Game, record: bool| {
        for _ in 0..4 {
            g.update(STEP)
        }
        if !record || dry {
            g.cues.clear();
            return;
        }
        for cue in g.cues.drain(..) {
            music.cue(cue)
        }
        let mut buf = [0i16; 3200];
        music.render(
            &mut buf,
            if g.scene != Scene::Play {
                1
            } else if g.f.boss != 0 {
                3
            } else {
                2
            },
        );
        page.draw(&mut c, g);
        unsafe {
            let px = std::slice::from_raw_parts(c.px.as_ptr().cast::<u8>(), 720 * 1600 * 4);
            out.write_all(px).unwrap();
            audio
                .write_all(std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), 6400))
                .unwrap();
            if [
                33, 122, 168, 210, 269, 346, 397, 457, 517, 562, 613, 660, 714, 760, 849, 906, 950,
                1000, 1050, 1100,
            ]
            .contains(&count)
            {
                std::fs::write(format!("film{count}.raw"), px).unwrap()
            }
        }
        count += 1
    };
    for i in 0..78 {
        if i == 73 {
            g.down(V(360., 1204.))
        }
        frame(&mut g, true)
    }
    g.up(V(360., 1204.));
    for _ in 0..31 {
        frame(&mut g, true)
    }

    let mut waypoint = 0;
    for wave in 1..=10 {
        let mut n = 0;
        eprintln!(
            "Enter wave {wave} at tick {} with field {}",
            g.f.t.clock, g.f.ground
        );
        while g.scene == Scene::Play && n < 4600 {
            if n % 3 == 0 {
                g.dir = crate::rider::decide(&g.f)
            }
            if wave == 1 && waypoint < 4 && n < 315 {
                let goal = START
                    + [V(314., -9.), V(0., 51.), V(0., -743.), crate::trail::HORN][waypoint]
                    - crate::plant::BOOTS;
                let gap = goal - g.f.hero;
                if gap.len() < 27. {
                    waypoint += 1;
                    g.dir = ZERO;
                    if waypoint == 4 {
                        for _ in 0..24 {
                            frame(&mut g, true);
                        }
                        eprintln!(
                            "Reached Longhorn. Bag {} gold / {} caches",
                            g.f.bag.coins,
                            g.f.bag.opened.len()
                        );
                        g.act(Key::Pause);
                        for _ in 0..25 {
                            frame(&mut g, true);
                        }
                        g.act(Key::Pack);
                        for _ in 0..52 {
                            frame(&mut g, true);
                        }
                        g.act(Key::Map);
                        for i in 0..82 {
                            if i == 28 || i == 54 {
                                g.act(Key::Right);
                            }
                            frame(&mut g, true);
                        }
                        g.act(Key::Map);
                        g.act(Key::Back);
                        g.act(Key::Continue);
                    }
                } else {
                    g.dir = gap.unit()
                }
            }
            if wave == 3 && n == 99 {
                g.act(Key::Pause);
                g.act(Key::Options);
                for _ in 0..36 {
                    frame(&mut g, true)
                }
                g.act(Key::Back);
                g.act(Key::Continue);
            }
            if wave == 4 && n < 50 {
                g.dir = ZERO
            }
            let show = match wave {
                1 => true,
                2 => (62..155).contains(&n),
                3 => n < 246 || (357..486).contains(&n),
                4 => (36..337).contains(&n),
                5 => n < 195 || g.f.done > 0.,
                10 => n < 209 || g.f.done > 0. || g.f.foes.iter().any(|e| e.k == 8 && e.hp < 175.),
                _ => n < 72,
            };
            frame(&mut g, show);
            if g.scene == Scene::Ranch {
                g.act(Key::Ride);
            }
            n += 1
        }
        eprintln!(
            "Wave {wave} in {n} frames / HP {} / {:?} / {}",
            g.f.t.hp, g.scene, g.save.coins
        );
        assert_eq!(g.scene, Scene::Choice);
        for i in 0..54 {
            if i == 48 && wave == 1 {
                g.pressed = Some(Key::Pick(2))
            }
            frame(&mut g, wave == 1 || wave == 10)
        }
        if wave == 10 {
            assert!(g.can_bank());
            g.act(Key::Pack);
            for _ in 0..60 {
                frame(&mut g, true);
            }
            g.act(Key::Back);
            for _ in 0..23 {
                frame(&mut g, true);
            }
            let tally = g.f.bag.coins + g.save.coins;
            g.act(Key::Camp);
            for _ in 0..55 {
                frame(&mut g, true);
            }
            assert_eq!(g.save.coins, tally);
            assert_eq!(g.scene, Scene::Cover);
            eprintln!("Banked after 10, wallet {}", g.save.coins);
            break;
        }
        let choice = if wave == 1 {
            2
        } else {
            [6, 13, 9, 2, 0, 14, 3, 4]
                .iter()
                .find_map(|id| g.hand.iter().position(|x| x == id))
                .unwrap_or(0)
        };
        g.act(Key::Pick(choice));
        if g.scene == Scene::Arrival {
            for _ in 0..87 {
                frame(&mut g, true)
            }
            g.act(Key::Continue)
        }
    }
    g.act(Key::Shop);
    for n in 0..GUNS.len() {
        for _ in 0..24 {
            frame(&mut g, true)
        }
        if n + 1 < GUNS.len() {
            g.act(Key::Right)
        }
    }
    g.act(Key::Right);
    for _ in 0..17 {
        frame(&mut g, true)
    }
    let source = V(196., 1065.);
    let target = V(340., 564.);
    g.down(source);
    for i in 0..28 {
        let t = crate::graphite::smooth(0., 27., i as f32);
        g.drag(source + (target - source) * t);
        frame(&mut g, true)
    }
    g.up(target);
    for tap in [V(521., 389.), source, V(360., 1286.), V(360., 1422.)] {
        for _ in 0..28 {
            frame(&mut g, true)
        }
        g.down(tap);
        for _ in 0..5 {
            frame(&mut g, true)
        }
        g.up(tap);
    }
    for _ in 0..66 {
        frame(&mut g, true)
    }
    // Second route on a fresh profile. Use only ordinary actions and movement.
    g = Game::new(
        Save::default(),
        std::env::var("SPUR_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(7),
    );
    g.act(Key::Shop);
    for _ in 0..6 {
        g.act(Key::Right);
    }
    g.act(Key::Buy);
    for _ in 0..34 {
        frame(&mut g, true)
    }
    g.act(Key::Back);
    g.act(Key::Ride);
    let east = START + V(314., -9.) - crate::plant::BOOTS;
    for _ in 0..50 {
        g.dir = (east - g.f.hero).unit();
        frame(&mut g, true);
        if (east - g.f.hero).len() < 24. {
            break;
        }
    }
    eprintln!("East cache {}", g.f.bag.reveal);
    g.dir = ZERO;
    for _ in 0..102 {
        frame(&mut g, true)
    }
    for point in [START, crate::prairie::RANCH[0] - crate::plant::BOOTS] {
        for _ in 0..112 {
            if g.scene != Scene::Play || (point - g.f.hero).len() < 16. {
                break;
            }
            g.dir = (point - g.f.hero).unit();
            frame(&mut g, true)
        }
    }
    eprintln!("Trail stop {:?} at {:?}", g.scene, g.f.hero);
    assert_eq!(g.scene, Scene::Ranch);
    for (key, n) in [
        (Key::Deposit, 49),
        (Key::Shop, 21),
        (Key::Right, 23),
        (Key::Buy, 25),
        (Key::Back, 25),
        (Key::Rest, 24),
        (Key::Ride, 40),
        (Key::Ride, 25),
    ] {
        for _ in 0..n {
            frame(&mut g, true)
        }
        g.act(key);
    }
    assert_eq!(g.f.t.gun, 7);
    for _ in 0..124 {
        frame(&mut g, true)
    }
    eprintln!("{count} frames in {:?}", start.elapsed())
}
// Code-painted icon at all the resolutions requested by iconutil.
pub fn icon() {
    use crate::ink::*;
    for size in [16, 32, 64, 128, 256, 512, 1024] {
        let mut c = Canvas::new(size, size);
        let n = size as f32;
        let mut p = Pen::new(&mut c);
        let mut q = p.at(n / 2., n / 2., n / 256.);
        q.dot(0., 0., 122., crate::dusk::PITCH);
        q.dot(0., -7., 99., crate::dusk::BONE);
        crate::dusk::spectre(&mut q.at(-126., -207., 0.345), 1.6);
        let px = unsafe { std::slice::from_raw_parts(c.px.as_ptr().cast::<u8>(), size * size * 4) };
        std::fs::write(format!("icon{size}.bgra"), px).unwrap();
    }
}

/// An exposure sheet for comparing all ten silhouettes without the live effects.
pub fn lineup() {
    use crate::{cast::*, ink::*, world};
    let mut c = Canvas::new(1800, 1120);
    world::paper(&mut c);
    let mut p = Pen::new(&mut c);
    p.ink("47 115 47 46 115 46 M 1684 47 1754 47 1754 116 M 45 1002 46 1071 114 1071 M 1685 1071 1754 1071 1754 1001",6.);

    let mut q = p.pose(900., 98., 1., 1., -0.012);
    world::board(&mut q, 699., 125.);
    q.word(0., 0., 72., 539., "HIGH MOON", K);
    q.ink("-301 -1 -248 0 M 246 0 295 -2", 5.5);
    p.shape("693 174 1107 174 1091 224 705 224 Z", K, 2.);
    p.word(900., 199., 23., 319., "THE WANTED LIST", W);
    for row in 0..2 {
        let y = 525. + row as f32 * 434.;
        let mut line = p.at(0., y, 1.);
        line.path("49 1 Q 275 -3 569 1 Q 989 -3 1368 0 Q 1521 2 1751 0 1752 17 1670 21 1460 18 1240 23 931 19 720 20 507 18 132 22 50 18 Z",W,4.1,K);
        for v in 0..78 {
            let x = v as f32 * 21.23 + 77.;
            if v % 5 != 1 {
                line.l(x, 22., x - 4., 26. + rnd(v) * 10., 1.6, G)
            }
        }
        for x in [86., 379., 735., 1187., 1378., 1715.] {
            let mut q = line.at(x, 0., 1.1);
            q.ink("-5 -1 -9 -9 M 0 0 0 -11 M 5 -1 10 -8", 2.6)
        }
        for cell in 0..5 {
            let k = row * 5 + cell;
            let x = 242. + 329. * cell as f32;
            let s = [2.33, 2.12, 1.98, 2.17, 2.38, 2.25, 2.13, 2.14, 1.95, 2.05][k];
            let d = if cell < 3 { 1. } else { -1. };
            let mut q = line.at(x, 0., 1.);
            q.oval(0., 3., s * 18., 4.33, G, 0., K);
            actor(
                &mut q.pose(
                    if k == 7 { -20. } else { -d * 11. },
                    if k == 0 {
                        0.
                    } else if k == 4 {
                        -53.
                    } else if k == 7 || k == 9 {
                        -61.
                    } else {
                        -32.
                    },
                    d * s,
                    s,
                    0.,
                ),
                &Actor {
                    kind: k,
                    time: 1.38 + k as f32 * 0.38,
                    weapon: if k == 7 { 1 } else { 0 },
                    run: if k == 1 { 0.51 } else { 0. },
                    cycle: 0.05,
                    angle: [-0.32, 0.73, 1.02, 0.93, 1.31, 1.21, 1.34, 1.1, 1.35, 1.35][k],
                    atk: match k {
                        1 | 2 => 0.17,
                        4 => 0.,
                        8 => 0.43,
                        5 => 0.58,
                        _ => 0.,
                    },
                    ..Actor::default()
                },
            );
            q.word(0., 76., 31., 251., NAMES[k], K);
        }
    }
    p.dash((105., 654.), (1695., 654.), 23., 2.4, S);
    let px = unsafe { std::slice::from_raw_parts(c.px.as_ptr().cast::<u8>(), 1800 * 1120 * 4) };
    std::fs::write("lineup.raw", px).unwrap();
}

/// The columns are the actual contact, head, brim and recovery cels used in combat.
fn reactions() {
    use crate::{cast::*, ink::*, world};
    let mut c = Canvas::new(1800, 1120);
    world::paper(&mut c);
    let mut p = Pen::new(&mut c);
    for (col, hit) in [0., 0.97, 0.75, 0.52, 0.29, 0.075].into_iter().enumerate() {
        let x = 150. + 300. * col as f32;
        for (row, k) in [0, 1, 2].into_iter().enumerate() {
            let y = 370. + 340. * row as f32;
            let s = [2.47, 2.37, 2.45][row];
            let mut q = p.at(x - 14., y, s);
            crate::dirt::cast(&mut q, V(0., 0.), 0.91, 0, (k + 1) as u32, 0., 1.);
            let mut r = q.pose(0., 0., 1., 1., -hit * if k == 0 { 0. } else { 0.13 });
            actor(
                &mut r,
                &Actor {
                    kind: k,
                    time: 1.51 + col as f32 * 0.07,
                    angle: -0.1,
                    hit,
                    ..Actor::default()
                },
            )
        }
    }
    let px = unsafe { std::slice::from_raw_parts(c.px.as_ptr().cast::<u8>(), 1800 * 1120 * 4) };
    std::fs::write("reactions.raw", px).unwrap();
}

fn motion_board() {
    use crate::{cast::*, ink::*, world};
    for (name, cast) in [("turn", [0, 1, 5, 8]), ("turn2", [3, 4, 6, 9])] {
        let mut c = Canvas::new(1800, 1120);
        world::paper(&mut c);
        let mut p = Pen::new(&mut c);
        for j in 0..8 {
            let v = V::dir(j as f32 * std::f32::consts::FRAC_PI_4);
            for (i, k) in cast.into_iter().enumerate() {
                let s = if k >= 8 { 1.38 } else { 1.78 };
                let x = 114. + 224. * j as f32;
                let y = 249. + i as f32 * 270.;
                let mut q = p.pose(x, y, s * v.side(), s, 0.);
                actor(
                    &mut q,
                    &Actor {
                        kind: k,
                        run: 0.87,
                        angle: v.local_angle(),
                        time: 2.75,
                        cycle: 1.2,
                        ..Actor::default()
                    },
                );
            }
        }
        let px = unsafe { std::slice::from_raw_parts(c.px.as_ptr().cast::<u8>(), 1800 * 1120 * 4) };
        std::fs::write(format!("{name}.raw"), px).unwrap()
    }
    let mut c = Canvas::new(1800, 1120);
    world::paper(&mut c);
    let mut p = Pen::new(&mut c);
    for i in 0..3 {
        let y = 316. + 366. * i as f32;
        p.left(42., y - 146., 29., 132., ["BUCKLE", "ECHO", "FLASH"][i], K);
        for (col, u) in [0.04f32, 0.18, 0.37, 0.65, 0.89].into_iter().enumerate() {
            let x = 331. + col as f32 * 316.;
            let mut q = p.pose(x, y, -2.48, 2.48, -0.17 * u);
            actor(
                &mut q,
                &Actor {
                    kind: 1,
                    style: i as u8,
                    hit: 1. - u * 0.89,
                    time: 1.6 + u * 0.37,
                    angle: 0.75,
                    cycle: 1.,
                    run: 0.49,
                    ..Actor::default()
                },
            );
            crate::action::strike(&mut p.at(x - 32., y - 163., 1.15), u, true, 31237, i as u8)
        }
    }
    let px = unsafe { std::slice::from_raw_parts(c.px.as_ptr().cast::<u8>(), 1800 * 1120 * 4) };
    std::fs::write("inks.raw", px).unwrap();
}

// A close view of the game cels, enlarged for reviewing the acting.
pub fn studies() {
    use crate::{
        action,
        fall::{self, Fall},
        graphite::smooth,
        ink::*,
        land, rig, stride,
    };
    use std::io::Write;
    let mut c = Canvas::new(1500, 760);
    let mut ground = Canvas::new(1500, 760);
    let mut tile = Canvas::new(720, 1600);
    let mut atlas = land::Atlas::default();
    let mut out = std::io::stdout().lock();
    for (row, kinds) in [[1, 2, 4], [3, 5, 6], [7, 8, 9]].into_iter().enumerate() {
        let paper = [0, 3, 1][row];
        for x in [0, 720, 1440] {
            atlas.blit(&mut tile, paper, 1138, x as i32, 150);
            let w = 720.min(1500 - x);
            for y in 0..760 {
                ground.px[y * 1500 + x..y * 1500 + x + w]
                    .copy_from_slice(&tile.px[y * 720..y * 720 + w])
            }
        }
        let mut p = Pen::new(&mut ground);
        p.word(
            750.,
            62.,
            35.,
            600.,
            ["THE FLATS", "NIGHTFALL", "SHOWDOWNS"][row],
            K,
        );
        p.ink(
            "66 59 Q 233 63 505 59 M 991 61 Q 1262 58 1433 60 M 65 656 Q 784 661 1430 657",
            2.13,
        );
        let mut f = Fight::new(Save::default().fresh(381));
        f.foes.clear();
        f.terrain = Default::default();
        for (j, k) in kinds.into_iter().enumerate() {
            f.spawn(k);
            let e = f.foes.last_mut().unwrap();
            e.born = 0.;
            e.cycle = 1.21 * j as f32;
            e.step = 0.;
            e.p = V(0., -FEET * e.scale());
            e.dir = V(1., 0.);
            e.pattern = 0;
            p.word(265. + j as f32 * 484., 707., 38., 405., NAMES[k], K);
        }
        let mut deaths: [Option<Fall>; 3] = [None; 3];
        let mut tracks: [Vec<stride::Trace>; 3] = Default::default();
        for frame in 0..204 {
            let t = frame as f32 / 30.;
            c.px.copy_from_slice(&ground.px);
            let mut p = Pen::new(&mut c);
            for (j, e) in f.foes.iter_mut().enumerate() {
                let k = e.k;
                let size = [0., 2.53, 2.71, 2.57, 2.34, 2.63, 2.33, 2.13, 1.96, 1.86][k];
                let s = size / e.scale();
                let x = 265. + j as f32 * 484. - 58.
                    + match k {
                        4 => 9.,
                        7 => 28.,
                        _ => 0.,
                    };
                let mut scene = p.at(x, 411. + if k >= 7 { 5. } else { 0. }, s);
                let angle = [0., 0.61, 0.86, 0.91, 1.28, 1.24, 1.36, 0.89, 1.42, 1.51][k];
                // Run support integration at the same fixed tick as a ride.
                let hit_at = 4.1 + 0.083 * j as f32;
                for i in 0..4 {
                    let time = t + i as f32 * STEP;
                    for tr in &mut tracks[j] {
                        tr.age += STEP
                    }
                    if deaths[j].is_some() {
                        continue;
                    }
                    let a =
                        0.54 + 0.76 * smooth(0., 0.82, time) + (angle - 1.3) * smooth(1.13, 2., time);
                    e.dir = V(a.cos(), a.sin() * 0.54).unit();
                    let speed = 25. * (1. - smooth(1.6, 2.05, time));
                    let wait = 2.02 + 0.087 * j as f32;
                    let prep = wait + 0.71;
                    e.charge = 0.71;
                    e.wind = if time > wait {
                        (prep - time).max(0.)
                    } else {
                        0.
                    };
                    let u = (time - prep) / e.span();
                    e.dash = if u >= 0. {
                        ((1. - u) * e.span()).max(0.)
                    } else {
                        0.
                    };
                    e.recoil = (1. - (time - prep - e.span()) * 3.7).clamp(0., 1.)
                        * if u >= 1. { 1. } else { 0. };
                    e.vel = e.dir
                        * (e.scale()
                            * (speed
                                + 6. * (smooth(0., 0.7, u) - smooth(0., 0.7, u - STEP / e.span()))
                                    / STEP));
                    e.p = e.p + e.vel * STEP;
                    stride::advance(e, STEP, &mut tracks[j], &f.terrain);
                    if e.dash > 0. {
                        e.cuts.rotate_right(1);
                        e.cuts[0] = rig::claws(e, time);
                        e.samples = (e.samples + 1).min(e.cuts.len());
                    } else {
                        e.samples = 0;
                    }
                    if time >= hit_at {
                        deaths[j] = Some(Fall::start(e, V(-0.92, -0.16), time, paper))
                    }
                }
                for tr in &tracks[j] {
                    if tr.age < 2.3 {
                        fall::stepping(&mut scene, tr, paper)
                    }
                }
                if let Some(d) = &mut deaths[j] {
                    d.age = (t - hit_at).max(0.);
                    d.paint(&mut scene, j as u8, ZERO);
                    if d.age < 0.28 {
                        let q = d.initial.chest.project(ZERO) * d.scale + d.at;
                        action::strike(
                            &mut scene.pose(q.0, q.1, -1.22, 1.22, -0.3),
                            d.age / 0.28,
                            true,
                            171,
                            j as u8,
                        )
                    }
                } else {
                    let b = rig::live(e, t);
                    let m = rig::skin(&b, ZERO);
                    let pos = stride::foot_origin(e);
                    let mut q = scene.at(pos.0, pos.1, e.scale());
                    m.shadow(&mut q, b.id, 0.);
                    fall::grounded(&mut q, &b, paper, 0.);
                    action::foe(&mut scene, e, &b, &m, j as u8);
                }
            }
            let bytes =
                unsafe { std::slice::from_raw_parts(c.px.as_ptr().cast::<u8>(), 1500 * 760 * 4) };
            out.write_all(bytes).unwrap();
            if [
                6, 34, 58, 69, 81, 91, 98, 114, 125, 130, 136, 141, 146, 151, 157, 165, 175, 188,
            ]
            .contains(&frame)
            {
                std::fs::write(format!("act{row}_{frame}.raw"), bytes).unwrap()
            }
        }
    }
}
// A capture using the normal ride and movement input, with no spawned test actors.
pub fn trap() {
    use std::io::Write;
    let mut g = Game::new(Save::default(), 411);
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    let mut music = crate::sound::Music::new();
    let mut audio = std::io::BufWriter::new(std::fs::File::create("bloom.s16").unwrap());
    let mut out = std::io::stdout().lock();
    g.act(Key::Ride);
    let plant = g.f.patch.roots[4].at;
    let dir = (plant - START - crate::plant::BOOTS).unit();
    let mut start = None;
    for n in 0..243i32 {
        if n == 29 {
            g.down(V(351., 1000.));
            g.drag(V(351., 1000.) + dir * 144.)
        }
        for _ in 0..4 {
            g.update(STEP)
        }
        if g.f.caught.is_some() && start.is_none() {
            start = Some(n);
            g.up(V(351., 1000.) + dir * 144.);
            eprintln!("caught at {n} / seed {} / {:?}", g.f.t.seed, plant);
        }
        for cue in g.cues.drain(..) {
            music.cue(cue)
        }
        let mut buf = [0i16; 3200];
        music.render(&mut buf, if g.scene == Scene::Play { 2 } else { 1 });
        page.draw(&mut c, &mut g);
        let frame = n - start.unwrap_or(61);
        unsafe {
            let px = std::slice::from_raw_parts(c.px.as_ptr().cast::<u8>(), 720 * 1600 * 4);
            out.write_all(px).unwrap();
            audio
                .write_all(std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), 6400))
                .unwrap();
            if [
                -24, -8, -2, 0, 4, 8, 11, 14, 17, 20, 23, 25, 27, 29, 31, 33, 36, 38, 40, 43, 46, 49,
                53, 57, 60, 63, 67, 71, 78, 96, 145,
            ]
            .contains(&frame)
            {
                std::fs::write(format!("bite{frame}.raw"), px).unwrap()
            }
        }
    }
    assert_eq!(g.scene, Scene::Over);
    assert_eq!(g.f.last, 10)
}
// A charcoal plate drawn from the gameplay rigs at five different points in a stride.
fn procession() {
    use crate::{cast::*, ink::*};
    let mut c = Canvas::new(2480, 1040);
    for y in 0..1040 {
        for x in 0..2480 {
            let n = noise((x + 2480 * y) as u32);
            let dx = (x as f32 - 1240.) / 1240.;
            let dy = (y as f32 - 700.) / 825.;
            let paper = 0xffb4b1ab;
            let shadow = (dx * dx * 12. + dy * dy * 55.) as i32;
            let grain = (((n >> 16) & 255) as i32 + (n & 255) as i32 - 255) / 8;
            c.px[y * 2480 + x] = crate::land::tint(paper, grain - shadow);
        }
    }
    let mut p = Pen::new(&mut c);
    let ground = |x: f32| 859. + (x * 0.008).sin() * 11. + (x * 0.0031).sin() * 24. - x * 0.009;
    for i in 0..2480 {
        let y = ground(i as f32) + rnd(i) * 10.;
        p.l(i as f32, y, i as f32, 1040., 2., 0xff151416);
    }
    for i in 0..27000 {
        let x = rnd(i + 2) * 2480.;
        let y = ground(x) + 7. - rnd(i + 357).powi(4) * 19.;
        p.dot(x, y, rnd(i + 8753) * 1.39, 0xff242223);
    }
    for (k, x, s, side, angle, t, phase, run) in [
        (1, 207., 5.12, 1., 0.78, 1.2, 5.38, 0.43),
        (5, 683., 4.28, -1., 1.57, 3.5, 1.95, 0.4),
        (8, 1180., 3.42, -1., 0.78, 0.4, 2.52, 0.42),
        (3, 1695., 4.16, 1., 0.78, 2.2, 5.21, 0.44),
        (4, 2169., 5.65, 1., 1.57, 2.3, 0.1, 0.08),
    ] {
        let mut q = p.pose(x, ground(x) + 12., s * side, s, 0.);
        actor(
            &mut q,
            &Actor {
                kind: k,
                variation: k as u32,
                angle,
                time: t,
                cycle: phase,
                run,
                ..Default::default()
            },
        );
    }
    let bytes = unsafe { std::slice::from_raw_parts(c.px.as_ptr().cast::<u8>(), 2480 * 1040 * 4) };
    std::fs::write("coal.raw", bytes).unwrap()
}

/// Time the actual software renderer with the camera in motion. This is
/// desktop-only instrumentation. It never changes a release ride.
pub fn timings() {
    use std::time::Instant;
    let mut c = Canvas::new(720, 1600);
    for (n, clock) in [(1, 0), (4, 0), (6, 49), (8, 49), (8, 0), (0, 49)] {
        let mut f = Fight::new(Save::default().fresh(18595));
        f.t.clock = clock * 120;
        let mut atlas = crate::land::Atlas::default();
        for i in 0..n {
            f.spawn(i + 1);
            let e = f.foes.last_mut().unwrap();
            e.p = f.hero + V::dir((i as f32 + 0.5) * 6.283185 / n as f32) * 292.;
            e.born = 0.;
            e.dir = (f.hero - e.p).unit();
            e.step = 0.83;
        }
        if n == 0 {
            let root = f.patch.roots[4];
            f.hero = root.at - crate::plant::BOOTS;
            f.camera = f.hero;
            f.caught = Some(crate::plant::Catch {
                root,
                from: f.hero - root.at,
                age: 0.,
            });
        }
        let mut samples = vec![];
        for j in 0..72 {
            f.time += 1. / 60.;
            f.camera.0 += 1.5;
            for e in &mut f.foes {
                e.p = e.p + e.dir * 0.56;
                crate::stride::advance(e, 1. / 60., &mut f.traces, &f.terrain);
            }
            if let Some(c) = &mut f.caught {
                c.age = j as f32 / 30.;
            }
            let now = Instant::now();
            atlas.paint(&mut c, &f, true);
            std::hint::black_box(&c.px);
            if j >= 8 {
                samples.push(now.elapsed().as_micros())
            }
        }
        samples.sort();
        eprintln!(
            "{n} actors, clock {clock}, median {} us, p95 {} us",
            samples[32], samples[60]
        )
    }
}

// Native motion plates for checking readability at 60 Hz. The crop
// leaves the upper HUD off screen, without replacing actors or effects.
fn nightfall_reel() {
    use std::io::Write;
    let mut audio = std::io::BufWriter::new(std::fs::File::create("night.s16").unwrap());
    let mut out = std::io::stdout().lock();
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    for k in 0..6 {
        let mut s = Save::default();
        s.equip = [13, 14, 15, 13, 14, 15][k];
        s.rider = [0, 1, 2, 0, 3, 0][k];
        s.horror = k == 5;
        s.marker = (k % 4) as u8;
        s.print.dye = [0, 1, 3, 2, 0, 0][k];
        s.print.trail = [5, 6, 7, 5, 6, 7][k];
        s.print.power = [2, 2, 2, 1, 0, 1][k];
        s.print.hold = [1, 2, 1, 2, 0, 1][k];
        s.muzzle = [10, 11, 7, 2, 9, 5][k];
        let mut g = Game::new(s, 7777);
        g.act(Key::Start);
        g.age = 1.;
        g.f.next = 120.;
        g.f.cool = 0.36;
        let mut music = crate::sound::Music::new();
        if k < 3 || k == 5 {
            g.f.spawn([1, 2, 3, 0, 0, 7][k]);
            if k == 5 {
                g.f.boss = 7;
            }
            let e = &mut g.f.foes[0];
            e.p = START + V(if k == 1 { 141. } else { -98. }, -329.);
            e.dir = (START - e.p).unit();
            e.born = 0.;
            e.lurk = 0.;
            e.hp = [53., 81., 82., 0., 0., 47.][k];
            e.max = if k == 5 { 950. } else { e.hp };
        } else {
            if k == 3 {
                for i in 4..=6 {
                    g.f.turned(i)
                }
            } else {
                g.f.gang()
            }
            for (i, e) in g.f.foes.iter_mut().enumerate() {
                e.p = START + V(-239. + i as f32 * 226., -317. + i as f32 * 58.);
                e.dir = (START - e.p).unit();
                e.wait = 0.19 + i as f32 * 0.22;
            }
            g.f.cool = if k == 3 { 1.39 } else { 2.22 };
        }
        for tick in 0..[212, 195, 185, 288, 335, 260][k] {
            g.update(STEP);
            g.update(STEP);
            for cue in g.cues.drain(..) {
                music.cue(cue)
            }
            let mut buf = [0i16; 1600];
            music.night(g.f.dark() > 0.52);
            music.render(&mut buf, if g.f.boss != 0 { 3 } else { 2 });
            unsafe {
                audio
                    .write_all(std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), 3200))
                    .unwrap();
            }
            if std::env::var_os("AUDIO_ONLY").is_some() {
                continue;
            }
            page.draw(&mut c, &mut g);
            if [
                0, 23, 26, 30, 35, 39, 42, 48, 64, 83, 117, 138, 151, 166, 185, 207, 262,
            ]
            .contains(&tick)
            {
                let bytes =
                    unsafe { std::slice::from_raw_parts(c.px.as_ptr().cast::<u8>(), 720 * 1600 * 4) };
                std::fs::write(format!("n{k}_{tick}.raw"), bytes).unwrap()
            }
            unsafe {
                out.write_all(std::slice::from_raw_parts(
                    c.px[720 * 250..].as_ptr().cast::<u8>(),
                    720 * 960 * 4,
                ))
                .unwrap()
            }
        }
    }
}

fn study() {
    use crate::ink::*;
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    let mut sound = std::io::BufWriter::new(std::fs::File::create("study.s16").unwrap());
    let mut music = crate::sound::Music::new();
    let mut c = Canvas::new(720, 1600);
    let mut film = Canvas::new(1320, 1320);
    let mut takes = [0u8, 1, 2, 3].map(|marker| {
        let mut s = Save::default();
        s.style = 2;
        s.print.dye = marker;
        s.marker = 0;
        s.muzzle = 10;
        s.print.hold = 2;
        let mut g = Game::new(s, 7777);
        g.act(Key::Start);
        g.age = 0.92;
        g.f.next = 90.;
        g.f.cool = 0.46;
        g.f.spawn(2);
        g.f.fired = 1;
        let e = &mut g.f.foes[0];
        e.p = START + V(-143., -340.);
        e.born = 0.;
        e.lurk = 0.;
        e.hp = 55.;
        e.max = 55.;
        e.dir = (START - e.p).unit();
        (g, Page::new())
    });
    for _tick in 0..230 {
        film.px.fill(0xff101012);
        for (k, (g, page)) in takes.iter_mut().enumerate() {
            for _ in 0..2 {
                g.update(STEP)
            }
            if k == 0 {
                for cue in g.cues.drain(..) {
                    music.cue(cue)
                }
                let mut buf = [0i16; 1600];
                music.night(g.f.dark() > 0.52);
                music.render(&mut buf, if g.f.boss != 0 { 3 } else { 2 });
                unsafe {
                    sound
                        .write_all(std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), 3200))
                        .unwrap();
                }
            } else {
                g.cues.clear()
            }
            page.draw(&mut c, g);
            for y in 0..575usize {
                let start = (y + 342) * 720 + 30;
                let dst = (y + (k / 2) * 660) * 1320 + (k % 2) * 660;
                film.px[dst..dst + 656].copy_from_slice(&c.px[start..start + 656]);
            }
        }
        let mut p = Pen::new(&mut film);
        for (k, label) in ["BLACK", "OXBLOOD", "SCARLET", "PLUM"].iter().enumerate() {
            p.word(
                330. + 660. * (k % 2) as f32,
                616. + 660. * (k / 2) as f32,
                28.,
                276.,
                label,
                0xffe9e9ec,
            );
        }
        unsafe {
            out.write_all(std::slice::from_raw_parts(
                film.px.as_ptr().cast::<u8>(),
                1320 * 1320 * 4,
            ))
            .unwrap()
        }
    }
}

// Capture four combinations in lockstep for a slow-motion comparison.
// Use the actual settings range with the same starting position in each lane.
fn light_study() {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    let mut film = Canvas::new(720, 1280);
    let mut c = Canvas::new(720, 1600);
    let rows = [
        (10, 5, 2, "BRAID  /  BLAZING"),
        (11, 6, 2, "RINGS  /  MEDIUM"),
        (1, 7, 1, "BARBS  /  BLAZING"),
        (5, 4, 0, "DASH  /  FAINT"),
    ];
    let mut cells = rows.map(|(shape, trail, hold, _)| {
        let mut g = Game::new(Save::default(), 7777);
        g.act(Key::Options);
        g.act(Key::Effects(1));
        g.act(Key::Flame(shape));
        g.act(Key::Effects(2));
        g.act(Key::Strength(match trail {
            4 => 0,
            6 => 1,
            _ => 2,
        }));
        g.act(Key::Tail(trail));
        g.act(Key::Hold(hold));
        (g, Page::new())
    });
    for i in 0..112 {
        for (k, (g, page)) in cells.iter_mut().enumerate() {
            g.age = (17. + i as f32 * 0.45) / 61.;
            page.draw(&mut c, g);
            let y = k * 320;
            film.px[y * 720..(y + 320) * 720].fill(0xff111113);
            for j in 0..276 {
                film.px[(y + j + 41) * 720..(y + j + 42) * 720]
                    .copy_from_slice(&c.px[(j + 364) * 720..(j + 365) * 720]);
            }
            crate::ink::Pen::new(&mut film).word(
                360.,
                y as f32 + 24.,
                25.,
                460.,
                rows[k].3,
                0xffeeeeef,
            );
        }
        unsafe {
            out.write_all(std::slice::from_raw_parts(
                film.px.as_ptr().cast::<u8>(),
                720 * 1280 * 4,
            ))
            .unwrap();
        }
    }
}

fn raid_reel() {
    use std::io::Write;
    let mut s = Save::default();
    let tide = std::env::var_os("PALE_TIDE").is_some();
    let midnight = std::env::var_os("MIDNIGHT").is_some();
    let turned = std::env::var_os("TURNED").is_some();
    s.equip = if turned { 19 } else { 16 };
    if turned {
        s.marker = 4;
        s.muzzle = 9;
    }
    let compare = std::env::var_os("CARMINE").is_some();
    s.print.dye = if compare { 2 } else { 1 };
    s.print.trail = 5;
    s.print.power = 2;
    let mut g = if tide || midnight {
        Game::new(Save::default(), 8701)
    } else {
        Game::new(s, 777)
    };
    g.act(if tide {
        Key::Horde
    } else if midnight {
        Key::Midnight
    } else if turned {
        Key::Ambush
    } else {
        Key::Noon
    });
    let mut page = Page::new();
    let mut c = Canvas::new(720, 1600);
    let mut music = crate::sound::Music::new();
    let mut out = std::io::stdout().lock();
    let mut audio = std::io::BufWriter::new(std::fs::File::create("raid.s16").unwrap());
    for i in 0..(22 * 30) {
        if compare {
            let id = crate::carmine::FIRST + (i / 132) as u8;
            g.save.marker = id;
            g.f.marker = id;
        }
        for _ in 0..4 {
            g.update(STEP);
        }
        for cue in g.cues.drain(..) {
            music.cue(cue);
        }
        let mut buf = [0i16; 3200];
        music.night(g.f.dark() > 0.52);
        music.render(&mut buf, if g.f.boss != 0 { 3 } else { 2 });
        page.draw(&mut c, &mut g);
        if compare && g.scene == Scene::Play {
            let mut p = crate::ink::Pen::new(&mut c);
            p.script = true;
            p.solid(
                "218 1425 486 1420 477 1427 506 1426 499 1481 515 1487 221 1491 227 1485 209 1484 Z",
                crate::ink::K,
            );
            p.word(
                360.,
                1456.,
                36.,
                219.,
                crate::pulse::MARKERS[g.f.marker as usize],
                crate::ink::W,
            );
        }
        unsafe {
            audio
                .write_all(std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), 6400))
                .unwrap();
            out.write_all(std::slice::from_raw_parts(
                c.px.as_ptr().cast::<u8>(),
                720 * 1600 * 4,
            ))
            .unwrap();
        }
        if i % 60 == 0 {
            eprintln!(
                "{}s wave {} foes {} scene {:?}",
                i / 30,
                g.f.t.wave,
                g.f.foes.len(),
                g.scene
            );
        }
        if g.scene == Scene::Choice && g.age > 0.87 {
            g.act(Key::Pick(0))
        }
        if g.scene == Scene::Over && g.age > 0.87 {
            break;
        }
    }
}

// Fixed 10 ms blocks so the same passage can be compared across builds.
fn soundcheck() {
    use std::io::Write;
    use Cue::*;
    let mut stream = std::io::BufWriter::new(std::fs::File::create("check.s16").unwrap());
    let mut music = crate::sound::Music::new();
    music.mix = std::env::var("MIX")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let start = std::time::Instant::now();
    for frame in 0..2000 {
        match frame {
            25 | 110 | 214 | 279 | 337 | 383 => music.cue(Shot(0)),
            135 | 292 => music.cue(Human(-55, false)),
            238 | 351 => {
                music.cue(Hit(47));
                music.cue(Weight(2));
            }
            398 => {
                music.cue(Crit(-67));
                music.cue(Rupture(true, -67));
            }
            464 => music.cue(Groundfall),
            545 => music.cue(Reload),
            627 => music.cue(Click),
            679 | 705 | 728 | 747 | 763 | 779 | 795 | 811 | 825 | 839 | 853 | 867 | 880 => {
                music.cue(Claws(-69, ((890 - frame) as f32 * 1.1) as u8, 5))
            }
            828 => music.cue(Snarl(-69, 5)),
            1347 => music.cue(Snarl(34, 4)),
            908 => music.cue(Rush(-1)),
            945..=1035 if frame % 9 == 0 => music.cue(Shot(13)),
            966 | 991 | 1023 => music.cue(Hit(47)),
            1040 => {
                music.cue(Crit(-67));
                music.cue(Rupture(false, 47));
            }
            1172 => music.cue(Shot(1)),
            1196 => {
                music.cue(Hit(47));
                music.cue(Weight(0));
                music.cue(Rupture(true, -67));
            }
            1260 => music.cue(Groundfall),
            1390 => music.cue(Rush(1)),
            1460 => music.cue(Damage),
            1585 => music.cue(Gift),
            1710 => music.cue(Clear),
            1858 => music.cue(Tap),
            _ => {}
        }
        let mut buf = [0i16; 960];
        music.render(&mut buf, if frame >= 1800 { 1 } else { 2 });
        let bytes = unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const u8, 1920) };
        stream.write_all(bytes).unwrap();
    }
    eprintln!("20 s stereo mix incl disk: {:?}", start.elapsed());
}

// A code-drawn contact sheet in motion. The upper strip uses the live
// targeting simulation against an off-sheet, high-health rehearsal target.
fn acting_reel() {
    use crate::{action, ink::*, pulse, revenant, world};
    use std::io::Write;
    let mut c = Canvas::new(720, 1600);
    world::paper(&mut c);
    let sheet = c.px.to_vec();
    let mut out = std::io::stdout().lock();
    let mut sound = std::io::BufWriter::new(std::fs::File::create("acting.s16").unwrap());
    let mut music = crate::sound::Music::new();
    // Second contact sheet for Cinder. Use the same in-game target tracking,
    // muzzle position and mixer. Leave the original acting sheet reproducible.
    let heavy = std::env::var_os("CINDER_RIDERS").is_some();
    let kit = if heavy { [1, 17, 25] } else { [2, 0, 16] };
    for (scene, gun) in kit.into_iter().enumerate() {
        let mut t = Save::default().fresh(777);
        t.gun = gun;
        let mut f = Fight::new(t);
        f.next = 300.;
        f.cool = 0.46;
        f.rider = [0, 4, 5][scene];
        f.muzzle = 9;
        f.foes.clear();
        f.spawn(1);
        let e = &mut f.foes[0];
        e.p = f.hero + V(314., -34.);
        e.hp = 20000.;
        e.max = e.hp;
        e.born = 0.;
        e.wait = 100.;
        let roles = [[7, 8], [4, 5], [6, 7]][scene];
        let mut figures = roles.map(|role| {
            f.turned(role);
            f.foes.pop().unwrap()
        });
        let pair = [[4, 5], [0, 1], [2, 3]][scene];
        for i in 0..117 {
            let t = i as f32 / 30.;
            for _ in 0..4 {
                let e = &mut f.foes[0];
                let turn = if heavy && scene == 1 {
                    let u = ((i as f32 - 27.) / 45.).clamp(0., 1.);
                    -0.11 - 1.46 * u * u * (3. - 2. * u)
                } else {
                    -0.108
                };
                e.p = START + V(turn.cos(), turn.sin()) * 316.;
                e.vel = ZERO;
                e.knock = ZERO;
                if i >= 78 && !(heavy && scene == 1) {
                    f.cool = 4.;
                }
                f.update(ZERO);
            }
            for cue in f.cues.drain(..) {
                music.cue(cue);
            }
            let mut buf = [0i16; 3200];
            music.render(&mut buf, 2);
            c.px.copy_from_slice(&sheet);
            let mut p = Pen::new(&mut c);
            p.script = true;
            if !heavy || scene != 1 {
                p.word(360., 65., 36., 580., GUNS[gun].name, K);
            }
            p.quad((65., 550.), (337., 556.), (656., 547.), 1.6, K);
            p.quad((63., 1146.), (374., 1137.), (651., 1142.), 1.6, K);
            let (mx, my, zoom) = if heavy && scene == 1 {
                (295., 354., 2.03)
            } else {
                (255., 307., 2.58)
            };
            // This close crop has no world camera. Follow the rider during the long burst.
            let center = if heavy && scene == 1 { f.hero } else { START };
            let mut q = p.at(mx - center.0 * zoom, my - center.1 * zoom, zoom);
            crate::boots::cast(&mut q, &f, 1.);
            for z in &f.fx {
                if matches!(z.a, Art::Casing(..)) {
                    action::effect(&mut q, z, f.marker, 0);
                }
            }
            action::hero(&mut q, &f);
            pulse::flight(&mut q, &f);
            if heavy && scene == 1 {
                p.word(567., 65., 36., 225., GUNS[gun].name, K);
            }
            p.word(360., 608., 29., 462., "THE TURNED", K);
            for n in 0..2 {
                let x = 178. + 355. * n as f32;
                action::shadow(&mut p, x - 30., 1010., 89.);
                revenant::study(&mut p.at(x - 41., 1010., 1.99), &mut figures[n], t);
                p.word(x, 1082., 26., 280., NAMES[16 + roles[n] as usize], K);
                let mut q = p.at(x, 1368., 1.47);
                let age = ((t + 0.04) % 1.3) * 0.47;
                let crit = t > 1.26 && t < 2.56;
                let z = Fx {
                    a: Art::Impact(1, crit),
                    p: ZERO,
                    d: V(0.99, -0.13),
                    time: age,
                    life: 0.45,
                    salt: 1441,
                };
                pulse::spray(&mut q, &z, false, crit, 0);
                pulse::contact(&mut q, &z, pair[n], crit);
                p.word(x, 1540., 31., 220., pulse::MARKERS[pair[n] as usize], K);
            }
            p.word(
                360.,
                1200.,
                27.,
                512.,
                if t > 1.26 && t < 2.56 {
                    "CRITICAL HIT"
                } else {
                    "HIT MARKS"
                },
                K,
            );
            unsafe {
                let pixels = std::slice::from_raw_parts(c.px.as_ptr().cast::<u8>(), 720 * 1600 * 4);
                if matches!(i, 0 | 17 | 26 | 44 | 51 | 65 | 79 | 86 | 110) {
                    std::fs::write(format!("pose{scene}_{i}.raw"), pixels).unwrap();
                }
                out.write_all(pixels).unwrap();
                sound
                    .write_all(std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), 6400))
                    .unwrap();
            }
        }
        eprintln!("Sheet {scene} shots {}", f.fired);
    }
}

fn poses() {
    use crate::{acting::Acting, cast::*, ink::*};
    let mut c = Canvas::new(1600, 1200);
    c.px.fill(0xffcecdca);
    let mut p = Pen::new(&mut c);
    for y in 0..3 {
        for x in 0..5 {
            let i = y * 5 + x;
            let id = if y == 0 {
                3
            } else {
                [0, 1, 3, 5, 16, 2, 4, 18, 22, 31][i - 5]
            };
            let angle = if y == 0 {
                (x as f32 - 2.) * std::f32::consts::FRAC_PI_4
            } else {
                -0.20
            };
            let mut a = Acting::default();
            a.weapon = id;
            a.fire(0, 0.45);
            a.advance(0.2, angle.sin());
            a.kick = 0.;
            let mut q = p.at(118. + x as f32 * 320., 337. + 400. * y as f32, 2.26);
            actor(
                &mut q,
                &Actor {
                    acting: Some(a),
                    time: 1.1,
                    weapon: id,
                    angle,
                    flash_age: 2.,
                    ..Actor::default()
                },
            );
        }
    }
    std::fs::write(
        "poses.raw",
        c.px.iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>(),
    )
    .unwrap();
}

// Noninteractive route study. The only staging is the starting position
// and postponing spawns. All movement, gate handling and loot use live code.
fn passage() {
    use crate::{basin, plant::BOOTS};
    use std::io::Write;
    let mut g = Game::new(Save::default(), 7777);
    g.act(Key::Location(0));
    g.act(Key::Trail);
    g.act(Key::Ride);
    g.f.hero = basin::pin(0).0 - BOOTS + V(10., 153.);
    g.f.camera = g.f.hero;
    g.f.t.clock = 1167;
    g.f.next = 90.;
    g.f.settle_roots();
    let mut c = Canvas::new(720, 1600);
    let mut page = Page::new();
    let mut music = crate::sound::Music::new();
    let mut video = std::io::BufWriter::new(std::io::stdout().lock());
    let mut audio = std::io::BufWriter::new(std::fs::File::create("passage.s16").unwrap());
    let mut frame = |g: &mut Game| {
        g.update(1. / 30.);
        for e in g.cues.drain(..) {
            music.cue(e)
        }
        let mut buf = [0i16; 3200];
        music.render(&mut buf, if g.f.below { 5 } else { 2 });
        for x in buf {
            audio.write_all(&x.to_le_bytes()).unwrap()
        }
        page.draw(&mut c, g);
        for row in c.px.chunks_exact(720) {
            let mut bytes = [0u8; 2880];
            for (a, p) in bytes.chunks_exact_mut(4).zip(row) {
                a.copy_from_slice(&p.to_le_bytes());
            }
            video.write_all(&bytes).unwrap();
        }
    };
    let tap = |g: &mut Game| {
        let v = V(360., 1372.);
        g.down(v);
        g.up(v);
    };
    for _ in 0..34 {
        frame(&mut g)
    }
    tap(&mut g);
    assert!(g.f.below);
    for _ in 0..21 {
        frame(&mut g)
    }
    for i in [79, 80, 81, 82, 71, 60, 61, 62, 51, 40, 41, 42, 31, 20] {
        let target = basin::proof_tile(i) - BOOTS * 0.51;
        for _ in 0..90 {
            let d = target - g.f.hero;
            if d.len() < 21. {
                break;
            }
            g.keys = d.unit();
            frame(&mut g);
        }
        assert!((target - g.f.hero).len() < 28., "route stopped at {}", i);
    }
    g.keys = ZERO;
    for _ in 0..32 {
        frame(&mut g)
    }
    tap(&mut g);
    assert!(!g.f.below);
    for _ in 0..50 {
        frame(&mut g)
    }
}

// A staged slow-motion check using the ordinary AI, events and software mixer.
fn devour() {
    use std::io::Write;
    let mut c = Canvas::new(720, 1600);
    let mut page = Page::new();
    let mut music = crate::sound::Music::new();
    let mut video = std::io::BufWriter::new(std::io::stdout().lock());
    let mut audio = std::io::BufWriter::new(std::fs::File::create("contact.s16").unwrap());
    let mut frame = |g: &mut Game| {
        g.update(1. / 60.);
        for e in g.cues.drain(..) {
            music.cue(e)
        }
        let mut buf = [0i16; 3200];
        music.render(&mut buf, if g.f.below { 5 } else { 2 });
        for x in buf {
            audio.write_all(&x.to_le_bytes()).unwrap()
        }
        page.draw(&mut c, g);
        for row in c.px.chunks_exact(720) {
            let mut bytes = [0u8; 2880];
            for (a, p) in bytes.chunks_exact_mut(4).zip(row) {
                a.copy_from_slice(&p.to_le_bytes());
            }
            video.write_all(&bytes).unwrap();
        }
    };

    for beat in 0..3 {
        let mut g = Game::new(Save::default(), 304 + beat);
        g.act(Key::Ride);
        let f = &mut g.f;
        f.next = 40.;
        f.pending = 4;
        f.cool = 40.;
        f.t.clock = 1200;
        f.foes.clear();
        if beat != 2 {
            f.spawn(if beat == 0 { 3 } else { 1 });
        }
        if beat == 0 || beat == 2 {
            f.posse(1);
        } else {
            f.turned(4);
        }
        for (i, e) in f.foes.iter_mut().enumerate() {
            e.p = f.hero
                + if beat == 2 {
                    V(165., -153.)
                } else {
                    V(
                        (-94. + i as f32 * 188.) * if beat == 0 { 1. } else { -1. },
                        -201.,
                    )
                };
            e.born = 0.;
            e.lurk = 0.;
            e.wait = 2.;
            e.wind = 0.;
            e.dash = 0.;
            e.hp = 300.;
            e.max = 300.;
            e.vel = ZERO;
        }
        f.chew_wait = 0.27;
        if beat == 2 {
            f.cool = 0.15;
        }
        let mut bitten = false;
        let mut flashed = false;
        for i in 0..111 {
            if beat == 2 && i == 61 {
                g.f.safe = 0.;
                g.f.hurt(1, V(-1., 0.27));
            }
            frame(&mut g);
            bitten |= g.f.meal.is_some_and(|m| m.age > 0.72);
            flashed |= g.f.foes.iter().any(|e| e.outlaw > 0 && e.flare > 0.08);
        }
        if beat != 2 {
            assert!(bitten && g.f.foes.len() == 1);
        } else {
            assert!(flashed && g.f.wounds > 0);
        }
    }
    let mut g = Game::new(Save::default(), 304);
    g.act(Key::Ride);
    let f = &mut g.f;
    f.next = 40.;
    f.cool = 40.;
    f.spawn(3);
    let e = f.foes.last_mut().unwrap();
    e.p = f.hero + V(114., -53.);
    e.born = 0.;
    e.wind = 0.;
    e.wait = 4.;
    f.t.hp = 1;
    f.safe = 0.;
    f.shield = 0;
    f.hurt(3, V(-1., 0.));
    for _ in 0..156 {
        frame(&mut g)
    }
}

// Natural-speed location studies. Each cut starts on a different landmark.
fn roam() {
    use std::io::Write;
    let mut c = Canvas::new(720, 1600);
    let mut page = Page::new();
    let mut music = crate::sound::Music::new();
    let mut video = std::io::BufWriter::new(std::io::stdout().lock());
    let mut audio = std::io::BufWriter::new(std::fs::File::create("roam.s16").unwrap());
    let mut frame = |g: &mut Game| {
        g.update(1. / 30.);
        for e in g.cues.drain(..) {
            music.cue(e)
        }
        let mut buf = [0i16; 3200];
        music.render(&mut buf, if g.f.below { 5 } else { 2 });
        for x in buf {
            audio.write_all(&x.to_le_bytes()).unwrap()
        }
        page.draw(&mut c, g);
        for row in c.px.chunks_exact(720) {
            let mut bytes = [0u8; 2880];
            for (a, p) in bytes.chunks_exact_mut(4).zip(row) {
                a.copy_from_slice(&p.to_le_bytes());
            }
            video.write_all(&bytes).unwrap();
        }
    };

    for (index, offset, dir, frames) in [
        (3, V(0., 997.), V(0., -1.), 102),
        (5, V(543., 764.), V(-0.17, -1.), 78),
        (9, V(-30., 530.), V(0.11, -1.), 84),
        (0, V(97., 674.), V(-0.1, -1.), 58),
    ] {
        let mut g = Game::new(Save::default(), 91);
        g.act(Key::Ride);
        let f = &mut g.f;
        f.hero = crate::basin::pin(index).0 + offset - crate::plant::BOOTS;
        f.camera = f.hero;
        f.next = 60.;
        f.cool = 40.;
        f.t.clock = 1190;
        f.settle_roots();
        for i in 0..frames {
            g.keys = if i < 5 || i > frames - 10 {
                ZERO
            } else {
                dir.unit()
            };
            frame(&mut g);
        }
    }
}

fn tour() {
    use std::io::Write;
    let mut c = Canvas::new(720, 1600);
    let mut page = Page::new();
    let mut music = crate::sound::Music::new();
    let mut video = std::io::BufWriter::new(std::io::stdout().lock());
    let mut audio = std::io::BufWriter::new(std::fs::File::create("tour.s16").unwrap());
    let mut frame = |g: &mut Game| {
        g.update(1. / 30.);
        for e in g.cues.drain(..) {
            music.cue(e)
        }
        let mut buf = [0i16; 3200];
        music.render(
            &mut buf,
            if g.scene == Scene::Cover || g.scene == Scene::Store {
                1
            } else {
                2
            },
        );
        for x in buf {
            audio.write_all(&x.to_le_bytes()).unwrap()
        }
        page.draw(&mut c, g);
        for row in c.px.chunks_exact(720) {
            let mut bytes = [0u8; 2880];
            for (a, p) in bytes.chunks_exact_mut(4).zip(row) {
                a.copy_from_slice(&p.to_le_bytes());
            }
            video.write_all(&bytes).unwrap();
        }
    };

    // Touch the controls that ship in the game. A stale target must fail the capture.
    let mut g = Game::new(
        Save {
            coins: 215,
            hearts: 6,
            lore: 141,
            rider: 3,
            ..Default::default()
        },
        8827,
    );
    for _ in 0..48 {
        frame(&mut g)
    }
    for (x, y, key, frames) in [
        (555., 970., Key::Tab(0), 39),
        (526., 388., Key::Inspect(2), 35),
        (77., 141., Key::Back, 23),
        (194., 680., Key::Inspect(20), 35),
        (360., 1286., Key::Buy, 32),
        (196., 1062., Key::Try(2), 30),
        (216., 1512., Key::Tab(1), 38),
        (607., 196., Key::Right, 39),
        (620., 406., Key::Trinkets, 30),
        (442., 1131., Key::Keepsake(2), 27),
        (505., 1512., Key::Tab(3), 48),
        (111., 576., Key::Location(3), 28),
        (593., 623., Key::Location(2), 43),
        (360., 1326., Key::Trail, 45),
        (315., 1094., Key::Sky(true), 39),
        (552., 1094., Key::Dread, 45),
        (652., 1510., Key::Tab(4), 54),
        (360., 1510., Key::Tab(2), 36),
        (360., 1220., Key::Ride, 35),
    ] {
        let v = V(x, y);
        assert_eq!(g.hit(v), Some(key));
        g.down(v);
        for _ in 0..4 {
            frame(&mut g)
        }
        g.up(v);
        for _ in 0..frames {
            frame(&mut g)
        }
    }
}
fn bracken() {
    use std::io::Write;
    let mut c = Canvas::new(720, 1600);
    let mut page = Page::new();
    let mut music = crate::sound::Music::new();
    let mut video = std::io::BufWriter::new(std::io::stdout().lock());
    let mut audio = std::io::BufWriter::new(std::fs::File::create("bracken.s16").unwrap());
    let mut frame = |g: &mut Game, i: usize| {
        g.update(1. / 30.);
        for e in g.cues.drain(..) {
            music.cue(e)
        }
        let mut buf = [0i16; 3200];
        music.render(&mut buf, if g.f.below { 5 } else { 2 });
        for x in buf {
            audio.write_all(&x.to_le_bytes()).unwrap()
        }
        page.draw(&mut c, g);
        if i % 8 == 0 {
            eprintln!(
                "{i} {:.0},{:.0} at {:.0},{:.0} {:.2} panic {:.2}",
                g.f.hero.0,
                g.f.hero.1,
                g.f.horse.at.0,
                g.f.horse.at.1,
                g.f.horse.high,
                g.f.horse.rear()
            );
        }
        if std::env::var_os("STILLS").is_some() {
            if i % 6 == 0 {
                std::fs::write(
                    format!("t{i}.raw"),
                    c.px.iter()
                        .flat_map(|v| v.to_le_bytes())
                        .collect::<Vec<u8>>(),
                )
                .unwrap();
            }
            return;
        }
        for row in c.px.chunks_exact(720) {
            let mut bytes = [0u8; 2880];
            for (a, p) in bytes.chunks_exact_mut(4).zip(row) {
                a.copy_from_slice(&p.to_le_bytes());
            }
            video.write_all(&bytes).unwrap();
        }
    };

    let mut g = Game::new(Save::default(), 91);
    g.act(Key::Ride);
    g.f.next = 50.;
    g.f.t.clock = 987;
    g.f.cool = 60.;
    for i in 0..600 {
        if i == 33 || i == 503 {
            let a = V(360., 1510.);
            g.down(a);
            g.up(a)
        }
        if i == 215 {
            let f = &mut g.f;
            f.spawn(1);
            let e = f.foes.last_mut().unwrap();
            e.born = 0.;
            e.p = f.hero + V(138., -64.);
            e.wait = 1.5;
        }
        if i == 262 {
            g.f.cool = 0.;
        }
        g.keys = match i {
            87..=115 => V(-1., -0.05),
            116..=137 => V(-0.3, -0.96),
            138..=166 => V(1., 0.26),
            167..=191 => V(0.15, 1.),
            192..=211 => V(0.85, -0.29),
            232..=248 => V(1., -0.41),
            _ => ZERO,
        };
        frame(&mut g, i);
    }
    let mut g = Game::new(Save::default(), 38);
    g.act(Key::Ride);
    let f = &mut g.f;
    f.next = 60.;
    f.cool = 60.;
    f.t.clock = 1100;
    f.horse = crate::horse::Horse::new(f.hero + crate::plant::BOOTS);
    f.horse.mounted = true;
    f.horse.high = 1.;
    for (j, k) in [3, 1].into_iter().enumerate() {
        f.spawn(k);
        let e = f.foes.last_mut().unwrap();
        e.p = f.hero + V(137. + j as f32 * 17., -82. + 139. * j as f32);
        e.dir = (f.hero - e.p).unit();
        e.wait = 2.1;
        e.born = 0.;
    }
    for i in 600..735 {
        if i == 633 {
            g.keys = V(1., 0.);
        }
        if i == 641 {
            g.keys = ZERO;
        }
        frame(&mut g, i);
    }
}

// Fixed-scale exposure comparison. Both drawings run through the same actor,
// reload progress, turn and projection used on the frontier.
fn twirl() {
    use crate::{
        cast::{actor, Actor},
        ink::*,
    };
    use std::f32::consts::TAU;
    use std::io::Write;
    let mut c = Canvas::new(960, 600);
    let mut video = std::io::BufWriter::new(std::io::stdout().lock());
    let base: Vec<u32> = (0..960 * 600)
        .map(|i| {
            let v = 191 + noise(i) % 28;
            0xff000000 + v * 0x10101
        })
        .collect();
    for tick in 0..300 {
        c.px.copy_from_slice(&base);
        let mut p = Pen::new(&mut c);
        p.script = true;
        p.etch = 2;
        p.l(480., 37., 479., 563., 1.2, G);
        for (x, id) in [(237., 4), (716., 16)] {
            let t = tick as f32 / 30.;
            p.text(x, 70., 39., 378., GUNS[id].name, K, 0., 1.5);
            let rotation = crate::graphite::smooth(2.43, 6.5, t) * TAU;
            let facing = V::dir(rotation);
            let side = facing.side();
            let load = (t - if t > 6.55 { 6.86 } else { 0.47 })
                / GUNS[id].reload
                / if t > 6.55 { 1.68 } else { 1. };
            let mut q = p.pose(x, 478., side * 3.02, 3.02, 0.);
            actor(
                &mut q,
                &Actor {
                    time: t,
                    weapon: id,
                    angle: facing.local_angle(),
                    reload: if load > 0. && load < 1. { load } else { 0. },
                    ..Default::default()
                },
            );

            p.l(x - 91., 482., x + 81., 481., 2., G);
        }
        p.word(
            480.,
            541.,
            22.,
            358.,
            if tick < 73 {
                "RELOAD"
            } else if tick < 198 {
                "TURN"
            } else {
                "SLOW REPLAY"
            },
            K,
        );
        for row in c.px.chunks_exact(960) {
            let mut bytes = [0u8; 3840];
            for (a, p) in bytes.chunks_exact_mut(4).zip(row) {
                a.copy_from_slice(&p.to_le_bytes())
            }
            video.write_all(&bytes).unwrap();
        }
    }
}

fn carry() {
    use crate::{
        cast::{actor, Actor},
        ink::*,
    };
    use std::io::Write;
    let mut c = Canvas::new(1440, 870);
    let base: Vec<u32> = (0..1440 * 870)
        .map(|i| 0xff000000 + (172 + noise(i) % 30) * 0x10101)
        .collect();
    let mut file = std::io::BufWriter::new(std::io::stdout().lock());
    for tick in 0..300 {
        c.px.copy_from_slice(&base);
        let mut p = Pen::new(&mut c);
        p.script = true;
        p.etch = 2;
        let t = tick as f32 / 30.;
        let angle = std::f32::consts::TAU * crate::graphite::smooth(0.55, 7., t);
        let v = V::dir(angle);
        for (i, id) in RACK.iter().copied().enumerate() {
            let x = 162. + (i % 4) as f32 * 360.;
            let y = 350. + (i / 4) as f32 * 434.;
            p.word(x, y + 44., 27., 309., GUNS[id].name, K);
            let age = (t - 7.16).rem_euclid(0.73);
            let age = if t < 7.16 { 9. } else { age };
            let run =
                crate::graphite::smooth(4.25, 4.82, t) * (1. - crate::graphite::smooth(6.5, 7.09, t));
            actor(
                &mut p.pose(x, y, v.side() * 2.06, 2.06, 0.),
                &Actor {
                    time: t,
                    angle: v.local_angle(),
                    run,
                    cycle: t * 10.,
                    weapon: id,
                    recoil: (1. - age * 5.2).max(0.),
                    flash_age: age,
                    variation: ((t - 7.16) / 0.73) as u32,
                    ..Default::default()
                },
            );
        }
        for line in c.px.chunks_exact(1440) {
            let mut row = [0; 5760];
            for (b, x) in row.chunks_exact_mut(4).zip(line) {
                b.copy_from_slice(&x.to_le_bytes());
            }
            file.write_all(&row).unwrap();
        }
    }
}

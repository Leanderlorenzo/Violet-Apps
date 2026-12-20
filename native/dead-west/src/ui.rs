//! One coordinate system for the printed controls and their touch areas.
use crate::dusk::{self, stroke, BONE, EMBER, FOG, PITCH};
use crate::{action::*, book::*, cast::*, game::*, ink::*, props::*, range::*, world};
use std::f32::consts::PI;
use violet::Canvas;
use Key as B;
pub struct Page {
    demo: Option<(Fight, u32)>,
    back: crate::land::Atlas,
    stock: Option<(i32, Vec<u32>)>,
}
impl Page {
    pub fn new() -> Self {
        Self {
            back: Default::default(),
            stock: None,
            demo: None,
        }
    }
    pub fn release(&mut self) {
        self.stock = None;
        self.demo = None;
        self.back = Default::default()
    }
    pub fn draw(&mut self, c: &mut Canvas, g: &mut Game) {
        let key = match g.scene {
            Scene::Cover => -31 - crate::camp::cache_key(g),
            Scene::Play => 1 + g.f.ground as i32,
            Scene::Store if g.panel != crate::game::Panel::Main => -36,
            Scene::Store => -3,
            Scene::Journal => -4,
            Scene::Arrival => -5,
            Scene::Options => -6,
            Scene::Abandon | Scene::Over => -7,
            Scene::Pause => -8,
            Scene::Pack if g.bag_page == 0 => -9,
            _ => -1,
        };
        if key > 0 {
            self.stock = None;
            self.back.paint(c, &g.f, g.save.motion);
        } else {
            let night = g
                .save
                .ticket
                .as_ref()
                .map_or(g.night_start, |t| (32 * 120..81 * 120).contains(&t.clock));
            let code =
                if key == 0 && g.save.horror && !g.save.ticket.as_ref().is_some_and(|t| t.midnight) {
                    -10
                } else if key == 0 && night {
                    -2
                } else {
                    key
                };
            if let Some((_, buf)) = self.stock.as_ref().filter(|(k, _)| *k == code) {
                c.px.copy_from_slice(buf);
            } else {
                if key <= -31 {
                    crate::etching::stock(c, -key - 31)
                } else {
                    dusk::plate(c, code);
                }
                self.stock = Some((code, c.px.to_vec()));
            }
        }
        g.buttons.clear();
        let mut p = Pen::new(c);
        if g.scene != Scene::Play {
            p.script = true;
            p.etch = if g.save.motion {
                1 + ((g.t * 6.) as u32 % 5) as u8
            } else {
                1
            };
            if !matches!(g.scene, Scene::Cover | Scene::Store) {
                p.wash = 4;
            }
        }
        let mut ui = Ui { g };
        ui.draw(&mut p);
        if ui.g.scene == Scene::Options {
            range_study(&mut self.demo, &mut p, ui.g);
        } else if ui.g.scene == Scene::Journal && (17..=27).contains(&ui.g.info) {
            let mut q = p.at(360. + ui.g.flip.powi(3) * 100., 624., 1.);
            q.wash = 0;
            turned_study(&mut self.demo, &mut q, ui.g);
        } else {
            self.demo = None
        }

        if let Some((s, left)) = ui.g.banner {
            let u = (left * 6.).min(1.).min((1.2 - left) * 12. + 0.15);
            let y = if ui.g.scene == Scene::Store {
                1275.
            } else {
                1514.
            };
            let mut q = p.at(360., y, u);
            q.wash = 0;
            q.solid("-236 -36 234 -38 235 37 -234 37 Z", PITCH);
            q.word(0., 0., 27., 375., s, W)
        }
        if ui.g.error {
            p.wash = 0;
            p.word(
                360.,
                1526.,
                22.,
                622.,
                "SAVE FAILED / THIS SESSION ONLY",
                EMBER,
            )
        }
        if g.scene != Scene::Play && g.scene != Scene::Options {
            for pix in c.px.iter_mut() {
                let v = (((*pix >> 16) & 255) + 2 * ((*pix >> 8) & 255) + (*pix & 255)) >> 2;
                *pix = 0xff000000 | v * 0x10101;
            }
            return;
        }
        let power = if g.scene == Scene::Play {
            1. - g.f.dark()
        } else {
            0.
        };
        let tones = paper_table(g.save.paper, power);
        let setting = g.scene == Scene::Options && g.effects == 4;
        let stride = c.w;
        let colour = (g.scene == Scene::Play
            && (g.save.print.dye != 0 || crate::carmine::red(g.f.marker)))
            || g.scene == Scene::Options;
        let crimson = colour && crate::carmine::red(g.save.marker);
        for pixel in c.px.iter_mut() {
            // The translucent fringe on light paper has a high green channel
            // even in a red wash. Don't cut it off midway through the fade.
            if colour && (crate::pulse::pigment(*pixel) || (crimson && crate::carmine::wash(*pixel))) {
                continue;
            }
            let g = (((*pixel >> 16) & 255) + 2 * ((*pixel >> 8) & 255) + (*pixel & 255)) >> 2;
            *pixel = tones[g as usize];
        }
        if setting {
            for j in 0..4 {
                let x = 128 + 155 * j;
                let swatch = paper_table(j as u8, 1.)[176];
                for y in 1311..1329 {
                    let x = x + (y - 1311) / 3;
                    for i in x - 38..x + 39 {
                        if i < stride && y * stride + i < c.px.len() {
                            c.px[y * stride + i] = swatch
                        }
                    }
                }
            }
        }
    }
}
// Dry marks trail beyond the brush, leaving the main label clear.
pub(crate) fn swipe(p: &mut Pen, width: f32, height: f32) {
    crate::etching::button(p, width, height);
}
fn panel(p: &mut Pen, w: f32, h: f32, dark: bool) {
    if dark {
        swipe(p, w, h);
        p.wash = 0;
    }
}
fn phase_icon(p: &mut Pen, night: bool, c: u32) {
    if night {
        p.solid("3 -23 Q -29 -3 17 15 C 0 35 -30 16 -25 -7 Q -21 -25 3 -23 Z M 14 -19 16 -12 23 -10 16 -8 14 0 12 -8 6 -10 12 -12 Z",c)
    } else {
        p.oval(0., 0., 12., 13., 0, 3.6, c);
        for i in 0..10 {
            let v = V::dir(i as f32 * 0.628);
            p.l(v.0 * 19., v.1 * 19., v.0 * 26., v.1 * 26., 3.4, c)
        }
    }
}
fn rule(p: &mut Pen, x0: f32, x1: f32, y: f32) {
    let m = (x0 + x1) * 0.5;
    for d in [-1., 1.] {
        stroke(
            p,
            (m, y),
            (m + d * (x1 - x0) * 0.48, y - 0.6),
            1.75,
            0.02,
            0xff626978,
        );
    }
}
fn big(p: &mut Pen, y: f32, s: &str, max: f32) {
    p.text(360., y, 56., max, s, K, 0., 1.57);
}
fn strip(p: &mut Pen, y: f32, s: &str) {
    p.word(360., y, 26., 461., s, 0xff414856);
}
fn drop_in(t: f32) -> f32 {
    let u = 1. - (t * 3.8).clamp(0., 1.);
    1. - u * u * (2.68 * u - 1.68)
}
fn health(p: &mut Pen, x: f32, y: f32, t: &Ticket, w: f32, pulse: f32) {
    let sc = (w / (t.max() as f32 * 47.)).min(1.16);
    for i in 0..t.max() {
        let mut q = p.pose(
            x + (i as f32 + 0.5) * sc * 47.,
            y,
            sc,
            sc,
            if i % 2 == 0 { -0.06 } else { 0.04 },
        );
        heart(
            &mut q.at(0., 0., if t.hp == i { 1. + pulse * 0.29 } else { 1. }),
            i < t.hp,
        )
    }
}
pub(crate) struct Ui<'a> {
    pub(crate) g: &'a mut Game,
}
impl Ui<'_> {
    pub(crate) fn zone(&mut self, k: Key, x: f32, y: f32, w: f32, h: f32) -> f32 {
        let g = &mut self.g;
        g.buttons.push(Button {
            key: k,
            origin: V(x, y),
            size: V(w, h.max(120.)),
        });
        if g.pressed == Some(k) {
            0.94
        } else if let Some((a, left)) = g.pulse {
            if a == k {
                1. + 0.043 * (left * 9.52).sin()
            } else {
                1.
            }
        } else {
            1.
        }
    }
    fn btn(&mut self, p: &mut Pen, k: Key, x: f32, y: f32, w: f32, s: &str, dark: bool) {
        let sc = self.zone(k, x, y, w + 13., 122.);
        let button_width = w.min((s.len() as f32 * 24. + 144.).max(204.));
        let mut q = p.at(x, y, sc);
        if dark {
            panel(&mut q, button_width, 89., true)
        }
        q.word(
            0.,
            0.,
            if dark { 39. } else { 29. },
            if dark { button_width * 0.69 } else { w - 49. },
            s,
            if dark && q.wash != 4 {
                PITCH
            } else if dark {
                W
            } else {
                G
            },
        )
    }
    pub(crate) fn round(&mut self, p: &mut Pen, k: Key, x: f32, y: f32, d: f32) {
        let sc = self.zone(k, x, y, 120., 122.);
        let mut q = p.at(x, y, sc);
        let col = if q.wash == 4 { K } else { BONE };
        let mut v = q.pose(0., 0., d, 1., 0.);
        stroke(&mut v, (-19., 0.), (19., 0.), 1.5, 4., col);
        stroke(&mut v, (18., 0.), (4., -14.), 5., 0.3, col);
        stroke(&mut v, (18., 0.), (5., 15.), 4.5, 0.3, col);
    }
    fn title(&mut self, p: &mut Pen, s: &str) {
        self.round(p, B::Back, 77., 148., -1.);
        crate::cinder::title(
            p,
            360.,
            148.,
            475.,
            48.,
            s,
            BONE,
            if self.g.save.motion { self.g.t } else { 0. },
        );
        rule(p, 41., 678., 229.)
    }
    fn draw(&mut self, p: &mut Pen) {
        use Scene::*;
        match self.g.scene {
            Growth => self.growth(p),
            Seals => self.seals(p),
            Discovery => self.discovery(p),
            Cover => crate::camp::home(self, p),
            Ranch => self.ranch(p),
            Guide => self.guide(p),
            Store => self.store(p),

            Journal => self.journal(p),
            Trinkets => crate::broadsheet::trinkets(self, p),
            Play => self.battle(p),
            Choice => self.choice(p),
            Pause => self.pause(p),
            Options => self.options(p),
            Abandon => self.abandon(p),
            Briefing => self.briefing(p),
            Over => self.over(p),
            Arrival => self.arrival(p),
            Pack => self.pack(p),
        }
    }
    fn briefing(&mut self, p: &mut Pen) {
        self.title(p, "CHALLENGES");
        let mut q = p.at(360., 437., 0.78);
        q.wash = 0;
        // A scratched moon, two turned profiles and a pair of eyes behind them.
        q.dot(0., 0., 196., BONE);
        for i in 0..37 {
            let y = (rnd(i * 7) - 0.5) * 292.;
            let x = (196. * 196. - y * y).sqrt();
            q.l(
                -x - 12.,
                y,
                -x + 73. * rnd(i + 18),
                y - 6.,
                0.72,
                0xff555558,
            );
        }
        for (x, h, role, d) in [(-135., 80., 4, 1.), (133., 102., 6, -1.)] {
            let mut v = q.pose(x, h, 3.3 * d, 3.3, 0.18 * d);
            v.ink("-4 33 0 19 4 3 M 0 19 15 12 29 10 M 0 19 17 19 33 17", 3.4);
            crate::revenant::down(&mut v, role, 0.31);
            crate::revenant::hat(&mut v, role)
        }
        let mut shade = q.at(0., -57. + (self.g.t * 2.).sin() * 3., 1.);
        for d in [-1., 1.] {
            let mut arm = shade.pose(0., 0., d, 1., 0.);
            for j in 0..3 {
                let y = 84. + j as f32 * 42.;
                let x = 111. + j as f32 * 38.;
                arm.path(
                    &format!("0 28 {x} -{y} {} 83 {x} -{} 14 51 Z", x + 76., y - 26.),
                    K,
                    2.,
                    K,
                )
            }
        }
        shade.solid(
            "-49 -28 Q -24 -92 22 -69 Q 56 -49 47 -2 38 47 13 97 11 53 -4 103 -18 52 -29 79 -46 33 Z",
            K,
        );
        for x in [-12., 12.] {
            shade.oval(x, 19., 5., 7., W, 0., W)
        }
        p.word(
            360.,
            649.,
            25.,
            594.,
            "FIVE WAVES   /   PALE TIDE IS ENDLESS",
            G,
        );
        for (key, y, title, detail) in [
            (
                B::Midnight,
                794.,
                "MIDNIGHT",
                "90% OUTLAWS. 10% SHADOWS. ALWAYS NIGHT.",
            ),
            (
                B::Horde,
                986.,
                "PALE TIDE",
                "85% TURNED   /   10% GANG   /   5% SHADOW",
            ),
            (
                B::Noon,
                1178.,
                "HIGH NOON",
                "NINE OUTLAWS AND ONE SHADOW AT SUNUP.",
            ),
            (
                B::Ambush,
                1370.,
                "DEAD RUN",
                "THE TURNED HUNT ALONGSIDE THE GANGS.",
            ),
        ] {
            rule(p, 78., 642., y - 91.);
            self.btn(p, key, 360., y, 615., title, true);
            p.word(360., y + 85., 25., 610., detail, K);
        }
    }
    fn guide(&mut self, p: &mut Pen) {
        self.title(p, "HOW TO PLAY");
        let t = self.g.t;
        for (i, (name, l1, l2)) in [
            ("MOVE", "DRAG ANYWHERE.", "CHANGE COURSE AS YOU GO."),
            ("LET GO", "STAND STILL TO FIRE", "AT THE NEAREST FOE."),
            ("RELOAD", "RUN OR TAP TO TOP UP.", "EMPTY? YOU AUTO RELOAD."),
        ]
        .iter()
        .enumerate()
        {
            let y = 385. + i as f32 * 257.;
            let mut q = p.at(150., y, 1.);
            shadow(&mut q, 0., 78., 61.);
            let run = if i == 1 { 0. } else { 1. };
            let f = (t * 1.17).fract();
            actor(
                &mut q.at(0., 76., 1.52),
                &Actor {
                    time: t,
                    run,
                    cycle: (t * 13.).floor() * 0.8,
                    angle: 0.,
                    recoil: if i == 1 { (1. - f * 5.).max(0.) } else { 0. },
                    reload: if i == 2 { f } else { 0. },
                    ..Actor::default()
                },
            );
            if i == 2 {
                arc(&mut q, 91., -PI, PI * f, 4., K)
            }
            p.left(296., y - 58., 38., 352., name, K);
            p.left(296., y + 6., 27., 379., l1, K);
            p.left(296., y + 51., 27., 379., l2, K);
            p.dash((57., y + 126.), (664., y + 124.), 19., 2.2, G)
        }
        p.word(
            360.,
            1119.,
            28.,
            626.,
            "TAP HEARTS TO PAUSE. TAP PAPER FOR MAP.",
            K,
        );
        p.word(
            360.,
            1187.,
            27.,
            620.,
            if cfg!(target_os = "macos") {
                "H OR MOUNT TO RIDE. H TO DISMOUNT."
            } else {
                "TAP MOUNT TO RIDE OR CALL YOUR HORSE."
            },
            K,
        );
        p.word(360., 1256., 24., 621., "BANK AT PERKS OR VISIT A RANCH.", K);
        self.btn(
            p,
            B::GuideNext,
            360.,
            1371.,
            568.,
            if self.g.from_help {
                "GOT IT"
            } else {
                "RIDE OUT"
            },
            true,
        )
    }
    fn ranch(&mut self, p: &mut Pen) {
        let id = self.g.ranch;
        crate::prairie::horizon(p, id, if self.g.save.motion { self.g.t } else { 0. });
        p.word(
            360.,
            145.,
            26.,
            469.,
            &format!("SHELTER   /   WAVE {}", self.g.f.t.wave),
            G,
        );
        p.text(
            360.,
            226.,
            55.,
            605.,
            crate::prairie::NAMES[id],
            K,
            0.,
            1.65,
        );
        let b = &self.g.f.bag;
        let has = b.coins + b.count() > 0;
        p.word(
            360.,
            827.,
            31.,
            635.,
            &format!(
                "{} GOLD IN BAG    /    {} BANKED",
                b.coins, self.g.save.coins
            ),
            K,
        );
        if has {
            self.btn(p, B::Deposit, 360., 945., 552., "BANK LOOT", true)
        } else {
            p.word(360., 944., 27., 583., "SADDLEBAG EMPTY", G)
        }
        rule(p, 80., 640., 1014.);
        self.btn(p, B::Shop, 360., 1091., 560., "ARMORY", false);
        self.btn(
            p,
            B::Rest,
            360.,
            1210.,
            599.,
            "BANK AND SAVE TO MENU",
            false,
        );
        self.btn(p, B::Ride, 360., 1381., 560., "RIDE OUT", true);
        p.word(
            360.,
            1466.,
            21.,
            598.,
            "LEAVE SHELTER AND RESUME THE FIGHT",
            G,
        );
    }
    fn store(&mut self, p: &mut Pen) {
        crate::bench::show(self, p)
    }
    fn journal(&mut self, p: &mut Pen) {
        self.title(p, "FIELD GUIDE");
        let t = self.g.t;
        let page = self.g.info.clamp(1, 29);
        for (x, index, name, on) in [
            (148., 1, "SHADOWS", page <= 16 || page >= 28),
            (360., 17, "TURNED", (17..22).contains(&page)),
            (572., 22, "PEOPLE", (22..=27).contains(&page)),
        ] {
            let scale = self.zone(B::GuidePage(index), x, 295., 206., 104.);
            p.word(x, 295., 27. * scale, 174., name, if on { K } else { G });
            if on {
                stroke(p, (x - 58., 323.), (x + 59., 319.), 3.6, 0.54, K);
            }
        }
        let k = match page {
            28 => 1,
            29 => 2,
            11 => 1,
            12 => 2,
            13 => 4,
            14 => 6,
            15 => 5,
            16 => 2,
            _ => page,
        };

        let mut q = p.at(360. + self.g.flip.powi(3) * 100., 624., 1.);
        q.wash = 0;
        if (17..=27).contains(&page) {
            shadow(&mut q, 0., 0., 74.);
        } else if k == 10 {
            crate::plant::specimen(&mut q.at(0., -81., 1.92), t);
        } else {
            shadow(&mut q, 0., 0., 85.);
            actor(
                &mut q.at(
                    0.,
                    0.,
                    if page == 28 {
                        1.63
                    } else if k >= 7 {
                        1.94
                    } else {
                        2.21
                    },
                ),
                &Actor {
                    kind: k,
                    variation: match page {
                        28 => 7,
                        29 => 5,
                        11 => 2,
                        12 => 4,
                        13..=16 => page as u32 + 78,
                        _ => 1,
                    },
                    time: t,
                    atk: if t % 3.1 < 1.34 {
                        (t % 3.1 / 1.34).powf(1.4)
                    } else {
                        0.
                    },
                    lunge: if (1.34..2.04).contains(&(t % 3.1)) {
                        ((t % 3.1 - 1.34) / 0.7).max(0.001)
                    } else {
                        0.
                    },
                    run: 0.2,
                    angle: 1.02 + 0.76 * (t * 0.87).sin(),
                    cycle: t * 6.,
                    ..Actor::default()
                },
            );
        }
        self.round(p, B::Left, 83., 541., -1.);
        self.round(p, B::Right, 637., 541., 1.);
        p.word(
            360.,
            764.,
            44.,
            485.,
            if page == 28 {
                "WIREWORM"
            } else if page == 29 {
                "BELLOWS"
            } else if (22..=27).contains(&page) {
                [
                    NAMES[17],
                    NAMES[18],
                    NAMES[19],
                    "THE DRIFTER",
                    "COAL ANNIE",
                    "THE CORONER",
                ][page - 22]
            } else {
                NAMES[if (17..=27).contains(&page) {
                    page + 3
                } else {
                    page
                }]
            },
            K,
        );
        p.word(
            360.,
            838.,
            26.,
            601.,
            [
                "",
                "ONE HOOK FOLLOWS THE OTHER.",
                "STEP BACK BEFORE THE PINCERS CLOSE.",
                "IT REACHES WIDE. IT HOOKS SIDEWAYS.",
                "DODGE THE OVERHEAD SCYTHES.",
                "TWO BITES. KEEP MOVING AFTER ONE.",
                "THE BELL SWINGS OUT BEFORE IT BITES.",
                "WATCH THE FRONT PAIR FOR A SWEEP.",
                "MOVE TWICE. THE SECOND HOOK IS LATE.",
                "EXPECT A SWEEP AFTER THE FIRST CUT.",
                "BACK AWAY WHEN THE PETALS OPEN.",
                "TINY, FAST, AND SHORT OF REACH.",
                "ITS SECOND BLADE FOLLOWS LATE.",
                "KILL HER TO BREAK THE PACK.",
                "WHEN IT FOLDS, STEP SIDEWAYS.",
                "AT NIGHT IT WAITS IN STONE SHADOWS.",
                "MOVE BEFORE THE SILK SETS.",
                "THE SHOULDERS DIP BEFORE THE GRAB.",
                "SHE REACHES FAR. STEP ASIDE.",
                "WHEN THE LAMP RISES, BACK AWAY.",
                "THE FIRST STEP IS A BLUFF.",
                "KEEP CLEAR OF THE WIDE SWING.",
                "EXPECT A SECOND SHOT.",
                "STEP OUTSIDE HER WIDE FAN.",
                "MOVE AS THE RING CLOSES.",
                "HE CIRCLES FAST AND FIRES IN PAIRS.",
                "SHE CLOSES IN BEFORE THE SPREAD.",
                "HE BACKS AWAY AND FIRES TWICE.",
                "TWO THRUSTS. SIDESTEP BOTH.",
                "BACK AWAY AS THE FANS OPEN.",
            ][page],
            K,
        );
        p.word(
            360.,
            910.,
            23.,
            536.,
            &format!(
                "{}  /  {} OF {}",
                if (22..=27).contains(&page) {
                    "OUTLAW"
                } else if (17..=27).contains(&page) {
                    "TURNED"
                } else if k == 10 {
                    "TRAP"
                } else if k >= 7 {
                    "BOSS"
                } else if matches!(k, 3 | 5) {
                    "NIGHT"
                } else {
                    "HUNTER"
                },
                if (22..=27).contains(&page) {
                    page - 21
                } else if (17..=27).contains(&page) {
                    page - 16
                } else if page >= 28 {
                    page - 11
                } else {
                    page
                },
                if (22..=27).contains(&page) {
                    6
                } else if (17..=27).contains(&page) {
                    5
                } else {
                    18
                }
            ),
            G,
        );
        rule(p, 62., 662., 981.);
        let s = &self.g.save;
        for (i, (s, v)) in [
            ("BEST WAVE", s.best),
            ("RIDES", s.runs),
            ("KILLS", s.total),
            ("BOSSES", s.bosses),
        ]
        .iter()
        .enumerate()
        {
            let x = 127. + i as f32 * 154.;
            p.word(x, 1051., 22., 126., s, G);
            p.word(x, 1113., 40., 135., &v.to_string(), K)
        }
        rule(p, 62., 662., 1184.);
        self.btn(p, B::Help, 360., 1292., 542., "HOW TO PLAY", true);
        self.btn(p, B::Options, 360., 1422., 542., "SETTINGS", false)
    }

    fn battle(&mut self, p: &mut Pen) {
        let f = &self.g.f;
        crate::action::reload_mark(p, f, self.g.save.motion);
        let y = if cfg!(target_os = "macos") { 58. } else { 104. };
        p.wash = if f.dark() > 0.54 { 3 } else { 0 };
        p.script = true;
        health(p, 23., y, &f.t, 396., f.hurt);
        let pulse = if self.g.save.motion {
            ((f.combo - 1.95) / 0.23).clamp(0., 1.)
        } else {
            0.
        };
        for (x, n, heart) in [(444., f.bag.coins, false), (600., self.g.save.hearts, true)] {
            let mut q = p.at(x, y, 1. + pulse * 0.12);
            if heart {
                dark_heart(&mut q);
            } else {
                coin(&mut q.at(0., 0., 1.42));
            }
            let amount = n.to_string();
            let font = if heart { 28. } else { 36. };
            for dx in [-1.55, 1.55] {
                q.left(27. + dx, 0., font, 83., &amount, W);
            }
            q.left(27., 0., font, 83., &amount, K);
        }
        let wave = if f.t.horde {
            format!(
                "TIDE {}   /   {} LEFT",
                f.t.wave,
                f.pending + f.foes.len() as u32
            )
        } else if f.t.ambush {
            format!(
                "{} {} OF 5   /   {} LEFT",
                if f.t.midnight {
                    "MIDNIGHT"
                } else if f.t.noon {
                    "HIGH NOON"
                } else {
                    "DEAD RUN"
                },
                f.t.wave,
                f.pending + f.foes.len() as u32
            )
        } else {
            format!(
                "STAGE {}   /   WAVE {} OF 10",
                (f.t.wave - 1) / 10 + 1,
                (f.t.wave - 1) % 10 + 1
            )
        };
        let swatch = if f.t.ambush || f.t.horde { 307. } else { 474. };
        let mut strip = p.pose(21., y + 50., swatch / 485., 1., -0.002);
        strip.solid("-6 -17 92 -19 272 -15 336 -17 482 -18 476 -12 492 -10 484 4 487 11 471 11 478 16 326 17 282 14 13 18 -4 16 5 10 -9 9 -3 2 -7 -7 5 -10 Z",0xffeeeef0);
        for d in [-1.3, 1.3] {
            p.left(29. + d, y + 50., 22., 284., &wave, W)
        }
        p.left(29., y + 50., 22., 284., &wave, K);
        if !f.t.ambush && !f.t.horde {
            let left = if f.boss > 0 {
                NAMES[f.boss].to_string()
            } else {
                format!("{} LEFT", f.pending + f.foes.len() as u32)
            };
            for dx in [-1., 1., 0.] {
                p.left(
                    336. + dx,
                    y + 50.,
                    22.,
                    154.,
                    &left,
                    if dx == 0. { K } else { W },
                );
            }
        }
        p.wash = 0;
        if f.caught.is_none() {
            if f.below {
                crate::basin::plan(&mut p.at(602., y + 132., 0.32), f);
            } else {
                crate::prairie::compass(p, f, y + 119.);
            }
            if f.horse_ready() {
                let mut q = p.at(360., 1510., 1.);
                q.path(
                    "-132 -31 -80 -35 125 -33 137 24 82 34 -130 31 Z",
                    PITCH,
                    1.7,
                    BONE,
                );
                q.stroke("-106 21 -104 10 -120 0 -104 -13 -105 -22 -93 -16 Q -75 -14 -73 18 M -104 10 -92 5 -87 20 M -103 -4 -101 -5",3.,BONE);
                let h = f.horse;
                q.word(19., 0., 25., 185., h.command(f), BONE);
                if h.bolt > 0. || h.aboard() || h.energy < 0.99 {
                    let e = if h.bolt > 0. {
                        1. - h.bolt / 8.
                    } else {
                        h.energy
                    };
                    q.l(-122., 48., 122., 48., 13., PITCH);
                    q.l(-122., 48., 122., 48., 7., 0xff616066);
                    q.l(-122., 48., -122. + 244. * e, 48., 7., BONE);
                    for i in 1..5 {
                        let x = -122. + 48.8 * i as f32;
                        q.l(x, 41., x, 54., 2., PITCH);
                    }
                    if h.spent && h.mounted {
                        q.word(0., -57., 19., 214., "WINDED", PITCH)
                    }
                }
            }
            if let Some(e) = crate::basin::guardian(f) {
                let mut q = p.at(246., y + 115., 1.);
                q.path("-206 -19 202 -24 211 22 -200 23 Z", PITCH, 1.5, BONE);
                q.word(-119., 0., 23., 151., "KEEPER", BONE);
                q.l(-31., 0., 183., -1., 5., 0xff555459);
                q.l(-31., 0., -31. + 214. * e.hp / e.max, -1., 7., BONE)
            }
            if crate::basin::bar(f) {
                for (x, name, price, full) in [
                    (204., "TONIC", 4, f.t.hp >= f.t.max()),
                    (
                        516.,
                        "OATS",
                        2,
                        f.horse.energy >= 0.99 || f.bag.opened.contains(&crate::horse::LOST),
                    ),
                ] {
                    let mut q = p.at(x, 1372., 1.);
                    q.path("-143 -42 143 -43 146 40 -145 44 Z", PITCH, 2., BONE);
                    q.word(0., -15., 23., 244., name, BONE);
                    let desc = if full {
                        if x > 360. && f.bag.opened.contains(&crate::horse::LOST) {
                            "LOST"
                        } else {
                            "FULL"
                        }
                    } else if f.bag.coins < price {
                        "NEED GOLD"
                    } else if price == 4 {
                        "+1 LIFE   4 GOLD"
                    } else {
                        "STAMINA   2 GOLD"
                    };
                    q.word(0., 17., 18., 245., desc, BONE)
                }
            } else if crate::basin::gate(f).is_some() {
                let mut q = p.at(360., 1372., 1.);
                q.path("-196 -44 187 -49 195 38 -193 45 Z", PITCH, 2., BONE);
                q.word(
                    0.,
                    0.,
                    30.,
                    341.,
                    if f.below { "CLIMB OUT" } else { "ENTER MINE" },
                    BONE,
                )
            } else if self.g.shelter().is_some() {
                let mut q = p.pose(360., 1372., 1., 1., -0.015);
                q.wash = 0;
                q.solid("-167 -31 Q -26 -40 165 -35 160 -23 174 -21 163 28 Q 36 39 -168 33 -161 20 -174 22 Z",PITCH);
                q.l(-153., 36., 151., 31., 2., PITCH);
                q.stroke("-142 0 -123 -18 -105 -1 M -136 -4 -136 13 -111 13 -111 -6 M -126 13 -126 2 -120 2 -120 13",3.,BONE);
                q.word(24., 0., 25., 225., "ENTER RANCH", BONE);
            }
            if let Some(a) = crate::perch::approach(f) {
                let mut q = p.pose(360., self.g.visit_y(), 1., 1., -0.022);
                q.path("-244 -43 237 -39 251 38 -237 47 Z", PITCH, 2., FOG);
                q.word(
                    0.,
                    1.,
                    28.,
                    428.,
                    &format!("VISIT   /   {}", crate::perch::entry(a).0),
                    BONE,
                );
            }
        }
    }
    fn choice(&mut self, p: &mut Pen) {
        let wave = self.g.f.t.wave;
        strip(p, 170., &format!("WAVE {wave} CLEAR"));
        big(
            p,
            293.,
            if wave % 3 == 0 {
                "CHOOSE A PERK"
            } else {
                "TRAIL CLEAR"
            },
            564.,
        );
        let f = &self.g.f;
        health(p, 109., 411., &f.t, 265., 0.);
        coin(&mut p.at(474., 411., 1.32));
        let sum = f.bag.coins.to_string();
        p.left(510., 411., 29., 113., &sum, K);
        if wave % 3 != 0 {
            let stage = wave / 10;
            crate::cinder::title(p, 360., 675., 455., 71., "BOSS DOWN", K, 0.);
            p.word(
                360.,
                817.,
                30.,
                520.,
                &format!("RIDING TO {}", LAND[(stage % 3) as usize]),
                K,
            );
            let left = 1. - (self.g.age / 3.6).min(1.);
            p.l(130., 919., 590., 919., 2., G);
            p.l(130., 919., 130. + 460. * left, 918., 8., K);
            if self.g.can_bank() {
                p.word(360., 1087., 25., 576., "BANK AND RETURN TO SAVE HERE", G);
            }
        } else {
            for i in 0..3 {
                let index = self.g.hand[i];
                let (name, details, _) = if index >= 23 {
                    let (title, detail) = PATHS[index - 23];
                    (title, detail, 1)
                } else if index < 20 {
                    CARDS[index]
                } else {
                    (
                        "GOLD RUSH",
                        ["4 EXTRA COINS", "6 EXTRA COINS", "9 EXTRA COINS"][index - 20],
                        0,
                    )
                };
                let y = 609. + i as f32 * 253.;
                let scale = self.zone(B::Pick(i), 360., y, 634., 226.)
                    * if self.g.save.motion {
                        drop_in(self.g.age - 0.065 * i as f32)
                    } else {
                        1.
                    };
                if scale < 0.01 {
                    continue;
                }
                let mut q = p.at(360., y, scale);
                rule(&mut q, -302., 305., 108.);
                q.ink("273 -17 291 -1 274 16", 3.6);
                let t = if self.g.save.motion {
                    self.g.age + i as f32 * 0.27
                } else {
                    0.
                };
                if index >= 23 {
                    let base = FORKS[(index - 23) / 2];
                    trick(&mut q.at(-211., 0., 0.88), base, t);
                    q.left(
                        -111.,
                        -82.,
                        19.,
                        342.,
                        &format!(
                            "{} II   /   {}",
                            CARDS[base].0,
                            if index % 2 == 1 { "A" } else { "B" }
                        ),
                        G,
                    );
                } else {
                    trick(&mut q.at(-211., 0., 1.), index, t);
                }
                q.left(-111., -33., 35., 338., name, K);
                q.left(-111., 38., 25., 352., details, K);
                if FORKS.contains(&index) && self.g.f.t.buffs[index] < 2 {
                    q.left(
                        -111.,
                        -81.,
                        18.,
                        360.,
                        if self.g.f.t.buffs[index] == 0 {
                            "RANK II UNLOCKS TWO PATHS"
                        } else {
                            "RANK II   /   TWO PATHS OPEN"
                        },
                        G,
                    );
                } else if index < 20 && self.g.f.t.buffs[index] > 0 {
                    q.left(
                        -108.,
                        -77.,
                        15.,
                        202.,
                        &format!("RANK {}", self.g.f.t.buffs[index] + 1),
                        G,
                    )
                }
            }
        }
        let f = &self.g.f;
        if f.prize != 0 {
            p.word(
                360.,
                471.,
                22.,
                545.,
                if f.prize == 2 {
                    "BLACK SPUR   /   +25% DAMAGE   /   +1 HEART"
                } else {
                    "BOSS BOUNTY   /   +10 GOLD   /   +1 HEART"
                },
                K,
            );
        }
        let next = if f.t.curse {
            "NEXT WAVE   /   NIGHTMARE".to_string()
        } else if f.t.horde {
            format!("PALE TIDE   /   WAVE {}", wave + 1)
        } else if f.t.ambush {
            format!("NEXT UP   /   {} OF 5", wave + 1)
        } else if wave % 10 == 0 {
            format!("NEXT STOP / {}", LAND[(wave / 10 % 3) as usize])
        } else if wave % 10 == 9 {
            format!("SHOWDOWN / {}", NAMES[7 + (wave / 10 % 3) as usize])
        } else {
            format!("NEXT UP / WAVE {}", wave + 1)
        };
        p.word(360., 1318., 27., 581., &next, K);
        if self.g.can_bank() {
            self.btn(p, B::Pack, 93., 1432., 126., "BAG", false);
            if self.g.f.bag.coins > 0 {
                self.btn(p, B::Deposit, 278., 1432., 236., "BANK GOLD", false)
            } else {
                p.word(278., 1432., 23., 182., "BANKED", G);
            }
            self.btn(p, B::Camp, 546., 1432., 283., "BANK + RETURN", true);
        } else {
            self.btn(p, B::Pack, 172., 1432., 284., "SADDLEBAG", false);
            if self.g.f.bag.coins > 0 {
                self.btn(p, B::Deposit, 496., 1432., 346., "BANK GOLD", true)
            } else {
                p.word(496., 1432., 26., 319., "GOLD BANKED", G);
            }
        }
    }
    fn pause(&mut self, p: &mut Pen) {
        let f = &self.g.f;
        let t = &f.t;
        let place = if t.horde {
            "PALE TIDE"
        } else if t.midnight {
            "MIDNIGHT"
        } else if t.noon {
            "HIGH NOON"
        } else if t.ambush {
            "DEAD RUN"
        } else {
            LAND[f.region()]
        };
        strip(p, 126., &format!("{place}   /   WAVE {}", t.wave));
        big(p, 220., "PAUSED", 416.);
        let count = f.bag.count();
        let cash = f.bag.coins;
        let hand = if self.g.save.motion { self.g.t } else { 0. };
        p.wash = 0;
        crate::dirt::cast(p, V(183., 618.), 2.62, 1, 52, 0., 1.);
        actor(
            &mut p.at(163., 618., 2.55),
            &Actor {
                time: hand,
                costume: crate::posse::dress(f.rider),
                weapon: t.gun,
                mods: t.mods,
                angle: 0.27,
                ..Actor::default()
            },
        );
        p.wash = 4;
        health(p, 334., 390., t, (t.max() as f32 * 45.).min(300.), 0.);
        p.left(335., 477., 31., 305., t.stat().name, K);
        p.left(
            335.,
            552.,
            23.,
            300.,
            &format!("{} GOLD BANKED", self.g.save.coins),
            G,
        );
        let sc = self.zone(B::Continue, 360., 781., 610., 148.);
        p.wash = 0;
        let mut button = p.at(360., 781., sc);
        swipe(&mut button, 428., 101.);
        button.text(0., 0., 44., 260., "RESUME", PITCH, 0., 1.83);
        p.wash = 4;
        let (target, dist) = crate::trail::closest(&self.g.f);
        for (i, (key, label, note)) in [
            (
                B::Pack,
                "SADDLEBAG",
                match (cash, count) {
                    (0, 0) => "EMPTY".to_string(),
                    (g, 0) => format!("{g} GOLD"),
                    (g, 1) => format!("{g} GOLD   /   1 ITEM"),
                    (g, n) => format!("{g} GOLD   /   {n} ITEMS"),
                },
            ),
            (
                B::Atlas,
                "MAP",
                format!(
                    "{}   /   {} PACES",
                    target,
                    (dist.len() / 20.).ceil() as i32
                ),
            ),
            (B::Options, "SETTINGS", String::new()),
        ]
        .iter()
        .enumerate()
        {
            let y = 947. + i as f32 * 131.;
            let sc = self.zone(*key, 360., y, 623., 125.);
            let mut icon = p.at(97., y, sc);
            match i {
                0 => {
                    icon.ink("-20 -12 -19 14 -15 18 17 18 20 -12 -20 -12", 3.1);
                    icon.ink(
                        "-20 -10 -15 1 14 1 20 -11 M -9 -12 -7 -20 8 -20 10 -12 M -2 -2 -2 7 3 7 3 -2",
                        2.8,
                    );
                }
                1 => {
                    icon.ink("-20 -14 -6 -20 7 -14 20 -19 20 14 6 20 -6 14 -20 20 -20 -14 M -6 -20 -6 14 M 7 -14 6 20",2.9);
                }
                _ => {
                    for j in 0..3 {
                        let h = j as f32 * 14. - 14.;
                        let x = [6., -9., 3.][j];
                        icon.line((-19., h), (x - 4., h), 2.7, K);
                        icon.line((x + 4., h), (20., h), 2.7, K);
                        icon.ring(x, h, 4.3, 2.4, K);
                    }
                }
            }
            p.left(150., y, 30. * sc, 209., label, K);
            p.text(583., y, 22., 208., note, G, 1., 1.36);
            p.at(631., y, 1.).ink("-9 -14 6 0 -8 13", 3.6);
            rule(p, 68., 653., y + 62.);
        }
        let sc = self.zone(B::Abandon, 360., 1391., 565., 132.);
        p.word(360., 1370., 31. * sc, 466., "END RIDE", K);
        p.word(
            360.,
            1437.,
            21.,
            586.,
            if cash + count == 0 {
                "RETURN TO THE MAIN MENU"
            } else {
                "UNBANKED LOOT WILL BE LOST"
            },
            G,
        );
    }
    fn options(&mut self, p: &mut Pen) {
        self.title(p, "SETTINGS");
        let tab = self.g.effects;
        let mut pref = self.g.save.print;
        pref.dye = crate::carmine::dye(self.g.save.marker, pref.dye);
        let marker = self.g.save.marker;
        let style = self.g.save.style;
        let muzzle = self.g.save.muzzle;
        let mix = self.g.save.mix;
        let paper = self.g.save.paper;
        let people_ink = self.g.save.people_ink;
        let spatter = if crate::carmine::red(self.g.save.marker) {
            255
        } else {
            self.g.save.spatter
        };
        let sound = self.g.save.audio;
        // The brush strip above the controls is the actual single-shot simulation.
        let mut row =
            |p: &mut Pen, y: f32, items: &[&str], active: u8, kind: fn(u8) -> B, start: u8| {
                let w = 622. / items.len() as f32;
                for (j, label) in items.iter().enumerate() {
                    let i = j as u8 + start;
                    let x = 49. + (j as f32 + 0.5) * w;
                    let on = i == active;
                    let sc = self.zone(kind(i), x, y, w - 3., 113.);
                    let mut q = p.at(x, y, sc);
                    panel(&mut q, w - 11., 74., on);
                    q.word(
                        0.,
                        0.,
                        if items.len() == 2 { 32. } else { 27. },
                        w - 27.,
                        label,
                        if on { K } else { G },
                    );
                }
            };
        row(
            p,
            298.,
            &["HITS", "FLASH", "TRAILS", "SOUND", "INK"],
            tab,
            B::Effects,
            0,
        );
        if tab == 3 {
            p.word(
                360.,
                695.,
                24.,
                578.,
                if sound {
                    "TAP TO LISTEN AND SELECT"
                } else {
                    "SOUND IS OFF"
                },
                G,
            );
            let labels = [
                ("CANYON", "OPEN AIR AND DISTANT ECHOES"),
                ("DRY WOOD", "CLOSE, SHORT AND SHARP"),
                ("ABYSS", "LOW THUNDER WITH A LONG DECAY"),
            ];
            for (i, (name, hint)) in labels.iter().enumerate() {
                let y = 809. + 164. * i as f32;
                let on = i as u8 == mix;
                rule(p, 62., 657., y - 82.);
                let scale = self.zone(B::Mix(i as u8), 360., y, 614., 149.);
                let mut q = p.at(360., y, scale);
                let mut icon = q.at(-229., 0., 1.);
                if i == 0 {
                    icon.solid("-48 33 -44 13 -36 9 -32 -12 -27 -12 -26 -31 -10 -32 -9 -20 -5 -18 -7 3 0 16 4 29 Z M 7 30 16 10 22 -16 38 -15 40 0 51 27 Z",K);
                    icon.stroke("-26 -18 -27 2 -35 20 M 31 -9 26 11", 2., BONE);
                    icon.ring(8., -28., 9., 2., K);
                    icon.stroke("-42 37 27 33 -3 39", 2., K);
                } else if i == 1 {
                    icon.shape(
                        "-31 33 -43 21 -40 -8 -5 -35 20 -32 39 -15 39 8 5 34 Z",
                        K,
                        2.,
                    );
                    icon.oval(-16., 11., 25., 24., BONE, 2., K);
                    icon.stroke("-1 12 Q -3 -7 -20 -4 Q -36 1 -29 15 Q -24 30 -10 21 Q -4 14 -14 6 -19 8 M -38 2 -25 6 M 0 28 -12 14",2.,K);
                    icon.stroke(
                        "-22 -15 -5 -28 M -8 -15 12 -26 M 9 1 32 -15 M 16 12 29 1",
                        2.,
                        BONE,
                    );
                } else {
                    icon.solid("-46 -29 Q 1 -43 46 -26 21 -12 4 42 -8 21 -22 7 Z", K);
                    icon.stroke("-51 -20 -32 0 -26 11 M 50 -16 30 7 18 31", 2., K);
                    icon.oval(-8., -11., 3.5, 5., BONE, 0., 0);
                    icon.oval(7., -13., 3., 4.5, BONE, 0., 0);
                }
                q.left(-143., -18., 35., 343., name, K);
                q.left(-143., 31., 21., 366., hint, G);
                if on {
                    q.ink("238 -1 251 15 283 -23 M 248 12 278 -22", 5.);
                }
            }
            rule(p, 62., 657., 1219.);
            self.btn(
                p,
                B::Toggle,
                360.,
                1313.,
                457.,
                if sound { "MUTE SOUND" } else { "ENABLE SOUND" },
                false,
            );
        } else if tab == 4 {
            p.word(360., 698., 26., 490., "SPLASH COLOUR", G);
            row(
                p,
                818.,
                &["BLACK", "OXBLOOD", "SCARLET", "PLUM"],
                pref.dye,
                B::Dye,
                0,
            );
            for i in 0..4 {
                let mut q = p.at(126.75 + i as f32 * 155.5, 754., 1.);
                q.wash = 0;
                let (base, lip) = crate::pulse::PIGMENT[i];
                q.path(
                    "-35 -3 -19 -4 -25 -7 18 -5 34 -8 22 -3 39 -1 9 3 21 5 -26 6 -13 2 -37 3 Z",
                    base,
                    if i == 0 { 1.1 } else { 0. },
                    G,
                );
                q.stroke("-24 1 9 -1 27 -3", 2.8, lip);
            }
            p.word(360., 896., 24., 478., "HIT SPLASH", G);
            row(p, 962., &["FAN", "JET", "BLOT"], spatter, B::Spatter, 0);
            p.word(360., 1041., 24., 560., "SPLATTER ON PEOPLE", G);
            row(
                p,
                1107.,
                &["LIGHT", "MEDIUM", "FULL"],
                people_ink,
                B::PeopleInk,
                0,
            );
            p.word(360., 1185., 24., 540., "DAYLIGHT PAPER", G);
            row(
                p,
                1244.,
                &["ASH", "DUST", "CLAY", "UMBER"],
                paper,
                B::Paper,
                0,
            );
        } else if tab == 0 {
            p.word(360., 678., 24., 470., "HIT MARK", G);
            row(
                p,
                755.,
                &crate::pulse::MARKERS[..crate::carmine::FIRST as usize],
                marker,
                B::Marker,
                0,
            );
            p.word(360., 989., 24., 470., "CLASSIC SPLASH", G);
            row(p, 1052., &["FAN", "JET", "BLOT"], spatter, B::Spatter, 0);
            p.word(360., 1125., 24., 420., "BODY REACTION", G);
            row(p, 1194., &["BUCKLE", "ECHO", "FLASH"], style, B::Ink, 0);
            p.word(360., 813., 21., 468., "WET INK", G);
            for i in 0..crate::carmine::COUNT {
                let k = crate::carmine::FIRST + i;
                let x = 110. + i as f32 * 125.;
                let sc = self.zone(B::Marker(k), x, 897., 121., 129.);
                let mut q = p.at(x, 897., sc);
                let on = marker == k;
                panel(&mut q, 115., 113., on);
                q.word(
                    0.,
                    35.,
                    24.,
                    94.,
                    crate::pulse::MARKERS[k as usize],
                    if on { K } else { G },
                );
                crate::carmine::swatch(&mut q.at(-14., -17., 0.59), k, pref.dye);
            }
        } else if tab == 1 {
            p.word(360., 674., 24., 500., "MUZZLE FLASH", G);
            for k in 0..3 {
                row(
                    p,
                    741. + k as f32 * 113.,
                    &FLAMES[k * 4..k * 4 + 4],
                    muzzle,
                    B::Flame,
                    k as u8 * 4,
                )
            }
            p.word(360., 1059., 24., 490., "HOLD", G);
            row(
                p,
                1127.,
                &["QUICK", "LONG", "LINGER"],
                pref.hold,
                B::Hold,
                0,
            );
            p.word(360., 1262., 24., 525., "CHANGE THE BULLET IN TRAILS", G);
        } else {
            p.word(360., 701., 26., 490., "FLIGHT", G);
            row(
                p,
                791.,
                &["BY GUN", "COMET", "SPLIT", "CHALK"],
                pref.trail,
                B::Tail,
                0,
            );
            row(
                p,
                917.,
                &["DASH", "BRAID", "RINGS", "BARBS"],
                pref.trail,
                B::Tail,
                4,
            );
            rule(p, 70., 650., 1004.);
            p.word(360., 1085., 26., 487., "INTENSITY", G);
            row(
                p,
                1182.,
                &["FAINT", "MEDIUM", "BLAZING"],
                pref.power,
                B::Strength,
                0,
            );
            p.word(
                360.,
                1310.,
                23.,
                515.,
                "CHANGES THE LENGTH AND BRIGHTNESS",
                G,
            );
        }
        if tab == 0 {
            rule(p, 70., 650., 1250.);
            for (i, (k, name, on)) in [
                (B::Toggle, "SOUND", self.g.save.audio),
                (B::Motion, "SHAKE", self.g.save.motion),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 196. + 328. * i as f32;
                let sc = self.zone(k, x, 1320., 300., 116.);
                let mut q = p.at(x, 1320., sc);
                q.left(-119., 0., 27., 125., name, K);
                let mut v = q.at(74., 0., 1.);
                panel(&mut v, 108., 65., on);
                v.word(
                    0.,
                    0.,
                    25.,
                    80.,
                    if on { "ON" } else { "OFF" },
                    if on { K } else { G },
                )
            }
        }
        self.btn(p, B::Back, 360., 1455., 539., "DONE", true)
    }
    fn arrival(&mut self, p: &mut Pen) {
        let f = &self.g.f;
        let level = (f.t.wave - 1) / 10 + 1;
        strip(p, 166., "NEXT STOP");
        big(p, 293., LAND[f.region()], 459.);
        p.wash = 0;
        crate::stop::scene(p, self.g.age, level);
        p.wash = 4;
        p.word(
            360.,
            1400.,
            29.,
            526.,
            &format!("STAGE {level}   /   WAVE {}", f.t.wave),
            BONE,
        )
    }
    fn pack(&mut self, p: &mut Pen) {
        self.title(
            p,
            ["SADDLEBAG", "LOADOUT", "TRAIL MAP"][self.g.bag_page as usize],
        );
        if self.g.bag_page == 2 {
            if !self.g.f.below {
                let sc = self.zone(B::FindRanch, 607., 147., 169., 116.);
                p.word(607., 148., 24. * sc, 131., "RANCH", K);
            }
            for (pos, key) in crate::trail::chart(p, &self.g.f, self.g.t) {
                self.g.buttons.push(crate::game::Button {
                    origin: pos,
                    key,
                    size: V(84., 86.),
                });
            }
            if !self.g.f.below {
                self.round(p, B::Left, 81., 1114., -1.);
                self.round(p, B::Right, 639., 1114., 1.);
            } else {
                p.word(360., 1142., 28., 572., "RINGS MARK GOLD CARTS", K)
            }
            if self.g.pack_origin == Scene::Pause {
                self.btn(p, B::Map, 201., 1430., 336., "SADDLEBAG", false);
                self.btn(p, B::Continue, 539., 1430., 283., "RESUME", true);
            } else {
                self.btn(p, B::Map, 360., 1430., 504., "SADDLEBAG", true);
            }
            return;
        }
        if self.g.bag_page == 0 {
            self.loot(p);
            self.btn(p, B::Gear, 149., 1430., 220., "GEAR", false);
            self.btn(p, B::Map, 371., 1430., 180., "MAP", false);
            self.btn(p, B::Back, 570., 1430., 180., "BACK", true);
            return;
        }
        let t = &self.g.f.t;
        let stat = t.stat();
        p.word(360., 312., 35., 595., stat.name, K);
        p.word(
            360.,
            385.,
            23.,
            594.,
            &format!(
                "{:.0} HIT / {} SHOTS / {:.2} S RELOAD",
                stat.dmg, stat.cap, stat.reload
            ),
            G,
        );
        let mut x = 0;
        for i in 0..8 {
            if t.mods & (1 << i) != 0 {
                let pos = 130. + x as f32 * 155.;
                part(&mut p.at(pos, 483., 1.22), i);
                p.word(pos, 545., 21., 137., PARTS[i].0, K);
                x += 1
            }
        }
        if x == 0 {
            p.word(360., 492., 27., 550., "NO ATTACHMENTS", G)
        }
        rule(p, 57., 666., 602.);
        p.word(360., 674., 32., 503., "TRAIL PERKS", K);

        let mut count = 0;
        for i in 0..20 {
            if t.buffs[i] == 0 {
                continue;
            }
            let x = 61. + (count % 2) as f32 * 322.;
            let y = 754. + (count / 2) as f32 * 63.;
            perk(&mut p.at(x + 16., y, 0.79), i, self.g.t);
            let name = (0..PATHS.len())
                .find(|&n| FORKS[n / 2] == i && t.path(n))
                .map_or(CARDS[i].0, |n| PATHS[n].0);
            p.left(x + 53., y, 22., 193., name, K);
            p.word(x + 267., y, 22., 39., &t.buffs[i].to_string(), G);
            count += 1
        }
        if count == 0 {
            p.word(360., 970., 26., 557., "A PERK EVERY THIRD WAVE.", G)
        }
        self.btn(p, B::Gear, 360., 1430., 504., "SADDLEBAG", true)
    }
    fn loot(&mut self, p: &mut Pen) {
        let f = &self.g.f;
        let b = &f.bag;
        for (x, label, total) in [
            (199., "CARRIED", b.coins),
            (521., "BANKED", self.g.save.coins),
        ] {
            p.word(x, 297., 23., 234., label, G);
            p.word(x, 383., 39., 263., &format!("{total} GOLD"), K);
        }
        p.line((359., 282.), (361., 411.), 1.4, G);
        rule(p, 54., 666., 470.);
        let mut n = 0;
        for i in 0usize..GUNS.len() + PARTS.len() {
            let part_id = i.saturating_sub(GUNS.len());
            let name = if i < GUNS.len() {
                if b.guns & (1 << i) == 0 {
                    continue;
                }
                GUNS[i].name
            } else {
                if b.parts & (1 << part_id) == 0 {
                    continue;
                }
                PARTS[part_id].0
            };
            let x = 95. + (n % 2) as f32 * 317.;
            let y = if b.count() < 9 && f.t.trinkets == 0 {
                603. + (n / 2) as f32 * 86.
            } else {
                504. + (n / 2) as f32 * 29.
            };
            if i < GUNS.len() {
                gun(&mut p.at(x - 11., y, 1.13), i, 0., 0)
            } else {
                part(&mut p.at(x, y, 0.86), part_id)
            }
            p.left(x + 52., y, 23., 177., name, K);
            n += 1;
        }
        if n > 0 && n < 9 && f.t.trinkets == 0 {
            p.word(360., 520., 22., 470., "UNBANKED GEAR", G);
            if n <= 4 {
                let mut q = p.at(360., 848., 1.85);
                q.wash = 0;
                crate::trail::box_art(&mut q, 0, 1.);
            }
        }
        if n == 0 && f.t.trinkets > 0 {
            p.word(360., 517., 22., 387., "KEEPSAKES FOR THIS RIDE", G)
        }
        let mut j = 0;
        for i in 0..4 {
            if f.t.trinkets & (1 << i) != 0 {
                let x = 84. + (j % 2) as f32 * 324.;
                let y = if n < 9 {
                    628. + (j / 2) as f32 * 177. + ((n + 1) / 2) as f32 * 33.
                } else {
                    876. + (j / 2) as f32 * 57.
                };
                crate::trail::keepsake(
                    &mut p.at(x, y, if n < 9 { 0.98 } else { 0.62 }),
                    i + 1,
                    0.52,
                );
                p.left(x + 52., y, 23., 210., crate::trail::BONUS[i as usize], K);
                j += 1;
            }
        }
        if n == 0 && j == 0 {
            p.star(360., 685., 13., 4, 0.27, 0., K, 0.);
            for d in [-1., 1.] {
                stroke(
                    p,
                    (360. + d * 28., 685.),
                    (360. + d * 142., 685.),
                    1.31,
                    0.02,
                    G,
                );
            }
            p.word(360., 785., 28., 570., "NO GEAR FOUND YET", K);
            p.word(360., 857., 24., 614., "USE THE MAP TO FIND GEAR.", G);
        }
        p.word(
            360.,
            992.,
            21.,
            615.,
            &format!(
                "{} XP   /   +{}% DAMAGE   /   {} FINDS",
                f.t.xp,
                (f.t.xp / 50).min(20) as f32 * 3.5,
                f.t.trinkets.count_ones()
            ),
            G,
        );
        rule(p, 54., 666., 1036.);
        let (name, v) = crate::trail::closest(f);
        let mut compass = p.pose(100., 1114., 1., 1., v.angle());
        compass.ring(0., 0., 34., 2.5, K);
        compass.solid("-25 0 -4 -9 -4 9 Z", G);
        compass.solid("-5 -10 29 0 -5 10 2 0 Z", K);
        p.left(
            171.,
            1116.,
            28.,
            478.,
            &format!("{name} / {} PACES", (v.len() / 20.).ceil() as i32),
            K,
        );
        let (key, label, note) = match self.g.pack_origin {
            Scene::Choice if b.coins > 0 => (B::Deposit, "BANK GOLD", "GEAR CAN BE BANKED AT A RANCH"),
            Scene::Ranch if b.coins + b.count() > 0 => {
                (B::Deposit, "BANK ALL LOOT", "KEEP YOUR GOLD AND GEAR")
            }
            _ => (
                B::FindRanch,
                "FIND A RANCH",
                "BANK AT PERKS OR ALL LOOT AT A RANCH",
            ),
        };
        p.word(360., 1212., 21., 606., note, G);
        self.btn(p, key, 360., 1290., 429., label, false);
    }
    fn abandon(&mut self, p: &mut Pen) {
        let b = &self.g.f.bag;
        let coins = b.coins;
        let n = b.count();
        let banked = self.g.save.coins;
        let paused = self.g.pack_origin == Scene::Pause;
        let loss = match (coins, n) {
            (0, 0) => "NO LOOT IN YOUR BAG".to_string(),
            (_, 0) => format!("LOSE {coins} GOLD"),
            (_, 1) => format!("LOSE {coins} GOLD AND 1 ITEM"),
            _ => format!("LOSE {coins} GOLD AND {n} ITEMS"),
        };
        strip(p, 144., "RETURN TO MAIN MENU");
        big(p, 253., "END RIDE?", 432.);
        let mut q = p.at(360., 593., 3.1);
        q.wash = 0;
        crate::trail::box_art(&mut q, 0, 0.72);
        rule(p, 72., 647., 704.);
        p.word(360., 789., 34., 587., &loss, K);
        p.word(
            360.,
            869.,
            25.,
            592.,
            &format!("{banked} BANKED GOLD AND STORED GEAR ARE SAFE"),
            G,
        );
        p.word(360., 956., 24., 586., "THIS RIDE CANNOT BE RESUMED", G);
        self.btn(
            p,
            if paused { B::Continue } else { B::Back },
            360.,
            1178.,
            552.,
            if paused { "KEEP RIDING" } else { "GO BACK" },
            true,
        );
        self.btn(p, B::End, 360., 1351., 522., "END RIDE", false)
    }
    fn over(&mut self, p: &mut Pen) {
        let t = self.g.age;
        let f = &self.g.f;
        if f.t.ambush && f.done > 0. && f.t.wave == 5 {
            strip(p, 183., "FIVE WAVES CLEAR");
            let mut q = p.at(360., 588., 3.3);
            q.wash = 0;
            crate::trail::box_art(&mut q, 0, 1.);
            big(p, 777., "DAYBREAK", 505.);
            p.word(360., 906., 32., 505., "SADDLEBAG BANKED", K);
            p.word(
                360.,
                990.,
                27.,
                559.,
                &format!("{} KILLS   /   {} POINTS", f.t.kills, f.t.score),
                G,
            );
            self.btn(p, B::Ambush, 360., 1269., 532., "RUN AGAIN", true);
            self.btn(p, B::Camp, 360., 1411., 481., "MAIN MENU", false);
            return;
        }
        strip(p, 183., "END OF THE TRAIL");
        p.dot(360., 499., 175., 0xffeceef0);
        let mut q = p.at(360., 684., 2.6 * drop_in(t).max(0.01));
        q.shape("-43 0 -43 -68 C -42 -121 44 -120 43 -69 42 0 Z", W, 2.);
        q.word(0., -59., 18., 54., "R.I.P.", K);
        q.ink(
            "-31 -33 32 -33 M -25 -28 22 -28 M -60 0 60 0 M -46 6 17 6",
            1.7,
        );
        hat(&mut q.pose(-27., -89., 0.82, 0.82, -0.41), false);
        world::grass(p, 207., 690., 2.6);
        world::grass(p, 514., 692., 2.3);

        big(p, 830., &format!("WAVE {}", f.t.wave), 370.);
        p.word(
            360.,
            921.,
            25.,
            612.,
            &format!("DONE IN BY {}", NAMES[f.last]),
            K,
        );
        p.word(
            360.,
            976.,
            22.,
            464.,
            &format!("BANKED GOLD  {}", self.g.save.coins),
            G,
        );
        rule(p, 60., 659., 1005.);
        for (i, (s, v)) in [
            ("KILLS", f.t.kills),
            ("LOST GOLD", self.g.lost),
            ("HEARTS", self.g.save.hearts),
        ]
        .iter()
        .enumerate()
        {
            let x = 160. + i as f32 * 200.;
            p.word(x, 1053., 24., 150., s, G);
            p.word(x, 1124., 41., 157., &v.to_string(), K)
        }
        self.btn(p, B::Start, 360., 1273., 542., "RIDE AGAIN", true);
        self.btn(p, B::Camp, 360., 1418., 542., "MAIN MENU", false)
    }
}

// This miniature runs the game simulation in isolation at half speed.
// Switching tabs or revisiting the controls cannot touch the live ticket.
// A private specimen. No animation preview can move a live enemy or
// consume a random number from the saved ride.
fn turned_study(demo: &mut Option<(Fight, u32)>, p: &mut Pen, g: &Game) {
    let person = g.info >= 22;
    let role = if person {
        1 + ((g.info - 22) % 3) as u8
    } else {
        (g.info - 17) as u8 + crate::revenant::FIRST
    };
    let badge = if g.info >= 25 { role } else { 0 };
    if demo.as_ref().is_none_or(|(f, _)| {
        f.foes
            .first()
            .is_none_or(|e| e.outlaw != role || e.badge != badge)
    }) {
        let mut f = Fight::new(Save::default().fresh(409));
        f.foes.clear();
        if person {
            f.spawn(1);
            let e = &mut f.foes[0];
            e.outlaw = role;
            e.badge = badge;
            e.born = 0.;
        } else {
            f.turned(role);
        }
        *demo = Some((f, 0));
    }
    let (f, _) = demo.as_mut().unwrap();
    crate::revenant::study(
        &mut p.at(-31., 0., if person { 1.95 } else { 2.13 }),
        &mut f.foes[0],
        g.t,
    )
}
fn range_study(demo: &mut Option<(Fight, u32)>, p: &mut Pen, g: &Game) {
    let person = g.effects == 4;
    let tick = ((g.age * 61.) as u32) % 123;
    let (muzzle, style) = (g.save.muzzle, g.save.style);
    if demo.as_ref().is_none_or(|(f, n)| {
        f.foes.first().is_none_or(|e| e.outlaw != person as u8)
            || f.people_ink != g.save.people_ink
            || tick < *n
            || f.spatter != g.save.spatter
            || f.style != style
            || f.muzzle != muzzle
            || f.marker != g.save.marker
            || f.print != g.save.print
            || f.t.gun != g.save.equip
    }) {
        let mut ticket = Save::default().fresh(1008);
        ticket.gun = g.save.equip;
        let mut f = Fight::new(ticket);
        f.marker = g.save.marker;
        f.spatter = g.save.spatter;
        f.people_ink = g.save.people_ink;
        f.print = g.save.print;
        f.next = 200.;
        f.cool = 0.27;
        f.g.gap = 5.;
        f.spawn(2);
        let e = &mut f.foes[0];
        if person {
            e.outlaw = 1;
            e.side = -1.;
        }
        e.p = START + V(if g.save.equip == 18 { 204. } else { 350. }, -24.);
        e.dir = V(-1., 0.);
        e.born = 0.;
        e.hp = 500.;
        e.max = 500.;
        e.wait = 20.;
        e.breed = Breed::Common;
        f.style = style;
        f.muzzle = muzzle;
        *demo = Some((f, 0))
    }
    let (f, n) = demo.as_mut().unwrap();
    for _ in *n..tick {
        f.update(ZERO)
    }
    *n = tick;
    let mut q = p.at(360., 501., 0.895);
    q.wash = 0;
    // A rubbed charcoal strip, with a few bent grasses at the lip.
    q.solid("-316 -46 Q -308 -115 -261 -124 -93 -130 135 -146 250 -152 305 -120 342 -7 316 116 205 136 39 129 -149 143 -291 130 -331 79 Z",0xff939396);
    for i in 0..267 {
        let y = i as f32 - 137.;
        let e = 1. - (y / 155.).powi(4) * 0.19;
        let v = 132 + (rnd(i + 2) * 14.) as u32;
        q.l(
            -(286. + rnd(i + 4) * 64.) * e,
            y + 9.,
            (296. + rnd(i + 9) * 60.) * e,
            y - 9.,
            1.4 + rnd(i + 99) * 1.6,
            0xff000000 + 0x010101 * v,
        );
    }
    for i in 0..1860 {
        let x = (rnd(i * 7) - 0.5) * 628.;
        let y = (rnd(i * 7 + 23) - 0.5) * 241.;
        q.l(
            x,
            y,
            x + 1. + rnd(i + 64) * 3.,
            y - 1.,
            0.82,
            if i % 2 == 1 { 0xffaaaaad } else { 0xff747477 },
        );
    }
    for (x, y) in [
        (-271., 11.),
        (231., -90.),
        (-51., 95.),
        (-92., -99.),
        (277., 63.),
    ] {
        for j in 0..11 {
            let a = x + j as f32 * 3.4;
            let b = (rnd(j * 47) - 0.35) * 16.;
            q.quad(
                (a, y),
                (a + 2., y - 6.),
                (a + b, y - 5. - rnd(j + 9) * 17.),
                1.5,
                0xff404046,
            )
        }
    }
    let mut q = q.at(-147. - START.0 * 0.90, -2. - START.1 * 0.90, 0.90);
    for stain in &f.stains {
        stain.paint(&mut q, crate::carmine::dye(f.marker, f.print.dye));
    }
    crate::boots::cast(&mut q, f, 1.);
    for z in &f.fx {
        if matches!(z.a, Art::Casing(_)) {
            crate::action::effect(&mut q, z, 0, 0);
        }
    }
    crate::action::hero(&mut q, f);
    if let Some(e) = f.foes.first() {
        if person {
            let a = crate::tread::Figure::live(e, f.time);
            a.shadow(&mut q, e.p + crate::plant::BOOTS, f.ground, 0.);
            crate::posse::draw(&mut q, e, &a);
        } else {
            let b = crate::rig::live(e, f.time);
            let src = crate::stride::foot_origin(e);
            let mesh = crate::rig::skin(&b, ZERO);
            let mut w = q.at(src.0, src.1, e.scale());
            mesh.shadow(&mut w, b.id, 0.);
            foe(&mut q, e, &b, &mesh, f.style);
        }
    }
    crate::pulse::flight(&mut q, f);
    for z in &f.fx {
        if !matches!(z.a, Art::Casing(_)) {
            crate::action::effect(&mut q, z, f.marker, f.print.dye + 4 * f.spatter);
        }
    }
}

fn paper_table(tone: u8, power: f32) -> [u32; 256] {
    // Keep the catalogue, Ash and night on the same neutral paper as
    // the print proofs. Optional daylight washes fade into this table.
    if tone == 0 || power <= 0. {
        return std::array::from_fn(|j| 0xff000000 | j as u32 * 0x010101);
    }
    let (r, g, b) = [
        (0., 0., 0.),
        (15., 5., -12.),
        (24., -8., -19.),
        (8., -4., -17.),
    ][tone as usize];
    std::array::from_fn(|j| {
        let y = j as f32;
        let t = (y / 127.).min(1.) * ((255. - y) / 52.).min(1.) * power;
        let channel = |d: f32| (y + d * t).clamp(0., 255.) as u32;
        0xff000000 | (channel(r) << 16) | (channel(g) << 8) | channel(b)
    })
}
fn dark_heart(q: &mut Pen) {
    crate::action::organ(q)
}
impl Ui<'_> {
    fn growth(&mut self, p: &mut Pen) {
        self.title(p, "UPGRADES");
        {
            let mut q = p.at(360., 350., 1.);
            q.wash = 0;
            let t = if self.g.save.motion { self.g.t } else { 0. };
            q.dot(0., 0., 82., crate::etching::PAPER);
            let w = 2.71 + 0.16 * (t * 5.).sin().max(0.).powi(4);
            crate::cinder::relic(&mut q.at(0., 0., w), 0.5 + 0.49 * (t * 0.86).sin());
        }
        p.word(
            360.,
            465.,
            41.,
            580.,
            &format!("{} BLACK HEARTS", self.g.save.hearts),
            K,
        );
        p.word(
            360.,
            540.,
            23.,
            608.,
            "ONE PER BLACK BOSS   /   YOURS TO KEEP",
            G,
        );
        for j in 0..3 {
            let n = self.g.save.ranks[j];
            let y = 731. + j as f32 * 244.;
            rule(p, 59., 661., y - 109.);
            p.left(
                74.,
                y - 39.,
                35.,
                300.,
                ["TOUGHNESS", "POWER", "QUICKLOAD"][j],
                K,
            );
            p.left(
                74.,
                y + 19.,
                23.,
                327.,
                ["+1 LIFE", "+9% DAMAGE", "8% FASTER RELOAD"][j],
                G,
            );
            for i in 0..5 {
                p.l(
                    77. + i as f32 * 44.,
                    y + 66.,
                    110. + i as f32 * 44.,
                    y + 64.,
                    if n > i { 7. } else { 1.6 },
                    K,
                );
            }
            let cost = 4 * (n as u32 + 1);
            if n == 5 {
                p.word(526., y, 28., 178., "MAX", G);
            } else {
                self.btn(
                    p,
                    B::Rank(j),
                    520.,
                    y,
                    268.,
                    &format!("{} HEARTS", cost),
                    self.g.save.hearts >= cost,
                );
            }
        }
        p.wash = 0;
        crate::camp::dock(self, p, 1);
    }
    fn seals(&mut self, p: &mut Pen) {
        self.title(p, "RELICS");
        let id = self.g.sel;
        let on = self.g.save.seals[id];
        p.word(360., 344., 40., 530., GUNS[id].name, K);
        p.word(360., 423., 23., 611., "ONE FREE RELIC FOR THIS WEAPON", G);
        for j in 0..4 {
            let y = 588. + 215. * j as f32;
            let sc = self.zone(B::Seal(j), 360., y, 640., 205.);
            rule(p, 55., 665., y - 102.);
            let mut q = p.at(114., y, sc * 1.34);
            match j {
                0 => q.ink("-14 14 14 -14 M -14 -14 14 14", 3.),
                1 => {
                    q.star(0., 0., 25., 7, 0.41, 0., K, 0.);
                    q.dot(0., 0., 6., W)
                }
                2 => q.shape("-15 -27 8 -24 5 2 24 9 22 19 -16 19 Z", K, 2.),
                _ => q.shape(
                    "-18 24 Q -14 -18 21 -27 18 -13 9 -7 19 -9 Q 15 11 -18 24 Z",
                    K,
                    1.3,
                ),
            }
            p.left(
                194.,
                y - 29.,
                33.,
                352.,
                ["NONE", "FIRST LIGHT", "LEAD BOOT", "MAGPIE"][j as usize],
                K,
            );
            p.left(
                194.,
                y + 35.,
                23.,
                419.,
                [
                    "REMOVE RELIC",
                    "FIRST SHOT ALWAYS CRITS",
                    "PUSH AND SLOW ON HIT",
                    "CRITS REFUND A SHOT",
                ][j as usize],
                G,
            );
            if on == j {
                p.at(611., y, 1.).ink("-19 1 -6 15 20 -16", 4.)
            }
        }
        if self.g.tab == 1 && !self.g.sheltered {
            p.wash = 0;
            crate::camp::dock(self, p, 1);
        } else {
            self.btn(p, B::Back, 360., 1439., 509., "ARMORY", true);
        }
    }
    fn discovery(&mut self, p: &mut Pen) {
        self.title(p, "LUCKY MULE");
        let t = self.g.age;
        let mut crest = p.pose(360., 340., 1., 1., -0.035);
        // The mule's long ears and the stamped arch are cut into the cabinet.
        crest.solid("-28 15 -42 -38 -31 -33 -12 -7 -3 -6 9 -12 23 -46 30 -49 24 -5 34 8 18 10 13 39 -1 47 -18 35 -20 14 -37 10 Z",K);
        crest.stroke(
            "-29 -24 -22 -3 M 19 -18 16 -3 M -14 9 -7 12 M 6 10 14 6 M -10 32 -6 34 M 4 34 8 31",
            2.7,
            W,
        );
        for side in [-1., 1.] {
            let mut r = crest.pose(0., 0., side, 1., 0.);
            r.ink(
                "48 18 Q 107 0 205 11 M 71 23 164 15 M 205 11 218 6 224 11 219 16 Z",
                2.,
            );
        }
        {
            let result = self.g.roll;
            let mut boxpen = p.pose(360., 637., 1., 1., -0.019);
            boxpen.shape(
                "-222 122 -217 -137 -143 -138 Q 2 -241 155 -135 216 -134 221 121 Z",
                K,
                4.,
            );
            boxpen.word(0., -137., 24., 214., "NO.  7", W);
            for i in 0..15 {
                let x = i as f32 * 25. - 175.;
                boxpen.dot(
                    x,
                    -168. + x * x * 0.00145,
                    if ((t * 9.) as usize + i) % 4 == 0 {
                        4.3
                    } else {
                        1.8
                    },
                    W,
                );
            }
            for side in [-1., 1.] {
                for j in 0..15 {
                    let y = j as f32 * 13. - 99.;
                    boxpen.l(side * 201., y, side * 212., y - 5., 1.15, G);
                }
            }
            boxpen.stroke(
                "-207 102 198 102 M -196 111 195 110 M -192 -115 180 -115",
                2.,
                W,
            );
            let arm = if result == 0 {
                0.
            } else {
                (t * 8.).min(PI).sin()
            };
            boxpen.ink("229 39 260 33", 8.);
            boxpen.l(259., 34., 280., -102. + arm * 153., 8., K);
            boxpen.dot(280., -102. + arm * 153., 17., K);
            for j in 0..3 {
                let mut reel = boxpen.at((j as f32 - 1.) * 132., -5., 1.);
                reel.shape("-60 -85 61 -84 62 84 -61 85 Z", W, 1.3);
                let stop = 0.93 + 0.39 * j as f32;
                let u = (t / stop).min(1.);
                let roll = if result == 0 {
                    0.
                } else {
                    (1. - u).powi(2) * (9. + j as f32 * 5.)
                };
                let symbol = if result == 0 {
                    j + 1
                } else {
                    (result as usize - 1 + roll.floor() as usize) % 4 + 1
                };
                for old in 0..2 {
                    let y = (roll.fract() - old as f32) * 149.;
                    let sc = (1. - (y / 146.).powi(2)).max(0.);
                    if sc < 0.2 {
                        continue;
                    }
                    let mut q = reel.pose(0., y * 0.66, 1., sc, 0.);
                    match (symbol - 1 + old) % 4 {
                        0 => coin(&mut q.at(0., 0., 2.6)),
                        1 => heart(&mut q.at(0., 0., 2.), true),
                        2 => {
                            q.oval(0., -7., 32., 32., K, 0., 0);
                            q.shape("-17 4 17 2 13 32 -14 30 Z", K, 2.);
                            for x in [-13., 13.] {
                                q.dot(x, -8., 8., W);
                                q.l(x * 0.51, 22., x * 0.52, 32., 2., W);
                            }
                        }
                        _ => q.star(0., 0., 41., 5, 0.48, 0., K, 0.),
                    }
                }
            }
        }
        rule(p, 83., 637., 819.);
        if self.g.roll == 0 {
            for (y, odds, label) in [
                (900., "3 IN 5", "8 GOLD"),
                (983., "1 IN 5", "32 GOLD, FULL LIFE + SHIELD"),
                (1066., "1 IN 5", "NIGHTMARE NEXT WAVE"),
            ] {
                p.left(94., y, 24., 140., odds, G);
                p.left(253., y, 28., 391., label, K);
            }
            if self.g.f.t.curse || (self.g.f.t.ambush && self.g.f.t.wave == 5) {
                p.word(360., 1304., 28., 540., "THE HOUSE IS CLOSED", K);
            } else {
                self.btn(p, B::Spin, 360., 1280., 536., "SPIN FREE", true);
            }
            self.btn(p, B::Back, 360., 1434., 440., "WALK AWAY", false);
        } else if self.g.settled {
            let (name, desc) = match self.g.roll {
                1 => ("8 GOLD", "ADDED TO YOUR SADDLEBAG"),
                3 => ("NIGHTMARE", "THE DARK CLOSES IN NEXT WAVE"),
                _ => ("JACKPOT", "32 GOLD, FULL LIFE AND A SHIELD"),
            };
            big(p, 975., name, 591.);
            p.word(360., 1085., 28., 606., desc, G);
            self.btn(p, B::Back, 360., 1342., 532., "RIDE ON", true);
        } else {
            p.word(360., 987., 28., 520., "PLACE YOUR FAITH", G);
        }
    }
}

//! Five independent destinations. No modal catalogue, currency bar or paper cards.
use crate::{
    basin::{DETAIL, SITES},
    book::*,
    cast::{actor, Actor},
    etching::*,
    game::{Game, Key as B},
    ink::*,
    ui::Ui,
};
fn sky(g: &Game) -> usize {
    if g.save.horror {
        2
    } else if g.night_start {
        1
    } else {
        0
    }
}
pub fn cache_key(g: &Game) -> i32 {
    (if g.tab == 2 { 2 + 5 * sky(g) } else { g.tab }) as i32
}
fn hit(ui: &mut Ui, k: B, x: f32, y: f32, w: f32, h: f32) -> f32 {
    let s = ui.zone(k, x, y, w, h);
    ui.g.buttons.last_mut().unwrap().size.1 = h;
    s
}
fn line(p: &mut Pen, y: f32) {
    p.l(41., y, 679., y - 1.6, 1.4, 0xff565354)
}
fn heading(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, label: &str, t: f32) {
    crate::cinder::title(p, x, y, w, h, label, PAPER, t);
    crate::cinder::title(p, x + 1.6, y - 0.5, w, h, label, PAPER, t + 0.22);
}
fn action(ui: &mut Ui, p: &mut Pen, k: B, y: f32, label: &str) {
    let s = hit(ui, k, 360., y, 630., 140.);
    let mut q = p.at(360., y, s);
    button(&mut q, 570., 116.);
    q.text(0., 1., 47., 386., label, BLACK, 0., 1.68);
}
fn chevron(q: &mut Pen, x: f32, y: f32, d: f32, c: u32) {
    q.pose(x, y, d, 1., 0.)
        .stroke("-7 -14 7 0 -7 13 M -9 -14 5 -2", 4., c)
}
fn mark(p: &mut Pen, x: f32, y: f32, w: f32, h: f32) {
    p.pose(x,y,w/200.,h/100.,-0.087).stroke("69 -41 C 18 -63 -110 -46 -104 4 C -97 63 92 62 103 3 C 109 -37 46 -62 -43 -45 M -84 28 Q -32 71 72 35",3.1,PAPER);
}
pub fn dock(ui: &mut Ui, p: &mut Pen, tab: usize) {
    p.l(0., 1416., 722., 1416., 1.8, 0xff454446);
    for (i, label) in ["SHOP", "RIDER", "RIDE", "MAP", "GUIDE"].iter().enumerate() {
        let x = 72. + 144. * i as f32;
        let sc = hit(ui, B::Tab(i), x, 1508., 143., 175.);
        let on = i == tab;
        let c = if on { PAPER } else { 0xffa6a4a3 };
        let mut q = p.at(x, 1478., sc);
        if on {
            let reveal = if ui.g.save.motion {
                1. - (1. - (ui.g.age / 0.18).min(1.)).powi(3)
            } else {
                1.
            };
            underline(&mut q, -45. * (1. - reveal), -66., 17. + 90. * reveal);
        }
        let path=[
            "-24 -5 -26 21 23 20 22 -7 M -31 -5 -22 -23 22 -24 30 -6 Q 24 5 16 -5 Q 6 4 0 -5 Q -10 5 -17 -5 Q -23 2 -31 -5 M -9 20 -8 5 6 6 7 20 M -16 -6 -11 -23 M 16 -5 11 -23",
            "-34 -4 Q 0 5 34 -6 M -22 -3 -16 -24 Q -12 -27 -1 -21 14 -25 20 -4 M -18 0 Q -18 22 2 22 Q 17 21 16 -1 M -7 7 -5 9 M 7 7 8 9",
            "-22 25 -19 12 -32 1 -14 -16 -15 -28 -1 -19 Q 24 -13 30 23 M -20 12 -4 6 Q -7 19 6 25 M 0 -16 Q 24 -2 15 12 M -18 -3 -16 -5",
            "-28 -16 -9 -24 9 -16 29 -23 27 14 9 24 -9 16 -28 23 -28 -16 M -9 -23 -9 16 M 9 -15 9 22 M 14 -7 22 5 M 22 -7 14 5",
            "0 22 Q -9 15 -28 17 -29 -22 Q -9 -23 0 -16 Q 12 -23 28 -22 29 17 Q 9 15 0 22 M 0 -16 0 22 M 7 -6 21 -10 M 7 3 17 0 M -20 -10 -8 -7"
        ][i];
        q.stroke(path, if on { 4.6 } else { 3.2 }, c);
        q.at(0.9, -1.4, 1.).stroke(path, 0.92, c);
        q.word(0., 72., 23., 118., label, if on { PAPER } else { FOG });
    }
}
pub fn home(ui: &mut Ui, p: &mut Pen) {
    let t = if ui.g.save.motion { ui.g.t } else { 0. };
    let tab = ui.g.tab;
    match tab {
        0 => shop(ui, p, t),
        1 => rider(ui, p, t),
        2 => departure(ui, p, t),
        3 => map(ui, p, t),
        _ => guide(ui, p, t),
    }
    dock(ui, p, tab)
}
fn rider_art(p: &mut Pen, x: f32, y: f32, s: f32, id: usize, gun: usize, t: f32) {
    actor(
        &mut p.at(x, y, s),
        &Actor {
            time: t,
            angle: 0.65,
            weapon: gun,
            costume: crate::posse::dress(id as u8),
            ..Default::default()
        },
    );
}
fn departure(ui: &mut Ui, p: &mut Pen, t: f32) {
    let test = ui.g.original.is_some();
    let id = ui.g.save.rider as usize;
    let ticket = ui.g.save.ticket.as_ref();
    let gun = ticket.map_or(ui.g.save.equip, |t| t.gun);
    let paused = ticket.map(|v| v.wave);
    let route = ui.g.trail;
    let modes = sky(ui.g);
    let s = hit(ui, B::Toggle, 524., 117., 108., 109.);
    let mut q = p.at(524., 118., s);
    q.stroke("-21 -7 -10 -7 3 -18 3 19 -10 8 -21 8 -21 -7", 3.5, PAPER);
    q.stroke(
        if ui.g.save.audio {
            "10 -9 Q 21 0 10 9 M 17 -17 Q 35 -1 17 17"
        } else {
            "10 -9 26 10 M 25 -9 10 9"
        },
        3.,
        PAPER,
    );
    let s = hit(ui, B::Options, 643., 116., 112., 110.);
    let mut q = p.at(641., 117., s);
    for (x, y) in [(-9., -15.), (9., 0.), (-4., 15.)] {
        q.l(-23., y, 24., y, 3.1, PAPER);
        q.dot(x, y, 6., PAPER)
    }
    p.left(
        45.,
        120.,
        23.,
        403.,
        if test {
            "TEST RIDE / NO SAVES"
        } else {
            "DEAD RUN"
        },
        if test { HOT } else { PAPER },
    );
    heading(p, 360., 230., 580., 101., "HIGH MOON", t);
    for i in 0..84 {
        let x = 94. + rnd(i + 946) * 526.;
        let y = 283. + rnd(i + 121) * 20.;
        let z = (1. + ((t * 4.).floor() * 0.42 + i as f32).sin()) * 4.;
        if i % 4 == 0 {
            p.l(x, y, x - 2., y + z, 0.85, FOG)
        }
    }
    crate::dusk::still(&mut p.at(40., 28., 0.88), t);
    // The route sits just below the moon, where the ridge goes black.
    p.solid(
        "0 833 140 831 294 835 520 828 722 830 722 908 -2 908 Z",
        BLACK,
    );
    let s = hit(ui, B::Tab(3), 359., 860., 664., 104.);
    let mut q = p.at(360., 857., s);
    q.stroke(
        "-280 12 -249 -11 -223 3 -202 -16 M -212 -17 -194 -3 M -212 -3 -194 -17",
        3.4,
        HOT,
    );
    let caption = if let Some(i) = route {
        SITES[i].0
    } else {
        "CHOOSE A DESTINATION"
    };
    q.word(26., 0., 26., 418., caption, PAPER);
    chevron(&mut q, 260., 0., 1., HOT);
    line(p, 911.);
    for (j, (key, name)) in [
        (B::Tab(1), crate::posse::NAMES[id]),
        (B::Tab(0), GUNS[gun].name),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 182. + j as f32 * 343.;
        let sc = hit(ui, key, x, 970., 335., 114.);
        p.word(x - 12., 970., 30. * sc, 240., name, PAPER);
        chevron(p, x + 130., 970., 0.73, FOG)
    }
    line(p, 1026.);
    if let Some(n) = paused {
        p.word(
            360.,
            1096.,
            28.,
            612.,
            &format!("SAVED RIDE   /   WAVE {}", n),
            FOG,
        );
    } else {
        for (i, (x, k, label)) in [
            (114., B::Sky(false), "DAY"),
            (315., B::Sky(true), "NIGHT"),
            (553., B::Dread, "NIGHTMARE"),
        ]
        .into_iter()
        .enumerate()
        {
            let s = hit(ui, k, x, 1090., if i == 2 { 262. } else { 190. }, 115.);
            if i == modes {
                mark(p, x, 1090., if i == 2 { 224. } else { 151. }, 65.)
            }
            p.word(
                x,
                1090.,
                25. * s,
                202.,
                label,
                if modes == i { PAPER } else { FOG },
            );
        }
    }
    action(
        ui,
        p,
        B::Ride,
        1222.,
        if paused.is_some() {
            "RESUME"
        } else {
            "RIDE OUT"
        },
    );
    if paused.is_none() {
        let s = hit(ui, B::Briefing, 360., 1345., 600., 112.);
        p.word(360., 1346., 25. * s, 484., "OTHER MODES  >", PAPER);
    } else {
        p.word(
            360.,
            1346.,
            22.,
            595.,
            "EQUIPMENT CHANGES APPLY NEXT RIDE",
            FOG,
        );
    }
}
fn map(ui: &mut Ui, p: &mut Pen, t: f32) {
    let loc = ui.g.location;
    let seen = ui.g.save.lore & 0xfffff;
    let base = loc / 10 * 10;
    let marked = ui.g.trail;
    let z = hit(
        ui,
        B::Location(if base == 0 { 10 } else { 0 }),
        130.,
        104.,
        233.,
        79.,
    );
    let mut turn = p.at(125., 104., z);
    turn.path("-106 -28 106 -30 107 26 -105 29 Z", BLACK, 2., PAPER);
    turn.word(
        0.,
        0.,
        21.,
        154.,
        if base == 0 { "OUTLANDS" } else { "FRONTIER" },
        PAPER,
    );
    let d = if base == 0 { 1. } else { -1. };
    turn.pose(d * 86., 0., d, 1., 0.)
        .stroke("-4 -10 5 0 -4 10", 3., PAPER);
    if let Some(next) = (1..20)
        .map(|off| (loc + off) % 20)
        .find(|i| seen & (1 << i) == 0)
    {
        let z = hit(ui, B::Location(next), 359., 104., 209., 67.);
        p.word(359., 104., 21. * z, 181., "UNSEEN  >", HOT);
    }
    p.text(
        674.,
        105.,
        24.,
        290.,
        &format!("{} / 20  VISITED", seen.count_ones()),
        FOG,
        1.,
        1.2,
    );
    for (i, (x, y)) in LANDMARKS.iter().copied().enumerate() {
        let i = i + base;
        let sc = hit(ui, B::Location(i), x, y - 28., 193., 143.);
        let selected = i == loc;
        let visited = seen & (1 << i) != 0;
        let mut q = p.at(x.clamp(132., 588.), y - 18., sc);
        let c = if selected { PAPER } else { BLACK };
        let w = 8.2 * SITES[i].0.len() as f32 + 9.;
        q.poly(
            &[(-w, -48.), (w, -49.), (w + 1., -9.), (-w, -8.)],
            if selected { BLACK } else { 0xffdedede },
            0.,
            0,
        );
        q.word(0., -29., 23., 2. * w - 12., SITES[i].0, c);
        q.path(
            "-19 1 20 0 20 14 -19 14 Z",
            if visited { BLACK } else { PAPER },
            3.,
            BLACK,
        );
        if selected || marked == Some(i) {
            let pulse = if ui.g.save.motion {
                (4. * t).sin() * 2.
            } else {
                0.
            };
            q.at(0., pulse, 1.).solid("-11 38 0 21 11 38 Z", BLACK);
            q.l(-w, -6., w, -7., 2., BLACK);
        }
    }
    let state = if seen & (1 << loc) != 0 {
        "VISITED"
    } else {
        "UNEXPLORED"
    };
    heading(p, 235., 1135., 398., 52., SITES[loc].0, t);
    p.text(668., 1135., 23., 207., state, FOG, 1., 1.);
    p.word(360., 1215., 26., 638., DETAIL[loc], PAPER);
    action(
        ui,
        p,
        B::Trail,
        1326.,
        if marked == Some(loc) {
            "CLEAR ROUTE"
        } else {
            "MARK FOR RIDE"
        },
    )
}

// A long display rack at the trading post, a short, five-row inventory at camp.
// The entire cell is the target, including the art and the ownership line.
pub(crate) fn rack(ui: &mut Ui, p: &mut Pen, compact: bool, t: f32) {
    let top = if compact { 690. } else { 257. };
    let pitch = if compact { 142. } else { 228. };
    let worn = ui.g.save.equip;
    for (j, i) in RACK.into_iter().enumerate() {
        let row = (j / 2) as f32;
        let x = 194. + 332. * (j % 2) as f32;
        let y = top + (0.5 + row) * pitch;
        let sc = hit(ui, B::Inspect(i), x, y, 329., pitch - 2.);
        let owned = ui.g.save.owned & (1 << i) != 0;
        let active = worn == i;
        let mut cell = p.at(x, y, sc * 0.8);
        let r = if i == 4 {
            1.24
        } else if i == 16 {
            0.89
        } else {
            1.
        };
        let mag = r * if compact { 0.39 } else { 0.49 };
        let lift = if active { 2.3 * (t * 2.1).sin() } else { 0. };
        let dy = if compact { -23. } else { -54. };
        let mut art = cell.pose(
            0.,
            dy + lift,
            mag,
            mag,
            if compact { -0.059 } else { -0.118 },
        );
        art.cel = 1 + ((t * 4.) as u32 % 3) as u8;
        exhibit(&mut art, i);
        let base = if compact { 48. } else { 60. };
        cell.text(
            0.,
            base,
            if compact { 24. } else { 32. },
            if active || (compact && !owned) {
                214.
            } else {
                275.
            },
            GUNS[i].name,
            if owned || !compact { PAPER } else { FOG },
            0.,
            if active { 1.66 } else { 1.15 },
        );
        if active {
            underline(&mut cell, 0., base + 21., if compact { 125. } else { 168. });
            cell.stroke("-144 -48 -144 -63 -120 -65 M 118 -66 142 -64 143 -45 M -145 39 -145 62 -122 62 M 120 63 144 61 143 42",2.4,PAPER);
        }
        if !compact {
            let label = if active {
                "EQUIPPED".to_owned()
            } else if owned {
                "OWNED".to_owned()
            } else {
                format!("{} GOLD", GUNS[i].price)
            };
            cell.word(
                0.,
                109.,
                21.,
                211.,
                &label,
                if active || !owned { PAPER } else { FOG },
            );
            // Small turned pegs under each item and an inked shelf lip.
            for d in [-1., 1.] {
                let mut peg = cell.pose(85. * d, 12., d, 1., 0.);
                peg.stroke("-14 -10 -12 0 9 0 12 -14 M -8 2 -3 11 4 2", 2., 0xff848484);
            }
            cell.stroke(
                "-138 12 -62 13 147 10 M -136 15 -112 19 115 17 147 10 M -68 18 -21 15 M 51 15 84 13",
                1.85,
                0xff868686,
            );
        } else if !owned {
            cell.stroke(
                "118 47 118 64 137 64 137 47 118 47 M 121 47 Q 125 23 134 47",
                2.4,
                FOG,
            );
        }
    }
}
fn shop(ui: &mut Ui, p: &mut Pen, t: f32) {
    crate::action::coin(&mut p.at(59., 107., 1.33));
    p.left(101., 107., 28., 171., &ui.g.save.coins.to_string(), PAPER);
    let sc = hit(ui, B::Studio, 566., 112., 258., 104.);
    p.text(
        675.,
        108.,
        24. * sc,
        252.,
        if ui.g.original.is_some() {
            "EXIT TEST MODE"
        } else {
            "TEST ALL GEAR"
        },
        PAPER,
        1.,
        1.,
    );
    heading(p, 360., 194., 369., 67., "GUN SHOP", t);
    for d in [-1., 1.] {
        let mut q = p.pose(360., 196., d, 1., 0.);
        q.stroke("203 0 289 -2 M 201 4 255 2 M 227 -5 273 -7", 2., FOG);
        q.star(306., -3., 12., 4, 0.34, 0.2, PAPER, 0.);
    }
    rack(ui, p, false, t)
}

fn rider(ui: &mut Ui, p: &mut Pen, t: f32) {
    let id = ui.g.save.rider as usize;
    let gun = ui.g.save.equip;
    let locked = ui.g.save.ticket.is_some();
    let n = ui.g.save.hearts;
    p.left(
        41.,
        109.,
        24.,
        212.,
        &format!("RIDER   0{} / 06", id + 1),
        FOG,
    );
    let sc = hit(ui, B::Growth, 540., 109., 306., 98.);
    let mut organ = p.at(440., 108., 0.86 * sc);
    organ.wash = 4;
    crate::cinder::relic(&mut organ, 0.41);
    p.left(
        471.,
        107.,
        23. * sc,
        163.,
        &format!("{}  UPGRADES", n),
        PAPER,
    );
    chevron(p, 659., 106., 0.87, PAPER);
    let intro = if ui.g.save.motion {
        (1. - ui.g.age * 5.).max(0.).powi(2)
    } else {
        0.
    };
    heading(p, 360., 197., 360., 66., crate::posse::NAMES[id], t);
    if !locked {
        for d in [-1., 1.] {
            let x = 360. + 247. * d;
            let sc = hit(
                ui,
                if d < 0. { B::Left } else { B::Right },
                x,
                205.,
                162.,
                117.,
            );
            let mut q = p.pose(x + 2. * d * (t * 2.8).sin(), 201., d * sc, sc, 0.);
            q.stroke("-13 -23 12 -2 -11 23 M -9 -22 16 0 1 11", 4.7, PAPER);
        }
    }
    let mut q = p.at(338. + 16. * ui.g.flip * intro, 545., 2.64 - 0.15 * intro);
    q.wash = 4;
    rider_art(&mut q, 0., 0., 1., id, gun, t);
    p.stroke(
        "241 551 402 548 M 272 555 428 552 M 326 558 370 556",
        2.,
        FOG,
    );
    for (x, key, label) in [(100., B::Seals, "RELICS"), (620., B::Trinkets, "TRINKETS")] {
        let sc = hit(ui, key, x, 407., 173., 203.);
        let mut a = p.at(x, 378., sc);
        if x < 300. {
            a.stroke(
                "-13 -37 -7 -52 12 -52 15 -35 M -10 -42 6 -45 M -2 -32 0 41 M -27 -3 27 -6",
                3.3,
                PAPER,
            );
            a.path(
                "-4 -35 23 -17 34 1 16 29 2 39 -23 22 -34 -2 -20 -24 Z",
                BLACK,
                3.6,
                PAPER,
            );
            a.star(-1., -2., 24., 4, 0.28, 0.16, PAPER, 0.);
            a.stroke("-24 6 -18 17 -5 27 M 10 -20 23 -7", 2., PAPER);
        } else {
            a.stroke("-20 -21 Q -34 -39 -17 -45 Q -5 -47 4 -26 21 -48 25 -33 17 -21 M 1 -25 28 -16 M 0 -23 -17 -20 M -25 -17 22 -18",3.4,PAPER);
            a.path(
                "-16 -13 15 -14 Q 40 12 28 30 Q -5 48 -32 28 Q -44 16 -16 -13 Z",
                BLACK,
                4.1,
                PAPER,
            );
            a.star(-1., 13., 15., 4, 0.36, -0.22, PAPER, 0.);
            a.stroke("-17 -11 -25 8 M 11 -10 22 1 M 28 16 23 25 12 30", 2., FOG);
        }
        a.word(0., 80., 23., 151., label, PAPER);
    }
    let passive = [
        "BALANCED",
        "RUN TO CHARGE A CRITICAL HIT",
        "ONE SHIELD EACH WAVE",
        "THIRD SHOT RICOCHETS",
        "11% FASTER",
        "HEAL AT LOW LIFE EVERY 32 KILLS",
    ][id];
    p.word(360., 593., 26., 615., passive, PAPER);
    p.word(
        360.,
        655.,
        22.,
        344.,
        if locked {
            "RIDER LOCKED DURING A RIDE"
        } else {
            "WEAPONS"
        },
        FOG,
    );
    p.l(47., 654., if locked { 155. } else { 257. }, 653., 1.6, G);
    p.l(if locked { 565. } else { 463. }, 654., 670., 652., 1.5, G);
    rack(ui, p, true, t)
}
fn guide(ui: &mut Ui, p: &mut Pen, t: f32) {
    heading(p, 360., 133., 499., 64., "FIELD GUIDE", t);
    let sc = hit(ui, B::Index(8), 360., 487., 618., 555.);
    actor(
        &mut {
            let mut q = p.at(366., 627., 2.94 * sc);
            q.wash = 6;
            q
        },
        &Actor {
            kind: 8,
            time: t,
            angle: 1.28 + 0.26 * (t * 0.59).sin(),
            cycle: t * 2.,
            run: 0.12,
            variation: 1,
            ..Default::default()
        },
    );
    underline(p, 360., 790., 174.);
    p.word(360., 753., 32., 311., "THE WIDOW", PAPER);
    for (j, (key, name, tag)) in [
        (B::Journal, "SHADOWS", "18 ENTRIES"),
        (B::Index(17), "THE TURNED", "5 ENTRIES"),
        (B::Index(22), "OUTLAWS", "6 ENTRIES"),
        (B::Help, "HOW TO PLAY", "CONTROLS"),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 906. + 140. * j as f32;
        if j > 0 {
            line(p, y - 70.)
        }
        let sc = hit(ui, key, 360., y, 641., 137.);
        p.left(54., y, 34. * sc, 351., name, PAPER);
        p.text(601., y, 22., 181., tag, FOG, 1., 1.);
        chevron(p, 657., y, 1., PAPER);
    }
}

pub fn exhibit(q: &mut Pen, id: usize) {
    if id == 16 {
        crate::india::sketch(&mut q.pose(-24., -62., 0.82, 0.82, 0.04), 4, false);
        crate::india::sketch(&mut q.pose(34., 69., -0.79, 0.79, 0.16), 4, false);
    } else {
        crate::india::sketch(q, id, false)
    }
}

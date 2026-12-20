//! The broken line at Perch. Each district owns its point of interest. The
//! paper map, live geometry, touch target and saved claim all share that key.
use crate::{
    game::{Game, Scene},
    ink::*,
    plant::BOOTS,
    range::*,
    trail::{self, Place},
};

pub const FIRST: u8 = 64;
pub struct Entry(pub &'static str, pub u8);
pub const BOOK: [Entry; 32] = [
    Entry("PERCH STATION", 1),
    Entry("THE LUCKY MULE", 0),
    Entry("DRY MOUTH", 2),
    Entry("BELL ORCHARD", 3),
    Entry("THE WIRE OFFICE", 4),
    Entry("RUTH HOUSE", 5),
    Entry("ASH CHAPEL", 6),
    Entry("THE EXPRESS", 7),
    Entry("RED FLAG STOP", 4),
    Entry("ODDS END", 0),
    Entry("MILE TWELVE", 2),
    Entry("THE LOW CRIB", 5),
    Entry("SOUTH RELAY", 3),
    Entry("THE SPLIT ROOF", 6),
    Entry("HUSH SCHOOL", 1),
    Entry("MOURNING CAR", 7),
    Entry("NIGHT SIDING", 5),
    Entry("SNAKE EYES", 0),
    Entry("DROWNED WELL", 2),
    Entry("THORN FARM", 4),
    Entry("GLASS RELAY", 6),
    Entry("THE CHARRED INN", 1),
    Entry("PINE CROSS", 3),
    Entry("COAL RUN", 7),
    Entry("THE ROUNDHOUSE", 1),
    Entry("WIDOWS PURSE", 0),
    Entry("SALT TOWER", 2),
    Entry("BLACK SILK ACRES", 3),
    Entry("END OF THE LINE", 4),
    Entry("THE LOST SURGERY", 5),
    Entry("HOLLOW BELL", 6),
    Entry("THE LAST CAR", 7),
];
pub fn entry(a: Place) -> &'static Entry {
    &BOOK[(a.kind - FIRST) as usize]
}
pub const BENEFIT: [&str; 8] = [
    "TRY YOUR LUCK",
    "6 GOLD",
    "HEAL ONE WOUND",
    "GAIN A SHIELD",
    "12 GOLD",
    "HEAL ONE WOUND",
    "GAIN 30 XP",
    "4 GOLD AND A SHIELD",
];
pub fn scatter(i: i32, j: i32, mut emit: impl FnMut(Place)) {
    let base = START + V(i as f32 * 1710., j as f32 * 2050.);
    let mut put = |n: u8, v: V| {
        emit(Place {
            at: base + v,
            kind: FIRST + n,
            id: (i, j, FIRST + n),
        })
    };
    if (i, j) == (0, 0) {
        put(0, crate::basin::SITES[6].1 + V(224., -281.));
        put(1, V(600., -678.));
        return;
    }
    let salt = noise((i as u32).wrapping_mul(91163) ^ (j as u32).wrapping_mul(33719));
    let town = crate::homestead::town(i, j).is_some();
    if town && salt % 3 == 0 {
        return;
    }
    // A shuffled 8 by 4 block visits the full set. Keep the centre
    // free in towns and leave occasional empty stretches in open country.
    if !town && salt % 8 == 0 {
        return;
    }
    let offset = noise((i.div_euclid(8) as u32).wrapping_mul(173) ^ (j.div_euclid(4) as u32)) % 32;
    let mut n = ((i.rem_euclid(8) * 13 + j.rem_euclid(4) * 8) as u32 + offset) % 32;
    if town && n % 8 == 0 {
        n += 1
    }
    let mut at = if town {
        V(-588., 705.)
    } else {
        V(
            (if salt % 2 == 1 { 1. } else { -1. }) * (470. + rnd(salt ^ 259) * 117.),
            -794. + rnd(salt ^ 522) * 94.,
        )
    };
    let mut loc = base + at;
    if crate::prairie::pasture(loc).is_some() || (crate::prairie::nearest(loc).1 - loc).len() < 550. {
        at = V(498., -717.);
        loc = base + at;
        if crate::prairie::pasture(loc).is_some() {
            return;
        }
    }
    let p = base + at;
    let col = ((p.0 + 94.) / crate::homestead::SPAN).round() as i32;
    let row = ((p.1 - START.1 - 515. - (p.0 - START.0) * 0.19) / 2180.).round() as i32;
    let d = p - crate::homestead::post(col, row);
    if d.0.abs() < width(n as u8) + 58. && d.1.abs() < 133. {
        if n % 8 == 0 {
            at.0 -= 244.;
            at.1 -= 46.4;
        } else {
            at.1 += 175.;
        }
    }
    put(n as u8, at)
}
pub fn width(kind: u8) -> f32 {
    [159., 39., 75., 109., 67., 133., 91., 143.][(kind % 8) as usize]
}
fn nearby(f: &Fight) -> Option<Place> {
    if f.dead > 0. || f.done > 0. || f.caught.is_some() {
        return None;
    }
    let pos = f.hero + BOOTS;
    let mut best = None;
    trail::near(pos, |a| {
        if a.kind >= FIRST && !f.bag.opened.contains(&a.id) {
            let d = pos - a.at;
            if d.1 > -39. && d.1 < 232. && d.0.abs() < width(a.kind) + 54. {
                best = Some(a)
            }
        }
    });
    best
}
pub fn approach(f: &Fight) -> Option<Place> {
    if f.below {
        return None;
    }
    nearby(f).filter(|&a| entry(a).1 == 0)
}
pub fn outcome(slot: u32) -> u8 {
    match slot % 5 {
        0 => 3,
        1 => 4,
        _ => 1,
    }
}
impl Game {
    pub(crate) fn inspect_site(&mut self) {
        if self.scene != Scene::Play {
            return;
        }
        let Some(a) = approach(&self.f) else { return };
        self.roll = 0;
        self.settled = false;
        self.visit = Some(a);
        self.goto(Scene::Discovery);
    }
    // The abandoned stops still contain useful supplies. Crossing the
    // threshold never interrupts a fight or opens a page of dialogue.
    pub(crate) fn provisions(&mut self) {
        let Some(a) = nearby(&self.f) else { return };
        let kind = entry(a).1;
        if kind == 0 {
            return;
        }
        self.claim(a);
        let f = &mut self.f;
        let gold = match kind {
            1 => 6,
            4 => 12,
            7 => 4,
            _ => 0,
        };
        f.bag.coins += gold;
        f.t.cash += gold;
        match kind {
            2 | 5 => {
                if f.t.hp == f.t.max() {
                    f.shield = 1;
                }
                f.t.hp = (f.t.hp + 1).min(f.t.max());
            }
            3 | 7 => f.shield = 1,
            6 => {
                f.award(30);
                f.g = f.t.stat();
            }
            _ => {}
        }
        self.cues.push(Cue::Stop(a.kind % 8));
    }
    fn claim(&mut self, a: Place) {
        self.f.bag.opened.insert(a.id);
        if self.f.bag.pin.is_some_and(|(v, _)| (v - a.at).len() < 2.) {
            self.f.bag.pin = None;
        }
    }
    pub(crate) fn pull(&mut self) {
        let Some(a) = self.visit else { return };
        if self.scene != Scene::Discovery
            || self.roll != 0
            || entry(a).1 != 0
            || self.f.bag.opened.contains(&a.id)
            || self.f.t.curse
            || (self.f.t.ambush && self.f.t.wave == 5)
        {
            return;
        }
        self.claim(a);
        // The campaign generator is seeded per ride. Mix the site too,
        // so the first machine of successive districts does not repeat.
        let n = crate::ink::noise(
            self.f.rng ^ (a.at.0 as i32 as u32).rotate_left(13) ^ a.at.1 as i32 as u32 ^ self.save.runs,
        );
        self.roll = outcome(n);
        self.age = 0.;
        self.cues.push(Cue::Reload);
    }
    pub(crate) fn reels(&mut self, prev: f32) {
        if (self.age * 11.) as u32 != (prev * 11.) as u32 && self.age < 1.66 {
            self.cues.push(Cue::Tap);
        }
        for t in [0.93, 1.32, 1.71] {
            if prev < t && self.age >= t {
                self.cues.push(Cue::Click)
            }
        }
        if self.age < 1.88 {
            return;
        }
        self.settled = true;
        let f = &mut self.f;
        match self.roll {
            1 | 4 => {
                let n = if self.roll == 4 { 32 } else { 8 };
                f.bag.coins += n;
                f.t.cash += n;
                if self.roll == 4 {
                    f.t.hp = f.t.max();
                    f.shield = 1;
                }
            }
            2 => {
                if f.t.hp == f.t.max() {
                    f.shield = 1;
                }
                f.t.hp = f.t.max();
            }
            _ => f.t.curse = true,
        }
        self.cues
            .push(if self.roll == 3 { Cue::Boss } else { Cue::Gift });
    }
}

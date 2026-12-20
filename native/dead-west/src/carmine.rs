//! The last five contact IDs tune the original wet ink simulation.
//! The first six use the player's existing Fan, Jet or Blot setting.
use crate::ink::*;
use crate::range::*;
pub const FIRST: u8 = 6;
pub const COUNT: u8 = 5;
pub fn red(mark: u8) -> bool {
    (FIRST..FIRST + COUNT).contains(&mark)
}
pub fn wash(c: u32) -> bool {
    let r = (c >> 16) & 255;
    let g = (c >> 8) & 255;
    let b = c & 255;
    r > g + 6 && r > b + 5 && b.abs_diff(g) < 21
}
pub fn dye(marker: u8, d: u8) -> u8 {
    if red(marker) && d == 0 {
        1
    } else {
        d
    }
}
pub struct Flow {
    pub size: f32,
    pub time: f32,
    pub spread: f32,
    pub trails: u32,
    pub width: f32,
    pub lift: f32,
    pub bend: f32,
    pub start: f32,
    pub stop: f32,
    pub branch: f32,
    pub split: f32,
    pub back: f32,
    pub shreds: u32,
}
pub fn flow(id: u8) -> Flow {
    let mut f = Flow {
        size: 1.,
        time: 1.,
        spread: 1.85,
        trails: 6,
        width: 1.,
        lift: 1.,
        bend: 1.,
        start: 0.15,
        stop: 0.41,
        branch: 0.,
        split: 0.,
        back: 1.,
        shreds: 9,
    };
    match id {
        // Heavy wet strokes hold together before they roll down.
        6 => {
            f.width = 1.29;
            f.spread = 1.65;
            f.time = 1.16;
            f.size = 1.06;
            f.trails = 8;
            f.stop = 0.51;
            f.lift = 1.22;
            f.back = 1.19;
            f.shreds = 6;
        }
        // The centre of a narrow jet runs ahead of the torn outer edges.
        7 => {
            f.trails = 5;
            f.width = 0.81;
            f.size = 1.23;
            f.spread = 0.76;
            f.time = 0.96;
            f.bend = 0.55;
            f.branch = 0.38;
            f.stop = 0.29;
            f.lift = 0.68;
            f.shreds = 8;
        }
        // Two uneven lobes part with a film that stretches between them.
        8 => {
            f.split = 0.37;
            f.trails = 8;
            f.bend = 0.73;
            f.spread = 1.06;
            f.start = 0.075;
            f.stop = 0.245;
            f.width = 1.04;
            f.time = 1.09;
            f.shreds = 11;
        }
        // Short moving comb of droplets and paper-fine filaments.
        9 => {
            f.trails = 10;
            f.size = 0.94;
            f.width = 0.55;
            f.spread = 2.71;
            f.lift = 1.31;
            f.start = 0.04;
            f.stop = 0.17;
            f.bend = 1.39;
            f.back = 0.84;
            f.shreds = 20;
        }
        // The far side breaks loose first. A second rivulet trails it.
        10 => {
            f.trails = 7;
            f.width = 1.12;
            f.bend = 1.37;
            f.spread = 1.45;
            f.time = 1.2;
            f.lift = 1.62;
            f.branch = 0.28;
            f.back = 1.42;
            f.shreds = 10;
        }
        _ => {}
    }
    f
}
pub fn swatch(p: &mut Pen, id: u8, d: u8) {
    let z = Fx {
        a: Art::Spray(false, false, crate::range::InkLoad::Creature),
        p: ZERO,
        d: V(1., -0.23),
        salt: 1158,
        time: 0.086,
        life: 0.53,
    };
    p.wash = 0;
    crate::pulse::spill(p, &z, false, false, if d == 0 { 2 } else { d }, id)
}
pub fn transfer(z: &Fx, heavy: bool, id: u8) -> crate::fall::Stain {
    let mut stain = crate::fall::Stain::transfer(z, heavy);
    if red(id) {
        let f = flow(id);
        let d = z.d.unit();
        stain.at = z.p
            + d * ((stain.at - z.p - V(0., 13.)).len() * f.size)
            + V(0., 13. * f.lift)
            + d.normal() * (f.bend * 6. * (rnd(z.salt & 65535) - 0.5));
        stain.size *= f.width.sqrt().min(1.08);
    }
    if matches!(z.ink_load(), crate::range::InkLoad::Person(_)) {
        // A contact is near the chest. Project its exit direction onto
        // the ground at boot height, retaining the ink style's sideways curl.
        let delta = stain.at - z.p;
        stain.at = z.p + crate::plant::BOOTS + V(delta.0, (delta.1 - 13.) * 0.42);
    }
    stain
}

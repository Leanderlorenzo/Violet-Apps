//! A quiet exposure of the next landmark, between chapters.
use crate::{cast::*, ink::*};
pub fn scene(p: &mut Pen, t: f32, n: u32) {
    let mut r = p.at(362., 831., 1.);
    crate::trail::vista(&mut r, t, n);
    crate::dirt::cast(p, crate::range::V(267., 1026.), 2., 1, 55, 0., 1.);
    actor(
        &mut p.at(265., 1027., 2.11),
        &Actor {
            angle: 0.32,
            time: t,
            ..Actor::default()
        },
    );
}

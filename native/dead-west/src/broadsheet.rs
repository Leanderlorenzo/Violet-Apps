//! Inspect each ride bonus directly. Only a rider's saved trip can
//! supply held items on this page. An inspection never grants an item.
use crate::{etching::*, game::Key as B, ink::*, ui::Ui};
pub fn trinkets(ui: &mut Ui, p: &mut Pen) {
    p.wash = 0;
    let i = ui.g.keepsake;
    let t = if ui.g.save.motion { ui.g.t } else { 0. };
    let bits =
        ui.g.save
            .ticket
            .as_ref()
            .map_or(0, |ticket| ticket.trinkets);
    ui.round(p, B::Back, 77., 133., -1.);
    crate::cinder::title(p, 360., 141., 390., 57., "TRINKETS", PAPER, t);
    let settle = if ui.g.save.motion {
        (1. - ui.g.age * 4.).max(0.).powi(3)
    } else {
        0.
    };
    let y = 494. + (t * 1.61).sin() * 9. + 65. * settle;
    for (j, (x, z)) in [(134., 380.), (524., 311.), (575., 561.), (173., 664.)]
        .into_iter()
        .enumerate()
    {
        let s = (1. + 0.26 * (t * 1.72 + j as f32 * 2.9).sin()) * if j % 2 == 0 { 1. } else { 0.45 };
        p.at(x, z, s)
            .solid("0 -21 4 -3 16 0 3 4 -1 21 -4 4 -15 0 -4 -3 Z", PAPER);
    }
    let mut q = p.at(360., y, 5.06 - 1.2 * settle);
    crate::trail::keepsake(&mut q, i as u8 + 1, t * 0.89 + 0.3);
    crate::cinder::title(
        p,
        360.,
        780.,
        536.,
        62.,
        ["SOCK", "HAT", "CIGAR", "COIN"][i],
        PAPER,
        t,
    );
    p.word(
        360.,
        877.,
        37.,
        592.,
        [
            "MOVE 12% FASTER",
            "12% MORE DAMAGE",
            "16% LESS RELOAD TIME",
            "25% MORE GOLD",
        ][i],
        PAPER,
    );
    p.word(
        360.,
        951.,
        25.,
        544.,
        if bits & (1 << i) != 0 {
            "IN YOUR SADDLEBAG"
        } else {
            "NOT CARRIED"
        },
        FOG,
    );
    for j in 0..4 {
        let x = 119. + j as f32 * 161.;
        let sc = ui.zone(B::Keepsake(j), x, 1131., 150., 161.);
        let mut q = p.at(x, 1131., sc);
        if j == i {
            q.dot(0., 0., 66., PAPER)
        } else {
            q.ring(0., 0., 65., 1.8, FOG)
        }
        crate::trail::keepsake(&mut q.at(0., 0., 1.24), j as u8 + 1, 0.25);
        if bits & (1 << j) != 0 {
            underline(&mut q, 0., 84., 51.)
        }
    }
    p.word(
        360.,
        1316.,
        26.,
        622.,
        "FOUND IN CHESTS  /  LASTS ONE RIDE",
        FOG,
    );
    crate::camp::dock(ui, p, 1);
}

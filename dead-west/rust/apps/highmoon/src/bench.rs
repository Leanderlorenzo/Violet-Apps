//! The four magic seals. All locations live in the illustration's space.
//! Dragged marks preview there. Spending always takes a separate press.
use crate::{
    book::*,
    dusk::{stroke, BONE, EMBER, FOG, PITCH},
    game::Key as B,
    graphite::smooth,
    ink::*,
    range::V,
    ui::Ui,
};
const LABELS: [V; 4] = [V(521., 389.), V(157., 783.), V(529., 783.), V(174., 389.)];

const GRAY: u32 = 0xff555653;
const IRON: u32 = 0xff28292a;
pub fn accepts(p: V, i: usize) -> bool {
    ((p.0 - 360.) / 291.).powi(2) + ((p.1 - 574.) / 161.).powi(2) < 1.12 || (p - LABELS[i]).len() < 69.
}
fn spots(id: usize) -> [V; 4] {
    // Printed positions in the new plate drawing. Keep the four callouts
    // from drifting off the paper when the highlighted drawing changes.
    let a = match id {
        4 => [(134, -43), (-114, 54), (-32, 3), (-86, -36)],
        16 => [(104, -64), (-61, 84), (72, 41), (-65, -62)],
        2 => [(115, -39), (-146, 34), (5, 34), (-85, -36)],
        17 => [(102, -26), (-166, -8), (-54, 66), (-84, -46)],
        18 => [(199, -29), (-171, 26), (-30, 19), (-138, -32)],
        14 => [(120, -36), (-195, 6), (42, 13), (-73, -39)],
        8 => [(146, -34), (-219, 17), (23, -11), (-83, -29)],
        _ => [(119, -37), (-112, 30), (71, 19), (-82, -37)],
    };
    a.map(|(x, y)| V(x as f32, y as f32))
}
fn emblem(q: &mut Pen, i: usize, c: u32) {
    // Raised intaglio on the dark bench and on the illustrated piece.
    match i {
        0 | 1 => {
            q.path("-35 0 Q 0 -40 35 -1 Q -1 35 -35 0 Z", PITCH, 2.5, c);
            q.oval(0., -1., 14., 15., c, 1., c);
            if i == 0 {
                q.dot(0., -1., 8., PITCH);
                q.dot(3., -4., 2.5, c);
            } else {
                q.solid("0 -17 6 0 0 13 -6 0 Z", PITCH);
                q.stroke("-9 -20 -14 -33 M 0 -21 0 -37 M 10 -20 15 -34", 1.9, c);
            }
            for j in 0..6 {
                let x = j as f32 * 8. - 20.;
                let y = 18. - 0.017 * x * x;
                stroke(q, (x, y), (x * 1.41, y + 10.), 2.1, 0., c);
            }
        }
        2 => {
            q.path(
                "-14 -26 Q 13 -44 20 -19 C 23 -4 15 23 -15 38 C -6 12 -18 2 -14 -26 Z",
                c,
                2.4,
                PITCH,
            );
            q.solid("-11 -13 Q -12 10 -10 25 5 16 10 -16 Z", GRAY);
            q.stroke(
                "-17 -24 21 -14 M -19 -18 20 -9 M -16 -13 17 -5 M 0 3 -7 20",
                3.,
                PITCH,
            );
            q.stroke("-14 -15 18 -7 M -18 -22 22 -12", 1.4, c);
            q.ring(0., -31., 6., 2., c)
        }
        3 => {
            q.star(0., 0., 36., 10, 0.54, 0., c, 0.);
            q.dot(0., 0., 15., IRON);
            q.ring(0., 0., 10., 1.6, c);
            q.dot(0., 0., 4., c);
        }
        4 => {
            q.path(
                "-26 -20 -17 -28 18 -28 26 -18 28 20 Q 11 36 -25 24 Z",
                IRON,
                2.4,
                c,
            );
            q.path("-29 -19 29 -19 22 2 1 11 -22 4 Z", PITCH, 2.1, c);
            q.dot(0., 0., 4., c);
            q.stroke(
                "-19 11 -18 20 -7 22 M 13 22 21 19 22 8 M -24 -13 22 -14",
                1.4,
                c,
            );
        }
        5 => {
            q.ring(0., 1., 27., 2.4, c);
            q.ring(0., 1., 23., 0.96, c);
            q.stroke("-9 -32 8 -32 M 0 -14 0 2 12 7", 3., c);
            q.dot(0., 1., 3.6, c);
            for i in 0..12 {
                let mut m = q.pose(0., 1., 1., 1., i as f32 * 0.5236);
                m.l(0., 17., 0., 21., 2.1, c);
            }
        }
        6 => {
            q.solid(
                "-24 -4 Q -21 -41 5 -31 Q 29 -26 26 1 13 9 8 26 -4 19 -20 34 -14 12 Z",
                c,
            );
            q.solid(
                "-17 -10 -4 -5 -9 4 -17 1 Z M 17 -11 5 -6 7 2 15 0 Z M 0 0 -4 10 3 10 Z",
                PITCH,
            );
            for i in 0..4 {
                let x = -10. + 6. * i as f32;
                q.l(x, 13., x - 4., 26., 2.5, PITCH)
            }
        }
        _ => {
            for j in 0..6 {
                let mut m = q.pose(0., 0., 1., 1., 1.0472 * j as f32);
                stroke(&mut m, (0., 0.), (0., -37.), 5., 0., c);
                m.stroke("-9 -23 0 -16 9 -23 M -6 -28 0 -21 5 -27", 1.8, c);
            }
            q.dot(0., 0., 5., PITCH);
            q.ring(0., 0., 8., 1., c);
        }
    }
}
fn seal(p: &mut Pen, i: usize, s: f32) {
    let mut q = p.at(0., 0., s);
    q.dot(0., 0., 29., PITCH);
    q.ring(0., 0., 28., 1.8, EMBER);
    emblem(&mut q.at(0., 0., 0.66), i, EMBER)
}

pub fn show(ui: &mut Ui, p: &mut Pen) {
    ui.round(p, B::Back, 77., 141., -1.);
    use crate::game::Panel;
    if ui.g.panel == Panel::Rack {
        p.word(360., 137., 48., 366., "RANCH GEAR", BONE);
        crate::camp::rack(ui, p, false, 0.);
        p.word(360., 1485., 27., 532., "SELECT A WEAPON TO INSPECT", FOG);
        return;
    }
    let confirm = ui.g.panel == Panel::Purchase;
    let fitting = matches!(ui.g.panel, Panel::Fitting | Panel::Purchase);
    if fitting {
        p.word(
            322.,
            139.,
            28.,
            330.,
            if ui.g.sel == ui.g.save.equip {
                "EQUIPPED"
            } else {
                "GEAR"
            },
            BONE,
        )
    } else if !ui.g.sheltered {
        let sc = ui.zone(B::Studio, 360., 136., 366., 114.);
        let label = if ui.g.original.is_some() {
            "LEAVE TEST"
        } else {
            "TEST ALL"
        };
        crate::cinder::title(p, 360., 132., 288., 37. * sc, label, BONE, 0.);
        crate::cinder::slash(p, 351., 161., 162., 0.);
    } else {
        p.word(360., 139., 31., 313., "ARMORY", FOG);
    }
    let coin = &mut p.at(564., 138., 1.);
    coin.ring(0., 0., 15., 1.9, EMBER);
    coin.star(0., 0., 10., 5, 0.52, 0.2, EMBER, 0.);
    p.left(592., 139., 25., 95., &ui.g.save.coins.to_string(), BONE);
    let id = ui.g.sel;
    let item = GUNS[id];
    let equipped = id == ui.g.save.equip;
    let load = ui.g.save.load[id];
    let slot = ui.g.slot;
    let clock = if ui.g.save.motion { ui.g.t } else { 0. };
    let flip = if ui.g.save.motion {
        ui.g.flip.powi(2) * ui.g.flip.signum()
    } else {
        0.
    };
    let drag = ui.g.drag_part.filter(|(_, a, b)| (*a - *b).len() > 16.);
    let chosen = drag
        .map(|(i, _, _)| i)
        .or(ui.g.preview)
        .or_else(|| (2 * slot..2 * slot + 2).find(|i| load & (1 << i) != 0));
    let demo = match chosen {
        Some(i) if load & (1 << i) == 0 => switch(load, i),
        _ => load,
    };
    if !fitting {
        ui.round(p, B::Left, 79., 260., -1.);
        ui.round(p, B::Right, 641., 260., 1.);
        p.text(
            360. + flip * 35.,
            257.,
            50.,
            420.,
            item.name,
            BONE,
            0.,
            1.65,
        );
        let pos = RACK.iter().position(|x| *x == id).unwrap_or(0);
        for (i, &entry) in RACK.iter().enumerate() {
            let x = 115. + i as f32 * 70.;
            let sc = ui.zone(B::Shelf(entry), x, 340., 70., 72.);
            p.l(
                x - 26.,
                339.,
                x + 26.,
                339.,
                if pos == i { 9. * sc } else { 2. },
                if pos == i { BONE } else { G },
            );
        }
    } else {
        crate::cinder::title(p, 360., 253., 552., 60., item.name, BONE, clock);
    }
    let mut q = p.pose(
        360. + flip * 93.,
        565.,
        1.,
        1.,
        if fitting {
            -0.048
        } else {
            -0.145 + 0.04 * flip
        },
    );
    if fitting {
        crate::camp::exhibit(&mut q, id)
    } else {
        crate::india::plate(&mut q, id, clock);
    }

    let at = spots(id).map(|v| {
        let (x, y) = q.pt(v.0, v.1);
        V(x, y)
    });
    if equipped {
        for i in 0..4 {
            let loc = LABELS[i];
            let target = at[i];
            let on = i == slot;
            let color = if on && fitting {
                crate::etching::HOT
            } else if on {
                EMBER
            } else {
                BONE
            };
            let item = (2 * i..2 * i + 2).find(|j| demo & (1 << j) != 0);
            let sg = (target.1 - loc.1).signum();
            let sc = ui.zone(B::Slot(i), loc.0, loc.1, 219., 120.);
            let hitw = if i == 3 { 79. } else { 98. };
            ui.g.buttons.push(crate::game::Button {
                origin: target,
                size: V(hitw, 91.),
                key: B::Slot(i),
            });
            let mid = V(loc.0 + (target.0 - loc.0) * 0.34, loc.1 + sg * 55.);
            let dir = (target - mid).unit();
            let v = target - dir * (if item.is_some() { 23. } else { 11. });
            p.l(loc.0, loc.1 + sg * 22., mid.0, mid.1, 1.6, color);
            p.l(mid.0, mid.1, v.0, v.1, 1.6, color);
            if on && drag.is_some() {
                p.ring(
                    target.0,
                    target.1,
                    32. + 5. * (clock * 7.).sin(),
                    1.75,
                    EMBER,
                );
            }
            if let Some(bit) = item {
                if i == 1 {
                    p.l(
                        target.0 - 8.,
                        target.1 - 30.,
                        target.0,
                        target.1,
                        2.6,
                        EMBER,
                    );
                }
                if let Some((n, source, t)) = ui.g.snap.filter(|x| x.0 == bit) {
                    let f = smooth(0., 0.21, t);
                    let mut v = source + (target - source) * f;
                    v.1 -= (f * 3.14159).sin() * 112.;
                    let amt = (1. - smooth(0.21, 0.32, t)) * smooth(0.17, 0.21, t);
                    seal(&mut p.at(v.0, v.1, 1.), n, 1.2 - 0.4 * f + amt * 0.19);
                    if amt > 0.1 {
                        for a in 0..7 {
                            let d = V::dir(a as f32 * 0.8976);
                            let u = target + d * 30.;
                            let v = u + d * (amt * 18.);
                            stroke(p, (u.0, u.1), (v.0, v.1), 2.5, 0., BONE);
                        }
                    }
                } else {
                    seal(&mut p.at(target.0, target.1, 1.), bit, 0.80);
                }
            } else {
                p.dot(target.0, target.1, 12., PITCH);
                p.ring(
                    target.0,
                    target.1,
                    if on { 14. + (clock * 3.).sin() } else { 11. },
                    1.7,
                    color,
                );
                p.l(target.0 - 5., target.1, target.0 + 5., target.1, 2., color);
                p.l(target.0, target.1 - 5., target.0, target.1 + 5., 2., color);
            }
            if fitting && on {
                crate::etching::underline(p, loc.0, loc.1 + 29., 130.);
            }
            p.word(
                loc.0,
                loc.1,
                if on { 32. * sc } else { 27. * sc },
                170.,
                SLOTS[i],
                if fitting { BONE } else { color },
            );
            if on && !fitting {
                stroke(
                    p,
                    (loc.0 - 62., loc.1 + 26.),
                    (loc.0 + 62., loc.1 + 22.),
                    3.8,
                    0.73,
                    BONE,
                );
            }
        }
        let total = points(demo);
        let col = if total > 100 { 0xfff6836f } else { FOG };
        p.word(
            360.,
            888.,
            23.,
            446.,
            &format!("{}   /   100 POINTS", total),
            col,
        );
        for j in 0..20 {
            let x = 213. + 15. * j as f32;
            let c = if j * 5 >= total {
                0xff424546
            } else if total > 100 {
                col
            } else if j * 5 >= points(load) {
                EMBER
            } else {
                BONE
            };
            p.l(x, 925., x + 3., 915., 4.6, c);
        }
        for j in 0..2 {
            let i = slot * 2 + j;
            let v = &PARTS[i];
            let x = if j == 0 { 196. } else { 524. };
            let sc = ui.zone(B::Try(i), x, 1065., 306., 242.);
            let fitted = load & (1 << i) != 0;
            let own = ui.g.save.parts & (1 << i) != 0;
            let active = chosen == Some(i);
            let c = if active { EMBER } else { BONE };
            if active {
                stroke(p, (x - 87., 959.), (x + 102., 959.), 2., 0., c);
                p.stroke(if j==0 {"54 1006 54 961 104 958 M 285 956 335 961 334 1002 M 51 1160 55 1210 113 1212 M 274 1214 337 1210 337 1159"}else{"382 1006 383 961 433 958 M 613 956 663 961 662 1002 M 379 1160 383 1210 441 1212 M 602 1214 665 1210 665 1159"},2.2,BONE);
            }
            if drag.map(|v| v.0) != Some(i) {
                emblem(&mut p.at(x, 1014., sc * 1.04), i, c);
            }
            p.word(x, 1083., 30., 270., v.0, c);
            p.word(x, 1133., 22., 291., v.1, BONE);
            let cost = if fitted {
                "FITTED".to_string()
            } else if own {
                "OWNED".to_string()
            } else {
                format!("{} GOLD", v.2)
            };
            p.word(
                x,
                1177.,
                21.,
                264.,
                &format!("{cost}   /   {} PT", v.3),
                FOG,
            );
        }
        if let Some(i) = chosen {
            let v = &PARTS[i];
            let fitted = load & (1 << i) != 0;
            let own = ui.g.save.parts & (1 << i) != 0;
            let allowed = total <= 100 && (own || ui.g.save.coins >= v.2);
            let label = if total > 100 {
                "OVER POINT LIMIT".to_string()
            } else if fitted {
                "REMOVE".to_string()
            } else if own {
                "FIT".to_string()
            } else if !allowed {
                format!("NEED {} MORE GOLD", v.2 - ui.g.save.coins)
            } else {
                format!("BUY AND FIT   /   {} GOLD", v.2)
            };
            let sc = if allowed {
                ui.zone(B::Part(i), 360., 1286., 566., 128.)
            } else {
                1.
            };
            if fitting && allowed {
                crate::etching::button(&mut p.at(360., 1293., sc), 569., 104.);
                p.word(360., 1293., 34. * sc, 433., &label, PITCH)
            } else {
                action(p, 1286., &label, allowed, sc);
            }
        } else {
            p.word(360., 1284., 25., 573., "TAP A PART TO PREVIEW IT", FOG);
        }
    } else {
        p.word(360., 816., 26., 473., item.class, EMBER);
        p.word(360., 911., 27., 605., item.flavor, BONE);
        let mut t = ui.g.save.fresh(1);
        t.gun = id;
        t.mods = load;
        let g = t.stat();
        for (j, (name, v)) in [
            (
                "DAMAGE",
                if g.pellets > 1 {
                    format!("{:.1} X {}", g.dmg, g.pellets)
                } else {
                    format!("{:.0}", g.dmg)
                },
            ),
            ("SHOTS", g.cap.to_string()),
            ("RELOAD", format!("{:.2} S", g.reload)),
        ]
        .iter()
        .enumerate()
        {
            let x = 167. + 193. * j as f32;
            p.word(x, 1046., 35., 169., v, BONE);
            p.word(x, 1107., 22., 164., name, FOG);
        }
        let own = ui.g.save.owned & (1 << id) != 0;
        let allowed = own || ui.g.save.coins >= item.price;
        let label = if own || item.price == 0 {
            "EQUIP".into()
        } else if !allowed {
            format!("NEED {} MORE GOLD", item.price - ui.g.save.coins)
        } else {
            format!("BUY AND EQUIP   /   {} GOLD", item.price)
        };
        let ask = fitting && !own && item.price > 0 && !confirm;
        let sc = if allowed {
            ui.zone(
                if ask {
                    B::Browse(Panel::Purchase)
                } else {
                    B::Buy
                },
                360.,
                if confirm { 1215. } else { 1286. },
                586.,
                132.,
            )
        } else {
            1.
        };
        if fitting && allowed {
            let y = if confirm { 1215. } else { 1286. };
            crate::etching::button(&mut p.at(360., y, sc), 576., 99.);
            let caption = if confirm {
                format!("SPEND {} GOLD", item.price)
            } else if ask {
                format!("BUY   /   {} GOLD", item.price)
            } else {
                label
            };
            p.word(360., y, 35. * sc, 448., &caption, PITCH);
            if confirm {
                let s = ui.zone(B::Browse(Panel::Fitting), 360., 1346., 555., 93.);
                p.word(360., 1346., 26. * s, 370., "CANCEL", BONE)
            }
        } else {
            action(p, 1286., &label, allowed, sc);
        }
    }
    if fitting {
        if ui.g.sheltered {
            let sc = ui.zone(B::Back, 360., 1483., 530., 100.);
            p.word(360., 1483., 30. * sc, 480., "BACK TO RANCH GEAR", BONE)
        } else {
            crate::camp::dock(ui, p, ui.g.tab);
        }
    } else {
        let sc = ui.zone(B::Back, 545., 1422., 270., 119.);
        p.word(545., 1422., 28. * sc, 224., "DONE", FOG);
        let sc = ui.zone(B::Seals, 200., 1422., 355., 119.);
        p.word(
            200.,
            1422.,
            27. * sc,
            296.,
            ["ADD A RELIC", "FIRST LIGHT", "LEAD BOOT", "MAGPIE"][ui.g.save.seals[id] as usize],
            BONE,
        );
    }
    if let Some((i, _, pos)) = drag {
        let mut q = p.at(pos.0, pos.1 - 41., 1.48);
        q.dot(0., 0., 39., PITCH);
        emblem(&mut q, i, EMBER);
    }
}
fn action(p: &mut Pen, y: f32, s: &str, active: bool, sc: f32) {
    if active {
        let mut q = p.at(360., y, sc);
        crate::ui::swipe(&mut q, (191. + s.len() as f32 * 22.).min(570.), 93.);
        q.text(0., 0., 38., 462., s, PITCH, 0., 1.77);
    } else {
        p.word(360., y, 28., 502., s, FOG)
    }
}

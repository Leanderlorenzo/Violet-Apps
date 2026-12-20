//! Poses and the separate runs of drawings used at contact, smoke, and recovery.
use crate::{cast::*, ink::*, range::*};
use std::f32::consts::TAU;
pub fn coin(p: &mut Pen) {
    // A chipped die, milled rim and a dark crescent under the raised star.
    let edge = "-15 -1 Q -16 -12 -4 -16 C 4 -18 14 -13 16 -4 Q 18 9 7 14 C -6 19 -15 12 -15 -1 Z";
    let mut rim = p.at(-1.5, 2.5, 1.);
    rim.path(edge, K, 2.2, W);
    for i in 0..9 {
        let v = V::dir(0.82 + i as f32 * 0.25);
        rim.l(v.0 * 14., v.1 * 14., v.0 * 16., v.1 * 16., 1., W);
    }
    p.path(edge, 0xffc7c6c5, 1.75, K);
    p.solid("-13 3 Q -14 -16 5 -14 11 -11 -7 10 Z", W);
    arc(p, 12.6, 0.31, 4.91, 1.15, K);
    arc(p, 11., 0.6, 2.2, 1.4, W);
    p.star(0., 0., 10.8, 5, 0.46, -1.68, K, 0.);
    p.stroke("0 -7 1 -1 6 -2 M -1 1 -5 6", 0.98, W);
}
pub fn organ(q: &mut Pen) {
    // Asymmetric ventricle, breathing tubes and a fork of pale capillaries.
    let valve="-12 -8 -17 -17 -10 -20 -6 -13 -3 -14 -4 -22 2 -23 3 -15 Q 15 -20 15 -10 10 -7 C 20 -7 20 3 12 14 Q 9 20 8 23 C 1 19 -11 18 -16 7 Q -20 -1 -12 -8 Z";
    q.path(valve, K, 2.7, W);
    q.solid("-13 -4 C -18 3 -9 13 5 17 Q -4 10 -1 0 -5 -6 Z", 0xff48484d);
    q.stroke("-11 -16 -8 -10 M -2 -19 -1 -12 M -12 -5 Q -5 -13 6 -9 M -4 -2 Q 1 -8 10 -5 M 2 -4 Q 8 1 5 9 7 16 M 5 7 1 4 -3 5 M 6 4 11 1 12 -2 M -10 1 -5 -2 M -12 5 -10 9",1.52,W);
    q.stroke("-6 11 -1 14 M -5 9 1 13 M 9 8 12 5 M 8 12 11 9", 0.81, W);
    q.oval(10., -12., 3.2, 2.6, K, 1.4, W);
}
pub fn heart(p: &mut Pen, filled: bool) {
    let path =
        "0 -6 C -7 -22 -24 -15 -18 -2 Q -16 4 -1 17 C 3 13 20 0 18 -9 Q 17 -17 9 -15 Q 4 -14 0 -6 Z";
    p.stroke(path, 5.1, W);
    p.shape(path, if filled { K } else { 0 }, 2.3);
    if filled {
        p.solid(
            "-16 -6 Q -12 -18 -2 -9 0 -5 Q 5 -14 13 -12 Q 0 -5 -8 6 Z",
            0xff48474c,
        );
        p.stroke("1 12 11 2 M 3 8 12 -2 M 6 4 14 -5", 0.83, W);
        p.stroke(
            "-14 -3 Q -16 -10 -10 -11 M -11 1 -10 2 M 4 10 13 -1",
            1.27,
            W,
        );
        p.ink("-18 -8 -19 -4 M -14 5 -3 16 M 2 15 11 6", 0.9)
    } else {
        p.ink("-14 -2 -10 -6 M -11 1 -7 -3 M 6 -13 0 -3 5 -1 -1 6", 1.28)
    }
}
pub fn arc(p: &mut Pen, r: f32, from: f32, len: f32, w: f32, c: u32) {
    let n = (r * len.abs() / 7.).ceil().clamp(1., 90.) as i32;
    let mut u = V::dir(from) * r;
    for i in 1..=n {
        let v = V::dir(from + len * i as f32 / n as f32) * r;
        p.l(u.0, u.1, v.0, v.1, w, c);
        u = v
    }
}
pub fn shadow(p: &mut Pen, x: f32, y: f32, r: f32) {
    p.oval(x, y, r * 0.79, 3.2, MID_STROKE, 0., K);
}
const MID_STROKE: u32 = 0xffb9b6ae;
use crate::dirt;
pub(crate) fn foe(p: &mut Pen, e: &Enemy, b: &crate::rig::Body, m: &crate::graphite::Model, style: u8) {
    let s = e.scale();
    let sweep = (e.wind > 0. && e.sweep()) || (e.dash > 0. && e.k >= 7 && e.pattern % 3 == 2);
    let u = if e.dash > 0. {
        1. - e.dash / e.span()
    } else {
        0.
    };
    if e.wind > 0. && (e.travel > 0. || e.breed == Breed::Weaver) {
        let a = e.aim();
        let pos = e.p + e.dir * e.travel.max(0.) + crate::plant::BOOTS;
        if e.travel > 0. {
            let mut q = p.at(pos.0, pos.1, 1.);
            for j in 0..15 {
                arc(
                    &mut q,
                    e.radius() + 24. + 23. * (1. - a),
                    j as f32 * 0.419,
                    0.05 + a * 0.23,
                    0.9 + a,
                    0xff53413d,
                );
            }
        } else {
            for side in [-1., 1.] {
                let tip = pos + e.dir * (a * 164.) + e.dir.normal() * side * 17.;
                p.l(pos.0, pos.1 - 39., tip.0, tip.1 - 18., 1.2, 0xff696777);
            }
        }
    }
    if sweep {
        // The inner broken ring gathers before the planted sweep. Its radius
        // follows the contact test, including the short forward step.
        let r = e.radius() + 127.;
        let mut ground = p.at(e.p.0, e.p.1, 1.);
        for i in 0..27 {
            let a = i as f32 * TAU / 27. + u * 0.36;
            let n = (e.id * 90 + i) & 0xfff;
            let amt = if e.wind > 0. { e.aim() } else { 1. - u };
            if rnd(n) < amt * 1.3 {
                arc(
                    &mut ground,
                    r * (0.89 + 0.11 * amt) - rnd(n + 9) * 9.,
                    a,
                    0.16 * amt,
                    1.15 + rnd(n + 3),
                    0xff4c4844,
                );
            }
        }
        if (0.12..0.88).contains(&u) {
            for j in 0..7 {
                let angle = u * 6.24 + j as f32 * 0.91;
                arc(
                    &mut ground,
                    r - 22. + rnd(j + 3) * 18.,
                    angle,
                    0.84,
                    4.7 * (1. - u),
                    K,
                );
                arc(
                    &mut ground,
                    r - 24. + rnd(j + 3) * 18.,
                    angle,
                    0.48,
                    1.96 * (1. - u),
                    W,
                );
            }
        }
    }
    // A rake writes its own tapered ribbon from the last 75 ms of claw
    // motion. Stopped claws leave no mark. Each strand has a split nib.
    if e.samples >= 3 && (0.06..0.88).contains(&u) {
        for i in 0..2 {
            let span = (e.cuts[0][i] - e.cuts[e.samples - 1][i]).len();
            if span < 13. {
                continue;
            }
            let radius = (span * 0.062).min(9.);
            for j in 1..e.samples {
                let a = e.cuts[j - 1][i];
                let z = e.cuts[j][i];
                let n = (z - a).unit().normal();
                let v = j as f32 / e.samples as f32;
                let r = radius * (1. - v * v);
                let t = n * r;
                let pt = |x: V| (x.0, x.1);
                p.poly(
                    &[pt(a - t), pt(a + t), pt(z + t * 0.82), pt(z - t * 0.88)],
                    K,
                    0.,
                    0,
                );
                p.line(pt(a + t * 0.37), pt(z + t * 0.32), r * 0.42, W);
                if j > 1 {
                    p.line(pt(a - t * 1.65), pt(z - t * 1.56), r * 0.23, K);
                }
            }
        }
    }
    let mut q = p.at(e.p.0, e.p.1 + s * FEET, s);
    if e.dash > 0. && (0.05..0.72).contains(&u) || (style != 2 && e.hit > 0.61) {
        let force = if e.hit > 0.61 {
            e.impulse * (e.hit * 28.)
        } else {
            e.vel * 0.092
        };
        let drag = crate::graphite::P::ground(force * (1. / s));
        for (j, v) in [
            b.head,
            b.limbs[crate::stride::contacts(e.k) - 2].tip,
            b.limbs[crate::stride::contacts(e.k) - 1].tip,
        ]
        .into_iter()
        .enumerate()
        {
            crate::fall::sweep(
                &mut q,
                v - drag,
                v,
                if j == 0 { 4. } else { 2.3 },
                e.id * 71 + j as u32,
            );
        }
    }
    let emergence = crate::graphite::smooth(0.12, 0.55, e.born);
    exposure(
        &mut q, b, m, style, e.flare, e.critical, emergence, e.impulse,
    );
}
pub fn exposure(
    q: &mut Pen,
    b: &crate::rig::Body,
    m: &crate::graphite::Model,
    style: u8,
    flash: f32,
    crit: bool,
    fade: f32,
    axis: V,
) {
    let bright = flash > 0.;
    if bright && style == 1 {
        let d = axis * (-13. - 9. * (flash * 32.).sin());
        m.draw(&mut q.at(d.0, d.1, 1.), b.id, b.t, true, fade);
    }
    let white =
        bright && (style == 0 && flash > 0.018 || style == 2 || (style == 1 && flash < 0.083) || crit);
    m.draw(q, b.id, b.t, white, fade);
    if crit && flash > 0.046 && flash < 0.188 {
        bones(q, b, m.lean);
    }
}
// Only the inner carapace prints through the second exposure. Its curves
// follow the posed spine and the first joint of each leg.
pub(crate) fn bones(q: &mut Pen, b: &crate::rig::Body, lean: V) {
    use crate::graphite::{P, Z};
    let at = |v: P| {
        let s = v.project(lean);
        (s.0, s.1)
    };
    let c = 0xff56565b;
    let s = b.s;
    let back = b.hip.mix(b.chest, 0.14);
    for i in 0..7 {
        let t = i as f32 * 0.129;
        let v = back.mix(b.chest, t);
        let end = v.mix(b.chest, 0.085 / (1. - t));
        q.line(at(v), at(end), 2.9, c);
        for side in [-1., 1.] {
            let a = (t * 2.97).sin();
            let tip = s * (side * (4.6 + 6.3 * a));
            q.quad(
                at(v),
                at(v + tip * 1.64 + b.f * 3. + Z * 3.),
                at(v + tip - Z * (3.7 + 4. * a) - b.f * 2.),
                1.68,
                c,
            )
        }
    }
    for l in &b.limbs[..crate::stride::contacts(b.k)] {
        let a = l.base.mix(l.elbow, 0.14);
        q.line(at(a), at(l.elbow.mix(a, 0.12)), 1.6, c);
        q.line(
            at(l.elbow.mix(a, 0.07)),
            at(l.elbow.mix(l.wrist, 0.52)),
            1.13,
            0xff838388,
        );
    }
}
fn facing(f: &Fight) -> f32 {
    if f.hurt > 0.43 && f.impact.0.abs() > 0.21 {
        -f.impact.side()
    } else {
        f.hand()
    }
}
pub(crate) fn hero(p: &mut Pen, f: &Fight) {
    let side = facing(f);
    let s = crate::boots::SIZE;
    let riding = !f.below && f.horse.aboard();
    let shift = if riding {
        f.horse.rider_offset() + f.horse.at - f.hero - crate::plant::BOOTS
    } else {
        ZERO
    };
    let throw = (f.horse.throw / 0.60).clamp(0., 1.);
    let shift = shift
        + V(
            -throw * 23. * f.horse.flee.0,
            -throw * 54. - (throw * 3.14159).sin() * 45.,
        );
    let mut q = p.pose(
        f.hero.0 + shift.0,
        f.hero.1 + FEET * s + shift.1,
        side * s,
        s,
        if riding {
            f.horse.lean()
        } else {
            -0.86 * (throw * 3.14159).sin()
        },
    );
    actor(
        &mut q,
        &Actor {
            time: f.time,
            acting: Some(f.acting),
            variation: if f.hurt > 0. {
                f.wounds
            } else {
                f.fired as u32
            },
            costume: crate::posse::dress(f.rider),
            seat: riding,
            rein: riding.then(|| f.horse.handhold(side)),
            boots: Some(crate::boots::local(f, side)),
            cycle: if riding { f.horse.gait() } else { f.gait },
            run: if riding { 0.41 * f.run } else { f.run },
            angle: f.aim.1.atan2(f.aim.0 * side),
            recoil: f.recoil,
            reload: if f.reload > 0. {
                1. - f.reload / f.g.reload
            } else {
                0.
            },
            hit: f.hurt,
            weapon: f.t.gun,
            style: f.muzzle,
            hold: f.print.hold,
            flash_age: f.flash_age,
            mods: f.t.mods,
            ..Actor::default()
        },
    );
}
#[cfg(test)]
pub fn draw_world(p: &mut Pen, f: &Fight, motion: bool) {
    compose(p, f, motion, &[])
}
pub fn compose(p: &mut Pen, f: &Fight, motion: bool, stones: &[crate::monument::Stone]) {
    let o = dirt::offset(f, motion);
    let mut q = p.at(o.0, o.1, ZOOM);
    let p = &mut q;

    for fx in &f.fx {
        if matches!(fx.a, Art::Dust | Art::Print | Art::Casing(_) | Art::Boom(_)) {
            effect(p, fx, f.marker, f.print.dye + 4 * f.spatter)
        }
    }

    for nest in &f.nests {
        silk(p, f, nest)
    }
    for trace in &f.traces {
        if trace.foot.on_screen(f.camera, 60.) {
            crate::fall::stepping(p, trace, f.ground)
        }
    }
    for s in &f.stains {
        if s.at.on_screen(f.camera, 330.) {
            s.paint(p, crate::carmine::dye(f.marker, f.print.dye))
        }
    }
    enum Layer {
        Town(crate::homestead::Lot),
        Shale(V, f32, u32),
        Corn(V, f32, u32),
        Stone(usize),
        Ranch(usize),
        Pump(usize),
        Pole(i32, i32),
        Fence(V, f32),
        Place(crate::trail::Place),
        Flower(usize),
        Foe(usize),
        Gang(usize),
        Falling(usize),
        District(crate::homestead::wild::Piece),
        Horse,
        Loose(usize),
        Rider,
    }
    let mut layers = Vec::with_capacity(stones.len() + f.foes.len() + 3);
    let mut actors = Vec::with_capacity(f.foes.len());
    let mut people = Vec::new();
    let mut fallen = Vec::with_capacity(f.falls.len());
    for (i, body) in f.falls.iter().enumerate() {
        if body.at.on_screen(f.camera, 375.) {
            let dark = f.dark();
            let axis =
                V(0.48, -0.199) * (1. - dark) + crate::land::cast_axis(f, body.at) * (dark * 0.64);
            let (delta, prep) = body.prepare(p, axis, (body.at - f.camera) * 0.000073);
            let index = fallen.len();
            fallen.push((i, prep));
            layers.push((body.at.1 + delta, Layer::Falling(index)));
        }
    }
    if !f.below {
        crate::homestead::wild::visible(f.camera, |d| layers.push((d.at.1, Layer::District(d))));
        crate::homestead::outcrops(f.camera, |at, r, id| {
            layers.push((at.1, Layer::Shale(at, r, id)))
        });
        crate::homestead::maize(f.camera, |at, s, id| {
            layers.push((at.1, Layer::Corn(at, s, id)))
        });
        crate::trail::near(f.camera, |site| {
            if site.at.on_screen(f.camera, 360.) {
                layers.push((site.at.1, Layer::Place(site)))
            }
        });
        crate::homestead::visible(f.camera, |lot| layers.push((lot.at.1, Layer::Town(lot))));
        for (i, site) in crate::prairie::RANCH.into_iter().enumerate() {
            if site.on_screen(f.camera, 735.) {
                layers.push((site.1, Layer::Ranch(i)));
                layers.push((site.1 - 34., Layer::Pump(i)));
                for (at, side) in crate::homestead::yard(i) {
                    layers.push((at.1, Layer::Fence(at, side)))
                }
            }
        }
        crate::homestead::poles(f.camera, |i, j| {
            let pos = crate::homestead::post(i, j);
            if (pos.0 - f.camera.0).abs() < HALF_X + 1650. && (pos.1 - f.camera.1).abs() < HALF_Y + 590.
            {
                layers.push((pos.1, Layer::Pole(i, j)))
            }
        });
        for (index, site) in stones.iter().enumerate() {
            layers.push((site.at.1, Layer::Stone(index)))
        }
        for (index, root) in f.patch.roots.iter().enumerate() {
            if root.at.on_screen(f.camera, 158.) && !f.caught.is_some_and(|c| c.root.at == root.at) {
                layers.push((root.at.1, Layer::Flower(index)))
            }
        }
    }
    for e in &f.foes {
        if e.lurk > 0. || !e.p.on_screen(f.camera, 316.) {
            continue;
        }
        if e.outlaw > 0 {
            if f.meal.is_some_and(|m| m.prey == e.id && m.age >= 0.15) {
                continue;
            }
            let feet = e.p + crate::plant::BOOTS;
            let a = crate::tread::Figure::live(e, f.time);
            if let Some(h) = e.saddle {
                h.shadow(p)
            } else {
                a.shadow(p, feet, f.ground, 0.);
            }
            layers.push((feet.1, Layer::Gang(people.len())));
            people.push((e, a));
            continue;
        }
        let pos = crate::stride::foot_origin(e);
        let mut b = crate::rig::live(e, f.time);
        if let Some(a) = f.meal.filter(|m| m.hunter == e.id) {
            let hold = crate::fall::bump(a.age, 0., 0.24, 0.58);
            let bite = a.bite();
            b.head = b.head
                + b.f * (8. * hold - 8. * bite)
                + crate::graphite::P(0., 0., -14. * hold + 12. * bite);
            b.chest = b.chest + b.f * (4. * hold - 5. * bite);
            b.open = 1. - bite;
        }
        if f.horse.lost > 0. && f.horse.killer == e.id {
            let age = 2.55 - f.horse.lost;
            let bite = (age * 12.5).cos() * 0.5 + 0.5;
            let stoop = crate::graphite::smooth(0., 0.34, age)
                * (1. - crate::graphite::smooth(1.94, 2.55, age));
            b.open = 1. - bite * stoop;
            b.head = b.head
                + crate::graphite::P(0., 0., (-31. + 19. * bite) * stoop)
                + b.f * (stoop * (16. - bite * 10.));
            b.chest = b.chest + crate::graphite::P(0., 0., -14. * stoop);
        }
        let mesh = crate::rig::skin(&b, (pos - f.camera) * 0.000073);
        let fade = crate::graphite::smooth(0.12, 0.55, e.born);
        let mut q = p.at(pos.0, pos.1, e.scale());
        let axis = crate::land::cast_axis(f, pos) * 0.64;
        let dark = f.dark();
        mesh.shadow_axis(
            &mut q,
            b.id,
            fade,
            V(0.48, -0.199) * (1. - dark) + axis * dark,
        );
        crate::fall::grounded(&mut q, &b, f.ground, fade);
        layers.push((pos.1, Layer::Foe(actors.len())));
        actors.push((e, b, mesh));
    }
    let v = f.hero + crate::plant::BOOTS;
    let riding = f.horse.aboard() && !f.below && f.caught.is_none() && f.dead == 0.;
    for (i, (h, _)) in f.loose.iter().enumerate() {
        h.shadow(p);
        layers.push((h.at.1, Layer::Loose(i)));
    }
    if f.horse.visible(f) {
        f.horse.shadow(p);
        if !riding && !f.horse.aboard() {
            let nearby = (f.horse.at - v).len() < 136.;
            let depth = if f.horse.coming || nearby {
                f.horse.at.1.min(v.1 - 1.)
            } else {
                f.horse.at.1
            };
            layers.push((depth, Layer::Horse));
        }
    }
    if f.caught.is_none() && !f.meal.is_some_and(|m| m.fatal && m.age >= 0.15) {
        if f.dead == 0. && !riding {
            crate::boots::cast(p, f, facing(f))
        }
        // Lift the rider to the front for contact frames only. He stays
        // readable when the attacker's body covers the hit location.
        let contact = f.foes.iter().any(|e| (e.p - f.hero).len() < 92.);
        layers.push((if contact { v.1 + 265. } else { v.1 }, Layer::Rider))
    }
    // The far sheet of ink leaves the back of the figure. Keep the
    // initial recoil, feet and jaw readable against that moving wash.
    for z in &f.fx {
        if matches!(z.a, Art::Spray(true, _, _)) {
            effect(p, z, f.marker, f.print.dye + 4 * f.spatter)
        }
    }
    layers.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for (_, layer) in layers {
        match layer {
            Layer::District(v) => crate::homestead::wild::draw(p, f, v),
            Layer::Place(place) => crate::trail::draw(p, f, place),
            Layer::Town(lot) => crate::homestead::building(p, f, lot),
            Layer::Ranch(i) => crate::homestead::cabin(p, f, i),
            Layer::Pump(i) => crate::homestead::pump(p, f, i),
            Layer::Fence(at, side) => crate::homestead::fence(p, f, at, side),
            Layer::Pole(i, j) => crate::homestead::pole(p, f, i, j),
            Layer::Shale(at, r, id) => crate::homestead::boulder(p, f, at, r, id),
            Layer::Corn(at, s, id) => crate::homestead::row(p, f, at, s, id),
            Layer::Stone(i) => stones[i].surface(p),
            Layer::Flower(i) => crate::plant::field(p, f, f.patch.roots[i]),
            Layer::Gang(i) => crate::posse::draw(p, people[i].0, &people[i].1),
            Layer::Falling(i) => {
                let (index, prep) = &fallen[i];
                f.falls[*index].paint_body(p, f.style, prep.as_ref());
            }
            Layer::Foe(i) => {
                let (e, b, m) = &actors[i];
                foe(p, e, b, m, f.style);
                if let Some(meal) = f.meal.filter(|a| a.hunter == e.id) {
                    meal.paint(
                        p,
                        crate::stride::foot_origin(e) + b.head.project(m.lean) * e.scale(),
                    );
                }
            }
            Layer::Loose(i) => f.loose[i].0.paint(p, f.time),
            Layer::Horse => f.horse.paint(p, f.time),
            Layer::Rider => {
                if riding {
                    f.horse.paint(p, f.time)
                }
                if f.dead > 0. {
                    crate::boots::down(p, f)
                } else {
                    hero(p, f)
                }
            }
        }
    }
    crate::pulse::flight(p, f);
    crate::posse::shots(p, f);
    crate::trail::reveal(p, f);
    for fx in &f.fx {
        if let Art::Boom(r) = fx.a {
            let mut q = p.at(fx.p.0, fx.p.1, 1.);
            splinters(&mut q, fx.time / fx.life, r, fx.salt & 0xffffff)
        } else if !matches!(
            fx.a,
            Art::Dust | Art::Print | Art::Casing(_) | Art::Spray(true, _, _)
        ) {
            effect(p, fx, f.marker, f.print.dye + 4 * f.spatter)
        }
    }
}

// Lift the underlying paper. Keep the grain visible in the penumbra.
pub fn glow(p: &mut Pen, x: f32, y: f32, r: f32, power: f32) {
    let (x, y) = p.pt(x, y);
    let r = r * p.z;
    if r < 0.95 || power < 0.006 {
        return;
    }
    let clip = p.c.clip();
    let inv = 1. / (r * r);
    for j in ((y - r) as i32).max(clip.y0)..((y + r + 1.) as i32).min(clip.y1) {
        let v = 1. - (j as f32 - y).powi(2) * inv;
        for i in ((x - r) as i32).max(clip.x0)..((x + r + 1.) as i32).min(clip.x1) {
            let u = v - (i as f32 - x).powi(2) * inv;
            if u <= 0. {
                continue;
            }
            let t = &mut p.c.px[j as usize * p.c.w + i as usize];
            // Preserve the colour of the paper at the feathered edge. The
            // old green-channel shortcut left a grey disc around every shot.
            let amount = (256. * power * u * u * u).min(256.) as u32;
            if amount == 0 {
                continue;
            }
            let light = |shift: u32| {
                let c = (*t >> shift) & 255;
                (c + (((255 - c) * amount + 128) >> 8)) << shift
            };
            *t = light(24) | light(16) | light(8) | light(0);
        }
    }
}
fn brush(p: &mut Pen, x: f32, y: f32, len: f32, w: f32, r: f32, c: u32) {
    let mut q = p.pose(x, y, 1., 1., r);
    q.poly(
        &[
            (0., 0.),
            (len * 0.11, -w * 0.77),
            (len * 0.42, -w * 0.65),
            (len, 0.),
            (len * 0.27, w),
            (len * 0.08, w * 0.74),
        ],
        c,
        0.,
        0,
    )
}
fn blast(p: &mut Pen, u: f32, r: f32, n: u32) {
    let a = (u * 15.) as usize;
    let x = [
        0.24, 0.65, 0.9, 1.04, 1., 0.92, 0.76, 0.61, 0.47, 0.32, 0.19, 0.12, 0.05, 0., 0., 0.,
    ][a.min(15)];
    // A base that splits, then a column of brush marks that peels apart.
    if a < 5 {
        let mut q = p.pose(0., 0., x * r / 100., x * r / 100., 0.);
        q.solid("-92 6 -24 -2 -67 -31 -19 -13 -52 -79 -9 -28 -12 -119 11 -54 23 -69 20 -24 85 -82 38 -12 92 -17 53 1 90 21 2 12 -41 24 -32 16 Z",K);
        q.solid(
            "-63 9 -16 0 -25 -14 -7 -6 -9 -62 5 -18 9 -34 13 -10 51 -45 28 -4 65 1 31 7 56 15 0 9 Z",
            W,
        )
    }
    for j in 0..13 {
        let s = n + j * 6;
        let d = (rnd(s) - 0.5) * 1.8;
        let px = d * r * (1. - (1. - u).powi(4));
        let py = -r * (0.6 + 0.9 * rnd(s + 1)) * (1. - d.abs() * 0.8) * u;
        let size = (0.12 + rnd(s + 2) * 0.27) * x * r;
        if size > 1. {
            let mut q = p.pose(px, py, size * 0.1, size * 0.1, d);
            q.solid(
                "-8 7 -7 0 -10 -1 -5 -7 -3 -13 -1 -9 6 -15 5 -8 10 -11 7 -2 9 2 5 8 3 6 0 11 Z",
                K,
            );
            q.stroke("-6 -2 -4 -6 M -2 -8 0 -9 M 5 4 3 6", 0.65, W)
        }
    }
    if u < 0.61 {
        let mut q = p.pose(0., 7., 1., 0.48, 0.);
        for j in 0..5 {
            arc(
                &mut q,
                r * (u * 1.47 + 0.31),
                j as f32 * 1.23,
                0.77,
                4. * (1. - u),
                if j % 2 == 0 { K } else { W },
            )
        }
    }
}
fn splinters(p: &mut Pen, u: f32, r: f32, n: u32) {
    for j in 0..17 {
        let s = n + j * 6;
        let d = (rnd(s) - 0.5) * 1.8;
        let dx = (rnd(s + 3) - 0.5) * r * 2.7 * u;
        let dy = -r * (0.6 + rnd(s + 4)) * 4. * u * (1. - u);
        brush(
            p,
            dx,
            dy,
            4. + 17. * (1. - u),
            0.44 + 3.1 * (1. - u),
            d + u * 5.,
            if j % 4 == 0 { W } else { K },
        )
    }
}

pub(crate) fn effect(p: &mut Pen, z: &Fx, marker: u8, dye: u8) {
    let n = z.salt & 0xffffff;
    let u = (z.time / z.life).clamp(0., 1.);
    let a = z.d.angle();
    let mut q = p.at(z.p.0, z.p.1, 1.);
    let p = &mut q;
    match z.a {
        Art::Organ => {
            let rise = crate::graphite::smooth(0., 0.36, u);
            let sink = crate::graphite::smooth(0.77, 1., u);
            let size =
                (1. - sink) * (0.29 + 1.68 * rise) * (1. + 0.11 * (u * 24.).sin().max(0.).powi(6));
            if size > 0.08 {
                let mut stamp = p.pose(
                    0.,
                    -48. - rise * 98. - sink * 39.,
                    size,
                    size,
                    0.11 * (u * 8.).sin(),
                );
                crate::cinder::relic(&mut stamp, u);
            }
        }
        Art::Chip => {
            for i in 0..8 {
                let v = V::dir(a + 1.91 * (rnd(n + i) - 0.5)) * (u * (21. + 31. * rnd(n + i + 8)));
                brush(
                    p,
                    v.0,
                    v.1 + u * u * 31.,
                    9. * (1. - u),
                    2.65 * (1. - u),
                    a + u * i as f32,
                    if i % 3 == 1 { G } else { K },
                );
            }
        }
        Art::Print => {
            let mut q = p.pose(0., 0., 1., 1., a);
            let c = if u < 0.68 { 0xff655f4c } else { 0xff9b978b };
            q.l(-5., -1., -3., -1., 2., c);
            q.l(0., 0., 5., 0., 2.15, c);
            q.l(-1., 2., 4., 2., 0.92, c)
        }
        Art::Dust => {
            for i in 0..5 {
                let s = n + i * 4;
                let x = (rnd(s) - 0.5) * 40. * u + z.d.0 * u;
                let y = z.d.1 * u - rnd(s + 1) * 43. * (1. - u) * u;
                p.l(
                    x,
                    y,
                    x + 6. * (1. - u),
                    y - 2.,
                    1.7 * (1. - u),
                    if i % 3 == 1 { W } else { G },
                )
            }
        }
        Art::Casing(id) => {
            let dx = if z.d.0 < 0. { -1. } else { 1. };
            let floor = z.d.1;
            let arc = (u / 0.71).min(1.);
            let bounce = (u - 0.71).max(0.) / 0.29;
            let x = dx * (31. + rnd(n) * 44.) * (arc + 0.16 * bounce);
            let y = floor * arc * arc
                - (94. + rnd(n + 13) * 58.) * arc * (1. - arc)
                - 13. * (bounce * 6.283).sin().abs() * (1. - bounce);
            let w = 0.49 * (1. - crate::graphite::smooth(0.84, 1., u));
            shell(
                &mut p.pose(
                    x,
                    y,
                    w,
                    w,
                    (arc + 0.19 * bounce) * dx * 9. + rnd(n + 1) * 3.,
                ),
                id,
                false,
            )
        }
        Art::Impact(_, critical) => crate::pulse::contact(p, z, marker, critical),
        Art::Spray(kill, big, _) => crate::pulse::spill(p, z, kill, big, dye, marker),
        Art::Wake(id, crit) => crate::pulse::wick(p, z, u, id, crit),
        Art::Boom(r) => blast(p, u, r, n),
        Art::Slash => {
            let mut q = p.pose(0., 0., 1., 1., a - 0.48);
            for i in -1..2 {
                let h = i as f32;
                let v = -71. + 116. * u + h * 8.;
                brush(
                    &mut q,
                    v,
                    h * 13.,
                    124. * (1. - u),
                    4.7 * (1. - u),
                    h * 0.08,
                    K,
                );
                brush(
                    &mut q,
                    v - 3.,
                    h * 13. - 2.,
                    119. * (1. - u),
                    2.7 * (1. - u),
                    h * 0.08,
                    W,
                )
            }
        }
        Art::Shield | Art::Ring | Art::Heal => {
            let r = match z.a {
                Art::Ring => 24.,
                Art::Heal => 39.,
                _ => 62.,
            };
            for i in 0..7 {
                let t = i as f32 * 0.879 + 0.27 * u;
                let d = V::dir(t) * r * (0.35 + u);
                brush(p, d.0, d.1, 15. * (1. - u), 2.2 * (1. - u), t + 0.84, W)
            }
        }
    }
}

// A single dry arc closes under the boots. Outside a reload the field stays clean.
pub fn reload_mark(p: &mut Pen, f: &Fight, motion: bool) {
    if f.reload <= 0. || f.dead > 0. || f.done > 0. {
        return;
    }
    let v = f.hero * ZOOM + dirt::offset(f, motion);
    let u = (1. - f.reload / f.g.reload).clamp(0., 1.);
    let mut r = p.pose(v.0, v.1 + 68., 1., 0.45, -0.045);
    let angle = 2.83 - u * 2.54;
    arc(&mut r, 39., 0.29, 2.54, 3.4, 0xff817e72);
    arc(&mut r, 39., angle, 2.83 - angle, 6., K);
    let tip = V::dir(angle) * 39.;
    r.dot(tip.0, tip.1, 4.7, K);
    if u > 0.85 {
        r.l(tip.0 - 2., tip.1, tip.0 + 7., tip.1 - 11., 1.86, K)
    }
}

// A knot caught on tufts and pulled taut towards the rider's boots.
fn silk(p: &mut Pen, f: &Fight, nest: &Nest) {
    let t = nest.age;
    let knot = nest.at;
    let feet = f.hero + crate::plant::BOOTS;
    let (black, slate, white) = (0xff1a191e, 0xff535157, 0xffeeeef0);
    let seed = noise(knot.0.to_bits() ^ knot.1.to_bits()) & 65535;
    let smooth = crate::graphite::smooth;
    if t < 0.26 {
        let from = nest.from;
        let end = from + (knot - from) * smooth(0., 0.17, t);
        let a = from + (end - from) * smooth(0.12, 0.25, t);
        for i in 0..3 {
            let mid = (a + end) * 0.5 + V(0., (rnd(seed + i) * 45. - 53.) * (1. - t * 3.6));
            p.quad(
                (a.0, a.1),
                (mid.0, mid.1),
                (end.0, end.1),
                1.52,
                if i == 0 { white } else { black },
            );
        }
    }
    if t < 0.11 {
        return;
    }
    let reach = smooth(0.11, 0.26, t) * (1. - smooth(2.97, 3.19, t));
    let pull =
        (feet - knot) * (0.69 * (1. - smooth(56., 96., (feet - knot).len())) * smooth(0.23, 0.32, t));
    let mut q = p.at(knot.0, knot.1, 1.);
    let mut pins = [ZERO; 9];
    for (i, v) in pins.iter_mut().enumerate() {
        let n = seed + i as u32 * 79;
        let a = i as f32 * 0.698 + 0.46 * rnd(n);
        *v = V::dir(a) * ((57. + rnd(n + 8) * 28.) * reach);
    }
    for i in 0..9 {
        let n = seed + i as u32 * 21;
        let a = pins[i];
        let b = pins[(i + 3 + (n % 3) as usize) % 9];
        let c = V(13. * (rnd(n) - 0.5), 11. * (rnd(n + 1) - 0.5)) + pull * reach;
        let d = (a + c) * 0.5 + V(2., 4. + 4. * (t * 11. + i as f32).cos());
        let tone = if i % 3 == 0 { white } else { black };
        q.quad((a.0, a.1), (d.0, d.1), (c.0, c.1), 1.42, tone);
        let start = a * 0.72 + c * 0.28;
        let to = b * (0.35 + rnd(n + 5) * 0.55) + c * 0.3;
        q.quad(
            (start.0, start.1),
            (c.0 * 1.12, c.1 + 23. * reach),
            (to.0, to.1),
            0.98,
            slate,
        );
        q.l(a.0, a.1, a.0 + 4., a.1 - 7. * rnd(n + 6), 1.8, black);
        q.dot(d.0, d.1, 1.3 * reach, white);
    }
}

#[cfg(all(target_os = "macos", feature = "proof"))]
pub fn strike(p: &mut Pen, u: f32, heavy: bool, n: u32, style: u8) {
    let z = Fx {
        a: Art::Impact(1, heavy),
        d: V(1., 0.),
        p: ZERO,
        time: u * 0.25,
        life: 0.25,
        salt: n,
    };
    crate::pulse::contact(p, &z, style, heavy);
    crate::pulse::spray(p, &z, false, heavy, 0);
}

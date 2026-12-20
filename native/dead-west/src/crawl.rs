// Body mass rides between planted feet. Delayed hip/shoulder torsion,
// breathing, lunge and load transfer drive each joint in field space.
fn crawl(b: &mut Body, feet: &[P; 8], heave: f32, sway: f32, lean: P, skull: P, u: f32, walk: f32) {
    let (k, f, s, t, w, v) = (b.k, b.f, b.s, b.t, b.wind, b.drive);
    let (h, c, j, length, neck, arch) = match k {
        1 => (82., 67., 37., 24., 17., 82.),
        2 => (47., 43., 39., 16., 21., 49.),
        3 => (57., 49., 44., 19., 16., 64.),
        4 => (66., 65., 42., 32., 21., 82.),
        5 => (102., 83., 54., 14., 15., 78.),
        6 => (106., 74., 46., 8., 13., 62.),
        7 => (63., 54., 44., 44., 26., 76.),
        8 => (77., 54., 50., 26., 15., 79.),
        _ => (107., 75., 57., 17., 16., 116.),
    };
    let n = contacts(k);
    let bias = if b.id & 1 == 0 { 1. } else { -1. };
    let coil = (b.beat - 0.72).sin() * walk;
    let writhe = (t * 2.4 + 0.8 * (t * 2.).sin()).sin();
    let snatch = pulse(u, 0.05, 0.26, 0.63);
    let low = pulse(u, 0.46, 0.7, 1.);
    let tilt = sway * 3.6 + 1.2 * writhe + bias * (w * 6. - snatch * 8.);
    let lift = match k {
        2 => 5.,
        1 | 6 => 3.,
        5 => 6.,
        _ => 5.,
    } * snatch;
    // Set the spine height independently of the leg arches. Let the head,
    // shoulders and pelvis travel together. Only part of the extra elevation
    // reaches the outer joints, keeping the body high between planted feet.
    const ARCH_SCALE: f32 = 1.30;
    const BODY_SCALE: f32 = 1.68;
    let rest = (h + c) * 0.5;
    let rise = rest * (BODY_SCALE - 1.);
    let arch_lift = rest * (BODY_SCALE - ARCH_SCALE) * 0.45;
    let stern = heave * 0.6 + coil * 2. - w * 8. + lift - low * 8.;
    b.air = lift;
    b.hip = Z * (h + rise + stern) - f * (length - 4. * coil) + s * (tilt * 0.8) + lean * 0.29;
    b.chest = Z * (c + rise + heave * 1.35 - coil * 2. + lift * 0.76 + w * 5. - low * 11.)
        + f * (if k == 5 { 5. } else { 11. })
        + s * (-tilt * 0.81)
        + lean;
    b.head = b.chest
        + b.gaze * (neck + w * -6. + v * 12.)
        + Z * (j - c + 2.6 * writhe - v * 6. + w * 3.)
        + skull;

    for i in 0..n {
        let d = side(i);
        let rank = (i / 2) as f32;
        let row = rank / ((n / 2 - 1) as f32);
        let (x, y) = stance(k, i);
        let wave = (b.beat + rank * 0.83 + 0.1 * t.sin()).sin() * walk * d;
        let mut toe = feet[i];
        // Across a body turn the eye and the toes lead, then the knees fan out.
        let yaw_lag = (b.gaze - f) * ((row - 0.43) * 13. * walk);
        let reach = if i >= n - 2 {
            // Each loaded limb follows its own path in local floor coordinates.
            // The same point is sampled in combat for hit detection and smears.
            let (goal, amount) = scythe(b, d, bias, u);
            toe = toe.mix(goal, amount);
            amount
        } else {
            0.
        };
        let base = b.hip.mix(b.chest, 0.29 + row * 0.7) + s * (d * 7.) + Z * (d * tilt * 0.55);
        let a = (base + f * (y * 0.2 + wave * 4.) + s * (d * (9. + rank * 2.))
            - Z * (if k == 5 { 34. } else { 12. } + wave * 3.))
            .mix(toe, reach * 0.28);
        let knuckle = arch + row * 13. - (1. - row) * if k == 5 { 24. } else { 8. };
        let top = Z
            * (knuckle * ARCH_SCALE + arch_lift + heave * 0.65 + wave * 6. + toe.2 * 0.59 + tilt * d)
            + s * (x * if k == 5 { 0.94 } else { 0.73 })
            + f * (y * 0.83 - 5. * wave)
            + lean * 0.51;
        let top = match k {
            7 => top + s * d * (15. + 4. * wave) + Z * (if rank > 1. { 21. } else { -14. }) * ARCH_SCALE,
            6 => top + s * d * 4. - Z * (row * 21. * ARCH_SCALE),
            9 => top - s * d * 11. + Z * (10. * wave),
            _ => top,
        };
        let ridge = top + yaw_lag + (toe - s * x - f * y - Z * toe.2) * 0.34;
        b.limbs[i] = Limb {
            base,
            elbow: a,
            wrist: ridge.mix(
                a.mix(toe, 0.63) + Z * (26. - reach * 13.) + s * d * 15.,
                0.76 * reach,
            ),
            tip: toe,
        };
    }
}

fn web(m: &mut Model, b: &Body) {
    let (k, h, c, j, s, f, z) = (
        b.k,
        b.hip,
        b.chest,
        b.head,
        b.s,
        b.f,
        Z * (1. - 0.88 * b.curl),
    );
    let t = b.t;
    let dim = 1. - 0.45 * b.curl;
    let (abd, thor, face, leg) = match k {
        1 => (10., 11., 6., 2.05),
        2 => (17., 17., 10., 3.55),
        3 => (14., 11., 7., 2.44),
        4 => (20., 15., 9., 3.1),
        5 => (13., 12., 5.7, 2.5),
        6 => (12., 17., 7., 1.94),
        7 => (19., 21., 10., 3.8),
        8 => (25., 15., 11., 3.6),
        _ => (18., 18., 12., 2.65),
    };
    for (i, l) in b.limbs[..contacts(k)].iter().enumerate() {
        let d = side(i);
        let (a, e, r, o) = (l.base, l.elbow, l.wrist, l.tip);
        // A soft coxa and two short lever joints break the arc at the foot.
        let tens = ((o - r).length() / 90.).clamp(0., 1.);
        let fan = (o.2.min(36.) * 0.31 + 4. + 2.3 * (b.beat + i as f32).sin()) * dim;
        let patella = e.mix(r, 0.68) + s * (d * fan * 0.63) + z * (fan - 3.);
        let hock = r.mix(o, 0.74) + s * (d * (4. + fan * (1. - tens))) - f * (o.2.min(30.) * 0.24);
        let claw = hock.mix(o, 0.67) + f * (fan * 0.29) - s * d * 1.48;
        let w = leg * (1. + 0.1 * side(i / 2));
        m.link(
            &[
                (a, w * 1.65),
                (e, w * 1.18),
                (patella, w * 0.81),
                (r, w * 1.11),
                (hock, w * 0.71),
                (claw, w * 0.45),
                (o, 0.39),
            ],
            SOOT,
        );
        if matches!(k, 2 | 3 | 7 | 8 | 9) {
            m.rod(
                r,
                r + (r - patella).unit() * (6. + fan * 0.42),
                w * 0.93,
                0.12,
                FUR,
            );
            m.rod(
                hock,
                hock + (r - hock).unit() * 11. + s * d * 3.,
                w * 0.72,
                0.1,
                SOOT,
            );
        }
    }
    m.link(
        &[
            (h, abd * dim),
            (h.mix(c, 0.56) + z * 3., thor * 0.82 * dim),
            (c, thor * dim),
            (j, face * dim),
        ],
        SOOT,
    );
    match k {
        1 | 7 => {
            if k == 7 {
                for d in [-1., 1.] {
                    let edge = c + s * d * 29. + f * 8.;
                    let hook = edge + s * d * (16. + b.open * 18.) + z * (28. + 11. * b.open);
                    m.brush(h, edge + z * 31., edge, 8., 15., 7., FUR);
                    m.brush(
                        edge,
                        hook,
                        hook + f * 39. - s * d * 19. - z * 14.,
                        7.,
                        8.,
                        0.2,
                        SOOT,
                    );
                }
            }
            for i in 0..6 {
                let u = i as f32 / 6.;
                let mid = h.mix(c, u);
                let a = abd * (0.49 + 0.63 * (PI * u).sin()) * dim;
                m.rod(
                    mid,
                    mid + z * (a + 6.) - f * (9. + 4. * u),
                    a * 0.66,
                    0.19,
                    FUR,
                );
                for d in [-1., 1.] {
                    m.brush(
                        mid,
                        mid + s * (d * a * 1.7) + z * a,
                        mid + s * (d * a * 0.82) - z * a,
                        4.4,
                        3.,
                        0.38,
                        SOOT,
                    );
                }
            }
        }
        4 => {
            // A procession of broken ribs surrounds a second, suspended head.
            for i in 0..7 {
                let u = i as f32 / 6.;
                let a = h.mix(c, u);
                let size = (0.78 + 0.32 * (PI * u).sin()) * dim;
                for side in [-1., 1.] {
                    let edge = a + s * side * (29. + 4. * (t * 3. + u * 5.).sin()) * size;
                    let barb = a + s * side * 9. * size + z * (42. + 9. * u) * size + f * 8.;
                    m.brush(a, edge - z * 5., edge + z * 13., 6., 4., 2.3, FUR);
                    m.brush(edge + z * 13., edge + z * 34., barb, 2.6, 2., 0.12, SOOT);
                }
            }
            let bud = h.mix(c, 0.46) + z * (26. + 4. * t.sin()) * dim;
            m.rod(bud - z * 9., bud + z * 6., 6. * dim, 10. * dim, FUR);
            if b.eyes > 0.08 {
                m.ball(bud + P(0., 8., 6.), 2., HOLE);
            }
        }
        3 => {
            let bend = (t * 3.).sin() * 7.;
            let p = h - f * 31. + z * 19. + s * bend;
            let q = p + z * 27. + f * (9. + b.wind * 18.);
            let end = q + b.gaze * (22. + b.drive * 31.) - Z * (9. + b.drive * 39.);
            m.brush(h, p - f * 12., q, 7., 4., 3.5, SOOT);
            m.brush(q, q + f * 19. + z * 8., end, 3.5, 9., 0.2, SOOT);
        }
        6 => {
            for i in 0..15 {
                let u = i as f32 * 2.4;
                let a = c + (s * u.sin() + f * u.cos()) * (21. * dim);
                m.rod(h, a, 7., 2.7, SOOT);
                let l = (29. + 21. * (u * 3.).sin().abs()) * (1. - b.curl);
                m.brush(
                    a,
                    a - z * l * 0.85 - f * 11.,
                    a - z * l + f * ((t * 3. + u).sin() * 7. - 9.),
                    2.5,
                    1.,
                    0.1,
                    FUR,
                );
            }
        }
        8 => {
            for i in 0..27 {
                let u = i as f32 * 2.4;
                let dir = (s * u.sin() + Z * u.cos() - f * 0.8).unit();
                m.rod(
                    h + dir * (abd * 0.83 * dim),
                    h + dir * ((abd + 4. + rnd(i) * 6.) * dim) - f * 4.,
                    2.6,
                    0.08,
                    FUR,
                );
            }
        }
        9 => {
            for i in 0..25 {
                let dir = |i: f32| {
                    let u = i * TAU / 25. + 0.13 * t + 0.2 * b.drive;
                    (s * u.cos() + z * u.sin()) * (32. + b.wind * 6. + (t * 2.4 + u * 4.).sin()) * dim
                };
                let v = dir(i as f32);
                let a = h + v;
                m.rod(a, h + dir(i as f32 + 1.), 2.4, 3.3, FUR);
                if i % 3 == 0 {
                    m.rod(a, h + v * 1.5 - f * 11., 3., 0.12, SOOT);
                }
                if i % 5 == 0 {
                    m.rod(h, a, 2.6, 1.1, SOOT);
                }
            }
        }
        _ => {}
    }
    match brood(k, b.id) {
        1 => {
            // Glass tick, small rounded abdomen on splinter-thin legs.
            m.ball(h, 19. * dim, FUR);
            for n in 0..8 {
                let a = n as f32 * TAU / 8.;
                let spike = (z * a.cos() + s * a.sin() - f * 0.6) * dim;
                m.rod(h + spike * 12., h + spike * 26., 2.6, 0.1, SOOT);
            }
        }
        2 => {
            // The cleaver carries two long hooked fans behind its head.
            for d in [-1., 1.] {
                for i in 0..5 {
                    let start = c + s * d * 11. + f * (i as f32 * 3.);
                    let tip = start + s * d * (26. - i as f32 * 4.) + z * (40. + i as f32 * 4.) * dim;
                    m.brush(
                        start,
                        tip - f * 31.,
                        tip + f * b.open * 10.,
                        5.,
                        2.5,
                        0.09,
                        FUR,
                    );
                }
            }
        }
        _ => {}
    }
    for d in [-1., 1.] {
        let length = if k == 2 { 32. } else { face * 1.56 };
        let a = j + s * d * (face * 0.78);
        let hook = a + b.gaze * length - z * (11. + 3. * (t * 3. + d).sin());
        m.brush(
            a,
            a + s * (d * (face * 0.81 + length * (0.21 + b.open * 0.65))) + b.gaze * length - z * 3.,
            hook - s * d * 3.,
            face * 0.59,
            face * 0.35,
            0.12,
            SOOT,
        );
    }
    if k>=7 {
        // No rear lamps. Bent, inward-facing chelicerae follow the yaw of the head.
        for d in [-1.,1.]{
            let collar=j+s*(d*face*0.68);
            let spread=face*(1.3+1.15*b.open);
            let hinge=collar+b.gaze*face+s*(d*spread*0.44);
            let hook=j+b.gaze*(face*1.93)+s*(d*spread)-z*(5.+b.wind*5.);
            let barb=j+b.gaze*(face*2.4)+s*(d*(2.+b.open*face))-z*(17.+b.wind*4.);
            m.brush(collar,hinge,hook,face*0.52,4.8,2.8,SOOT);
            m.brush(hook,hook+b.gaze*9.-z*13.,barb,3.2,1.8,0.14,RIDGE);
            for n in 0..5{
                let v=n as f32;
                let base=c.mix(h,v*0.16)+s*d*thor*0.68;
                let end=base+z*(15.+12.*(v+t*1.4).sin())-f*(14.+rnd(n)*9.)+s*d*(8.+5.*v);
                m.brush(base,base+s*d*(16.+4.*v),end,3.6,2.1,0.07,FUR);
            }
        }
    }
    eyes(m, b, face * dim);
}
fn eyes(m: &mut Model, b: &Body, r: f32) {
    if b.eyes < 0.05 {
        return;
    }
    let look = (b.gaze * 0.57 + P(0., 0.78, 0.66)).unit();
    let lat = P(look.1, -look.0, 0.).unit();
    for d in [-1., 1.] {
        let a = b.head + look * (r * 0.94) + lat * (d * r * 0.41);
        let pupil = (r * 0.115 + 0.57) * b.eyes;
        let glint = (b.t * 1.6 + b.id as f32 * 2.1 + d * 0.05)
            .sin()
            .max(0.)
            .powi(150);
        let squeeze = 1. - 0.67 * glint * (1. - b.wind);
        m.rod(
            a,
            a + Z * (pupil * (0.3 + b.wind * 0.81) * squeeze),
            pupil * squeeze,
            pupil * 0.82 * squeeze,
            LAMP,
        );
        if matches!(b.k, 7 | 8 | 9) {
            m.ball(a + lat * d * r * 0.27 + Z * 2., b.eyes * 0.86, LAMP);
        }
    }
}
pub fn skin(b: &Body, lean: V) -> Model {
    let mut m = Model::new();
    m.lean = lean;
    web(&mut m, b);
    // Grow the brood's distinctive anatomy from the same moving skeleton.
    let (h, c, f, s, t) = (b.hip, b.chest, b.f, b.s, b.t);
    let d = 1. - b.curl * 0.65;
    match brood(b.k, b.id) {
        3 => {
            // A chain of weighted segments concertinas on the wind-up.
            let mut prev = h;
            for j in 1..=8 {
                let u = j as f32 / 8.;
                let phase = 7.6 * t - 5.6 * u;
                let end = h - f * (u * d * (110. - b.wind * 43.))
                    + s * ((12. + 16. * u) * u * phase.sin() * d)
                    + Z * (u * d * (16. + 18. * phase.cos() + b.wind * 42.));
                let r = (14. - 10. * u) * d;
                m.rod(prev, end, r + 1.6, r, FUR);
                m.ball(end, r + 1.9, RIDGE);
                for sign in [-1., 1.] {
                    let fin = end + s * (sign * r * 1.84) - f * 10.;
                    m.brush(
                        end,
                        fin,
                        fin - f * (11. * d) + Z * (7. * d),
                        r * 0.39,
                        2.,
                        0.09,
                        SOOT,
                    );
                }
                prev = end;
            }
        }
        4 => {
            // A paired folding mantle. Its ribs open out before the broad sweep.
            for sign in [-1., 1.] {
                let side = s * sign;
                let hinge = c + side * 13.;
                let flare = 0.4 + 0.63 * b.wind + 0.11 * (t * 4.7).sin();
                let mut prev = hinge;
                for j in 0..8 {
                    let u = j as f32 / 7.;
                    let mid = hinge + side * ((21. + u * 26.) * flare * d) - f * (29. * u)
                        + Z * (d * (21. + u * 12.));
                    let tip = mid
                        + side * (d * flare * (28. - u * 12.))
                        + Z * ((30. - u * 48.) * d)
                        + f * (13. - 25. * u);
                    m.brush(hinge, mid, tip, 8. * d, 6. * d, 0.2, SOOT);
                    if j > 0 {
                        m.rod(prev, mid, 6. * d, 7. * d, FUR);
                    }
                    prev = mid;
                }
            }
        }
        _ => {}
    }

    match b.breed {
        Breed::Matron => {
            let sac = h - f * 21. + Z * (15. + 3. * (t * 3.1).sin());
            m.rod(c, sac, 23. * d, 31. * d, FUR);
            for i in 0..9 {
                let a = i as f32 * TAU / 9.;
                let v = s * a.cos() + f * a.sin();
                let pod = sac + v * 24. * d + Z * ((i as f32 + t * 2.6).sin() * 4. + 10.);
                m.ball(pod, (9. + (t * 4.1 + a).sin()) * d, RIDGE);
                m.brush(
                    pod,
                    pod + v * 11. + Z * 16.,
                    pod + v * 4. + Z * (23. + a.sin() * 8.),
                    4.,
                    1.6,
                    0.1,
                    SOOT,
                );
                m.ball(pod + P(0., 7., 5.), 2., HOLE);
            }
        }
        Breed::Hopper => {
            // The split trap folds inward as the head lands.
            for side in [-1., 1.] {
                let a = b.head + s * (side * 9.);
                let arc = s * (side * d * (16. + 20. * b.wind + 5. * (t * 6.2).sin()));
                let joint = a + arc + f * 16. + Z * (6. * d);
                let end = a + arc * 0.65 + f * (39. * d) - Z * (12. * d);
                m.brush(a, joint, end, 7. * d, 5. * d, 0.5, SOOT);
                for i in 0..4 {
                    let tooth = joint.mix(end, i as f32 * 0.20);
                    m.rod(tooth, tooth - arc * 0.33 + f * 3., 1.5, 0.15, REED)
                }
            }
            for side in [-1., 1.] {
                let wing = h + s * (side * 9.);
                let barb =
                    wing - f * (48. - 21. * b.wind) + s * (side * 16.) + Z * (27. + 31. * b.wind);
                m.brush(c, wing, barb, 11., 15., 0.25, FUR);
                m.brush(wing, barb - Z * 20., barb - f * 17., 7., 3., 0.1, SOOT);
            }
        }
        Breed::Shade => {
            // A pennant of clicking vertebrae rears above the elongated
            // shade before the strike. Collapse it with the same skeleton.
            let mut a = h;
            for j in 1..=7 {
                let u = j as f32 / 7.;
                let ph = t * 5.1 - u * 4.;
                let next = h - f * (u * 87. * d)
                    + s * (ph.sin() * 23. * u * d)
                    + Z * ((0.5 + 0.5 * ph.cos() + b.wind) * 52. * u * d);
                let r = (12. - u * 8.) * d;
                m.rod(a, next, r + 1., r, SOOT);
                m.ball(next, r + 1., FUR);
                for side in [-1., 1.] {
                    let knee = next + s * (r * side * 2.);
                    let hook = knee + f * (12. * d) - Z * ((14. + ph.sin() * 7.) * d);
                    m.brush(next, knee, hook, r * 0.4, 1.4, 0.1, SOOT);
                }
                a = next;
            }
            for i in 0..11 {
                let a = i as f32 * 0.65;
                let v = h + s * a.cos() * 14. + f * a.sin() * 13.;
                m.brush(
                    v + Z * 7.,
                    v - f * (23. + 9. * (a + t * 3.).sin()) - Z * 32.,
                    v - f * (33. + 16. * (a + t * 4.).sin()) - Z * (56. + a.cos() * 15.),
                    5.,
                    2.,
                    0.1,
                    SOOT,
                );
            }
        }
        Breed::Weaver => {
            // The throat opens in two interleaved combs, leading the call.
            for i in 0..9 {
                let j = i as f32 - 4.;
                let a = b.head + s * (j * 3.);
                let end = a + f * (12. + 4. * (j + t * 3.6).sin())
                    - Z * (d * (31. - j.abs() * 4. + 12. * b.open));
                m.brush(
                    a,
                    a + f * 15.,
                    end,
                    3.,
                    2.1,
                    0.1,
                    if i % 2 == 0 { RIDGE } else { SOOT },
                );
            }
            let tail = h - f * 24. + Z * (16. + 20. * b.wind);
            m.rod(h, tail, 14. * d, 19. * d, FUR);
            for j in 0..4 {
                let v = tail - f * (j as f32 * 4.) + Z * (j as f32 * 3.);
                m.rod(
                    v - s * 6.,
                    v + s * 6.,
                    (14. - j as f32 * 2.) * d,
                    (14. - j as f32 * 2.) * d,
                    if j == 2 { REED } else { RIDGE },
                );
            }
            for side in [-1., 1.] {
                let a = b.head + s * 8. * side;
                m.brush(
                    a,
                    a + f * 30. + s * (side * b.open * 11.),
                    a + f * 16. - Z * 26.,
                    4.,
                    2.,
                    0.1,
                    SOOT,
                );
            }
        }
        _ => {}
    }
    m.floor();
    m
}

// The lineage stays constant from entry to collapse, even across turnarounds.
pub fn brood(k: usize, id: u32) -> usize {
    match (k, id % 8) {
        (1, 7) => return 3,
        (2, 0 | 5) if id > 0 => return 4,
        _ => {}
    }
    match (k, id % 4) {
        (1, 2 | 3) => 1,
        (2, 0 | 1) if id != 1 => 2,
        _ => 0,
    }
}
pub fn reach(k: usize, id: u32) -> f32 {
    match brood(k, id) {
        1 => 67.,
        2 => 86.,
        3 => 114.,
        4 => 97.,
        _ => [0., 78., 73., 91., 85., 94., 81., 84., 89., 94.][k],
    }
}
// (timing of contact, width of active rake, timing of release). Delays are
// in units of the whole gesture. The long recovery leaves a dodge window.
fn beat(k: usize, id: u32, lead: bool) -> (f32, f32, f32) {
    match (k, brood(k, id), lead) {
        (1, 3, true) => (0.25, 0.07, 0.67),
        (1, 3, false) => (0.68, 0.075, 0.99),
        (2, 4, _) => (0.61, 0.155, 1.),
        (1, 1, _) => (0.28, 0.08, 0.73),
        (2, 2, true) => (0.32, 0.11, 0.75),
        (2, 2, false) => (0.54, 0.09, 0.98),
        (1, _, true) => (0.34, 0.12, 0.86),
        (1, _, false) => (0.5, 0.08, 0.94),
        (2, _, _) => (0.38, 0.11, 0.88),
        (3, _, true) => (0.28, 0.1, 0.65),
        (3, _, false) => (0.55, 0.08, 0.98),
        (4, _, _) => (0.49, 0.14, 0.99),
        (5, _, true) => (0.23, 0.09, 0.61),
        (5, _, false) => (0.63, 0.1, 1.),
        (6, _, _) => (0.43, 0.13, 0.94),
        (7, _, _) => (0.48, 0.12, 0.99),
        (8, _, true) => (0.26, 0.09, 0.72),
        (8, _, false) => (0.56, 0.13, 0.98),
        (9, _, _) => (0.42, 0.17, 0.98),
        _ => (0.38, 0.13, 0.94),
    }
}
fn scythe(b: &Body, d: f32, bias: f32, u: f32) -> (P, f32) {
    let (k, id) = (b.k, b.id);
    let (at, spread, end) = beat(k, id, d == bias);
    let prep = (at - spread * 1.95).max(0.);
    let snap = smooth(prep, at, u);
    let release = smooth(at + spread, end, u);
    let arc = smooth(at - spread, at + spread, u);
    let curve = (PI * arc).sin();
    let lead = if d == bias { 1. } else { -1. };
    let (rake, lift, drag) = match (k, brood(k, id)) {
        (1, 3) => (4., 11., 34.),
        (2, 4) => (63., 39., 27.),
        (1, 1) => (7., 17., 17.),
        (2, 2) => (37., 42., 10.),
        (1, _) => (29., 13., 11.),
        (2, _) => (45., 9., 13.),
        (3, _) => (6., 35., 8.),
        (4, _) => (13., 59., 23.),
        (5, _) => (46., 15., 23.),
        (6, _) => (-33., 28., 17.),
        (7, _) => (22., 56., 22.),
        (8, _) => (33., 34., 10.),
        _ => (45., 29., 19.),
    };
    let high = b.chest + b.s * (d * (26. + rake * 0.41)) + Z * (lift + lead * 5.) - b.f * drag;
    let front = (b.f * 0.87 + b.gaze * 0.13).flat().unit();
    let forward = P::ground(front);
    let side = P::ground(front.normal() * (-1.));
    let extension = reach(k, id) * (0.88 + 0.13 * curve);
    let lat = d * (4. + rake * (1. - 2. * arc));
    // At mid-cut the claws pass the Kid's chest plane. They continue
    // down and back on a different curve before unrolling onto the soil.
    let hit = forward * extension + side * lat + Z * (FEET / UP + lift * (0.5 - arc) * 0.72);
    let drag_point = forward * (extension * 0.52) + b.s * (d * 46.) + Z * 9.;
    let point = high.mix(hit, snap).mix(drag_point, release) + Z * ((PI * snap).sin() * lift * 0.47);
    let weight = if u > 0. {
        1. - smooth(at + spread + 0.025, end, u)
    } else {
        b.wind
    };
    (point, weight)
}
pub fn cutting(e: &Enemy, idx: usize, u: f32) -> bool {
    let (at, spread, _) = beat(e.k, e.id, idx == ((e.id & 1) as usize ^ 1));
    (u - at).abs() < spread
}
pub fn claws(e: &Enemy, t: f32) -> [V; 2] {
    let pose = live(e, t);
    let n = contacts(e.k);
    std::array::from_fn(|i| foot_origin(e) + pose.limbs[n - 2 + i].tip.project(ZERO) * e.scale())
}

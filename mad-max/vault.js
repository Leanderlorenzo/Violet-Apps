// A single articulated stunt double. The contours are drawn in horizontal
// sections, then joined into shells so the pen line follows every camera.
import { T, Build, scene, group, clamp, cos, sin, mix, hypot, wrap, atan2 } from './core.js'
import { rush, chromeHiss } from './audio.js'
import { smoke } from './effects.js'
import { level } from './sand.js'
const ink = 0x271c24,
  leather = 0x61352b,
  ivory = 0xf4f0e4,
  skin = 0xded8c9,
  ash = 0x928379
const smooth = (x) => clamp(x) ** 2 * (3 - 2 * clamp(x))
function contour(b, sections, c) {
  let prev
  for (const [y, w, d, z = 0, paint = c] of sections) {
    const ring = []
    for (let i = 0; i < 10; i++) {
      const a = ((i + 0.5) * Math.PI) / 5
      ring.push([w * sin(a), y, z + d * cos(a)])
    }
    if (prev)
      for (let i = 0; i < 10; i++) {
        let j = (i + 1) % 10
        b.q(prev[i], prev[j], ring[j], ring[i], paint, 77, i > 5 ? 0.81 : 1, i > 6 ? 0.86 : 1)
      }
    prev = ring
  }
  return b
}
function stroke(b, a, d, r, c = ink) {
  b.tube(a, d, r, r * 0.77, c, 77, 5)
}
function figure() {
  const root = group(scene),
    torso = group(root)
  root.name = 'Twin pennants'
  root.visible = false
  const shorts = contour(
    new Build(),
    [
      [-0.112, 0.072, 0.07],
      [-0.06, 0.184, 0.131],
      [0.065, 0.199, 0.147],
      [0.14, 0.144, 0.103],
    ],
    ink,
  ).done(root)
  const ribs = contour(
    new Build(),
    [
      [0, 0.03, 0.04],
      [0.07, 0.196, 0.122],
      [0.21, 0.147, 0.114],
      [0.35, 0.171, 0.138, -0.01, skin],
      [0.49, 0.245, 0.159, -0.026],
      [0.588, 0.263, 0.14, -0.018],
      [0.666, 0.165, 0.108],
      [0.71, 0.085, 0.079],
      [0.79, 0.076, 0.076],
    ],
    ivory,
  )
  for (let side of [-1, 1]) {
    stroke(ribs, [0.186 * side, 0.63, 0.074], [-0.13 * side, 0.235, 0.093], 0.045, leather)
    stroke(ribs, [0.177 * side, 0.644, -0.096], [-0.129 * side, 0.24, -0.114], 0.039)
    stroke(ribs, [0.197 * side, 0.61, 0.02], [0.238 * side, 0.494, -0.022], 0.092, ivory)
    for (let j = 0; j < 3; j++)
      stroke(
        ribs,
        [0.068 * side, 0.52 - j * 0.052, 0.132],
        [0.151 * side, 0.485 - j * 0.05, 0.09],
        0.011,
        ash,
      )
  }
  ribs.tube([0, 0.108, 0], [0, 0.216, 0], 0.204, 0.185, ink, 77, 10, 0.78)
  ribs.tube([0, 0.63, 0], [0, 0.724, 0], 0.172, 0.105, skin, 77, 11, 0.95)
  for (let i = -2; i <= 2; i++)
    stroke(ribs, [i * 0.049, 0.165, 0.147], [i * 0.049, 0.201, 0.147], 0.014, ivory)
  ribs.done(torso)
  const face = contour(
    new Build(),
    [
      [-0.019, 0.054, 0.063, -0.046],
      [0.03, 0.115, 0.119, -0.034],
      [0.117, 0.137, 0.164, -0.022],
      [0.166, 0.152, 0.169, -0.011, skin],
      [0.192, 0.157, 0.155, 0, ivory],
      [0.239, 0.146, 0.148],
      [0.304, 0.103, 0.115, 0.011],
      [0.326, 0.014, 0.012, 0.019],
    ],
    ivory,
  )
  for (let s of [-1, 1]) {
    stroke(face, [0.148 * s, 0.169, 0.022], [0.151 * s, 0.073, 0.004], 0.03, skin)
    stroke(face, [0.124 * s, 0.109, -0.1], [0.058 * s, 0.045, -0.165], 0.022, ink)
    stroke(face, [0.025 * s, 0.158, -0.188], [0.1 * s, 0.182, -0.155], 0.028, ink)
    face.tube([s * 0.086, 0.139, -0.15], [s * 0.084, 0.147, -0.189], 0.061, 0.045, ink, 77, 7, 0.81)
    stroke(face, [0.05 * s, 0.27, 0.118], [0.079 * s, 0.215, 0.139], 0.012)
  }
  for (let j = -2; j <= 2; j++) stroke(face, [j * 0.022, 0.033, -0.159], [j * 0.025, 0.092, -0.184], 0.009)
  const head = face.done(torso)
  head.position.set(0, 0.718, -0.054)
  // A wind-bent fan of silver beads, lit with the same cel edges as the face.
  const paint = new Build()
  paint.tube([0, -0.111, 0], [0, 0.109, 0], 0.066, 0.066, 0xa8b4bd, 81, 8)
  paint.tube([0, 0.107, 0], [0, 0.155, 0], 0.067, 0.029, ink, 77, 7)
  const can = paint.done(root)
  const lip = new Build()
    .tube([0, 0.011, -0.14], [0, 0.108, -0.146], 0.088, 0.123, 0xc9d7de, 81, 8, 0.53)
    .done(head)
  const mist = new Build()
  for (let i = 0; i < 42; i++) {
    const u = (i + 0.75) / 43,
      a = 2.4 * i
    const p = [0.74 * u * cos(a), 0.45 * u + 0.54 * u * sin(a), 0.61 * u - 0.36]
    const r = (0.026 + 0.032 * (1 - u)) * (i % 5 === 0 ? 1.85 : 1)
    mist.tube(
      p,
      [p[0] * 1.2, p[1] + 0.085, p[2] + 0.184 * u],
      r,
      r * 0.15,
      i % 4 ? 0xe4edee : 0x84939a,
      81,
      5,
    )
  }
  const flecks = mist.done(head)
  flecks.layers.set(3)
  flecks.name = 'Chrome mist'
  const limbs = []
  for (const s of [-1, 1]) {
    const arm = contour(
      new Build(),
      [
        [0, 0.074, 0.078],
        [0.19, 0.092, 0.099],
        [0.41, 0.084, 0.089],
        [0.79, 0.087, 0.097, 0, skin],
        [1, 0.068, 0.076],
      ],
      ivory,
    )
    arm.tube([0, 0.34, 0], [0, 0.48, 0], 0.108, 0.103, leather, 77, 8)
    const wrist = contour(
      new Build(),
      [
        [0, 0.072, 0.073],
        [0.29, 0.09, 0.085],
        [0.76, 0.064, 0.068, 0, ash],
        [0.8, 0.075, 0.071, 0, ink],
        [1, 0.071, 0.086, 0, leather],
        [1.14, 0.04, 0.038, 0, ink],
      ],
      ivory,
    )
    for (let j = 0; j < 3; j++)
      stroke(wrist, [s * 0.072, 0.42 + j * 0.12, -0.058], [s * 0.072, 0.53 + j * 0.12, 0.034], 0.013)
    const thigh = contour(
      new Build(),
      [
        [0, 0.133, 0.113],
        [0.22, 0.113, 0.117],
        [0.56, 0.105, 0.109],
        [0.69, 0.111, 0.12, 0, ink],
        [1, 0.087, 0.097],
      ],
      leather,
    )
    const boot = contour(
      new Build(),
      [
        [0, 0.1, 0.114],
        [0.17, 0.112, 0.125, 0, ash],
        [0.41, 0.099, 0.111],
        [0.78, 0.074, 0.084],
        [0.92, 0.088, 0.112, -0.026],
        [1, 0.08, 0.162, -0.062],
        [1.06, 0.002, 0.01, 0, ink],
      ],
      ink,
    )
    stroke(boot, [s * 0.085, 0.24, -0.04], [s * 0.061, 0.71, -0.046], 0.024, leather)
    const p = new Build()
    p.tube([0, -1.14, 0], [0, 1.92, 0], 0.025, 0.031, 0xffffff, 78, 7)
    p.tube([0, 1.86, 0], [0, 2.19, 0], 0.059, 0.002, 0xffffff, 78, 6)
    limbs.push({
      s,
      arm: arm.done(root),
      wrist: wrist.done(root),
      thigh: thigh.done(root),
      boot: boot.done(root),
      staff: p.done(root),
    })
  }
  const up = new T.Vector3(0, 1, 0),
    v = new T.Vector3()
  function line(m, a, b) {
    m.position.set(...a)
    v.set(b[0] - a[0], b[1] - a[1], b[2] - a[2])
    m.scale.y = v.length()
    m.quaternion.setFromUnitVectors(up, v.normalize())
  }
  // Angles are drawn from the downward vertical, positive towards the chest.
  // Separate keys for each side keep the legs apart in a side-on silhouette.
  const keys = [
    // phase, spine, twist, roll, L thigh, shin, R thigh, shin, L arm, forearm, R arm, forearm, shaft angles
    [-1, 0.19, -0.18, -0.05, 0.43, -0.12, 0.06, -0.45, -0.6, 1.23, 0.03, 1.51, 0.13, 0.61],
    [-0.49, 0.29, -0.35, -0.18, 0.62, -0.38, 0.27, -0.71, -1.12, 0.54, 0.22, 1.64, -0.39, 0.28],
    [-0.19, 1.13, -0.49, -0.14, 1.47, -0.91, 1.02, -1.43, -1.45, 0.06, -0.74, 1.14, -0.86, -0.36],
    [-0.09, 0.85, -0.36, 0.02, 1.36, -0.72, 0.78, -1.26, -1.69, 0.74, -0.21, 1.86, -0.58, 0.22],
    [0.04, 0.72, 0.17, 0.23, 1.21, -0.83, -0.31, -0.67, -0.65, 1.68, 1.84, 2.63, -0.06, 1.18],
    [0.22, 0.37, 0.52, 0.28, 1.78, -0.37, -0.74, -1.38, 1.21, 2.59, 2.37, 2.94, 0.43, 1.45],
    [0.43, -0.23, 0.57, 0.14, 1.86, -0.23, -0.51, -1.81, 2.31, 3.23, 1.8, 2.85, -0.22, 1.02],
    [0.57, 0.03, 0.28, -0.08, 1.71, -0.63, 0.12, -1.92, 2.64, 3.31, 1.52, 2.32, -0.31, 0.43],
    [0.74, 0.77, -0.38, -0.25, 1.06, -1.07, 0.61, -1.87, 1.42, 2.59, 0.47, 1.42, 0.81, 1.74],
    [0.91, 1.28, -0.61, -0.18, 0.44, -0.98, 0.02, -1.26, 0.36, 1.24, 0.04, 0.89, 2.01, 2.63],
    [1.08, 1.06, -0.19, 0.11, 1.16, -0.45, 0.51, -0.87, 0.07, 0.77, 0.29, 0.98, 2.58, 2.96],
    [1.28, 1.23, -0.42, 0.23, 1.64, -0.73, 0.82, -1.29, 0.28, 0.86, 0.64, 0.97, 2.65, 2.95],
  ]
  const stride = (p, swing, len, out) => [p[0] + out, p[1] - len * cos(swing), p[2] - len * sin(swing)]
  function pose(t, phase) {
    const u = clamp(phase, -1, 1.28)
    let j = 1
    while (j < keys.length - 1 && keys[j][0] < u) j++
    const left = keys[j - 1],
      right = keys[j],
      f = (u - left[0]) / (right[0] - left[0])
    const k = left.map((a, i) => mix(a, right[i], 0.53 * f + 0.47 * smooth(f)))
    const airborne = smooth((u + 0.07) / 0.16) * (1 - smooth((u - 0.92) / 0.25))
    const hip = mix(0.46 * (cos(k[4]) + cos(k[5]) + cos(k[6]) + cos(k[7])) * 0.5 + 0.08, 0.89, airborne)
    shorts.position.y = torso.position.y = hip
    torso.rotation.set(-k[1], k[2], k[3], 'YXZ')
    head.rotation.x = 0.51 * k[1] - 0.18 + 0.17 * sin(7 * u)
    head.rotation.y = -0.46 * k[2]
    const reach = smooth((u + 0.74) / 0.19) * (1 - smooth((u + 0.32) / 0.21))
    const plume = smooth((u + 0.58) / 0.092) * (1 - smooth((u + 0.12) / 0.27))
    head.rotation.x -= reach * 0.37
    lip.visible = u > -0.54
    can.visible = reach > 0.03
    can.scale.setScalar(reach)
    flecks.visible = plume > 0
    const wind = smooth((u + 0.52) / 0.65)
    flecks.position.set(0, 0.067 + wind * 0.52, -0.153 + wind * 0.6)
    flecks.rotation.z = 0.21 * Math.floor(t * 16)
    flecks.scale.set(plume * (1.12 + wind * 0.62), plume, plume * (1 + wind))

    for (const { s, arm, wrist, thigh, boot, staff } of limbs) {
      const i = s < 0 ? 0 : 2
      const pelvis = [s * 0.091, hip, 0.058 * s * sin(k[2])]
      const knee = stride(pelvis, k[4 + i], 0.485, s * (0.09 + 0.065 * airborne))
      const ankle = stride(knee, k[5 + i], 0.492, s * 0.033)
      if (u < 0) ankle[1] = mix(0.046, ankle[1], airborne)
      line(thigh, pelvis, knee)
      line(boot, knee, ankle)
      v.set(s * 0.231, 0.567, 0).applyQuaternion(torso.quaternion)
      const shoulder = [v.x, hip + v.y, v.z]
      const elbow = stride(shoulder, k[8 + i], 0.32, s * (0.12 + 0.13 * airborne))
      const fist = stride(elbow, k[9 + i], 0.343, s * (0.031 + 0.048 * airborne))
      if (s > 0 && reach > 0) {
        v.set(0.105, 0.777, -0.47).applyQuaternion(torso.quaternion)
        const aim = [v.x, hip + v.y, v.z]
        for (let a = 0; a < 3; a++) {
          fist[a] = mix(fist[a], aim[a], reach)
          elbow[a] = mix(elbow[a], (shoulder[a] + aim[a]) * 0.5 + [0.136, -0.154, 0.008][a], reach)
        }
        can.position.set(...fist)
      }
      line(arm, shoulder, elbow)
      line(wrist, elbow, fist)
      staff.position.set(...fist)
      if (s > 0) staff.position.z += reach * 0.16
      staff.rotation.set(-k[12 + i / 2] + 0.041 * sin(15 * t + s), 0.07 * s, -s * (0.18 + 0.24 * airborne))
    }
  }
  return { root, pose }
}
const decks = {
  rig: 3.91,
  eater: 3.56,
  carrier: 4.07,
  mack: 3.12,
  giga: 4.11,
  royal: 4.24,
  cathedral: 3.2,
  doof: 5.03,
  rhino: 2.58,
  jaw: 3.8,
  bristle: 3.6,
}
function deck(c, side) {
  const base = c.rear || c,
    z = c.rear ? -0.91 : c.id === 'giga' || c.id === 'royal' ? 1.31 : c.jetpair ? 2.79 : c.seat[2] + 0.57
  const x = side * (c.rear ? 0.57 : c.W * 0.55)
  return [
    base.x + x * cos(base.a) - z * sin(base.a),
    base.y + decks[c.id] + base.cross * x - base.slope * z,
    base.z + x * sin(base.a) + z * cos(base.a),
  ]
}
export function vault() {
  const { root, pose } = figure()
  let active, ready, turn
  function detach() {
    root.visible = false
    active = null
  }
  function reset() {
    detach()
    ready = 3.55
    turn = 0
  }
  function choose(h, cars, angle, t) {
    const sn = sin(angle),
      cs = cos(angle)
    let best = Infinity,
      pair
    for (const a of cars) {
      if (!decks[a.id] || a.dead || a.left || a.order === 3 || a.riderOut) continue
      const base = a.rear || a
      const x = base.x - h.x,
        z = base.z - h.z
      const lateral = x * cs + z * sn,
        behind = z * cs - x * sn
      const target = h.rear && behind > 3 ? h.rear : h
      const d = hypot(base.x - target.x, base.z - target.z)
      if (
        behind < -8 ||
        behind > (h.rear ? 12 : 5.7) ||
        Math.abs(lateral) > 8.8 ||
        Math.abs(lateral) < 3.2 ||
        d > 11
      )
        continue
      const cost = Math.abs(d - 6) + 0.43 * Math.abs(behind) + a.stage
      if (cost >= best) continue
      best = cost
      pair = {
        a,
        b: h,
        origin: a.rank,
        side: Math.sign(lateral),
        start: t,
        phase: -1,
        target,
        angle: atan2(target.x - base.x, base.z - target.z),
        prep: 0.83,
        flight: 1.04,
      }
    }
    return pair
  }
  function recover(t) {
    detach()
    ready = t + (turn % 2 ? 4.42 : 6.52)
  }
  function step(dt, t, h, cars, angle, combat, stats) {
    if (t < ready) return
    if (!active) active = choose(h, cars, angle, t)
    const q = active
    if (!q) return
    const { a, side } = q
    const u = (t - q.start - q.prep) / q.flight
    q.phase = u
    if (!q.p) {
      if (a.dead || !cars.includes(a) || a.rank !== q.origin || a.left) {
        detach()
        ready = t + 0.62
        return
      }
      const p = deck(a, -side)
      const target = q.target
      const distance = hypot(target.x - p[0], target.z - p[2])
      if (distance > 16) {
        detach()
        ready = t + 0.5
        return
      }
      q.angle += clamp(wrap(atan2(target.x - p[0], p[2] - target.z) - q.angle), -dt * 5, dt * 5)
      const w = clamp((t - q.start) / q.prep)
      p[1] -= 2.34 * (1 - smooth(w / 0.38))
      root.position.set(...p)
      if (!q.chromed && u >= -0.57) {
        q.chromed = true
        stats.chrome++
        chromeHiss(side)
      }
      if (u >= 0) {
        q.p = p
        // Momentum is fixed on release. Predict constant travel, never
        // correct the path when the driver changes heading or boosts.
        const lead = q.flight
        q.vx = (target.x - p[0]) / lead + h.dx
        q.vz = (target.z - p[2]) / lead + h.dz
        const roof = target === h ? Math.min(h.height, 3.67) : 3.63
        const ground = level(p[0] + q.vx * lead, p[2] + q.vz * lead)
        q.g = 34
        q.vy = (ground + roof - p[1]) / lead + 0.5 * q.g * lead
        smoke(...p, a.dx, a.dz)
        rush(-side)
        stats.vaults++
        turn++
      }
    }
    if (q.p) {
      const elapsed = u * q.flight
      const p = q.p
      root.position.set(
        p[0] + q.vx * elapsed,
        p[1] + (q.vy - 0.5 * q.g * elapsed) * elapsed,
        p[2] + q.vz * elapsed,
      )
      const { x, y, z } = root.position
      if (u > 0.56 && q.vy < q.g * elapsed) {
        for (const c of h.rear ? [h, h.rear] : [h]) {
          const roof = c === h ? Math.min(h.height, 3.67) : 3.63
          const dx = x - c.x,
            dz = z - c.z
          const above = y - c.y - roof
          if (
            above > 0.14 ||
            above < -0.68 ||
            Math.abs(dx * cos(c.a) + dz * sin(c.a)) > c.W + 0.26 ||
            Math.abs(dz * cos(c.a) - dx * sin(c.a)) > c.L + 0.12
          )
            continue
          combat.landing(h, x, y, z, side, c === h.rear)
          stats.landings++
          recover(t)
          return
        }
        if (y <= level(x, z) + 0.07 || u > 1.52) {
          combat.landing(null, x, y, z, side)
          stats.evaded++
          recover(t)
          return
        }
      }
    }
    root.visible = true
    root.rotation.set(
      0,
      -q.angle + 0.36 * side * smooth(u / 0.3) * (1 - smooth((u - 0.64) / 0.36)),
      0.18 * side * sin(5.7 * clamp(u)),
    )
    root.scale.setScalar(1.19)
  }
  function draw(t) {
    if (active && root.visible) pose(t, active.phase)
  }
  return {
    step,
    draw,
    reset,
    root,
    get active() {
      return active
    },
  }
}

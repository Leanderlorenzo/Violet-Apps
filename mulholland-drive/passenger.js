import { T, Build, group, mesh, sin, cos, PI, clamp, damp, exp } from './core.js'

// Passenger animation lives in the convertible's suspension frame.
export function passenger(shell, geometry, head) {
  const dress = 0x504650,
    skin = 0xc59278
  const torso = mesh(geometry, shell)
  torso.rotation.order = 'YXZ'
  torso.add(head)
  // A continuous dark, faceted arcade silhouette with a bright upper edge.
  const prop = new Build(),
    rows = [
      [0.04, 0.046, 0.006, 0.062],
      [-0.21, 0.068, -0.012, 0.07],
      [-0.24, 0.077, -0.106, 0.099],
      [-0.32, 0.079, -0.14, 0.098],
      [-0.47, 0.074, -0.124, 0.09],
      [-0.49, 0.066, -0.269, 0.088],
      [-0.594, 0.06, -0.24, 0.084],
      [-0.623, 0.06, -0.065, 0.069],
      [-0.806, 0.048, -0.054, 0.06],
      [-0.824, 0.033, -0.026, 0.03],
      [-1.035, 0.033, -0.025, 0.03],
    ]
  let prev
  for (const [z, w, lo, hi] of rows) {
    const ring = [
      [-w, lo, z],
      [w, lo, z],
      [w, hi - 0.021, z],
      [w * 0.67, hi, z],
      [-w * 0.67, hi, z],
      [-w, hi - 0.021, z],
    ]
    if (prev)
      for (let k = 0; k < 6; k++) {
        const j = (k + 1) % 6
        prop.q(
          prev[k],
          prev[j],
          ring[j],
          ring[k],
          [0x17161b, 0x282932, 0x575864, 0x656671, 0x4a4955, 0x31323c][k],
          8,
        )
      }
    prev = ring
  }
  for (const side of [-1, 1]) {
    prop.tube([side * 0.064, 0.031, -0.274], [side * 0.064, 0.032, -0.581], 0.009, 0.009, 0x44444f, 8, 5)
    for (let i = 0; i < 4; i++) {
      let z = -0.657 - i * 0.037
      prop.tube([side * 0.049, 0.029, z], [side * 0.049, -0.018, z - 0.007], 0.009, 0.008, 0x19191c, 4, 5)
    }
  }
  const gun = group(shell)
  const long = prop.done(gun)
  const short = new Build()
  // Two different projected outlines, kept in the same hand space. The cool
  // highlights separate the shorter silhouette from the night sky and coat.
  short.tube([0, 0.008, 0.015], [0, 0.008, -0.51], 0.078, 0.113, 0x393947, 8, 7)
  short.tube([0, 0.008, -0.49], [0, 0.008, -0.7], 0.108, 0.048, 0x181923, 8, 7)
  short.tube([0, 0.075, -0.13], [0, 0.087, -0.53], 0.023, 0.028, 0x9799a1, 8, 5)
  short.tube([0, -0.035, -0.29], [0, -0.249, -0.24], 0.061, 0.052, 0x282735, 8, 5)
  const compact = short.done(gun)
  const fingers = []

  gun.scale.set(0.79, 0.744, 0.892)
  // Fingers follow the hand pose even while the body is leaning out.
  for (const side of [-1, 1]) {
    const hand = new Build()
    const z = side > 0 ? -0.243 : -0.423
    hand.tube([side * 0.082, -0.148, z], [side * 0.084, -0.07, z - 0.029], 0.054, 0.062, skin, 18, 8)
    hand.tube([side * 0.106, -0.081, z], [side * 0.07, -0.031, z - 0.045], 0.029, 0.019, 0xdfab8e, 18, 6)
    for (let f = 0; f < 4; f++) {
      const y = -0.061 - 0.025 * f
      hand.tube(
        [side * 0.101, y, z - 0.037],
        [side * 0.034, y - 0.007, z - 0.075],
        0.016,
        0.012,
        0xcd977e,
        18,
        6,
      )
    }
    fingers.push(hand.done(gun))
  }
  gun.rotation.order = 'YXZ'
  const tip = group(gun)
  tip.position.z = -1.035
  const torsoBase = new Build()
  torsoBase.tube([0, -0.306, 0], [0, 0.046, 0], 0.174, 0.15, 0x39313b, 17, 9, 0.75)
  torsoBase.done(torso)
  const upper = new Build()
    .tube([0, 0, 0], [0, 0.22, 0], 0.073, 0.078, dress, 17, 8)
    .tube([0, 0.22, 0], [0, 1, 0], 0.078, 0.055, 0x574c55, 17, 8)
    .geo()
  const lower = new Build()
    .tube([0, 0, 0], [0, 0.31, 0], 0.059, 0.06, 0x40363f, 17, 8)
    .tube([0, 0.31, 0], [0, 0.82, 0], 0.059, 0.038, dress, 17, 8)
    .tube([0, 0.82, 0], [0, 1.07, 0], 0.04, 0.04, skin, 18, 7)
    .geo()
  const Y = new T.Vector3(0, 1, 0),
    delta = new T.Vector3()
  const arms = [-1, 1].map((side) => ({
    side,
    upper: mesh(upper, shell),
    lower: mesh(lower, shell),
    hand: new T.Vector3(),
    elbow: new T.Vector3(),
    shoulder: new T.Vector3(),
  }))
  function span(o, a, b) {
    delta.subVectors(b, a)
    o.position.copy(a)
    o.scale.y = delta.length()
    o.quaternion.setFromUnitVectors(Y, delta.normalize())
  }
  let pivot = 2.16
  function ease(x) {
    x = clamp(x)
    return x * x * (3 - 2 * x)
  }
  function pose(c, dt, t, nose, lean) {
    const s = c.action
    const alt = !!s?.alternate
    const m = s?.transition,
      phase = m?.t || 0
    const tuck = ease((phase - 0.05) / 0.29) * (1 - ease((phase - 0.61) / 0.35))
    const switchPose = m?.change ? tuck : 0
    const reachDown = ease((phase - 0.15) / 0.21) * (1 - ease((phase - 0.52) / 0.21))
    const settle = Math.sin(PI * clamp((phase - 0.82) / 0.18))
    long.visible = alt
    compact.visible = !alt
    tip.position.z = alt ? -1.035 : -0.7
    const recoil = s
      ? (alt ? 1.38 : 0.69) * sin(clamp(s.age / (alt ? 0.158 : 0.066)) * PI) * exp(-s.age * (alt ? 8 : 12))
      : 0
    const up = (s?.lift ?? 0.67) * (1 - 0.38 * tuck - 0.35 * switchPose),
      yaw = (s?.yaw ?? 2.34) - 0.81 * tuck - 0.55 * switchPose
    const lift = (s?.elevation || 0) * (1 - tuck)
    // Draw the free hand inward, dip into the car, then return with a
    // small overshoot. Hand and elbow targets share the same curve.
    fingers[0].position.set(-0.065 * reachDown, -0.197 * reachDown, 0.11 * reachDown)
    fingers[0].rotation.x = -0.23 * reachDown
    const swing = yaw - Math.PI
    const desired = yaw - 0.59 + 0.29 * sin(swing)
    pivot = damp(pivot, desired, 13, dt)
    if (!s) pivot = 1.82
    const breathe = 0.011 * sin(t * 3.77)
    torso.position.set(
      0.416 + 0.219 * up + 0.04 * lean,
      1.026 + 0.314 * up + breathe,
      0.033 - 0.1 * recoil - 0.032 * up,
    )
    torso.rotation.set(
      0.13 * up - 0.099 * recoil + 0.056 * nose + 0.23 * switchPose,
      -pivot,
      -0.082 * up + 0.058 * lean,
    )
    head.position.set(0.025, 0.443 + 0.013 * sin(t * 2.31) - 0.032 * recoil, 0.022)
    head.rotation.set(
      lift * 0.58 - 0.067 - 0.097 * up - 0.12 * recoil + 0.052 * nose - 0.38 * tuck,
      pivot - yaw + 0.03 * sin(t * 3.81),
      0.081 + lean * 0.1,
    )
    head.breeze(dt, t, c, -yaw)
    const reach = 0.128 - 0.055 * recoil - 0.11 * tuck + 0.027 * settle
    gun.position.set(
      torso.position.x + 0.158 * cos(yaw) + reach * sin(yaw),
      torso.position.y + 0.198 + 0.058 * up - 0.076 * tuck - 0.19 * switchPose + 0.013 * sin(t * 3.2),
      torso.position.z + 0.158 * sin(yaw) - reach * cos(yaw),
    )
    gun.rotation.set(
      lift -
        0.375 +
        0.289 * up +
        0.156 * recoil +
        0.022 * sin(t * 3) +
        0.49 * tuck -
        1.01 * switchPose +
        0.07 * settle,
      -yaw,
      -0.149 * recoil + 0.049 * sin(t * 5.6) - 0.76 * tuck,
    )
    for (const { side, upper, lower, shoulder, hand, elbow } of arms) {
      shoulder
        .set(side * 0.169, 0.276, 0.012)
        .applyQuaternion(torso.quaternion)
        .add(torso.position)
      hand
        .set(side * 0.066, -0.097, side > 0 ? -0.212 : -0.372)
        .add(delta.copy(fingers[side > 0 ? 1 : 0].position).multiply(gun.scale))
        .applyQuaternion(gun.quaternion)
        .add(gun.position)
      const bend = Math.sqrt(Math.max(0.001, 0.303 ** 2 - shoulder.distanceToSquared(hand) * 0.25))
      elbow.lerpVectors(shoulder, hand, 0.493)
      elbow.x += side * cos(yaw) * bend * 0.49
      elbow.y -= bend * 0.88
      elbow.z += side * sin(yaw) * bend * 0.49
      span(upper, shoulder, elbow)
      span(lower, elbow, hand)
    }
  }
  return { pose, tip, gun: long, torso, compact }
}

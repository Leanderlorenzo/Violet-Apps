// Heavy salvage fleet. All fittings share the deformable body geometry,
// except for the suspended tackle, which has its own damped swing.
import { Build, sin, cos, clamp, mesh } from './core.js'
import {
  bar,
  tip,
  skull,
  stack,
  grille,
  cab,
  motor,
  plow,
  mast,
  lamp,
  panel,
  steel,
  coal,
  salt,
  red,
  chrome,
  brass,
  rust,
  black,
  signs,
} from './hardware.js'

function drum(b, x, y, z, r, w) {
  bar(b, [x - w, y, z], [x + w, y, z], r, coal, 3, 10)
  for (const side of signs) {
    const a = x + w * side
    bar(b, [a, y, z], [a + 0.067 * side, y, z], r * 1.32, rust, 3, 12)
    bar(b, [a + 0.067 * side, y, z], [a + 0.115 * side, y, z], r * 0.74, black, 0, 10)
    bar(b, [a + 0.115 * side, y, z], [a + 0.162 * side, y, z], r * 0.38, chrome, 8, 8)
  }
  for (let j = -4; j <= 4; j++)
    bar(b, [x + w * j * 0.21, y, z], [x + w * (j + 0.57) * 0.21, y, z], r * 1.05, steel, 8, 10)
}
function truss(b, s, base, top) {
  const p = (u, h) => [
    s * (1 - 0.61 * u),
    base[0] + (top[0] - base[0]) * u + h * (1.02 - 0.7 * u),
    base[1] + u * (top[1] - base[1]),
  ]
  for (let j = 0; j < 2; j++) bar(b, p(0, j), p(1, j), 0.106, j ? rust : steel, 3)
  for (let j = 0; j < 7; j++)
    bar(b, p(j / 7, j % 2), p((j + 1) / 7, 1 - (j % 2)), 0.064, j % 2 ? brass : coal, 3)
  bar(b, [s * 1.15, 1.6, 3.03], p(0.69, 0), 0.136, coal)
  bar(b, [s * 0.92, 1.6, 0.05], p(1, 1), 0.035, black)
  for (let j = 0; j < 5; j++) {
    const a = p(j * 0.18 + 0.11, 1)
    tip(b, a, [a[0] + 0.29 * s, a[1] + 0.55, a[2] - 0.22], 0.114)
  }
}

export function tackle(b, f, high) {
  const z = high ? 4.21 : 4.72,
    y = high ? 5.35 : 4.52
  drum(b, 0, 1.94, 1.23, 0.52, 0.64)
  drum(b, 0, y, z, 0.31, 0.47)
  for (const s of signs) {
    if (high) truss(b, s, [1.52, 0.17], [5.06, z])
    bar(b, [s * 0.43, 2.24, 1.23], [s * 0.35, y + 0.22, z], 0.029, chrome)
    bar(b, [s * 0.15, 1.93, 1.25], [s * 0.23, y - 0.18, z], 0.031, black)
  }
  f.sling = [0, y - 0.22, z + 0.06]
}
const block = new Build()
for (const s of signs) {
  bar(block, [s * 0.27, 0, 0], [s * 0.097, -1.45, 0.04], 0.043, black)
  for (let j = 0; j < 6; j++) {
    const t = j * 0.2
    bar(block, [s * (0.27 - t * 0.12), -t, 0], [s * (0.26 - t * 0.12), -t - 0.087, 0], 0.056, steel)
  }
}
block.box(0, -1.51, 0, 0.53, 0.54, 0.34, red, 3)
bar(block, [0, -1.48, -0.2], [0, -1.48, 0.23], 0.151, brass)
skull(block, 0, -1.52, 0.25, 0.2, 1)
for (let j = 0; j < 10; j++) {
  const p = (i) => [0.32 * sin(i * 0.495), -2.09 + 0.365 * cos(i * 0.495), 0]
  block.tube(p(j), p(j + 1), 0.12 - 0.009 * j, 0.111 - 0.009 * j, chrome, 8, 6)
}
const hook = block.geo()
export function swing(c) {
  const chain = mesh(hook, c.shell)
  chain.name = 'Swing block'
  chain.position.set(...c.sling)
  let lean = 0,
    rate = 0,
    fore = 0,
    drag = 0,
    prev = 0
  return (t, steer) => {
    if (!prev || t < prev || t - prev > 0.3) {
      rate = drag = 0
      fore = 0.09
      lean = 0.05 * sin(2 * t)
    }
    const dt = clamp(t - prev, 0, 0.07)
    prev = t
    const slip = cos(c.a) * c.dx + sin(c.a) * c.dz
    rate +=
      dt * (18 * (clamp(-0.05 * slip - 0.27 * steer + 0.07 * sin(3.9 * t), -0.72, 0.72) - lean) - 3.2 * rate)
    drag += dt * (21 * (clamp(0.09 + 0.067 * cos(4.7 * t) + c.bounce * 1.3, 0.01, 0.56) - fore) - 3.7 * drag)
    lean += rate * dt
    fore += drag * dt
    chain.rotation.set(-fore, 0.27 * sin(t * 2.56) + lean, lean)
  }
}
export function salvage(id, b, f, platform) {
  const tow = id === 'jaw'
  const paint = tow ? 0x9b4325 : 0x51514a
  f.W = tow ? 1.54 : 1.65
  f.L = tow ? 4.09 : 4.58
  f.mass = tow ? 2.72 : 3.19
  f.height = tow ? 4.97 : 4.41
  f.spike = tow ? 0.48 : 0.63
  f.axes = (tow ? [-2.85, 1.1, 2.94] : [-3.47, -1.59, 1.51, 3.4]).map((z) => [z, 0.821, 0.63, f.W - 0.29])
  platform(b, f.axes, f.L, f.W, paint)
  const front = -f.L
  const top = cab(b, tow ? -1.14 : -3.23, tow ? 2.23 : 2.49, 1.31, paint, 1.22, true)
  f.seat = [0, top + 0.13, tow ? -1.18 : -3.24]
  if (tow) {
    panel(
      b,
      [
        [front, 0.87, 1.13, 1.92],
        [-3.83, 1.12, 1.12, 2.06],
        [-2, 1.24, 1.22, 2.29],
      ],
      paint,
    )
    motor(b, -2.97, 2.07, 0.86, 3)
    tackle(b, f, true)
  } else {
    // A split cistern with two different generations of repair hoops.
    for (const s of signs) {
      const x = 0.75 * s,
        y = 2.37
      bar(b, [x, y, -1.9], [x, y, 3.97], 0.787, paint, 3, 13)
      b.tube([x, y, 3.97], [x, y, 4.32], 0.79, 0.51, rust, 3, 13)
      bar(b, [x, y, 4.32], [x, y, 4.41], 0.42, coal, 3, 11)
      skull(b, x, y, 4.43, 0.31, 1)
      for (let j = 0; j < 7; j++) {
        const z = -1.72 + 0.9 * j
        bar(b, [x, y, z], [x, y, z + 0.097], 0.84, j % 3 ? steel : brass, 8, 12)
        for (let i = -1; i < 4; i++) {
          const a = i * 0.57 + 0.06 * sin(j)
          const p = (r, u) => [x + s * r * sin(a), y + r * cos(a), z + u]
          const length = 0.54 + 0.52 * (1 + sin(13.44 * j + 17 * i + s))
          bar(b, p(0.72, 0), p(0.88, 0.031), 0.151, coal)
          tip(
            b,
            p(0.83, 0),
            p(0.83 + length * (i === 3 ? 0.33 : 0.79), 0.14 + length * 0.39),
            0.107,
            j % 2 ? steel : salt,
          )
        }
      }
    }
    for (let j = 0; j < 8; j++)
      bar(b, [-0.33, 1.2 + j * 0.31, 4.54], [0.33, 1.2 + j * 0.31, 4.54], 0.053, salt)
    for (const s of signs) bar(b, [s * 0.33, 1.14, 4.54], [s * 0.33, 3.44, 4.54], 0.065, coal)
    bar(b, [0, 3.1, -1.1], [0, 3.53, -1.1], 0.51, rust, 3, 10)
    bar(b, [0, 3.5, -1.1], [0, 3.64, -1.1], 0.57, brass)
  }
  if (tow) {
    // Two open spanners salvaged as the uprights of the grille guard.
    grille(b, front - 0.019, 1.71, 1.34, 0.71, 9, brass)
    bar(b, [-1.45, 0.83, front - 0.25], [1.45, 0.83, front - 0.25], 0.186, steel, 3, 8)
    for (const s of signs) {
      const point = (x, y) => [s * (0.6 + 0.31 * (y - 0.63) + x), y, front - 0.29 - 0.11 * (y - 0.63)]
      bar(b, point(0, 0.44), point(0, 2.12), 0.14, salt, 8, 6)
      bar(b, point(0.02, 0.48), point(0.02, 1.93), 0.107, steel, 3, 6)
      for (const j of signs) {
        bar(b, point(0, 1.97), point(0.29 * j, 2.19), 0.147, salt, 8, 6)
        bar(b, point(0.29 * j, 2.19), point(0.26 * j, 2.56 - j * 0.062), 0.121, salt, 8, 6)
      }
      for (let n = 0; n < 4; n++) {
        const x = (n + 0.5) * s * 0.31
        bar(b, [x, 0.85, front - 0.29], [x, 0.29, front - 0.48], 0.056, steel)
      }
    }
    skull(b, 0, 1.63, front - 0.17, 0.38)
  } else {
    grille(b, front - 0.015, 1.72, 1.57, 1, 15, steel)
    plow(b, f.W, f.L + 0.03, 0.84, 8)
    for (let i = -1; i <= 1; i++) skull(b, i * 0.47, 1.69, front - 0.15, i ? 0.225 : 0.302)
  }
  for (const s of signs) {
    for (let j = 0; j < 2; j++) {
      lamp(b, s * (tow ? 1.29 : 1 + j * 0.29), tow ? 1.32 + 0.33 * j : 1.85, front - 0.07, tow ? 0.16 : 0.133)
      stack(
        b,
        s * (1.23 + 0.21 * j),
        1.28,
        tow ? 0.04 + j * 0.33 : -2.12 + j * 0.29,
        3.18 - j * 0.34,
        0.13,
        0.28,
      )
    }
    const z = tow ? -1.49 : -3.45
    mast(b, 1.31 * s, 2.14, z, s > 0 ? 2.26 : 1.91, 1.76, s, s < 0 ? coal : red, 0.49)
    lamp(b, s * 1.19, 1.27, f.L - 0.17, 0.155, 1)
    for (let j = 0; j < 4; j++) {
      const x = (0.17 + j * 0.29) * s
      bar(b, [x, top + 0.07, z - 0.52], [x, top - 0.84, z - 0.72], 0.033, coal)
      if (!tow)
        tip(
          b,
          [x, top, z - 0.45],
          [x + s * (0.24 + 0.07 * j), top + 0.85 + 0.33 * sin(j * 2.45 + s), z - 0.92],
          0.106,
          salt,
        )
    }
    if (tow) {
      bar(b, [s * 1.18, 1.6, 0.94], [s * 1.22, 1.59, 3.37], 0.27, ironColor, 3, 9)
      for (let j = 0; j < 4; j++)
        tip(b, [s * 1.2, 1.77, 1 + j * 0.66], [s * 1.91, 2.18, 1.19 + j * 0.66], 0.16)
      bar(b, [s * 1.32, 1.71, 3.62], [s * 1.33, 0.92, 4.06], 0.145, brass)
    }
  }
}
const ironColor = 0x453b35

// Salvaged wheel above the trailer ladder. The pendant rocks on its top pin.
const badge = new Build()
bar(badge, [0, 0, 0], [0, 0, 0.09], 0.633, coal, 3, 14)
bar(badge, [0, 0, 0.09], [0, 0, 0.14], 0.57, rust, 3, 14)
for (let i = 0; i < 14; i++) {
  const a = (i * Math.PI) / 7
  bar(
    badge,
    [0.54 * sin(a), 0.54 * cos(a), 0.064],
    [0.705 * sin(a), 0.705 * cos(a), 0.064],
    0.105,
    steel,
    3,
    5,
  )
}
for (const s of signs)
  for (let i = 0; i < 3; i++) {
    const y = 0.14 - i * 0.17
    tip(
      badge,
      [s * 0.46, y, 0.082],
      [s * (1.21 - 0.132 * i), y + 0.41 - 0.062 * i, 0.021],
      0.143,
      i === 1 ? brass : salt,
    )
  }
skull(badge, 0, 0.03, 0.19, 0.535, 1)
const medallion = badge.geo()
export function trophy(c) {
  const m = mesh(medallion, c.tank)
  m.name = 'Trailer trophy'
  return (t, steer) => {
    const age = c.strike?.age ?? 2
    const shock = age < 1 ? Math.exp(-4.6 * age) * sin(age * 30) : 0
    const tilt = 0.28 * shock + 0.083 * steer + 0.027 * sin(6.2 * t)
    m.rotation.set(-0.14 - 0.19 * shock, 0.093 * sin(4 * t), tilt)
    m.position.set(0.53 * sin(tilt), 2.65 + 0.53 * (1 - cos(tilt)), 4.612 + 0.11 * shock)
  }
}

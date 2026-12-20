import { Build, T, TAU, PI, clamp, tone, sin, cos, max, min, abs, rng, mesh, group, scene } from './core.js'
export const coal = 0x241e1b,
  tire = 0x201f20,
  steel = 0x625852,
  salt = 0xc7b89f,
  chrome = 0xd4cbb4,
  bone = 0xf3ddae,
  red = 0xb53114,
  brass = 0xae7840,
  rust = 0x914624,
  black = 0x171719,
  glass = 0x172427
export const signs = [-1, 1]
export const bar = (b, a, z, r = 0.034, c = steel, k = 8, n = 5) => b.tube(a, z, r, r, c, k, n)
export const tip = (b, a, z, r = 0.086, c = salt) => b.tube(a, z, r, 0.004, c, 8, 5)
// Body stations are [distance along the frame, half width, sill, crown, edge bevel].
// Shared vertices keep the outlines continuous right through the metal folds.
export function panel(b, rows, c, k = 3, ox = 0) {
  const loops = rows.map(([z, w, f, t, edge]) => {
    const e = min((t - f) * 0.42, edge ?? 0.092, w * 0.56)
    return [
      [-w + e, f],
      [-w, f + e],
      [-w, t - e],
      [-w + e, t],
      [w - e, t],
      [w, t - e],
      [w, f + e],
      [w - e, f],
    ].map(([x, h]) => [x + ox, h, z])
  })
  for (let i = 0; i < loops.length; i++) {
    const a = loops[i],
      d = loops[i - 1]
    for (let j = 0; j < 8; j++) {
      const n = (j + 1) % 8
      if (d) b.q(a[j], a[n], d[n], d[j], tone(c, [0.55, 0.87, 1.13, 1.04, 1.09, 0.91, 0.63, 0.52][j]), k)
      if ((i === 0 || i === loops.length - 1) && j >= 1 && j < 7) b.tri(a[0], a[j], a[n], tone(c, 0.94), k)
    }
  }
}
export function lamp(b, x, y, z, size = 0.119, s = -1, on = true) {
  bar(b, [x, y, z - 0.04 * s], [x, y, z + 0.113 * s], size * 1.198, steel, 8, 9)
  bar(b, [x, y, z + 0.112 * s], [x, y, z + 0.134 * s], size, black, 0, 9)
  bar(
    b,
    [x, y, z + 0.134 * s],
    [x, y, z + 0.148 * s],
    size * 0.868,
    s < 0 ? 0xffedbf : red,
    on ? (s < 0 ? 28 : 29) : 3,
    9,
  )
}
export function skull(b, x, y, z, r = 0.17, d = -1) {
  const P = (a, h, w) => [x + a * r, y + h * r, z + d * w * r]
  b.tube(P(0, -0.68, 0), P(0, 0.31, 0), r * 0.44, r * 0.795, bone, 3, 8, 0.76)
  b.tube(P(0, 0.31, 0), P(0, 0.86, 0), r * 0.796, r * 0.491, bone, 3, 8, 0.76)
  for (let s of signs) {
    bar(b, P(0.339 * s, 0.009, 0.298), P(0.336 * s, 0.013, 0.539), r * 0.236, black, 0, 6)
    bar(b, P(0.073 * s, -0.19, 0.461), P(0.105 * s, -0.337, 0.417), r * 0.069, coal, 0)
  }
  for (let j = -2; j <= 2; j++)
    bar(b, P(0.154 * j, -0.52, 0.21), P(0.157 * j, -0.934, 0.259), 0.067 * r, bone, 3, 4)
}
export function mast(b, x, y, z, h, len, s = 1, c = red, w = 0.42) {
  bar(b, [x, y, z], [x + 0.084 * s, y + h, z + 0.238], 0.023, coal)
  const P = (u, v) => [
    x + 0.084 * s + s * len * (0.386 * u + 0.046 * sin(u * 6.48)),
    y + h - w * v + 0.072 * sin(8 * u) - u * 0.236,
    z + 0.238 + len * u * (1 - 0.213 * sin(v * PI) * u * u),
    u,
    v,
  ]
  for (let j = 0; j < 8; j++)
    for (let i = 0; i < 3; i++)
      b.q(
        P(j / 8, i / 3),
        P((j + 1) / 8, i / 3),
        P((j + 1) / 8, (i + 1) / 3),
        P(j / 8, (i + 1) / 3),
        j === 1 ? bone : c,
        72,
      )
}
export function stack(b, x, y, z, h, r = 0.098, out = 0.21) {
  const s = Math.sign(x)
  bar(b, [x, y, z], [x, y + h - 0.27, z], r, steel, 8, 8)
  for (let a of [0.21, 0.71]) bar(b, [x, y + a * h, z], [x, y + a * h + 0.088, z], r * 1.182, salt, 8, 8)
  const a = [x, y + h - 0.27, z],
    p = [x + out * s, y + h, z + 0.156]
  ;(b.ports ??= []).push({ p, pitch: 0.91, cant: Math.atan2(out, 0.156), r })
  bar(b, a, p, r, chrome, 8, 8)
  bar(b, p, [p[0] + s * 0.009, p[1] + 0.013, p[2] + 0.01], r * 0.821, black, 0, 8)
}
export function motor(b, z, y, size = 1, count = 3, bright = true) {
  const d = size
  b.box(0, y + 0.108 * d, z, 0.803 * d, 0.381 * d, 0.774 * d, steel, 3)
  b.box(0, y + 0.318 * d, z, 0.57 * d, 0.214 * d, 0.65 * d, black)
  for (let j = 0; j < 6; j++)
    b.box(0, y + 0.253 * d, z + (0.281 - j * 0.111) * d, 0.675 * d, 0.208 * d, 0.047 * d, salt, 8)
  b.box(0, y + 0.488 * d, z - 0.114 * d, 0.857 * d, 0.236 * d, 0.546 * d, bright ? chrome : iron, 8)
  for (let j = 0; j < count; j++) {
    const x = ((j - (count - 1) * 0.5) * 0.785 * d) / count,
      r = (0.367 * d) / count
    bar(b, [x, y + 0.501 * d, z - 0.31 * d], [x, y + 0.501 * d, z - 0.439 * d], r, nickel, 8, 8)
    bar(b, [x, y + 0.501 * d, z - 0.437 * d], [x, y + 0.501 * d, z - 0.45 * d], r * 0.789, black, 0, 8)
  }
  for (let s of signs)
    for (let j = 0; j < 4; j++) {
      const u = z + (0.156 * j - 0.254) * d
      bar(
        b,
        [0.281 * d * s, y + 0.255 * d, u],
        [s * 0.546 * d, y + 0.065 * d, u + 0.112 * d],
        0.066 * d,
        bright ? salt : steel,
        8,
      )
    }
}
const nickel = 0xad9e82,
  iron = 0x4c4239
export function grille(b, z, y, w, h, n, c = chrome) {
  b.box(0, y, z, w, h, 0.074, black)
  for (let i = 0; i < n; i++)
    b.box((i / (n - 1) - 0.5) * w, y, z - 0.054, w / (n * 2.38), h + 0.043, 0.064, c, 8)
  for (let s of signs) b.box(0, y + h * 0.5 * s, z - 0.067, w + 0.084, 0.075, 0.078, c, 8)
}
export function plow(b, W, L, H, teeth = 0) {
  for (let s of signs) {
    const p = (i, t) => [s * i * W, 0.163 + t * H, -L - 0.41 + 0.371 * i + 0.173 * t - 0.103 * sin(PI * t)]
    for (let j = 0; j < 3; j++) {
      let t = j / 3,
        n = t + 1 / 3
      b.q(p(0, t), p(1, t), p(1, n), p(0, n), tone(iron, 1.07 + t * 0.44), 3)
      bar(b, p(1, t), p(1, n), 0.074, steel)
    }
    for (let i = 0; i < 6; i++) {
      let k = i / 6
      bar(b, p(k, 0), p(k, 1), 0.044, i % 2 ? coal : nickel)
      if (teeth) tip(b, p(k, 0.13), [k * s * W, 0.082, -L - 0.935 + 0.39 * k], 0.101, nickel)
    }
    bar(b, p(0, 0.02), p(1, 0.02), 0.074, chrome)
    bar(b, p(0, 1), p(1, 1), 0.054, salt)
  }
}
export function glasshouse(b, z1, z2, y, w, height, c, rake = 0.34, back = 0.24, slat = false) {
  const roof = w * 0.849,
    top = y + height,
    f = z1 + rake,
    r = z2 - back
  panel(
    b,
    [
      [z1, w, y, y + 0.07],
      [f, roof, y, top],
      [r, roof, y, top],
      [z2, w, y, y + 0.079],
    ],
    glass,
    4,
  )
  panel(
    b,
    [
      [f - 0.062, roof * 0.96, top - 0.025, top + 0.044],
      [f + 0.117, roof + 0.023, top - 0.013, top + 0.117],
      [r - 0.05, roof, top - 0.02, top + 0.114],
      [r + 0.047, roof * 0.91, top - 0.043, top + 0.029],
    ],
    c,
  )
  for (let s of signs) {
    bar(b, [s * w, y, z1], [s * roof, top, f], 0.051, c, 3)
    bar(b, [s * w, y, z2], [s * roof, top, r], 0.095, c, 3)
    bar(b, [s * w, y, (z2 + z1) * 0.5 + 0.061], [s * roof, top, (z2 + z1) * 0.5 + 0.061], 0.041, steel)
    bar(b, [s * w, y, z1], [s * w, y, z2], 0.038, nickel)
  }
  bar(b, [0, y, z1 - 0.022], [0, top, f - 0.033], 0.036, nickel)
  if (slat)
    for (let i = 0; i < 4; i++) {
      const u = (i + 1) / 5
      bar(
        b,
        [-w * 0.91, y + u * height, z1 + u * rake - 0.061],
        [w * 0.91, y + u * height, z1 + u * rake - 0.061],
        0.037,
        iron,
      )
    }
  return top + 0.091
}
export function cab(b, z, y, w, c, h = 1.338, wide = false) {
  panel(
    b,
    [
      [z - 1.14, w * 0.91, y - 0.87, y],
      [z - 0.88, w, y - 0.94, y + 0.162],
      [z + 0.82, w, y - 0.913, y + 0.178],
      [z + 1.14, w * 0.76, y - 0.827, y + 0.071],
    ],
    c,
  )
  const roof = glasshouse(b, z - 1.029, z + 0.996, y + 0.102, w * 0.967, h - 0.1, c, 0.258, 0.155, wide)
  for (let s of signs) {
    b.box(s * w, y - 0.39, z, 0.092, 0.842, 1.43, tone(c, 0.751), 3)
    b.box(s * (w + 0.043), y - 0.359, z, 0.043, 0.68, 1.297, c, 3)
    b.box(s * (w + 0.083), y - 0.13, z + 0.449, 0.054, 0.074, 0.24, chrome, 8)
    bar(b, [s * w, y - 0.291, z - 0.784], [s * (w + 0.357), y + 0.53, z - 0.775], 0.032, nickel)
    b.box((w + 0.361) * s, y + 0.54, z - 0.773, 0.139, 0.377, 0.156, steel, 8)
    for (let j = 0; j < 3; j++) b.box(s * w, y - 1.026 - j * 0.184, z, 0.294, 0.069, 1.19, steel, 8)
    lamp(b, s * w * 0.76, roof + 0.051, z - 0.772, 0.079)
  }
  return roof
}
export function wheel(r, w, s, spike, mask = steel) {
  const b = new Build(),
    n = r > 0.64 ? 18 : 14
  const X = (dx, y = 0, z = 0) => [s * w * dx, r * y, r * z]
  b.tube(X(-0.49), X(0.49), r, r, tire, 0, n)
  b.tube(X(0.483), X(0.57), r, r * 0.827, 0x342f2a, 3, n)
  for (let j = 0; j < n; j++) {
    const point = (u, t, a) => X(u, a * sin(((j + t) * TAU) / n), a * cos(((j + t) * TAU) / n))
    for (let t of signs) {
      let a = point(t * 0.48, 0.341, 1.021),
        p = point(0, -0.013, 1.025)
      bar(b, a, p, r * 0.069, j % 3 ? 0x392f27 : 0x52463b, 0, 4)
    }
    if (j % 2 === 0) bar(b, point(0.59, 0, 0.574), point(0.632, 0, 0.574), 0.022, chrome, 8, 4)
  }
  b.tube(X(0.552), X(0.59), 0.669 * r, 0.652 * r, mask, 3, n)
  b.tube(X(0.586), X(0.602), r * 0.49, r * 0.461, black, 0, n)
  b.tube(X(0.594), X(0.66), r * 0.357, r * 0.255, nickel, 8, 9)
  if (spike) {
    b.tube(X(0.664), [s * (w * 0.66 + spike), 0, 0], r * 0.206, 0.005, steel, 8, 7)
    for (let j = 0; j < 3; j++) {
      const a = (j * TAU) / 3
      tip(
        b,
        X(0.615, 0.401 * sin(a), 0.401 * cos(a)),
        [s * (w * 0.62 + 0.67 * spike), r * 0.554 * sin(a + 0.46), r * 0.554 * cos(a + 0.46)],
        r * 0.089,
        salt,
      )
    }
  }
  return b.geo()
}
export function chassis(b, axes) {
  for (let [z, r, w, dx] of axes) {
    bar(b, [-dx, r, z], [dx, r, z], r * 0.151, iron, 3)
    b.tube([-0.2, r, z], [0.2, r, z], r * 0.387, r * 0.371, coal, 8, 7)
    for (let s of signs) {
      bar(b, [dx * 0.8 * s, r, z], [s * dx * 0.47, r + 0.42, z + 0.546], 0.073, salt)
      bar(b, [dx * 0.8 * s, r, z], [s * dx * 0.47, r + 0.42, z - 0.546], 0.066, iron)
    }
  }
}

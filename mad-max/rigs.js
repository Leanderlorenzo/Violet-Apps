import { salvage, tackle } from './salvage.js'
import { Build, TAU, PI, cos, sin, abs, tone, rng } from './core.js'
import {
  coal,
  tire,
  steel,
  salt,
  chrome,
  bone,
  red,
  brass,
  rust,
  black,
  glass,
  signs,
  bar,
  tip,
  panel,
  lamp,
  skull,
  mast,
  stack,
  motor,
  grille,
  plow,
  glasshouse,
  cab,
  chassis,
} from './hardware.js'

function cistern(b, z, y, L, r, c, war) {
  const shell = (u, v) => [0, y, z + L * u]
  for (let [p, q, r1, r2] of [
    [-0.544, -0.517, 0.65, 0.918],
    [-0.517, -0.482, 0.918, 1],
    [-0.482, 0.482, 1, 1],
    [0.482, 0.517, 1, 0.918],
    [0.517, 0.544, 0.918, 0.65],
  ]) {
    b.tube(shell(p), shell(q), r * r1, r * r2, c, 3, 18)
  }
  for (let j = -3; j <= 3; j++) {
    let section = 0.154 * j
    const p = z + L * section
    b.tube([0, y, p - 0.079], [0, y, p + 0.079], r * 1.052, r * 1.052, j % 2 ? steel : coal, 8, 18)
    if (war)
      for (let n = -5; n <= 5; n++) {
        const a = n * 0.299
        tip(
          b,
          [r * sin(a), y + r * cos(a), p],
          [(r + 0.515) * sin(a), y + (r + 0.584) * cos(a), p + 0.261],
          0.092,
          n % 2 ? salt : steel,
        )
      }
  }
  for (let s of signs) {
    const l = z - L * 0.48,
      m = z + L * 0.48
    for (let j = 0; j < 3; j++)
      bar(
        b,
        [s * r * 1.028, y - 0.37 + j * 0.143, l],
        [s * r * 1.028, y - 0.37 + j * 0.143, m],
        0.052,
        j === 1 ? steel : salt,
      )
    bar(b, [s * (r + 0.062), y - 0.352, m], [s * (r + 0.062), y - 0.983, m + 0.16], 0.084, steel)
    lamp(b, s * r * 0.826, y - 0.731, z + L * 0.512, 0.119, 1)
    b.box(s * r * 0.834, y - 1.176, z + L * 0.397, 0.692, 0.18, L * 0.255, steel, 3)
    for (let j = 0; j < 3; j++)
      bar(b, [s * 0.3, y - 0.965, z + L * 0.553], [s * 0.3, y + 1.436, z + L * 0.553], 0.039, salt)
  }
  for (let n = 0; n < 8; n++)
    bar(
      b,
      [-0.29, y - 0.881 + n * 0.28, z + L * 0.553],
      [0.29, y - 0.881 + n * 0.28, z + L * 0.553],
      0.037,
      chrome,
    )
  for (let u of [-0.34, 0.34]) {
    let h = z + u * L
    b.tube([0, y + r - 0.13, h], [0, y + r + 0.132, h], 0.482, 0.424, steel, 3, 12)
    b.tube([0, y + r + 0.131, h], [0, y + r + 0.186, h], 0.346, 0.338, black, 8, 12)
  }
  if (war) {
    // Salvaged lookout shell recessed into the upper round of the tank.
    const h = y + r - 0.28
    panel(
      b,
      [
        [z - 1.56, 0.66, h - 0.38, h + 0.224],
        [z - 0.98, 0.847, h - 0.37, h + 0.55],
        [z + 0.731, 0.804, h - 0.281, h + 0.437],
        [z + 1.253, 0.629, h - 0.36, h + 0.194],
      ],
      c,
    )
    glasshouse(b, z - 0.936, z + 0.854, h + 0.47, 0.732, 0.538, coal, 0.435, 0.442, true)
    for (let s of signs) {
      bar(b, [s * 0.995, y + 0.913, z - 1.619], [s * 0.886, h + 0.966, z - 0.713], 0.062, iron)
      bar(b, [s * 0.886, h + 0.966, z - 0.713], [s * 0.987, y + 0.883, z + 1.374], 0.052, nickel)
      mast(b, s * 0.745, h, z + L * 0.337, 1.315, 1.4, s, s < 0 ? coal : red, 0.328)
    }
  }
}
const iron = 0x463b33,
  nickel = 0x978778
function trailer(long) {
  const b = new Build(),
    L = long ? 4.97 : 4.274
  const axes = [
    [L - 3.4, 0.616, 0.55, 1.069],
    [L - 2.027, 0.616, 0.55, 1.069],
    [L - 0.663, 0.616, 0.55, 1.069],
  ]
  if (long) axes.unshift([-2.82, 0.616, 0.54, 1.05])
  chassis(b, axes)
  b.box(0, 0.958, 0.04, 1.947, 0.422, L * 2, iron)
  cistern(b, 0, 2.183, L * 1.88, 1.298, long ? 0x907347 : 0x484039, !long)
  for (let s of signs) {
    b.box(1.116 * s, 0.899, 0, 0.324, 0.171, L * 1.91, steel, 8)
    for (let j = 0; j < 8; j++) {
      let z = (j / 7 - 0.5) * L * 1.778
      bar(b, [s * 0.934, 0.87, z], [s * 1.351, 1.446, z], 0.061, iron)
      if (long) b.box(s * 1.385, 1.63, z, 0.135, 0.763, 0.925, j % 2 ? 0x906443 : 0x9f7445, 3)
    }
  }
  if (long) {
    for (let s of signs) {
      b.box(s * 0.486, 3.481, 0, 0.092, 0.161, L * 1.731, coal)
      for (let j = -2; j < 3; j++) bar(b, [s * 0.482, 3.42, j * 2], [s * 0.481, 4.1, j * 2], 0.041, salt)
      bar(b, [s * 0.481, 4.1, -4], [s * 0.481, 4.1, 4], 0.046, salt)
    }
    mast(b, 0.745, 3.177, 3, 2.126, 2.19, 1, red)
  }
  return { b, axes, L, W: 1.395, hitch: 2.24 }
}
function platform(b, axles, L, w, c) {
  chassis(b, axles)
  for (let s of signs) {
    b.box(s * 0.704, 1.007, 0, 0.249, 0.342, 2 * L - 0.366, iron)
    for (const [z, r, t, dx] of axles) {
      b.box(dx * s, 1.98 * r + 0.061, z, t + 0.074, 0.123, 1.86 * r, c, 3)
      for (let j of signs)
        bar(b, [s * dx, 2 * r, z + r * 0.832 * j], [s * dx, 1.341 * r, z + r * 1.21 * j], 0.092, c, 3)
    }
  }
  b.box(0, 1.115, 0, w * 1.787, 0.218, 2 * L - 0.513, coal)
}
function prime(id, b, f) {
  const war = id === 'rig',
    limo = id === 'eater',
    tow = id === 'mack',
    carrier = id === 'carrier'
  const c = war ? 0x3e3936 : limo ? 0xb2a283 : tow ? 0x7d3b26 : 0x88785d
  f.W = 1.483
  f.L = war ? 4.03 : 3.856
  f.mass = 3.11
  f.height = 3.56
  f.axes = [
    [-2.615, 0.755, 0.584, 1.177],
    [1.062, 0.743, 0.647, 1.184],
    [2.689, 0.743, 0.647, 1.184],
  ]
  f.spike = 0.457
  const L = f.L
  platform(b, f.axes, L, f.W, c)
  if (limo) {
    panel(
      b,
      [
        [-3.922, 0.964, 1.448, 2.109],
        [-3.589, 1.124, 1.36, 2.237],
        [-1.973, 1.188, 1.411, 2.261],
        [0.973, 1.107, 1.418, 2.29],
        [1.564, 1.021, 1.409, 2.137],
      ],
      c,
    )
    glasshouse(b, -2.167, 1.36, 2.271, 1.046, 0.973, c, 0.573, 0.491)
    grille(b, -3.95, 1.864, 1.12, 0.71, 13, salt)
    for (let s of signs)
      for (let j = 0; j < 3; j++) {
        const z = -1.725 + j * 0.924
        b.box(s * 1.161, 1.884, z, 0.104, 0.817, 0.824, 0x80715c, 3)
        bar(b, [s * 1.128, 2.105, z + 0.363], [s * 0.793, 3.236, z + 0.363], 0.069, nickel)
      }
    f.seat = [0, 3.367, 0.441]
  } else {
    const top = cab(b, -0.89, 2.166, 1.15, c, 1.204, war)
    panel(
      b,
      [
        [-L, 0.851, 1.163, 2.136],
        [-L + 0.192, 0.936, 1.15, 2.368],
        [-2.173, 1.054, 1.28, 2.524],
        [-1.891, 1.089, 1.31, 2.34],
      ],
      c,
    )
    grille(b, -L - 0.036, 1.81, 1.497, 1.136, 15, nickel)
    if (war) {
      panel(
        b,
        [
          [0.064, 0.912, 1.26, 3.001],
          [0.476, 0.951, 1.413, 3.235],
          [1.22, 0.914, 1.504, 2.78],
          [1.492, 0.673, 1.401, 2.249],
        ],
        iron,
      )
      for (let s of signs) b.box(s * 0.947, 2.564, 0.436, 0.062, 0.443, 0.667, glass, 4)
      for (let j = -3; j <= 3; j++) bar(b, [j * 0.25, 2.349, -3.872], [j * 0.25, 2.539, -2.118], 0.05, nickel)
      for (let s of signs) {
        bar(b, [s * 0.988, 1.075, -L + 0.219], [s * 1.358, 1.995, -L + 0.732], 0.101, steel)
        for (let i = 0; i < 5; i++)
          bar(b, [s * 1.113, 1.51 + i * 0.159, -3.165], [s * 1.166, 1.532 + i * 0.152, -2.219], 0.042, salt)
        for (let j = 0; j < 3; j++) lamp(b, s * (0.245 + j * 0.247), top + 0.062, -1.683, 0.091)
        for (let i = 0; i < 3; i++)
          tip(b, [s * 1.147, 2.154, -1.4 + i * 0.54], [s * 1.531, 2.359, -1.62 + i * 0.54], 0.084)
      }
      plow(b, 1.66, L + 0.095, 1.267, 1)
      skull(b, 0, 1.836, -L - 0.202, 0.368)
      for (let s of signs)
        for (let i = 0; i < 3; i++) skull(b, s * (0.412 + i * 0.434), 1.312, -L - 0.283 + 0.078 * i, 0.149)
      b.tube([0, top - 0.063, -0.601], [0, top + 0.19, -0.601], 0.61, 0.55, coal, 3, 10)
      f.seat = [0, top + 0.131, -0.601]
    } else {
      f.seat = [-0.13, top, -0.654]
      b.box(0, 0.918, -L, 2.939, 0.281, 0.264, salt, 8)
      for (let s of signs) bar(b, [s * 0.72, 0.554, -L - 0.153], [s * 0.72, 2.313, -L - 0.174], 0.092, salt)
      skull(b, 0, 1.694, -L - 0.17, 0.222)
    }
  }
  for (const s of signs) {
    for (const a of [0, 1]) {
      lamp(b, s * (0.984 + 0.251 * a), 1.586, -L + 0.027, 0.149)
      stack(b, s * (1.171 + 0.161 * a), 1.229, 0.312 + a * 0.378, 3.153 - a * 0.36, 0.126, 0.145)
      bar(b, [s * 0.938, 1.246, -0.047], [s * 1.21, 2.104, 0.381 + a * 0.377], 0.086, iron)
    }
    mast(b, s * 1.143, 1.33, -2.146, 2.182, 1.464, s, s < 0 ? coal : red, 0.369)
    lamp(b, s * 1.138, 0.877, L - 0.1, 0.175, 1)
    bar(b, [s * 1.317, 1.499, 0.461], [s * 1.317, 1.499, 1.642], 0.259, steel, 3, 8)
  }
  if (war || limo) f.trailer = trailer(limo)
  else if (tow) {
    for (let s of signs) {
      bar(b, [s * 0.828, 1.271, 1.519], [s * 0.237, 4.539, 4.723], 0.186, rust, 3)
      bar(b, [s * 0.916, 1.285, 3.209], [s * 0.237, 4.539, 4.723], 0.144, coal)
      bar(b, [s * 0.909, 1.579, 0.312], [s * 0.237, 4.539, 4.723], 0.034, black)
      bar(b, [s * 1.119, 1.37, 0.909], [s * 1.119, 1.38, 3.346], 0.338, iron, 3, 10)
    }
    tackle(b, f, false)
  } else if (carrier) {
    f.trailer = trailer(false)
    const bed = f.trailer
    bed.b = new Build()
    chassis(bed.b, bed.axes)
    for (let s of signs) {
      for (let y of [1.101, 2.995]) bed.b.box(0.826 * s, y, 0, 0.64, 0.19, 8.861, iron, 3)
      for (let j = -3; j <= 3; j += 2)
        bar(bed.b, [s * 1.285, 0.973, j], [s * 1.285, 3.373, j], 0.095, rust, 3)
    }
    for (let q of [-2.178, 2.02])
      for (let a of [1.29, 3.215]) {
        panel(
          bed.b,
          [
            [q - 1.831, 0.793, a, a + 0.469],
            [q + 0.066, 0.931, a, a + 0.702],
            [q + 1.875, 0.779, a, a + 0.529],
          ],
          a < 2 ? 0xbc966c : 0x694b35,
        )
        glasshouse(bed.b, q - 0.842, q + 1.31, a + 0.624, 0.832, 0.525, iron, 0.639, 0.409)
        for (let j of [-1, 1])
          bar(
            bed.b,
            [-0.897, a + 0.142, q + 1.123 * j],
            [0.898, a + 0.142, q + 1.123 * j],
            0.321,
            black,
            0,
            9,
          )
      }
  }
}

function speaker(b, x, y, z, r, style) {
  b.box(x, y, z + 0.18, 2.121 * r, 2.101 * r, 0.48, style ? 0x534536 : 0x392f2b, 3)
  const p = (d) => [x, y, z - d]
  b.tube(p(0), p(0.124), r, r * 0.921, nickel, 8, 10)
  b.tube(p(0.125), p(0.138), r * 0.829, r * 0.816, black, 0, 10)
  b.tube(p(0.139), p(0.17), r * 0.641, r * 0.407, steel, 3, 10)
  b.tube(p(0.171), p(0.227), r * 0.378, r * 0.273, coal, 0, 9)
}
function doof(b, f) {
  f.mass = 3.317
  f.W = 1.688
  f.L = 4.548
  f.height = 6.817
  f.spike = 0.474
  f.axes = [-3.31, -1.44, 1.412, 3.311].map((z) => [z, 0.814, 0.673, 1.349])
  platform(b, f.axes, f.L, f.W, iron)
  cab(b, -3.272, 1.983, 1.37, 0x786142, 0.831, true)
  grille(b, -4.488, 1.626, 1.97, 0.626, 15, steel)
  plow(b, 1.641, 4.441, 0.842)
  for (let s of signs) {
    for (let j = 0; j < 2; j++) lamp(b, s * (1.031 + j * 0.302), 1.359, -4.444, 0.161)
    for (let z of [-1.33, 1.099, 3.607]) bar(b, [1.54 * s, 1.146, z], [1.55 * s, 4.89, z], 0.076, iron)
    for (let j = 0; j < 3; j++) {
      const z = -0.765 + 1.694 * j
      b.tube([1.302 * s, 1.624, z], [1.69 * s, 4.067, z], 0.721, 0.598, iron, 3, 10)
      for (let y of [1.992, 2.849, 3.467])
        bar(b, [1.36 * s, y, z], [1.396 * s, y + 0.122, z], 0.72, nickel, 8, 10)
      b.tube([1.69 * s, 4.068, z], [1.719 * s, 4.18, z], 0.556, 0.55, black, 0, 10)
    }
    mast(b, s * 1.532, 2.92, -0.473, 2.911, 2, s, red, 0.682)
    for (let a of [-1, 1])
      bar(b, [s * 1.579, 1.511, 3.767], [s * 1.547, 4.993, 0.955 + a * 0.281], 0.075, steel)
  }
  // A stepped wall of cone cabinets facing the chase.
  b.box(0, 4.21, -1.017, 3.5, 3.69, 1.172, black)
  for (let j = 0; j < 4; j++) {
    const count = [6, 6, 6, 4][j]
    for (let i = 0; i < count; i++)
      speaker(b, (i - (count - 1) * 0.5) * 0.635, 2.933 + j * 0.685, -1.872, 0.303, (i + j) % 2)
  }
  for (let j = 0; j < 2; j++)
    for (let i = 0; i < 5; i++) speaker(b, (i - 2) * 0.544, 5.598 + 0.53 * j, -1.863, 0.246, 1)
  for (let s of signs) {
    for (let j = 0; j < 3; j++) speaker(b, s * 1.635, 4.393 + j * 0.75, -1.894, 0.364, j === 1)
    bar(b, [s * 1.876, 2.53, -1.581], [s * 1.869, 5.913, -1.57], 0.087, salt)
    bar(b, [s * 0.79, 6.022, -1.154], [s * 1.797, 6.743, -1.359], 0.092, nickel)
    bar(b, [s * 1.891, 2.866, -1.668], [s * 1.532, 5.672, 0.462], 0.068, iron)
    bar(b, [s * 1.408, 2.198, -2.79], [s * 0.938, 6.92, -1.49], 0.031, salt)
    bar(b, [s * 0.763, 1.457, 3.818], [s * 0.763, 5.134, -0.196], 0.041, salt)
    for (let j = 0; j < 3; j++) {
      const x = (j + 0.481) * 0.741 * s,
        y = 7.103 - 0.292 * j
      b.tube([x * 0.55, y - 0.23, -1.068], [x, y, -2.152], 0.104, 0.348, brass, 8, 9)
      b.tube([x, y, -2.153], [x, y, -2.175], 0.316, 0.294, black, 0, 9)
    }
    for (let j = 0; j < 2; j++) speaker(b, s * 0.964, 2.163 + 0.644 * j, 3.868, 0.315, j % 2)
    b.box(s * 1.23, 2.09, 3.666, 0.814, 1.76, 0.345, iron)
    stack(b, s * 0.601, 1.416, 2.629, 3.701, 0.176)
    lamp(b, s * 1.133, 1.362, 4.003, 0.144, 1)
  }
  bar(b, [0, 5.172, -1.1], [0, 7.866, -1.1], 0.061, salt)
  bar(b, [-0.769, 7.59, -1.083], [0.769, 7.59, -1.083], 0.071, salt)
  for (let j = 0; j < 3; j++) {
    let x = (j - 1) * 0.957
    bar(b, [x, 2.119, 3.746], [x, 2.261, 4.328], 0.479, nickel, 8, 11)
    // Rolled seams on the repurposed resonators behind the drummers.
    for (let n = 0; n < 4; n++) {
      const z = 3.8 + n * 0.16,
        y = 2.13 + 0.04 * n
      bar(b, [x, y, z], [x, y + 0.015, z + 0.046], 0.51, n === 3 ? brass : steel, 8, 11)
    }
  }
  f.seat = [0, 2.886, -2.982]
  f.jet = [1.591, 4.271, -2.196]
  f.jetpair = true
}
// Cathedral keeps the travelling stage and adds two outboard organ towers.
// The open centre gives the suspended musician room to swing front to back.
function cathedral(b, f) {
  doof(b, f)
  f.mass = 4.05
  f.W = 2.15
  f.L = 5.28
  f.height = 8.72
  f.axes.push([4.754, 0.744, 0.71, 1.637])
  b.box(0, 1.24, 4.47, 3.93, 0.31, 1.61, steel, 3)
  grille(b, -4.718, 1.896, 2.19, 1.01, 19, brass)
  skull(b, 0, 1.9, -4.86, 0.447)
  for (const s of signs) {
    const x = 2.07 * s
    bar(b, [x, 1.25, 4.77], [x, 1.22, -3.24], 0.148, steel)
    bar(b, [x, 1.22, -3.24], [s * 1.31, 1.67, -4.7], 0.121, brass)
    for (const z of [-1.67, 0.75]) {
      bar(b, [x, 1.23, z], [x, 8.42, z], 0.121, salt)
      bar(b, [s * 1.68, 1.21, z + 2.54], [x, 7.13, z], 0.088, steel)
    }
    b.box(x, 5.78, -0.652, 1.02, 5.43, 1.71, coal, 3)
    for (let i = 0; i < 6; i++) {
      const y = 3.57 + i * 0.89
      speaker(b, x, y, -1.562, 0.434, i % 2)
      bar(b, [x, y, 0.198], [x, y, 0.337], 0.433, brass, 8, 12)
      b.tube([x, y, 0.339], [x, y, 0.389], 0.396, 0.29, black, 0, 12)
      bar(b, [x, y, 0.39], [x, y, 0.471], 0.143, nickel)
      bar(b, [x + s * 0.488, y - 0.424, -1.572], [x + s * 0.488, y + 0.411, 0.258], 0.053, salt)
    }
    for (let i = 0; i < 4; i++) {
      const z = 1.148 + 0.743 * i,
        y = 7.717 - i * 0.651
      bar(b, [x, 1.233, z], [x, y, z], 0.27, i % 2 ? rust : steel, 3, 10)
      for (const h of [2.81, y - 0.43, y - 0.18]) bar(b, [x, h, z], [x, h + 0.109, z], 0.315, brass, 8, 10)
      b.tube([x, y, z], [x + s * 0.47, y + 0.543, z + 0.33], 0.266, 0.476, salt, 8, 10)
      bar(b, [x + s * 0.47, y + 0.543, z + 0.33], [x + s * 0.481, y + 0.552, z + 0.337], 0.41, black)
    }
    for (let i = 0; i < 3; i++) {
      const y = 8.18 + 0.43 * i
      b.tube([s * 1.92, 7.771, -0.72], [s * (2.73 - 0.384 * i), y, -2.042], 0.123, 0.392, brass, 8, 10)
      bar(b, [s * (2.73 - 0.384 * i), y, -2.043], [s * (2.73 - 0.384 * i), y, -2.096], 0.337, coal)
    }
    mast(b, x, 6.81, 0.51, 2.8, 3.74, s, red, 0.75)
    lamp(b, s * 1.712, 1.34, 5.31, 0.179, 1)
    for (let i = 0; i < 3; i++) lamp(b, s * (1.19 + 0.244 * i), 1.997, -4.67, 0.13)
  }
  f.jet = [2.16, 5.13, -1.97]
}
export function truck(id, b, f) {
  if (id === 'jaw' || id === 'bristle') salvage(id, b, f, platform)
  else if (id === 'doof') doof(b, f)
  else if (id === 'cathedral') cathedral(b, f)
  else prime(id, b, f)
}

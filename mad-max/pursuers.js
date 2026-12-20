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
const iron = 0x493f3a
function stem(b, z, h, s) {
  bar(b, [s * 0.741, h, z], [s * 0.938, h + 1.282, z + 0.621], 0.014, salt)
}
function double(b, f, royal) {
  const c = royal ? 0x285560 : 0x52767e
  f.L = 3.556
  f.W = 1.629
  f.height = 4.27
  f.mass = 2.497
  f.spike = 0.492
  f.axes = [
    [-2.62, 0.673, 0.59, 1.145],
    [1.884, 1.36, 0.948, 1.138],
  ]
  for (let j = 0; j < 2; j++) {
    // Long, tapered quarter panels and paired tail-fins, offset on a raked frame.
    const z = j * 0.469,
      y = 1.871 + j * 1.011,
      w = 1.154 - 0.083 * j
    panel(
      b,
      [
        [z - 2.263, w * 0.749, y - 0.73, y - 0.213],
        [z - 2.03, w * 0.994, y - 0.64, y - 0.046],
        [z - 0.53, w, y - 0.433, y + 0.324],
        [z + 1.631, w * 0.963, y - 0.057, y + 0.77],
        [z + 2.52, w * 0.868, y + 0.333, y + 0.917],
      ],
      c,
    )
    glasshouse(b, z - 0.883, z + 1.244, y + 0.422, w * 0.896, 0.851, 0x617983, 0.58, 0.57)
    for (let s of signs) {
      const x = s * w
      const a = [x, y + 0.544, z + 0.875],
        d = [x * 0.921, y + 1.469, z + 2.777],
        p = [x * 0.95, y + 0.665, z + 2.59]
      b.tri(a, d, p, tone(c, 1.296), 3)
      bar(b, a, d, 0.058, chrome)
      bar(b, [x, y - 0.049, z - 2.011], [x * 0.945, y + 0.826, z + 2.66], 0.047, salt)
      bar(b, [x, y - 0.403, z - 1.961], [x * 0.929, y + 0.397, z + 2.492], 0.079, salt)
      for (let a of [0, 1]) lamp(b, x * 0.932, y + 1.056 + a * 0.172, z + 2.58, 0.088, 1)
      lamp(b, 0.884 * x, y - 0.347, z - 2.263, 0.14)
    }
    b.box(0, y + 0.551, z + 2.564, 1.961, 0.117, 0.11, chrome, 8)
  }
  for (let s of signs) {
    bar(b, [s * 0.815, 1.031, -3.349], [s * 1.096, 2.733, 2.207], 0.129, steel)
    for (let j = 0; j < 4; j++)
      bar(b, [s * 0.71, 1.029, -2.806 + j * 0.934], [s * 1.07, 2, -1.873 + j * 0.919], 0.08, chrome)
    for (let i = 0; i < 2; i++) {
      bar(b, [s * 0.82, 1.43, -2.522 + i * 0.663], [s * 1.296, 1.981, -1.432 + i * 0.665], 0.137, nickel)
      bar(b, [s * 1.296, 1.981, -1.432 + i * 0.665], [s * 1.476, 2.236, -1.315 + i * 0.66], 0.128, chrome)
    }
    mast(b, 0.932 * s, 3.579, 2.703, 0.936, 3.184, s, s === 1 ? red : black, 0.482)
  }
  motor(b, -2.78, 1.296, 1.123)
  grille(b, -3.476, 1.067, 1.612, 0.593, 17, salt)
  plow(b, 1.321, 3.539, 0.39, 1)
  f.seat = [0, 4.108, 0.611]
  if (royal) {
    f.mass = 2.94
    f.W = 1.796
    f.spike = 0.634
    f.axes[1] = [1.884, 1.46, 1.077, 1.245]
    // A high polished spine with two ranks of fluted cylinders sweeping back like fins.
    for (const s of signs) {
      bar(b, [s * 1.07, 2.23, -1.76], [s * 1.02, 3.77, 2.82], 0.101, brass, 8)
      for (let j = 0; j < 6; j++) {
        const z = -1.92 + j * 0.407,
          y = 1.58 + j * 0.168
        const point = (u) => [
          s * (1.095 + u * (0.67 + 0.086 * sin(j))),
          y + u * (1.17 + j * 0.074),
          z + u * 0.484,
        ]
        bar(b, point(0), point(1), 0.154, j % 2 ? chrome : steel, 8, 9)
        for (const u of [0.33, 0.81, 0.96])
          bar(b, point(u), point(u + 0.046), 0.174, u === 0.81 ? brass : salt, 8, 9)
        bar(b, point(1.004), point(1.018), 0.127, coal, 0, 9)
      }
      for (let j = 0; j < 6; j++) {
        const z = 0.73 + j * 0.428,
          y = 3.23 + j * 0.154
        bar(b, [s * 0.99, y, z], [s * 1.15, y + 0.14, z + 0.08], 0.127, steel)
        tip(
          b,
          [s * 1.15, y + 0.136, z + 0.08],
          [s * (1.54 + 0.117 * sin(j)), y + 0.654 + 0.08 * j, z + 0.58],
          0.128,
          salt,
        )
      }
      for (let j = 0; j < 4; j++) {
        const x = s * (0.25 + j * 0.29)
        tip(b, [x, 1.26, -3.26], [x * 1.28, 1.75 + 0.11 * j, -3.9], 0.12, chrome)
      }
      bar(b, [s * 0.57, 1.49, 2.65], [s * 0.64, 3.24, 3.15], 0.146, brass)
      bar(b, [s * 0.57, 1.49, 2.65], [-s * 0.64, 3.24, 3.15], 0.073, chrome)
      mast(b, s * 0.57, 3.73, 2.37, 1.21, 3.87, s, s > 0 ? coal : red, 0.32)
    }
    for (let i = 0; i < 3; i++) {
      const y = 2.23 + i * 0.469
      bar(b, [-0.829, y, 3.08], [0.829, y, 3.08], 0.19, steel, 8, 10)
      for (let s of signs) bar(b, [s * 0.52, y, 3.08], [s * 0.61, y, 3.08], 0.208, salt)
    }
    for (const s of signs) {
      // Swept banks above the tyres, so both rows read from behind.
      for (let i = 0; i < 3; i++) {
        const x = s * (1.23 + 0.26 * i),
          z = 1.89 - 0.424 * i,
          y = 3.99 + 0.33 * i
        bar(b, [s * 1.01, 2.57, z - 0.46], [x, 3.21, z], 0.152, brass, 8, 9)
        bar(b, [x, 3.21, z], [x, y, z + 0.294], 0.144, steel, 8, 10)
        bar(b, [x, y - 0.12, z + 0.26], [x, y, z + 0.294], 0.167, chrome, 8, 9)
        bar(b, [x, y, z + 0.294], [x, y + 0.044, z + 0.31], 0.125, coal)
        tip(b, [x, 3.54, z + 0.13], [x + s * 0.2, 3.67, z + 0.8], 0.085, salt)
      }
    }
    skull(b, 0, 2.86, 3.29, 0.386, 1)
    skull(b, 0, 1.13, -3.625, 0.321)
    motor(b, -1.93, 1.94, 0.826, 3, true)
  }
}
const nickel = 0xa19683
function rocker(b, f) {
  f.L = 2.717
  f.W = 1.215
  f.mass = 1.387
  f.height = 2.93
  f.spike = 0.557
  f.axes = [
    [-1.796, 0.571, 0.447, 1.039],
    [1.481, 0.614, 0.452, 1.064],
  ]
  const c = 0x876243
  panel(
    b,
    [
      [-2.21, 0.437, 0.412, 1.402],
      [-1.766, 0.564, 0.619, 1.613],
      [-0.782, 0.829, 0.444, 1.622],
      [0.468, 0.976, 0.422, 1.511],
      [1.88, 0.867, 0.498, 1.332],
      [2.13, 0.724, 0.573, 1.184],
    ],
    c,
  )
  glasshouse(b, -0.81, 1.632, 1.392, 0.881, 0.783, iron, 0.457, 0.567, true)
  grille(b, -2.317, 1.033, 0.779, 1.067, 9, nickel)
  for (let s of signs) {
    lamp(b, s * 0.746, 1.118, -2.096, 0.181)
    lamp(b, s * 0.642, 0.874, 2.114, 0.131, 1)
    bar(b, [s * 0.942, 0.523, -1.037], [s * 0.928, 0.453, 1.659], 0.121, iron)
    for (let i = 0; i < 5; i++)
      bar(
        b,
        [s * (0.489 + i * 0.032), 0.89, -1.928 + i * 0.198],
        [s * (0.601 + i * 0.038), 1.495, -1.801 + i * 0.201],
        0.026,
        coal,
      )
  }
  // Multiple ranks with deterministic lean and broken lengths. The cockpit
  // and the narrow radiator stay clear in profile.
  const r = rng(461)
  for (let i = 0; i < 132; i++) {
    const u = r(),
      s = i % 2 ? 1 : -1,
      z = -1.753 + r() * 3.618
    const upper = z > -0.642 && z < 1.446
    const high = u < 0.438
    const w = upper ? 0.878 : z < 0 ? 0.57 : 0.773
    const x = s * w * (high ? 0.93 * r() : 0.923)
    const y = high ? (upper ? 2.124 : 1.43) : 1.026 + r() * (upper ? 0.907 : 0.443)
    const h = (0.34 + r() * 0.807) * (high ? 1 : 0.723)
    const f = z < -0.58 ? -0.725 : z > 0.74 ? 0.858 : 0.321
    tip(
      b,
      [x, y, z],
      [x + s * (0.28 + r() * 0.73) * (high ? 0.54 : 0.951), y + h, z + f * (r() + 0.22)],
      0.043 + r() * 0.067,
      [salt, iron, nickel, coal, 0x794c2d][i % 5],
    )
  }
  for (let i = 0; i < 11; i++)
    tip(b, [(i - 5) * 0.129, 0.584, -2.184], [(i - 5) * 0.271, 0.285, -2.86], 0.117, nickel)
  f.seat = [0, 2.267, 0.147]
}
function treads(b, f) {
  f.axes = []
  f.track = true
  f.L = 2.819
  f.W = 1.28
  f.mass = 2.181
  f.height = 2.534
  // Continuous track shoes wrap a raised idler at both ends.
  for (let s of signs) {
    let x = s * 1.002
    for (let j = -3; j <= 3; j++) {
      const z = j * 0.571
      bar(b, [x - 0.206 * s, 0.321, z], [x + 0.184 * s, 0.321, z], 0.269, coal, 0, 11)
      bar(b, [x + 0.181 * s, 0.321, z], [x + 0.211 * s, 0.321, z], 0.211, nickel, 8, 9)
      bar(b, [x + 0.209 * s, 0.321, z], [x + 0.234 * s, 0.321, z], 0.13, coal, 0, 9)
      bar(b, [x + 0.229 * s, 0.321, z], [x + 0.251 * s, 0.321, z], 0.054, salt)
      bar(b, [x, 0.629, z - 0.383], [x, 0.324, z], 0.053, steel)
    }
    for (let j of signs) {
      bar(b, [x - 0.211 * s, 0.933, j * 2.122], [x + 0.214 * s, 0.933, j * 2.122], 0.373, black, 0, 13)
      bar(b, [x + 0.214 * s, 0.933, j * 2.122], [x + 0.229 * s, 0.933, j * 2.122], 0.277, nickel, 3, 10)
      bar(b, [x + 0.228 * s, 0.933, j * 2.122], [x + 0.243 * s, 0.933, j * 2.122], 0.155, iron, 3, 10)
    }
    bar(b, [x, 0.792, -2.17], [x, 0.792, 2.17], 0.117, steel)
    for (let i = -3; i < 4; i++)
      bar(b, [x + 0.128 * s, 0.641, i * 0.561], [x + 0.15 * s, 1.276, (i + 0.57) * 0.561], 0.062, nickel)
  }
}
function fastback(id, b, f) {
  const police = id === 'razor',
    peace = id === 'peace',
    prince = id === 'prince',
    bug = id === 'bug',
    light = id === 'fire4',
    claw = id === 'claw',
    buick = id === 'buick',
    plough = id === 'plough',
    inter = id === 'pursuit'
  const c = {
    peace: 0xb6955e,
    pursuit: 0x343336,
    razor: 0xbcc2c1,
    prince: 0xa04b27,
    bug: 0xbca883,
    fire4: 0x877e6a,
    claw: 0x46534f,
    buick: 0x695849,
    plough: 0x708284,
  }[id]
  const y = peace ? 1.92 : plough ? 1.575 : police ? 1.292 : bug ? 0.894 : buick ? 1.332 : 1.119
  const w = peace ? 1.144 : buick ? 1.088 : 1.014,
    L = peace ? 2.682 : bug ? 2.18 : buick ? 2.776 : 2.564
  f.W = w + 0.123
  f.L = L
  f.spike = police ? 0.633 : claw ? 0.694 : 0.388
  f.height = y + 0.791
  const R = plough ? 0.722 : police ? 0.585 : bug ? 0.411 : 0.477
  f.axes = [
    [-L * 0.654, R * 0.899, R * 0.682, w - 0.041],
    [L * 0.634, buick ? 0.667 : R, R * (buick ? 1.182 : 0.922), w + 0.013],
  ]
  if (peace) treads(b, f)
  panel(
    b,
    [
      [-L, w * 0.803, y - 0.543, y - 0.185],
      [-L + 0.185, w * 0.99, y - 0.632, y - 0.048],
      [-L * 0.66, w, y - 0.716, y + 0.031],
      [-0.927, w * 0.981, y - 0.722, y + 0.063],
      [0.329, w * 0.956, y - 0.679, y + 0.018],
      [1.418, w, y - 0.693, y + 0.099],
      [L - 0.157, w, y - 0.668, y + 0.028],
      [L, w * 0.891, y - 0.59, y - 0.059],
    ],
    c,
  )
  const roof = glasshouse(
    b,
    bug ? -0.871 : -1.091,
    plough ? 2.329 : light ? 0.768 : 1.863,
    y + 0.017,
    w * 0.944,
    plough ? 0.808 : bug ? 0.512 : 0.692,
    c,
    plough ? 0.296 : 0.638,
    plough ? 0.168 : light ? 0.137 : 0.994,
    police || inter || claw,
  )
  f.seat = [0, roof, 0.193]
  b.box(0, y - 0.302, -L - 0.041, w * 1.747, 0.246, 0.066, black)
  b.box(0, y - 0.215, L + 0.021, w * 1.78, 0.258, 0.083, coal)
  if (inter || police) {
    b.box(0, y + 0.157, L - 0.091, w * 2.05, 0.075, 0.389, iron, 3)
    for (let s of signs) b.box(s * 0.652, y + 0.068, L - 0.125, 0.087, 0.168, 0.152, coal)
    for (let j = 0; j < 6; j++)
      bar(
        b,
        [-0.791, y + 0.128 + 0.084 * j, 1.816 - j * 0.116],
        [0.791, y + 0.128 + 0.084 * j, 1.816 - j * 0.116],
        0.058,
        coal,
        3,
      )
  }
  for (let s of signs) {
    const x = w * s
    b.box(x * 0.673, y - 0.247, L + 0.076, 0.434, 0.122, 0.062, red, 29)
    bar(b, [x * 0.99, y - 0.333, -1.101], [x * 0.991, y - 0.322, 1.185], 0.028, nickel)
    b.box(x * 0.97, y - 0.557, 0, 0.13, 0.119, 1.994, iron)
    bar(b, [x * 0.971, y - 0.071, -1.054], [x * 0.968, y - 0.546, -1.074], 0.019, black)
    for (let j = 0; j < 2; j++) lamp(b, (0.5 + j * 0.199) * x, y - 0.291, -L - 0.03, 0.104)
    for (let j of signs) {
      const z = L * 0.632 * j
      bar(b, [x * 0.981, y - 0.084, z - 0.403], [x * 1.087, y - 0.037, z + 0.223], 0.062, nickel)
    }
    if (!peace)
      for (let i = 0; i < 4; i++) {
        bar(
          b,
          [x * 0.816, y - 0.575, -0.841 + i * 0.213],
          [x * 1.085, y - 0.666, -0.448 + i * 0.213],
          0.061,
          chrome,
        )
        bar(
          b,
          [x * 1.085, y - 0.666, -0.455 + i * 0.213],
          [x * 1.175, y - 0.6, -0.24 + i * 0.213],
          0.062,
          nickel,
        )
      }
    if (claw || police || inter)
      for (let j = 0; j < 3; j++) {
        tip(
          b,
          [s * (0.312 + j * 0.273), y - 0.488, -L],
          [s * (0.404 + j * 0.301), 0.16, -L - 0.596],
          0.112,
          nickel,
        )
      }
    if (prince || light || claw) stack(b, x * 0.968, y - 0.34, 1.097, 1.588, 0.089)
    if (buick || plough) stem(b, 1.876, y + 0.201, s)
  }
  if (!peace && !bug) motor(b, -1.756, y + 0.039, police ? 1.083 : inter ? 0.865 : 0.657)
  if (police || inter) for (let j = -1; j <= 1; j++) skull(b, j * 0.383, y - 0.272, -L - 0.147, 0.167)
  if (peace) {
    b.tube([0, roof - 0.061, 0.248], [0, roof + 0.137, 0.248], 0.693, 0.639, coal, 8, 12)
    for (let s of signs) stack(b, s * 0.803, y, 0.851, 0.688, 0.071, 0.107)
    mast(b, -0.741, y, 1.505, 1.228, 1.399, -1, coal)
    f.seat[1] += 0.123
  }
  if (buick) {
    bar(b, [0, roof, 0.021], [0, roof + 0.292, 0.021], 0.727, iron, 3, 11)
    f.seat[1] += 0.27
  }
  if (light || claw || prince) {
    for (let s of signs)
      for (let i = 0; i < 5; i++) {
        let z = 0.87 + 0.257 * i
        bar(b, [s * 0.79, y, z], [s * 0.743, y + 0.318, z + 0.072], 0.046, bone)
      }
    if (light || prince) f.jet = [0.709, y + 0.319, -1.693]
  }
  if (plough) {
    plow(b, 1.447, L + 0.19, 0.827, 1)
    f.mass = 1.353
  }
}
function rod(id, b, f) {
  const nux = id === 'nux',
    giant = id === 'big',
    elvis = id === 'elvis',
    frank = id === 'frank',
    pole = id === 'pole',
    med = id === 'med',
    bones = id === 'bones',
    dodge = id === 'dodge'
  const c = {
    nux: 0xb0a594,
    big: 0x603e25,
    elvis: 0x784836,
    frank: 0x82573d,
    pole: 0x826045,
    med: 0x985131,
    bones: 0xd0b781,
    dodge: 0x62463b,
  }[id]
  const y = giant ? 2.592 : elvis ? 1.172 : frank ? 1.042 : pole ? 1.504 : 1.326
  const w = giant ? 1.113 : med ? 1.035 : 0.884,
    L = giant ? 2.923 : elvis ? 3.226 : 2.413
  const front = giant ? 1.121 : nux ? 0.411 : elvis ? 0.395 : 0.532,
    r = giant ? 1.121 : nux ? 0.718 : elvis ? 0.754 : 0.636
  f.axes = [
    [-L * 0.762, front, front * 0.66, giant ? 1.247 : w + 0.064],
    [L * 0.584, r, r * 0.773, giant ? 1.247 : w + 0.137],
  ]
  f.W = giant ? 1.673 : w + 0.32
  f.L = L
  f.spike = giant ? 0.513 : nux ? 0.37 : 0.348
  f.mass = giant ? 2.319 : 1.011
  const z = elvis ? 0.611 : 0
  b.box(0, y - 0.781, 0.048, 1.17, 0.237, L * 1.86, iron)
  panel(
    b,
    [
      [z - 0.836, w * 0.743, y - 0.571, y],
      [z - 0.501, w, y - 0.751, y + 0.27],
      [z + 1.026, w, y - 0.731, y + 0.23],
      [z + 1.501, w * 0.862, y - 0.683, y + 0.044],
      [L - 0.081, w * 0.718, y - 0.637, y - 0.101],
    ],
    c,
  )
  const top = glasshouse(
    b,
    z - 0.679,
    z + (frank ? 0.632 : 1.256),
    y + 0.187,
    w * 0.955,
    frank ? 0.32 : giant ? 0.936 : 0.752,
    c,
    0.183,
    0.281,
    giant || bones,
  )
  f.height = top
  f.seat = [0, top, z + 0.411]
  grille(b, -L + 0.077, y - 0.243, w * 1.147, 1.196, 13, nickel)
  panel(
    b,
    [
      [-L + 0.123, 0.541, y - 0.544, y + 0.036],
      [z - 0.753, 0.687, y - 0.553, y + 0.116],
    ],
    iron,
  )
  motor(b, elvis ? -2.235 : -1.492, y + 0.06, elvis ? 0.846 : 1, frank ? 4 : 3, nux || giant)
  if (elvis) motor(b, -1.064, y + 0.071, 1.037, 3, false)
  if (giant) {
    for (let s of signs) {
      for (let k of signs) {
        bar(b, [1.209 * s, 1.121, k * 1.823], [s * 0.914, 2.052, k * 1.458], 0.123, salt)
        bar(b, [1.204 * s, 1.103, k * 1.826], [s * 0.761, 2.145, 0.114], 0.098, red)
      }
      stack(b, s * 1.087, 1.854, 1.435, 2.437, 0.11)
      mast(b, s * 0.841, 2.483, 2.326, 2.185, 1.526, s, s > 0 ? red : coal, 0.51)
    }
    plow(b, 1.413, L - 0.057, 0.609)
  }
  for (let s of signs) {
    lamp(b, s * w * 0.793, y - 0.073, -L + 0.107, 0.156)
    lamp(b, s * w * 0.685, y - 0.304, L - 0.09, 0.099, 1)
    for (let j = 0; j < (elvis ? 8 : 4); j++) {
      const x = s * (0.456 + 0.129 * j),
        q = z - 1.138 - j * 0.156
      bar(b, [s * 0.512, y - 0.041, q], [s * 0.926, y - 0.302, q - 0.1], 0.059, salt)
      const end = [
        s * (nux ? 1.391 : 1.153) + s * j * 0.041,
        y + (nux ? 0.816 : elvis ? 0.371 : 0.488) + 0.089 * j,
        q + 0.596,
      ]
      if (!giant && (j === 0 || j === (elvis ? 7 : 3)))
        (b.ports ??= []).push({ p: end, pitch: 0.76, cant: 0.38, r: 0.069 })
      bar(b, [s * 0.912, y - 0.311, q - 0.122], end, 0.069, nux || elvis ? salt : steel)
      bar(b, end, [end[0] + s * 0.008, end[1] + 0.023, end[2] + 0.012], 0.053, black, 0)
    }
    for (let j = 0; j < (nux ? 3 : 1); j++) stem(b, 1.427 + 0.264 * j, y + 0.385, s)
    if (nux || dodge || bones)
      for (let j = 0; j < 7; j++) {
        const p = (a) => [s * 1.021, 0.705 + 0.791 * sin(a), L * 0.585 + 0.832 * cos(a)]
        bar(b, p(j * 0.43), p((j + 1) * 0.43), 0.063, c, 3)
      }
  }
  if (med)
    for (let s of signs)
      for (let j = 0; j < 3; j++)
        bar(b, [s * 0.472, 1.361 + j * 0.23, 1.832], [s * 0.471, 1.568 + j * 0.23, 1.832], 0.459, tire, 0, 12)
  if (bones) for (let j = -4; j < 5; j++) skull(b, j * 0.221, y + 0.316, -0.641, 0.122)
  skull(b, 0, y - 0.012, -L - 0.108, 0.218)
  if (pole) f.pole = true
}
function beetle(b, f) {
  f.L = 2.154
  f.W = 1.03
  f.mass = 0.897
  f.axes = [
    [-1.387, 0.433, 0.335, 0.917],
    [1.298, 0.612, 0.388, 0.919],
  ]
  panel(
    b,
    [
      [-2.043, 0.466, 0.344, 0.969],
      [-1.462, 0.792, 0.374, 1.332],
      [0, 0.911, 0.297, 1.428],
      [1.423, 0.841, 0.321, 1.319],
      [2.111, 0.531, 0.499, 1.089],
    ],
    0x8b6c48,
  )
  let y = glasshouse(b, -1.047, 1.536, 1.392, 0.871, 0.606, iron, 0.421, 0.626)
  f.height = y
  f.seat = [0, y, 0.234]
  for (let s of signs) {
    lamp(b, s * 0.752, 1.068, -1.902, 0.181)
    lamp(b, s * 0.585, 0.892, 1.972, 0.106, 1)
    for (let j = 0; j < 3; j++) stack(b, 0.752 * s, 0.731, 1.304 + j * 0.239, 1.707 - j * 0.225, 0.083)
    for (let j of signs)
      bar(b, [s * 0.858, 1.041, j * 1.73], [s * 0.902, 1.282, j * 1.284], 0.162, steel, 3, 7)
  }
  f.jet = [0.588, 1.625, -1.127]
  f.jetpair = true
}
export function small(id, b, f) {
  if (id === 'giga' || id === 'royal') double(b, f, id === 'royal')
  else if (id === 'rock') rocker(b, f)
  else if (id === 'fdk') beetle(b, f)
  else if (['nux', 'big', 'elvis', 'pole', 'dodge', 'med', 'frank', 'bones'].includes(id)) rod(id, b, f)
  else fastback(id, b, f)
  chassis(b, f.axes)
}

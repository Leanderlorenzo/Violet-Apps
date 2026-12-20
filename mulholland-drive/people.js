import { T, Build, mesh, group, PI, TAU, sin, cos, min, max, clamp, mix, abs, sqrt, tone } from './core.js'

// Rings specify height, width to the seam, front, back, light and center offset.
// Face the negative Z axis. Colors are shaded over the vertices of the actual cloth.
const cloth = 17,
  skin = 18,
  hair = 19,
  shoe = 20
function loft(b, rows, c, k = cloth, n = 10, detail = null) {
  let prev
  for (let j = 0; j < rows.length; j++) {
    let [y, w, front, back, f = 1, x = 0] = rows[j],
      p = []
    for (let i = 0; i < n; i++) {
      let a = (i * TAU) / n,
        u = sin(a),
        v = cos(a)
      let point = [x + w * u, y, (back + front) * 0.5 - (back - front) * 0.5 * v]
      let light = (1 - 0.164 * abs(u) ** 2 + 0.061 * sin(a * 3 + 0.5)) * f
      if (detail) light *= detail(point, i, j, u, v) ?? 1
      p.push([...point, light])
    }
    if (prev)
      for (let i = 0; i < n; i++) {
        let l = (i + 1) % n,
          h = b.a.length / 9
        for (let q of [prev[i], prev[l], p[l], p[i]]) b.pt(q, c, k, q[0], q[1], q[3])
        if ((j + i) % 2) b.ii.push(h, h + 1, h + 3, h + 1, h + 2, h + 3)
        else b.ii.push(h, h + 1, h + 2, h, h + 2, h + 3)
      }
    if (j === 0 || j === rows.length - 1)
      for (let i = 1; i < n - 1; i++) b.tri(p[0], p[i], p[i + 1], tone(c, f * 0.91), k)
    prev = p
  }
}
const faces = [0xd2a587, 0xa36f53, 0xbc8964, 0xe4b9a1, 0x80513c, 0xc79674, 0x976042]
const hairColors = [0x382a24, 0x62483b, 0x271f1b, 0xac9c88, 0x4b3326, 0xb09467, 0x2b211c, 0x473229]
const collars = [0xb1afa2, 0x8e999b, 0xaaaa9f, 0x969387, 0xd0c9be]
// Cut, coat, trousers, skin, hair, build, height, case, haircut
const clothes = [
  ['suit', 0x344045, 0x353739, 0, 0, 1.0, 1.03, 1, 0],
  ['hood', 0x827e70, 0x575750, 1, 1, 1.05, 1, 0, 2],
  ['coat', 0x4f4944, 0x373332, 3, 3, 1.07, 1.02, 0, 1],
  ['shirt', 0xb6b7af, 0x28282b, 4, 0, 0.95, 1.014, 0, 2],
  ['jacket', 0x3d484b, 0x48515b, 2, 2, 0.97, 1.04, 0, 3],
  ['suit', 0x343332, 0x303032, 6, 2, 1.05, 1.01, 1, 0],
  ['blazer', 0x634443, 0x312e2d, 3, 4, 0.88, 0.972, 0, 4],
  ['suit', 0x303738, 0x3b4044, 3, 5, 1.01, 1.045, 0, 0],
  ['hood', 0x55585a, 0x48484a, 0, 1, 1.13, 1, 0, 3],
  ['shirt', 0x69564d, 0x393b3c, 2, 0, 0.99, 1, 0, 1],
  ['jacket', 0x48483c, 0x333233, 6, 2, 1.09, 1.016, 0, 2],
  ['coat', 0x575348, 0x3a3633, 2, 4, 0.87, 0.975, 0, 5],
  ['suit', 0x373939, 0x383b3c, 1, 0, 1.04, 1.01, 1, 3],
  ['blazer', 0x4b5351, 0x292829, 0, 5, 0.87, 0.98, 0, 4],
  ['jacket', 0x463c3b, 0x51545a, 4, 0, 1.065, 1.02, 0, 2],
  ['coat', 0x37383b, 0x393941, 3, 6, 0.966, 1.055, 0, 0],
  ['suit', 0x42464c, 0x353537, 5, 1, 1.04, 1.033, 0, 1],
  ['hood', 0x9a9589, 0x424039, 4, 2, 1.035, 0.993, 0, 2],
  ['police', 0x2d343d, 0x252930, 2, 0, 1.03, 1.035, 0, 0],
  ['clerk', 0x353d3c, 0x403c36, 0, 2, 1.021, 1.001, 0, 3],
]
function portrait(b, face, hc, cut, woman = false, uniform = false) {
  let w = woman ? 0.937 : 1
  loft(
    b,
    [
      [-0.104, 0.036 * w, -0.088, -0.027, 0.6],
      [-0.085, (woman ? 0.052 : 0.063) * w, -0.106, 0.039, 0.88],
      [-0.05, 0.077 * w, -0.104, 0.079, 0.93],
      [-0.015, 0.087 * w, -0.106, 0.092, 1.02],
      [0.012, 0.086 * w, -0.098, 0.098, 0.81],
      [0.036, 0.088 * w, -0.106, 0.099, 1.04],
      [0.091, 0.083 * w, -0.082, 0.081, 1.053],
      [0.119, 0.052 * w, -0.044, 0.042, 0.99],
      [0.129, 0.013, -0.014, 0.016, 0.91],
    ],
    face,
    skin,
    12,
    (q, i, j, u, v) => {
      if (v > 0.38 && j === 3) q[2] -= 0.009 * abs(u)
      if (j === 2 && v > 0.4) q[2] += 0.006 * abs(u)
      if (j === 1 && v < 0.58) q[1] += 0.017
      if (j === 3 && v > 0.61) return 1.095
      if (j === 6 && v > 0.64) return 0.85
      return v < -0.5 ? 0.748 : 0.97 + 0.058 * u
    },
  )
  const shade = tone(face, 0.62),
    shadow = tone(face, 0.39),
    lip = woman ? 0x853e39 : tone(face, 0.61)
  for (let s of [-1, 1]) {
    b.tube(
      [s * 0.083 * w, -0.026, 0.007],
      [s * 0.087 * w, 0.016, -0.007],
      0.009,
      0.017,
      tone(face, 0.885),
      skin,
      5,
    )
    // Orbital planes step back from the bridge of the nose.
    let inner = [s * 0.012, 0.013, -0.103],
      peak = [s * 0.038, 0.024, -0.102],
      outer = [s * 0.061, 0.015, -0.089]
    b.tri(inner, peak, outer, tone(hc, 0.63), hair)
    b.tri(inner, peak, [s * 0.015, 0.024, -0.106], tone(hc, 0.76), hair)
    b.q(inner, outer, [s * 0.046, -0.004, -0.099], [s * 0.021, -0.002, -0.103], shade, skin)
    b.tri(
      [s * 0.015, 0.006, -0.105],
      [s * 0.052, 0.008, -0.097],
      [s * 0.034, -0.001, -0.105],
      tone(face, 1.22),
      skin,
    )
    b.tri([s * 0.015, 0.009, -0.107], [s * 0.052, 0.012, -0.099], [s * 0.036, 0.004, -0.106], shadow, skin)
    b.q(
      [s * 0.028, 0.008, -0.108],
      [s * 0.04, 0.009, -0.105],
      [s * 0.039, 0.001, -0.105],
      [s * 0.028, 0.001, -0.108],
      0x271d1a,
      skin,
    )
    b.tri(
      [s * 0.061, -0.005, -0.086],
      [s * 0.014, -0.013, -0.107],
      [s * 0.046, -0.025, -0.1],
      tone(face, 1.035),
      skin,
    )
    b.tri([s * 0.018, -0.029, -0.108], [s * 0.01, -0.035, -0.111], [0, -0.03, -0.116], shadow, skin)
    b.tri(
      [0, 0.026, -0.103],
      [s * 0.016, -0.027, -0.106],
      [0, -0.022, -0.134],
      tone(face, s < 0 ? 0.78 : 1.06),
      skin,
    )
    b.tri([0, -0.022, -0.134], [s * 0.016, -0.027, -0.106], [0, -0.034, -0.105], shade, skin)
    b.tri([0, -0.046, -0.108], [s * 0.031, -0.051, -0.101], [0, -0.053, -0.112], lip, skin)
    b.tri([0, -0.053, -0.112], [s * 0.028, -0.052, -0.101], [0, -0.061, -0.108], tone(lip, 1.31), skin)
    if (!woman && (cut === 1 || cut === 3)) {
      b.tri(
        [s * 0.075, -0.028, -0.033],
        [s * 0.025, -0.085, -0.095],
        [s * 0.067, -0.063, -0.04],
        tone(face, 0.59),
        skin,
      )
    }
  }
  if (uniform) {
    loft(
      b,
      [
        [0.032, 0.098, -0.109, 0.115, 0.62],
        [0.065, 0.102, -0.111, 0.12, 0.94],
        [0.103, 0.124, -0.128, 0.128, 1.24],
        [0.126, 0.112, -0.117, 0.123, 1.02],
      ],
      0x2c313b,
      cloth,
    )
    b.q(
      [-0.089, 0.059, -0.065],
      [0.089, 0.059, -0.065],
      [0.072, 0.032, -0.161],
      [-0.072, 0.032, -0.161],
      0x211d1d,
      shoe,
    )
    b.tube([0, 0.084, -0.117], [0, 0.084, -0.128], 0.017, 0.017, 0xb49c5e, 8, 6)
    return
  }
  let long = cut >= 4,
    recede = cut === 1,
    half = cut === 2,
    sw = cut === 3 || cut === 5 ? 1 : -1
  let thick = long ? 1.19 : half ? 0.97 : 1.04
  loft(
    b,
    [
      [-0.057, 0.087 * thick, -0.107, 0.101, 0.58],
      [0.016, 0.093 * thick, -0.114, 0.113, 0.95],
      [0.073, 0.093 * thick, -0.106, 0.11, 1.11],
      [0.109, 0.079 * thick, -0.088, 0.087, 1.23],
      [0.136, 0.048 * thick, -0.052, 0.055, 1.13],
      [0.14, 0.012, -0.011, 0.02, 1.08],
    ],
    hc,
    hair,
    12,
    (q, i, j, u, v) => {
      let line = 0.065 + 0.043 * (recede ? 1 : 0) + u * sw * 0.013 - 0.015 * cos(u * 6.5)
      let edge = mix(long ? -0.151 : -0.069, line, clamp((v + 0.107) * 2))
      if (j < 3) q[1] = max(q[1], mix(edge, 0.114, j * 0.3))
      if (j === 0 && v < 0 && long) q[2] += 0.034
      if (j >= 2) q[0] += sw * max(0, q[1] - 0.075) * 0.297
      if (recede && v > 0.45 && j < 3) q[1] += 0.009
      return 0.94 + sin(i * 3.63 + j * 0.4) * 0.107
    },
  )
  // A parting and locks that break the silhouette at the crown and temples.
  if (!half) {
    for (let side of [-1, 1]) {
      if (!long)
        b.tube(
          [side * 0.081, -0.013, -0.036],
          [side * 0.083, 0.069, -0.032],
          0.009,
          0.021,
          tone(hc, 0.78),
          hair,
          5,
        )
      for (let j = 0; j < (long ? 5 : 3); j++) {
        let a = 0.51 + 0.495 * j,
          z = -cos(a),
          x = side * sin(a)
        let start = [sw * 0.026 + x * 0.025, 0.136, -0.018 + z * 0.03]
        let mid = [x * (long ? 0.082 : 0.071) + sw * 0.007, 0.091 + 0.011 * sin(a), z * 0.081]
        let end = [
          x * (long ? 0.108 : 0.092),
          long ? 0.001 + 0.059 * cos(a) : 0.036 + 0.026 * cos(a),
          z * 0.104,
        ]
        if (recede && j < 2) continue
        b.tube(start, mid, 0.009, 0.015, tone(hc, 1.07 + 0.089 * cos(j * 3.4)), hair, 5)
        b.tube(mid, end, 0.014, 0.009, tone(hc, 0.943 + 0.12 * cos(j * 3.4)), hair, 5)
        if (long && j > 0) {
          let tip = [
            end[0] + side * 0.009,
            -0.117 - (cut === 5 ? 0.084 : 0.019) + 0.024 * cos(a * 5),
            end[2] + 0.052,
          ]
          b.tube(end, tip, 0.018, 0.004, tone(hc, 0.84 + j * 0.059), hair, 5)
        }
      }
    }
  }
  if (long)
    for (let i = -4; i <= 4; i++) {
      let a = i * 0.409,
        x = sin(a),
        z = cos(a),
        d = 0.157 + 0.067 * (cut != 4) + 0.024 * cos(8 * a),
        wid = 0.05 - 0.015 * abs(x)
      loft(
        b,
        [
          [-d - 0.009, 0.012, z * 0.069 + 0.037, z * 0.069 + 0.086, 0.69, x * 0.107],
          [-d * 0.8, wid, z * 0.078 - 0.005, z * 0.079 + 0.075, 0.92, x * 0.105],
          [-0.056, wid, z * 0.083 - 0.05, z * 0.095 + 0.053, 1.08, x * 0.09],
          [0.063, wid * 0.778, z * 0.061 - 0.053, z * 0.071 + 0.038, 0.91, x * 0.078],
        ],
        tone(hc, 0.94 + 0.08 * cos(i * 7)),
        hair,
        6,
      )
    }
  if (!half && !recede) {
    b.tri(
      [sw * 0.088, 0.008, -0.035],
      [sw * 0.086, 0.086, -0.072],
      [sw * -0.039, 0.095, -0.097],
      tone(hc, 1.1),
      hair,
    )
    b.tri(
      [sw * 0.088, 0.008, -0.035],
      [sw * -0.039, 0.095, -0.097],
      [sw * 0.033, 0.051, -0.108],
      tone(hc, 0.98),
      hair,
    )
  }
}
export function passengerHead(i) {
  let h = new Build()
  portrait(h, i ? 0xc59278 : 0xe0b39a, i ? 0x40251c : 0xc29b64, i ? 5 : 4, true)
  // A few finer wavy locks catch the colored light above the backrest.
  const gold = i ? 0x623b2b : 0xd4ac7d
  for (let n = -5; n <= 5; n++) {
    const x = n * 0.021,
      a = n * 0.26,
      back = cos(a) * 0.096 + 0.033
    const tip = [x * 1.1 + 0.018 * sin(n * 4), -(i ? 0.26 : 0.19) - 0.036 * sin(n * 1.7), back + 0.071]
    const root = [0.83 * x, 0.053, back - 0.036],
      mid = [x, -0.072, back + 0.016],
      lower = [x * 1.1, -0.147, back + 0.035]
    const c = tone(gold, 0.917 + sin(n * 5.12) * 0.196)
    h.tube(root, mid, 0.012, 0.018, c, hair, 5)
    h.tube(mid, lower, 0.018, 0.012, c, hair, 5)
    h.tube(lower, tip, 0.013, 0.0025, c, hair, 5)
  }
  return h.geo()
}
function suitFront(b, c, under, tie, blazer) {
  for (let s of [-1, 1]) {
    let p = [s * 0.09, 0.502, -0.119],
      q = [s * 0.155, 0.434, -0.116],
      r = [s * 0.109, 0.416, -0.149],
      end = [s * 0.128, 0.392, -0.134],
      k = [s * 0.042, 0.284, -0.159]
    let shoulder = [0, 0.501, -0.123],
      breast = [0, 0.371, -0.159],
      tip = [0, 0.214, -0.15]
    b.q(shoulder, p, [s * 0.063, 0.373, -0.155], breast, under, cloth, 0.84, 1.08)
    b.q(breast, [s * 0.063, 0.373, -0.155], k, tip, under, cloth, 1.08, 0.91)
    b.tri([s * 0.011, 0.46, -0.16], p, [s * 0.044, 0.407, -0.161], tone(under, 1.26), cloth)
    b.tri(p, q, r, tone(c, 1.57), cloth)
    b.tri(p, r, k, tone(c, 1.26), cloth)
    b.tri(r, end, k, tone(c, 1.43), cloth)
    b.tri(end, [0, 0.17, -0.135], k, tone(c, 1.24), cloth)
    b.tube([s * 0.061, 0.073, -0.128], [s * 0.159, 0.077, -0.074], 0.008, 0.007, tone(c, 0.66), cloth, 4)
  }
  if (!blazer) {
    b.tri([-0.024, 0.475, -0.155], [0.024, 0.475, -0.155], [0, 0.428, -0.172], tie, cloth)
    b.q(
      [-0.011, 0.459, -0.163],
      [0.011, 0.459, -0.163],
      [0.021, 0.279, -0.174],
      [-0.021, 0.279, -0.174],
      tie,
      cloth,
    )
    b.tri([-0.021, 0.279, -0.174], [0.021, 0.279, -0.174], [0, 0.231, -0.159], tone(tie, 0.77), cloth)
  }
  b.tube([0, 0.165, -0.13], [0.012, -0.113, -0.136], 0.005, 0.006, tone(c, 0.51), cloth, 4)
  for (let i = 0; i < 3; i++)
    b.tube(
      [0.016, 0.151 - i * 0.065, -0.131],
      [0.016, 0.151 - i * 0.065, -0.143],
      0.009,
      0.009,
      tone(c, 0.53),
      shoe,
      6,
    )
}
function human(i) {
  let [cut, C, P, faceIndex, hairIndex, width, height, bag, hairStyle] = clothes[i]
  let face = faces[faceIndex],
    hairTone = hairColors[hairIndex]
  let blazer = cut === 'blazer',
    suit = cut === 'suit' || blazer,
    coat = cut === 'coat',
    hood = cut === 'hood',
    shirt = cut === 'shirt' || cut === 'police',
    cop = cut === 'police',
    female = blazer || hairStyle > 3,
    fabric = i === 9 ? 24 : i === 4 || i === 10 || i === 14 || cop ? 25 : cloth
  let b = new Build(),
    head = new Build(),
    hip = new Build(),
    hem = new Build(),
    under = collars[i % 5]
  let hemY = shirt ? 0.031 : coat ? -0.084 : suit ? -0.152 : -0.038
  let waist = female ? 0.146 : 0.172
  // Pelvis is separate from the jacket. The tail follows hip yaw on a slight delay.
  loft(
    hip,
    [
      [-0.129, 0.133, -0.083, 0.079, 0.7],
      [-0.077, 0.176, -0.11, 0.103, 0.8],
      [0.037, 0.17, -0.115, 0.122, 1],
      [0.091, 0.151, -0.11, 0.101, 0.75],
    ],
    P,
  )
  loft(
    b,
    [
      [hemY, 0.199, -0.139, 0.165, 0.68],
      [hemY + 0.027, 0.196, -0.141, 0.166, 0.95],
      [0.085, waist + 0.011, -0.133, 0.154, 1.02],
      [0.134, waist, -0.122, 0.141, 0.86],
      [0.238, 0.185, -0.135, 0.112, 1.01],
      [0.317, 0.202, -0.144, 0.125, 1.09],
      [0.406, 0.209, -0.139, 0.119, 1.02],
      [0.464, 0.221, -0.111, 0.104, 1.14],
      [0.507, 0.139, -0.08, 0.094, 1.18],
      [0.521, 0.083, -0.079, 0.073, 0.75],
    ],
    C,
    fabric,
    12,
    (q, l, j, u, v) => {
      if (j > 0 && j < 8) {
        q[1] += sin(l * 3.93 + j) * 0.015
        let drape = 0.009 * cos(3.07 * l + j * 0.727)
        q[2] -= v * drape
        q[0] += u * drape
      }
      if (j === 7) q[1] -= 0.034 * abs(u)
      if (j === 4 && female) q[2] -= 0.017 * max(0, v)
      let shade = 1 - 0.25 * abs(u) ** 4 * max(0, 1 - abs(j - 5) * 0.29)
      if (j === 8) shade *= 1.12
      if (j === 4 || j === 5) shade *= 1 - 0.13 * cos(l * 3.01 + j * 0.33)
      return shade * (1 + 0.127 * cos(l * 4.665 + j * 0.743) + 0.075 * sin(l * 3.12 - j * 0.2))
    },
  )
  loft(
    b,
    [
      [0.459, 0.061, -0.079, 0.047, 0.55],
      [0.543, 0.059, -0.089, 0.04, 0.8],
      [0.613, 0.064, -0.082, 0.044, 0.87],
    ],
    face,
    skin,
    8,
  )
  loft(
    b,
    [
      [0.469, 0.087, -0.095, 0.068, 0.68],
      [0.505, 0.089, -0.107, 0.077, 1.17],
      [0.532, 0.076, -0.089, 0.068, 0.96],
    ],
    suit ? under : tone(C, 0.86),
  )
  // Back yoke, pocket welts, neckband, and a rolled edge along the shoulder seams.
  for (let side of [-1, 1]) {
    let yoke = [side * 0.176, 0.398, 0.069]
    b.tube([0, 0.395, 0.126], yoke, 0.0048, 0.006, tone(C, 0.53), cloth, 4)
    b.tube([0, 0.402, 0.128], [side * 0.172, 0.403, 0.07], 0.0036, 0.004, tone(C, 1.312), cloth, 4)
    b.tube([side * 0.067, 0.503, 0.051], [side * 0.214, 0.454, 0.019], 0.0065, 0.006, tone(C, 1.26), cloth, 4)
    if (!suit && !hood && !coat) {
      let u = side * 0.101
      b.q(
        [u - side * 0.055, 0.364, -0.148],
        [u + side * 0.049, 0.364, -0.1],
        [u + side * 0.044, 0.264, -0.104],
        [u - side * 0.047, 0.251, -0.14],
        tone(C, 0.88),
        fabric,
      )
      b.q(
        [u - side * 0.055, 0.369, -0.15],
        [u + side * 0.048, 0.369, -0.104],
        [u + side * 0.04, 0.336, -0.111],
        [u - side * 0.05, 0.327, -0.154],
        tone(C, 1.21),
        fabric,
      )
    }
  }
  if (!hood) {
    b.tube([0, 0.39, 0.13], [0, 0.24, 0.115], 0.0045, 0.004, tone(C, 0.56), cloth, 4)
    b.tube([0, 0.24, 0.115], [0, 0.077, 0.158], 0.004, 0.004, tone(C, 0.53), cloth, 4)
    b.tube([0, 0.077, 0.158], [0, hemY, 0.17], 0.004, 0.003, tone(C, 0.58), cloth, 4)
    if (shirt || fabric === 25) {
      for (let j = 0; j < 5; j++)
        b.tube(
          [0, 0.137 + j * 0.068, -0.129],
          [0, 0.137 + j * 0.068, -0.151],
          0.007,
          0.008,
          tone(under, 0.868),
          shoe,
          5,
        )
    }
  }
  if (suit || coat) suitFront(b, C, under, [0x563535, 0x34383f, 0x4b4a4a, 0x344353][i % 4], blazer || coat)
  if (coat) {
    loft(
      hem,
      [
        [-0.411, 0.257, -0.144, 0.217, 0.71],
        [-0.384, 0.253, -0.15, 0.214, 1],
        [-0.198, 0.217, -0.124, 0.168, 1.09],
        [-0.04, 0.189, -0.117, 0.136, 0.95],
      ],
      C,
      cloth,
      12,
      (p, l, j, u, v) => {
        p[1] += 0.016 * sin(l * 3.5)
        if (v > 0.61) p[2] += (1 - abs(u)) * 0.046
        return 0.88 + 0.174 * cos(l * 2.51)
      },
    )
  }
  if (hood) {
    loft(
      b,
      [
        [0.296, 0.061, 0.121, 0.154, 0.57],
        [0.353, 0.154, 0.08, 0.199, 0.72],
        [0.465, 0.164, 0.046, 0.197, 1.094],
        [0.528, 0.131, -0.018, 0.159, 0.91],
        [0.558, 0.119, 0.016, 0.143, 1.22],
      ],
      C,
    )
    for (let s of [-1, 1])
      b.tube([s * 0.041, 0.483, -0.11], [s * 0.057, 0.316 + s * 0.04, -0.155], 0.006, 0.005, under, cloth, 4)
  }
  if (!hood && !suit && !coat) {
    for (let s of [-1, 1])
      b.tri(
        [s * 0.101, 0.495, -0.077],
        [s * 0.026, 0.472, -0.125],
        [s * 0.06, 0.396, -0.145],
        tone(C, 1.31),
        cloth,
      )
    b.tube([0, 0.087, -0.122], [0, 0.463, -0.138], 0.006, 0.005, tone(C, 0.66), cloth, 4)
  }
  if (shirt) {
    loft(
      hip,
      [
        [0.004, 0.181, -0.127, 0.139, 0.77],
        [0.058, 0.183, -0.127, 0.133, 0.94],
      ],
      0x292324,
      shoe,
    )
    hip.box(0, 0.034, -0.13, 0.067, 0.044, 0.009, 0x878273, 8)
  }
  if (cut === 'clerk') {
    for (let s of [-1, 1])
      b.tube([s * 0.11, 0.49, -0.102], [s * 0.066, 0.278, -0.161], 0.014, 0.019, 0x9b9984, cloth, 5)
    b.q(
      [-0.088, 0.328, -0.16],
      [0.088, 0.328, -0.16],
      [0.168, 0.013, -0.141],
      [-0.168, 0.013, -0.141],
      0x9a957f,
      cloth,
    )
  }
  if (cop) {
    b.tube([0.084, 0.407, -0.122], [0.084, 0.407, -0.141], 0.032, 0.029, 0xaf9256, 8, 6)
    b.box(-0.089, 0.418, -0.135, 0.068, 0.017, 0.01, 0x93896e, 8)
  }
  portrait(head, face, hairTone, hairStyle, female, cop)
  let arms = [],
    legs = []
  for (let s of [-1, 1]) {
    let upper = new Build(),
      lower = new Build(),
      thigh = new Build(),
      calf = new Build(),
      foot = new Build()

    let crease = (p, l, j, u, v) => {
      let pinch = sin(l * 2.64 + j * 1.4 + s * 0.35)
      if (j > 0) {
        p[1] += 0.014 * sin(j * 0.924 + l * 2.03)
        p[2] -= v * pinch * 0.0042
        p[0] += u * pinch * 0.0042
      }
      return 1 + 0.13 * pinch + 0.059 * sin(j * 3.03 - l)
    }
    // Curved shoulder cap, narrowing sleeve and wrinkled cuff.
    loft(
      upper,
      [
        [-0.334, 0.059, -0.067, 0.056, 0.69, s * 0.011],
        [-0.292, 0.067, -0.079, 0.066, 0.878, s * 0.014],
        [-0.251, 0.072, -0.066, 0.073, 1.08, s * 0.011],
        [-0.18, 0.07, -0.072, 0.078, 0.998, s * 0.012],
        [-0.088, 0.078, -0.083, 0.09, 0.96, s * 0.008],
        [0.004, 0.084, -0.079, 0.079, 1.119],
        [0.064, 0.061, -0.055, 0.05, 1.196, -s * 0.029],
        [0.075, 0.043, -0.028, 0.027, 1.13, -s * 0.046],
      ],
      C,
      fabric,
      8,
      crease,
    )
    loft(
      lower,
      [
        [-0.257, 0.053, -0.057, 0.053, 0.72],
        [-0.227, 0.055, -0.059, 0.051, 1.11],
        [-0.175, 0.056, -0.056, 0.057, 0.923],
        [-0.127, 0.061, -0.07, 0.067, 1.08],
        [-0.051, 0.073, -0.069, 0.075, 0.91],
        [0.004, 0.064, -0.073, 0.072, 1.03],
        [0.044, 0.061, -0.048, 0.068, 0.774],
      ],
      C,
      fabric,
      8,
      crease,
    )
    loft(
      lower,
      [
        [-0.252, 0.056, -0.06, 0.055, 0.64],
        [-0.241, 0.058, -0.059, 0.055, 1.26],
        [-0.229, 0.056, -0.059, 0.054, 0.84],
      ],
      C,
      fabric,
      8,
    )
    if (suit || i === 19)
      loft(
        lower,
        [
          [-0.275, 0.05, -0.044, 0.047, 1],
          [-0.248, 0.051, -0.046, 0.048, 0.93],
        ],
        under,
      )
    loft(
      lower,
      [
        [-0.398, 0.019, -0.039, 0.014, 0.65],
        [-0.365, 0.032, -0.057, 0.028, 0.94],
        [-0.316, 0.034, -0.055, 0.03, 1.16],
        [-0.268, 0.029, -0.034, 0.033, 0.94],
        [-0.222, 0.04, -0.04, 0.036, 0.77],
      ],
      face,
      skin,
      7,
    )
    lower.tube(
      [-0.017 * s, -0.3, -0.032],
      [-0.036 * s, -0.349, -0.052],
      0.017,
      0.011,
      tone(face, 1.07),
      skin,
      5,
    )
    // Trouser volume bunches just above the shoe, and breaks at the front of the knee.
    let room = female ? 0.876 : hood ? 1.086 : 1
    loft(
      thigh,
      [
        [-0.449, 0.069 * room, -0.081, 0.061, 0.77],
        [-0.406, 0.076 * room, -0.099, 0.068, 1.1],
        [-0.376, 0.073 * room, -0.085, 0.072, 0.98],
        [-0.278, 0.084 * room, -0.093, 0.089, 1.02],
        [-0.141, 0.094 * room, -0.115, suit || coat ? 0.091 : 0.108, 0.994],
        [-0.046, 0.099 * room, -0.107, suit || coat ? 0.096 : 0.12, 0.948],
        [0.037, 0.083 * room, -0.073, 0.087, 0.73],
      ],
      P,
      cloth,
      9,
      crease,
    )
    loft(
      calf,
      [
        [-0.405, 0.081 * room, -0.105, 0.067, 0.68],
        [-0.365, 0.084 * room, -0.097, 0.074, 1.1],
        [-0.337, 0.071 * room, -0.082, 0.067, 0.89],
        [-0.301, 0.073 * room, -0.076, 0.078, 1.08],
        [-0.223, 0.078 * room, -0.069, 0.095, 0.96],
        [-0.129, 0.078 * room, -0.066, 0.106, 1.12],
        [-0.068, 0.073 * room, -0.073, 0.074, 0.91],
        [0.011, 0.077 * room, -0.091, 0.074, 1.05],
        [0.048, 0.062 * room, -0.065, 0.064, 0.92],
      ],
      P,
      cloth,
      9,
      crease,
    )
    let boot = hood || cut === 'jacket' ? 0x353333 : 0x272326
    loft(
      foot,
      [
        [-0.094, 0.063, -0.209, 0.077, 0.52],
        [-0.07, 0.067, -0.214, 0.082, 1.14],
        [-0.044, 0.068, -0.21, 0.081, 0.89],
        [-0.022, 0.063, -0.181, 0.077, 1.12],
        [0.015, 0.055, -0.091, 0.061, 1.42],
        [0.07, 0.054, -0.062, 0.05, 0.67],
      ],
      boot,
      shoe,
      9,
      (p, l, j, u, v) => {
        p[1] += 0.014 * max(0, v)
        return 1
      },
    )
    // Heel stack and the rolled seam where the upper meets the sole.
    loft(
      foot,
      [
        [-0.097, 0.057, -0.018, 0.074, 0.51],
        [-0.073, 0.062, -0.02, 0.076, 1.04],
      ],
      0x1f1c20,
      shoe,
      7,
    )
    for (let edge of [-1, 1]) {
      foot.tube(
        [edge * 0.046, -0.02, -0.14],
        [edge * 0.053, -0.04, -0.088],
        0.004,
        0.004,
        tone(boot, 1.68),
        shoe,
        4,
      )
    }
    arms.push([upper.geo(), lower.geo()])
    legs.push([thigh.geo(), calf.geo(), foot.geo()])
  }
  let caseGeo = null
  if (bag) {
    let a = new Build()
    a.box(0, -0.214, 0, 0.099, 0.298, 0.427, 0x42352b, shoe)
    a.box(0, -0.113, 0, 0.111, 0.082, 0.445, 0x544235, shoe)
    for (let s of [-1, 1]) {
      a.box(0, -0.046, s * 0.066, 0.017, 0.066, 0.016, 0x362b24, shoe)
      a.box(0.056, -0.151, s * 0.134, 0.009, 0.035, 0.029, 0xa89166, 8)
    }
    a.box(0, -0.018, 0, 0.022, 0.015, 0.142, 0x3c3128, shoe)
    caseGeo = a.geo()
  }
  return {
    head: head.geo(),
    torso: b.geo(),
    pelvis: hip.geo(),
    tail: coat ? hem.geo() : null,
    arms,
    legs,
    caseGeo,
    width,
    height,
    cut,
  }
}
const wardrobes = []
export function person(i, parent) {
  let spec = (wardrobes[i] ??= human(i))
  const feet = new T.Vector4(),
    root = group(parent),
    body = group(root),
    trunk = group(body),
    hips = mesh(spec.pelvis, body),
    torso = mesh(spec.torso, trunk)
  const head = mesh(spec.head, trunk),
    tail = spec.tail && mesh(spec.tail, body),
    limbs = []
  root.scale.setScalar(spec.height)
  torso.scale.x = spec.width
  hips.scale.x = spec.width
  head.position.set(0, 0.651, -0.055)
  head.scale.set(0.965, 0.966, 0.983)
  head.rotation.order = 'YXZ'
  for (let j = 0; j < 2; j++) {
    const s = j * 2 - 1
    const a = mesh(spec.legs[j][0], hips),
      b = mesh(spec.legs[j][1], a),
      foot = mesh(spec.legs[j][2], b)
    const c = mesh(spec.arms[j][0], trunk),
      d = mesh(spec.arms[j][1], c)
    let bag = s === 1 && spec.caseGeo ? mesh(spec.caseGeo, d) : null
    if (bag) bag.position.set(0.027, -0.325, -0.013)
    a.position.set(s * 0.091, 0.002, 0)
    b.position.set(0, -0.414, 0)
    foot.position.set(0, -0.421, 0)
    c.position.set(s * 0.19 * spec.width, 0.409, 0)
    d.position.set(s * 0.014, -0.303, 0.003)
    let width = spec.width < 0.96 ? 0.836 : spec.cut === 'hood' ? 1 : 0.947
    c.scale.set(width, 1.02, width)
    limbs.push({ a, b, c, d, s, foot, bag })
  }
  return {
    feet,
    root,
    body,
    trunk,
    hips,
    limbs,
    head,
    tail,
    spec,
    variation: i * 2.43,
    poise: [0, 1, 4, 0, 3, 2, 2, 0, 1, 3, 1, 4, 0, 0, 3, 0, 0, 2, 1, 5][i],
  }
}
// Positive X rotation moves the lower end of a leg forward (-Z).
// The stance foot travels back linearly. For swing, lift and pass the other ankle.
export function stride(p, x, y, z, heading, phase, walk, run, fall = 0, time = 0) {
  let { body, trunk, head, tail, hips, spec } = p
  let w = clamp(walk),
    r = clamp(run),
    phase0 = phase / TAU,
    falling = clamp(fall / 1.55)
  let c = cos(phase),
    h = sin(phase),
    twice = cos(phase * 2),
    idle = time * 0.974 + p.variation
  let balance = (1 - w) * (0.63 * sin(idle * 0.53) + 0.48 * cos(p.variation))
  let lift = 0.018 * w * (1 - twice) + 0.046 * r * (1 + cos(phase * 2 - 1.05))
  let py = 0.918 - 0.051 * w - 0.077 * r + lift
  p.root.position.set(x, y, z)
  p.root.rotation.order = 'YXZ'
  p.root.rotation.y = -heading
  p.root.rotation.z = fall
  p.root.rotation.x = falling * 0.136
  body.position.set(-0.025 * w * h + 0.032 * balance, py, 0)
  hips.rotation.y = 0.079 * c * w
  hips.rotation.z = 0.043 * h * w + 0.048 * balance
  trunk.rotation.order = 'YXZ'
  trunk.rotation.x =
    -0.052 - 0.031 * w + 0.032 * cos(p.variation) - 0.263 * r + 0.016 * sin(idle * 2) - falling * 0.31
  trunk.rotation.y = -0.137 * c * w - 0.073 * r * c + 0.084 * sin(idle) + 0.146 * (1 - w) * sin(p.variation)
  trunk.rotation.z = 0.036 * h * w - 0.081 * balance
  head.rotation.y =
    -trunk.rotation.y * 0.49 +
    0.22 * sin(idle * 0.77) +
    (1 - w) * 0.21 * sin(idle * 1.35) +
    0.38 * r * sin(idle * 2.21)
  head.rotation.x = 0.045 + 0.083 * cos(idle * 0.7) - 0.044 * cos(idle * 1.4) + 0.16 * r + 0.024 * w * twice
  head.rotation.z = -trunk.rotation.z * 0.53
  if (p.poise === 5) {
    trunk.rotation.x = -0.137 + 0.039 * sin(idle * 1.8)
    trunk.rotation.y = 0.094 * sin(idle * 1.32)
    head.rotation.x = -0.166 + 0.131 * cos(idle * 2.22)
    head.rotation.y = 0.36 * cos(idle * 1.15)
  }
  if (tail) {
    tail.rotation.x = -0.068 - 0.096 * w - 0.21 * r + 0.051 * w * cos(phase * 2 - 0.384)
    tail.rotation.y = -0.129 * cos(phase - 0.41) * w
    tail.rotation.z = 0.023 * balance
  }
  for (let { a, b, c: arm, d, s, foot, bag } of p.limbs) {
    let t = (phase0 + (s < 0 ? 0.5 : 0)) % 1,
      stance = 0.565 - 0.23 * r
    if (t < 0) t++
    let on = t < stance,
      progress = on ? t / stance : (t - stance) / (1 - stance)
    let size = mix(0.328, 0.466, r) * w
    let f = on ? 1 - 2 * progress : -cos(PI * progress)
    let ahead = size * f + (1 - w) * s * (0.061 + 0.044 * balance)
    let off = on ? 0 : sin(PI * progress) * w
    // Two small contact shadows under the soles track the planted ankle.
    let u = (s * 0.098 + body.position.x) * spec.height,
      v = (ahead + 0.044) * spec.height
    let ax = off > 0.41 || falling > 0.12 ? 1e6 : x + u * cos(heading) + v * sin(heading),
      az = z + u * sin(heading) - v * cos(heading)
    if (s < 0) {
      p.feet.x = ax
      p.feet.y = az
    } else {
      p.feet.z = ax
      p.feet.w = az
    }
    // Roll from the heel to the ball of the foot and lift the heel first at toe-off.
    let pitch = on
      ? 0.167 * max(0, 1 - 6 * progress) ** 2 - 0.321 * max(0, 4 * progress - 3) ** 2
      : mix(-0.321, 0.167, progress) - 0.302 * sin(PI * progress * 1.37) * sin(PI * progress)
    let pivot = pitch > 0 ? 0.073 * pitch : -0.173 * pitch
    let ankleY = 0.095 + pivot * w + off * (0.096 + 0.265 * r) * (1.378 - 0.716 * progress)
    let height = py - ankleY + s * hips.rotation.z * 0.091
    let distance = clamp(Math.hypot(height, ahead), 0.07, 0.8349)
    let knee = Math.acos(clamp((distance * distance - 0.414 ** 2 - 0.421 ** 2) / (2 * 0.414 * 0.421), -1, 1))
    a.rotation.x =
      Math.atan2(ahead, height) +
      Math.atan2(0.421 * sin(knee), 0.414 + 0.421 * cos(knee)) +
      falling * (0.46 + 0.32 * s)
    b.rotation.x = -knee - falling * 0.78
    a.rotation.z = s * (0.051 * (1 - w) + 0.004 * w) + 0.033 * balance - hips.rotation.z
    foot.rotation.x = pitch * w - knee * 0.023 - a.rotation.x - b.rotation.x - falling * 0.35
    foot.rotation.y = -s * (0.109 - 0.068 * r)
    let swing = cos(t * TAU - 0.231),
      bent = bag ? 0.212 : 0.325 + 0.092 * sin(p.variation) + r * 0.91
    arm.rotation.x =
      (bag ? -0.127 : -0.397 - r * 0.436) * swing * w -
      bent * 0.49 +
      0.019 * sin(idle + s) -
      falling * (s * 0.81)
    arm.rotation.z =
      s *
      (0.094 + 0.046 * (1 - w) * (0.5 + 0.5 * sin(idle + s)) + 0.163 * r + (bag ? 0.065 : 0) + falling * 0.75)
    d.rotation.x = bent + 0.113 * w * (1 - swing) + falling * 0.188
    // Relaxed wrists swing inwards. Idle gestures blend out into a run.
    d.rotation.z = bag ? 0 : -s * (0.122 + 0.065 * cos(phase) + 0.138 * r)
    let ease = (1 - w) * (1 - falling),
      fidget = sin(idle * 2.1 + s)
    if (!bag && p.poise === 1) {
      arm.rotation.x -= ease * 0.33
      arm.rotation.z += s * ease * 0.18
      d.rotation.x += ease * (0.72 + 0.07 * fidget)
      d.rotation.z -= s * ease * 0.435
    } else if (!bag && p.poise === 2 && s === -1) {
      arm.rotation.x += ease * (0.137 + 0.096 * fidget)
      d.rotation.x += ease * (1.27 + 0.18 * fidget)
      d.rotation.z -= s * ease * 0.364
    } else if (p.poise === 3 && s === 1) {
      arm.rotation.x -= ease * 0.4
      arm.rotation.z += ease * 0.39
      d.rotation.x += ease * (0.73 + 0.08 * fidget)
      d.rotation.z -= ease * 0.698
    } else if (p.poise === 4) {
      arm.rotation.x += ease * 0.335
      d.rotation.x += ease * 0.376
      d.rotation.z -= s * ease * 0.562
    }
    if (p.poise === 5) {
      arm.rotation.x = 0.446 + s * 0.074 + 0.127 * fidget
      arm.rotation.z = s * (0.13 + 0.053 * fidget)
      d.rotation.x = 1.145 + 0.173 * cos(idle * 2.38 + s)
      d.rotation.z = s * (-0.22 + 0.218 * sin(idle * 2.3 + s))
    }
    if (bag) {
      bag.rotation.x = -arm.rotation.x - d.rotation.x + 0.092 * w * sin(t * TAU)
      bag.rotation.z = -arm.rotation.z * 0.904
    }
  }
}
export function cabin(b, s, x, rising = null) {
  let dress = s < 0 ? 0xb0a49b : 0x504650,
    leather = 0x916e52
  loft(
    b,
    [
      [1.028, 0.299, 0.294, 0.432, 0.58, x],
      [1.06, 0.304, 0.271, 0.461, 0.96, x],
      [1.207, 0.277, 0.242, 0.481, 1.18, x],
      [1.257, 0.218, 0.274, 0.462, 1, x],
      [1.27, 0.157, 0.29, 0.421, 0.8, x],
    ],
    leather,
    shoe,
  )
  loft(
    b,
    [
      [1.229, 0.126, 0.252, 0.411, 0.6, x],
      [1.307, 0.159, 0.248, 0.433, 1.08, x],
      [1.362, 0.121, 0.27, 0.425, 1.1, x],
    ],
    leather,
    shoe,
  )
  const seat = b
  if (rising) {
    b = rising
    b.origin(-x, -1.026, -0.033)
  }
  loft(
    b,
    [
      [1.012, 0.161, -0.031, 0.203, 0.57, x],
      [1.131, 0.158, -0.061, 0.181, 0.83, x],
      [1.24, 0.19, -0.085, 0.174, 1, x],
      [1.323, 0.205, -0.053, 0.157, 1.26, x],
      [1.353, 0.128, -0.023, 0.124, 1.3, x],
      [1.37, 0.076, -0.017, 0.083, 0.72, x],
    ],
    dress,
    cloth,
  )
  loft(
    b,
    [
      [1.308, 0.069, -0.047, 0.101, 0.63, x],
      [1.417, 0.059, -0.055, 0.087, 0.95, x],
      [1.454, 0.064, -0.045, 0.081, 0.98, x],
    ],
    s < 0 ? 0xca9779 : 0xaf795e,
    skin,
  )
  for (let side of [-1, 1]) {
    seat.tube(
      [x + side * 0.164, 1.085, 0.454],
      [x + side * 0.143, 1.204, 0.472],
      0.006,
      0.006,
      0x735037,
      shoe,
      5,
    )
    b.tube(
      [x + side * 0.17, 1.326, 0.061],
      [x + side * 0.058, 1.358, 0.049],
      0.012,
      0.017,
      tone(dress, 1.33),
      cloth,
      5,
    )
  }
  seat.tube([x - 0.116, 1.309, 0.404], [x + 0.116, 1.309, 0.404], 0.008, 0.008, 0x694934, shoe, 5)
  if (rising) return
  for (let j of [-1, 1]) {
    let px = x + j * 0.18,
      t = s < 0 ? 1.29 : 1.154
    b.tube([px, 1.296, 0.049], [x + j * 0.209, 1.17, -0.134], 0.072, 0.057, dress, cloth, 8)
    b.tube([px, 1.318, 0.05], [px, 1.257, -0.041], 0.054, 0.073, tone(dress, 1.12), cloth, 7)
    b.tube(
      [x + j * 0.209, 1.17, -0.134],
      [x + j * 0.144, t, -0.333],
      0.054,
      0.034,
      s < 0 ? 0xb8afa8 : 0x372f38,
      cloth,
      7,
    )
    b.tube([x + j * 0.144, t, -0.333], [x + j * 0.125, t + 0.022, -0.369], 0.043, 0.039, 0xc9977c, skin, 6)
  }
}

import { equipment } from './armor.js'
import { windRig } from './wind.js'
import { passenger } from './passenger.js'
import { lettering } from './letters.js'
import { cabin, passengerHead } from './people.js'
export { person, stride } from './people.js'
import {
  T,
  Build,
  group,
  mesh,
  scene,
  PI,
  TAU,
  sin,
  cos,
  hypot,
  min,
  max,
  abs,
  clamp,
  mix,
  pick,
  tone,
  rng,
} from './core.js'
const rubber = 0x181719,
  trim = 0x2c292a,
  chrome = 0xccccbf,
  glass = 0x10141a,
  light = 0xffedbf
const carCache = new Map()
function body(type, paint) {
  const key = type + paint
  if (carCache.has(key)) return carCache.get(key)
  // A panel can cross many strips and share an edge with its neighbours.
  // Keep the index ranges with the model so a wreck sheds its own finish.
  const panels = {}
  function mark(label, start) {
    if (CROSSFIRE) (panels[label] ??= []).push([start, b.ii.length])
  }
  const b = new Build(),
    open = type == 'hero',
    heavy = CROSSFIRE && type === 'armor',
    unit = CROSSFIRE && type === 'interceptor',
    suv = type == 'wagon' || unit || heavy,
    cop = type == 'police' || unit,
    sport = type == 'coupe',
    taxi = type == 'taxi'
  const L = heavy ? 2.78 : open ? 2.57 : sport ? 2.15 : cop ? 2.57 : suv ? 2.43 : 2.37,
    W = heavy ? 1.168 : unit ? 1.031 : open ? 1.01 : suv ? 1 : 0.94,
    r = heavy ? 0.478 : suv ? 0.392 : open ? 0.36 : 0.345,
    A = L * 0.611,
    H = heavy ? 1.34 : suv ? 1.155 : sport ? 0.88 : open ? 0.966 : 1.0
  const deck = (z) =>
    H + 0.032 * cos(z * 1.35) - (abs(z) > L - 0.29 ? (0.08 * (abs(z) - L + 0.29)) / 0.29 : 0)
  const width = (z) => W - (abs(z) > L - 0.2 ? (0.085 * (abs(z) - L + 0.2)) / 0.2 : 0)
  const belt = H - 0.193
  let stations = [-L, -L + 0.19, -1.08, -0.94, -0.15, 1.02, 1.23, L - 0.19, L]
  for (let z of [-A, A])
    for (let f of [-1, -0.93, -0.7, -0.37, 0, 0.37, 0.7, 0.93, 1]) stations.push(z + (r + 0.055) * f)
  const rearLip = open ? 1.201 : 1.346
  for (let d of [-L + 0.227, -1.092, rearLip, L - 0.227]) stations.push(d - 0.021, d, d + 0.021)
  stations.sort((a, b) => a - b)
  function section(z, s) {
    let w = width(z),
      y = deck(z),
      d = abs(abs(z) - A),
      cut = d <= r + 0.054 ? r + sqrt0((r + 0.044) ** 2 - d * d) : 0.205
    return [
      [0, y + 0.027, z],
      [s * (w - 0.136), y, z],
      [s * (w - 0.042), y - 0.042, z],
      [s * w, y - 0.125, z],
      [s * (w - 0.012), cut + 0.034, z],
      [s * (w - 0.045), cut, z],
      [s * (w - 0.2), cut, z],
    ]
  }
  function sqrt0(n) {
    return Math.sqrt(max(0, n))
  }
  for (let side of [-1, 1]) {
    for (let i = 1; i < stations.length; i++) {
      let z0 = stations[i - 1],
        z = stations[i],
        a = section(z0, side),
        p = section(z, side)
      // Model the fender lips as part of the shell. The inset rolls continuously
      // through the wheel-arch sections and shares the same normals as the hood.
      let front = z <= -1.071 && z0 >= -L + 0.206
      let back = !suv && z0 >= rearLip - 0.021 && z <= L - 0.206
      if (front || back) {
        const row = (P, l) => {
          let end = front ? min(l + L - 0.227, -1.092 - l) : min(L - 0.227 - l, l - rearLip)
          let dip = 0.008 * clamp(1 - abs(end) / 0.021)
          let top = deck(l)
          return [
            [0, top + 0.027 - dip, l],
            [side * (W - 0.251), top + 0.008 - dip, l],
            [side * (W - 0.223), top + 0.006 - dip, l],
            [side * (W - 0.208), top - 0.004, l],
            [side * (W - 0.191), top + 0.005, l],
            P[1],
          ]
        }
        const lid = b.ii.length
        let first = row(a, z0),
          last = row(p, z)
        for (let j = 0; j < 5; j++) {
          let inset = j === 2 || j === 3
          let edge = first[0][1] - deck(z0) < 0.025 || last[0][1] - deck(z) < 0.025
          let shade = inset ? (j === 2 ? 0.73 : 0.914) : edge && j < 2 ? 0.83 : 1
          b.q(
            first[j],
            last[j],
            last[j + 1],
            first[j + 1],
            tone(paint, shade),
            inset || (edge && j < 2) ? 27 : 3,
            1.02,
            0.99,
          )
        }
        mark(front ? 'hood' : 'trunk', lid)
      }
      const flank = b.ii.length
      for (let j = front || back ? 1 : 0; j < 6; j++) {
        let c = cop && z0 >= -0.94 && z <= 1.02 && j > 0 ? 0xd1cfc4 : paint
        b.q(
          a[j + 1],
          p[j + 1],
          p[j],
          a[j],
          j == 5 ? rubber : c,
          j == 5 ? 0 : 3,
          j === 3 ? 0.72 : 0.95,
          j > 2 ? 0.94 : 1.045,
        )
      }
      if (z0 >= -0.94 && z <= 1.02) mark('door' + side, flank)
    }
    if (open) {
      for (let j = 0; j < 8; j++) {
        let x = side * (0.196 + j * 0.052)
        b.tube(
          [x, 1.021 - abs(x) * 0.04, -1.081],
          [x, 1.021 - abs(x) * 0.04, -1.178],
          0.009,
          0.009,
          0x463632,
          0,
          5,
        )
      }
    }
    let x = side * (W - 0.018)
    b.box(x, 0.27, 0, 0.06, 0.097, 2 * (A - r - 0.05), suv ? 0x6e6965 : trim, 8)
    b.box(side * W, H - 0.225, 0, 0.024, 0.03, L * 2 - 0.39, open ? chrome : trim, 8)
    for (let z of sport || open ? [-0.94, 0.79] : [-0.94, 0.07, 1.02]) {
      b.tube(
        [side * W, H - 0.127, z],
        [side * (W - 0.01), 0.343, z + 0.037],
        0.009,
        0.009,
        tone(paint, 0.644),
        27,
        5,
      )
      b.tube(
        [side * W, H - 0.127, z],
        [side * (W - 0.137), deck(z) + 0.002, z],
        0.009,
        0.009,
        tone(paint, 0.652),
        27,
        5,
      )
      if (z > -0.94) b.box(x * 1.024, H - 0.153, z - 0.135, 0.043, 0.038, 0.184, chrome, 8)
    }
    const mirror = b.ii.length
    b.box(side * (W + 0.062), H + 0.029, -0.751, 0.218, 0.08, 0.121, trim, 3)
    b.box(side * (W + 0.105), H + 0.066, -0.745, 0.15, 0.081, 0.102, open ? chrome : paint, 3)
    b.box(side * (W + 0.105), H + 0.068, -0.688, 0.12, 0.06, 0.012, 0x666668, 8)
    mark('mirror' + side, mirror)
    if (cop) {
      const badge = b.ii.length
      b.tube(
        [side * (W + 0.005), 0.645, -0.41],
        [side * (W + 0.028), 0.645, -0.41],
        0.158,
        0.15,
        0xb09049,
        8,
        7,
      )
      b.box(side * (W + 0.026), 0.59, 0.52, 0.025, 0.088, 0.634, 0x2a2b34)
      mark('door' + side, badge)
    }
  }
  b.box(0, 0.48, 0, W * 1.58, 0.54, L * 2 - 0.06, rubber)
  for (let s of [-1, 1]) {
    let y = deck(L),
      z = L * s
    b.box(0, (y + 0.2) * 0.5, z - s * 0.052, W * 2 - 0.155, y - 0.2, 0.107, paint, 3)
    const bumper = b.ii.length
    b.box(
      0,
      0.38,
      z,
      W * 2 - 0.067,
      0.17,
      0.134,
      open ? chrome : suv ? 0x69676a : paint,
      open || suv ? 8 : 3,
    )
    b.box(0, 0.424, z + s * 0.062, W * 2 - 0.074, 0.054, 0.034, trim)
    b.box(0, 0.302, z, W * 2 - 0.14, 0.07, 0.108, trim)
    mark('bumper' + s, bumper)
    b.box(0, y - 0.216, z + s * 0.016, W * 2 - 0.195, 0.234, 0.058, s > 0 ? 0x461f22 : rubber)
    b.box(0, y - 0.361, z + s * 0.045, 0.457, 0.164, 0.045, 0x152234)
    // Stamped plate and trim, mounted on both ends of the car.
    lettering(
      b,
      open ? 'VIOLET' : cop ? '3024' : suv ? '3MS276' : sport ? '6F921' : '2GH714',
      0,
      y - 0.353,
      z + s * 0.069,
      0.385,
      0.092,
      0x1f293f,
      s,
    )
    for (let j of [-1, 1]) b.box(j * 0.197, y - 0.312, z + s * 0.073, 0.018, 0.018, 0.009, 0x635f55)
    b.box(0, y - 0.089, z + s * 0.046, 2 * W - 0.202, 0.029, 0.035, open ? 0xbec1b7 : trim, 8)
    for (let side of [-1, 1]) {
      const light = b.ii.length
      let x = side * W * 0.643
      b.box(
        x,
        y - 0.203,
        z + s * 0.05,
        0.482,
        0.174,
        0.043,
        s > 0 ? 0x9a2018 : 0xcbcabc,
        s > 0 ? (open ? 12 : 29) : 28,
      )
      b.box(x + side * 0.19, y - 0.203, z + s * 0.076, 0.079, 0.151, 0.022, s > 0 ? 0x85251b : 0xc7803c)
      b.box(x - side * 0.115, y - 0.203, z + s * 0.076, 0.028, 0.161, 0.022, s > 0 ? 0x421f1d : trim)
      if (s > 0) b.box(x - side * 0.161, y - 0.236, z + s * 0.079, 0.086, 0.053, 0.022, 0xaba394)
      b.box(x, 0.225, z - s * 0.057, 0.111, 0.062, 0.126, rubber)
      if (s > 0) {
        b.tube([x, 0.242, z - 0.232], [x, 0.242, z + 0.068], 0.061, 0.057, 0x968d7a, 8, 8)
        b.tube([x, 0.242, z + 0.062], [x, 0.242, z + 0.075], 0.045, 0.044, rubber, 0, 8)
        b.box(x, y - 0.197, z + 0.07, 0.418, 0.017, 0.018, 0xe35734, open ? 12 : 29)
        for (let j = 0; j < 3; j++)
          b.box(x + side * (0.089 - j * 0.084), y - 0.203, z + 0.077, 0.01, 0.154, 0.012, 0x712123)
      }
      mark('light' + s + '/' + side, light)
    }
    if (s < 0)
      for (let j = 0; j < 4; j++)
        b.box(0, y - 0.272 + j * 0.041, z - 0.053, 0.717, 0.017, 0.018, chrome, 8)
    b.box(0, y - 0.196, z + s * 0.073, 0.092, 0.046, 0.021, chrome, 8)
  }
  // angled windscreen, pillars, recessed cabin and upholstery
  const front = -1.05,
    top = heavy ? 2.036 : suv ? 1.81 : sport ? 1.292 : open ? 1.452 : 1.496,
    F = suv ? -0.69 : -0.516,
    B = suv ? 2.09 : sport ? 0.485 : 0.81,
    rear = suv ? 2.234 : 1.319
  const roof = W - 0.202,
    base = W - 0.097
  const screen = b.ii.length
  b.q(
    [-base, H + 0.018, front],
    [base, H + 0.018, front],
    [roof, top, F],
    [-roof, top, F],
    open ? 0x44494a : glass,
    4,
  )
  mark('windshield', screen)
  b.tube([-roof, top, F], [roof, top, F], 0.032, 0.032, open ? chrome : paint, 8)
  for (let s of [-1, 1]) {
    b.tube([s * base, H, front], [s * roof, top, F], 0.044, 0.038, open ? chrome : paint, 3)
    if (!open) {
      const window = b.ii.length
      b.q([s * base, H, front], [s * base, H, rear], [s * roof, top, B], [s * roof, top, F], glass, 4)
      mark('glass' + s, window)
      b.tube([s * base, H, rear - 0.09], [s * roof, top, B - 0.08], 0.113, 0.106, paint, 3, 5)
      for (let z of suv ? [0.11, 1.21] : [sport ? 0.157 : 0.045])
        b.tube(
          [s * (base + 0.006), H, z],
          [s * (roof + 0.014), top, z],
          0.057,
          0.049,
          suv ? trim : paint,
          3,
          5,
        )
      b.box(s * (base + 0.013), H + 0.017, (front + rear) / 2, 0.05, 0.054, rear - front, paint, 3)
      if (suv && !heavy) b.box(s * 0.654, top + 0.112, 0.78, 0.058, 0.092, 2.6, trim)
    }
  }
  let heads = [],
    rising = CROSSFIRE && open ? new Build() : null
  if (!open) {
    const backlight = b.ii.length
    b.q([base, H, rear], [-base, H, rear], [-roof, top, B], [roof, top, B], glass, 4)
    mark('rearGlass', backlight)
    b.box(0, top + 0.015, (F + B) / 2, roof * 2 + 0.044, 0.079, B - F + 0.107, cop ? 0xcecfcc : paint, 3)
    if (cop) {
      const beacon = b.ii.length
      b.box(0, top + 0.129, 0, 1.48, 0.113, 0.335, trim)
      for (let s of [-1, 1]) {
        b.box(s * 0.441, top + 0.211, 0, 0.588, 0.146, 0.32, s < 0 ? 0xff1912 : 0x154bff, s < 0 ? 10 : 11)
        b.box(
          s * 0.441,
          top + 0.287,
          0,
          0.553,
          0.019,
          0.282,
          s < 0 ? 0xe92c19 : 0x224cfc,
          s < 0 ? 10 : 11,
        )
      }
      mark('bar', beacon)
      b.tube([0.65, 0.99, 2.06], [0.693, 1.993, 2.222], 0.018, 0.008, rubber)
      b.box(0, 0.54, -L - 0.122, 1.13, 0.08, 0.083, rubber)
      for (let s of [-1, 1]) b.box(0.451 * s, 0.553, -L - 0.104, 0.078, 0.591, 0.099, rubber)
    } else if (taxi) b.box(0, top + 0.172, 0, 0.742, 0.24, 0.273, 0xe5d08e)
  } else {
    b.box(0, 1.033, 0.039, 1.66, 0.059, 1.872, 0x221718)
    b.box(0, 1.077, -0.633, 1.62, 0.095, 0.26, 0x433636)
    b.box(0, 1.07, 0.749, 1.625, 0.132, 0.245, 0x8e6e56, 20)
    // The open cabin has a padded bench, a recessed dash, door cards, and a mirror.
    for (let j = -6; j <= 6; j++) {
      let x = 0.121 * j
      b.tube([x, 1.136, 0.632], [x, 1.136, 0.866], 0.063, 0.059, 0xad8969, 20, 7, 0.86)
    }
    for (let j of [-1, 1]) {
      b.box(j * 0.793, 1.106, 0.068, 0.07, 0.119, 1.214, 0x574337, 20)
      b.box(j * 0.759, 1.13, 0.094, 0.031, 0.031, 0.306, 0xb8a692, 8)
      b.box(j * 0.656, 1.179, -0.528, 0.223, 0.055, 0.024, rubber)
      for (let i = 0; i < 3; i++)
        b.box(j * 0.656, 1.159 + i * 0.016, -0.517, 0.194, 0.005, 0.007, 0x736969, 8)
    }
    // Instruments sit below the line of the windscreen.
    for (let i = 0; i < 4; i++) {
      let x = -0.584 + i * 0.104
      b.tube([x, 1.171, -0.455], [x, 1.171, -0.448], 0.034, 0.03, 0xff8c4c, 30, 8)
    }
    b.box(0, 1.16, -0.554, 1.519, 0.114, 0.182, 0x4c3933, 20)
    b.tube([0, 1.447, -0.513], [0, 1.389, -0.45], 0.013, 0.012, trim, 8, 5)
    b.box(0, 1.388, -0.449, 0.238, 0.074, 0.044, trim)
    b.box(0, 1.388, -0.423, 0.203, 0.059, 0.009, 0x656766, 8)
    b.tube([-0.416, 1.18, -0.571], [-0.416, 1.213, -0.345], 0.057, 0.039, trim, 20, 7)
    b.box(-0.416, 1.212, -0.344, 0.315, 0.033, 0.029, trim)
    b.box(-0.416, 1.212, -0.327, 0.101, 0.058, 0.038, 0x4a3934)
    b.tube([-0.416, 1.212, -0.339], [-0.416, 1.076, -0.403], 0.021, 0.021, trim, 0, 5)
    b.box(0, 1.081, -0.045, 0.18, 0.082, 0.558, 0x654839, 20)
    b.tube([0, 1.117, -0.225], [0, 1.237, -0.254], 0.009, 0.009, chrome, 8, 5)
    b.tube([0, 1.224, -0.251], [0, 1.26, -0.258], 0.024, 0.034, trim, 0, 7)
    for (let s of [-1, 1]) {
      let x = s * 0.416
      b.box(s * 0.887, 1.024, 0.032, 0.016, 0.041, 2.047, 0x3c2722)
      b.box(s * 0.849, 1.048, 0.06, 0.091, 0.074, 2.119, chrome, 8)
      cabin(b, s, x, s > 0 ? rising : null)
      heads.push(passengerHead(s < 0 ? 0 : 1))
    }
    b.box(0, 1.072, 1.018, 1.717, 0.113, 0.289, trim)
    for (let j = 0; j < 3; j++) b.box(0, 1.124, 0.931 + j * 0.086, 1.61, 0.047, 0.028, 0x4c3a36)
    for (let j = 0; j < 10; j++) {
      let p = (i) => [
        -0.416 + 0.165 * cos(i * 0.62832),
        1.211 + 0.14 * sin(i * 0.62832),
        -0.345 + 0.07 * sin(i * 0.62832),
      ]
      b.tube(p(j), p(j + 1), 0.021, 0.021, trim, 0, 4)
    }
  }
  if (heavy || unit) equipment(b, heavy, W, L, H, top, paint)
  let wh = new Build()
  wh.tube([-0.126, 0, 0], [0.126, 0, 0], r, r, rubber, 0, 14)
  for (let s of [-1, 1]) {
    wh.tube([s * 0.125, 0, 0], [s * 0.15, 0, 0], r, 0.914 * r, 0x222023, 0, 14)
    wh.tube([s * 0.149, 0, 0], [s * 0.16, 0, 0], r * 0.69, r * 0.65, cop ? 0x656163 : 0xc4beb0, 8, 12)
    wh.tube([s * 0.159, 0, 0], [s * 0.162, 0, 0], r * 0.564, r * 0.56, 0x6d6b67, 8, 12)
    wh.tube([s * 0.157, 0, 0], [s * 0.181, 0, 0], r * 0.25, r * 0.243, chrome, 8, 8)
    for (let j = 0; j < 6; j++) {
      let y = cos((TAU * j) / 6) * r * 0.456,
        z = sin((TAU * j) / 6) * r * 0.456
      wh.tube(
        [s * 0.174, y * 0.386, z * 0.386],
        [s * 0.187, y * 0.386, z * 0.386],
        0.012,
        0.012,
        trim,
        0,
        5,
      )
      wh.tube([s * 0.16, y, z], [s * 0.17, y, z], r * 0.132, r * 0.132, rubber, 0, 5)
    }
  }
  const def = { panels, geo: b.geo(), wh: wh.geo(), r, A, W, L, heads, torso: rising?.geo() }
  carCache.set(key, def)
  return def
}
export function car(type, paint, parent = scene) {
  let root = group(parent),
    d = body(type, paint),
    shell = mesh(d.geo, root),
    wheels = [],
    heads = []
  for (let s of [-1, 1])
    for (let end of [-1, 1]) {
      let w = mesh(d.wh, root)
      if (type === 'armor') w.scale.x = 1.59
      w.position.set(s * (d.W - 0.098), d.r, end * d.A)
      w.rotation.order = 'YXZ'
      wheels.push(w)
    }
  d.heads.forEach((g, i) => {
    let h = mesh(g, shell)
    h.position.set(i ? 0.416 : -0.416, 1.463, 0.031)
    h.scale.setScalar(1.106)
    h.breeze = windRig(h, i)
    heads.push(h)
  })
  return {
    root,
    shell,
    wheels,
    ...d,
    rider: CROSSFIRE && d.torso ? passenger(shell, d.torso, heads[1]) : null,
    heads,
    x: 0,
    z: 0,
    a: 0,
    v: 0,
    spin: 0,
    kick: 0,
    steer: 0,
    roll: 0,
    pitch: 0,
    type,
    paint,
  }
}
export function present(c, dt, t) {
  c.root.position.set(c.x, c.y || 0, c.z)
  if (CROSSFIRE) c.root.rotation.set(0, -c.a, c.bank || 0, 'YXZ')
  else c.root.rotation.y = -c.a
  const age = c.recoil ? (c.recoil.age += dt) : 2
  if (age > 0.52) c.recoil = null
  const wave = c.recoil ? sin(26 * age) * Math.exp(-age * 8.4) : 0
  const nose = wave * (c.recoil?.fore || 0),
    lean = wave * (c.recoil?.side || 0)
  c.shell.rotation.z = c.roll - lean * 0.154
  c.shell.rotation.x = c.pitch + nose * 0.108
  c.shell.position.y = c.kick * 0.071 * sin(t * 37) + abs(wave) * 0.124 * (c.recoil?.amount || 0)
  c.spin -= (dt * c.v) / c.r
  c.wheels.forEach((w, i) => {
    w.rotation.x = c.spin
    w.rotation.y = i % 2 ? 0 : -c.steer * 0.463
  })
  c.heads.forEach((h, i) => {
    if (i === 1 && c.rider) {
      c.rider.pose(c, dt, t, nose, lean)
      return
    }
    h.rotation.y =
      -c.steer * (i ? 0.54 : 0.39) + 0.061 * sin(t * 3 + i) + (i ? 1.31 * max(0, cos(t * 1.24)) ** 12 : 0)
    h.rotation.z = lean * 0.14 + c.roll * 1.56 + 0.047 * sin(t * 1.51 + i)
    h.rotation.x = 0.071 * sin(t * 1.32 + i) - c.pitch * 2 - 0.21 * nose
    h.position.y = 1.464 + sin(t * 5 + i) * 0.005 + c.kick * 0.009
    h.breeze(dt, t, c, h.rotation.y)
  })
}
// Buckle the impacted end of the actual car mesh. Cached originals survive for reuse.
const damageCache = new WeakMap()
export function buckle(c, end, side, severity = 1) {
  let tag = end * 10 + side + 100 * severity,
    cache = damageCache.get(c.geo)
  if (!cache) {
    cache = new Map()
    damageCache.set(c.geo, cache)
  }
  if (!cache.has(tag)) {
    let g = c.geo.clone(),
      p = g.getAttribute('position'),
      color = g.getAttribute('tint'),
      kind = g.getAttribute('kind')
    for (let i = 0; i < p.count; i++) {
      let x = p.getX(i),
        y = p.getY(i),
        z = p.getZ(i),
        f = clamp((end * z - 1.042) / 1.304),
        bias = clamp(0.83 + x * side * 0.31)
      // The damaged shell keeps the glass lenses but loses power to the lights.
      if (
        (severity === 1 || (severity > 0.5 && kind.getX(i) === 28 && x * side > 0)) &&
        [10, 11, 12, 28, 29, 30].includes(kind.getX(i))
      ) {
        kind.setX(i, 4)
        color.setXYZ(i, color.getX(i) * 0.35, color.getY(i) * 0.35, color.getZ(i) * 0.35)
      }
      let dent = f * bias * severity
      if (dent <= 0) continue
      let crease = (sin(11 * x + z) + sin(8 * z + 4 * x)) * 0.053
      p.setXYZ(
        i,
        x - dent * side * 0.14 + crease * dent,
        y + (0.24 + crease) * dent + 0.18 * sin(f * PI) * bias * severity,
        z - end * (0.52 + crease) * dent,
      )
      color.setXYZ(
        i,
        color.getX(i) * (1 - dent * 0.64),
        color.getY(i) * (1 - dent * 0.64),
        color.getZ(i) * (1 - dent * 0.62),
      )
    }
    cache.set(tag, g)
  }
  if (CROSSFIRE && c.ownShell) {
    c.shell.geometry.dispose()
    c.ownShell = false
  }
  c.shell.geometry = cache.get(tag)
  if (CROSSFIRE && c.missing?.size) {
    uniqueShell(c)
    for (const name of c.missing) hide(c, name)
  }
  if (severity === 1) c.wheels[(end < 0 ? 0 : 1) + (side > 0 ? 2 : 0)].visible = false
}
function uniqueShell(c) {
  if (c.ownShell) return
  c.shell.geometry = c.shell.geometry.clone()
  c.ownShell = true
}
function hide(c, name) {
  const idx = c.shell.geometry.index
  for (const [a, b] of c.panels[name]) idx.array.fill(0, a, b)
  idx.needsUpdate = true
}
export function unbolt(c, name) {
  if (!c.panels[name] || c.missing?.has(name)) return false
  uniqueShell(c)
  ;(c.missing ??= new Set()).add(name)
  hide(c, name)
  return true
}
export function restore(c) {
  if (CROSSFIRE) {
    if (c.ownShell) c.shell.geometry.dispose()
    c.ownShell = false
    c.missing?.clear()
    c.spinHit = c.kickX = c.kickZ = c.rebound = c.clearance = c.wallDelay = c.rollRate = 0
    c.breakEnd = c.breakSide = 0
  }
  c.shell.geometry = c.geo
  for (let w of c.wheels) w.visible = true
}

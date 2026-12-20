// The grille crew rides on the sprung body. Only the fixtures move with
// the radiator without lag. Loose fabric, the face and the harness trail it.
import { Build, group, mesh, sin, cos, TAU, clamp } from './core.js'
import { bar, skull, signs, coal, tire, black, bone, brass, steel, chrome, rust } from './hardware.js'

const outfits = {
  nux: [0x78503a, 0xd6a278, 0xe94716, 1.0, 0.49, 0],
  bones: [0x312e2c, 0xcba07c, 0xe1c491, 0.96, 0.54, 1.1],
  dodge: [0x9f391a, 0x8f543b, 0x272023, 0.99, 0.53, 2.3],
  big: [0x453d35, 0xc99165, 0xdf581d, 1.12, 1.58, 3.7],
}
const cache = new Map()
function link(b, x, y, z, width, rise, turn) {
  const p = (a) => [x + width * sin(a), y + rise * cos(a), z + turn * sin(a)]
  for (let j = 0; j < 6; j++)
    bar(b, p((j * TAU) / 6), p(((j + 1) * TAU) / 6), 0.014, j < 3 ? chrome : steel, 8, 4)
}
// Reuse the same interlocking links on both cuffs. Their local origin
// is the top shackle, so the whole strand can lag a turn without slipping.
const chain = new Build()
for (let i = 0; i < 7; ++i)
  link(chain, 0, -i * 0.093, 0.008 * sin(i * 1.62), i % 2 ? 0.019 : 0.048, 0.064, i % 2 ? 0.047 : 0)
const strand = chain.geo()

function rackModel(id) {
  if (cache.has(id)) return cache.get(id)
  const [coat, skin, cloth] = outfits[id]
  const fixed = new Build(),
    suit = new Build(),
    face = new Build(),
    rag = new Build()
  const pants = 0x3a3531
  fixed.box(0, 0.012, 0, 1.09, 0.074, 0.32, steel, 3)
  fixed.box(0, 0.83, 0.22, 0.1, 1.68, 0.1, coal, 3)
  fixed.box(0, 1.23, 0.2, 1.56, 0.085, 0.099, steel, 8)
  suit.tube([0, 0.77, 0], [0, 0.96, 0.01], 0.206, 0.17, pants, 3, 8, 0.68)
  suit.tube([0, 0.89, 0], [0, 1.36, -0.018], 0.168, 0.278, coat, 3, 8, 0.68)
  suit.tube([0, 1.345, -0.018], [0, 1.48, -0.007], 0.273, 0.116, coat, 3, 8, 0.67)
  suit.tube([0, 0.888, 0], [0, 0.982, 0], 0.196, 0.19, tire, 0, 8, 0.84)
  suit.box(0, 0.929, -0.153, 0.11, 0.07, 0.028, brass, 8)
  suit.tube([0, 1.4, -0.013], [0, 1.56, -0.048], 0.127, 0.087, cloth, 3, 7)
  for (const s of signs) {
    const cuff = [s * 0.635, 1.264, 0.006]
    bar(fixed, [s * 0.467, 0.008, 0.27], [s * 0.71, 1.34, 0.212], 0.046, steel)
    bar(fixed, [s * 0.716, 1.324, 0.218], [s * 0.616, 0.71, 0.91], 0.034, rust, 3)
    fixed.box(s * 0.675, 1.225, 0.114, 0.122, 0.11, 0.14, brass, 8)
    const knee = [s * 0.23, 0.485, -0.17 - (s > 0 ? 0.045 : 0)],
      ankle = [s * 0.32, 0.13, 0]
    suit.tube([s * 0.114, 0.82, 0.013], knee, 0.128, 0.102, pants, 3, 7)
    suit.tube(knee, ankle, 0.094, 0.07, coal, 0, 7)
    suit.tube([s * 0.245, 0.439, knee[2]], [s * 0.299, 0.221, -0.062], 0.103, 0.088, 0x675344, 3, 6)
    suit.box(s * 0.32, 0.103, -0.063, 0.16, 0.148, 0.32, black)
    suit.box(s * 0.32, 0.059, -0.082, 0.176, 0.056, 0.346, steel, 3)
    suit.box(knee[0], knee[1], knee[2] - 0.078, 0.16, 0.16, 0.074, steel, 8)
    // Worn crossing leather straps and three bright buckles.
    bar(suit, [s * 0.199, 1.426, -0.138], [-s * 0.144, 1.02, -0.134], 0.034, black, 0)
    suit.box(s * 0.157, 1.38, -0.171, 0.076, 0.061, 0.029, chrome, 8)
    suit.tube([s * 0.208, 1.34, 0], [s * 0.391, 1.14, -0.076], 0.117, 0.081, coat, 3, 7)
    suit.tube([s * 0.376, 1.15, -0.071], cuff, 0.086, 0.05, skin, 0, 7)
    suit.tube([s * 0.489, 1.208, -0.047], [s * 0.572, 1.238, -0.015], 0.084, 0.08, tire, 3, 7)
    suit.tube([s * 0.555, 1.23, -0.026], cuff, 0.081, 0.069, chrome, 8, 7)
    suit.tube(cuff, [s * 0.717, 1.303, -0.011], 0.065, 0.05, skin, 0, 6)
    face.tube([s * 0.071, 0.164, -0.111], [s * 0.071, 0.163, -0.156], 0.066, 0.063, black, 0, 8)
    face.tube([s * 0.071, 0.163, -0.154], [s * 0.071, 0.163, -0.172], 0.046, 0.041, 0xe0a655, 8, 7)
    bar(face, [s * 0.138, 0.169, -0.087], [s * 0.127, 0.164, 0.084], 0.027, coal, 0)
    bar(face, [s * 0.116, 0.125, -0.084], [s * 0.078, 0.037, -0.178], 0.026, steel)
  }
  face.tube([0, 0.008, -0.026], [0, 0.181, 0], 0.109, 0.153, skin, 0, 9, 1.08)
  face.tube([0, 0.17, 0], [0, 0.296, 0.017], 0.159, 0.122, coat, 3, 9, 1.06)
  face.tube([0, 0.287, 0.017], [0, 0.326, 0.04], 0.126, 0.063, coat, 3, 8)
  for (let j = -2; j <= 2; j++)
    bar(face, [j * 0.035, 0.117, -0.159], [j * 0.036, 0.02, -0.167], 0.012, chrome)
  bar(face, [-0.105, 0.024, -0.173], [0.105, 0.024, -0.173], 0.016, brass)
  if (id === 'bones' || id === 'big')
    for (let i = 0; i < 5; i++)
      face.tube(
        [0, 0.26, i * 0.05 - 0.075],
        [0.032 * sin(i), 0.427 + 0.028 * i, i * 0.073],
        0.052,
        0.01,
        bone,
        3,
        5,
      )
  for (let i = 0; i < 5; i++)
    rag.tube(
      [0.071 * i, 0.044 * sin(i), 0.187 * i],
      [0.071 * (i + 1), 0.044 * sin(i + 1), 0.187 * (i + 1)],
      0.109 - i * 0.017,
      0.092 - i * 0.017,
      cloth,
      3,
      5,
      0.38,
    )
  const parts = [fixed, suit, face, rag].map((b) => b.geo())
  cache.set(id, parts)
  return parts
}

export function grilleCrew(c) {
  if (!outfits[c.id]) return
  const [, , , scale, y, phase] = outfits[c.id]
  const root = group(c.shell)
  root.name = 'Grille crew'
  root.scale.setScalar(scale)
  root.position.set(0, y, -c.L - 0.326)
  const [rack, coat, mask, fabric] = rackModel(c.id)
  mesh(rack, root)
  const suit = mesh(coat, root),
    face = mesh(mask, suit),
    scarf = mesh(fabric, suit)
  const loops = signs.map((side) => {
    const m = mesh(strand, suit)
    m.name = 'Cuff links'
    m.position.set(0.626 * side, 1.246, -0.037)
    return m
  })
  face.position.set(0, 1.46, -0.046)
  scarf.position.set(0.122, 1.431, 0.054)
  return (t, steer) => {
    root.visible = !c.dead
    if (!root.visible) return
    const u = t + phase,
      road = c.traveled * 0.91 + phase,
      gust = clamp(c.v / 23)
    const jolt = clamp(c.bounce * 2 + c.kick * 0.034, -0.16, 0.16)
    suit.rotation.x = 0.018 * sin(road) - 0.025 - jolt * 0.28
    suit.rotation.z = 0.013 * cos(road * 0.81) - 0.012 * steer
    face.rotation.set(
      -0.065 + 0.085 * sin(u * 3.2) + 0.046 * sin(road - 0.82) - jolt,
      0.29 * sin(u * 1.49) + 0.109 * sin(u * 3.8) - 0.18 * steer,
      0.092 * cos(road * 0.52) - c.bank * 0.45,
    )
    for (let i = 0; i < loops.length; i++) {
      loops[i].rotation.set(
        0.063 + 0.108 * sin(road * 0.54 + i) + jolt,
        0.37 * sin(u * 5.7 + i),
        0.16 * sin(u * 6.7 + i * 0.78) - steer * 0.45 - c.bank,
      )
    }
    scarf.rotation.set(
      0.38 - 0.52 * gust + 0.12 * sin(u * 17),
      0.74 + 0.21 * sin(u * 9) - 0.58 * steer,
      0.48 * sin(u * 13),
    )
  }
}

// The stern lookout braces against the hatch, then pumps a salvaged wheel
// overhead in four-beat phrases. Both hands stay on the rotating rim.
function lookoutModel() {
  const body = new Build(),
    wheel = new Build(),
    arm = new Build()
  body.tube([0, 0, 0], [0, 0.62, 0], 0.167, 0.285, 0xd3b295, 3, 8, 0.68)
  body.tube([0, 0.59, 0], [0, 0.729, 0], 0.277, 0.09, 0xc8a286, 3, 8, 0.75)
  body.tube([0, 0.704, 0], [0, 0.88, 0], 0.091, 0.149, bone, 3, 8)
  body.tube([0, 0.88, 0], [0, 1.007, 0.02], 0.15, 0.094, bone, 3, 8)
  body.tube([0, 0.814, 0], [0, 0.927, 0], 0.16, 0.158, black, 0, 8)
  body.tube([0, -0.112, 0], [0, 0.182, 0], 0.212, 0.197, coal, 3, 8)
  for (const s of signs) {
    bar(body, [s * 0.209, 0.633, -0.151], [-s * 0.11, 0.166, -0.145], 0.036, tire, 3)
    bar(body, [s * 0.209, 0.633, 0.151], [-s * 0.11, 0.166, 0.145], 0.036, tire, 3)
    body.tube([s * 0.143, 0.045, 0], [s * 0.309, -0.298, -0.103], 0.136, 0.119, 0x493632, 3)
    body.tube([s * 0.312, -0.29, -0.103], [s * 0.268, -0.613, 0.07], 0.116, 0.079, black, 3)
    body.box(s * 0.267, -0.603, 0, 0.19, 0.156, 0.351, coal)
    body.box(s * 0.066, 0.872, -0.152, 0.066, 0.026, 0.019, chrome, 8)
    wheel.tube([s * 0.322, 0, 0], [s * 0.365, 0.016, 0], 0.087, 0.076, bone, 3, 6)
  }
  const point = (i) => [0.342 * cos((i * TAU) / 20), 0.342 * sin((i * TAU) / 20), 0]
  for (let i = 0; i < 20; i++) {
    bar(wheel, point(i), point(i + 1), 0.037, i % 5 === 0 ? brass : tire, 3)
    if (i % 5 === 0) bar(wheel, [0, 0, 0], point(i), 0.029, chrome)
  }
  for (const side of signs) skull(wheel, 0, 0, side * 0.056, 0.143, side)
  arm.tube([0, 0, 0], [0, 0.78, 0], 0.088, 0.068, 0xd3b295, 3, 7)
  arm.tube([0, 0.758, 0], [0, 1, 0], 0.076, 0.069, coal, 3, 6)
  return [body, wheel, arm].map((p) => p.geo())
}
const [bodyGeo, wheelGeo, armGeo] = lookoutModel()
export function salute(c) {
  if (!c.bed) return
  const body = mesh(bodyGeo, c.tank)
  body.name = 'Wheel salute'
  body.position.set(0, 4.267, c.trailer.L * 0.64)
  body.rotation.y = Math.PI
  const wheel = mesh(wheelGeo, body)
  const arms = signs.map((s) => [s, mesh(armGeo, body), mesh(armGeo, body)])
  function limb(m, x, y, z, a, b, d) {
    m.position.set(x, y, z)
    m.scale.y = Math.hypot(a - x, b - y, d - z)
    m.rotation.set(Math.atan2(d - z, b - y), 0, -Math.asin((a - x) / m.scale.y))
  }
  return (t) => {
    body.visible = !c.dead
    if (!body.visible) return
    const beat = (t * 160) / 60 + (c.id === 'rig' ? 0 : 2)
    const wave = 0.5 + 0.5 * cos((beat * TAU) / 4),
      lift = wave * wave * (3 - 2 * wave)
    body.rotation.x = 0.071 * sin(beat * TAU) - 0.067
    body.rotation.z = 0.113 * sin((beat * TAU) / 8) + 0.163 * c.bank
    const y = 0.737 + lift * 0.626,
      z = -0.532 + 0.369 * lift,
      a = 0.294 * sin((beat * TAU) / 2)
    wheel.rotation.z = a
    wheel.position.set(0, y, z)
    for (const [s, upper, lower] of arms) {
      const x = s * 0.342 * cos(a),
        h = y + s * 0.342 * sin(a)
      const ex = s * (0.534 - 0.172 * lift),
        ey = 0.544 + 0.483 * lift + s * 0.04 * sin(a),
        ez = -0.184 - 0.026 * lift
      limb(upper, s * 0.209, 0.605, 0, ex, ey, ez)
      limb(lower, ex, ey, ez, x, h, z)
    }
  }
}

import { T, uni, Build, mesh, scene, mat, TAU, sin, cos, atan2, abs, hypot, clamp } from './core.js'
// The playable ridges stay fixed in world space. Keep this profile in
// sync with ridge() in ink.js. Only the distant skyline follows the camera.
function ridge(x, z) {
  const t = clamp((hypot(x, z) - 28) / 59)
  if (!t) return 0
  const a = 0.034 * x - 0.041 * z + 0.65 * sin(0.026 * x + 0.015 * z)
  const b = 0.025 * x + 0.031 * z + 0.75 * cos(0.019 * x - 0.018 * z)
  return (
    t *
    t *
    (3 - 2 * t) *
    (5.55 * sin(a - 1.72) + 1.07 * sin(2 * a - 2.11) + 3.8 * cos(b - 0.3) + 1.31 * sin(0.049 * x + 0.014 * z))
  )
}
export const level = (x, z) =>
  ridge(x, z) +
  0.52 * sin(0.106 * x + 0.087 * z) +
  0.39 * cos(0.146 * z - 0.049 * x) +
  0.18 * sin(0.209 * x - 0.135 * z)
// Normalized distance in the same rotated frame as the cut in the dune shader.
export const bowlWidth = 6.8,
  bowlLength = 11.6
export function pitRadius(x, z) {
  const q = uni.basin.value
  if (q.z === 0 && q.w === 0) return Infinity
  x -= q.x
  z -= q.y
  return hypot((x * q.z + z * q.w) / bowlWidth, (z * q.z - x * q.w) / bowlLength)
}
export function looseFloor(x, z) {
  const r = pitRadius(x, z)
  if (r >= 1 || !uni.breach.value.z) return level(x, z)
  const b = uni.basin.value,
    q = uni.breach.value
  const dx = x - b.x,
    dz = z - b.y
  const u = (dx * b.z + dz * b.w) / bowlWidth - q.x,
    v = (dz * b.z - dx * b.w) / bowlLength - q.y
  const front = q.z * 2.64 - hypot(u, v) + 0.22 * (u * sin(q.w) - v * cos(q.w))
  return level(x, z) - 8.14 * clamp((1 - r) * 3.9) * clamp(front * 3.2)
}
let focusX = 0,
  focusZ = 0
export function focus(h) {
  focusX = h.x
  focusZ = h.z
}
export function roadless(x, z) {
  let r = hypot(x - focusX, z - focusZ)
  if (r <= 112) return level(x, z)
  const t = clamp((r - 112) / 92),
    u = 0.046 * z + 0.013 * x + 1.24 * sin(0.033 * x - 0.007 * z),
    v = 0.024 * x - 0.036 * z + 0.78 * sin(0.043 * z)
  return (
    level(x, z) +
    t *
      t *
      (3 - 2 * t) *
      (6.4 +
        8.37 * (sin(u) + 0.28 * sin(2 * u + 0.7)) +
        6.17 * (sin(v) - 0.31 * abs(sin(v + 0.45))) +
        2.7 * cos(x * 0.066 + z * 0.015))
  )
}
export function surface(c, height = roadless) {
  const x = c.x,
    z = c.z,
    dx = sin(c.a),
    dz = -cos(c.a)
  const axle = c.L * 0.72
  const fore = height(x + dx * axle, z + dz * axle)
  const aft = height(x - dx * axle, z - dz * axle)
  const lateral = (height(x - dz * c.W, z + dx * c.W) - height(x + dz * c.W, z - dx * c.W)) / (2 * c.W)
  c.slope = atan2(fore - aft, 2 * axle)
  c.cross = atan2(lateral * cos(c.slope), 1)
  c.y = (fore + aft) * 0.5 + 0.012
}
export function sand() {
  const sphere = new T.SphereGeometry(540, 32, 20),
    n = sphere.getAttribute('position').count
  sphere.setAttribute('kind', new T.BufferAttribute(new Float32Array(n).fill(69), 1))
  sphere.setAttribute('tint', new T.BufferAttribute(new Float32Array(n * 3), 3))
  const sky = mesh(sphere, scene)
  sky.layers.set(3)
  // Concentric rings keep finely tessellated slopes under the wheels.
  const b = new Build()
  let prev
  for (let r = 0; r <= 495; r += r < 30 ? 1.75 : r < 94 ? 2.8 : r < 220 ? 5.7 : 11) {
    const ring = []
    for (let j = 0; j < 136; j++) {
      let a = (TAU * j) / 136
      ring.push([r * sin(a), 0, r * cos(a)])
    }
    if (prev)
      for (let j = 0; j < 136; j++) {
        let k = (j + 1) % 136
        b.q(prev[j], ring[j], ring[k], prev[k], 0x957673, 63)
      }
    prev = ring
  }
  const ground = b.done(scene)
  ground.frustumCulled = false
  ground.layers.set(3)
  const cut = new Build()
  for (let [x, y, x1, y1] of [
    [-0.5, 0.015, -0.42, 0.038],
    [-0.42, 0.038, -0.33, 0.011],
    [-0.33, 0.011, 0.33, 0.009],
    [0.33, 0.009, 0.411, 0.036],
    [0.411, 0.036, 0.5, 0.015],
  ])
    cut.q([x, y, -0.52], [x, y, 0.52], [x1, y1, 0.52], [x1, y1, -0.52], x === -0.33 ? 0x8b6143 : 0xf9c483, 76)
  for (let i = 0; i < 5; i++) cut.box(0, 0.013, -0.404 + 0.201 * i, 0.754, 0.005, 0.032, 0xcd8f4e, 76)
  const grooves = new T.InstancedMesh(cut.geo(), mat, 820),
    p = new T.Object3D()
  scene.add(grooves)
  grooves.frustumCulled = false
  grooves.layers.set(3)
  const history = new Map(),
    points = []
  return function update(h, vehicles, active) {
    ground.position.set(h.x, 0, h.z)
    sky.position.copy(ground.position)
    if (!active) {
      history.clear()
      points.length = 0
    }
    if (active)
      for (const c of vehicles) {
        if (c.dead || (c.owner || c).pin || (c.owner || c).clearance > 0.14) {
          history.delete(c)
          continue
        }
        let w = c.W * 0.784,
          k = c.L * 0.64
        for (const s of [-1, 1]) {
          let x = c.x - k * sin(c.a) + s * w * cos(c.a),
            z = c.z + k * cos(c.a) + s * w * sin(c.a)
          let old = history.get(c)
          if (!old) history.set(c, (old = {}))
          let a = old[s]
          if (a) {
            let d = hypot(x - a.x, z - a.z)
            if (d < 0.59) continue
            if (d < 5)
              points.push({
                x: (x + a.x) * 0.5,
                z: (z + a.z) * 0.5,
                d,
                yaw: atan2(a.x - x, a.z - z),
                // The sliding rim cuts a narrow furrow. The loaded tyres
                // plough sideways across a wider strip of soft sand.
                width: c.blowout
                  ? (s === c.blowout.side ? 0.16 : 0.38 + 0.39 * Math.min(1, c.blowout.age * 4)) * c.W
                  : 0.38 * c.W,
              })
          }
          old[s] = { x, z }
        }
      }
    if (points.length > 820) points.splice(0, points.length - 820)
    let count = 0
    for (let i = points.length - 1; i >= 0; i--) {
      let { x, z, yaw, d, width } = points[i]
      if (abs(x - h.x) + abs(z - h.z) > 45) continue
      p.position.set(x, level(x, z) + 0.017, z)
      p.rotation.y = yaw
      p.scale.set(width, 1, d)
      p.updateMatrix()
      grooves.setMatrixAt(count++, p.matrix)
    }
    grooves.count = count
    if (count) grooves.instanceMatrix.needsUpdate = true
  }
}

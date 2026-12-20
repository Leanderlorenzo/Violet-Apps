import { level } from './sand.js'
import { T, Build, mat, scene, sin, cos, PI, TAU, rng, hypot, max, min, clamp } from './core.js'

// A cluster of connected, expanding lobes. Each piece is left in world
// space at the tyre position, preserving the shape of a drift after release.
export function puff(color, kind) {
  const b = new Build()
  const rings = []
  for (let i = 0; i <= 6; i++) {
    const ring = [],
      u = (i * PI) / 6
    for (let j = 0; j < 10; j++) {
      const v = (j * TAU) / 10
      ring.push([sin(u) * cos(v), cos(u), sin(u) * sin(v)])
    }
    if (i)
      for (let j = 0; j < 10; j++)
        b.q(rings.at(-1)[j], rings.at(-1)[(j + 1) % 10], ring[(j + 1) % 10], ring[j], color, kind)
    rings.push(ring)
  }
  return b.geo()
}
function clouds(color, kind, limit) {
  const m = new T.InstancedMesh(puff(color, kind), mat, limit)
  m.frustumCulled = false
  m.instanceMatrix.setUsage(T.DynamicDrawUsage)
  m.layers.set(3)
  m.count = 0
  scene.add(m)
  return m
}
export function plume() {
  const cloudsA = clouds(0xf7d8a8, 65, 186),
    cloudsB = clouds(0xffe9c8, 66, 116)
  const pool = [],
    random = rng(6774),
    matrix = new T.Matrix4()
  const history = new Map()
  let clock = 0
  function push(c, side, width, z, primary) {
    const sn = sin(c.a),
      cs = cos(c.a),
      x = c.x - side * width * cs - z * sn,
      d = c.z - side * width * sn + z * cs
    pool.push({
      x,
      z: d,
      dir: side,
      age: 0,
      t: clock,
      life: primary ? 0.68 + random() * 0.52 : 0.44 + random() * 0.24,
      size: primary ? 0.248 + random() * 0.321 : 0.172 + random() * 0.19,
      n: random(),
      primary,
      vx: sn * 1.24 - cs * side * (0.17 + random()),
      vz: -cs * 1.24 - sn * side * (0.17 + random()),
    })
  }
  function draw(h, police, dt, slip, active) {
    if (!active) {
      history.clear()
      pool.length = 0
    }
    clock += dt
    if (active)
      for (let i = -1; i < police.length; i++) {
        const c = i === -1 ? h : police[i]
        if (
          (c.owner || c).pin ||
          (c.owner || c).clearance > 0.14 ||
          c.dead ||
          c.v < 1.26 ||
          c.post ||
          c.breaking
        )
          continue
        let o = history.get(c)
        if (!o) history.set(c, (o = { x: 1e6, z: 1e6, parity: 1 }))
        if (hypot(o.x - c.x, o.z - c.z) < (c === h ? 0.55 : 1.44)) continue
        const main = c === h
        o.x = c.x
        o.z = c.z
        o.parity *= -1
        push(c, o.parity, c.W * 0.82, c.L * 0.74, main)
        if ((main && random() > 0.19) || (slip > 0.2 && random() > 0.68))
          push(c, -o.parity, c.W * 0.82, c.L * 0.74, main)
      }
    if (history.size > 22)
      for (const c of history.keys()) if (c !== h && !police.includes(c)) history.delete(c)
    cloudsA.count = cloudsB.count = 0
    function add(m, x, y, z, r, w) {
      if (m.count >= m.instanceMatrix.count) return
      matrix.makeScale(r * w, r * 0.86, r * 1.22)
      matrix.setPosition(x, y, z)
      m.setMatrixAt(m.count++, matrix)
    }
    for (let i = pool.length - 1; i >= 0; i--) {
      const q = pool[i]
      q.age += dt
      if (q.age >= q.life) {
        pool[i] = pool.at(-1)
        pool.pop()
        continue
      }
      // Exposure on threes for the changing outline, full speed for travel.
      const v = q.age / q.life,
        phase = (Math.floor(q.age * 16 + q.n) - q.n) / 16
      const radius =
        q.size * (0.34 + 0.87 * Math.sqrt(v) + 0.18 * sin(phase * 14)) * (1 - clamp((v - 0.74) / 0.26))
      const x = q.x + q.vx * q.age + 0.55 * q.age * q.age,
        z = q.z + q.vz * q.age
      let y = level(x, z) + 0.046 + radius * 0.54 + q.age * q.age * 0.76
      add(cloudsA, x, y, z, radius, 1.11)
      if (q.primary && q.n < 0.86) {
        add(cloudsB, x + q.dir * radius * 0.61, y + radius * 0.43, z - radius * 0.38, radius * 0.73, 0.95)
        if (q.n < 0.38)
          add(cloudsA, x + q.dir * radius * 1.5, y + radius * q.n * 2, z + 0.18, radius * 0.32, 0.91)
      }
    }
    cloudsA.instanceMatrix.needsUpdate = cloudsB.instanceMatrix.needsUpdate = true
  }
  return draw
}

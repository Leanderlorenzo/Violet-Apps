import { T, scene, mesh, clamp, cos, sin, min, max, abs, hypot, exp, rng } from './core.js'
import { looseFloor } from './sand.js'
import { smoke, burst } from './effects.js'
import { bodyHit } from './audio.js'

// A component is one connected strip of indices in a vehicle's original
// builder. Keep its exact paint, UVs and folds when it leaves the chassis.
const parts = new WeakMap(),
  bits = []
let dice = rng(7816),
  ringDelay = 0
function ring(pan) {
  if (ringDelay > 0) return
  bodyHit(pan)
  ringDelay = 0.093
}
function catalogue(geo) {
  if (parts.has(geo)) return parts.get(geo)
  const ids = geo.index.array,
    pos = geo.getAttribute('position'),
    list = []
  for (let i = 0; i < ids.length; ) {
    const start = i,
      first = ids[i]
    let last = first
    do {
      last = max(last, ids[i], ids[i + 1], ids[i + 2])
      i += 3
    } while (i < ids.length && min(ids[i], ids[i + 1], ids[i + 2]) <= last)
    let l = 1e5,
      r = -l,
      b = l,
      t = r,
      k = l,
      e = r
    for (let j = first; j <= last; j++) {
      const x = pos.getX(j),
        y = pos.getY(j),
        z = pos.getZ(j)
      l = min(x, l)
      r = max(r, x)
      b = min(b, y)
      t = max(t, y)
      k = min(k, z)
      e = max(e, z)
    }
    const span = hypot(r - l, t - b, e - k)
    if (span > 0.42 && span < 3.7 && t > 0.31 && last - first >= 3)
      list.push({
        start,
        end: i,
        first,
        last,
        x: (l + r) * 0.5,
        y: (b + t) * 0.5,
        z: (k + e) * 0.5,
        span,
        area: (r - l) * (t - b) + (t - b) * (e - k) + (r - l) * (e - k),
      })
  }
  parts.set(geo, list)
  return list
}
export function restore(c) {
  for (const m of [c.shell, c.tank]) {
    if (m?.userData.source) {
      m.geometry.dispose()
      m.geometry = m.userData.source
      delete m.userData.source
    }
  }
  c.crumple = 0
  c.hubLoss = 0
}
function throwPart(body, geo, x, y, z, r, tyre, strength, stats) {
  // Keep the largest recognisable pieces during a chain reaction.
  if (bits.length >= 64) {
    const oldest = bits.findIndex((p) => !p.tyre && p.r < 0.25)
    drop(bits.splice(max(0, oldest), 1)[0])
  }
  const c = body.owner || body,
    m = mesh(geo, scene)
  const dir = Math.sign(x) || 1,
    sn = sin(body.a),
    cs = cos(body.a)
  const roll = body.owner ? 0 : c.bank,
    co = cos(roll),
    si = sin(roll),
    u = x * co - y * si
  m.rotation.set(0, -body.a, roll, 'YXZ')
  m.name = tyre ? 'Loose wheel' : 'Torn metal'
  const kick = dir * (3.35 + dice() * 5.95) * strength,
    fore = (dice() - 0.56) * 7.8 * strength
  const carry = 0.63 + dice() * 0.34
  const size = new T.Vector3()
  if (!geo.boundingBox) geo.computeBoundingBox()
  geo.boundingBox.getSize(size).multiplyScalar(0.5)
  const p = {
    m,
    r,
    tyre,
    size,
    source: c,
    age: 0,
    cool: 0,
    x: body.x + cs * u - sn * z,
    y: body.y + y * co + x * si,
    z: body.z + sn * u + cs * z,
    vx: c.dx * carry + cs * kick - sn * fore,
    vy: 2.2 + dice() * 5.3 * strength + (c.dead ? c.rise * 0.32 : 0),
    vz: c.dz * carry + sn * kick + cs * fore,
    wx: tyre ? -c.v / r : dir * (4 + 10 * dice()),
    wz: dir * (tyre ? 0.53 : 4.15 + dice() * 8),
    wy: (dice() - 0.5) * (tyre ? 1.35 : 14),
    life: tyre ? 4.7 : 3.29,
    bounces: 0,
  }
  m.position.set(p.x, p.y, p.z)
  bits.push(p)
  stats.pieces++
}
function drop(p) {
  p.m.removeFromParent()
  if (!p.tyre) p.m.geometry.dispose()
}
// Test the free part against each moving hull in its own basis.
// A high panel can land on the roof and skip back into the air.
function deflect(p, bodies, stats) {
  for (const b of bodies) {
    const car = b.owner || b
    if (car === p.source && p.age < 0.26) continue
    const dx = p.x - b.x,
      dz = p.z - b.z
    if (abs(dx) > b.L + b.W + p.r || abs(dz) > b.L + b.W + p.r) continue
    const lift = b.y + min(car.height, 3.42) + p.r - p.y
    if (lift <= 0 || p.y + p.r < b.y + 0.12) continue
    const cs = cos(b.a),
      sn = sin(b.a)
    const u = dx * cs + dz * sn,
      v = dz * cs - dx * sn,
      w = b.W + p.r - abs(u),
      l = b.L + p.r - abs(v)
    if (w < 0 || l < 0) continue
    let power = 0
    if (lift < min(w, l)) {
      p.y += lift
      power = max(0, -p.vy)
      p.vy = power * 0.47
      p.vx += (car.dx - p.vx) * 0.18
      p.vz += (car.dz - p.vz) * 0.18
    } else {
      const side = w < l,
        sign = (side ? u : v) < 0 ? -1 : 1
      const nx = sign * (side ? cs : -sn),
        nz = sign * (side ? sn : cs)
      p.x += nx * min(w, l)
      p.z += nz * min(w, l)
      power = clamp((car.dx - p.vx) * nx + (car.dz - p.vz) * nz, 0, 32)
      p.vx += nx * power * 1.44
      p.vz += nz * power * 1.44
      if (power > 2) p.vy = max(p.vy, 1.6 + power * (p.tyre ? 0.26 : 0.19))
    }
    if (power > 3 && p.cool <= 0) {
      p.cool = 0.122
      p.wx += clamp(power * 0.45, 1, 9)
      p.wz = clamp(p.wz + (u < 0 ? -1 : 1) * power * 0.58, -16, 16)
      if (!p.tyre) burst(p.x, p.y, p.z, 5, p.vx * 0.5, p.vz * 0.5)
      if (car.player && power > 8 && p.r > 0.23) ring(clamp(u * 0.5, -0.8, 0.8))
      stats.ricochets++
    }
    return
  }
}
const deltaRotation = new T.Euler(),
  up = new T.Vector3(0, 1, 0),
  normal = new T.Vector3(),
  turn = new T.Quaternion(),
  flat = new T.Quaternion()
function groundRadius(p, dt) {
  const m = p.m,
    { x, y, z } = p.size
  // Project the rotating half extents onto world up. When the last
  // bounce dies, tip the broad face down and slide along the sand.
  if (!p.tyre && p.bounces && abs(p.vy) < 1.3 && p.y - looseFloor(p.x, p.z) < 1.08) {
    normal.set(+(x <= y && x <= z), +(y < x && y <= z), +(z < x && z < y)).applyQuaternion(m.quaternion)
    if (normal.y < 0) normal.negate()
    flat.setFromUnitVectors(normal, up).multiply(m.quaternion)
    m.quaternion.slerp(flat, 1 - exp(-dt * 11))
  }
  const q = m.quaternion
  const a = abs(2 * (q.x * q.y + q.z * q.w)),
    b = abs(1 - 2 * (q.x * q.x + q.z * q.z)),
    c = abs(2 * (q.y * q.z - q.w * q.x))
  return p.tyre ? p.r * (hypot(b, c) + 0.46 * a) : max(0.035, x * a + y * b + z * c)
}
export function stepScrap(dt, h, clear = false, bodies, stats) {
  if (clear) {
    dice = rng(7816)
    ringDelay = 0
  }
  ringDelay -= dt
  for (let i = bits.length - 1; i >= 0; i--) {
    const p = bits[i]
    if (clear || (p.life -= dt) <= 0 || hypot(h.x - p.x, h.z - p.z) > 58) {
      drop(p)
      bits.splice(i, 1)
      continue
    }
    p.vy -= 17.6 * dt
    p.x += p.vx * dt
    p.z += p.vz * dt
    p.y += p.vy * dt
    p.age += dt
    p.cool -= dt
    if (bodies) deflect(p, bodies, stats)
    const m = p.m
    turn.setFromEuler(deltaRotation.set(p.wx * dt, p.wy * dt, p.wz * dt, 'YXZ'))
    m.quaternion.multiply(turn).normalize()
    const g = looseFloor(p.x, p.z) + groundRadius(p, dt)
    if (p.y <= g && p.vy <= 0) {
      const first = p.bounces === 0,
        power = -p.vy
      if (power > 2.5) {
        if (first && hypot(h.x - p.x, h.z - p.z) < 15 && p.r > 0.19)
          ring(clamp(((p.x - h.x) * cos(h.a) + (p.z - h.z) * sin(h.a)) / 7, -0.88, 0.88))
        if (!p.tyre && first) burst(p.x, g, p.z, 4, p.vx, p.vz)
        smoke(p.x, g, p.z, p.vx, p.vz)
        p.bounces++
      }
      p.y = g
      p.vy = power < 1 ? 0 : power * (p.tyre ? 0.55 : 0.33)
      const f = power > 1 ? (p.tyre ? 0.887 : 0.656) : exp(-dt * (p.tyre ? 0.86 : 4.9))
      p.vx *= f
      p.vz *= f
      p.wz *= f
      p.wy *= f
      p.wx = p.tyre ? -hypot(p.vx, p.vz) / p.r : p.wx * f
    }
    p.y = max(g, p.y)
    m.position.set(p.x, p.y, p.z)
    if (p.life < 0.27) m.scale.setScalar(clamp(p.life / 0.27))
  }
}
export function shearWheel(c, x, z, stats) {
  const wheel = c.wheels
    .filter((w) => w.m.visible && w.m.parent === c.root)
    .sort(
      (a, b) => hypot(a.m.position.x - x, a.m.position.z - z) - hypot(b.m.position.x - x, b.m.position.z - z),
    )[0]
  if (!wheel || c.track || c.hubLoss >= 2) return
  const { m, r } = wheel
  m.visible = false
  c.hubLoss++
  c.grip *= 0.76
  throwPart(c, m.geometry, m.position.x, r + 0.1, m.position.z, r, true, 1, stats)
  c.wobble = wheel.s
}
export function buckle(body, px, py, pz, force, breaks, stats) {
  const c = body.owner || body,
    m = body.owner ? c.tank : c.shell
  if (force < 0.08 || !m || (c.crumple > (c.player ? 6 : 12) && !breaks)) return
  c.crumple++
  if (!m.userData.source) {
    m.userData.source = m.geometry
    m.geometry = m.geometry.clone()
  }
  const geo = m.geometry,
    data = geo.attributes.position.data,
    idx = geo.index
  const sn = sin(body.a),
    cs = cos(body.a)
  const localX = (px - body.x) * cs + (pz - body.z) * sn,
    localZ = (pz - body.z) * cs - (px - body.x) * sn
  let x = clamp(localX, -body.W, body.W),
    y = clamp(py - body.y, 0.55, 1.9),
    z = clamp(localZ, -body.L, body.L)
  if (abs(x) + abs(z) < 0.49) {
    x = body.W * (c.lane || 1)
    z = -body.L * 0.44
  }
  const radius = 1.48 + force * 1.21
  const a = data.array
  for (let i = 0; i < a.length; i += 9) {
    const dx = a[i] - x,
      dy = a[i + 1] - y,
      dz = a[i + 2] - z
    const k = max(0, 1 - (dx * dx + 0.73 * dy * dy + dz * dz) / (radius * radius)) * force
    if (k <= 0) continue
    const fold = sin(a[i + 2] * 5.7 + a[i] * 4.7)
    a[i] += k * ((-0.301 * x) / body.W + 0.081 * fold)
    a[i + 1] += k * (0.185 * fold - 0.197 * dy + 0.035)
    a[i + 2] += k * ((-0.412 * z) / body.L + 0.114 * fold)
    // Local scraped patches break through the silver bodywork to black paint.
    if (c.id === 'razor' && a[i + 3] > 0.29 && k > 0.13 + 0.095 * fold) {
      const back = clamp((k - 0.07) * 1.98)
      for (let j = 3; j <= 5; j++) a[i + j] += (0.103 + 0.018 * (j - 3) - a[i + j]) * back
    }
    a[i + 3] *= 1 - 0.221 * k
    a[i + 4] *= 1 - 0.308 * k
    a[i + 5] *= 1 - 0.377 * k
  }
  data.needsUpdate = true
  if (!breaks) return
  const list = catalogue(m.userData.source)
  for (let n = 0; n < breaks; n++) {
    let best = body.owner ? 10 : 6,
      part
    for (let q of list) {
      if (idx.array[q.start] === idx.array[q.start + 1]) continue
      const d =
        hypot(x - q.x, y - q.y, z - q.z) +
        dice() * 0.71 -
        0.36 * q.span -
        (n % 3 === 0 ? 0.62 : 0.16) * min(3, q.area)
      if (d < best) {
        best = d
        part = q
      }
    }
    if (!part) break
    const q = part,
      b = new T.BufferGeometry()
    const v = new T.InterleavedBuffer(a.slice(q.first * 9, (q.last + 1) * 9), 9)
    for (let i = 0; i < v.array.length; i += 9) {
      v.array[i] -= q.x
      v.array[i + 1] -= q.y
      v.array[i + 2] -= q.z
    }
    for (let [name, dim, off] of [
      ['position', 3, 0],
      ['tint', 3, 3],
      ['kind', 1, 6],
      ['uv', 2, 7],
    ])
      b.setAttribute(name, new T.InterleavedBufferAttribute(v, dim, off))
    b.setIndex(Array.from(idx.array.subarray(q.start, q.end), (i) => i - q.first))
    idx.array.fill(q.first, q.start, q.end)
    idx.needsUpdate = true
    throwPart(body, b, q.x, q.y, q.z, 0.097 + 0.1 * q.span, false, 0.85 + 0.36 * force, stats)
  }
}

// Scatter real fragments of the selected model with their existing paint.
// The intact mesh stays in the pool for the next run.
export function scatter(c, stats) {
  const first = new Set(bits)
  for (let side of [-1, 1]) {
    for (let end of [-1, 1]) {
      const x = side * c.W * 0.92,
        z = end * c.L * 0.73
      buckle(c, c.x + x * cos(c.a) - z * sin(c.a), c.y + 1.14, c.z + x * sin(c.a) + z * cos(c.a), 1, 5, stats)
    }
  }
  for (const { m, r } of c.wheels) {
    if (!m.visible) continue
    const local = c.root.worldToLocal(m.getWorldPosition(new T.Vector3()))
    throwPart(c, m.geometry, local.x, local.y + 0.24, local.z, r, true, 1.81, stats)
    m.visible = false
  }
  for (const p of bits)
    if (!first.has(p)) {
      const dir = Math.atan2(p.z - c.z, p.x - c.x) + 0.91 * (dice() - 0.5)
      const speed = 6 + 9 * dice()
      p.vx = speed * cos(dir)
      p.vz = speed * sin(dir)
      p.vy = 9 + dice() * 12
      p.wz *= 1.37
    }
}

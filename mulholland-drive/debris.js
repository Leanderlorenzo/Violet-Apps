import { T, Build, scene, mesh, clamp, cos, sin, min, max, abs, hypot, exp, rng } from './core.js'
import { unbolt } from './actors.js'
import { pavement } from './spray.js'
import { burst } from './effects.js'
import { bodyHit } from './audio.js'
import { walls, lateral, along } from './city.js'

const bits = []
let dice = rng(9207),
  ringDelay = 0
function ring(side) {
  if (ringDelay > 0) return
  bodyHit(0.28, abs(side) * 0.64)
  ringDelay = 0.125
}
export function velocityX(c) {
  return c.dead ? c.dx : sin(c.a) * c.v + (c.kickX || 0)
}
export function velocityZ(c) {
  return c.dead ? c.dz : -cos(c.a) * c.v + (c.kickZ || 0)
}
export function roof(c) {
  return c.unit === 2 ? 2.05 : c.r > 0.37 ? 1.85 : 1.48
}
function floorAt(p) {
  if (p.fx === undefined || abs(p.x - p.fx) + abs(p.z - p.fz) > 0.18) {
    p.fx = p.x
    p.fz = p.z
    p.level = pavement(p.x, p.z)
  }
  return p.level
}
function wallBounce(p) {
  if (p.age < 0.045 || p.cool > 0 || p.vx * p.vx + p.vz * p.vz < 4) return
  for (const w of walls) {
    const d = lateral(w, p.x, p.z)
    if (d > p.r || d < -0.43) continue
    const u = along(w, p.x, p.z)
    if (u < 0 || u > w.len) continue
    const vn = p.vx * w.uz - p.vz * w.ux
    if (vn < 0) continue
    p.x -= w.uz * (d + p.r)
    p.z += w.ux * (d + p.r)
    p.vx -= vn * w.uz * 1.44
    p.vz += vn * w.ux * 1.44
    p.wy *= -0.53
    p.cool = 0.084
    if (vn > 6 && !p.tyre) burst(p.x, p.y, p.z, 3, p.vx, p.vz)
    return
  }
}
// Retain the folded surface, seams and lettering from this particular
// damaged shell. Removing a section never alters another car's geometry.
function detach(c, name, stats, power) {
  if (!unbolt(c, name)) return
  const source = c.shell.geometry.attributes.position.data.array
  const original = c.geo.index.array
  const out = new Build(),
    index = new Map()
  for (const [start, end] of c.panels[name]) {
    for (let j = start; j < end; j++) {
      const id = original[j]
      if (!index.has(id)) {
        index.set(id, out.a.length / 9)
        for (let k = 0; k < 9; k++) out.a.push(source[id * 9 + k])
        const offset = out.a.length - 3
        if ([10, 11, 12, 28, 29, 30].includes(out.a[offset])) out.a[offset] = 8
      }
      out.ii.push(index.get(id))
    }
  }
  const geo = out.geo()
  geo.computeBoundingBox()
  const center = geo.boundingBox.getCenter(new T.Vector3())
  const r = clamp(geo.boundingSphere.radius * 0.358, 0.07, 0.37)
  geo.translate(-center.x, -center.y, -center.z)
  throwPart(c, geo, center.x, center.y, center.z, r, false, power, stats)
}
// Fracture the actual glass quad around an off-centre point. Alternate
// thick trapezoids and fine chips pick up different streetlight glints.
function shatter(c, name, stats) {
  if (!unbolt(c, name)) return
  const pos = c.shell.geometry.attributes.position
  const index = c.geo.index.array,
    start = c.panels[name][0][0]
  const corners = [0, 1, 2, 5].map((i) => new T.Vector3().fromBufferAttribute(pos, index[start + i]))
  const mid = corners[0].clone().lerp(corners[2], 0.32 + 0.36 * dice())
  for (let i = 0; i < 4; i++) {
    const a = corners[i],
      b = corners[(i + 1) % 4]
    const crack = a.clone().lerp(b, 0.21 + dice() * 0.5)
    for (const side of [a, b]) {
      const pt = mid
        .clone()
        .add(crack)
        .add(side)
        .multiplyScalar(1 / 3)
      const local = (v) => v.clone().sub(pt).multiplyScalar(0.72).toArray()
      const p = local(side),
        q = local(crack),
        s = local(mid)
      const glass = new Build().tri(p, q, s, 0x8fa7be, 8).tube(p, q, 0.009, 0.006, 0xadbac1, 8, 3)
      throwPart(c, glass.geo(), pt.x, pt.y, pt.z, 0.068, false, 0.88, stats)
    }
  }
  stats.glass++
}
function wheel(c, end, side, stats) {
  const w = c.wheels[(end < 0 ? 0 : 1) + (side > 0 ? 2 : 0)]
  w.visible = false
  throwPart(c, w.geometry, w.position.x, c.r + 0.07, w.position.z, c.r, true, 1, stats)
}
export function peel(c, end, side, stage, stats) {
  if (stage === 1) {
    detach(c, 'mirror' + side, stats, 0.73)
    detach(c, 'light' + end + '/' + side, stats, 0.57)
  } else if (stage === 2) {
    shatter(c, end < 0 ? 'windshield' : 'rearGlass', stats)
    detach(c, 'bumper' + end, stats, 0.68)
  } else if (stage === 3) {
    wheel(c, end, side, stats)
    detach(c, 'mirror' + side, stats, 0.91)
    detach(c, 'bumper' + end, stats, 0.84)
    detach(c, 'light' + end + '/' + side, stats, 0.92)
    detach(c, 'light' + end + '/' + -side, stats, 0.72)
    shatter(c, end < 0 ? 'windshield' : 'rearGlass', stats)
    c.breakSide = side
    c.breakEnd = end
  } else if (stage === 4) {
    detach(c, end < 0 ? 'hood' : 'trunk', stats, 1.14)
    if (c.type === 'police') detach(c, 'bar', stats, 1.02)
    shatter(c, 'glass' + side, stats)
    detach(c, 'door' + side, stats, 0.92)
  } else if (stage === 5) {
    detach(c, 'mirror' + -side, stats, 0.57)
    detach(c, 'bumper' + -end, stats, 0.65)
    const w = c.wheels[(end < 0 ? 1 : 0) + (side > 0 ? 0 : 2)]
    if (w.visible) wheel(c, -end, -side, stats)
  }
}
function throwPart(c, geo, x, y, z, r, tyre, strength, stats) {
  // Keep the largest recognisable pieces during a chain reaction.
  if (bits.length >= 52) {
    const oldest = bits.findIndex((p) => !p.tyre && p.r < 0.25)
    drop(bits.splice(max(0, oldest), 1)[0])
  }
  const m = mesh(geo, scene)
  const dir = abs(x) > 0.08 ? Math.sign(x) : dice() < 0.5 ? -1 : 1,
    sn = sin(c.a),
    cs = cos(c.a)
  const roll = c.bank || 0,
    co = cos(roll),
    si = sin(roll),
    u = x * co - y * si
  m.rotation.set(0, -c.a, roll, 'YXZ')
  if (tyre && c.unit === 2) m.scale.x = 1.59
  m.name = tyre ? 'Loose wheel' : 'Torn metal'
  const kick = dir * (2.45 + dice() * 5.17) * strength,
    fore = (dice() - 0.56) * 7.8 * strength
  const carry = 0.63 + dice() * 0.34
  // Inherit tangential speed at the attachment point, especially on the
  // hood and the outside of the roof as a cruiser rolls over.
  const yaw = (c.rv || 0) * 0.78
  const banking = (c.rollRate || 0) * 0.76
  const sideVel = kick - yaw * z - banking * (y * co + x * si - 0.76)
  const lengthVel = fore + yaw * u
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
    x: c.x + cs * u - sn * z,
    y: (c.y || 0) + y * co + x * si,
    z: c.z + sn * u + cs * z,
    vx: velocityX(c) * carry + cs * sideVel - sn * lengthVel,
    vy: 1.58 + dice() * 4.86 * strength + clamp(banking * u, -3.1, 4.3) + (c.flip ? 0.82 : 0),
    vz: velocityZ(c) * carry + sn * sideVel + cs * lengthVel,
    wx: tyre ? -c.v / r : dir * (4 + 10 * dice()),
    wz: dir * (tyre ? 0.53 : 4.15 + dice() * 8),
    wy: (dice() - 0.5) * (tyre ? 1.35 : 14) - yaw,
    life: tyre ? 4.7 : 2.93,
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
    if (b === p.source && p.age < 0.26) continue
    const dx = p.x - b.x,
      dz = p.z - b.z
    if (abs(dx) > b.L + b.W + p.r || abs(dz) > b.L + b.W + p.r) continue
    const lift = (b.clearance || 0) + roof(b) + p.r - p.y
    if (lift <= 0 || p.y + p.r < (b.clearance || 0) + 0.12) continue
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
      p.vx += (velocityX(b) - p.vx) * 0.18
      p.vz += (velocityZ(b) - p.vz) * 0.18
    } else {
      const side = w < l,
        sign = (side ? u : v) < 0 ? -1 : 1
      const nx = sign * (side ? cs : -sn),
        nz = sign * (side ? sn : cs)
      p.x += nx * min(w, l)
      p.z += nz * min(w, l)
      power = clamp((velocityX(b) - p.vx) * nx + (velocityZ(b) - p.vz) * nz, 0, 32)
      p.vx += nx * power * 1.44
      p.vz += nz * power * 1.44
      if (power > 2) p.vy = max(p.vy, 1.6 + power * (p.tyre ? 0.26 : 0.19))
    }
    if (power > 3 && p.cool <= 0) {
      p.cool = 0.122
      p.wx += clamp(power * 0.45, 1, 9)
      p.wz = clamp(p.wz + (u < 0 ? -1 : 1) * power * 0.58, -16, 16)
      if (!p.tyre) burst(p.x, p.y, p.z, 5, p.vx * 0.5, p.vz * 0.5)
      if (b.type === 'hero' && power > 8 && p.r > 0.23) ring(clamp(u * 0.5, -0.8, 0.8))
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
  // bounce dies, tip the broad face down and slide along the road.
  if (!p.tyre && p.bounces && abs(p.vy) < 1.3 && p.y - floorAt(p) < 1.08) {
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
    dice = rng(9207)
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
    wallBounce(p)
    if (bodies) deflect(p, bodies, stats)
    const m = p.m
    turn.setFromEuler(deltaRotation.set(p.wx * dt, p.wy * dt, p.wz * dt, 'YXZ'))
    m.quaternion.multiply(turn).normalize()
    const g = floorAt(p) + groundRadius(p, dt)
    if (p.y <= g && p.vy <= 0) {
      const first = p.bounces === 0,
        power = -p.vy
      if (power > 2.5) {
        if (first && hypot(h.x - p.x, h.z - p.z) < 15 && p.r > 0.19)
          ring(clamp(((p.x - h.x) * cos(h.a) + (p.z - h.z) * sin(h.a)) / 7, -0.88, 0.88))
        if (!p.tyre && first && p.r > 0.13) burst(p.x, g, p.z, 4, p.vx, p.vz)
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
    if (p.life < 0.27) {
      m.scale.setScalar(clamp(p.life / 0.27))
      if (p.tyre && p.source.unit === 2) m.scale.x *= 1.59
    }
  }
}

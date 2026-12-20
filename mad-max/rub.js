// Incandescent chips scraped off the outside edge of a rolling hub.
// One bounded draw, even if the whole pack bunches up at the same time.
import { T, Build, scene, mat, cos, sin, abs, min, clamp, rng } from './core.js'
import { level } from './sand.js'
const random = rng(529),
  limit = 84
const sliver = new Build()
  .tube([0, 0, -1], [0, 0, 0.4], 0.04, 1, 0xffad39, 40, 4)
  .tube([0, 0, 0.4], [0, 0, 1], 1, 0.18, 0xfff6bb, 40, 4)
  .geo()
const streaks = new T.InstancedMesh(sliver, mat, limit)
streaks.name = 'Wheel sparks'
streaks.layers.set(3)
streaks.frustumCulled = false
streaks.count = 0
streaks.visible = false
scene.add(streaks)
const pool = Array.from({ length: limit }, () => ({ life: 0 }))
const dummy = new T.Object3D(),
  forward = new T.Vector3(0, 0, 1),
  direction = new T.Vector3()
let next = 0,
  clock = 0
let last = new WeakMap()
function brush(c, other, nx, nz, friction) {
  const owner = c.owner || c
  if ((last.get(c) ?? -1) > clock || (friction < 1.2 && abs(owner.v) < 7)) return
  const ca = cos(c.a),
    sa = sin(c.a),
    cb = cos(other.a),
    sb = sin(other.a)
  const side = ca * nx + sa * nz > 0 ? 1 : -1
  const axes = c.owner ? owner.trailer.axes : c.axes
  let best = 0.46,
    x,
    z,
    r
  for (const [along, radius, width, offset] of axes) {
    const edge = side * (offset + 0.5 * width + c.spike * 0.58)
    const wx = c.x + ca * edge - sa * along,
      wz = c.z + sa * edge + ca * along
    const dx = wx - other.x,
      dz = wz - other.z
    const end = abs(dz * cb - dx * sb) - other.L
    const gap = abs(dx * cb + dz * sb) - other.W - other.spike * 0.67
    if (end > radius * 0.8 || gap >= best) continue
    best = gap
    x = wx
    z = wz
    r = radius
  }
  if (x === undefined) return
  last.set(c, clock + 0.039 + random() * 0.042)
  const n = 3 + Math.floor(min(4, friction * 0.33) + random() * 2)
  wheelSparks(c, x, z, r, n)
}
export function wheelSparks(c, x, z, r, n) {
  const owner = c.owner || c,
    sa = sin(c.a),
    ca = cos(c.a)
  for (let i = 0; i < n; i++) {
    const p = pool[next]
    next = (next + 1) % limit
    const slip = 4 + random() * 8,
      fan = (random() - 0.5) * 6
    p.x = x
    p.z = z
    p.y = c.y + r * (1.02 + 0.7 * random())
    p.vx = owner.dx * 0.78 - sa * slip + ca * fan
    p.vz = owner.dz * 0.78 + ca * slip + sa * fan
    p.vy = 1.1 + random() * 6.8
    p.life = 0.143 + random() * 0.205
    p.width = 0.029 + 0.027 * random()
    p.length = 0.082 + 0.147 * random()
    p.sx = ca * fan - sa * slip
    p.sz = sa * fan + ca * slip
  }
}
export function scrape(a, b, nx, nz, friction) {
  brush(a, b, nx, nz, friction)
  brush(b, a, -nx, -nz, friction)
}
export function stepSparks(dt, clear) {
  clock += dt
  if (clear) last = new WeakMap()
  let count = 0
  for (const p of pool) {
    if (clear) p.life = 0
    if (p.life <= 0 || (p.life -= dt) <= 0) continue
    p.x += p.vx * dt
    p.z += p.vz * dt
    p.vy -= 28 * dt
    p.y += p.vy * dt
    const floor = level(p.x, p.z) + 0.045
    if (p.y < floor) {
      p.y = floor
      p.vy = abs(p.vy) * 0.38
      p.life = min(p.life, 0.066)
    }
    const tail = clamp(p.life * 9)
    const w = p.width * tail
    dummy.position.set(p.x, p.y, p.z)
    dummy.quaternion.setFromUnitVectors(forward, direction.set(p.sx, p.vy, p.sz).normalize())
    dummy.scale.set(w, w, p.length * tail)
    dummy.updateMatrix()
    streaks.setMatrixAt(count++, dummy.matrix)
  }
  streaks.count = count
  streaks.visible = count > 0
  if (count) streaks.instanceMatrix.needsUpdate = true
}

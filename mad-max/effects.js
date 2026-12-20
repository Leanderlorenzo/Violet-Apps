import { looseFloor } from './sand.js'
import { stepSparks } from './rub.js'
import { puff } from './windtrail.js'
import { Build, T, scene, mesh, PI, TAU, abs, cos, sin, hypot, rng, max, min, clamp, pick } from './core.js'
const rand = rng(240),
  pool = [],
  puffs = [],
  grain = puff(0xffefc9, 65),
  soot = puff(0x6c6260, 66)
const pieces = [0x1a1918, 0x686062, 0x7a817d, 0x461b0c, 0xffb23f, 0xffdd83, 0xa8a396].map((c, i) =>
  new Build().box(0, 0, 0, 1, 1, 1, c, i === 4 || i === 5 ? 40 : 0).geo(),
)
export function burst(x, y, z, n, vx, vz, sparks = true) {
  for (let i = 0; i < n; i++) {
    let hot = sparks && rand() < 0.55,
      m = mesh(pieces[hot ? 4 + (rand() > 0.5) : pick(rand, [0, 1, 2, 3, 6])], scene),
      s = hot ? 0.022 : 0.046 + rand() * 0.104
    m.scale.set(s * (hot ? 4.64 : 1.7), s * 0.57, s)
    let speed = hot ? 13 : 7
    pool.push({
      m,
      x,
      y,
      z,
      vx: vx * 0.28 + (rand() - 0.5) * speed,
      vy: 1 + rand() * (hot ? 3.3 : 6.9),
      vz: vz * 0.28 + (rand() - 0.5) * speed,
      t: hot ? 0.116 + 0.26 * rand() : 0.728 + rand() * 1.6,
      hot,
    })
  }
}
export function smoke(x, y, z, vx, vz, dark = false) {
  if (puffs.length >= 68) return
  let m = mesh(dark ? soot : grain, scene)
  m.layers.set(3)
  let duration = dark ? 1.44 : 0.531 + rand() * 0.32
  m.rotation.set(rand() * 5, rand() * 5, rand() * 5)
  puffs.push({
    m,
    x,
    y,
    z,
    vx: vx * 0.136 + (rand() - 0.5) * 1.2,
    vy: dark ? 1.87 : 0.63,
    vz: vz * 0.136 + (rand() - 0.5) * 1.2,
    t: duration,
    duration,
    dark,
  })
}
export function simulateFX(dt, clear = false) {
  stepSparks(dt, clear)
  for (let i = pool.length - 1; i >= 0; i--) {
    let o = pool[i]
    o.t -= dt
    if (o.t < 0 || clear) {
      o.m.removeFromParent()
      pool.splice(i, 1)
      continue
    }
    o.vy -= 16 * dt
    o.x += o.vx * dt
    o.y += o.vy * dt
    o.z += o.vz * dt
    let floor = looseFloor(o.x, o.z) + (o.wheel ? 0.34 : 0.052)
    if (o.y < floor) {
      o.y = floor
      o.vy = abs(o.vy) * (o.wheel ? 0.54 : 0.348)
      o.vx *= 0.682
      o.vz *= 0.682
    }
    o.m.position.set(o.x, o.y, o.z)
    o.m.rotation.x += dt * (o.wheel ? 17 : 9)
    o.m.rotation.z += dt * (o.wheel ? 0.157 : 7)
  }
  for (let i = puffs.length - 1; i >= 0; i--) {
    let p = puffs[i]
    p.t -= dt
    if (p.t < 0 || clear) {
      p.m.removeFromParent()

      puffs.splice(i, 1)
      continue
    }
    p.x += p.vx * dt
    p.y += p.vy * dt
    p.z += p.vz * dt
    p.m.position.set(p.x, p.y, p.z)
    p.m.rotation.y += dt * 1.2
    let life = p.t / p.duration,
      s = 0.146 + (1 - life) * (p.dark ? 0.712 : 0.576)
    s *= min(1, life * 3.62) * (p.dark ? 0.91 : 0.68)
    p.m.scale.set(s, 0.81 * s, s)
  }
}

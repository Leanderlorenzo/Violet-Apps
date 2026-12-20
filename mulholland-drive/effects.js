import { Build, T, scene, mesh, PI, TAU, abs, cos, sin, hypot, rng, max, min, clamp, pick } from './core.js'
const rand = rng(240),
  pool = [],
  puffs = [],
  falling = [],
  marks = [],
  grain = new T.IcosahedronGeometry(1, 0)
const jets = []
const drop = new Build().tube([0, -0.08, 0], [0, 0.09, 0], 0.037, 0.019, 0xb2c8ca, 8, 5).geo()
const pieces = [0x1a1918, 0x686062, 0x7a817d, 0x461b0c, 0xffb23f, 0xffdd83, 0xa8a396].map((c, i) =>
  new Build().box(0, 0, 0, 1, 1, 1, c, i === 4 || i === 5 ? 7 : 0).geo(),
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
export function looseWheel(c, end, side) {
  let m = mesh(c.wh, scene),
    u = cos(c.a),
    v = sin(c.a)
  pool.push({
    m,
    x: c.x + u * side - v * c.A * end,
    y: c.r,
    z: c.z + v * side + u * c.A * end,
    vx: side * u * 4.38 + v * c.v * 0.5,
    vy: 3.713,
    vz: side * v * 4.38 - u * c.v * 0.5,
    t: 2.46,
    wheel: true,
  })
  m.rotation.y = -c.a
}
export function smoke(x, y, z, vx, vz, dark = false) {
  if (puffs.length >= 68) return
  let m = mesh(
    grain,
    scene,
    new T.MeshBasicMaterial({
      transparent: true,
      color: dark ? 0x383635 : 0xeeeae6,
      depthWrite: false,
      opacity: 0,
    }),
  )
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
export function topple(o, dx, dz) {
  let m = o.model
  if (o.type === 'hydrant') jets.push({ x: o.x, z: o.z, t: 2.67, rate: 0 })
  falling.push({
    m,
    axis: new T.Vector3(dz, 0, -dx).normalize(),
    rot: m.quaternion.clone(),
    f: 0,
    v: 2.33,
    dx,
    dz,
    travel: ['bin', 'paper', 'hydrant'].includes(o.type),
    bounced: 0,
  })
  burst(o.x, 0.46, o.z, 12, dx * 6, dz * 6)
}
let previous = null
const treadMat = new T.MeshBasicMaterial({
  color: 0x535353,
  side: T.DoubleSide,
  transparent: true,
  opacity: 0.42,
  depthWrite: false,
})
export function tracks(c, t, active) {
  if (!active) {
    previous = null
    return
  }
  if (previous && hypot(previous.x - c.x, previous.z - c.z) < 0.346) return
  let wheels = [-1, 1].map((s) => [
    c.x - 1.546 * sin(c.a) + 0.872 * s * cos(c.a),
    c.z + 1.546 * cos(c.a) + 0.872 * s * sin(c.a),
  ])
  if (previous) {
    let b = new Build()
    for (let i = 0; i < 2; i++) {
      let [x, z] = wheels[i],
        [u, v] = previous.wheels[i],
        a = 0.088 * cos(c.a),
        d = 0.088 * sin(c.a),
        y = c.y + 0.032,
        Y = previous.y + 0.032
      b.q([x - a, y, z - d], [x + a, y, z + d], [u + a, Y, v + d], [u - a, Y, v - d], 0x383634)
      if (rand() > 0.31) smoke(x, y + 0.095, z, -sin(c.a), cos(c.a))
    }
    let m = mesh(b.geo(), scene, treadMat)
    marks.push({ m, t: 3.3 })
  }
  previous = { wheels, x: c.x, z: c.z, y: c.y }
}
export function simulateFX(dt, clear = false) {
  for (let i = jets.length - 1; i >= 0; i--) {
    let j = jets[i]
    j.t -= dt
    j.rate += dt
    if (j.t <= 0 || clear) {
      jets.splice(i, 1)
      continue
    }
    while (j.rate > 0.012) {
      j.rate -= 0.012
      let m = mesh(drop, scene),
        f = clamp(j.t * 1.3),
        vy = f * (5 + rand() * 4)
      pool.push({
        m,
        x: j.x,
        y: 0.144,
        z: j.z,
        vx: (rand() - 0.5) * 2.15,
        vy,
        vz: (rand() - 0.5) * 2.15,
        t: vy / 8,
        water: true,
      })
    }
  }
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
    let floor = o.wheel ? 0.34 : 0.052
    if (o.y < floor) {
      o.y = floor
      o.vy = abs(o.vy) * (o.wheel ? 0.54 : 0.348)
      o.vx *= 0.682
      o.vz *= 0.682
    }
    o.m.position.set(o.x, o.y, o.z)
    if (o.water) {
      o.m.rotation.z = -Math.atan2(o.vx, o.vy)
      continue
    }
    o.m.rotation.x += dt * (o.wheel ? 17 : 9)
    o.m.rotation.z += dt * (o.wheel ? 0.157 : 7)
  }
  for (let i = puffs.length - 1; i >= 0; i--) {
    let p = puffs[i]
    p.t -= dt
    if (p.t < 0 || clear) {
      p.m.removeFromParent()
      p.m.material.dispose()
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
    p.m.scale.set(s, 0.72 * s, s)
    p.m.material.opacity = (p.dark ? 0.41 : 0.237) * life ** 1.41
  }
  for (let i = falling.length - 1; i >= 0; i--) {
    let o = falling[i],
      m = o.m
    if (clear || !m.parent?.parent || o.bounced >= 4) {
      falling.splice(i, 1)
      continue
    }
    o.v += dt * (2.6 + 9 * sin(o.f))
    o.f += dt * o.v
    if (o.f > 1.556) {
      o.f = 1.556
      o.v *= -0.283
      o.bounced++
    }
    if (o.travel) {
      m.position.x += o.dx * dt * o.v * 0.83
      m.position.z += o.dz * dt * o.v * 0.83
    }
    m.position.y = sin(o.f) * (o.travel ? 0.38 : 0.145)
    m.quaternion.setFromAxisAngle(o.axis, o.f).multiply(o.rot)
  }
  for (let i = marks.length - 1; i >= 0; i--) {
    let p = marks[i]
    p.t -= dt
    if (p.t < 0 || clear) {
      p.m.removeFromParent()
      p.m.geometry.dispose()
      marks.splice(i, 1)
    }
  }
  if (clear) previous = null
}

// A single excavated volume in dune coordinates. The sand shader cuts the same
// ellipse used for contact. The collar overlaps the cut on both sides.
import { Build, T, mat, scene, uni, sin, cos, rng, clamp, abs, hypot, TAU, exp, mix } from './core.js'
import { level, pitRadius as radius, bowlWidth as wide, bowlLength as long } from './sand.js'
import { burst, smoke } from './effects.js'
import { bodyHit } from './audio.js'
import { trailer } from './fleet.js'

const ease = (x) => clamp(x) ** 2 * (3 - 2 * clamp(x))
function bowl() {
  const b = new Build(),
    random = rng(417),
    N = 68
  const rim = Array.from({ length: N }, (_, i) => 0.032 * sin(i * 0.649) + 0.05 * (random() - 0.5))
  const at = (a, r, y) => [wide * r * cos(a), y, long * r * sin(a)]
  let prev
  // Undercut lip, fractured shelves and the shaded floor, all true depth.
  for (const [r, y, jitter, color] of [
    [1.28, -0.54, 0.085, 0xc08349],
    [1.105, 0.12, 0.18, 0xe6a156],
    [1.021, 0.26, 0.28, 0xffc77e],
    [0.963, 0.09, 0.22, 0xc6894a],
    [0.956, -0.44, 0.32, 0x9c5d3a],
    [0.905, -0.61, 0.31, 0xeaa45c],
    [0.896, -1.47, 0.51, 0x854636],
    [0.857, -1.67, 0.38, 0xbb7646],
    [0.871, -3.02, 0.73, 0x703833],
    [0.799, -3.38, 0.53, 0x985740],
    [0.747, -5.79, 0.61, 0x582c29],
    [0.61, -7.86, 0.53, 0x482421],
    [0.32, -8.32, 0.28, 0x361d21],
    [0, -8.5, 0, 0x241923],
  ]) {
    const ring = rim.map((v, i) =>
      at((i * TAU) / N, r * (1 + v + 0.017 * (random() - 0.5)), y + jitter * (random() - 0.5)),
    )
    if (prev)
      for (let i = 0; i < N; i++) {
        const j = (i + 1) % N
        b.q(prev[i], ring[i], ring[j], prev[j], color, 82, 0.84 + random() * 0.16, 0.82 + random() * 0.18)
      }
    prev = ring
  }
  // Half-buried points. The shaft settles into the cavity as the crust breaks.
  for (let i = 0; i < 54; i++) {
    const a = i * 2.39996,
      r = 0.756 * Math.sqrt((i + 0.32) / 54)
    const q = at(a, r, -8.7)
    const p = at(a + 0.143 * (random() - 0.5), r * 1.07, 0.33 + random() * 0.57 + 0.12 * r)
    const f = (u) => q.map((v, i) => mix(v, p[i], u))
    const R = 0.215 + random() * 0.217
    b.tube(q, f(0.82), R * 1.37, R * 0.77, i % 3 ? 0x713b2d : 0x54403b, 83, 6)
    b.tube(f(0.81), f(0.87), R * 0.89, R * 0.79, 0x312328, 83, 6)
    b.tube(f(0.87), p, R * 0.94, 0.011, i % 4 ? 0xab7441 : 0xecc084, 83, 6)
  }
  for (let i = 0; i < 84; i++) {
    const a = random() * TAU,
      r = 0.98 + 0.25 * random(),
      p = at(a, r, r < 1.09 ? 0.17 : -0.06)
    const d = 0.055 + random() ** 3 * 0.336
    b.tube(
      [p[0], p[1] - 0.16, p[2]],
      [p[0] + d * 0.26, p[1] + d * 0.62, p[2]],
      d * 1.23,
      d * 0.78,
      i % 3 ? 0xd99550 : 0x99503a,
      82,
      5,
    )
  }
  const shell = b.done(scene)
  shell.name = 'Sunken basin'
  shell.frustumCulled = false
  shell.layers.set(3)
  return shell
}
// Fragments of crust tear off along the moving front and rotate as they fall.
function crust() {
  const geo = new Build()
  const lip = [
    [-0.61, 0, 0.43],
    [-0.55, 0, -0.5],
    [0.26, 0, -0.64],
    [0.69, 0, -0.12],
    [0.41, 0, 0.52],
  ]
  for (let i = 0; i < lip.length; i++) {
    const a = lip[i],
      b = lip[(i + 1) % lip.length]
    geo.tri(a, b, [0, 0.13, 0], 0xf2b460, 86)
    geo.tri(b, a, [-0.1, -0.29, 0.18], 0xb96d3a, 86)
  }
  const shards = new T.InstancedMesh(geo.geo(), mat, 32)
  shards.layers.set(3)
  shards.name = 'Sand crust'
  shards.visible = false
  shards.frustumCulled = false
  scene.add(shards)
  const pose = new T.Object3D()
  return function scatter(pit) {
    shards.visible = false
    if (!pit?.opening || pit.elapsed > 1.36) return
    let count = 0
    for (const p of pit.fragments) {
      const t = pit.elapsed - p.at * 0.46
      if (t < 0 || t > 0.85) continue
      const x = p.x + p.vx * t,
        z = p.z + p.vz * t
      pose.position.set(x, p.y + 0.63 * t - 12 * t * t, z)
      pose.rotation.set(t * p.vz * 1.4, t * 2.8, -t * p.vx * 1.4)
      const size = p.r * (1 - ease((t - 0.44) / 0.41))
      pose.scale.set(size, size * 0.78, size)
      pose.updateMatrix()
      shards.setMatrixAt(count++, pose.matrix)
    }
    shards.count = count
    shards.visible = count > 0
    if (count) shards.instanceMatrix.needsUpdate = true
  }
}
export function snags() {
  const scatter = crust(),
    shell = bowl(),
    cut = uni.basin.value,
    breach = uni.breach.value
  let pit, next, ordinal, random
  function reset() {
    pit = null
    scatter(null)
    next = 74
    ordinal = 0
    random = rng(572)
    cut.set(0, 0, 0, 0)
    breach.set(0, 0, 0, 0)
    shell.visible = false
  }
  reset()
  function lay(h, heading, distance) {
    const cs = cos(heading),
      sn = sin(heading),
      side = ordinal++ % 2 ? -1 : 1
    const u = side * (8.7 + random() * 1.5),
      v = 105 + random() * 11
    pit = { x: h.x + sn * v + cs * u, z: h.z - cs * v + sn * u, cs, sn, age: 0 }
    shell.position.set(pit.x, 0, pit.z)
    shell.rotation.y = -heading
    shell.visible = true
    cut.set(pit.x, pit.z, cs, sn)
    breach.set(0, 0, 0, 0)
    next = distance + 317 + 105 * random()
  }
  function catchEdge(c, h, stats) {
    if (c.pin || c.flight || c.clearance > 0.21 || radius(c.x, c.z) > 1.4) return
    const cs = cos(c.a),
      sn = sin(c.a),
      nose = c.L * 0.69
    const front = radius(c.x + sn * nose, c.z - cs * nose)
    if (radius(c.x, c.z) > 0.935 && front > 0.82) return
    const x = pit.x - c.x,
      z = pit.z - c.z
    const side = x * cs + z * sn > 0 ? 1 : -1
    const y = level(c.x, c.z)
    if (!pit.opening) {
      // Begin under the loaded axle and propagate in the travel direction.
      const lead = front < radius(c.x, c.z) ? nose : 0
      const ox = c.x + sn * lead - pit.x,
        oz = c.z - cs * lead - pit.z
      const angle = Math.atan2(c.dx, -c.dz) - Math.atan2(pit.sn, pit.cs)
      breach.set((ox * pit.cs + oz * pit.sn) / wide, (oz * pit.cs - ox * pit.sn) / long, 0.001, angle)
      pit.opening = true
      pit.elapsed = 0
      // Match the crest of the tearing sand in the dune shader, even
      // on a sideways slide. Loose particles inherit some of the impact.
      pit.fragments = Array.from({ length: 32 }, (_, i) => {
        const a = i * 2.39996,
          r = 0.92 * Math.sqrt((i + 1) / 32)
        const u = cos(a) * r,
          v = sin(a) * r
        const dx = u - breach.x,
          dz = v - breach.y
        const at = (hypot(dx, dz) - 0.22 * (dx * sin(angle) - dz * cos(angle)) + 0.065) / 2.64
        const x = pit.x + wide * u * pit.cs - long * v * pit.sn
        const z = pit.z + wide * u * pit.sn + long * v * pit.cs
        return {
          at,
          x,
          z,
          y: level(x, z),
          r: 0.42 + 0.61 * (0.5 + 0.5 * sin(7.6 * a)),
          vx: 0.086 * c.dx + 0.38 * (pit.x - x),
          vz: 0.086 * c.dz + 0.38 * (pit.z - z),
        }
      })
      pit.dust = pit.fragments.slice(17).sort((a, b) => b.at - a.at)
    }
    c.pin = {
      wrecked: !!c.dead,
      age: 0,
      side,
      drop: 0,
      vy: 0,
      start: y,
      roll: c.bank || 0,
      pitch: c.slope || 0,
      ground: level(pit.x, pit.z),
      yaw: side * (0.51 + abs(c.dx * cs + c.dz * sn) * 0.045),
      rearY: c.rear?.y,
      rearPitch: c.rear?.slope,
    }
    c.spent = true
    c.boost = 0
    if (c === h) stats.snags++
    else {
      if (!c.dead) stats.caught++
      c.dead = 3.6
      c.rise = 0
      c.boom = 0
      c.attack = 0
      c.blowout = null
    }
    bodyHit(0.52 * side)
    for (let i = -2; i <= 2; i++)
      smoke(c.x + sn * nose + cs * i * 0.51, y, c.z - cs * nose + sn * i * 0.51, c.dx * 0.37, c.dz * 0.37)
    burst(c.x + sn * nose, y, c.z - cs * nose, 14, c.dx * 0.21, c.dz * 0.21, false)
  }
  function plunge(dt, c, h, stats, combat) {
    const p = c.pin
    if (p.hit) {
      p.after += dt
      return
    }
    p.age += dt
    const t = p.age
    const drag = exp(-dt * 3.78)
    const bias = c.rear ? ease(t / 0.88) * 3.75 : 0
    // Carry entry velocity down the slope. The far bank brakes the nose.
    c.dx = c.dx * drag + (pit.x - c.x + sin(c.a) * bias) * dt * 9.8
    c.dz = c.dz * drag + (pit.z - c.z - cos(c.a) * bias) * dt * 9.8
    c.x += c.dx * dt
    c.z += c.dz * dt
    c.v = hypot(c.dx, c.dz)
    c.traveled += c.v * dt
    c.a += p.yaw * dt * exp(-2.7 * t)
    const sag = ease(t / 0.32)
    p.vy += dt * (t < 0.135 ? 5 : 19.4)
    p.drop += dt * p.vy
    c.y = mix(p.start, level(c.x, c.z), sag) - p.drop
    c.bank = p.roll * (1 - sag) - p.side * (0.36 + 0.22 * sin(5 * t)) * sag
    c.slope = p.pitch * (1 - sag) - (0.71 + 0.12 * cos(6 * t)) * sag
    c.cross *= 1 - sag
    if (c.rear) {
      trailer(c, dt)
      const delay = Math.max(0, t - 0.245)
      c.rear.y = mix(p.rearY, level(c.rear.x, c.rear.z), sag) - 9.65 * delay * delay
      c.rear.slope = mix(p.rearPitch, -0.71, ease(delay / 0.41))
      c.rear.cross = -p.side * 0.28 * ease(delay / 0.69)
    }
    if (p.drop < 6.68) return
    p.hit = true
    p.after = 0
    c.dx = c.dz = c.v = 0
    if (c === h) stats.impaled++
    else combat.pitBlast(c, p.ground)
  }
  function step(dt, h, heading, distance, cars, combat, stats, open) {
    if (!pit && distance >= next && open) {
      lay(h, heading, distance)
      stats.rows++
    }
    if (!pit) return
    pit.age += dt
    for (const c of [h, ...cars]) {
      catchEdge(c, h, stats)
      if (c.pin) plunge(dt, c, h, stats, combat)
    }
    if (pit.opening) pit.elapsed += dt
    if (pit.opening && breach.z < 1) {
      breach.z = Math.min(1, breach.z + dt / 0.46)
      // Shed short puffs along the failing rim in successive beats.
      while (pit.dust.length && pit.dust.at(-1).at <= breach.z) {
        const { x, z, vx, vz } = pit.dust.pop()
        smoke(x, level(x, z), z, vx, vz)
      }
    }
    if (pit.opening && pit.elapsed < 1.5) scatter(pit)
    const d = hypot(pit.x - h.x, pit.z - h.z)
    if (
      !h.pin &&
      !cars.some((c) => c.pin) &&
      (d > 176 || (d > 70 && pit.age > 4 && (pit.x - h.x) * sin(heading) - (pit.z - h.z) * cos(heading) < 0))
    ) {
      shell.visible = false
      scatter(null)
      cut.set(0, 0, 0, 0)
      pit = null
    }
  }
  return {
    step,
    reset,
    radius,
    get pit() {
      return pit
    },
  }
}

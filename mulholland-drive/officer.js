import {
  T,
  Build,
  mesh,
  scene,
  group,
  uni,
  atan2,
  sin,
  cos,
  abs,
  clamp,
  exp,
  min,
  max,
  hypot,
  PI,
} from './core.js'
import { person } from './people.js'
import { burst } from './effects.js'
import { flame } from './strobes.js'
import { replySound, ping } from './audio.js'

// One upper-body animation is passed between the closest occupied cars.
// The rig inherits body roll, steering, and contact bounce from its parent.
export function officer(h, police, clear) {
  const actor = person(18, scene)
  const { root, hips, limbs, trunk, head } = actor
  hips.visible = false
  if (actor.tail) actor.tail.visible = false
  root.scale.setScalar(1.14)
  const prop = mesh(h.rider.gun.geometry, trunk)
  prop.scale.set(0.69, 0.65, 0.7)
  const tip = group(prop)
  tip.position.z = -1.018
  const light = flame(tip, 0)
  const tracer = new Build().tube([0, 0, 0], [0, 1, 0], 0.014, 0.031, 0xffb268, 40, 5).done(scene)
  tracer.layers.set(3)
  let current = null,
    elapsed = 0,
    wait = 0.72,
    side = -1,
    trigger = 0,
    age = 8,
    hit = false,
    dest = 0,
    timer = 0,
    serial = 0
  const source = new T.Vector3(),
    end = new T.Vector3(),
    delta = new T.Vector3(),
    up = new T.Vector3(0, 1, 0)
  const points = [0.49, 0.72, 0.97, 1.34]
  function reset() {
    root.removeFromParent()
    root.visible = tracer.visible = false
    current = null
    timer = trigger = serial = 0
    age = 8
    wait = 0.84
    hit = false
    uni.reply.value.w = 0
  }
  function choose() {
    let best = null,
      rate = 20
    for (const c of police) {
      if (c.post || c.dead || c.breaking || c.unit === 2 || c.stage === 2) continue
      const x = c.x - h.x,
        z = c.z - h.z,
        d = hypot(x, z)
      if (d > 12.7 || d < 4.55 || z * cos(h.a) - x * sin(h.a) < 3.35 || cos(h.a - c.a) < 0.6) continue
      const score = d + abs(x * cos(h.a) + z * sin(h.a)) * 0.12
      if (score < rate && clear(h, x, z)) {
        best = c
        rate = score
      }
    }
    return best
  }
  function step(dt, stats) {
    age += dt
    timer += dt
    if (hit && age >= 0.096) {
      hit = false
      const q = sin(h.a),
        w = cos(h.a)
      const x = h.x + w * dest - q * 1.9,
        z = h.z + q * dest + w * 1.9
      if (abs(dest) < 1.02) {
        stats.received++
        burst(x, 0.98, z, 8, q * h.v, -w * h.v)
        if (!h.recoil || h.recoil.age > 0.32)
          h.recoil = { age: 0, amount: 0.25, fore: 0.18, side: dest * 0.21 }
        ping(serial, 0.56 * dest, false)
      } else burst(x, 0.07, z, 4, 0, 0)
    }
    if (
      current &&
      (current.dead || current.breaking || !current.root.parent || stats.quiet || elapsed > 1.84)
    ) {
      root.removeFromParent()
      current = null
      wait = 0.69 - 0.087 * stats.stars
    }
    if (!current) {
      if (stats.quiet || (wait -= dt) > 0) return
      current = choose()
      if (!current) {
        wait = 0.115
        return
      }
      const c = current
      const to = (h.x - c.x) * cos(c.a) + (h.z - c.z) * sin(c.a)
      side = to > 0.1 ? 1 : -1
      const other = police.find(
        (b) =>
          b !== c &&
          !b.dead &&
          abs((b.z - c.z) * cos(c.a) - (b.x - c.x) * sin(c.a)) < 3.54 &&
          abs((b.x - c.x) * cos(c.a) + (b.z - c.z) * sin(c.a) - side * 2.31) < 1.15,
      )
      if (other) side = -side
      current.shell.add(root)
      elapsed = trigger = 0
      stats.leanOuts++
    }
    elapsed += dt
    const c = current
    const x = h.x - c.x,
      z = h.z - c.z
    if (c.stage === 2 || hypot(x, z) > 15 || x * sin(c.a) - z * cos(c.a) < 1.56) elapsed = max(1.39, elapsed)
    if (trigger < points.length && elapsed >= points[trigger] && elapsed < 1.38) {
      trigger++
      if (!clear(h, -x, -z)) return
      age = 0
      serial++
      stats.replies++
      hit = true
      dest = sin(serial * 24.842) * 0.83
      if (serial % 3 === 1 || abs(h.steer) > 0.25) dest = side * 1.67
      replySound(clamp((-x * cos(h.a) - z * sin(h.a)) / 7, -0.7, 0.7), c.unit, hypot(x, z))
    }
  }
  function draw() {
    tracer.visible = root.visible = false
    uni.reply.value.w = 0
    if (!current || current.dead) return
    const c = current
    const k = clamp(min(elapsed / 0.373, (1.84 - elapsed) / 0.411))
    const u = k * k * (3 - 2 * k)
    root.visible = u > 0.02
    const snap = sin(clamp(age / 0.148) * PI) * exp(-age * 9)
    const x = h.x - c.x,
      z = h.z - c.z
    const rel = atan2(x * cos(c.a) + z * sin(c.a) - side * 1.29, x * sin(c.a) - z * cos(c.a))
    root.position.set(
      side * (0.479 + u * 0.501),
      0.772 + u * 0.225 + (c.unit ? 0.146 : 0),
      -0.34 + snap * 0.073,
    )
    root.rotation.set(0.086 + 0.105 * u, 0, -side * (0.145 + 0.609 * u), 'YXZ')
    trunk.rotation.y = -rel * 0.75
    head.rotation.set(-0.142 + 0.17 * snap, -0.27 * rel + sin(timer * 5) * 0.057, 0.395 * side)
    const pitch = 0.089 + 0.378 * u + 0.141 * snap
    for (const { c: upper, d: lower, s } of limbs) {
      upper.rotation.set(0.32 + u * 0.715 + snap * 0.228, 0, -s * 0.28)
      lower.rotation.set(pitch + 0.23, 0, s * 0.54)
    }
    prop.position.set(-side * 0.034, 0.277 + snap * 0.026, -0.577 + snap * 0.049)
    prop.rotation.set(-0.17 + 0.27 * snap, -rel * 0.25, 0.377 * side, 'YXZ')
    light.visible = age < 0.086
    if (!light.visible && !hit) return
    tip.getWorldPosition(source)
    if (light.visible) {
      const f = 1 - age / 0.086
      light.scale.set(2.24 * f, 2.24 * f, 1.87 * f)
      light.rotation.z = serial + 0.62 * f
      uni.reply.value.set(source.x, source.y, source.z, f * f * 1.49)
    }
    if (hit) {
      const q = sin(h.a),
        w = cos(h.a)
      end.set(h.x + w * dest - q * 1.9, abs(dest) < 1.02 ? 0.99 : 0.08, h.z + q * dest + w * 1.9)
      delta.subVectors(end, source)
      tracer.position.lerpVectors(source, end, clamp(age / 0.096, 0, 0.92))
      tracer.scale.y = min(1.98, delta.length() * 0.36)
      tracer.quaternion.setFromUnitVectors(up, delta.normalize())
      tracer.visible = age < 0.086
    }
  }
  reset()
  return { draw, step, reset }
}

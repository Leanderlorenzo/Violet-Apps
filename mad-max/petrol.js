// Wrecks throw loose cans. A pickup starts a timed surge, independent of the drift charge.
import { Build, mesh, scene, sin, cos, clamp, hypot, rng } from './core.js'
import { bar, coal, salt, brass, signs } from './hardware.js'
import { pitRadius, roadless } from './sand.js'
import { ignite } from './audio.js'
import { smoke } from './effects.js'
const b = new Build()
b.box(0, 0, 0, 0.73, 0.858, 0.422, 0xe02d0f, 3)
b.box(0, 0.413, 0, 0.67, 0.114, 0.398, 0xb62410, 3)
for (const s of signs) {
  const z = s * 0.217
  for (const i of signs) bar(b, [-0.295, i * 0.312, z], [0.295, -i * 0.312, z], 0.034, 0xffce77, 3)
  bar(b, [s * 0.17, 0.427, 0], [s * 0.15, 0.612, 0], 0.051, coal)
  b.box(0, s * 0.368, 0, 0.741, 0.058, 0.443, s < 0 ? coal : salt, 3)
}
bar(b, [-0.15, 0.619, 0], [0.15, 0.619, 0], 0.055, coal)
bar(b, [0.29, 0.429, 0], [0.349, 0.535, 0], 0.087, brass)
// Distinct material tag for the travelling wash on the raised metal.
const reflection = new Build()
// Small tapered rays on the actual cap, held on twos like the fire cels.
for (const s of signs) {
  reflection.tube([0, 0, 0], [s * 0.39, 0.082 * s, 0], 0.059, 0.002, 0xffecb6, 85, 5)
  reflection.tube([0, 0, 0], [-0.086 * s, s * 0.526, 0], 0.061, 0.002, 0xfff8db, 85, 5)
  reflection.tube([0, 0, 0], [0, 0.063 * s, s * 0.335], 0.046, 0.002, 0xffdf8a, 85, 5)
}
const flare = reflection.geo()
const geo = b.geo()
const attr = geo.getAttribute('kind')
for (let j = 0; j < attr.count; j++) attr.setX(j, 84)
export function salvageFuel() {
  const pieces = Array.from({ length: 4 }, () => {
    const m = mesh(geo, scene)
    m.name = 'Jerry can'
    const flash = mesh(flare, m)
    flash.position.set(0.327, 0.562, 0)
    flash.layers.set(3)
    return { m, flash }
  })
  let next, spare, r
  function reset() {
    next = 5.4
    spare = 6.25
    r = rng(159)
    for (const p of pieces) p.m.visible = false
  }
  reset()
  function drop(x, y, z, dx, dz, staticCan) {
    const p = pieces.find((p) => !p.m.visible)
    if (!p) return
    p.m.visible = true
    Object.assign(p, {
      x,
      y,
      z,
      dx,
      dz,
      vy: staticCan ? 0 : 4.6,
      age: 0,
      turn: r() * 5,
      staticCan,
      roll: 0,
      tilt: 0,
      spin: r() > 0.5 ? 1 : -1,
      wobble: r() * 6.28,
    })
  }
  function step(dt, h, pack, stats, heading, open) {
    next -= dt
    spare -= dt
    let picked = false
    for (const c of pack) {
      if (!c.dead || c.dead < 3.53 || c.spent || c.whirled || c.bike) continue
      c.spent = true
      if (next > 0 || hypot(c.x - h.x, c.z - h.z) > 24) continue
      const s = c.lane || 1
      drop(c.x, c.y + 1.52, c.z, c.dx * 0.82 + h.dx * 0.26 + 2.4 * s, c.dz * 0.82 + h.dz * 0.26, false)
      next = 7.8
    }
    // A lone can ahead gives the driver a line to aim for even when
    // the last wreck was too far back. Never place a stash inside a pit.
    if (spare <= 0 && open && !h.nitro) {
      const sn = sin(heading),
        cs = cos(heading),
        side = (r() - 0.5) * 4.8,
        x = h.x + sn * 93 + cs * side,
        z = h.z - cs * 93 + sn * side
      if (pitRadius(x, z) > 1.65 && pieces.some((p) => !p.m.visible)) {
        drop(x, 0, z, 0, 0, true)
        spare = 15.5 + 4 * r()
      } else spare = 0.56
    }
    for (const p of pieces) {
      if (!p.m.visible) continue
      p.age += dt
      const a = p.x - h.x,
        b = p.z - h.z,
        d = hypot(a, b)
      if (d > 131 || p.age > (p.staticCan ? 11 : 5.2)) {
        p.m.visible = false
        continue
      }
      if (!p.staticCan) {
        p.x += dt * p.dx
        p.z += dt * p.dz
        p.vy -= dt * 19
        p.y += dt * p.vy
        p.turn += dt * p.spin * 5.3
        p.tilt += dt * (4.8 + sin(p.wobble))
        p.roll += dt * p.spin * 6.4
        const floor = roadless(p.x, p.z) + 0.356
        if (pitRadius(p.x, p.z) < 0.99 && p.y <= floor) {
          p.m.visible = false
          continue
        }
        if (p.y <= floor) {
          p.y = floor
          p.vy *= -0.38
          p.dx *= 0.66
          p.dz *= 0.66
          if (p.vy < 1.2) p.staticCan = true
          else smoke(p.x, p.y, p.z, p.dx, p.dz)
        }
      } else {
        if (pitRadius(p.x, p.z) < 1.08) {
          p.m.visible = false
          continue
        }
        const phase = p.age * 3.22 + p.wobble
        p.turn += p.spin * dt * 1.82
        p.tilt = Math.atan2(sin(p.tilt), cos(p.tilt)) * Math.exp(-dt * 8)
        p.y = roadless(p.x, p.z) + 0.61 + 0.065 * sin(phase)
        p.roll %= Math.PI * 2
        if (p.roll > Math.PI) p.roll -= Math.PI * 2
        if (p.roll < -Math.PI) p.roll += Math.PI * 2
        p.roll *= Math.exp(-dt * 11)
      }
      const side = a * cos(h.a) + b * sin(h.a),
        along = b * cos(h.a) - a * sin(h.a)
      const near = Math.abs(side) < h.W + 1.85 && Math.abs(along) < h.L + 1.34
      if (near && p.age > 0.14 && h.clearance < 1 && Math.abs(p.y - h.y) < Math.max(1.8, h.height)) {
        if (!picked) {
          ignite(clamp(side * 0.3, -0.8, 0.8))
          stats.pickups++
          picked = true
          spare = Math.max(spare, 10)
        }
        p.m.visible = false
        smoke(p.x, p.y, p.z, h.dx, h.dz)
        continue
      }
      const beat = Math.floor((p.age + p.wobble) * 16) % 23
      const glimmer = [0.21, 0.56, 0.87, 1, 0.78, 0.52, 0.26, 0.12][beat] || 0
      p.flash.visible = glimmer > 0
      p.flash.scale.setScalar(glimmer)
      p.m.position.set(p.x, p.y, p.z)
      p.m.rotation.set(
        p.tilt + 0.14 * sin(p.turn),
        p.turn,
        p.roll + 0.119 * cos(p.age * 3.17 + p.wobble),
        'YXZ',
      )
      p.m.scale.setScalar(1.15 * clamp(p.age * 5) * clamp(((p.staticCan ? 11 : 5.2) - p.age) * 2))
    }
    return picked
  }
  return { reset, step, pieces }
}

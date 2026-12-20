import { sin, cos, hypot, wrap, PI, abs, min, max, clamp, damp, Build, mesh } from './core.js'
import { walls, dist, along } from './city.js'
import { chargeSound } from './audio.js'

// Put the encounter on the actual next stretch of road, following adjoining
// centreline segments as far as the first sharp corner.
function ahead(h, frame, meters) {
  if (!frame) return
  let r = frame.r,
    heading = frame.a
  let dir = cos(heading - r.a) > 0 ? 1 : -1
  let u = clamp(along(r, h.x, h.z), 0, r.len)
  for (let j = 0; j < 14; j++) {
    const left = dir > 0 ? r.len - u : u
    if (meters <= left) {
      u += dir * meters
      const x = r.x + r.ux * u,
        z = r.z + r.uz * u
      if (hypot(x - h.x, z - h.z) < 29) return
      return { x, z, a: heading, w: r.w, edge: min(u, r.len - u) }
    }
    const node = dir > 0 ? r.B : r.A
    meters -= left
    let best = 0.45,
      next
    for (const q of node.links) {
      if (q === r) continue
      const a = q.a + (q.A === node ? 0 : PI),
        d = abs(wrap(a - heading))
      if (d < best) {
        next = q
        best = d
      }
    }
    if (!next) return
    r = next
    dir = r.A === node ? 1 : -1
    u = dir > 0 ? 0 : r.len
    heading = r.a + (dir < 0 ? PI : 0)
  }
}
function roadside(p, offset, back = 0) {
  return {
    x: p.x + cos(p.a) * offset - sin(p.a) * back,
    z: p.z + sin(p.a) * offset + cos(p.a) * back,
    a: p.a,
  }
}
function safe(p) {
  return !walls.some((w) => dist(w, p.x, p.z) < 1.6)
}
let unlit
function hideLights(c) {
  if (!unlit) {
    unlit = c.geo.clone()
    const kind = unlit.getAttribute('kind'),
      tint = unlit.getAttribute('tint')
    for (let i = 0; i < kind.count; i++)
      if ([10, 11, 12, 28, 29, 30].includes(kind.getX(i))) {
        kind.setX(i, 4)
        tint.setXYZ(i, tint.getX(i) * 0.25, tint.getY(i) * 0.25, tint.getZ(i) * 0.25)
      }
  }
  c.shell.geometry = unlit
}
export function encounters(h, police, spawn, stars) {
  let calm = 0,
    lastBreak = 0,
    check = 0,
    blockAt = 0,
    side = 1,
    cool = 0,
    bad = 0,
    previous = 0,
    pending = 0,
    corner = 0
  function reset() {
    calm = lastBreak = check = cool = bad = previous = pending = corner = 0
    side = 1
    blockAt = 182
    stars.classList.remove('quiet')
  }
  function lose(time, meters, stats, msg) {
    calm = time
    lastBreak = meters
    pending = 0
    stats.escapes++
    stats.quiet = true
    stars.classList.add('quiet')
    for (const c of police) {
      if (c.dead) continue
      if (c.gate) c.gate.visible = false
      c.breaking = true
      c.cut = null
      c.charge = 0
      c.post = null
      c.exitAngle = c.a
    }
    check = time + 4.2
    msg('Lost them', 2)
  }
  function chase(c, time, meters, stats, msg) {
    c.post = null
    c.shell.geometry = c.geo
    c.v = 4.4
    c.nextAttack = time + 5.3
    c.stun = 0
    c.cool = 0.3
    calm = 0
    cool = time + 1.85
    lastBreak = meters
    stats.quiet = false
    stats.sightings++
    stars.classList.remove('quiet')
    chargeSound()
    msg('Spotted', 1.24)
    blockAt = max(blockAt, meters + 142)
  }
  function turn(trace, meters, time, speed, drive, stats, frame, msg) {
    const bumps = stats.rams + stats.walls + stats.poles + stats.contacts
    if (bumps !== previous) {
      bad = time
      previous = bumps
      pending = 0
    }
    if (meters < lastBreak + 42 || time < bad + 0.82 || trace.length < 14 || !frame || speed < 7.3) return
    const before = trace[max(0, trace.length - 22)]
    const angle = abs(wrap(drive - before.a))
    if (!pending && angle > 1.035 && angle < 2.46 && stats.turns > 0 && stats.lastInput > time - 1.7) {
      pending = time
      corner = before.a
    }
    if (!pending) return
    if (time > pending + 1.18) {
      pending = 0
      return
    }
    if (
      abs(wrap(drive - corner)) > 1.18 &&
      abs(wrap(drive - frame.a)) < 0.195 &&
      abs(frame.l) < frame.r.w - 0.46 &&
      speed > 8.3 &&
      time - pending > 0.12
    )
      lose(time, meters, stats, msg)
  }
  function tick(dt, trace, meters, speed, time, stats, msg, drive, roadFrame) {
    const post = police.find((c) => !c.dead && c.post === 'watch')
    if (post) {
      const passed = (h.x - post.x) * sin(post.a) - (h.z - post.z) * cos(post.a)
      const d = hypot(h.x - post.x, h.z - post.z)
      if ((passed > 0.43 && d < 13) || d < 2.97) chase(post, time, meters, stats, msg)
    }
    if (calm) {
      if (!post && time >= check) {
        check = time + 0.27
        const p = ahead(h, roadFrame(h.x, h.z, drive), 35.6)
        if (p) {
          const pos = roadside(p, (p.w - 1.02) * side)
          if (safe(pos)) {
            const c = spawn(0, pos, 0, 0, time)
            c.post = 'watch'
            c.v = 0
            c.warn = 0
            hideLights(c)
          }
        }
      }
      return true
    }
    if (time < cool) return true
    if (stats.lastInput > time - 2 && meters > lastBreak + 41) {
      turn(trace, meters, time, speed, drive, stats, roadFrame(h.x, h.z, drive), msg)
      if (calm) return true
    } else {
      previous = stats.rams + stats.walls + stats.poles + stats.contacts
      pending = 0
    }
    if (
      meters >= blockAt &&
      time > check &&
      speed > 10 &&
      police.length <= 8 &&
      !police.some((c) => c.post && !c.dead)
    ) {
      check = time + 0.24
      const frame = roadFrame(h.x, h.z, drive),
        p = ahead(h, frame, 36.8)
      if (!p || p.edge < 4.2 || p.w < 4.5) return false
      side = frame.l > 0.8 ? 1 : frame.l < -0.8 ? -1 : -side
      const count = p.w > 7.2 ? 2 : 1

      const cars = []
      for (let j = 0; j < count; j++) {
        const offset = side * (p.w - 2.42 - j * 4.68)
        const pos = roadside(p, offset, j * 1.69)
        pos.a -= side * 1.22
        if (safe(pos)) cars.push(pos)
      }
      if (!cars.length) return false
      for (const pos of cars) {
        const c = spawn(0, pos, 0, 0, time)
        gate(c, side)
        c.post = 'block'
        c.v = 0
        c.postTime = time
        c.bearing = p.a
        c.breakSide = side
      }
      stats.blocks++
      blockAt = meters + max(186, 298 - 21 * stats.stars)
      msg(side === 1 ? 'Roadblock   Go left' : 'Roadblock   Go right', 2.16)
      chargeSound()
    }
    return false
  }
  function motion(c, dt, time, collision) {
    if (c.breaking) {
      c.v = damp(c.v, 2.4, 1.55, dt)
      c.x += sin(c.exitAngle) * dt * c.v
      c.z -= cos(c.exitAngle) * dt * c.v
      c.pitch = damp(c.pitch, -0.041, 7, dt)
      return true
    }
    if (!c.post) return false
    if (c.post === 'watch') return true
    const passed = (h.x - c.x) * sin(c.bearing) - (h.z - c.z) * cos(c.bearing)
    const since = time - c.postTime
    if (passed > 3.1 || since > 5.3) {
      if (c.gate) c.gate.visible = false
      c.post = null
      c.v = 3.8
      c.nextAttack = time + 4.24
      c.cool = 0.45
      return false
    }
    collision(c)
    return true
  }
  return { tick, reset, motion }
}
let gateGeometry
function gate(c, side) {
  if (!gateGeometry) {
    const b = new Build()
    for (const s of [-1, 1]) {
      const x = s * 1.41
      for (const t of [-1, 1]) {
        b.tube([x, 0.041, t * 0.47], [x, 1.09, 0], 0.069, 0.044, 0x656165, 8, 5)
        b.box(x, 0.044, t * 0.448, 0.196, 0.08, 0.172, 0x262329)
      }
      b.box(x, 1.174, 0, 0.21, 0.144, 0.167, 0x242226)
      b.tube([x, 1.225, 0], [x, 1.41, 0], 0.095, 0.075, 0xff8c17, 30, 8)
    }
    for (const y of [0.415, 0.862]) {
      b.box(0, y, 0, 3.86, 0.23, 0.085, 0xdedacf, 36)
      for (let i = -4; i <= 4; i++) {
        const x = 0.424 * i
        b.q(
          [x - 0.17, y - 0.114, 0.048],
          [x + 0.019, y - 0.114, 0.048],
          [x + 0.17, y + 0.114, 0.048],
          [x - 0.019, y + 0.114, 0.048],
          0xee4219,
          38,
        )
      }
    }
    gateGeometry = b.geo()
  }
  if (!c.gate) c.gate = mesh(gateGeometry, c.root)
  c.gate.visible = true
  c.gate.rotation.set(0, -side * 1.22, 0, 'YXZ')
  c.gate.position.set(-side * sin(1.22) * 1.91, 0, cos(1.22) * 1.91)
}

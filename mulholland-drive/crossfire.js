import { peel } from './debris.js'
import { officer } from './officer.js'
import { pyro } from './pyro.js'
import { airSupport } from './air.js'
import { vehicleFire } from './embers.js'
import { PI, TAU, sin, cos, max, min, abs, atan2, clamp, damp, hypot, rng, wrap, exp } from './core.js'
import { walls } from './city.js'
import { burst, smoke } from './effects.js'
import { buckle } from './actors.js'
import { volley, ping, impact, movement } from './audio.js'
import { strobes } from './strobes.js'

// Purely arcade combat. A passenger animation plays a short phrase, then
// gives the pursuit time to close again. Steering is still the only input.
function clearPath(h, x, z) {
  for (const w of walls) {
    const cross = x * w.dz - z * w.dx
    if (abs(cross) < 0.0001) continue
    const u = w.x - h.x,
      v = w.z - h.z
    const fraction = (u * w.dz - v * w.dx) / cross
    if (fraction <= 0 || fraction >= 1) continue
    const edge = (u * z - v * x) / cross
    if (edge >= 0 && edge <= 1) return false
  }
  return true
}

export function pursuit(h, police, wreck) {
  const lights = strobes(h)
  const fx = pyro(h),
    reply = officer(h, police, clearPath)
  const air = airSupport(h, fx)
  const fire = vehicleFire(h, police)
  let s = null,
    dice = rng(48)
  function reset() {
    s = h.action = null
    lights.reset()
    fire.reset()
    air.reset()
    fx.reset()
    reply.reset()
    dice = rng(48)
  }
  function begin(stats) {
    Object.assign(stats, {
      received: 0,
      replies: 0,
      leanOuts: 0,
      airPasses: 0,
      airDown: 0,
      airHits: 0,
      explosions: 0,
      reloads: 0,
      changes: 0,
      alternateShots: 0,
      shots: 0,
      hits: 0,
      confirmations: 0,
      pieces: 0,
      ricochets: 0,
      rebounds: 0,
      glass: 0,
      fires: 0,
      rollovers: 0,
      bursts: 0,
    })
    s = h.action = {
      count: 0,
      age: 4,
      lift: 0.64,
      yaw: 2.34,
      elevation: 0,
      delay: 1.07,
      left: 0,
      alternate: false,
      remaining: 16,
      cycle: 0,
      transition: null,
      lock: null,
      hitId: 0,
      mark: null,
      flight: null,
      aim: null,
    }
  }
  function acquire() {
    let best = null,
      score = Infinity
    const q = sin(h.a),
      w = cos(h.a)
    for (const c of police) {
      if (c.dead || c.post || c.breaking) continue
      const x = c.x - h.x,
        z = c.z - h.z
      const rear = z * w - x * q,
        across = x * w + z * q,
        d = hypot(x, z)
      if (d > 16.3 || rear < 2.89 || abs(across) > rear * 1.18 + 1.3) continue
      const value = d + abs(across) * 0.43 - (c === s.lock ? 3.33 : 0) - (c.charge > 0 ? 2.4 : 0)
      if (value >= score || !clearPath(h, x, z)) continue
      score = value
      best = c
    }
    return best
  }
  function launch(c, slip, stats) {
    const q = sin(c.a),
      w = cos(c.a)
    const d = hypot(h.x - c.x, h.z - c.z)
    const contact = c.aircraft || dice() > 0.089 + max(0, d - 9) * 0.033 + abs(slip) * 0.49
    const dx = contact ? (dice() - 0.5) * 1.56 : (dice() < 0.5 ? -1 : 1) * (1.25 + dice())
    const dz = c.aircraft ? dice() - 0.5 : contact ? -(0.71 + dice() * 1.61) : -1.5
    const x = c.x + dx * w - dz * q,
      z = c.z + dx * q + dz * w
    s.aim = { x, y: c.aircraft ? c.y : contact ? 1.15 : 0.04, z }
    s.flight = { c, dx, dz, contact, after: 0.04, alternate: s.alternate }
    if (s.alternate) stats.alternateShots++
    s.count++
    stats.shots++
    s.age = 0
    volley(((x - h.x) * cos(h.a)) / d + ((z - h.z) * sin(h.a)) / d, s.alternate)
  }
  function arrive(stats, msg) {
    const { c, dx, dz, contact, alternate } = s.flight
    s.flight = null
    if (c.dead) return
    const q = sin(c.a),
      w = cos(c.a)
    const x = c.x + dx * w - dz * q,
      z = c.z + dx * q + dz * w
    if (!contact) {
      burst(x, 0.07, z, 3, 0, 0)
      return
    }
    stats.hits++
    // Balance health against the different burst rhythms. A moving
    // aircraft only stays in view briefly.
    c.scars = (c.scars || 0) + (alternate ? 2 : c.aircraft ? 0.875 : 0.625)
    const limit = c.limit || 13
    const down = c.scars >= limit
    s.hitId++
    const hp = clamp(1 - c.scars / limit)
    s.mark = { car: c, dx, dz, down, hp }
    if (down) {
      lights.confirm(c)
      stats.confirmations++
    }
    if (c.aircraft) {
      burst(x, c.y, z, 8, 0, 0)
      ping(s.count, 0.1, down)
      air.hit(stats, msg)
      return
    }
    fire.contact(c, x, 1.23, z, down)
    const force = (0.34 + dice() * 0.29) * (c.unit === 2 ? 0.59 : 1)
    c.recoil = { age: 0, fore: -force, side: -dx * force, amount: force }
    const pan = ((x - h.x) * cos(h.a) + (z - h.z) * sin(h.a)) / 8
    ping(s.count, pan, down)
    burst(x, 1.13, z, down ? 13 : 6, q * c.v * 2.1 + dx * 7, -w * c.v * 2.1)
    const side = Math.floor(c.scars) % 2 === 0 ? -1 : 1
    if (!down) {
      c.v *= c.unit === 2 ? 0.993 : 0.981
      c.lurch = (c.lurch || 0) - dx * 0.43
      const stage = c.scars >= limit * 0.68 ? 2 : c.scars >= limit * 0.31 ? 1 : 0
      if (stage > (c.stage || 0)) {
        c.stage = stage
        buckle(c, -1, side, stage === 1 ? 0.31 : 0.61)
        peel(c, -1, side, stage, stats)
        smoke(x, 1.16, z, 0, 0, true)
        impact(0.276, true)
      }
      return
    }
    const speed = c.v
    wreck(c, h)
    c.charge = 0
    c.cut = null
    c.dx = q * speed * 0.97 + side * w * 1.76
    c.dz = -w * speed * 0.97 + side * q * 1.76
    c.rv = side * (1.88 + dice() * 0.99)
    c.skid = 0
    c.recoil = null
    impact(0.98, true)
    // Full rotations alternate with a lower half-roll onto the roof
    // and a smoking spinout depending on the car's remaining momentum.
    if (speed > 8 && (stats.police % 3 !== 0 || speed > 20)) {
      const full = c.unit !== 2 && speed > 13 && stats.rollovers % 2 === 0
      c.flip = { age: 0, windup: 0.113, total: full ? TAU : PI, dir: side, landed: false, full }
      stats.rollovers++
    }
  }
  // This animation runs on the same simulation clock as the chase. Pausing,
  // losing a patrol or opening the home screen cannot leave a timer playing.
  function transition() {
    s.left = 0
    const next = s.alternate ? false : s.cycle > 0
    const change = next !== s.alternate
    s.transition = { next, change, t: 0, duration: change ? 1.19 : 0.97 }
    s.delay = 0
  }
  function move(dt, stats) {
    const m = s.transition
    if (!m) return
    const old = m.t
    m.t += dt / m.duration
    if (old < 0.17 && m.t >= 0.17) movement(m.change ? 2 : 0)
    if (old < 0.51 && m.t >= 0.51) {
      if (m.change) {
        s.alternate = m.next
        stats.changes++
        s.cycle = 0
      } else {
        stats.reloads++
        s.cycle++
      }
      s.remaining = s.alternate ? 5 + Math.floor(dice() * 3) : 15 + Math.floor(dice() * 6)
    }
    if (old < 0.68 && m.t >= 0.68) movement(m.change ? 0 : 1)
    if (m.change && old < 0.81 && m.t >= 0.81) movement(1)
    if (m.t >= 1) s.transition = null
  }
  function step(dt, slip, stats, camA, msg) {
    fx.step(dt)
    reply.step(dt, stats)
    s.age += dt
    move(dt, stats)
    if (s.flight && (s.flight.after -= dt) <= 0) arrive(stats, msg)
    for (const c of police) {
      if (!c.dead && c.lurch) {
        c.a += c.lurch * dt
        c.lurch *= exp(-dt * 9)
      }
      if (!c.dead && c.stage) {
        c.haze = (c.haze || 0) - dt
        if (c.haze <= 0) {
          c.haze = c.stage === 2 ? 0.115 : 0.295
          smoke(
            c.x + sin(c.a) * 1.71,
            1.16,
            c.z - cos(c.a) * 1.71,
            sin(c.a) * c.v,
            -cos(c.a) * c.v,
            c.stage === 2,
          )
        }
      }
    }
    fire.step(dt, stats)
    const aircraft = air.step(dt, stats, camA)
    const c = aircraft || acquire()
    if (c?.aircraft !== s.lock?.aircraft) {
      s.left = 0
      s.delay = min(s.delay, 0.144)
    }
    s.delay -= dt
    let az = 1.22
    if (c) {
      const x = c.x - h.x,
        z = c.z - h.z
      const across = x * cos(h.a) + z * sin(h.a) - 0.65,
        rear = z * cos(h.a) - x * sin(h.a)
      az = PI - atan2(across, rear)
    }
    s.elevation = damp(
      s.elevation,
      c?.aircraft ? atan2(c.y - 1.6, hypot(c.x - h.x, c.z - h.z)) : 0,
      10,
      dt,
    )
    s.lift = damp(s.lift, c ? 1 : 0.14, c ? 5 : 2.3, dt)
    // Blend across the azimuth seam while tracking a crossing aircraft.
    az = s.yaw + wrap(az - s.yaw)
    s.yaw += clamp((az - s.yaw) * 10, -7.27, 7.27) * dt
    s.lock = c
    if (!c) {
      if (s.left) {
        s.left = 0
        s.delay = max(0.38, s.delay)
      }
      return
    }
    if (s.transition || s.delay > 0 || s.lift < 0.83 || abs(s.yaw - az) > 0.32) return
    if (!s.left) {
      s.left = min(s.remaining, s.alternate ? 2 + Math.floor(dice() * 2) : 7 + Math.floor(dice() * 4))
      stats.bursts++
    }
    launch(c, slip, stats)
    s.left--
    if (--s.remaining === 0) {
      transition()
      return
    }
    if (s.left) s.delay = s.alternate ? 0.275 + dice() * 0.064 : 0.061 + dice() * 0.011
    else s.delay = (s.alternate ? 0.75 : 0.68) + dice() * 0.31 - stats.stars * 0.047
  }
  function view(dt, crash, camA) {
    air.view(camA)
    lights.draw(dt, crash ? null : s)
    fire.draw()
    fx.draw()
    reply.draw()
  }
  return { reset, begin, step, view, fx }
}

export function roll(c, dt, stats) {
  const f = c.flip
  f.age += dt
  const duration = f.full ? 0.913 : 0.659
  const t = clamp((f.age - f.windup) / duration)
  const elapsed = max(0, f.age - duration - f.windup)
  const spin = f.total * (t + 0.061 * sin(PI * t))
  const settle = sin(21 * elapsed) * exp(-7.5 * elapsed)
  const previous = c.bank || 0
  c.bank = f.dir * (spin + 0.246 * settle)
  c.rollRate = (c.bank - previous) / dt
  const height = (f.full ? 1.36 : 0.875) * 4 * t * (1 - t)
  // Rotate about the car's mass centre. The lowest point on the
  // body limits the suspension height when the roof touches down.
  const a = cos(c.bank),
    b = sin(c.bank)
  const center = c.unit === 2 ? 1.05 : c.unit === 1 ? 0.945 : 0.738
  const contact = (c.W - 0.05) * abs(b) + center * abs(a)
  c.clearance = max(0, center + height + abs(settle) * 0.34 - contact)
  c.y = contact + c.clearance - center * a
  c.pitch = damp(c.pitch, -0.094 * sin(t * TAU) + 0.064 * settle, 17, dt)
  c.roll *= exp(-dt * 9)
  if (t >= 1 && !f.landed) {
    f.landed = true
    peel(c, c.breakEnd, c.breakSide, 5, stats)
    c.rv *= -0.43
    c.dx *= 0.63
    c.dz *= 0.63
    burst(c.x, 0.26, c.z, 23, c.dx, c.dz)
    smoke(c.x, 0.24, c.z, 0, 0, true)
    impact(0.72, true)
  }
}

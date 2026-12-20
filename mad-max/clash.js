import {
  T,
  Build,
  scene,
  group,
  uni,
  sin,
  cos,
  atan2,
  abs,
  clamp,
  damp,
  exp,
  min,
  max,
  PI,
  hypot,
  wrap,
  rng,
} from './core.js'
import { pyro } from './pyro.js'
import { vehicleFire } from './embers.js'
import { flashMesh, strike } from './cels.js'
import { strobes } from './strobes.js'
import { fireTrail } from './firebrand.js'
import { scrape, wheelSparks } from './rub.js'
import { burst, smoke, simulateFX } from './effects.js'
import { scatter, buckle, shearWheel, stepScrap } from './scrap.js'
import { trailer } from './fleet.js'
import { surface } from './sand.js'
import { tyreSound, volley, replySound, ping, bodyHit, wreckSound, contactSound, movement } from './audio.js'

// Minimum translation axis of the two oriented hulls. Test the hub
// extensions separately so that brushing the sides doesn't snag a bumper.
export function overlap(a, b) {
  const x = b.x - a.x,
    z = b.z - a.z
  const extentLimit = a.L + b.L + a.W + b.W + a.spike + b.spike
  if (abs(x) > extentLimit || abs(z) > extentLimit) return
  const ca = cos(a.a),
    sa = sin(a.a),
    cb = cos(b.a),
    sb = sin(b.a)
  const f = abs(ca * cb + sa * sb),
    g = abs(ca * sb - sa * cb)
  const w = a.W + a.spike * 0.67,
    v = b.W + b.spike * 0.67
  let depth = 100,
    nx = 0,
    nz = 0
  function axis(u, t, r) {
    const d = u * x + t * z,
      pen = r - abs(d)
    if (pen <= 0) return false
    if (pen < depth) {
      depth = pen
      nx = d < 0 ? -u : u
      nz = d < 0 ? -t : t
    }
    return true
  }
  if (
    !axis(ca, sa, w + v * f + b.L * g) ||
    !axis(sa, -ca, a.L + b.L * f + v * g) ||
    !axis(cb, sb, v + w * f + a.L * g) ||
    !axis(sb, -cb, b.L + a.L * f + w * g)
  )
    return
  const side = abs(nx * ca + nz * sa) > 0.71 && abs(nx * cb + nz * sb) > 0.67
  // Intersect support intervals on the tangent. Their midpoint gives the
  // moment arm of this contact, including long, articulated trailers.
  const tx = -nz,
    tz = nx
  const extent = (u, t, c, s, W, L) => abs(u * c + t * s) * W + abs(u * s - t * c) * L
  const aw = extent(tx, tz, ca, sa, w, a.L),
    bw = extent(tx, tz, cb, sb, v, b.L)
  const t = x * tx + z * tz
  const offset = (max(-aw, t - bw) + min(aw, t + bw)) * 0.5
  const along = extent(nx, nz, ca, sa, w, a.L) - depth * 0.5
  return { nx, nz, depth, side, x: a.x + nx * along + tx * offset, z: a.z + nz * along + tz * offset }
}
export function clash(h, pack, wear) {
  const fire = vehicleFire(h, pack),
    fx = pyro(h),
    strobe = strobes(h),
    arc = fireTrail(h),
    returnFlash = flashMesh(scene)
  let tracer = new Build().tube([0, 0, 0], [0, 0, -1], 0.034, 0.012, 0xffc249, 40, 5).done(scene)
  tracer.layers.set(3)
  const origin = new T.Vector3(),
    target = new T.Vector3()
  let stats, s, rand, riposte, shake
  function reset(info) {
    stats = info
    rand = rng(28874)
    shake = 0
    s = {
      count: 0,
      hitId: 0,
      lock: null,
      flight: null,
      delay: 1.36,
      reply: 2.64,
      nextTyre: 0,
      aim: new T.Vector3(),
      remaining: 14,
      cycle: 0,
      alternate: false,
    }
    riposte = null
    fx.reset()
    fire.reset()
    strobe.reset()
    simulateFX(0.001, true)
    stepScrap(0, h, true)
    returnFlash.visible = tracer.visible = false
  }
  function damage(c, amount, x, y, z, side, ram = false, body = c, direct = false) {
    if (c.dead) return
    const prev = c.stage
    c.scars += amount
    let down = c.scars >= c.limit
    c.stage = c.scars >= c.limit * 0.63 ? 2 : c.scars >= c.limit * 0.27 ? 1 : 0
    if (down || c.stage !== prev || (ram && amount > 2.7)) {
      const severity = down ? 1 : clamp(amount / 11, 0.25, 0.84)
      buckle(body, x, y, z, severity, down ? 6 : c.stage !== prev ? 3 : amount > 6 ? 2 : 1, stats)
      if (!down && ram && c.stage === 2 && amount > 6 && !c.hubLoss && !c.bike)
        shearWheel(c, side * c.W, -c.L * 0.4, stats)
    }
    fire.contact(c, x, y, z, down)
    if (!ram || direct) c.engaged = true
    // The exposed crew on the larger trucks can be knocked out before
    // the chassis fails. They stay down for the remainder of the chase.
    if (!ram && !down && c.mass > 1.4 && !c.riderOut) c.crewHits++
    const rider = !c.riderOut && c.crewHits === 4
    if (rider) {
      c.riderOut = true
      c.stun = 0.24
      stats.riders++
    }
    if (!ram) {
      s.mark = { car: c, dx: 0, dz: 0, down: down || rider, hp: clamp(1 - c.scars / c.limit) }
      s.hitId++
      stats.hits++
      if (!rider && !down) ping(s.hitId, side, false)
    }
    if (rider || (down && c.engaged)) {
      strobe.confirm(c, rider)
      ping(++stats.confirmations, side, true, rider)
    }
    if (amount > 3) {
      burst(x, y, z, 12, c.dx * 0.66, c.dz * 0.66)
      c.stun = 0.28
      c.bounce = 0.172
      if (!ram) fx.erupt(x, y, z, c.dx, c.dz, 0.47)
    }
    if (!down) return
    if (ram && direct) stats.ramKills++
    stats.wrecks++
    c.dead = 3.6
    c.blowout = null
    c.rebound = 0.088
    c.touched = new Set()
    const sign = side < 0 ? 1 : -1
    const slam = clamp(amount / 14)
    c.spin = c.yawRate * 0.76 + (sign * (1.17 + rand() * 2.27 + slam * 2.49)) / Math.sqrt(c.mass)
    c.roll = c.trailer || c.mass > 2.61 ? 0 : sign * (ram || rand() > 0.28 ? 1 : 0)
    c.angular = c.roll * (4.86 + rand() * 1.77 + 2.86 * slam)
    if (c.roll) stats.flips++
    c.lift = c.clearance = 0
    c.rise = (2.15 + 4.91 * slam + rand() * 1.56) / Math.sqrt(c.mass)
    c.bank = 0
    c.landed = 0
    c.dx += cos(h.a) * side * 2.4
    c.dz += sin(h.a) * side * 2.4
    c.boom = 0.095 + rand() * 0.216
    shearWheel(c, -side * c.W, -c.L * 0.52, stats)
    wreckSound(c, side)
  }
  function translate(car, x, z) {
    car.x += x
    car.z += z
    if (car.rear) {
      car.rear.x += x
      car.rear.z += z
    }
  }
  function separate(A, B, q, weightA, weightB) {
    const push = max(0, q.depth - 0.001) / (weightA + weightB)
    // A landing can put a roof directly below an axle. Resolve that deep
    // compression over a few ticks instead of snapping a whole car sideways.
    const a = min(A.travelBudget, push * weightA)
    const b = min(B.travelBudget, push * weightB)
    A.travelBudget -= a
    B.travelBudget -= b
    translate(A, -q.nx * a, -q.nz * a)
    translate(B, q.nx * b, q.nz * b)
  }
  function mass(c) {
    return c.mass * (c.dead ? 0.68 : c.player ? 1.49 + 0.61 * c.boost : c.order === 3 ? 2.6 : 1)
  }
  // Use closing speed into the panel, independent of cosmetic scrape sparks.
  // "side" in the contact solver means BOTH cars are parallel. A T-bone
  // needs the normal in the local frame of the panel that actually got hit.
  function playerImpact(a, B, nx, nz, closing, slide, secondary = false) {
    if (closing <= 3.35) return
    const A = a.owner || a
    const across = nx * cos(a.a) + nz * sin(a.a)
    const nose = nx * sin(a.a) - nz * cos(a.a)
    const oncoming = nz * cos(B.a) - nx * sin(B.a)
    const flank = clamp((abs(across) - 0.49) / 0.42)
    // Catching a slower car with your front bumper is an offensive ram.
    // An oncoming car or a deliberate cutoff can still stop it.
    if (nose > 0.72 && (secondary || (B.order !== 3 && oncoming < 0.45))) return
    const crossStrike = flank > 0.65 && oncoming > 0.8 && closing > 5.5 && !secondary
    const square = crossStrike ? 1 : clamp((1.56 - slide / closing) / 0.74)
    if (!square) return
    const punch = clamp((closing - 3.35) / 10.65)
    const weight = clamp(Math.sqrt(B.mass / A.mass), 0.8, 1.25)
    const exposure = (a.owner ? 0.66 : 1) * (1 - 0.55 * A.boost) * (secondary ? 0.42 : 1)
    const loss =
      (0.0195 + 0.0715 * punch) * clamp(punch * 7.5) * (0.43 + 0.57 * flank) * weight * square * exposure
    wear(loss, across)
  }
  function collide(a, b, hit) {
    const A = a.owner || a,
      B = b.owner || b
    const { nx, nz, depth, side } = hit
    const rider = A.player
    const massA = mass(A),
      massB = mass(B)
    const ra = (hit.z - a.z) * nx - (hit.x - a.x) * nz,
      rb = (hit.z - b.z) * nx - (hit.x - b.x) * nz
    const ia = 2.62 / (massA * (a.W * a.W + a.L * a.L)),
      ib = 2.62 / (massB * (b.W * b.W + b.L * b.L))
    const weightA = 1 / massA,
      weightB = 1 / massB,
      inv = weightA + weightB
    const normal = inv + 0.42 * (ra * ra * ia + rb * rb * ib)
    const dx = A.dx - B.dx,
      dz = A.dz - B.dz
    const approach = dx * nx + dz * nz
    const along = dx * nz - dz * nx,
      friction = abs(along)
    if (side && approach > -0.8) scrape(a, b, nx, nz, friction)
    separate(A, B, hit, weightA, weightB)
    const grind = side && friction > 2.1
    contactSound(a, b, nx, nz, approach, friction, side, depth)
    const fresh = B.hurt <= 0 && (approach > 1.26 || grind || depth > 0.11)
    const restitution = approach < 1.5 ? 0 : side ? 0.23 : 0.113
    let force = (max(0, approach) * (1 + restitution)) / normal
    const drag = clamp(along / inv, -force * 0.181, force * 0.181)
    const severity = clamp(0.08 + max(0, approach) * 0.084 + friction * (side ? 0.037 : 0.009))
    const { x, z } = hit
    const y = max(0.12, (a.y + b.y) * 0.5 + 0.76)
    const lr = Math.sign(nx * cos(A.a) + nz * sin(A.a)) || 1
    if (fresh && rider) {
      stats.collisions++
      if (side) stats.scrapes++
      B.hurt = 0.282
      B.stun = 0.18 + 0.394 * severity
      A.bounce = severity * 0.117
      B.bounce = severity * 0.267
      A.impactRoll = -lr * severity * 0.068
      B.impactRoll = lr * severity * 0.195
      shake = max(shake, 0.34 * severity)
      burst(x, y, z, Math.round(6 + 22 * severity), A.dx * 0.71, A.dz * 0.71)
      const thorns = 1 + a.spike + (A.id === 'rock' ? 0.78 : 0)
      const damageScale = clamp(Math.sqrt(A.mass / B.mass), 0.76, 1.71)
      const amount = (0.86 + severity * 6.73) * (side ? thorns : 1) * damageScale * (1 + 0.87 * A.boost)
      if (severity > 0.46)
        buckle(a, x, y, z, severity * 0.38, severity > 0.67 && A.crumple < 10 ? 2 : 0, stats)
      const push = (side ? 1.4 + severity * 2.95 : severity * 0.93) * (1 + 0.68 * A.boost)
      if (B.order !== 3) force += push / inv
      if (a.owner) {
        // Update the hitch here so subsequent contacts see the correct yaw.
        A.tow += lr * 0.051
        trailer(A, 0)
      }
      damage(B, amount, x, y, z, lr, true, b, true)
      // Resolve the other vehicle first. A successful ram also consumes
      // this pair's secondary hit so its wreck can't charge on the rebound.
      if (B.dead) B.touched.add(A)
      else playerImpact(a, B, nx, nz, approach, friction)
    } else if (!rider && fresh && approach > 6.5) {
      B.hurt = 0.31
      B.stun = 0.24
      burst(x, y, z, 12, A.dx * 0.54, A.dz * 0.54)
      const amount = min(10, approach * 0.51)
      damage(B, amount, x, y, z, lr, true, b)
      if (A.hurt <= 0) {
        A.hurt = 0.33
        damage(A, amount * 0.72, x, y, z, -lr, true, a)
      }
    }
    const fx = nx * force + nz * drag,
      fz = nz * force - nx * drag
    A.dx -= fx * weightA
    A.dz -= fz * weightA
    B.dx += fx * weightB
    B.dz += fz * weightB
    // A glancing blow rotates the struck end away from the contact.
    A.yawRate = clamp(A.yawRate + ra * force * ia * (rider ? 0.17 : 0.64), -2.85, 2.85)
    B.yawRate = clamp(B.yawRate - rb * force * ib * 0.73, -4.76, 4.76)
    if (B.dead) B.spin += B.yawRate * 0.87
    return rider && nx * sin(A.a) - nz * cos(A.a) > 0.21 ? 1 : 0
  }
  // The time limit controls sound and damage only. A grounded wreck
  // continues transferring momentum on every step, including at walking speed.
  function carom(a, b, q) {
    const A = a.owner || a,
      B = b.owner || b
    const ia = 1 / mass(A),
      ib = 1 / mass(B)
    separate(A, B, q, ia, ib)
    const { nx, nz, x, z } = q
    const ra = (z - a.z) * nx - (x - a.x) * nz,
      rb = (z - b.z) * nx - (x - b.x) * nz
    const ja = (2.4 * ia) / (a.L * a.L + a.W * a.W),
      jb = (2.4 * ib) / (b.L * b.L + b.W * b.W)
    const dx = A.dx - B.dx,
      dz = A.dz - B.dz
    const closing =
      dx * nx + dz * nz - clamp(ra * (A.dead ? A.spin : A.yawRate), -5, 5) + clamp(rb * B.spin, -5, 5)
    if (closing <= 0) return 0
    const impulse = (closing * (closing > 3 ? 1.23 : 1)) / (ia + ib + ra * ra * ja + rb * rb * jb)
    const drag = clamp((dx * nz - dz * nx) / (ia + ib), -impulse * 0.31, impulse * 0.31)
    const fx = nx * impulse + nz * drag,
      fz = nz * impulse - nx * drag
    A.dx -= fx * ia
    A.dz -= fz * ia
    B.dx += fx * ib
    B.dz += fz * ib
    if (A.dead) A.spin = clamp(A.spin + ra * impulse * ja, -7, 7)
    else A.yawRate = clamp(A.yawRate + ra * impulse * ja * (A.player ? 0.22 : 0.65), -3, 3)
    B.spin = clamp(B.spin - rb * impulse * jb, -7, 7)
    const front = A.player && nx * sin(A.a) - nz * cos(A.a) > 0.35
    if (closing > 3.6 && B.rebound <= 0) {
      B.rebound = 0.16
      const side = Math.sign(nx * cos(a.a) + nz * sin(a.a)) || 1
      B.rise = max(B.rise, min(2.4, closing * 0.18))
      stats.rebounds++
      burst(x, a.y + 0.49, z, 13, A.dx * 0.48, A.dz * 0.48)
      if (closing > 6.4) buckle(b, x, a.y + 0.68, z, clamp(closing / 20, 0.35, 0.84), 3, stats)
      if (A.player) {
        bodyHit(side * 0.78)
        shake = max(shake, 0.28)
        A.impactRoll = -side * 0.064
      }
      // Score only the first hard secondary hit per pair.
      if (!A.dead && !B.touched.has(A)) {
        B.touched.add(A)
        if (A.player)
          playerImpact(a, B, nx, nz, min(closing, dx * nx + dz * nz), abs(dx * nz - dz * nx), true)
        else {
          A.stun = A.order ? 0.03 : 0.229
          damage(A, min(9, closing * (A.order ? 0.1 : 0.43)), x, a.y + 0.748, z, -side, true, a)
        }
      }
    }
    return front
  }
  // Solve compound bodies together so an impulse on a trailer also
  // moves its tractor. Iterate only positional constraints after impact.
  function solve(bodies) {
    for (const c of bodies) (c.owner || c).travelBudget = 0.84
    let blocked = false
    for (let pass = 0; pass < 18; pass++) {
      let worst = 0
      for (let j = 0; j < bodies.length; j++)
        for (let k = j + 1; k < bodies.length; k++) {
          const a = bodies[j],
            b = bodies[k],
            A = a.owner || a,
            B = b.owner || b
          if (A === B || A.pin || B.pin) continue
          if ((A.player && A.clearance > B.height + 0.1) || (B.player && B.clearance > A.height + 0.1))
            continue
          const q = overlap(a, b)
          if (!q) continue
          // Clearance is measured from the lowest point of the rotated
          // chassis. An upside-down car on its roof is still an obstacle.
          if (
            (!a.owner && A.dead && A.clearance > B.height + 0.12) ||
            (!b.owner && B.dead && B.clearance > A.height + 0.12)
          )
            continue
          worst = max(worst, q.depth)
          if (pass) separate(A, B, q, 1 / mass(A), 1 / mass(B))
          else if (
            B.dead ? carom(a, b, q) : A.dead ? carom(b, a, { ...q, nx: -q.nx, nz: -q.nz }) : collide(a, b, q)
          )
            blocked = true
        }
      if (!worst || (pass && worst < 0.003)) break
    }
    return blocked
  }
  // Keep the actual hull and its momentum. A short rotating updraft pulls it
  // off the ground before it breaks free on a tangent and falls under gravity.
  function loft(c, q, x, z) {
    const side = x * cos(q.angle) + z * sin(q.angle) > 0 ? 1 : -1
    const live = !c.dead
    if (live) damage(c, c.limit, c.x, c.y + 1, c.z, side, true)
    c.whirled = true
    c.dead = 3.6
    c.landed = 0
    const scale = clamp(1.04 / Math.sqrt(c.mass), 0.71, 1.02)
    c.updraft = { q, age: 0, scale, side }
    c.rise = Math.max(9.4 * scale, c.rise)
    c.spin = q.side * (2.1 + scale * 2)
    if (!c.roll) stats.flips++
    c.angular = side * 1.18
    // Leave the silhouette clear in flight. Break up on first ground impact.
    if (live) c.boom = 3.4
  }
  function tumble(c, dt) {
    c.rebound -= dt
    const lift = c.updraft
    if (lift) {
      const { q, side, scale } = lift
      const x = q.x - c.x,
        z = q.z - c.z,
        d = Math.max(1, hypot(x, z))
      const sn = sin(q.angle),
        cs = cos(q.angle)
      lift.age += dt
      // Let the inner tyres clear the dune before a wide body starts rolling.
      c.angular = damp(c.angular, side * (3.38 + scale * 1.59), 6.5, dt)
      const bend = clamp((lift.age - 0.23) / 0.42)
      const tangent = side * (11 + 5 * scale)
      const forward = 23 + 6 * scale
      const tx = ((x * 0.94 - z * 0.66 * q.side) * 19) / d,
        tz = ((z * 0.94 + x * 0.66 * q.side) * 19) / d
      c.dx = damp(c.dx, tx * (1 - bend) + tangent * cs * bend + forward * sn, 3.6, dt)
      c.dz = damp(c.dz, tz * (1 - bend) + tangent * sn * bend - forward * cs, 3.6, dt)
      c.rise += dt * (28 * scale + 6) * (1 - 0.56 * bend)
      if (lift.age > 0.65) c.updraft = null
    }
    const age = 3.6 - c.dead
    c.dead = max(0.00001, c.dead - dt)
    c.a += c.spin * dt
    c.bank += c.angular * dt
    const height = min(c.height, 3.13),
      top = height * 0.56
    // Support height of a rotated rectangular shell over the terrain.
    const floor = c.W * abs(sin(c.bank)) + top * (abs(cos(c.bank)) - cos(c.bank))
    c.rise -= 17.7 * dt
    c.lift += c.rise * dt
    if (c.lift < floor) {
      const energy = max(0, -c.rise)
      c.lift = floor
      if (energy > 3.5 && c.landed < 3) {
        c.landed++
        if (c.whirled && c.boom > 0) c.boom = dt
        burst(c.x, c.y + 0.27, c.z, 13, c.dx, c.dz)
        smoke(c.x, c.y + 0.33, c.z, c.dx, c.dz)
        if (hypot(h.x - c.x, h.z - c.z) < 17) bodyHit(clamp((c.x - h.x) / 7, -0.86, 0.86))
        if (c.landed === 1) buckle(c, c.x, c.y + height, c.z, 0.57, 2, stats)
        c.angular *= 0.73
      }
      c.rise = energy > 2.16 ? energy * 0.29 : 0
      c.angular *= exp(-dt * 2.38)
      if (age > 0.76 && abs(c.angular) < 3.1) c.angular += dt * (Math.round(c.bank / PI) * PI - c.bank) * 22
    }
    c.clearance = c.lift - floor
    c.spin *= exp(-dt * (c.lift > floor + 0.1 ? 0.55 : 1.85))
    const drag = exp(-dt * (c.lift > floor + 0.1 ? 0.29 : 1.42))
    c.dx *= drag
    c.dz *= drag
    c.v = hypot(c.dx, c.dz)
    c.traveled += dt * c.v
    c.x += c.dx * dt
    c.z += c.dz * dt
    trailer(c, dt)
    surface(c)
    if (c.rear) surface(c.rear)
    c.y += c.lift
    if (c.boom > 0 && (c.boom -= dt) <= 0) {
      const shell = c.rear || c
      const x = shell.x - shell.W * cos(shell.a),
        z = shell.z - shell.W * sin(shell.a)
      buckle(shell, x, shell.y + 1.56, z, 1, c.mass > 2 ? 8 : 4, stats)
      if (!c.bike && c.mass > 1.11) shearWheel(c, c.W, c.L * 0.68, stats)
      fx.erupt(c.x, c.y + c.height * 0.39, c.z, c.dx, c.dz, min(1.54, c.mass), c)
      burst(c.x, c.y + 1.14, c.z, 23, c.dx, c.dz)
    }
  }
  function pitBlast(c, ground) {
    if (!c.pin.wrecked) stats.wrecks++
    const side = clamp((c.x - h.x) * 0.08, -0.84, 0.84)
    scatter(c, stats)
    burst(c.x, ground + 0.09, c.z, 27, 0, 0)
    fx.erupt(c.x, ground - 1.41, c.z, 0, 0, c.mass > 2 ? 1.63 : 1.21, null, true)
    wreckSound(c, side)
    shake = max(shake, 0.12)
    c.root.visible = false
  }
  function hazard(c, hero, side, amount, fire) {
    if (c.dead) return
    if (c === hero) {
      wear(amount, side, true)
      bodyHit(side)
      c.impactRoll += 0.071 * side
      c.dx *= 0.86
      c.dz *= 0.86
      shake = max(shake, 0.12)
      burst(c.x, c.y + 0.76, c.z, 10, c.dx, c.dz, fire)
      if (fire) fx.erupt(c.x, c.y + 0.5, c.z, c.dx, c.dz, 0.53)
    } else {
      damage(c, fire ? c.limit : 8, c.x, c.y + 1, c.z, side, true)
      if (c.dead && fire) {
        c.rise += 6
        c.spin += side * 5
      }
    }
  }
  function landing(car, x, y, z, side, rear = false) {
    if (!car) {
      fx.erupt(x, y + 0.21, z, 0, 0, 0.53)
      burst(x, y + 0.14, z, 9, 0, 0)
      return
    }
    wear(0.082, side, true)
    car.strike = { age: 0, side, rear, cause: 'jumper' }
    car.dx *= 0.94
    car.dz *= 0.94
    stats.received++
    bodyHit(side)
    burst(x, y, z, 28, car.dx, car.dz)
    const scale = car.bike ? 0.84 : car.mass > 2 ? 1.39 : 1.12
    fx.erupt(x, y + 0.09, z, car.dx, car.dz, scale, null, true)
    shake = max(shake, 0.43)
  }
  // The occasional low hit follows an actual exposed wheel. Never detach
  // the belt of a tracked vehicle or a wheel on the far side of the body.
  function hub(c, time) {
    if (
      time < s.nextTyre ||
      c.order ||
      c.track ||
      c.bike ||
      c.hubLoss ||
      c.v < 12 ||
      c.left ||
      c.scars < 3.9 ||
      c.scars + 2 >= c.limit
    )
      return
    const dx = h.x - c.x,
      dz = h.z - c.z
    const side = dx * cos(c.a) + dz * sin(c.a)
    if (abs(side) < c.W * 0.9) return
    const along = dz * cos(c.a) - dx * sin(c.a)
    let pick,
      dist = Infinity
    for (const w of c.wheels) {
      if (!w.m.visible || w.m.parent !== c.root || w.s * side <= 0) continue
      const d = abs(w.m.position.z - along)
      if (d < dist) {
        pick = w
        dist = d
      }
    }
    return pick
  }
  function lowHit(c, w, pan, time) {
    const { x, z } = w.m.position
    const px = c.x + x * cos(c.a) - z * sin(c.a),
      pz = c.z + x * sin(c.a) + z * cos(c.a)
    damage(c, 1.38, px, c.y + w.r, pz, pan)
    shearWheel(c, x, z, stats)
    s.mark.dx = x
    s.mark.dz = z
    s.mark.hub = w.r
    stats.blowouts++
    const heavy = !!c.trailer || c.mass > 2.61 || c.axes.length > 2
    s.nextTyre = time + 2.65 + (c.rank % 4) * 0.43
    c.blowout = { x, z, side: w.s, heavy, age: 0, next: 0, pan }
    c.attack = 0
    c.bounce = 0.126
    c.yawRate = 0
    burst(px, c.y + w.r, pz, 9, c.dx, c.dz)
    tyreSound(pan, heavy)
  }
  // Let momentum carry the shell past the missing corner. As the rim
  // digs in, either the remaining axles catch it or the car trips over.
  function skid(c, dt) {
    const b = c.blowout
    b.age += dt
    const turn = b.side * (b.z < 0 ? 1 : -1)
    const grip = b.heavy ? 0.42 : 1
    const bite = clamp(b.age / 0.18)
    const swerve = bite * (1 - clamp((b.age - 0.34) / 0.29))
    c.a += dt * turn * grip * swerve * (1.52 + 0.042 * c.v)
    const cs = cos(c.a),
      sn = sin(c.a)
    const slip = c.dx * cs + c.dz * sn
    const resistance = exp(-dt * (0.25 + 0.34 * bite))
    const drag = slip * (1 - exp(-dt * (b.heavy ? 2.4 : 0.77)))
    c.dx = c.dx * resistance - cs * drag
    c.dz = c.dz * resistance - sn * drag
    c.impactRoll = -b.side * grip * bite * 0.22
    const x = c.x + b.x * cs - b.z * sn,
      z = c.z + b.x * sn + b.z * cs
    if (b.age >= b.next) {
      b.next += 0.061
      smoke(x, c.y + 0.15, z, c.dx, c.dz)
      wheelSparks(c, x, z, 0.17, 3)
    }
    if (!b.heavy && b.age > 0.32 && abs(slip) > 8.2 && c.v > 12) {
      const sign = -Math.sign(slip)
      const lean = c.impactRoll - c.wobble * 0.106
      const energy = clamp((abs(slip) - 8) / 13)
      damage(c, c.limit, x, c.y + 0.38, z, b.pan, true)
      if (!c.roll) stats.flips++
      stats.tripRolls++
      c.bank = lean
      c.roll = sign
      c.angular = sign * (6.65 + energy * 2.4)
      c.spin = turn * (1.4 + energy)
      c.rise = 4.6 + energy * 2.1
      c.boom = 0.43 + energy * 0.16
      c.impactRoll = 0
    } else if (b.age > 0.65) {
      c.blowout = null
      c.stun = 0.22
    }
  }
  function step(dt, time, bodies, leap) {
    shake *= exp(-13 * dt)
    let best = null,
      range = 27,
      close = 1e4
    for (let c of pack) {
      if (c.riderOut) c.fall = min(1, c.fall + dt * 3.8)
      if (c.dead || c.retreat || c.blowout) continue
      const dx = c.x - h.x,
        dz = c.z - h.z,
        d = hypot(dx, dz)
      close = min(close, d)
      const front = dx * sin(h.a) - dz * cos(h.a)
      // Let the convoy reach the visible flanks before the rider responds.
      const merit = d + (c.left ? 24 : 0) + (front < -9 ? 26 : 0) - (s.lock === c ? 4 : 0)
      if (front < -11 || d > 23 || (c.order === 1 && front < 0)) continue
      if ((leap?.a !== c || leap.p) && merit < range) {
        best = c
        range = merit
      }
      c.aim += clamp(wrap(atan2(-dx, dz) - c.a - c.aim), -dt * 4, dt * 4)
      c.pitch = atan2(h.height * 0.73 - c.seat[1] - 0.4, d)
    }
    s.delay -= dt
    s.reply -= dt
    if (s.flight && (s.flight.after -= dt) <= 0) {
      const { c, alternate, wheel } = s.flight
      if (
        wheel &&
        !c.dead &&
        pack.includes(c) &&
        wheel.m.visible &&
        !c.hubLoss &&
        c.scars + 1.38 < c.limit &&
        !c.retreat
      )
        lowHit(c, wheel, clamp(((c.x - h.x) * cos(h.a) + (c.z - h.z) * sin(h.a)) / 6, -1, 1), time)
      else if (!c.dead && pack.includes(c))
        damage(
          c,
          alternate ? 9 : 1.38,
          c.x,
          c.y + c.height * 0.68,
          c.z,
          clamp(((c.x - h.x) * cos(h.a) + (c.z - h.z) * sin(h.a)) / 6, -1, 1),
        )
      s.flight = null
    }
    if (riposte) {
      const r = riposte
      r.elapsed += dt
      if (r.elapsed >= 0.226) {
        riposte = null
        if (!r.c.dead && hypot(h.x - r.x, h.z - r.z) < h.W + 1) {
          burst(r.x, h.y + h.height * 0.68, r.z, 9, h.dx * 0.73, h.dz * 0.73)
          bodyHit(r.side)
          shake = max(shake, 0.15)
          stats.received++
          wear(0.006, r.side)
          h.dx *= 0.943
          h.dz *= 0.943
        }
      }
    }
    s.lock = best
    if (best) {
      const dx = best.x - h.x,
        dz = best.z - h.z,
        d = hypot(dx, dz)
      const side = clamp((dx * cos(h.a) + dz * sin(h.a)) / 7, -1, 1)
      const turn = wrap(atan2(dx, -dz) - h.a - h.aim)
      h.aim += clamp(turn, -dt * 5.93, dt * 5.93)
      h.pitch = atan2(best.y + best.height * 0.7 - h.y - h.seat[1] - 0.431, max(d, 1.2))
      if (s.reply < 0 && d < 22 && !best.stun && !best.riderOut) {
        s.reply = 1.89 + rand() * 0.71 - stats.pressure * 0.194
        best.kick = 1
        replySound(side, best, d)
        riposte = {
          c: best,
          x: h.x + h.dx * 0.226 + 2.7 * (rand() - 0.5),
          z: h.z + h.dz * 0.226 + 2 * (rand() - 0.5),
          side,
          elapsed: 0,
        }
      }
      if (!s.flight && s.delay < 0 && abs(turn) < 0.31) {
        if (!s.remaining) {
          s.cycle++
          h.alt = s.cycle % 3 === 2
          s.remaining = h.alt ? 3 : 14
          movement(h.alt ? 2 : 1)
          s.delay = h.alt ? 0.62 : 0.48
        } else {
          s.alternate = h.alt
          s.remaining--
          s.count++
          stats.shots++
          s.delay = h.alt ? 0.777 : 0.088 + rand() * 0.022
          if (!s.remaining) s.delay += 0.36
          const span = h.alt ? 0.155 + d * 0.008 : 0.021 + d * 0.00115
          const wheel = !h.alt && (s.count + best.rank) % 4 === 0 && hub(best, time)
          s.flight = { c: best, wheel, dx: 0, dz: 0, after: span, span, alternate: h.alt, contact: true }
          h.kick = h.alt ? 1 : 0.65
          if (wheel) {
            const { x, z } = wheel.m.position
            s.aim.set(
              best.x + x * cos(best.a) - z * sin(best.a),
              best.y + wheel.r,
              best.z + x * sin(best.a) + z * cos(best.a),
            )
            h.pitch = atan2(s.aim.y - h.y - h.seat[1] - 0.431, max(d, 1.2))
          } else if (best.mass > 1.4 && !best.riderOut && !h.alt) {
            const [x, y, z] = best.seat
            s.aim.set(
              best.x + x * cos(best.a) - z * sin(best.a),
              best.y + y + 0.44,
              best.z + x * sin(best.a) + z * cos(best.a),
            )
          } else s.aim.set(best.x, best.y + best.height * 0.69, best.z)
          volley(side * 0.61, h.alt, s.cycle, s.remaining === (h.alt ? 2 : 13))
        }
      }
    }
    fx.step(dt)
    fire.step(dt, stats)
    simulateFX(dt)
    stepScrap(dt, h, false, bodies, stats)
    return close
  }
  function wreck(c) {
    s.flight = null
    riposte = null
    shake = 0
    fx.reset()
    fire.reset()
    strobe.reset()
    scatter(c, stats)
    burst(c.x, c.y + 1.1, c.z, 53, 0, 0)
    for (const other of pack) {
      const dx = other.x - c.x,
        dz = other.z - c.z
      other.delay = Math.min(0.71, hypot(dx, dz) / 35)
      other.boom = 0
    }
  }
  function fallout(dt, t) {
    for (const c of pack) {
      if (c.pin) {
        c.root.visible = false
        continue
      }
      if (c.dead) {
        tumble(c, dt)
        continue
      }
      if (t < c.delay) {
        c.x += c.dx * dt * 0.53
        c.z += c.dz * dt * 0.53
        c.traveled += c.v * dt * 0.53
        trailer(c, dt)
        surface(c)
        if (c.rear) surface(c.rear)
        continue
      }
      const a = atan2(c.z - h.z, c.x - h.x)
      c.dx = cos(a) * 12
      c.dz = sin(a) * 12
      c.spin = 2.64
      c.angular = c.rear ? 0 : 4.6
      c.lift = c.landed = 0
      c.rise = 7.3
      c.dead = 3.6
      c.boom = c.delay < 0.49 ? 0.116 : 0
      shearWheel(c, -c.W, c.L, stats)
    }
    fx.step(dt)
    simulateFX(dt)
    stepScrap(dt, h)
  }
  function draw(dt, active, ending = -1) {
    strobe.draw(dt, active ? s : null)
    arc(active ? s.flight : null)
    returnFlash.visible = tracer.visible = false
    uni.reply.value.w = 0
    if (active && riposte && !riposte.c.dead && !riposte.c.riderOut) {
      const { c, x, z, elapsed } = riposte
      c.rider.tip.getWorldPosition(origin)
      target.set(x, h.y + h.height * 0.7, z)
      tracer.visible = true
      tracer.position.copy(origin).lerp(target, elapsed / 0.226)
      tracer.lookAt(origin)
      tracer.scale.z = 1.138
      if (elapsed < 0.108) {
        returnFlash.visible = true
        returnFlash.position.copy(origin)
        returnFlash.lookAt(origin.clone().multiplyScalar(2).sub(target))
        strike(returnFlash, elapsed / 0.108, c.rank % 3 || 0)
        returnFlash.scale.setScalar(0.83)
        uni.reply.value.set(origin.x, origin.y, origin.z, 2.1 * (1 - elapsed / 0.11))
      }
    }
    fx.draw(ending)
    fire.draw()
    return shake
  }
  return { draw, step, skid, pitBlast, reset, wreck, fallout, tumble, solve, landing, hazard, loft }
}

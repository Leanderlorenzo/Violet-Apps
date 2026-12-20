// A chain of sandstone buttresses, fixed in the desert once the pass is
// in view. Every other ledge sheds its outer face into the ravine.
import { T, Build, mat, throughDust, scene, cos, sin, rng, TAU, clamp, hypot, wrap, atan2 } from './core.js'
import { level } from './sand.js'
import { smoke, burst } from './effects.js'
import { thunder, bodyHit } from './audio.js'

function touches(part, p, height) {
  if (p.y - p.r > part.y + Math.min(height, 3.5) || p.y + p.r < part.y) return false
  const dx = part.x - p.x,
    dz = part.z - p.z,
    cs = cos(part.a),
    sn = sin(part.a)
  return (
    Math.abs(dx * cs + dz * sn) <= part.W + p.r * 0.86 && Math.abs(dz * cs - dx * sn) <= part.L + p.r * 0.86
  )
}

function sandstone(seed, small) {
  const b = new Build(),
    rand = rng(seed)
  const sides = small ? 8 : 13
  const face = Array.from({ length: sides }, (_, j) => {
    const a = (TAU * (j + 0.32 * rand())) / sides
    const d = 0.85 + rand() * 0.24
    return [cos(a) * d, sin(a) * d, rand()]
  })
  let prev
  const ledges = small
    ? [
        [0, 0.59],
        [0.23, 1.05],
        [0.69, 0.96],
        [0.98, 0.58],
      ]
    : [
        [0, 1.07],
        [0.22, 1.04],
        [0.368, 0.86],
        [0.39, 0.93],
        [0.47, 0.88],
        [0.5, 0.79],
        [0.63, 0.78],
        [0.642, 0.85],
        [0.685, 0.81],
        [0.755, 0.66],
        [0.94, 0.67],
        [0.956, 0.73],
        [0.99, 0.69],
        [1, 0.55],
      ]
  for (const [height, width] of ledges) {
    const row = face.map(([x, z, p]) => {
      const w = width * (0.96 + 0.09 * rand())
      return [
        w * x + 0.112 * height,
        height + 0.019 * (rand() - 0.5) + 0.047 * (p - 0.5),
        w * z - 0.065 * height,
      ]
    })
    if (prev)
      for (let j = 0; j < sides; j++) {
        const n = (j + 1) % sides,
          v = face[j][2]
        const hue =
          height === 0.5 || height === 0.755 || height === 1
            ? 0xffc581
            : height === 0.39 || height === 0.642
              ? 0x854027
              : v > 0.74
                ? 0xc3734b
                : 0xd68c57
        b.q(prev[j], prev[n], row[n], row[j], hue, 79, 0.78 + 0.18 * v, 1)
      }
    prev = row
  }
  for (let i = 0; i < sides; i++) b.tri(prev[i], prev[(i + 1) % sides], [0, 1.07, 0], 0xf9bd80, 79)
  return b.geo()
}
function batch(geo, name, n) {
  const m = new T.InstancedMesh(geo, mat, n)
  m.instanceMatrix.setUsage(T.DynamicDrawUsage)
  m.name = name
  m.frustumCulled = false
  m.visible = false
  scene.add(m)
  return m
}
const smooth = (x) => clamp(x) ** 2 * (3 - 2 * clamp(x))
export function canyon() {
  const stone = batch(sandstone(125, false), 'Sandstone', 94)
  const reveal = throughDust(stone, -8, 'x')
  const fragments = batch(sandstone(297, true), 'Falling shale', 80)
  const obj = new T.Object3D()
  let walls = [],
    chips = [],
    next,
    entered,
    rand,
    warning,
    hitAt,
    chipAt,
    clear,
    ordinal,
    nearest
  function reset() {
    walls.length = chips.length = 0
    next = 309
    reveal(0)
    ordinal = 0
    warning = hitAt = chipAt = 0
    clear = true
    stone.visible = fragments.visible = false
  }
  function start(h, a, t, stats) {
    entered = t
    rand = rng(538 + ordinal * 91)
    stats.passesEntered++
    const sn = sin(a),
      cs = cos(a)
    for (let i = 0; i < 5; i++) {
      const bend = sin(i * 1.15) * 2.1
      for (const side of [-1, 1]) {
        const u = 223 + i * 15 + rand() * 2
        const off = (i === 0 ? 22 : 18 + rand() * 2) * side + bend
        const x = h.x + off * cs + sn * u,
          z = h.z + off * sn - cs * u
        const faces = []
        const height = 18 + rand() * 16
        for (let n = 0; n < 8; n++) {
          const far = n > 3
          const run = n === 0 ? 0 : rand() * 15 - 7.5
          const flank = n === 0 ? 0 : far ? 6 + rand() * 10 : rand() * 6 - 3
          const radius = n === 0 ? 10 : far ? 5 + rand() * 7 : 2 + rand() * 3.9
          const rise =
            n === 0 ? height : far ? height * (0.82 + 0.73 * rand()) : height * (0.34 + 0.71 * rand())
          faces.push({
            x: x + cs * flank * side + sn * run,
            z: z + sn * flank * side - cs * run,
            base: level(x + cs * flank * side + sn * run, z + sn * flank * side - cs * run),
            height: rise,
            radius,
            rot: rand() * 6.28,
          })
        }
        walls.push({
          x,
          z,
          side,
          faces,
          sn,
          cs,
          a,
          falling: side === ((i + ordinal) % 2 ? 1 : -1),
          triggered: false,
        })
      }
    }
    ordinal++
  }
  function crumble(w, t, stats) {
    w.triggered = true
    stats.falls++
    warning = t + 1.4
    thunder(w.side, 0.34)
    for (let i = 0; i < 14; i++) {
      const r = i === 0 ? 1.94 : i < 4 ? 0.86 + rand() * 0.63 : 0.19 + rand() * 0.51
      const along = rand() * 7 - 3.5,
        inward = -w.side * (6.9 + rand())
      // The outer chips skip farther across the pass than the heavy slabs.
      const v = -w.side * (i === 0 ? 4.35 : (i >= 8 ? 6.12 : 2.1) + rand() * 3.23)
      const x = w.x + w.cs * inward + w.sn * along,
        z = w.z + w.sn * inward - w.cs * along
      const y = level(x, z) + 12 + rand() * 6
      smoke(x, y, z, 0, 0)
      chips.push({
        x,
        y,
        z,
        r,
        vx: w.cs * v + w.sn * along * 0.45,
        vz: w.sn * v - w.cs * along * 0.45,
        vy: rand() * 2.5,
        rot: rand() * 5,
        spin: -w.side * (1.3 + rand() * 3.2),
        side: w.side,
        age: 0,
        contacts: new Set(),
        bounces: 0,
      })
    }
  }
  function step(dt, t, h, heading, distance, cars, stats, combat, clearAhead, wear) {
    if (!walls.length && distance >= next && t > 21.3 && clearAhead) {
      start(h, heading, t, stats)
      next = distance + 773
    }
    if (!walls.length) return 0
    nearest = Infinity
    clear = true
    let change = 0
    const convoy = [h, ...cars]
    for (const w of walls) {
      const dx = w.x - h.x,
        dz = w.z - h.z
      const ahead = dx * w.sn - dz * w.cs
      const lateral = dx * w.cs + dz * w.sn
      nearest = Math.min(nearest, hypot(dx, dz))
      // Scenery stays in view well after the exit. Check the route to the
      // next pickup or pit instead of waiting for the entire pass to despawn.
      const forward = dx * sin(heading) - dz * cos(heading)
      if (forward > -24 && forward < 158 && Math.abs(dx * cos(heading) + dz * sin(heading)) < 49)
        clear = false
      if (
        !w.triggered &&
        w.falling &&
        ahead < clamp(h.v * 1.52, 31, 68) &&
        ahead > 14 &&
        Math.abs(lateral) < 36
      )
        crumble(w, t, stats)
      if (Math.abs(lateral) > 55 || Math.abs(ahead) > 52) continue
      for (const c of convoy) {
        if (c.dead) continue
        const x = c.x - w.x,
          z = c.z - w.z,
          rr = 9.05 + c.W
        const d = hypot(x, z)
        if (d >= rr) continue
        const nx = x / (d || 1),
          nz = z / (d || 1)
        const hit = Math.max(0, -c.dx * nx - c.dz * nz)
        // A reserve can enter behind a rock or approach a ledge from
        // outside the active pass. Ease it free over successive ticks.
        const correction = c === h ? rr - d : Math.min(rr - d, 48 * dt)
        c.x += nx * correction
        c.z += nz * correction
        c.dx += nx * hit * 1.12
        c.dz += nz * hit * 1.12
        if (c === h) {
          // Follow the line of the pass on the inside wall. Switching to
          // the nearest tangent on every round pillar can turn the rig back.
          const inside = (nx * w.cs + nz * w.sn) * w.side < -0.18
          const bend = wrap(atan2(-nz, -nx) - heading)
          const tangent = Math.abs(bend) > Math.PI / 2 ? wrap(bend + Math.PI) : bend
          const exit = w.a + (Math.cos(heading - w.a) < -0.38 ? Math.PI : 0)
          const away = wrap(exit - heading) - w.side * 0.23 * Math.cos(exit - w.a)
          change = clamp(inside ? away : tangent, -2.1 * dt, 2.1 * dt)
          if (hit > 8 && t > hitAt) {
            hitAt = t + 0.83
            bodyHit(w.side)
            burst(c.x, c.y + 0.67, c.z, 11, c.dx, c.dz, false)
          }
        } else if (hit > 9) c.stun = 0.26
      }
    }
    for (let i = chips.length - 1; i >= 0; i--) {
      const p = chips[i]
      p.age += dt
      if (p.age > 5) {
        chips.splice(i, 1)
        continue
      }
      p.vy -= 20 * dt
      p.x += p.vx * dt
      p.z += p.vz * dt
      p.y += p.vy * dt
      p.rot += p.spin * dt
      const floor = level(p.x, p.z) + p.r * 0.56
      if (p.y < floor) {
        const speed = -p.vy
        if (speed > 5 && p.bounces < 3) {
          for (let n = 0; n < (p.r > 1 ? 5 : 1); n++)
            smoke(p.x + rand() - 0.5, floor + 0.21, p.z + rand() - 0.5, p.vx, p.vz)
          if (p.r > 1.6) {
            thunder(p.side, 0.39)
            burst(p.x, p.y, p.z, 14, p.vx, p.vz, false)
          }
        }
        p.bounces++
        p.y = floor
        p.vy = speed > 2 ? speed * 0.31 : 0
        p.vx *= 0.57
        p.vz *= 0.57
        p.spin *= 0.7
      }
      if (p.r < 0.24 || p.age > 3.35) continue
      for (const c of convoy) {
        if (c.dead || c.flight || p.contacts.has(c)) continue
        const part = touches(c, p, c.height) ? c : c.rear && touches(c.rear, p, 3.27) ? c.rear : null
        if (!part) continue
        p.contacts.add(c)
        if (c === h && t > chipAt) {
          const sn = sin(part.a),
            cs = cos(part.a)
          const offset = (p.x - part.x) * cs + (p.z - part.z) * sn
          const side = Math.abs(offset) > 0.12 ? Math.sign(offset) : p.side
          const fall = clamp(-p.vy / 20)
          const heft = clamp((p.r - 0.26) / 1.56)
          const rear = part !== h
          const strength =
            ((0.44 + 0.51 * heft + 0.36 * fall) * (rear ? 0.74 : 1)) / Math.sqrt(clamp(c.mass, 0.85, 2.4))
          chipAt = t + 0.265
          stats.rockKicks++
          // Deflect the chassis away from contact. A trailer strike tugs
          // the hitch in the opposite yaw direction to a front impact.
          const push = -side * 4.8 * strength
          const drag = Math.min(Math.max(0, c.v - 3), (1.7 + 3.5 * heft) * strength)
          c.dx += cs * push - sn * drag
          c.dz += sn * push + cs * drag
          c.yawRate += push * (rear ? -0.31 : 0.23)
          c.impactRoll += side * strength * 0.137
          if (!c.strike || c.strike.age > 0.28)
            c.strike = { age: 0, side, rear, cause: 'rock', strength: strength * 1.08 }
          bodyHit(side * 0.64)
          smoke(p.x, p.y, p.z, p.vx, p.vz)
          if (fall > 0.28 || heft > 0.3) burst(p.x, p.y, p.z, 7, c.dx * 0.36, c.dz * 0.36, false)
          if (p.r >= 0.86 && t > hitAt) {
            hitAt = t + 0.85
            stats.rockHits++
            wear(0.009 + 0.011 * heft, side)
          }
        } else if (c !== h && p.r >= 0.78) {
          stats.rockHits++
          combat.hazard(c, h, p.side, 0.035, false)
        }
        p.vx = c.dx * 0.59 - p.vx * 0.69
        p.vz = c.dz * 0.59 - p.vz * 0.69
        p.vy = 2.1 + Math.max(0, -p.vy) * 0.23
        p.spin = -p.spin * 1.25
        break
      }
    }
    if (nearest > 249 && t - entered > 4 && !chips.length) {
      walls.length = chips.length = 0
    }
    return change
  }
  function draw(t) {
    let count = 0
    // Fixed world coordinates from first sight to last. Air clears as we approach.
    const open = walls.length ? smooth((t - entered) / 3.4) * (1 - smooth((nearest - 56) / 184)) : 0
    for (const w of walls) {
      for (const f of w.faces) {
        obj.position.set(f.x, f.base - 11, f.z)
        obj.scale.set(f.radius, f.height + 11, f.radius)
        obj.rotation.set(0, f.rot, 0)
        obj.updateMatrix()
        stone.setMatrixAt(count++, obj.matrix)
      }
    }
    stone.count = count
    reveal(open)
    if (count) {
      stone.instanceMatrix.needsUpdate = true
    }
    count = 0
    for (const p of chips) {
      const r = p.r * (1 - smooth((p.age - 3.58) / 1.42))
      obj.position.set(p.x, p.y - r * 0.75, p.z)
      obj.scale.set(r, r * 1.43, r * 0.92)
      obj.rotation.set(p.rot * 0.52, p.rot, p.rot * 0.74)
      obj.updateMatrix()
      fragments.setMatrixAt(count++, obj.matrix)
    }
    fragments.visible = count > 0
    if (count) {
      fragments.count = count
      fragments.instanceMatrix.needsUpdate = true
    }
  }
  return {
    step,
    draw,
    reset,
    message: (t) => (t < warning ? 'Rockfall' : ''),
    get clear() {
      return clear
    },
    get walls() {
      return walls
    },
    get chips() {
      return chips
    },
  }
}

import { T, camera, uni, TAU, sin, cos, clamp, mix, max, min, exp, rng } from './core.js'
import { level } from './sand.js'

const ease = (t) => {
  const u = clamp(t)
  return u * u * (3 - 2 * u)
}
const out = (t) => 1 - (1 - clamp(t)) ** 3
const rand = rng(444)
const drops = Array.from({ length: 74 }, (_, i) => {
  const a = i * 2.4 + rand() * 0.38,
    s = rand(),
    speed = 17 + 32 * s
  return {
    dx: cos(a) * speed,
    dz: sin(a) * speed,
    dy: 11 + rand() * 53,
    size: 0.036 + rand() * 0.152,
    tail: 0.042 + rand() * 0.312,
    spin: rand() * 6,
    heat: 0.21 + rand() * 0.38,
    life: 0.57 + rand() * 1.24,
    delay: rand() * 0.34,
  }
})
const noise = Array.from({ length: 248 }, () => rand())

// The finale is a set of timed, intersecting volumes, all anchored at
// the last wheel contact. No time from this shot counts towards distance.
export function crown(fire, trail, h, t) {
  const x = h.x,
    y = h.pin ? h.pin.ground - 1.24 : h.y,
    z = h.z
  const tick = Math.floor(t * 16) / 16
  const lift = out(t / 2.84)
  const height = 2 + 19.4 * lift + 1.6 * t
  const spread = 1.23 + 4.8 * out(t / 1.47) + 0.4 * t
  const heat = 1 - ease((t - 0.53) / 3.22)
  const wind = 0.27 * t * t
  const shot = { x0: x, y: y + 1.12, z0: z }
  const jet = Math.min(t, 3.82)
  for (const q of drops) trail.arc(shot, q, t - q.delay)
  // The first, incandescent pulse. Fragments shoot clear of the dark rim.
  const impact = out(t / 0.26) * (1 - ease((t - 0.18) / 0.71))
  if (impact > 0)
    for (let i = 0; i < 17; i++) {
      const a = i * 2.4,
        b = noise[i]
      fire.puff(
        x + cos(a) * 3.44 * impact,
        y + impact * (1.48 + 4.16 * b),
        z + sin(a) * 3.44 * impact,
        (1.8 + b * 2.1) * impact,
        1.16,
        0.33 * sin(a),
        a + t,
        1.52 - 0.39 * b - 0.91 * t,
        i + tick * 4,
        1,
      )
    }
  // Skirt of cooler dust racing along the sand, with a second trailing bank.
  for (let i = 0; i < 66; i++) {
    const n = noise[i],
      near = i >= 39
    const a = i * 2.39996
    const u = clamp((t - 0.069 * n) / (near ? 1.74 : 1.42))
    const speed = near ? 6.6 : 15.91
    const r = (0.5 + speed * out(u)) * (0.88 + 0.21 * n) + 0.69 * t
    const px = x + cos(a) * r,
      pz = z + sin(a) * r
    const size = (0.89 + 1.39 * n) * out(u * 5.29) * (1 - ease((t - (near ? 2.47 : 0.93) - n) / 2.43))
    const base = level(px, pz)
    fire.puff(
      px,
      base + size * 0.32,
      pz,
      size * (near ? 1.81 : 1.32),
      0.44 + 0.39 * n,
      0.051,
      a + t,
      near ? -0.53 + 0.9 * heat - 1.49 * u : uni.twilight.value * (0.94 - 0.74 * heat),
      i + tick * 3,
      near ? -0.31 - n * 0.56 : 2,
    )
  }
  // The column narrows halfway up. Bright openings follow the rising cap.
  for (let i = 0; i < 51; i++) {
    const n = noise[80 + i],
      a = i * 2.4 + t * (0.26 + n * 0.17)
    const v = (i + 0.48) / 51
    const swell = out((t + 0.04 - v * 0.19) / 0.62)
    const waist = 1.38 + 1.88 * (2 * v - 1) ** 2
    const liftY = v * height
    const r = waist * (0.22 + 0.34 * n) * swell
    const size = (waist * (0.48 + n * 0.46) + 0.38) * swell
    const flame = 0.06 + 0.44 * n + 0.26 * sin(19 * v - jet * 5) + 0.11 * sin(6 * a) - 0.99 * (1 - heat)
    fire.puff(
      x + wind * v + cos(a) * r,
      y + 0.4 + liftY,
      z + sin(a) * r,
      size,
      1.46 + 0.24 * sin(a),
      0.22 * sin(a),
      a,
      flame,
      i + tick * 4,
      n > 0.79 ? -0.39 : heat,
    )
    if (i % 2 === 0) {
      const px = x + wind * v + cos(a) * (r + size * 0.74),
        pz = z + sin(a) * (r + size * 0.74)
      fire.puff(
        px,
        y + liftY,
        pz,
        size * (0.39 + n * 0.23),
        0.95,
        0.12,
        a,
        flame - 0.22,
        i + tick * 2.3,
        n > 0.74 ? -0.78 : heat,
      )
    }
  }
  // The underside overhangs the stem. Each set of rolls turns outward
  // and under at a different rate, with little torn wisps along the lip.
  const px = x + wind
  for (let i = 0; i < 62; i++) {
    const n = noise[144 + i],
      outer = i < 24,
      inner = i >= 44
    const u = out((t - 0.064 - 0.17 * n) / 0.63)
    const roll = jet * (1.71 + 0.43 * n) + i * 0.73
    const a = i * 2.39996 + 0.08 * t
    const radius =
      spread * u * (outer ? 0.964 + 0.133 * sin(roll) : inner ? 0.18 + 0.21 * n : 0.56 + 0.13 * n)
    const offset = outer ? -0.69 + 1.25 * cos(roll) + 0.61 * n : inner ? 2.61 + 1.06 * n : 1.03 + 0.91 * n
    const size = (outer ? 1.69 + n * 1.14 : 2.35 + 1.12 * n) * u * (0.82 + 0.34 * lift)
    const cx = px + cos(a) * radius,
      cy = y + height + u * offset,
      cz = z + sin(a) * radius
    const v = 0.88 + 0.36 * sin(i * 3.68 + jet * 1.37) + 0.12 * n - (inner ? 0.31 : 0) - 1.23 * (1 - heat)
    const steam = outer && i % 4 === 0
    fire.puff(
      cx,
      cy,
      cz,
      size,
      outer ? 0.91 : 1.17,
      0.23 * sin(roll),
      a + jet * 0.49,
      steam ? v - 0.84 : v,
      i + tick * 3.2,
      steam ? -0.71 : heat,
    )
    if (!outer) {
      // Unequal scallops pick up the skylight along the crest.
      const tumble = a + 2.7 * n + jet * 0.83
      const r = size * (0.36 + 0.21 * noise[i + 41])
      fire.puff(
        cx + size * 0.71 * sin(tumble),
        cy + size * 0.78,
        cz + size * 0.62 * cos(tumble),
        r,
        0.88,
        0.13,
        tumble,
        v - 0.38,
        i * 0.72 + tick * 3,
        inner && n > 0.59 ? -0.62 : heat,
      )
    }
    if (outer) {
      const plume = size * (0.43 + 0.24 * noise[i + 200])
      const r = radius + size * 0.73
      fire.puff(
        px + cos(a) * r,
        cy + size * 0.64 * sin(roll),
        z + sin(a) * r,
        plume,
        1.14,
        0.11,
        a + jet,
        v - 0.55,
        2 * i + tick * 4,
        i % 3 ? -0.42 - n * 0.46 : heat,
      )
      fire.puff(
        px + cos(a) * (r + 0.51),
        cy + size * 0.73 * sin(roll) + plume * 0.83,
        z + sin(a) * (r + 0.51),
        plume * 0.46,
        0.96,
        0.11,
        a + jet,
        v - 0.82,
        i + tick * 3.6,
        -0.91,
      )
    }
  }
  // A thinner collar separates from the underside and lingers below it.
  const ring = ease((t - 0.34) / 0.65) * (1 - ease((t - 1.9) / 1.65))
  if (ring > 0)
    for (let i = 0; i < 46; i++) {
      const a = (TAU * i) / 46
      const r = 3.14 + 3.61 * out((t - 0.34) / 1.77) + 0.16 * sin(a * 6 + 2 * t)
      fire.puff(
        x + wind * 0.67 + cos(a) * r,
        y + height * 0.65 + 0.24 * sin(5 * a + t),
        z + sin(a) * r,
        (0.74 + 0.52 * noise[i]) * ring,
        0.42,
        0.17 * sin(a),
        a,
        -0.41,
        i + tick * 2,
        -0.94,
      )
    }
  uni.blast.value.set(x, y + 2, z, 12 * exp(-t * 4.5) + 2.1 * heat)
  uni.afterglow.value.set(x, t, z, 3.7 + 3.61 * lift)
}

// Pull out along the current chase bearing. The ground remains in view
// while the camera tilts up, including on a tall phone and after rotation.
const eye = new T.Vector3(),
  target = new T.Vector3(),
  start = new T.Quaternion()
export function crane(h, angle, t) {
  const aspect = camera.aspect
  const along = max(44.3, 23.9 / max(0.31, aspect))
  const back = out(t / 1.75)
  const scale = 0.5 / Math.tan((camera.fov * Math.PI) / 360)
  const length = along * scale * 1.14
  const rotation = angle + 0.21 * ease(t / 3.6)
  const height = 6.93 + 2.71 * back
  const bias = aspect > 1.25 ? ease((t - 1.47) / 1.38) * 0.178 * length : 0
  const cx = h.x + 0.27 * t * t * 0.65 - bias * cos(angle)
  const cz = h.z - bias * sin(angle)
  const base = h.pin ? h.pin.ground : h.y
  eye.set(cx - sin(rotation) * length, base + height, cz + cos(rotation) * length)
  target.set(cx, base + mix(1.83, 14.06, ease(t / 1.54)) + 1.42 * ease((t - 1.92) / 1.98), cz)
  start.copy(camera.quaternion)
  camera.position.lerp(eye, back)
  camera.lookAt(target)
  camera.quaternion.slerp(start, 1 - out(t / 0.84))
}

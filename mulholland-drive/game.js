import { ready, onAir } from './radio.js'
import { dispatcher, gap, lane } from './dispatch.js'
import { peel, stepScrap, velocityX, velocityZ, roof } from './debris.js'
import { pavement } from './spray.js'
import { pursuit, roll } from './crossfire.js'
import {
  T,
  scene,
  camera,
  uni,
  setup,
  mobile,
  Build,
  group,
  mesh,
  PI,
  TAU,
  atan2,
  sin,
  cos,
  hypot,
  exp,
  max,
  min,
  abs,
  round,
  floor,
  clamp,
  damp,
  mix,
  pick,
  rng,
  wrap,
} from './core.js'
import { car, present, person, stride, buckle, restore } from './actors.js'
import * as city from './city.js'
const $ = (s) => document.getElementById(s),
  canvas = document.querySelector('canvas'),
  draw = setup(canvas)
const inPhone = parent !== window && new URLSearchParams(location.search).get('phone') === '1'
const notifyHost = (data) => {
  if (inPhone) parent.postMessage(data, '*')
}
const hero = car('hero', 0xa63629),
  traffic = [],
  police = [],
  people = [],
  world = group(scene)
const pursuitDesk = CROSSFIRE ? dispatcher(hero, police) : null
const combat = CROSSFIRE ? pursuit(hero, police, wreck) : null
let t = 0,
  time = 0,
  mode = 'load',
  heading = 0,
  camA = 0,
  speed = 0,
  health = 100,
  distance = 0,
  hit = 0,
  dir = 0,
  drive = 0,
  drift = 0,
  random = rng(52)
let ground = new Build()
ground.q([-160, 0, -160], [160, 0, -160], [160, 0, 160], [-160, 0, 160], 0x807d7c, 1)
const asphalt = ground.done(scene)
function locate(o, r, s, v, off) {
  let q = s * r.ux + r.x,
    u = s * r.uz + r.z
  Object.assign(o, {
    x: q - r.uz * off,
    z: u + r.ux * off,
    a: r.a + (v < 0 ? PI : 0),
    v: abs(v),
    sign: v < 0 ? -1 : 1,
    road: r,
    u: s,
    off,
  })
}
const locations = [
  ['venice', -40.3, 46, 49.3, -19.7, 'Venice'],
  ['santa-monica', -2031.2, -2645.9, -1938, -2551.5, 'Santa Monica'],
  ['hollywood', 11963.2, -12648.9, 12109.7, -12649.3, 'Hollywood'],
  ['downtown', 20222.8, -6952.2, 20323.3, -6874.1, 'Downtown LA'],
  ['main-street', -898.3, -1493.9, -766.1, -1334.6, 'Venice'],
  ['sunset', 8496, -11569, 8604.1, -11626, 'West Hollywood'],
]
let forced = -1,
  run = 0,
  level = 0,
  waves = 0,
  cooling = 0
function start() {
  let pinned = locations.findIndex((a) => a[0] === location.hash.slice(1))
  level = pinned >= 0 ? pinned : DEBUG && forced >= 0 ? forced : [0, 1, 4][run % 3]
  let [_, X, Z, x, z] = locations[level]
  city.clearCity()
  city.nearUpdate(x, z, true)
  let r = city.roads.find((r) => r.x === X && r.z === Z && r.B.x === x && r.B.z === z),
    p = city.roads.find((r) => r.name === 'Pacific Ave' && r.len > 77 && r.len < 85 && r.z > -90)
  // Room to read the approaching crossing before committing to a turn.
  let startAt = r.len - (level ? 18.3 : 15.9)
  locate(hero, r, startAt, 0, 1.76)
  restore(hero)
  hero.y = 0
  heading = drive = hero.a
  camA = drive
  laneChange = null
  followX = hero.x
  followZ = hero.z
  orbit = 0
  pan = 0
  crash = null
  resetDriveTrain()
  combat?.reset()
  pursuitDesk?.reset()
  hornAt = 0.24
  wallGuide = null
  for (let i = 0; i < 2; i++) {
    let c = car('police', 0x1a1a1f)
    police.push(c)
    locate(c, r, startAt - (i ? 14.85 : 8.68), 0, i ? 4.49 : 1.23)
  }
  let def = [
    ['sedan', 0x474c60, r, startAt + 9.32, -6.3, -4.694],
    ['wagon', 0xbcb7ad, r, startAt - 6.4, -7.3, -1.86],
  ]
  if (!level) def.push(['coupe', 0x3c504a, p, p.len - 9.33, -4.6, -1.78])
  for (let [type, color, rd, u, v, d] of def) {
    let c = car(type, color)
    traffic.push(c)
    locate(c, rd, u, v, d)
  }
  populate()
  uni.brake.value = 0
  mode = 'intro'
  $('help').textContent = 'Tap left or right to drift'
  if (DEBUG)
    window.md = {
      radioReady: ready,
      onAir,
      hero,
      city,
      police,
      people,
      traffic,
      view,
      frame,
      step,
      press,
      lift,
      begin,
      finish,
      reset,
      camera,
      draw,
      scene,
      world,
      uni,
      group,
      person,
      stride,
      T,
      car,
      present,
      collision,
      wreck,
      aftershocks,
      resolveWalls,
      overlap,
      roadFrame,
      setPose(x, z, a, v) {
        hero.x = followX = x
        hero.z = followZ = z
        hero.a = heading = drive = camA = a
        speed = hero.v = v
        orbit = 0
        wallGuide = null
        city.nearUpdate(x, z, true)
      },
      idle(dt) {
        t += dt
        view(dt)
      },
      advance() {
        t += 1 / 120
        step(1 / 120)
        if (frameCount % 2 === 0) city.stream(4)
        if (frameCount % 6 === 0) display()
      },
      setRun(n) {
        forced = n
        run = n
      },
      get state() {
        return {
          t,
          time,
          mode,
          heading,
          camA,
          speed,
          health,
          stopped,
          progress,
          blocked,
          policePressure,
          distance,
          dir,
          drive,
          drift,
          escaped,
          heat,
          orbit,
          pan,
          crash,
          cooling,
          stats,
          waves,
        }
      },
    }
}
function populate() {
  let existing = new Set(people.map((v) => v.id))
  for (let a of city.anchors) {
    if (existing.has(a.id) || hypot(a.x - hero.x, a.z - hero.z) > 29) continue
    let officer = !a.crossing && !a.waiting && a.id % 15 === 0,
      h = person(a.style ?? (officer ? 18 : abs(Math.imul(a.id, 7351) ^ (a.id >> 4)) % 18), world),
      sign = random() < 0.5 ? -1 : 1,
      v = random() < 0.38 ? 0 : 0.69 + random() * 0.8
    if (a.waiting) v = 0
    let lane = a.crossing ? 0.991 * a.dist * sign : 0
    if (a.crossing) {
      sign = -sign
      v = 1.339
    }
    people.push({
      ...h,
      ...a,
      officer,
      x: a.x + a.u * lane,
      z: a.z + a.v * lane,
      homeX: a.x,
      homeZ: a.z,
      az: a.v,
      phase: random() * TAU,
      sign,
      v,
      walk: v > 0 && (!a.crossing || mode === 'play') ? 1 : 0,
      heading: a.heading ?? atan2(a.u, -a.v) + (sign < 0 ? PI : 0) + (v ? 0 : sin(a.id * 87.6) * 1.16),
    })
  }
}
// The lens has a fixed height and pitch per aspect ratio. It follows the direction
// of travel, never the swinging tail, roll, steering wheel or impact response.
let laneChange = null,
  followX = 0,
  followZ = 0,
  orbit = 0,
  pan = 0,
  crash = null,
  wallGuide = null
function follow(dt) {
  let portrait = clamp((1.44 - camera.aspect) * 1.13)
  // A lane change translates the frame laterally without orbiting the street.
  let bearing = laneChange && abs(wrap(drive - laneChange.heading)) < 0.565 ? laneChange.heading : drive
  let delta = wrap(bearing - camA)
  let margin = 0.116 - 0.019 * portrait
  let err = Math.sign(delta) * max(0, abs(delta) - margin)
  let target = clamp(err * 3.05, -1.36, 1.36)
  if (dir === 0 && abs(err) < 0.055) target += delta * 0.585
  orbit = damp(orbit, target, 6.35, dt)
  camA += orbit * dt
  pan = damp(pan, clamp(sin(delta) * 2.58, -1.85, 1.85), 4.56, dt)
  let ease = 13.2
  followX = damp(followX, hero.x, ease, dt)
  followZ = damp(followZ, hero.z, ease, dt)
}
function view(dt) {
  let h = hero,
    aspect = camera.aspect,
    portrait = clamp((1.45 - aspect) * 1.12)
  let pitch = 0.735 + portrait * 0.187
  let angle = camA - mix(0.467, 0.079, portrait)
  let vx = sin(angle),
    vz = -cos(angle)
  let lead = mix(2.74, CROSSFIRE ? 4.49 : 6.33, portrait)
  let px = followX + sin(camA) * lead + cos(camA) * pan,
    pz = followZ - cos(camA) * lead + sin(camA) * pan
  let dist = max(49.6, min(108, 49.7 / aspect))
  camera.position.set(px - vx * dist * cos(pitch), sin(pitch) * dist, pz - vz * dist * cos(pitch))
  camera.lookAt(px, 0, pz)
  city.mask(camera.position.x, camera.position.z, vx, vz, camera.position.y, h.x, h.z, t, dt, drive)
  asphalt.position.set(round(h.x / 33) * 33, -0.001, round(h.z / 58) * 58)
  let vehicles = [h, ...police, ...traffic]
    .filter((v) => v.dead !== -1)
    .sort((a, b) => hypot(a.x - h.x, a.z - h.z) - hypot(b.x - h.x, b.z - h.z))
  uni.vehicles.value = min(14, vehicles.length)
  for (let i = 0; i < 14; i++) {
    let c = vehicles[i]
    if (c) {
      present(c, dt, t)
      uni.cars.value[i].set(c.x, c.z, cos(c.a), sin(c.a))
      uni.vehicleLight.value[i].set(
        c.L,
        c.dead || c.post === 'watch' || (c === h && crash) ? 0 : c === h ? 1 : 0.708,
        c.y || 0,
        c.pitch || 0,
      )
    } else uni.cars.value[i].x = 1e6
  }
  if (CROSSFIRE) for (let i = 14; i < vehicles.length; i++) present(vehicles[i], dt, t)
  const closest = CROSSFIRE
    ? vehicles.filter((c) => c.type === 'police' && !c.dead && c.unit !== 2 && c.post !== 'watch')
    : police
  for (let i = 0; i < 4; i++) {
    let c = closest[i]
    if (c && !c.dead && c.unit !== 2)
      uni.patrol.value[i].set(c.x, c.unit === 2 ? 2.38 : c.unit ? 2.16 : 1.97, c.z)
    else uni.patrol.value[i].x = 1e6
  }
  let nearest = []
  for (let a of people) {
    if (mode === 'intro' && a.v && !a.crossing) {
      let lane = (a.x - a.homeX) * a.u + (a.z - a.homeZ) * a.az,
        span = min(2.43, a.dist * 0.637)
      if (lane * a.sign > span) a.sign = -a.sign
      let delta = wrap(atan2(a.u, -a.az) + (a.sign < 0 ? PI : 0) - a.heading)
      a.heading += delta * (1 - exp(-dt * 7))
      let step = a.v * dt * clamp(1.14 - abs(delta) * 0.55)
      a.phase += (step * 5.42) / a.spec.height
      a.x += a.sign * a.u * step
      a.z += a.sign * a.az * step
    }
    let f = a.fall === undefined ? 0 : clamp(a.fall * 2.47)
    // Let walkers on opposite paths pass shoulder to shoulder on the sidewalk.
    let avoid = 0
    if (!a.waiting && !a.crossing && !a.panic && a.v && a.fall === undefined) {
      for (let other of people) {
        if (a === other || other.fall !== undefined || other.crossing) continue
        let dx = other.x - a.x,
          dz = other.z - a.z
        if (abs(dx) > 1.9 || abs(dz) > 1.9) continue
        let ahead = (dx * a.u + dz * a.az) * a.sign,
          side = dz * a.u - dx * a.az
        if (ahead < -0.53 || ahead > 1.56 || abs(side) > 0.77) continue
        let detour = (side > 0 ? -1 : 1) * (0.77 - abs(side)) * clamp((1.56 - ahead) * 1.454)
        if (abs(detour) > abs(avoid)) avoid = detour
      }
    }
    a.sidestep = damp(a.sidestep || 0, avoid, avoid ? 8 : 4, dt)
    let visualX = a.x - a.sidestep * a.az,
      visualZ = a.z + a.sidestep * a.u
    stride(a, visualX, a.y ?? 0.15, visualZ, a.heading, a.phase, a.walk, a.run || 0, f * 1.55, t)
    a.range = (a.x - px) ** 2 + (a.z - pz) ** 2
    nearest.push(a)
  }
  nearest.sort((a, b) => a.range - b.range)
  for (let i = 0; i < uni.feet.value.length; i++) {
    if (nearest[i]) uni.feet.value[i].copy(nearest[i].feet)
    else uni.feet.value[i].set(1e6, 0, 1e6, 0)
  }
  combat?.view(dt, crash, camA)
  draw(h.x, h.z, t, hit)
}
import { audioStart, audioStop, audioUpdate, impact, bodyHit, chargeSound, horn } from './audio.js'
import { burst, smoke, tracks, simulateFX, topple, looseWheel } from './effects.js'
let hold = 0,
  release = 1,
  turn = 0,
  slip = 0,
  bonus = 0,
  escaped = 0,
  cd = 0,
  navTime = 0,
  spawnTime = 0,
  lockTime = 0,
  heat = 0,
  crashes = 0,
  disabled = 0,
  driftMeters = 0,
  driftTime = 0,
  roadName = '',
  best = 0,
  finishTime = 0,
  ttl = 0
let trace = [],
  input = null,
  pressed = 0,
  key = 0,
  frameCount = 0,
  feedback = '',
  stats = {}
try {
  best = +localStorage.getItem(CROSSFIRE ? 'violet.crossfire.best' : 'violet.mulholland.best') || 0
} catch {}
const mph = (v) => round(v * 2.23694),
  streetName = (r) =>
    (r?.name || 'Venice')
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .replace(/[^A-Za-z0-9 .&'\/-]/g, '')
let msg = (text, seconds = 0.8) => {
  if (CROSSFIRE && ttl > 0 && feedback.startsWith('Roadblock') && text !== 'Lost them') return
  if (
    CROSSFIRE &&
    ttl > 0 &&
    text !== 'Lost them' &&
    text !== 'Spotted' &&
    text !== 'Dodge' &&
    !text.startsWith('Roadblock') &&
    (feedback === 'Dodge' ||
      (ttl > 0.5 &&
        [
          'Lost them',
          'Spotted',
          'Roadblock   Go left',
          'Roadblock   Go right',
          'Reinforcements',
          'Military convoy',
          'Air support',
          'Maximum pursuit',
        ].includes(feedback)))
  )
    return
  feedback = text
  ttl = seconds
}
function reset() {
  if (CROSSFIRE) for (const c of [...police, ...traffic]) restore(c)
  for (let c of [...police, ...traffic, ...people]) c.root.removeFromParent()
  police.length = people.length = traffic.length = trace.length = 0
  random = rng(52)
  if (CROSSFIRE) stepScrap(0, hero, true)
  simulateFX(0, true)
  start()
  acc =
    time =
    speed =
    distance =
    turn =
    slip =
    hit =
    hold =
    bonus =
    escaped =
    cd =
    navTime =
    spawnTime =
    lockTime =
    heat =
    crashes =
    disabled =
    driftMeters =
    driftTime =
    ttl =
      0
  drive = heading = hero.a
  dir = drift = 0
  release = 1
  health = 100
  Object.assign(hero, { y: 0, roll: 0, pitch: 0, kick: 0, steer: 0 })
}
function begin() {
  if (mode === 'end') {
    run++
    reset()
  }
  mode = 'play'
  wake(true)
  audioStart()
  speed = hero.v = 8.7
  for (let [i, c] of police.entries()) {
    c.v = 8.3
    c.stun = 0.062 + i * 0.087
    c.cool = 0
    c.hp = 3
  }
  trace.push({ x: hero.x, z: hero.z, d: 0, a: heading })
  $('intro').classList.remove('on')
  $('end').classList.remove('on')
  $('hud').classList.add('on')
  waves = cooling = 0
  roadName = ''
  msg(CROSSFIRE && !level ? 'Venice FM' : locations[level][5], 1.62)
  stats = { horns: 0, rams: 0, turns: 0, slides: 0, poles: 0, people: 0, walls: 0, traffic: 0, police: 0 }
  combat?.begin(stats)
  pursuitDesk?.begin(stats)
}
function finish(won) {
  if (mode !== 'play') return
  mode = 'end'
  if (CROSSFIRE) $('wanted').classList.remove('visible')
  finishTime = performance.now()
  clearTouch()
  audioStop()
  if (distance > best) {
    best = distance
    notifyHost({ type: 'violet:mulholland-score', best })
    try {
      localStorage.setItem(CROSSFIRE ? 'violet.crossfire.best' : 'violet.mulholland.best', best)
    } catch {}
  }
  $('hud').classList.remove('on')
  $('result').textContent = won ? 'Escaped' : 'Engine stalled'
  $('info').textContent = round(distance) + ' m  /  Best ' + round(best) + ' m'
  $('again').textContent = 'Tap to drive again'
  $('end').classList.add('on')
}
function pause() {
  if (mode === 'play' && !crash) {
    mode = 'paused'
    audioStop()
    clearTouch()
    $('result').textContent = 'Paused'
    $('info').textContent = streetName(city.closest(hero.x, hero.z, drive))
    $('again').textContent = 'Tap to resume'
    $('end').classList.add('on')
  }
}
function resume() {
  if (mode !== 'paused') return
  $('end').classList.remove('on')
  mode = 'play'
  last = performance.now()
  wake(true)
  audioStart()
}
function press(k) {
  if (crash && mode === 'play') return
  if (mode === 'load' || (mode === 'end' && performance.now() - finishTime < 675)) return
  if (mode === 'paused') {
    resume()
    return
  }
  if (mode !== 'play') begin()
  if (k !== dir) {
    hold = 0
    stats.turns++
    if (CROSSFIRE) stats.lastInput = time
  }
  pressed = k
  dir = k
  lockTime = 0.187 + 0.049 * clamp((speed - 9) / 9)
  // When the front tires are pinned a quick tap must carry through the
  // steering lock, before the street alignment can pull us back into the car.
  if (blocked > 0 && speed < 3.4) lockTime = 0.47
  let road = roadFrame(hero.x, hero.z, drive)
  laneChange = null
  if (k && road && abs(wrap(road.a - drive)) < 0.213 && speed > 9.5) {
    let lane = clamp(road.l + k * 3.39, 1.37 - road.r.w, road.r.w - 1.37)
    laneChange = { lane, heading: road.a, until: time + 1.16 }
  }
  release = 0
}
function lift() {
  pressed = 0
  if (lockTime <= 0) dir = 0
}
// The last thumb down drives. Lifting it hands control back to the first.
// A narrow dead band at centre prevents an unintentional double reversal.
const contacts = new Map()
function clearTouch() {
  contacts.clear()
  input = null
  pressed = key = dir = lockTime = 0
}
canvas.addEventListener('pointerdown', (e) => {
  if (e.button !== 0 || mode === 'load' || (mode === 'end' && performance.now() - finishTime < 675))
    return
  e.preventDefault()
  if (mode === 'paused') {
    resume()
    return
  }
  try {
    canvas.setPointerCapture(e.pointerId)
  } catch {}
  input = e.pointerId
  const k = e.clientX < innerWidth * 0.5 ? -1 : 1
  contacts.set(input, k)
  press(k)
})
canvas.addEventListener('pointermove', (e) => {
  if (!contacts.has(e.pointerId) || mode !== 'play') return
  const x = 0.5 + (e.clientX - innerWidth * 0.5) / Math.max(1, canvas.clientWidth)
  const k = x < 0.466 ? -1 : x > 0.534 ? 1 : 0
  if (!k || k === contacts.get(e.pointerId)) return
  contacts.set(e.pointerId, k)
  if (input === e.pointerId) press(k)
})
for (const type of ['pointerup', 'pointercancel', 'lostpointercapture'])
  canvas.addEventListener(type, (e) => {
    if (!contacts.delete(e.pointerId) || input !== e.pointerId) return
    input = [...contacts.keys()].at(-1) ?? null
    if (input === null) {
      lift()
      if (type === 'pointercancel') dir = lockTime = 0
    } else if (contacts.get(input) !== pressed) press(contacts.get(input))
  })
document.addEventListener('contextmenu', (e) => e.preventDefault())
function interrupt() {
  clearTouch()
  if (mode === 'play') {
    if (crash) finish(false)
    else pause()
  }
  if (document.hidden || offscreen) stopClock()
}
document.addEventListener('visibilitychange', () => (document.hidden ? interrupt() : wake(true)))
addEventListener('pagehide', () => {
  interrupt()
  stopClock()
})
addEventListener('pageshow', () => wake(true))
addEventListener('blur', interrupt)
addEventListener('resize', () => {
  if (input !== null) clearTouch()
  wake(true)
})
canvas.addEventListener('webglcontextlost', (e) => {
  e.preventDefault()
  lost = true
  interrupt()
  stopClock()
})
canvas.addEventListener('webglcontextrestored', () => {
  lost = false
  wake(true)
})
if (inPhone)
  addEventListener('message', (e) => {
    if (e.source !== parent) return
    const data = e.data
    if (data?.type === 'violet:mulholland-state' && Number.isFinite(data.best))
      best = max(best, clamp(data.best, 0, 1e8))
    if (data?.type === 'violet:mulholland-active') {
      offscreen = !data.active
      if (offscreen) interrupt()
      else wake(true)
    }
  })
addEventListener('keydown', (e) => {
  if (e.repeat) return
  if (inPhone && e.key === 'Escape') {
    e.preventDefault()
    notifyHost('violet:mulholland-exit')
    return
  }
  if (['ArrowLeft', 'ArrowRight', 'a', 'd', 'A', 'D'].includes(e.key)) {
    e.preventDefault()
    key = ['ArrowLeft', 'a', 'A'].includes(e.key) ? -1 : 1
    press(key)
  }
  if (e.key === 'Escape' || e.key === 'p') mode === 'play' ? pause() : resume()
  if ((e.key === 'Enter' || e.code === 'Space') && mode !== 'play') {
    e.preventDefault()
    press(0)
  }
})
addEventListener('keyup', (e) => {
  if (['ArrowLeft', 'ArrowRight', 'a', 'd', 'A', 'D'].includes(e.key)) {
    key = 0
    lift()
  }
})
function roadFrame(x, z, h) {
  let bestScore = 1e9,
    rd,
    angle,
    lat
  for (let r of city.roads) {
    let diff = wrap(r.a - h),
      sign = 1
    if (abs(diff) > PI * 0.5) {
      diff = wrap(diff + PI)
      sign = -1
    }
    let d = city.dist(r, x, z),
      score = d + abs(diff) * 5.23
    if (score < bestScore) {
      bestScore = score
      rd = r
      angle = h + diff
      lat = -city.lateral(r, x, z) * sign
    }
  }
  return rd ? { r: rd, a: angle, l: lat, score: bestScore } : null
}
// Body yaw leads velocity while sliding. Assistance only takes over after release.
function updatePlayer(dt) {
  let h = hero
  cd = max(0, cd - dt)
  lockTime -= dt
  if (!pressed && lockTime <= 0) dir = 0
  hold = dir ? hold + dt : 0
  release = dir ? 0 : release + dt
  if (laneChange && (hold > 0.356 || wallGuide || time > laneChange.until)) laneChange = null
  const reverse = dir * turn < 0
  turn = damp(turn, dir, dir ? (reverse ? 15.7 : 10.4) : 12.5, dt)
  drift = damp(drift, dir ? clamp(0.54 + hold * 1.25) : 0, dir ? 10 : 6.7, dt)
  let v0 = speed,
    braking = abs(turn) * drift
  speed +=
    ((5.41 + bonus) * max(0, 1 - (speed / 18.86) ** 2) -
      braking * clamp(speed / 6.7) * (5.34 + speed * 0.219)) *
    dt
  coast = max(0, coast - dt)
  speed = clamp(speed - (coast * 12 + max(0, speed - 18.86) * 1.34) * dt, min(v0, 5.24), 20.4)
  bonus = max(0, bonus - dt * 8)
  let handling = 1.38 + 0.78 * clamp(hold * 3.2) + 0.188 * clamp(1 - speed / 17)
  heading += dt * handling * turn
  // An early release holds the new lane. A long drift through an intersection
  // catches the outgoing street only once the car has committed to it.
  let path = roadFrame(h.x + sin(heading) * 3.0, h.z - cos(heading) * 3.0, heading)
  if (path && release > 0.033 && path.score < path.r.w + 4.84 && abs(wrap(path.a - heading)) < 0.861) {
    let lane = clamp(path.l, -path.r.w + 1.848, path.r.w - 1.848)
    if (path.r.w > 5.8 && abs(path.l) < 0.935) lane = path.l < -0.3 ? -1.435 : 1.435
    if (laneChange && abs(wrap(laneChange.heading - path.a)) < 0.158) lane = laneChange.lane
    let desired = path.a + clamp((lane - path.l) * 0.217, -0.44, 0.44)
    let assist = clamp(release * 5.58)
    heading += clamp(wrap(desired - heading) * 4.76, -1.74, 1.74) * dt * assist
  }
  if (wallGuide) {
    wallGuide.life -= dt
    let error = wrap(wallGuide.angle - heading)
    if (wallGuide.life <= 0 || abs(error) < 0.04) wallGuide = null
    else {
      let rate = clamp(error * 9.33, -4.06, 4.06)
      heading += rate * dt
      if (turn * error < 0) turn *= exp(-dt * 9)
    }
  }
  let lag = 0.073 + 0.104 * drift + abs(turn) * 0.025
  drive += wrap(heading - drive) * (1 - exp(-dt / lag))
  slip = wrap(heading - drive)
  h.a = heading
  h.steer = damp(h.steer, turn * 0.58 - slip * 2.638, 14, dt)
  h.x += ((speed + shunt) * sin(drive) + sideways * cos(drive)) * dt
  h.z += (-(speed + shunt) * cos(drive) + sideways * sin(drive)) * dt
  sideways *= exp(-dt * 6.7)
  shunt *= exp(-dt * 8.8)
  h.kick *= exp(-dt * 6)
  h.roll = damp(h.roll, turn * min(0.079, speed * 0.00494), 9, dt)
  h.pitch = damp(h.pitch, clamp(((v0 - speed) / dt) * 0.0043, -0.049, 0.068), 8, dt)
  h.v = speed
  if (drift > 0.38 && abs(slip) > 0.12) {
    driftMeters += speed * dt
    driftTime += dt
  } else if (driftTime > 0) {
    if (driftTime > 0.307) {
      stats.slides++
      bonus = 3.6
    }
    driftTime = 0
  }
  uni.brake.value = clamp(drift * 1.8)
  city.nearUpdate(h.x, h.z)
  let r = city.closest(h.x, h.z),
    away = r ? city.dist(r, h.x, h.z) - r.w : 100
  let sidewalk = away > 0.034
  if (sidewalk && h.y < 0.025) h.kick = 0.41
  h.y = damp(h.y, sidewalk ? 0.151 : 0, 27, dt)
  resolveWalls(h, true, dt)
  if (away > 3.78 && r) {
    // Open lots and the edge of the dataset use the same sliding response.
    let pos = clamp(city.along(r, h.x, h.z), 0, r.len)
    let dx = r.x + pos * r.ux - h.x,
      dz = r.z + pos * r.uz - h.z,
      d = hypot(dx, dz) || 1
    let correct = clamp(d - r.w - 3.78, 0, 0.164)
    h.x += (dx * correct) / d
    h.z += (dz * correct) / d
    let toward = atan2(dx, -dz)
    if (cos(toward - drive) < 0.13) {
      let side = sin(toward - drive) > 0 ? -1 : 1
      wallGuide = { angle: toward + side * 1.19, life: 0.44 }
      speed = max(5.55, speed - dt * 19)
    }
  }
  tracks(h, t, abs(slip) > 0.123 || abs(turn) > 0.454)
}
function strike(f, metal = true) {
  if (cd > 0) return
  cd = 0.238
  hit = max(hit, 0.38 * f)
  hero.kick = max(hero.kick, f * 0.77)
  impact(0.17 + 0.53 * f, metal)
  if (navigator.vibrate && matchMedia('(pointer:coarse)').matches)
    try {
      navigator.vibrate(round(9 + f * 23))
    } catch {}
}
// Project the two end caps of the vehicle onto the actual wall segment.
// The correction is normal to the wall, so a glancing hit retains forward speed.
function resolveWalls(c, isHero, dt) {
  let velocity = isHero ? drive : c.a,
    hardest = 0,
    chosen = null
  let axis = c.L - c.W - 0.025,
    rad = c.W + 0.085
  for (let w of city.walls) {
    if (city.dist(w, c.x, c.z) > 3.3) continue
    let along = city.along(w, c.x, c.z),
      d = city.lateral(w, c.x, c.z)
    if (d > 0.65) continue
    let fx = sin(c.a),
      fz = -cos(c.a),
      u = fx * w.ux + fz * w.uz,
      k = fx * w.uz - fz * w.ux
    let depth = 0,
      nx = 0,
      nz = 0
    for (let j of [-axis, 0, axis]) {
      let end = along + j * u,
        overshoot = end - clamp(end, 0, w.len),
        face = d + j * k
      let gap = hypot(overshoot, face)
      if (gap >= rad || rad - gap <= depth || gap < 1e-6) continue
      depth = rad - gap
      nx = (w.ux * overshoot + w.uz * face) / gap
      nz = (w.uz * overshoot - w.ux * face) / gap
    }
    if (depth <= 0) continue
    let push = min(depth, 0.215)
    c.x += nx * push
    c.z += nz * push
    let normal = -sin(velocity) * nx + cos(velocity) * nz
    if (normal <= hardest) continue
    hardest = normal
    let tangent = sin(velocity) * nz + cos(velocity) * nx
    let side = abs(tangent) < 0.12 ? turn || u || 1 : tangent
    let target = atan2(nz, nx) + (side < 0 ? PI : 0) - Math.sign(side) * 0.126
    if (isHero && wallGuide && abs(cos(wallGuide.angle - target)) > 0.91 && abs(tangent) < 0.22)
      target = wallGuide.angle
    chosen = target
  }
  if (chosen === null) return
  if (isHero) {
    if (hardest > 0.55) frontWall = true
    if (cd <= 0 && hardest > 0.18 && !wallGuide) {
      stats.walls++
      strike(0.19 + hardest * 0.724)
      speed = max(5.26, speed * (1 - 0.53 * hardest))
      burst(
        c.x + 1.815 * sin(c.a),
        0.58,
        c.z - 1.815 * cos(c.a),
        round(5 + 8 * hardest),
        sin(drive) * speed,
        -cos(drive) * speed,
      )
    }
    wallGuide = { angle: chosen, life: 0.43 }
    // Redirect momentum promptly while letting the visible body come around.
    drive += clamp(wrap(chosen - drive) * 12, -6.2, 6.2) * dt
  } else {
    c.a += clamp(wrap(chosen - c.a) * 9, -4.49, 4.49) * dt
    c.v *= exp(-dt * hardest * 4.55)
    c.stun = max(0.22, c.stun)
    if (hardest > 0.608 && c.cool <= 0) {
      c.hp--
      c.cool = 0.865
      burst(c.x, 0.52, c.z, 10, sin(c.a) * 8, -cos(c.a) * 8)
      if (c.hp <= 0) wreck(c)
    }
  }
}
function wreck(c, other = hero) {
  if (c.dead) return
  let dx = other.x - c.x,
    dz = other.z - c.z
  let end = dx * sin(c.a) - dz * cos(c.a) > 0 ? -1 : 1,
    side = dx * cos(c.a) + dz * sin(c.a) > 0 ? 1 : -1
  c.dent = end
  buckle(c, end, side)
  if (!CROSSFIRE) looseWheel(c, end, side)
  if (c.gate?.visible) {
    c.gate.visible = false
    burst(c.x, 0.7, c.z, 12, sin(drive) * speed, -cos(drive) * speed, false)
  }
  c.dead = 4.43
  c.detonate =
    CROSSFIRE && (c.type === 'police' || (hypot(c.x - hero.x, c.z - hero.z) < 10 && speed > 11))
      ? c.type === 'police'
        ? 0.26
        : 0.19
      : 0
  c.rv = (random() > 0.5 ? 1 : -1) * (3 + random() * 2.3)
  c.dx = sin(c.a) * c.v * 0.7
  c.dz = -cos(c.a) * c.v * 0.7
  if (CROSSFIRE) {
    c.clearance = c.rebound = c.wallDelay = 0
    c.dx += c.kickX || 0
    c.dz += c.kickZ || 0
    c.skid = 0
    peel(c, end, side, 3, stats)
  }
  c.pitch = -end * 0.123
  c.roll = side * 0.19
  c.kick = 3
  burst(c.x, 0.841, c.z, 22, c.dx, c.dz)
  smoke(c.x, 1.11, c.z, 0, 0, true)
  if (c.type === 'police') {
    disabled++
    stats.police++
    msg(c.unit === 2 ? 'Armor down' : c.unit === 1 ? 'Interceptor down' : 'Cruiser down')
  } else stats.traffic++
  crashes++
}
function tumble(c, dt) {
  c.dead -= dt
  if (CROSSFIRE && c.detonate > 0 && (c.detonate -= dt) <= 0) {
    peel(c, c.breakEnd, c.breakSide, 4, stats)
    if (combat.fx.erupt(c.x, 1.15, c.z, c.dx * 0.67, c.dz * 0.67, c.type === 'police' ? 1.06 : 0.79))
      stats.explosions++
  }
  c.x += c.dx * dt
  c.z += c.dz * dt
  if (c.skid !== undefined) c.skid += dt
  let drag = exp(-(c.skid < 0.92 ? 0.524 : 2.64) * dt)
  c.dx *= drag
  c.dz *= drag
  c.a += c.rv * dt
  c.rv *= exp(-(c.skid < 0.92 ? 0.94 : 2.26) * dt)
  c.v *= drag
  c.roll *= drag
  c.kick *= drag
  if (CROSSFIRE) {
    c.v = hypot(c.dx, c.dz)
    c.rebound = max(0, c.rebound - dt)
  }
  if (CROSSFIRE && c.flip) roll(c, dt, stats)
  else c.pitch = damp(c.pitch, 0.034 * c.dent, 6, dt)
  if (CROSSFIRE) wreckWalls(c, dt)
  else
    for (let w of city.walls) {
      if (city.dist(w, c.x, c.z) > 2.77) continue
      let d = city.lateral(w, c.x, c.z),
        speed = c.dx * w.uz - c.dz * w.ux
      if (d < -1.42 || d > 2 || speed < 0) continue
      c.dx -= speed * 1.39 * w.uz
      c.dz += speed * 1.39 * w.ux
      c.rv *= -0.37
    }
  if (random() < dt * 9)
    smoke(c.x - c.dent * 1.36 * sin(c.a), 1.04, c.z + c.dent * 1.36 * cos(c.a), 0, 0, true)
  if (CROSSFIRE && c.dead <= 0 && hypot(c.x - hero.x, c.z - hero.z) < 12) c.dead = 0.001
  if (c.dead <= 0) {
    c.root.visible = false
    c.dead = -1
  }
}
// Push every tick, even when the same pair is still touching. Only a new,
// hard impulse makes a sound or breaks off more bodywork.
function mass(c) {
  if (c === hero) return 2.5
  const m = c.unit === 2 ? 3.38 : c.unit === 1 ? 1.69 : c.r > 0.37 ? 1.36 : 1
  return c.dead ? m * 0.71 : c.post ? m * 2 : m
}
function impulse(c, dx, dz, spin) {
  if (c.dead) {
    c.dx += dx
    c.dz += dz
    c.rv = clamp(c.rv + spin, -5.53, 5.53)
  } else if (c === hero) {
    const fore = dx * sin(drive) - dz * cos(drive)
    speed = clamp(speed + fore * 0.57, 0, 22)
    sideways = clamp(sideways + (dx * cos(drive) + dz * sin(drive)) * 0.77, -4.2, 4.2)
  } else if (!c.post) {
    const f = dx * sin(c.a) - dz * cos(c.a)
    c.v = max(0, c.v + f * 0.85)
    c.kickX = clamp((c.kickX || 0) + dx - sin(c.a) * f, -9, 9)
    c.kickZ = clamp((c.kickZ || 0) + dz + cos(c.a) * f, -9, 9)
    c.spinHit = clamp((c.spinHit || 0) + spin * 0.67, -2.17, 2.17)
  }
}
function recontact(a, b, x, z) {
  // Contact lies at the centre of the shared interval along the tangent.
  const extent = (c, nx, nz) =>
    abs(nx * cos(c.a) + nz * sin(c.a)) * c.W + abs(nx * sin(c.a) - nz * cos(c.a)) * c.L
  const ra = extent(a, -z, x),
    rb = extent(b, -z, x)
  const offset = (a.x - b.x) * z - (a.z - b.z) * x
  const ua = (max(-ra, offset - rb) + min(ra, offset + rb)) * 0.5,
    ub = ua - offset
  const dx = velocityX(b) - velocityX(a),
    dz = velocityZ(b) - velocityZ(a)
  const approach = dx * x + dz * z + clamp(ua * (a.dead ? a.rv : 0) - ub * (b.dead ? b.rv : 0), -4, 4)
  if (approach <= 0) return
  const ia = 1 / mass(a),
    ib = 1 / mass(b),
    ja = (2.62 * ia) / (a.L * a.L + a.W * a.W),
    jb = (2.62 * ib) / (b.L * b.L + b.W * b.W)
  const force = (approach * (approach > 2 ? 1.24 : 1)) / (ia + ib + ja * ua * ua + jb * ub * ub)
  const friction = clamp((dx * z - dz * x) / (ia + ib), -force * 0.254, force * 0.254)
  const fx = x * force + z * friction,
    fz = z * force - x * friction
  impulse(a, fx * ia, fz * ia, -ua * force * ja)
  impulse(b, -fx * ib, -fz * ib, ub * force * jb)
  if (approach < 2.36 || a.rebound > 0) return
  a.rebound = 0.178
  stats.rebounds++
  const span = extent(a, x, z)
  const px = a.x - x * span - z * ua,
    pz = a.z - z * span + x * ua
  if (b === hero) contact(a, -x, -z, approach)
  else if (hypot(px - hero.x, pz - hero.z) < 18) bodyHit(clamp(approach * 0.051), 0.45)
  burst(px, 0.54, pz, min(16, 5 + round(approach)), a.dx, a.dz)
  if (approach > 6.8) peel(a, a.breakEnd, a.breakSide, 5, stats)
  if (b !== hero && !b.dead && !b.post && approach > 8.3 && !(b.cool > 0)) {
    b.cool = 0.68
    b.stun = 0.38
    if (b.type === 'police') b.hp -= approach > 15 ? 2 : 1
    if (b.type !== 'police' || b.hp <= 0) wreck(b, a)
    else peel(b, -1, x * cos(b.a) + z * sin(b.a) > 0 ? 1 : -1, 1, stats)
  }
}
function aftershocks(dt) {
  const cars = [hero, ...police, ...traffic].filter((c) => c.dead !== -1)
  for (const c of cars) {
    if (c.dead || c === hero || c.post) continue
    if (c.kickX || c.kickZ || c.spinHit) {
      c.x += dt * c.kickX
      c.z += dt * c.kickZ
      c.a += dt * c.spinHit
      const grip = exp(-dt * 4.5)
      c.kickX *= grip
      c.kickZ *= grip
      c.spinHit *= grip
    }
  }
  // Each hull pair contributes momentum once per step. Subsequent passes
  // propagate displacement through pile-ups without multiplying the impact.
  for (let pass = 0; pass < 8; pass++) {
    let deepest = 0
    for (let j = 0; j < cars.length; j++)
      for (let k = j + 1; k < cars.length; k++) {
        const A = cars[j],
          B = cars[k]
        if (abs(A.x - B.x) > 6.4 || abs(A.z - B.z) > 6.4) continue
        const a = B.dead ? B : A,
          b = B.dead ? A : B
        if ((a.dead && a.clearance > roof(b) + 0.08) || (b.dead && b.clearance > roof(a) + 0.08)) continue
        const q = overlap(a, b)
        if (!q) continue
        const [x, z, d] = q
        deepest = max(deepest, d)
        const ia = 1 / mass(a),
          ib = 1 / mass(b)
        const push = max(0, d - 0.001) / (ia + ib)
        a.x += x * ia * push
        a.z += z * ia * push
        b.x -= x * ib * push
        b.z -= z * ib * push
        if (pass === 0 && a.dead) recontact(a, b, x, z)
      }
    if (deepest < 0.003) break
  }
  stepScrap(dt, hero, false, cars, stats)
}
// The angled ends of a sliding shell catch the kerb or a building.
function wreckWalls(c, dt) {
  c.wallDelay = max(0, (c.wallDelay || 0) - dt)
  for (const wall of city.walls) {
    if (city.dist(wall, c.x, c.z) > 3.45) continue
    const nx = wall.uz,
      nz = -wall.ux
    const normal = sin(c.a) * nx - cos(c.a) * nz
    const radius = c.W * abs(cos(c.a) * nx + sin(c.a) * nz) + (c.L - 0.15) * abs(normal)
    const d = city.lateral(wall, c.x, c.z)
    if (d > 1.06 || d + radius <= 0) continue
    const u = city.along(wall, c.x, c.z)
    if (u < -0.52 || u > wall.len + 0.52) continue
    const move = min(0.31, d + radius)
    c.x -= nx * move
    c.z -= nz * move
    const closing = c.dx * nx + c.dz * nz
    if (closing <= 0) continue
    c.dx -= closing * 1.34 * nx
    c.dz -= closing * 1.34 * nz
    c.rv = clamp(-c.rv * 0.41 + normal * (cos(c.a) * nx + sin(c.a) * nz) * closing * 0.32, -4.2, 4.2)
    if (closing > 4.3 && !c.wallDelay) {
      c.wallDelay = 0.38
      burst(c.x + nx * radius, 0.58, c.z + nz * radius, 9, c.dx, c.dz)
      peel(c, c.breakEnd, c.breakSide, 5, stats)
      if (hypot(c.x - hero.x, c.z - hero.z) < 16) bodyHit(0.4, 0.55)
    }
  }
}
function separateWrecks() {
  // Resolve the disabled vehicle against continuing traffic even after the initial impulse.
  for (let c of [...police, ...traffic]) {
    if (!(c.dead > 0)) continue
    for (let b of [hero, ...police, ...traffic]) {
      if (b === c || b.dead || abs(c.x - b.x) > 5.6 || abs(c.z - b.z) > 5.6) continue
      for (let j = 0; j < 3; j++) {
        let q = overlap(c, b, -0.029)
        if (!q) break
        let [x, z, d] = q
        c.x += x * (d + 0.009)
        c.z += z * (d + 0.009)
        let impulse = max(0, (b.v * sin(b.a) - c.dx) * x + (-b.v * cos(b.a) - c.dz) * z)
        if (b === hero && j === 0 && impulse > 1.71) contact(c, -x, -z, impulse)
        c.dx += x * impulse * 1.02
        c.dz += z * impulse * 1.02
        c.rv += clamp((x * cos(c.a) + z * sin(c.a)) * impulse * 0.167, -1.7, 1.7)
      }
    }
  }
}
// Oriented separating axes follow the four sides of both cars. The minimum
// penetration direction stays fixed along a door panel as the bumpers slide by.
function overlap(c, b, tol = 0) {
  const dx = c.x - b.x,
    dz = c.z - b.z
  if (dx * dx + dz * dz > (CROSSFIRE ? 43 : 36)) return null
  let ca = cos(c.a),
    sa = sin(c.a),
    cb = cos(b.a),
    sb = sin(b.a),
    depth = 100,
    nx = 0,
    nz = 0
  for (let [x, z] of [
    [ca, sa],
    [sa, -ca],
    [cb, sb],
    [sb, -cb],
  ]) {
    let a = abs(ca * x + sa * z) * (c.W - 0.057) + abs(sa * x - ca * z) * (c.L - 0.112)
    let m = abs(cb * x + sb * z) * (b.W - 0.057) + abs(sb * x - cb * z) * (b.L - 0.112)
    let dot = dx * x + dz * z,
      d = a + m + tol - abs(dot)
    if (d <= 0) return null
    if (d < depth) {
      depth = d
      nx = dot < 0 ? -x : x
      nz = dot < 0 ? -z : z
    }
  }
  return [nx, nz, depth]
}
// Collision impulses move the car and its suspension. They do not move the camera.
let stopped = 0,
  blocked = 0,
  policePressure = 0,
  progress = 8,
  coast = 0
let sideways = 0,
  shunt = 0,
  frontWall = false,
  closePolice = false,
  restrained = false
const FAILURE_DELAY = 2.1
function resetDriveTrain() {
  stopped = blocked = policePressure = coast = sideways = shunt = 0
  progress = 8
  frontWall = closePolice = restrained = false
  hero.recoil = null
}
function jolt(c, f, fore, side) {
  c.recoil = { age: 0, fore: fore * f, side: side * f, amount: f }
}
function contact(c, nx, nz, closing) {
  if (closing < 0.72 || c.impactTime > time) return
  if (CROSSFIRE && closing > 3.4) stats.contacts++
  c.impactTime = time + 0.245
  const f = clamp((closing - 0.44) / 13.2, 0.14, 1)
  const fore = nx * sin(heading) - nz * cos(heading)
  const across = nx * cos(heading) + nz * sin(heading)
  const dx = c.x - hero.x,
    dz = c.z - hero.z
  const arm = clamp(dx * sin(heading) - dz * cos(heading), -hero.L + 0.045, hero.L - 0.045)
  const edge = clamp(dx * cos(heading) + dz * sin(heading), -hero.W + 0.03, hero.W - 0.03)
  const x = hero.x + arm * sin(heading) + edge * cos(heading),
    z = hero.z - arm * cos(heading) + edge * sin(heading)
  jolt(hero, f, fore, across)
  jolt(c, f, -nx * sin(c.a) + nz * cos(c.a), -nx * cos(c.a) - nz * sin(c.a))
  sideways = clamp(sideways + across * (0.43 + 3.68 * f), -4.2, 4.2)
  shunt = clamp(shunt + fore * (0.52 + 2.27 * f), -3.3, 3.3)
  if (f > 0.159)
    burst(x, 0.53, z, round(4 + f * 11), sin(drive) * speed + nx * 4, -cos(drive) * speed + nz * 4)
  if (f > 0.57) smoke(x, 0.52, z, nx * 4, nz * 4, false)
  if (CROSSFIRE && closing > 5.1) {
    const side = nx * cos(c.a) + nz * sin(c.a) > 0 ? 1 : -1
    if (!c.dead) peel(c, sin(c.a) * nx - cos(c.a) * nz > 0 ? -1 : 1, side, 1, stats)
    if (closing > 8.4) peel(hero, fore > 0 ? 1 : -1, across > 0 ? -1 : 1, 1, stats)
  }
  hit = max(hit, 0.18 + 0.49 * f)
  impact(0.28 + f * 0.52, true)
  bodyHit(f, abs(across))
  if (mobile && navigator.vibrate)
    try {
      navigator.vibrate(round(10 + 31 * f))
    } catch {}
}
function ram(c, x, z, closing) {
  // A rear hit throws the player forward. It costs traction briefly but leaves
  // the driver free to countersteer as the other cruiser tries to pass.
  stats.rams++
  const push = x * sin(drive) - z * cos(drive)
  const f = clamp(closing / 10, 0.25, 1)
  speed = clamp(speed + push * min(2.85, closing * 0.39), 0.1, 20.4)
  coast = 0.22 + 0.29 * f
  c.cool = 1.23
  c.charge = 0
  c.stun = 0.62
  c.v *= 0.6
  const mate = police.find(
    (p) =>
      p !== c &&
      !p.dead &&
      !p.post &&
      !p.breaking &&
      p.stun <= 0 &&
      hypot(p.x - hero.x, p.z - hero.z) < 24,
  )
  // If only one cruiser is left it can still cut in after it recovers.
  const pursuer = mate || c
  if (!police.some((p) => !p.dead && p.cut)) {
    const road = roadFrame(hero.x, hero.z, drive)
    const side = (road?.l || 0) > 0 ? -1 : 1
    pursuer.cut = { direction: drive, side, age: 0, phase: mate ? 'pass' : 'recover', time: 0 }
    pursuer.charge = 0
    pursuer.nextAttack = time + 10.6
  }
}
// Pass in the open lane, then merge and brake. The maneuver is committed to
// the old street: changing course or knocking the cruiser loose defeats it.
function intercept(c, dt) {
  const m = c.cut
  if (!m) return false
  if (m.phase === 'recover') {
    if (c.stun > 0) return false
    m.phase = 'pass'
  }
  const tx = sin(m.direction),
    tz = -cos(m.direction)
  const dx = c.x - hero.x,
    dz = c.z - hero.z
  const fore = dx * tx + dz * tz,
    lateral = -dx * tz + dz * tx
  m.age += dt
  m.time += dt
  if (
    (c.stun > 0 && m.phase !== 'brake') ||
    m.age > 10.8 ||
    fore < -26 ||
    fore > 22 ||
    abs(lateral) > 10 ||
    abs(wrap(drive - m.direction)) > 1.21 ||
    (m.phase === 'brake' && (fore < 1.8 || m.time > 5.75))
  ) {
    c.cut = null
    c.stun = max(c.stun, 0.4)
    return false
  }
  if (m.phase === 'pass' && fore > 6.35) {
    m.phase = 'brake'
    m.time = 0
    m.line = clamp(lateral * 0.033, -0.21, 0.21) + (-hero.x * tz + hero.z * tx)
    msg('Dodge', 1.47)
    chargeSound()
  }
  const braking = m.phase === 'brake'
  const target = braking ? m.line - (-hero.x * tz + hero.z * tx) : m.side * 3.33
  const err = target - lateral
  const desired = m.direction + clamp(atan2(err, braking ? 4.9 : 5.72), -0.68, 0.68)
  const steering = clamp(wrap(desired - c.a) * 4.87, -1.97, 1.97)
  c.steer = damp(c.steer, steering * 0.49, 12, dt)
  c.a += steering * dt * clamp(c.v / 3.4)
  c.pitch = damp(c.pitch, braking ? (c.v > 0.2 ? -0.039 : -0.024) : 0.014, 11, dt)
  c.v += clamp((braking ? 0 : min(27, speed + 8.75)) - c.v, -13.4 * dt, 9.72 * dt)
  return true
}
function engine(dt, oldX, oldZ) {
  const dx = hero.x - oldX,
    dz = hero.z - oldZ
  const forward = (dx * sin(drive) - dz * cos(drive)) / dt
  progress = damp(progress, clamp(forward, 0, 24), 11, dt)
  const travel = hypot(dx, dz)
  distance += min(travel, dt * 24)
  if (distance - trace.at(-1).d > 0.876) {
    trace.push({ x: hero.x, z: hero.z, a: drive, d: distance })
    if (trace.length > 106) trace.shift()
  }
  if (restrained || frontWall) blocked = 0.14
  else blocked = max(0, blocked - dt)
  if (closePolice) policePressure = 0.31
  else policePressure = max(0, policePressure - dt)
  const trapped = blocked > 0 && policePressure > 0 && progress < 1.48
  if (trapped) stopped += dt
  else if (progress > 2.18 || !blocked || !policePressure) stopped = 0
  else stopped = max(0, stopped - dt * 2)
  if (stopped > 0.24 && frameCount % 24 === 0) {
    const v = sin(heading),
      w = cos(heading)
    smoke(hero.x + v * 1.85, 0.98, hero.z - w * 1.85, -v, -w, stopped > 1.18)
  }
  if (stopped >= FAILURE_DELAY && trapped) {
    crash = { age: 0 }
    speed = hero.v = health = 0
    clearTouch()
    hero.recoil = null
    audioStop()
    uni.brake.value = 0
  }
}
function crashStep(dt) {
  crash.age += dt
  hit *= exp(-dt * 9)
  hero.pitch *= exp(-dt * 9)
  hero.roll *= exp(-dt * 9)
  hero.kick *= exp(-dt * 9)
  if (frameCount % 12 === 0)
    smoke(hero.x + 1.83 * sin(heading), 1.14, hero.z - 1.83 * cos(heading), 0, 0, true)
  simulateFX(dt)
  follow(dt)
  if (crash.age > 0.67) finish(false)
}
function collision(c) {
  if (c.dead || crash) return
  let q = overlap(hero, c)
  if (!q) return
  let [x, z, d] = q,
    pol = c.type === 'police'
  let toHero = sin(c.a) * x - cos(c.a) * z,
    approach = c.v * toHero
  let player = speed * (sin(drive) * x - cos(drive) * z),
    closing = max(0, approach - player)
  const behind = sin(drive) * x - cos(drive) * z
  const barrier = pol && (c.cut?.phase === 'brake' || c.v < 2.5) && behind < -0.58
  // A glancing scrape can have very little closing speed along the normal.
  // Use a small fraction of sliding speed only for the material response.
  const slide = abs((c.v * sin(c.a) - speed * sin(drive)) * z + (c.v * cos(c.a) - speed * cos(drive)) * x)
  const feel = max(closing, min(3.2, slide * 0.19))
  if (pol) closePolice = true
  if (CROSSFIRE && c.post === 'block' && speed > 8) {
    contact(c, x, z, closing)
    wreck(c)
    c.dx += sin(drive) * speed * 0.71
    c.dz -= cos(drive) * speed * 0.71
    c.post = null
    speed *= 0.65
    return
  }
  if (barrier) {
    restrained = true
    speed = min(speed, max(0, c.v * cos(c.a - drive)))
    shunt = min(0, shunt)
  }
  let amount = barrier ? 1 : c.unit === 2 ? 0.39 : pol ? 0.285 : 0.187
  hero.x += x * d * amount
  hero.z += z * d * amount
  c.x -= x * d * (1 - amount)
  c.z -= z * d * (1 - amount)
  contact(c, x, z, feel)
  if (barrier) return
  if (c.cool > 0 || closing < 0.32) return
  // A pursuing vehicle must drive its nose into the player with meaningful
  // closing speed. Proximity, the player's own impact and sideswipes are safe.
  if (
    pol &&
    toHero > 0.49 &&
    approach > 5 &&
    closing > 3.47 &&
    approach > max(0, -player) * 0.72 &&
    c.stun <= 0
  ) {
    ram(c, x, z, closing)
    return
  }
  let f = clamp(closing * 0.065)
  let side = x * cos(drive) + z * sin(drive)
  drive += side * f * 0.091
  speed = max(
    min(5.42, speed),
    speed - max(0, -player) * 0.256 + min(1.336, closing * 0.26) * max(0, behind),
  )
  if (pol) {
    c.cool = 0.96
    c.stun = 0.55
    c.v *= 0.631
    c.hp -= closing > 10.5 ? 2 : 1
    if (c.hp <= 0) wreck(c)
  } else if (closing > 5.16 || (abs(slip) > 0.238 && closing > 2.6)) {
    wreck(c)
    // Carry the impulse into the struck vehicle instead of simply deleting it.
    let transfer = clamp(closing * 0.645, 3.36, 15.5)
    c.dx -= x * transfer
    c.dz -= z * transfer
    c.rv = clamp((z * cos(c.a) - x * sin(c.a)) * transfer * 0.26, -3.28, 3.28)
  } else {
    c.cool = 0.76
    c.v = max(0, c.v - approach * 0.36)
    c.off = clamp(c.off - (x * c.road.uz * -1 + z * c.road.ux) * 0.41, -c.road.w + 1.29, c.road.w - 1.29)
  }
}
function policeAI(dt) {
  if (CROSSFIRE) {
    pursuitDesk.tick(dt, trace, distance, speed, time, stats, msg, drive, roadFrame)
    waves = stats.reinforcements
  }
  let nearest = 99,
    active = 0,
    h = hero
  for (let [i, c] of police.entries()) {
    if (crash) break
    if (c.dead) {
      if (c.dead > 0) tumble(c, dt)
      continue
    }
    if (CROSSFIRE && (c.post || c.breaking) && pursuitDesk.motion(c, dt, time, collision)) continue
    if (cooling > 0) continue
    c.cool -= dt
    c.stun -= dt
    active++
    const slot = CROSSFIRE ? c.slot : i
    let d = hypot(c.x - h.x, c.z - h.z)
    nearest = min(d, nearest)
    if (d < 5.25 && overlap(h, c, 0.14)) closePolice = true
    if (!intercept(c, dt)) {
      c.pitch = damp(c.pitch, 0, 11, dt)
      let target = h
      if (d > (CROSSFIRE ? 10.55 : 8.485) && trace.length > 1) {
        let e = 1e6,
          idx = 0
        for (let j = trace.length - 1; j >= 0; j--) {
          let p = trace[j],
            f = hypot(p.x - c.x, p.z - c.z) + (trace.length - j) * 0.027
          if (f < e) {
            idx = j
            e = f
          }
        }
        target = trace[min(trace.length - 1, idx + (CROSSFIRE ? 11 : 7 + i))]
      }
      // Signal an approaching charge, then commit to one line. A lane change
      // after the commitment can let the cruiser overshoot.
      c.nextAttack ??= time + 11.85 + i * 5.7
      if (
        time > c.nextAttack &&
        d < (CROSSFIRE ? 14.7 : 13.5) &&
        c.stun <= 0 &&
        c.cool <= 0 &&
        cos(drive - c.a) > 0.854 &&
        (!CROSSFIRE || pursuitDesk.mayCharge(c, time))
      ) {
        c.nextAttack = time + 10.86 + slot * 0.92
        c.charge = 2.21
        c.aim = atan2(h.x + sin(drive) * 10 - c.x, c.z - h.z + cos(drive) * 10)
        msg('Dodge', 1.5)
        chargeSound()
      }
      let lunge = (c.charge || 0) > 0 ? 1 : 0,
        windup = c.charge > 1.64
      c.charge = max(0, (c.charge || 0) - dt)
      let bias = CROSSFIRE
        ? lane[slot] * clamp((d - 3.34) * 0.32)
        : (i === 0 ? -0.98 : i === 1 ? 1.38 : -1.65) * clamp((d - 4) * 0.224)
      if (CROSSFIRE) {
        // Ease toward open lanes instead of queueing behind a slower car.
        let nudge = 0
        for (const b of police) {
          if (b === c || b.dead) continue
          const x = b.x - c.x,
            z = b.z - c.z
          const front = x * sin(target.a) - z * cos(target.a)
          if (front < 1.2 || front > 9.1) continue
          const across = x * cos(target.a) + z * sin(target.a)
          if (abs(across) > 2.63) continue
          const steer = bias - (b.x - target.x) * cos(target.a) - (b.z - target.z) * sin(target.a)
          const side = abs(steer) > 0.51 ? Math.sign(steer) : slot % 2 === 0 ? -1 : 1
          nudge += side * clamp((9.1 - front) * 0.4) * clamp((2.63 - abs(across)) * 0.8)
        }
        bias = clamp(bias + clamp(nudge, -1, 1) * 1.81, -4.65, 4.65)
      }
      let a = atan2(target.x - c.x + cos(target.a) * bias, c.z - target.z - sin(target.a) * bias)
      if (lunge) a = c.aim
      let e = wrap(a - c.a),
        goal =
          clamp(
            speed +
              (d - (CROSSFIRE ? gap[slot] + (c.unit === 2 ? 0.47 : 0) : 7.56 + i * 1.114)) * 1.136 +
              (windup ? -1.3 : lunge * 9.61),
            4.93,
            CROSSFIRE ? (c.unit === 1 ? 29.4 : c.unit === 2 ? 26.7 : 27.6) : 26.3 - i * 0.4,
          ) *
          (1 - 0.52 * clamp(abs(e)))
      if (c.stun > 0) {
        goal = 4.8
        c.charge = 0
      }
      c.steer = damp(c.steer, clamp(e * 1.585, -1, 1), 9.6, dt)
      c.a += c.steer * dt * (c.stun > 0 ? 0.746 : c.unit === 2 ? 1.95 : c.unit === 1 ? 2.6 : 2.36)
      c.v += clamp(
        goal - c.v,
        -7.59 * dt,
        (c.unit === 1 ? 10.3 : c.unit === 2 ? 7.18 : 7.71 + slot * 0.36) * dt,
      )
    }
    c.x += sin(c.a) * dt * c.v
    c.z -= cos(c.a) * dt * c.v
    c.roll = damp(c.roll, c.steer * 0.081, 8, dt)
    for (let j = 0; j < i; j++) {
      let b = police[j]
      if (b.dead) continue
      let v = overlap(c, b, 0.31)
      if (v) {
        c.x += v[0] * v[2]
        c.z += v[1] * v[2]
        if (!CROSSFIRE) c.v = min(c.v, b.v * 0.94)
        else if (v[0] * sin(c.a) - v[1] * cos(c.a) < -0.52) c.v = min(c.v, max(6.14, b.v * 0.989))
      }
    }
    if (d < 31) resolveWalls(c, false, dt)
    if (!c.dead) collision(c)
    if (crash) break
    for (let b of traffic)
      if (!b.dead && c.cool <= 0 && overlap(c, b)) {
        wreck(b, c)
        c.hp--
        c.v *= c.unit === 2 ? 0.87 : 0.635
        c.stun = c.unit === 2 ? 0.19 : 0.393
        c.cool = 0.968
        if (c.hp <= 0) wreck(c, b)
        if (d < 17) impact(0.376)
      }
  }
  if (CROSSFIRE) return stats.quiet ? 99 : nearest
  if (active === 0 || nearest > 28) escaped += dt
  else escaped = max(0, escaped - dt * 1.7)
  if (!cooling && escaped > (active === 0 ? 1.53 : 4.24)) {
    waves++
    cooling = 5.67

    msg('Escaped', 2.6)
    escaped = 0
  }
  if (cooling > 0) {
    cooling -= dt
    escaped = 0
    if (cooling <= 0) {
      cooling = 0
      for (let [i, c] of police.entries()) {
        let p = trace[max(0, trace.length - 1 - 30 - i * 8)]
        Object.assign(c, {
          x: p.x,
          z: p.z,
          a: p.a,
          v: max(speed, 18.5),
          hp: 3,
          charge: 0,
          cut: null,
          impactTime: 0,
          flip: null,
          bank: 0,
          y: 0,
          scars: 0,
          stage: 0,
          skid: undefined,
          lurch: 0,
          haze: 0,
          recoil: null,
          nextAttack: time + 5.47 + i * 4.64,
          dead: 0,
          cool: 0,
          stun: 0,
          roll: 0,
          pitch: 0,
          kick: 0,
        })
        restore(c)
        c.root.visible = true
      }
      msg('Pursuit resumed', 1.39)
    }
  }

  return nearest
}
const palette = [0x974338, 0x454657, 0xaaa9a0, 0x4f5867, 0x354e4c, 0xb3ada6, 0x824239, 0x303338, 0x736251]
function spawnTraffic() {
  if (traffic.length >= 5) return
  for (let i = 0; i < 24; i++) {
    if (!city.roads.length) return
    let r = pick(random, city.roads),
      u = random() * r.len,
      sign = random() < 0.5 ? -1 : 1
    if (r.len < 12) continue
    let x = r.x + r.ux * u,
      z = r.z + r.uz * u,
      d = hypot(x - hero.x, z - hero.z)
    if (d < 25 || d > 42 || (x - hero.x) * sin(drive) - (z - hero.z) * cos(drive) < -3) continue
    if (traffic.some((c) => hypot(x - c.x, z - c.z) < 13.9)) continue
    let type = pick(random, ['wagon', 'sedan', 'sedan', 'coupe', 'sedan', 'taxi', 'wagon']),
      c = car(type, type === 'taxi' ? 0xc18a34 : pick(random, palette))
    locate(
      c,
      r,
      u,
      (5 + random() * 5.5) * sign,
      sign * (r.w > 6 ? (random() > 0.45 ? 1.619 : 4.782) : r.w * 0.48),
    )
    traffic.push(c)
    return
  }
}
let hornAt = 0
function reactToPlayer(c, d) {
  if (
    time < hornAt ||
    time < (c.hush || 0) ||
    d < 1.5 ||
    d > 13.6 ||
    c.dead ||
    (c.v < 0.1 && speed < 2.8)
  )
    return
  const x = hero.x - c.x,
    z = hero.z - c.z,
    s = sin(c.a),
    w = cos(c.a)
  const ahead = x * s - z * w
  const vx = sin(drive) * speed - s * c.v,
    vz = -cos(drive) * speed + w * c.v
  const closing = -(vx * x + vz * z) / d
  const eta = clamp((closing * d) / (vx * vx + vz * vz + 0.001), 0, 0.64)
  const gap = hypot(x + vx * eta, z + vz * eta)
  const sudden = closing > 3.5 && gap < 3.46 && (eta < 0.54 || d < 10)
  const cutOff = ahead > 0 && ahead < 7.6 && abs(x * w + z * s) < 2.31 && c.v > 2.2 && closing > 1.5
  const alongside = d < 4.1 && abs(ahead) < 3.28 && abs(slip) > 0.117
  if (!sudden && !cutOff && !alongside) return
  const kind = c.type === 'wagon' ? 1 : c.type === 'coupe' ? 2 : c.paint % 2 ? 3 : 0
  const urgency = clamp((3.7 - gap) * 0.248 + closing * 0.013)
  const twice = (kind + stats.horns) % 3 === 1 && !alongside
  horn(
    kind,
    -(x * cos(camA) + z * sin(camA)) / max(d, 3.8),
    d,
    urgency,
    clamp(closing * 0.0012, 0, 0.035),
    twice,
  )
  c.hush = time + 4.9
  hornAt = time + (twice ? 1.49 : 1.1)
  stats.horns++
}
function trafficAI(dt) {
  for (let i = traffic.length - 1; i >= 0; i--) {
    let c = traffic[i],
      d = hypot(c.x - hero.x, c.z - hero.z)
    if (c.dead < 0 || d > 52) {
      c.root.removeFromParent()
      if (CROSSFIRE) restore(c)
      traffic.splice(i, 1)
      continue
    }
    if (c.dead) {
      tumble(c, dt)
      continue
    }
    reactToPlayer(c, d)
    c.cool = max(0, (c.cool || 0) - dt)
    let r = (c.road = city.refreshRoad(c.road)),
      goal = (c.cruise ??= c.v)
    for (let b of [hero, ...traffic]) {
      if (b === c || b.dead) continue
      let dx = b.x - c.x,
        dz = b.z - c.z,
        f = dx * sin(c.a) - dz * cos(c.a)
      if (f <= 0 || f > 10 || abs(dx * cos(c.a) + dz * sin(c.a)) > 1.947) continue
      goal = min(goal, max(0, (f - 5.33) * 2.162))
    }
    c.v = damp(c.v, goal, goal < c.v ? 5 : 1.837, dt)
    c.u += c.v * c.sign * dt
    if (c.u < 0 || c.u > r.len) {
      let end = c.sign < 0 ? r.A : r.B
      let next = end.links
        .filter((q) => q !== r)
        .map((q) => ({ q, d: abs(wrap(q.a + (q.A === end ? 0 : PI) - c.a)) }))
        .sort((a, b) => a.d - b.d)[0]
      if (!next || next.d > 1.236) {
        c.v = 0
        c.cruise = 0
        c.u = clamp(c.u, 0, r.len)
      } else {
        r = c.road = next.q
        c.sign = r.A === end ? 1 : -1
        c.u = c.sign > 0 ? 0 : r.len
        c.off = c.sign * min(abs(c.off), r.w - 1.35)
      }
    }
    let tx = r.x + r.ux * c.u - r.uz * c.off,
      tz = r.z + r.uz * c.u + r.ux * c.off
    c.a += wrap(r.a + (c.sign < 0 ? PI : 0) - c.a) * (1 - exp(-dt * 5.8))
    c.x = damp(c.x + sin(c.a) * dt * c.v, tx, 4.5, dt)
    c.z = damp(c.z - cos(c.a) * dt * c.v, tz, 4.5, dt)
    collision(c)
  }
  if ((spawnTime -= dt) <= 0) {
    spawnTime = 0.552
    spawnTraffic()
  }
}
function life(dt) {
  for (let p of city.props) {
    if (p.broken || p.type === 'sign') continue
    for (let c of [hero, ...police]) {
      if (c.dead || c.v < 2.5 || hypot(c.x - p.x, c.z - p.z) > 3) continue
      let dx = p.x - c.x,
        dz = p.z - c.z,
        v = dx * sin(c.a) - dz * cos(c.a),
        u = dx * cos(c.a) + dz * sin(c.a)
      if (v < -1.866 || v > 2.588 || abs(u) > 1.086) continue
      city.breakProp(p)
      topple(p, sin(c.a), -cos(c.a))
      if (c === hero) {
        stats.poles++
        impact(0.32, true)
        speed *= 0.956
        hero.kick = 0.395
      } else c.v *= 0.87
      break
    }
  }
  for (let i = people.length - 1; i >= 0; i--) {
    let a = people[i],
      dx = a.x - hero.x,
      dz = a.z - hero.z,
      d = hypot(dx, dz)
    if (d > 36 || a.gone) {
      a.root.removeFromParent()
      people.splice(i, 1)
      continue
    }
    if (a.fall !== undefined) {
      a.fall += dt
      a.x += a.vx * dt
      a.z += a.vz * dt
      if (CROSSFIRE) {
        a.vy -= 16.4 * dt
        a.y += a.vy * dt
        a.heading += a.spin * dt
        a.spin *= exp(-dt * (a.bounced ? 7.3 : 1.6))
        const floor = 0.165 + (a.y < 0.4 ? pavement(a.x, a.z) : 0)
        if (a.y < floor && a.vy < 0) {
          if (!a.bounced && a.vy < -2.8) combat.fx.shards(a.x, floor, a.z, a.vx, a.vz, 0, true)
          a.bounced = true
          a.y = floor
          a.vy = a.vy < -2 ? -a.vy * 0.234 : 0
        }
        const drag = exp(-dt * (a.bounced ? 6.25 : 1.94))
        a.vx *= drag
        a.vz *= drag
      } else {
        a.vx *= exp(-dt * 3.3)
        a.vz *= exp(-dt * 3.3)
        a.y = 0.173 + max(0, a.fall * (4.152 - 7.2 * a.fall))
      }
      if (a.fall > 1.87) a.gone = true
      continue
    }
    let f = dx * sin(drive) - dz * cos(drive),
      u = dx * cos(drive) + dz * sin(drive)
    if (d < 12.26 && f > -2.1 && abs(u) < 4.6) {
      a.panic = 1.27
      let side = dx * a.u + dz * a.az
      a.sign = (side < 0 ? -1 : 1) * (a.officer && d > 6 ? -1 : 1)
      if (abs(u) < 1.169 && f < 2.65 && f > -0.78 && (!CROSSFIRE || speed > 1.36)) {
        a.fall = 0
        a.vx = sin(drive) * speed * 0.71
        a.vz = -cos(drive) * speed * 0.71
        a.y = 0.21
        if (CROSSFIRE) {
          const side = clamp(u, -1, 1),
            kick = side * min(5, speed * 0.36)
          a.vx += cos(drive) * kick
          a.vz += sin(drive) * kick
          a.vy = clamp(0.26 * speed, 1.16, 5.27)
          a.spin = side * (1.41 + 0.139 * speed)
          if (speed > 3) combat.fx.shards(a.x, 0.67, a.z, a.vx, a.vz, side)
        }
        stats.people++
        impact(0.124)
        continue
      }
    }
    a.panic = max(0, (a.panic || 0) - dt)
    let run = clamp(a.panic * 2)
    a.run = damp(a.run || 0, run, 11, dt)
    let pace = mix(a.v, 4.71, a.run)
    if (a.officer && a.panic > 0 && d > 5) {
      let toward = atan2(-dx, dz)
      a.heading += wrap(toward - a.heading) * (1 - exp(-dt * 12))
      a.x += sin(a.heading) * pace * dt
      a.z -= cos(a.heading) * pace * dt
      a.phase += pace * dt * 3.51
      a.walk = 1
      continue
    }
    if (a.crossing) {
      let dist = hypot(a.x - a.homeX, a.z - a.homeZ)
      a.y = clamp((dist - a.dist + 0.874) * 2) * 0.15 + 0.01
      if (dist > a.dist + 0.56 && a.panic <= 0)
        a.sign = (a.x - a.homeX) * a.u + (a.z - a.homeZ) * a.az > 0 ? -1 : 1
    }
    a.phase += (pace * dt * (5.42 - a.run * 3.16)) / a.spec.height
    a.x += a.sign * a.u * pace * dt
    a.z += a.sign * a.az * pace * dt
    if (hypot(a.x - a.homeX, a.z - a.homeZ) > a.dist * 1.87 && a.panic <= 0)
      a.sign = (a.x - a.homeX) * a.u + (a.z - a.homeZ) * a.az > 0 ? -1 : 1
    if (pace > 0.03)
      a.heading += wrap(atan2(a.u, -a.az) + (a.sign < 0 ? PI : 0) - a.heading) * (1 - exp(-dt * 9.132))
    a.walk = damp(a.walk, pace > 0.1 ? 1 : 0, 10, dt)
  }
  if ((navTime -= dt) <= 0) {
    navTime = 0.38
    populate()
  }
}
function step(dt) {
  time += dt
  frameCount++
  if (crash) {
    crashStep(dt)
    return
  }
  const oldX = hero.x,
    oldZ = hero.z
  frontWall = closePolice = restrained = false
  updatePlayer(dt)
  trafficAI(dt)
  heat = policeAI(dt)
  combat?.step(dt, slip, stats, camA, msg)
  if (CROSSFIRE) aftershocks(dt)
  else separateWrecks()
  engine(dt, oldX, oldZ)
  hero.v = speed
  life(dt)
  simulateFX(dt)
  ttl -= dt
  hit *= exp(-dt * 5.1)
  follow(dt)
}
let pendingStreet = null,
  pendingSince = 0
function display() {
  let rd = roadFrame(hero.x, hero.z, laneChange?.heading ?? drive)?.r
  if (rd && streetName(rd) !== roadName && (!roadName || city.dist(rd, hero.x, hero.z) < rd.w + 0.68)) {
    if (pendingStreet !== rd.name) {
      pendingStreet = rd.name
      pendingSince = time
    }
    if (!roadName || time - pendingSince > 0.178) {
      roadName = streetName(rd)
      $('street').textContent = roadName
    }
  } else pendingStreet = null
  const score = String(round(distance)).padStart(4, '0') + ' m'
  if ($('score').textContent !== score) $('score').textContent = score
  $('status').classList.toggle('dodge', !crash && (stopped > 0.27 || (ttl > 0 && feedback === 'Dodge')))
  const status = crash
    ? ''
    : stopped > 0.27
      ? 'Steer out'
      : ttl > 0
        ? feedback
        : escaped > 0.76
          ? 'Losing them'
          : ''
  if ($('status').textContent !== status) $('status').textContent = status
  if (!crash && mode === 'play') audioUpdate(t, speed, drift, slip, heat, stopped)
}
let last = 0,
  acc = 0,
  raf = 0,
  paint = false,
  offscreen = false,
  lost = false
function stopClock() {
  cancelAnimationFrame(raf)
  raf = 0
  last = 0
}
function wake(redraw = false) {
  if (redraw) paint = true
  if (!raf && !document.hidden && !offscreen && !lost && mode !== 'load')
    raf = requestAnimationFrame(frame)
}
// Fixed simulation cadence keeps arcs and tyre slip identical across refresh rates.
function frame(now) {
  raf = 0
  if (document.hidden || offscreen || lost) return
  if (DEBUG && window.manual) {
    last = now
    return
  }
  const elapsed = last ? max(0, now - last) : 0
  if (mode === 'paused' || (mode === 'end' && now - finishTime > 691)) {
    if (paint) view(0)
    paint = false
    last = 0
    return
  }
  if (!paint && last && ((mode === 'intro' && elapsed < 32) || (mobile && elapsed < 13))) {
    wake()
    return
  }
  paint = false
  let dt = min(0.09, elapsed * 0.001)
  last = now
  t += dt
  if (mode === 'play') {
    draw.adapt(elapsed)
    acc += dt
    while (acc >= 1 / 120 && mode === 'play') {
      step(1 / 120)
      acc -= 1 / 120
    }
    city.stream(3)
    if (mode === 'play') display()
  }
  view(dt)
  wake()
}
async function boot() {
  let raw = $('data').textContent.trim()
  let binary = atob(raw)
  let arr = new Uint8Array(binary.length)
  for (let n = 0; n < binary.length; n++) arr[n] = binary.charCodeAt(n)
  $('data').remove()
  binary = raw = ''
  let stream = new Blob([arr]).stream().pipeThrough(new DecompressionStream('gzip'))
  city.loadMap(new Uint8Array(await new Response(stream).arrayBuffer()))
  start()
  frame(performance.now())
  notifyHost('violet:mulholland-ready')
}
boot().catch((e) => {
  $('help').textContent = 'Cannot load the city'
  notifyHost('violet:mulholland-ready')
  console.error(e)
})

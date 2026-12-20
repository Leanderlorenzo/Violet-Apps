import { burst, smoke } from './effects.js'
import { salvageFuel } from './petrol.js'
import { snags } from './snags.js'
import { canyon } from './pass.js'
import { vortex } from './vortex.js'
import { vault } from './vault.js'
import { crane } from './finale.js'
import { pursuit } from './rescue.js'
import { horizonGuide } from './haven.js'
import { collapse, thunder, signal } from './audio.js'
import { procession, spindrift } from './convoy.js'
import {
  T,
  group,
  setup,
  scene,
  feedback,
  camera,
  uni,
  mobile,
  sin,
  cos,
  atan2,
  hypot,
  min,
  max,
  mix,
  damp,
  clamp,
  rng,
  wrap,
  PI,
  abs,
  exp,
  round,
  floor,
} from './core.js'
import { vehicle, release, lineup, pose, trailer } from './fleet.js'
import { surface, sand, level, focus } from './sand.js'
import { turnControl } from './turn.js'
import { gauge } from './gauge.js'
import { clash, overlap } from './clash.js'
import { plume } from './windtrail.js'
import { musicReady, audioInfo, audioStart, audioUpdate, audioStop, upgrade, horn, bodyHit } from './audio.js'
const $ = (id) => document.getElementById(id),
  canvas = document.querySelector('canvas'),
  draw = setup(canvas)
const args = new URLSearchParams(location.search),
  inPhone = parent !== window && args.get('phone') === '1'
const mission = pursuit(),
  guide = horizonGuide()
// Preserve uninterrupted pursuit for links to the original arcade mode.
const continuous = args.get('mode') === 'endless'
const notifyHost = (data) => {
  if (inPhone) parent.postMessage(data, '*')
}
const dial = gauge($('health')),
  desert = sand(),
  dust = plume(),
  leap = vault(),
  whirl = vortex(),
  ravine = canyon(),
  traps = snags(),
  petrol = salvageFuel(),
  motorcade = procession(),
  driftSand = spindrift(),
  police = [],
  slot = group()
let hero,
  idx = max(
    0,
    lineup.findIndex(([id]) => args.get('vehicle') === id),
  ),
  night = args.has('night')
let mode = 'load',
  time = 0,
  t = 0,
  distance = 0,
  stats,
  drive,
  steer,
  speed,
  camA,
  rand,
  stopped,
  hit,
  integrity,
  impactUntil,
  impactPeak,
  lastRepair,
  age,
  deploy,
  serial,
  next,
  recordAtLaunch = 0,
  savedBest = 0
let hazard, breakAt, gap, sideStep, charge, boost, cooldown, swing, horizon, elevation, driveKick
// Measured in simulation time so a long frame or a pause cannot snap the lens.
let zoom = 0,
  zoomRate = 0,
  coverage = 0
const headStart = 2
const heavyPack = ['mack', 'blitz', 'digger', 'rhino', 'doof', 'carrier', 'royal', 'cathedral']
let input = null,
  key = 0,
  pressed = 0,
  dir = 0,
  lockTime = 0,
  ending = -1,
  best = 0
const ramp = (a, b, x) => {
  let y = clamp((x - a) / (b - a))
  return y * y * (3 - 2 * y)
}
// The light and sound emitters persist when the player switches vehicles.
const player = { rider: { tip: slot } }
for (const name of [
  'x',
  'y',
  'z',
  'dx',
  'dz',
  'a',
  'v',
  'W',
  'height',
  'pin',
  'seat',
  'pitch',
  'aim',
  'alt',
  'kick',
]) {
  Object.defineProperty(player, name, {
    get: () => hero[name],
    set: (value) => {
      hero[name] = value
    },
  })
}
const wound = { time: -10, side: 0, loss: 0 }
// Count only the hardest blow while cab, wheels and trailer are in contact.
function wear(amount, side, separate = false) {
  if (time >= impactUntil) {
    impactPeak = 0
    impactUntil = time + 0.43
  }
  amount *= hero.handling.damage
  const cost = separate ? amount : max(0, amount - impactPeak)
  if (!cost) return
  if (!separate) impactPeak += cost
  integrity = max(0, integrity - cost)
  wound.time = time
  wound.side = side
  wound.loss = cost
}
const combat = clash(player, police, wear)
// Start temporary drain with the stall warning. A single frame of
// deceleration from a ram should never flicker the gauge.
const stallWarning = 0.18
const health = () => integrity * clamp((2.12 - stopped) / (2.12 - stallWarning))
const scoreKey = 'madmax.convoy.distance'
function loadBest(value) {
  if (!Number.isFinite(value) || value < 0 || value >= 1e8) return
  savedBest = max(savedBest, floor(value))
  best = max(best, savedBest)
  recordAtLaunch = max(recordAtLaunch, savedBest)
  label('best', best ? 'Best  ' + best + ' m' : '')
}
try {
  loadBest(Number(localStorage.getItem(scoreKey)))
} catch {}
function saveBest(flush = false) {
  best = max(best, floor(distance))
  if (savedBest >= best || (!flush && best - savedBest < 25)) return
  try {
    const other = Number(localStorage.getItem(scoreKey))
    if (other > best && other < 1e8) loadBest(other)
    else localStorage.setItem(scoreKey, String(best))
  } catch {}
  savedBest = best
  notifyHost({ type: 'violet:mulholland-score', best })
}

const pool = [
  'peace',
  'pole',
  'fdk',
  'big',
  'scout',
  'nux',
  'razor',
  'eater',
  'pursuit',
  'blitz',
  'plough',
  'doof',
  'frank',
  'buick',
  'prince',
  'rock',
  'fire4',
  'med',
  'jerry',
  'elvis',
  'giga',
  'bones',
  'claw',
  'carrier',
  'rhino',
  'jaw',
  'bristle',
  'dodge',
  'bug',
  'digger',
  'mack',
  'rig',
]
function spawn(id, side, front, rate = 17) {
  if (id === hero.id) id = hero.id === 'rig' ? 'razor' : 'rig'
  let c = vehicle(id),
    cs = cos(drive),
    sn = sin(drive)
  c.x = hero.x + cs * side + sn * front
  c.z = hero.z + sn * side - cs * front
  c.a = c.angle = c.tow = drive
  c.v = rate
  c.dx = sn * rate
  c.dz = -cs * rate
  c.retreat = false
  c.phase = serial * 2.4173
  c.lane = side < 0 ? -1 : 1
  c.rank = serial++
  c.next = 0.96 + (c.rank % 4) * 0.46
  c.attack = 0
  c.behind = 0
  c.pace = 30.68 + 1.24 * (c.rank % 4) - 0.59 * c.mass
  c.order = 0
  c.wobble = 0
  c.grip = 1
  c.passed = false
  c.heading = drive
  c.flinch = 0
  c.impactRoll = 0
  c.yawRate = 0
  c.boost = 0
  c.entry = front
  trailer(c, 0)
  // Reserve a clear starting footprint before the first physics tick. The
  // row spacing uses tractor centres, so it can miss a long trailer or a
  // wreck spun across the next lane. Move only the arriving vehicle.
  if (front <= -40) {
    const blocked = (other) => overlap(c, other) || (c.rear && overlap(c.rear, other))
    for (let attempt = 0; attempt < 12; attempt++) {
      if (!police.some((p) => blocked(p) || (p.rear && blocked(p.rear)))) break
      c.x += cs * c.lane * 2.3
      c.z += sn * c.lane * 2.3
      trailer(c, 0)
    }
  }
  surface(c)
  if (c.rear) surface(c.rear)
  police.push(c)
  return c
}
function reset(retry = false) {
  ending = -1
  mission.reset()
  guide.hide()
  ravine.reset()
  traps.reset()
  petrol.reset()
  whirl.reset()
  leap.reset()
  motorcade.clear()
  clearTouch()
  if (hero) release(hero)
  for (let c of police) release(c)
  police.length = 0
  hero = vehicle(lineup[idx][0], true)
  hero.rider.tip.add(slot)
  hero.impactRoll = hero.yawRate = hero.flinch = hero.boost = 0
  focus(hero)
  trailer(hero, 0)
  surface(hero)
  if (hero.rear) surface(hero.rear)
  distance = time = steer = drive = camA = serial = stopped = age = hit = next = 0
  hazard = null
  charge = boost = cooldown = swing = driveKick = 0
  zoom = zoomRate = coverage = 0
  horizon = 0
  elevation = hero.y
  breakAt = 121
  gap = 0
  sideStep = 0
  rand = rng(2718)
  integrity = 1
  impactUntil = impactPeak = 0
  wound.time = lastRepair = -10
  wound.side = wound.loss = 0
  refit = true
  dial.reset()
  speed = 14.5
  deploy = headStart + 2.19
  stats = {
    passesEntered: 0,
    impaled: 0,
    playerToss: 0,
    pickups: 0,
    rockKicks: 0,
    salutes: 0,
    rows: 0,
    snags: 0,
    caught: 0,
    chrome: 0,
    falls: 0,
    rockHits: 0,
    whirls: 0,
    thrown: 0,
    scorched: 0,
    vaults: 0,
    evaded: 0,
    landings: 0,
    gates: 0,
    boosts: 0,
    rebounds: 0,
    ricochets: 0,
    confirmations: 0,
    riders: 0,
    pieces: 0,
    flips: 0,
    blowouts: 0,
    tripRolls: 0,
    reinforcements: 0,
    dodged: 0,
    pressure: 1,
    shots: 0,
    received: 0,
    hits: 0,
    wrecks: 0,
    ramKills: 0,
    collisions: 0,
    scrapes: 0,
    fires: 0,
    turns: 0,
    passes: 0,
  }
  combat.reset(stats)
  if (!retry) motorcade.open(hero)
  next = 2
  mode = 'intro'
  showPause()
  $('help').disabled = false
  $('help').textContent = 'Play'
  $('sky').textContent = night ? 'Night run' : 'Day run'
  $('vehicle').textContent = lineup[idx][1]
  for (const trait of ['speed', 'armor']) {
    const grade = hero.handling[trait]
    const bar = $(trait)
    bar.setAttribute('aria-valuenow', String(grade))
    bar.firstElementChild.textContent = 'I'.repeat(grade)
    bar.lastElementChild.textContent = 'I'.repeat(5 - grade)
  }
  $('intro').className = 'on'
  $('hud').className = $('end').className = ''
  label('best', best ? 'Best  ' + best + ' m' : '')
  uni.brake.value = 0
  paint = true
  last = acc = 0
}
function select(i) {
  idx = (i + lineup.length) % lineup.length
  reset()
  view(0)
  wake()
}
function begin() {
  if (mode === 'end') {
    const saved = input,
      k = contacts.get(input)
    reset(true)
    if (saved !== null) {
      contacts.set(saved, k)
      input = saved
    }
  }
  if (mode !== 'intro') return
  motorcade.clear()
  Object.assign(hero, { x: 0, z: 0, a: 0, tow: 0, traveled: 0, bounce: 0, bank: 0, v: 0 })
  trailer(hero, 0)
  surface(hero)
  if (hero.rear) surface(hero.rear)
  audioStart(hero)
  mode = 'play'
  showPause()
  age = t
  hero.dz = -speed
  hero.v = speed
  $('intro').className = ''
  $('hud').className = 'on'
  recordAtLaunch = best
  framePack(0)
  display()
  wake()
}
function summary(title, hint) {
  saveBest(true)
  $('end').className = mode === 'end' ? '' : 'on'
  $('end').toggleAttribute('data-wreck', mode === 'end')
  label('result', title)
  const metres = floor(distance)
  const personalBest = metres > recordAtLaunch && mode === 'end'
  const detail = best > metres ? 'Best  ' + best + ' m' : lineup[idx][1]
  const wrecks = stats.wrecks + (stats.wrecks === 1 ? ' wreck' : ' wrecks')
  label('record', (personalBest ? 'New best  ' : '') + metres + ' m')
  label('info', detail + '   /   ' + wrecks)
  label('again', hint)
}
function finish() {
  if (mode !== 'play') return
  mode = 'end'
  showPause()
  dial.update(health(), time, wound, lastRepair)
  $('health').hidden = true
  clearTouch()
  ending = 0
  leap.reset()
  combat.wreck(hero)
  collapse()
  $('hud').className = ''
  summary(stopped >= 2.12 ? 'Engine stalled' : 'Wrecked', 'Tap to run again')
}
function conclude(dt) {
  if (ending >= 3.86) return
  ending += dt
  if (ending >= 0.17) hero.root.visible = false
  combat.fallout(dt, ending)
  if (ending >= 2.29 && !$('end').className) {
    $('end').className = 'on'
    audioStop()
  }
}
// Ink stamps share the sound control's warm white and broken pencil edges.
const pauseButton = $('pause')
const bars = [
  ' .###@     .##@',
  ' #####.    ####@',
  ' @####.   .#####',
  ' #####    .#####',
  ' ##@##     #####',
  ' #####     ###@#',
  ' #####.    #####',
  ' @####.    #####',
  ' #####.    #####',
  ' #####     ####@',
  ' #####     #####',
  ' ####@    .#####',
  ' #####    .#####',
  ' #####     ##@##',
  ' #####     #####',
  ' #####     ####@',
  ' @####     ####@',
  '  @##.     @##@',
]
const triangle = [
  '  @#.',
  '  ###@.',
  '  #####@.',
  '  ##@####.',
  '  ########@.',
  '  ##########@.',
  '  ############@.',
  '  #########@####.',
  '  ###############@',
  '  ###############.',
  '  #############@',
  '  ############.',
  '  ##########@',
  '  ########@.',
  '  #######.',
  '  #####@',
  '  ###@',
  '  @#.',
]
function showPause() {
  pauseButton.hidden = mode !== 'play' && mode !== 'paused'
  if (pauseButton.hidden) return
  const paused = mode === 'paused'
  pauseButton.title = paused ? 'Resume game' : 'Pause game'
  pauseButton.setAttribute('aria-label', pauseButton.title)
  const pen = pauseButton.firstElementChild.getContext('2d')
  pen.clearRect(0, 0, 24, 24)
  pen.fillStyle = '#fffdf4'
  const stamp = paused ? triangle : bars
  stamp.forEach((row, y) => {
    for (let x = 0; x < row.length; x++) {
      const mark = row[x]
      if (mark === ' ') continue
      pen.globalAlpha = mark === '.' ? 0.44 : mark === '@' ? 0.77 : 1
      pen.fillRect(3 + x, 3 + y, 1, 1)
    }
  })
}
function togglePause() {
  if (mode === 'play') pause()
  else resume()
}
pauseButton.onmousedown = (event) => event.preventDefault()
pauseButton.onclick = togglePause
function pause() {
  if (mode !== 'play') return
  clearTouch()
  mode = 'paused'
  showPause()
  $('health').hidden = true
  audioStop()
  $('hud').className = ''
  summary('Paused', 'Tap to resume')
}
function resume() {
  if (mode !== 'paused') return
  $('end').className = ''
  audioStart()
  mode = 'play'
  showPause()
  $('hud').className = 'on'
  display()
  last = 0
  wake()
}
function locked() {
  return mode === 'load' || (mode === 'end' && ending < 2.29)
}
function press(k) {
  if (locked()) return
  if (mode === 'paused') {
    resume()
    return
  }
  if (mode !== 'play') begin()
  if (k !== dir) stats.turns++
  pressed = dir = k
  lockTime = speed < 4 ? 0.45 : 0.185
}
function lift() {
  pressed = 0
  if (lockTime <= 0) dir = 0
}
$('prev').onclick = () => select(idx - 1)
$('next').onclick = () => select(idx + 1)
$('garage').onclick = () => {
  audioStop()
  select(idx)
}
$('help').onclick = begin
$('sky').onclick = () => {
  night = !night
  $('sky').textContent = night ? 'Night run' : 'Day run'
  view(0)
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
  if (e.button !== 0 || locked()) return
  e.preventDefault()
  if (mode === 'paused') {
    resume()
    return
  }
  if (mode === 'intro') {
    const box = canvas.getBoundingClientRect()
    const i = motorcade.pick(
      hero,
      (2 * (e.clientX - box.left)) / box.width - 1,
      1 - (2 * (e.clientY - box.top)) / box.height,
    )
    if (i >= 0) {
      select(i)
      return
    }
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
  if (mode === 'play') pause()
  if (mode === 'end' && (document.hidden || offscreen)) audioStop()
  if (document.hidden || offscreen) stopClock()
}
document.addEventListener('visibilitychange', () => (document.hidden ? interrupt() : wake(true)))
addEventListener('pagehide', () => {
  interrupt()
  stopClock()
})
addEventListener('pageshow', () => wake(true))
addEventListener('blur', interrupt)
// Violet rotates the whole handset and resizes the existing frame. Direct
// desktop launches have no handset, so reveal the additional scene in place.
if (!mobile && !inPhone && !DEBUG) {
  const stage = document.querySelector('main')
  const reduce = matchMedia('(prefers-reduced-motion: reduce)')
  let reveal
  const toggle = turnControl(stage, (wide) => {
    reveal?.cancel()
    const previous = stage.clientWidth
    document.documentElement.classList.toggle('upright', !wide)
    toggle.update(wide)
    window.dispatchEvent(new Event('resize'))
    const next = stage.clientWidth
    if (reduce.matches || next === previous) return
    const crop = Math.max(0, (next - previous) / 2)
    reveal = stage.animate(
      wide
        ? [{ clipPath: 'inset(0 ' + crop + 'px round 22px)' }, { clipPath: 'inset(0 round 0)' }]
        : [{ opacity: 0.76 }, { opacity: 1 }],
      { duration: wide ? 480 : 230, easing: 'cubic-bezier(.22,.77,.25,1)' },
    )
  })
}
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
// The game owns both the drawing and its hit area. The launcher grants
// the desktop control once the handset is ready and handles its rotation.
let phoneTurn
if (inPhone)
  addEventListener('message', (e) => {
    if (e.source !== parent) return
    const data = e.data
    if (data?.type === 'violet:madmax-orientation' && typeof data.wide === 'boolean') {
      if (!phoneTurn)
        phoneTurn = turnControl(document.querySelector('main'), (wide) => {
          notifyHost({ type: 'violet:madmax-turn', wide })
        })
      phoneTurn.update(data.wide)
    }
    if (data?.type === 'violet:mulholland-state' && Number.isFinite(data.best)) loadBest(data.best)
    if (data?.type === 'violet:mulholland-active') {
      offscreen = !data.active
      if (offscreen) interrupt()
      else wake(true)
    }
  })
addEventListener('keydown', (e) => {
  if ((e.key === 'Enter' || e.code === 'Space') && e.target.tagName === 'BUTTON') return
  if (e.repeat) return
  if (mode === 'intro' && ['[', ']'].includes(e.key)) {
    select(idx + (e.key === '[' ? -1 : 1))
    return
  }
  if (inPhone && e.key === 'Escape') {
    e.preventDefault()
    saveBest(true)
    notifyHost('violet:mulholland-exit')
    return
  }
  if (['ArrowLeft', 'ArrowRight', 'a', 'd', 'A', 'D'].includes(e.key)) {
    e.preventDefault()
    key = ['ArrowLeft', 'a', 'A'].includes(e.key) ? -1 : 1
    press(key)
  }
  if (e.key === 'Escape' || e.key === 'p' || e.key === 'P') togglePause()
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

function drivePlayer(dt) {
  const c = hero
  lockTime -= dt
  if (!pressed && lockTime <= 0) dir = 0
  const heavy = clamp((c.mass - 1) / 2)
  steer = damp(steer, dir, dir ? 7.71 : 6.13, dt)
  let turn =
    (c.flight ? 0.29 : 1) *
    (1.228 - 0.31 * heavy + (c.bike ? 0.42 : 0)) *
    steer *
    (1.13 - 0.14 * clamp(speed / 20))
  // A controlled carve stores a short burst. Commit, then let the tyres bite.
  const wasBoosting = boost > 0
  boost = max(0, boost - dt)
  cooldown = max(0, cooldown - dt)
  if (dir && swing && swing !== dir) charge = 0
  if (dir) swing = dir
  if (!cooldown && speed > 9 && dir && abs(steer) > 0.37) charge = min(1, charge + dt * 2.86)
  if (!dir && charge >= 1 && abs(steer) < 0.52 && !cooldown) {
    boost = 1.83
    cooldown = 3.22
    stats.boosts++
    charge = 0
    gap = max(gap, 0.94)
    if (c.v > 4) {
      c.dx += sin(drive) * 4.32
      c.dz -= cos(drive) * 4.32
    }
  }
  if ((!dir && charge < 1) || stopped > 0.05 || speed < 5) charge = 0
  if (abs(steer) > 0.62 && dir) boost = max(0, boost - dt * 1.6)
  // Finish a clean burst to recover a sliver of plating.
  if (wasBoosting && !boost && time - wound.time > 1.8 && speed > 22 && integrity > 0 && integrity < 1) {
    integrity = min(1, integrity + 0.035)
    lastRepair = time
  }
  // Nitro always gets four seconds, even while carving. A drift can
  // overlap it without prematurely spending the can or stacking speed.
  c.nitro = c.nitro > dt + 1e-8 ? c.nitro - dt : 0
  const surge = ramp(0, 0.64, c.nitro)
  c.boost = max(ramp(0, 0.63, boost), surge)
  // Fast lens attack on ignition, much slower catch-up as power falls.
  driveKick = damp(driveKick, 0.62 * c.boost + 0.38 * surge, c.boost ? 14.8 : 3.75, dt)
  c.snared = max(0, (c.snared || 0) - dt)
  drive += turn * dt
  c.flinch = damp(c.flinch, 0, 5.5, dt) + c.yawRate * dt
  c.yawRate *= exp(-dt * 7.1)
  c.impactRoll *= exp(-dt * 6.3)
  if (c.strike && (c.strike.age += dt) >= 0.84) c.strike = null
  c.a = drive + (0.238 + 0.059 * heavy) * steer * clamp(speed / 14) + clamp(c.flinch, -0.17, 0.17)
  const sn = sin(drive),
    cs = cos(drive)
  let forward = c.dx * sn - c.dz * cs,
    side = c.dx * cs + c.dz * sn
  const grade = c.flight ? 0 : sin(c.slope)
  const limit =
    c.handling.cruise +
    stats.pressure * 0.44 -
    abs(steer) * (7.33 - 2.85 * surge) +
    12.9 * c.boost +
    9.8 * surge
  // Grade resists the driven wheels on climbs and carries speed over crests.
  forward -= 14.4 * grade * dt
  forward +=
    clamp((limit - forward) * (1.88 + 2.45 * surge), -12, c.handling.pull + 14.2 * c.boost + 31 * surge) * dt
  side *= exp(-dt * (c.flight ? 0.32 : 4.75 - abs(steer) * 1.79 - 2.15 * c.snared))
  if (stopped > 0.015 || sideStep > 0) {
    sideStep = max(0, sideStep - dt)
    side += steer * dt * 34.4
  }
  if (c.flight) {
    const f = c.flight
    f.age += dt
    f.rise -= dt * 19
    c.clearance = max(0, c.clearance + dt * f.rise)
    const u = clamp((f.age * 19) / (2 * 12.6 * f.scale)),
      k = sin(u * PI)
    c.rollAir = f.side * k * (0.44 + 0.88 * f.scale) * sin(5.8 * u + 0.47)
    c.pitchAir = k * 0.38 * cos(PI * u)
    c.swingAir = f.side * k * 0.69
    side -= dt * 12 * f.side * f.scale
    if (!c.clearance) {
      c.flight = null
      c.strike = { side: f.side, age: 0, rear: !!c.rear, cause: 'wind' }
      c.snared = 0.57
      c.bounce = -0.23
      side *= 0.61
      forward *= 0.88
      bodyHit(f.side)
      burst(c.x, c.y, c.z, 18, c.dx, c.dz, false)
      for (let i = -1; i < 2; i++) smoke(c.x + i * cs, c.y, c.z + i * sn, c.dx, c.dz)
    }
  }
  c.dx = forward * sn + side * cs
  c.dz = -forward * cs + side * sn
  c.x += dt * c.dx
  c.z += dt * c.dz
  c.v = hypot(c.dx, c.dz)
  c.traveled += c.v * dt
  c.kick *= exp(-dt * 16)
  c.bounce *= exp(-dt * 12)
  focus(c)
  trailer(c, dt)
  surface(c)
  if (c.rear) surface(c.rear)
  // Follow the travel line, never the truck's visual yaw or collision impulses.
  camA += wrap(drive - camA) * (1 - exp(-dt * (c.rear ? 6.4 : 5.58)))
  // Follow a fraction of the rise. Keep the horizon stable through the roll.
  elevation = damp(elevation, c.y + c.clearance * 0.28 + 0.083 * c.v * sin(c.slope), 9.8, dt)
  c.y += c.clearance
  if (c.rear) c.rear.y += c.clearance
  const leadGrade = (level(c.x + sn * 13, c.z - cs * 13) - level(c.x - sn * 5, c.z + cs * 5)) / 18
  horizon = damp(horizon, clamp(leadGrade, -0.32, 0.32), 4.4, dt)
  uni.brake.value = abs(steer)
}
// Reserves enter far behind the camera. A flanker has to drive the
// whole length of the rig before it can turn across the nose.
function join(id, rush = false) {
  const lane = serial % 2 === 0 ? 1 : -1
  let row = -42 - (serial % 4) * 3.2
  const side = lane * (rush ? 9.6 : 5.1 + rand() * 6.7)
  for (let c of police) {
    const u = c.x - hero.x,
      v = c.z - hero.z
    if (abs(u * cos(drive) + v * sin(drive) - side) < 4 && abs(u * sin(drive) - v * cos(drive) - row) < 14)
      row -= 16
  }
  const c = spawn(id, side, row, rush ? 36 : 31)
  stats.reinforcements++
  return c
}
function intercept() {
  const c = join(heavyPack[stats.gates % heavyPack.length], true)
  c.order = 1
  c.cutoff = true
  c.limit = max(54, c.limit * 1.79)
  c.clock = 0
  c.attack = 0
  hazard = c
  stats.gates++
  breakAt = distance + 243 + rand() * 73
}
function endRush(c, cleared) {
  if (hazard !== c) return
  hazard = null
  c.cutoff = false
  c.order = 0
  if (cleared) {
    c.left = true
    c.exiting = 1.6
    c.stun = 0.8
    stats.dodged++
    gap = max(gap, 1.1)
  }
}
function move(c, dt) {
  c.v = hypot(c.dx, c.dz)
  c.x += c.dx * dt
  c.z += c.dz * dt
  c.traveled += c.v * dt
  trailer(c, dt)
  surface(c)
  if (c.rear) surface(c.rear)
}
// A long lens can still see the outside of a turn after a vehicle has
// left its pursuit lane. Wait for the whole car to pass the trailing edge.
function clearOfShot(c) {
  const behind = (c.z - hero.z) * cos(camA) - (c.x - hero.x) * sin(camA)
  const tail = hero.rear ? hero.trailer.hitch + 2 * hero.trailer.L : 0
  return behind > tail + 11 + 10 * zoom + c.L
}
function hunt(c, dt) {
  const cs = cos(drive),
    sn = sin(drive),
    x = c.x - hero.x,
    z = c.z - hero.z
  const front = x * sn - z * cs,
    side = x * cs + z * sn
  const d = hypot(x, z),
    flank = hero.W + c.W + 2.18
  c.age += dt
  c.hurt = max(0, c.hurt - dt)
  c.stun = max(0, c.stun - dt)
  c.kick *= exp(-dt * 12)
  c.bounce *= exp(-dt * 11)
  c.impactRoll *= exp(-dt * 5.6)
  c.yawRate *= exp(-dt * (c.stun ? 2.07 : 4.33))
  c.a += c.yawRate * dt
  c.heading += wrap(drive - c.heading) * (1 - exp(-dt * (c.bike ? 5.5 : c.mass > 2 ? 2.35 : 3.92)))
  if (c.blowout) {
    combat.skid(c, dt)
    if (!c.dead) move(c, dt)
    return true
  }
  if (!c.passed && front > -12) c.passed = true
  if (c.order) {
    c.clock += dt
    if (c.order === 1 && front > 6.5) {
      c.order = 2
      c.clock = 0
      horn(c, c.lane * 0.68, 12, true)
    } else if (c.order === 2 && front > 23.6) {
      c.order = 3
      c.clock = 0
      c.wall = drive
      c.shift = side
    }
    if (c.order === 3) {
      const u = ramp(0, 1.22, c.clock),
        a = c.wall - c.lane * u * 1.36
      const f = 28 * (1 - ramp(0.07, 1.39, c.clock))
      const slide = -c.shift * 1.21 * sin(PI * clamp(c.clock / 1.32))
      const k = c.stun ? 1.4 : 8.5
      c.a += wrap(a - c.a) * (1 - exp(-dt * k))
      c.dx = damp(c.dx, sin(c.wall) * f + cos(c.wall) * slide, k, dt)
      c.dz = damp(c.dz, -cos(c.wall) * f + sin(c.wall) * slide, k, dt)
      move(c, dt)
      if (front < -7 || abs(side) > 20 || c.clock > 6.1) endRush(c, true)
      return true
    }
    if (c.clock > 8.2 || (c.passed && front < -23) || abs(side) > 31) endRush(c, true)
  }
  const overshoot = abs(wrap(drive - c.heading))
  if (
    !c.left &&
    !c.order &&
    c.passed &&
    c.age > 1.66 &&
    front < 4.65 &&
    (overshoot > 0.235 + (c.rank % 3) * 0.056 || (boost > 1 && front < -0.5 && c.rank % 3 !== 1))
  ) {
    c.left = true
    c.exiting = 1.36 + rand() * 0.84
    c.attack = 0
  }
  if (c.retreat) {
    // Break away on the outside of the formation. Don't cross the player's
    // path to reach the exit lane.
    if (d > 39 && (clearOfShot(c) || d > 156)) return false
    c.a += wrap(c.escapeHeading - c.a) * (1 - exp(-dt * 1.9))
    const coast = clamp(c.v, 12, 18)
    c.dx = damp(c.dx, coast * sin(c.a), 2.8, dt)
    c.dz = damp(c.dz, -coast * cos(c.a), 2.8, dt)
    move(c, dt)
    return true
  }
  if (c.left) {
    c.exiting -= dt
    if ((front < -32 || (front < -13 && abs(side) > 24)) && clearOfShot(c)) return false
    if (c.exiting < 0) {
      c.left = false
      c.next = c.age + 1.64
    }
    c.dx *= exp(-dt * 0.33)
    c.dz *= exp(-dt * 0.33)
    move(c, dt)
    return true
  }
  // Retire a laggard only after it is outside the rear of the view.
  if ((front < -92 || (front < -43 && c.passed)) && clearOfShot(c)) return false
  if (abs(side) > 3.6 && !c.order) c.lane = side < 0 ? -1 : 1
  if (c.age >= c.next && abs(front) < 10 && !c.attack && !c.order && !gap && !hazard) {
    c.attack = 1.61 + stats.pressure * 0.089
    c.next = c.age + 3.33 + rand() * 2.2
    c.cut = c.rank % 3 === 0 || rand() > 0.67
  }
  const swing = sin(time * 0.821 + c.phase)
  let desired = flank + (c.rank % 3) * 1.485
  let ahead = (c.rank % 3) * 4.96 - 3.1 + swing * 1.98
  if (c.attack) {
    c.attack = max(0, c.attack - dt)
    if (c.cut) {
      ahead = hero.L + c.L + 0.54
      if (front > hero.L + c.L - 1.18) desired = 0.24
    } else {
      ahead = c.rank % 2 === 0 ? -1.52 : 1.55
      if (abs(front) < 6.5) desired = -1
    }
  }
  if (gap > 0 || hazard) {
    desired = flank + (c.rank % 4) * 1.56 + 1.35
    ahead = hazard ? -3.61 : -9.3
  }
  if (c.order) {
    desired = flank + 0.51
    ahead = 36
  }
  // As the front closes in, the lighter pursuers accelerate up the
  // exposed flanks, leaving room for the heavy convoy behind them.
  const funnel = whirl.spot
  const surge =
    !funnel || c.rear || c.order || c.mass > 2.7
      ? 0
      : ramp(0, 2.05, time - funnel.start) * (1 - ramp(6, 8.6, time - funnel.start))
  if (surge) {
    ahead = mix(ahead, 14 + (c.rank % 3) * 4.5, surge)
    desired = mix(desired, flank + 1.25 * (c.rank % 3), surge)
  }
  if (front < -7.1) desired = max(desired, flank - 0.35)
  const target = c.lane * (desired + 0.54 * sin(c.age * 2.46 + c.phase))
  const blocking = c.attack && c.cut && front > 3.85 && front < hero.L + c.L + 2.19 && abs(side) < 2.38
  // Reserves spend their initial burst closing the distance. They
  // lose that advantage as soon as they reach a fast car's flanks.
  const approach =
    !continuous && mission.phase === 'chase'
      ? max(0, hero.handling.cruise - 25) * ramp(0, 9, -front) * (1 - ramp(5, 8, c.age))
      : 0
  const chase = clamp(
    speed + (ahead - front) * 1.13,
    7,
    c.order ? 37.6 : c.pace + 0.58 * stats.pressure + 6 * surge + approach,
  )
  // The convoy cannot mirror the player's extra acceleration.
  const chaseLimit = mix(
    c.order ? 40 : 36.5 + 4 * surge,
    hero.handling.cruise + 5.5,
    ramp(0, 0.8, hero.nitro),
  )
  const v = blocking ? max(1, speed - 15.2) : min(chase, chaseLimit * c.grip)
  const lateral = clamp((target - side) * 1.527, -10.3, 10.3)
  const tx = sin(c.heading) * v + cs * lateral,
    tz = -cos(c.heading) * v + sn * lateral
  const pull = (c.order ? 2.75 : 2.05 - 0.148 * c.mass) * (c.stun ? 0.21 : 1)
  c.dx = damp(c.dx, tx, pull, dt)
  c.dz = damp(c.dz, tz, pull, dt)
  c.a += wrap(atan2(c.dx, -c.dz) - c.a) * (1 - exp(-dt * (c.stun ? 0.94 : 5.6)))
  move(c, dt)
  return true
}
// Release from beyond the back edge of the shot after two seconds of
// driving. The trailer and taller trucks have a more distant chase camera.
// Each pair crosses into view under its own power, following the exit line.
function launchPack() {
  if (mission.wave > 1) {
    const riders =
      mission.wave === 2
        ? ['jaw', 'nux', 'blitz', 'pole', 'doof']
        : mission.wave === 3
          ? ['big', 'bristle', 'royal', 'cathedral', 'rock', 'pole']
          : [
              heavyPack[(mission.wave - 4) % heavyPack.length],
              pool[next++ % pool.length],
              pool[next++ % pool.length],
              mission.wave % 2 ? 'doof' : 'pole',
              pool[next++ % pool.length],
            ]
    for (const id of riders) join(id, true)
    breakAt = distance + 110
    return
  }
  const tail = hero.rear ? hero.trailer.hitch + hero.trailer.L * 2 : 0
  // The damped camera trails the heading on tight turns.
  const bend = 12 * abs(wrap(drive - camA))
  const start = 13.6 + tail + bend + (hero.jetpair ? 5 : 0)
  // Plymouth Rock is replaced by the longer War Rig when it is the lead.
  spawn('rock', 4.73, -start - (hero.id === 'rock' ? 4.8 : 0), 31)
  spawn('giga', -5.95, -start - 2.98, 32)
  spawn('doof', 10.75, -start - 10.26, 31)
  spawn('peace', -9.64, -start - 14.21, 31)
  spawn('pole', 13.37, -start - 24.1, 32)
  breakAt = distance + 121
}
function step(dt) {
  // A call and two responses across the convoy, before alternate storm fronts.
  const warning = time % 208
  for (let i = 0; i < 3; i++) {
    const beat = 7.28 + 0.388 * i
    if (warning < beat && warning + dt >= beat) {
      const caller = police.find((c) => !c.dead && c.jetpair) || hero
      horn(
        i === 1 ? hero : i === 2 ? police.find((c) => !c.dead && c !== caller) || hero : caller,
        [0.68, 0, -0.61][i],
        18,
        true,
      )
      if (i === 0) stats.salutes++
    }
  }
  weatherBeat(time, dt)
  time += dt
  if (!hero.pin) drivePlayer(dt)
  gap = max(0, gap - dt)
  if ((!serial && time >= headStart - 1e-8) || mission.due(time)) {
    mission.start(time)
    deploy = 2.19
    gap = hero.nitro
    launchPack()
  }
  const feeding = continuous || mission.feeding(time)
  if (feeding && serial && !hero.nitro && !hazard && distance > breakAt && police.length < 12) intercept()
  const old = stats.pressure
  stats.pressure =
    1 + Number(distance > 138) + Number(distance > 338) + Number(distance > 693) + Number(distance > 1142)
  if (old < stats.pressure) upgrade(stats.pressure)
  let bodies = [hero],
    count = 0
  if (hero.rear) bodies.push(hero.rear)
  for (let j = police.length - 1; j >= 0; j--) {
    let c = police[j]
    if (c.pin) {
      if (c === hazard) endRush(c, false)
      if (c.pin.after > 0.35) {
        release(c)
        police.splice(j, 1)
      }
      continue
    }
    if (c.dead) {
      surface(c)
      combat.tumble(c, dt)
    }
    if (c.dead && c === hazard) endRush(c, false)
    if (
      c.dead
        ? c.dead < 0.05 &&
          (!c.whirled || c.clearance < 0.1) &&
          (clearOfShot(c) || hypot(c.x - hero.x, c.z - hero.z) > 225)
        : !hunt(c, dt)
    ) {
      if (hazard === c) hazard = null
      if (!c.dead) stats.passes++
      release(c)
      police.splice(j, 1)
      continue
    }
    bodies.push(c)
    if (c.rear) bodies.push(c.rear)
    if (!c.dead) count++
  }
  drive += ravine.step(dt, time, hero, drive, distance, police, stats, combat, storm(time + 9) < 0.36, wear)
  traps.step(
    dt,
    hero,
    drive,
    distance,
    police,
    combat,
    stats,
    ravine.clear && !hero.flight && storm(time + 4.7) < 0.27 && storm(time) < 0.25 && !(hazard?.order >= 2),
  )
  if (hero.pin) {
    stopped = 0
    speed = hero.v
    leap.reset()
    if (hero.pin.hit) {
      integrity = 0
      finish()
    } else combat.step(dt, time, bodies, null)
    return
  }
  const blocked = combat.solve(bodies)
  speed = hero.v = hypot(hero.dx, hero.dz)
  const progress = hero.dx * sin(drive) - hero.dz * cos(drive)
  distance += max(0, progress) * dt
  if (blocked && progress < 4) sideStep = 0.4
  stopped = blocked && progress < 3 ? stopped + dt : max(0, stopped - dt * (progress < 4 ? 0.41 : 2.37))
  whirl.step(dt, time, hero, drive, police, combat, stats)
  leap.step(dt, time, hero, police, camA, combat, stats)
  combat.step(dt, time, bodies, leap.active)
  if (petrol.step(dt, hero, police, stats, drive, storm(time) < 0.21 && ravine.clear && !hero.flight)) {
    const kick = 10.7 * (1 - ramp(0, 0.5, hero.nitro))
    hero.nitro = 4
    hero.boost = 1
    hero.dx += sin(drive) * kick
    hero.dz -= cos(drive) * kick
    hero.kick = 0.86
    speed = hero.v = hypot(hero.dx, hero.dz)
    gap = max(gap, 4)
  }
  deploy -= dt
  if (
    feeding &&
    deploy <= 0 &&
    gap <= 0 &&
    (!hazard || count < 4) &&
    count < 5 + floor(stats.pressure * 0.69) &&
    police.length < 11
  ) {
    join(pool[next++ % pool.length])
    deploy = 0.72 + rand() * 0.49
  }
  if (!continuous && mission.track(dt, time, hero, drive, police, max(boost, hero.nitro))) {
    hazard = null
    signal()
  }
  framePack(dt)
  if (!health()) finish()
  else if (distance >= savedBest + 25) saveBest()
}
function label(id, value) {
  if ($(id).textContent !== value) $(id).textContent = value
}
function display() {
  label('score', floor(distance) + ' M')
  label('street', lineup[idx][1])
  $('hud').toggleAttribute('data-objective', !continuous && time < 3.5)
  const direction = mission.cue(time)
  let cue = ''
  if (stopped > stallWarning) cue = 'Stalled   Turn to break free'
  else if (direction) cue = direction
  else if (hazard && !hazard.dead && hazard.order >= 2) cue = 'Cutoff   Break away'
  else if (ravine.message(time)) cue = ravine.message(time)
  else if (hero.nitro > 0.14) cue = 'Nitro'
  else if (charge >= 1) cue = 'Release to boost'
  else if (boost > 0.14) cue = 'Boost'
  else if (hazard?.order === 1 && hazard.passed) cue = hazard.lane === 1 ? 'Passing right' : 'Passing left'
  else if (time - lastRepair < 0.85) cue = 'Repaired'
  else if (recordAtLaunch && distance > recordAtLaunch && distance < recordAtLaunch + 39) cue = 'New best'
  else if (continuous && time < 4.1 && recordAtLaunch) cue = 'Best  ' + recordAtLaunch + ' m'
  else if (time > 4.1 && time < 8 && !stats.boosts) cue = 'Hold drift   Release for boost'
  label('status', cue)
  dial.update(health(), time, wound, lastRepair)
  audioUpdate(police, time, steer, stopped, stats.pressure, max(storm(time), gust(time) * 0.61), hero.boost)
}
function gust(t) {
  const u = t % 81
  const pass = (a, b) => ramp(a, a + 2.8, u) * (1 - ramp(b - 3.7, b, u))
  return 0.57 * pass(38, 48) + 0.48 * pass(61, 69)
}
// The first cell overtakes the vehicle before the first nightfall.
// On a night start keep the cool foreground until the leading edge arrives.
function storm(t) {
  t %= 104
  return ramp(8, 17.8, t) * (1 - ramp(23.3, 30.6, t)) + ramp(79, 86.2, t) * (1 - ramp(91, 98.8, t))
}
const lightning = [15.78, 18.51, 22.16, 25.22, 84.92, 88.65, 92.37]
const quietSky = matchMedia('(prefers-reduced-motion: reduce)')
function weatherBeat(t, dt) {
  const u = t % 104
  for (const flash of lightning)
    if (u < flash + 0.32 && u + dt >= flash + 0.32) thunder(Math.sin(flash * 3), 0.44)
}
function skyFlash() {
  const u = time % 104
  uni.squallLight.value.set(0, 0, 0)
  for (const flash of lightning) {
    const age = u - flash
    if (age < 0 || age > 0.76) continue
    const a = (flash * 4.1) % PI
    uni.squallLight.value.set(
      cos(a),
      sin(a),
      (quietSky.matches ? 0.16 : 0.86) * ramp(0, 0.045, age) * exp(-6 * age),
    )
  }
}
// Look a fraction of a second ahead, giving a closing flanker room before it
// reaches the player. Count a tractor and its trailer as a single vehicle.
function framePack(dt) {
  const sn = sin(camA),
    cs = cos(camA)
  const hitch = hero.rear ? hero.trailer.hitch + hero.trailer.L : 0
  let crowd = 0,
    flank = 0
  for (const c of police) {
    if (c.dead && !(c.whirled && c.clearance > 0.1)) continue
    const x = c.x - hero.x,
      z = c.z - hero.z
    const side = abs(x * cs + z * sn)
    const behind = z * cs - x * sn
    const closing = clamp((hero.dz - c.dz) * cs - (hero.dx - c.dx) * sn, 0, 16)
    const tail = behind > 0 ? max(0, behind - hitch - closing * 0.55) : -behind
    const near = (1 - ramp(12, 32, hypot(side, tail))) * (c.left ? 0.52 : 1)
    crowd += near
    flank = max(flank, near * ramp(4, 12, side + 0.24 * tail))
  }
  const need = clamp(0.84 * ramp(0.5, hero.rear ? 5 : 4.6, crowd) + 0.26 * flank)
  if (!dt) {
    zoom = coverage = need
    zoomRate = 0
    return
  }
  // Let the shot breathe across passing cars, short gaps and rolling wrecks.
  coverage = max(need, coverage - dt * 0.42)
  const rate = coverage > zoom ? 4.45 : 2.92
  const delta = zoom - coverage,
    impulse = zoomRate + rate * delta,
    drag = exp(-rate * dt)
  zoom = clamp(coverage + (delta + impulse * dt) * drag)
  zoomRate = (zoomRate - impulse * rate * dt) * drag
}
// Measure the chosen model only on selection or relayout. Leave the framing
// steady while the convoy moves, including flags and the tall pole rider.
let refit = true
const heading = document.querySelector('#intro h1')
const roomChanged = () => {
  refit = true
}
new ResizeObserver(roomChanged).observe(heading)
window.addEventListener('resize', roomChanged)
function fitShowroom() {
  const box = canvas.getBoundingClientRect()
  if (!box.width || !box.height) return
  const limit = clamp((heading.getBoundingClientRect().top - box.top) / box.height - 0.035, 0.4, 0.64)
  camera.clearViewOffset()
  camera.updateMatrixWorld()
  hero.root.updateMatrixWorld(true)
  const viewProjection = new T.Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse)
  const v = new T.Vector3(),
    clip = new T.Matrix4()
  let left = Infinity,
    right = -Infinity,
    low = Infinity,
    high = -Infinity
  hero.root.traverseVisible((part) => {
    if (part.name === 'Flame jet') return
    const points = part.geometry?.attributes.position
    if (!points) return
    clip.multiplyMatrices(viewProjection, part.matrixWorld)
    for (let i = 0; i < points.count; i++) {
      v.fromBufferAttribute(points, i).applyMatrix4(clip)
      const x = 0.5 + 0.5 * v.x,
        y = 0.5 - 0.5 * v.y
      left = min(left, x)
      right = max(right, x)
      low = min(low, y)
      high = max(high, y)
    }
  })
  const scale = min(1, 0.93 / (right - left), (limit - 0.095) / (high - low))
  const x = clamp(0.5 - 0.5 / scale, right - 0.965 / scale, left - 0.035 / scale)
  const y = clamp(0.5 - 0.5 / scale, high - limit / scale, low - 0.095 / scale)
  const w = camera.aspect
  camera.setViewOffset(w, 1, x * w, y, w / scale, 1 / scale)
  refit = false
}
function view(dt) {
  const h = hero,
    intro = mode === 'intro'
  const cut = intro ? 0 : 1,
    heavy = clamp((h.L - 2.2) / 2.16)
  const rear = h.rear ? 1 : 0
  const aspect = clamp(0.53 / camera.aspect, 0.96, 1.44)
  const reach = zoom * (1 - 0.55 * ramp(0.64, 1.6, camera.aspect))
  const accent = quietSky.matches
    ? 0
    : ramp(-0.48, 0.25, leap.active?.phase ?? -1) * (1 - ramp(0.56, 1, leap.active?.phase ?? -1))
  const punch = quietSky.matches || intro ? 0 : driveKick * (h.pin ? 1 - ramp(0, 0.34, h.pin.age) : 1)
  const snap = h.nitro ? Math.exp(-4.9 * (4 - h.nitro)) : Math.exp(-6.1 * (1.83 - boost))
  const focal = intro
    ? 61
    : 59.8 -
      accent * (rear ? 6.2 : 3.6) +
      6.2 * reach +
      (14.6 + 10.6 * snap) * punch +
      2.25 * (1 - ramp(0, 0.84, time))
  if (camera.fov !== focal) {
    camera.fov = focal
    camera.updateProjectionMatrix()
  }
  if (intro) {
    motorcade.drive(h, t)
  } else {
    if (camera.view?.enabled) camera.clearViewOffset()
    const sn = sin(camA),
      cs = cos(camA)
    const rig = h.rear ? h.trailer.hitch + h.trailer.L * 2 : 0
    const spread = 1 + 0.37 * (aspect - 1)
    const tall = h.jetpair
    const follow = h.bike
      ? 10.55
      : rear
        ? 14.56 + rig
        : h.id === 'cathedral'
          ? 23.4
          : tall
            ? 20.14
            : 13.68 + heavy * 3.65
    const len = (follow + reach * (h.bike ? 10.82 : rear ? 12.74 : 13.45)) * spread * (1 - 0.074 * punch)
    const lift = h.bike
      ? 5.82
      : rear
        ? 12.78
        : h.id === 'cathedral'
          ? 14.7
          : tall
            ? 12.91
            : 7.53 + heavy * 2.53
    const normalHeight = (lift + reach * (h.bike ? 3.78 : rear ? 4.46 : tall ? 3.91 : 5.26)) * spread
    const nominal = mix(
      rear ? 0.337 : tall ? 0.394 : 0.349,
      atan2(normalHeight - h.height * 0.43, len) - 0.019,
      reach,
    )
    // Drop the eye behind the car on boost. Guard the chase ray on steep descents.
    const floor = level(h.x - sn * len, h.z + cs * len) - elevation + 2.4
    const alt = max(floor, normalHeight * (1 - 0.245 * punch) - horizon * len * 0.32)
    const pitch =
      nominal + atan2(alt - h.height * 0.43, len) - atan2(normalHeight - h.height * 0.43, len) - 0.041 * punch
    const side = h.rear ? clamp(sin(camA - h.tow) * rig * 0.32, -2.18, 2.18) : 0
    const cx = h.x + side * cs,
      cz = h.z + side * sn,
      y = alt + elevation
    camera.position.set(cx - sn * len, y, cz + cs * len)
    const targetY = y - Math.tan(pitch - 0.092 * storm(time) - 0.032 * accent) * len
    if (h.pin) {
      // Lock onto the falling chassis before rising above the near lip.
      // Interpolating pitch alone loses sight of the car on a downhill entry.
      const rise = ramp(0, 0.83, h.pin.age)
      const lock = ramp(0, 0.52, h.pin.age)
      const length = h.rear ? 15.4 : 10.2
      camera.position.lerp(new T.Vector3(h.x - sn * length, h.pin.ground + 14.5, h.z + cs * length), rise)
      camera.lookAt(mix(cx, h.x, lock), mix(targetY, h.y + 1.35, lock), mix(cz, h.z, lock))
    } else camera.lookAt(cx, targetY, cz)
  }
  if (ending >= 0) crane(h, camA, ending)
  if (mode === 'play' || mode === 'paused') guide.show(t, camA)
  else guide.hide()
  uni.centre.value.set(h.x, level(h.x, h.z), h.z)
  const phase = time % 104
  const dark = night ? 1 : ramp(31.3, 39.7, phase) * (1 - ramp(66, 76, phase))
  uni.gale.value = storm(time)
  uni.liftVeil.value = ramp(0.0, 1.21, h.clearance)
  skyFlash()
  uni.parade.value = intro ? 1 : 0
  uni.gust.value = intro ? 0 : gust(time)
  // Carry the chalk light over the first few seconds of driving.
  uni.ochre.value = night ? 0 : 1 - ramp(0.55, 11.65, time)
  uni.twilight.value = dark * (1 - 0.68 * uni.gale.value)
  uni.evening.value = ramp(6, 15, phase) * (1 - ramp(72, 82, phase))
  let bearing = mix(2.61, -0.102, cut)
  uni.sun.value.set(sin(bearing), 0.088 + 0.039 * cut + 0.046 * sin(time * 0.139), -cos(bearing)).normalize()
  // Project the exhaust glow from the back axle, following trailer yaw.
  const light = uni.nitroLight.value
  light.w = 0
  if (h.nitro && !h.pin && ending < 0) {
    const tail = h
    const reach = h.exhaustZ + (h.bike ? 1.05 : 1.98)
    const power = ramp(0, 0.52, h.nitro) * (1 - clamp(h.clearance * 0.57))
    light.set(
      tail.x - sin(tail.a) * reach,
      tail.z + cos(tail.a) * reach,
      tail.a,
      power * (0.87 + 0.13 * sin(floor(time * 16) * 2.66) + 0.7 * exp(-6 * (4 - h.nitro))),
    )
  }
  uni.stageFire.value.w = 0
  let i = 0,
    all = [h, ...(intro ? motorcade.pack : police)],
    wheels = []
  for (let c of all) {
    pose(c, intro ? t : time, c === h ? steer : clamp(wrap(c.a - drive) * 1.44, -1, 1), intro)
    if (!c.dead && c.root.visible) {
      if (c.jet && c.heat > uni.stageFire.value.w) {
        const dx = c.jetpair ? 0 : c.jet[0]
        uni.stageFire.value.set(
          c.x + cos(c.a) * dx - sin(c.a) * c.jet[2],
          c.y + c.jet[1],
          c.z + sin(c.a) * dx + cos(c.a) * c.jet[2],
          c.heat,
        )
        uni.twinJet.value.set(cos(c.a), 0, sin(c.a)).multiplyScalar(c.jetpair ? c.jet[0] : 0)
      }
      const sn = sin(c.a),
        cs = cos(c.a)
      if (i < uni.vehicleLight.value.length)
        uni.vehicleLight.value[i++].set(c.x + sn * c.L, c.z - cs * c.L, sn, -cs)
      wheels.push(c)
      if (c.rear) wheels.push(c.rear)
    }
  }
  if (intro && refit) fitShowroom()
  uni.vehicles.value = i
  desert(h, wheels, !intro)
  dust(h, wheels.slice(1), dt, abs(steer), !intro && ending < 0)
  driftSand(h, all, t, intro, max(uni.gust.value, 0.84 * uni.gale.value))
  ravine.draw(time)

  whirl.draw(time)
  leap.draw(time)
  hit = combat.draw(dt, !intro && ending < 0, ending)
  draw(h.x, h.z, t, hit, mode === 'play' ? dial : null)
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
  if (!raf && !document.hidden && !offscreen && !lost && mode !== 'load') raf = requestAnimationFrame(frame)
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
  if (mode === 'paused' || (mode === 'end' && ending >= 3.86)) {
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

    if (mode === 'play') display()
  } else if (mode === 'end') {
    let elapsed = dt
    while (elapsed > 1 / 60) {
      conclude(1 / 60)
      elapsed -= 1 / 60
    }
    conclude(elapsed)
  }
  view(dt)
  wake()
}

reset()
if (DEBUG) {
  if (location.hash === '#capture') window.manual = true
  window.md = {
    mission,
    ravine,
    traps,
    petrol,
    whirl,
    leap,
    musicReady,
    audioInfo,
    get hero() {
      return hero
    },
    get state() {
      return {
        mode,
        time,
        distance,
        stats,
        boost,
        charge,
        drive,
        camA,
        zoom,
        health: health(),
        ending,
        integrity,
        wound: { ...wound },
        stopped,
        best: max(best, floor(distance)),
        speed,
      }
    },
    select,
    lineup,
    gust,
    storm,
    overlap,
    solve: combat.solve,
    trailer,
    pack: motorcade.pack,
    police,
    scene,
    feedback,
    view,
    draw,
    frame,
    press,
    lift,
    begin,
    reset,
    finish,
    camera,
    uni,
    pause,
    resume,
    step,
    idle(dt) {
      t += dt
      view(dt)
    },
    advance() {
      if (mode === 'play') {
        t += 1 / 120
        step(1 / 120)
        if (mode === 'play' && Math.round(time * 120) % 2 === 0) display()
      } else if (mode === 'end') {
        t += 1 / 120
        conclude(1 / 120)
      }
    },
  }
}
view(0)
wake()
notifyHost('violet:mulholland-ready')

import { encounters } from './breakaway.js'
import { sin, cos, min, max, abs, clamp, hypot, scene } from './core.js'
import { car, restore } from './actors.js'
import { walls, dist } from './city.js'
import { upgrade } from './audio.js'

// Distance is measured by the existing odometer, including the corners.
const thresholds = [0, 100, 250, 450, 750]
const call = ['', '', 'Reinforcements', 'Air support', 'Military convoy', 'Maximum pursuit']
const units = ['police', 'interceptor', 'armor']
const finishes = [0x1a1a1f, 0x263040, 0x747453]
// Seven regular units plus roadblock cars which can join the same pursuit.
// Match the full ten-car pool so every active slot has a finite target.
export const gap = [6.46, 6.91, 8.17, 11.15, 11.93, 13.33, 15.11, 16.4, 17.7, 19.1]
export const lane = [-1.4, 1.48, -4.05, -0.42, 2.96, -3.21, 0.91, -1.85, 3.18, -3.95]
export function dispatcher(hero, police) {
  let timer = 0,
    next = 0,
    level = 0,
    serial = 0
  const spare = units.map(() => [])
  const stars = document.createElement('div')
  stars.id = 'wanted'
  stars.setAttribute('role', 'img')
  const icons = thresholds.map((_, index) => {
    const icon = document.createElement('span')
    icon.textContent = String.fromCharCode(0xe000 + index)
    icon.setAttribute('aria-hidden', 'true')
    stars.append(icon)
    return icon
  })
  document.body.append(stars)
  const street = encounters(hero, police, spawn, stars)
  function show(n) {
    if (level === n) return
    level = n
    stars.setAttribute('aria-label', 'Wanted level ' + n + ' of 5')
    icons.forEach((icon, j) => icon.classList.toggle('lit', j < n))
    stars.classList.toggle('visible', n > 0)
  }
  function reset() {
    street.reset()
    show(0)
    timer = 0.36
    next = 0
    serial = 0
  }
  function begin(stats) {
    show(1)
    Object.assign(stats, {
      lastInput: -10,
      quiet: false,
      escapes: 0,
      blocks: 0,
      sightings: 0,
      contacts: 0,
      stars: 1,
      reinforcements: 0,
      interceptors: 0,
      armor: 0,
    })
    for (const [i, c] of police.entries()) {
      c.slot = i
      c.unit = 0
      c.nextAttack = 8.3 + i * 2.67
      c.limit = 13
    }
  }
  function release(i) {
    const c = police[i]
    c.root.removeFromParent()
    restore(c)
    spare[c.unit].push(c)
    police.splice(i, 1)
  }
  function spawn(unit, p, slot, speed, time) {
    const c = spare[unit].pop() || car(units[unit], finishes[unit])
    if (!c.root.parent) scene.add(c.root)
    c.root.visible = true
    restore(c)
    Object.assign(c, {
      type: 'police',
      breaking: false,
      post: null,
      unit,
      slot,
      x: p.x,
      z: p.z,
      a: p.a,
      v: min(28, max(17.5, speed + 8.95)),
      hp: [3, 4, 7][unit],
      limit: [13, 17, 25][unit],
      stun: 0,
      cool: 0,
      cut: null,
      impactTime: 0,
      nextAttack: time + (unit === 0 ? 6.86 : 3.42) + (serial % 3) * 0.77,
      charge: 0,
      flip: null,
      bank: 0,
      y: 0,
      scars: 0,
      stage: 0,
      skid: undefined,
      lurch: 0,
      haze: 0,
      recoil: null,
      dead: 0,
      roll: 0,
      pitch: 0,
      kick: 0,
      steer: 0,
      spin: 0,
      dent: 0,
      lag: 0,
    })
    police.push(c)
    return c
  }
  // Enter along the player's actual route, just below the camera. Short
  // histories extend backwards on the starting street. Avoid stacking
  // successive reinforcements on a hairpin or inside the city's walls.
  function entry(trace, slot) {
    const last = trace.at(-1)
    for (let attempt = 0; attempt < 10; attempt++) {
      const desired = last.d - 18.6 - 3.6 * Math.floor(attempt / 2)
      let j = trace.length - 1
      while (j > 0 && trace[j].d > desired) j--
      const p = trace[j]
      const extra = p.d - desired
      const off = (attempt % 2 === 0 ? 1 : -1) * (lane[slot] < 0 ? -1 : 1) * (1.45 + 0.45 * (serial % 2))
      const x = p.x - extra * sin(p.a) + off * cos(p.a),
        z = p.z + extra * cos(p.a) + off * sin(p.a)
      if (hypot(x - hero.x, z - hero.z) < 16.55 || police.some((c) => hypot(c.x - x, c.z - z) < 5.34))
        continue
      if (walls.some((w) => dist(w, x, z) < 1.43)) continue
      return { x, z, a: p.a }
    }
    return null
  }
  function tick(dt, trace, meters, speed, time, stats, msg, drive, roadFrame) {
    if (level < 5 && Math.round(meters) >= thresholds[level]) {
      show(level + 1)
      stats.stars = level
      if (!stats.quiet) upgrade(level)
      if (!stats.quiet) msg(call[level], 1.83)
      timer = 0
    }
    // Retire only completed wrecks and units which fell well out of frame.
    // Leave burning wrecks in the world as the next patrol enters.
    let active = 0,
      suv = 0,
      heavy = 0
    for (let i = police.length - 1; i >= 0; i--) {
      const c = police[i]
      const d = hypot(c.x - hero.x, c.z - hero.z)
      c.lag = d > 31 ? (c.lag || 0) + dt : 0
      if (c.dead === -1 || d > 51 || (!c.dead && c.lag > 1.1)) {
        release(i)
        continue
      }
      if (c.dead || c.post || c.breaking) continue
      active++
      if (c.unit === 1) suv++
      if (c.unit === 2) heavy++
    }
    if (street.tick(dt, trace, meters, speed, time, stats, msg, drive, roadFrame)) return
    // Compact the remaining cars toward the front when a leader is lost.
    let index = 0
    // Alternate the flanking lane to suit the side of the street. Promote
    // special vehicles as they catch the rear of the group.
    const positions = police.filter((c) => !c.dead && !c.post && !c.breaking)
    for (const c of positions) {
      const d = hypot(c.x - hero.x, c.z - hero.z)
      c.priority = (d > 20 ? 3 : 0) + (c.unit === 2 ? -2 : c.unit === 1 ? -1 : 0)
    }
    positions.sort((a, b) => a.priority - b.priority)
    for (const c of positions) c.slot = index++
    timer -= dt
    if (active >= level + 2 || timer > 0 || police.length >= gap.length) return
    const p = entry(trace, active)
    if (!p) {
      timer = 0.107
      return
    }
    let unit = 0
    if (level >= 4 && heavy < level - 3) unit = 2
    else if (level >= 2 && suv < (level === 5 ? 2 : 1)) unit = 1
    spawn(unit, p, active, speed, time)
    stats.reinforcements++
    if (unit === 1) stats.interceptors++
    if (unit === 2) stats.armor++
    serial++
    timer = 0.665 - level * 0.07
  }
  function mayCharge(c, time) {
    if (time < next || police.some((x) => !x.dead && (x.cut || x.charge > 0))) return false
    next = time + 5.25 - 0.52 * level
    return true
  }
  return { begin, reset, tick, mayCharge, motion: street.motion }
}

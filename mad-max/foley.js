import { sample } from './bank.js'
const { sin, cos, abs, hypot, min, max, exp } = Math
const clamp = (x, a = 0, b = 1) => max(a, min(b, x))
// Bell family, tuning and phrase. Low notes get a higher, audible companion
// so the rig and tanker calls still differ on small speakers.
export const calls = {
  rig: [7, 0.934, 2],
  cathedral: [8, 0.739, 2],
  royal: [5, 0.817, 3],
  doof: [8, 0.951, 3],
  giga: [5, 1.09, 1],
  peace: [6, 1.047, 2],
  rock: [3, 0.919, 1],
  pursuit: [2, 1.092, 0],
  nux: [1, 1.028, 2],
  big: [6, 0.888, 1],
  razor: [3, 1.104, 0],
  eater: [7, 0.827, 1],
  pole: [2, 0.917, 1],
  elvis: [2, 1.021, 2],
  fdk: [1, 0.896, 2],
  mack: [5, 0.904, 2],
  plough: [4, 1.026, 0],
  frank: [2, 0.942, 2],
  buick: [3, 0.935, 0],
  prince: [2, 0.972, 1],
  claw: [3, 1.048, 2],
  fire4: [3, 1.178, 1],
  dodge: [2, 1.052, 1],
  bug: [1, 1.11, 0],
  med: [4, 1.1, 1],
  bones: [3, 0.853, 2],
  carrier: [7, 1.089, 2],
  digger: [6, 0.773, 2],
  rhino: [4, 0.884, 2],
  blitz: [5, 1.036, 0],
  scout: [0, 1.122, 1],
  jerry: [0, 0.942, 2],
  jaw: [6, 0.812, 3],
  bristle: [8, 0.774, 1],
}
const faces = ['panel0', 'panel1'],
  sides = ['panel2', 'panel3']
const clang = ['clank1', 'bong1', 'thud3', 'bing1', 'lightclunk2', 'thud2', 'mechanical2']
const rings = ['clink1_0', 'clink2', 'clink3', 'bing1', 'lightclunk1']
function family(c) {
  return c.bike ? 2 : c.mass >= 2 || c.track ? 0 : 1
}
export const pulse = (doof, t) => {
  const phase = ((t * 160) / 60) % (doof ? 2 : 4)
  return clamp((phase - (doof ? 0 : 0.32)) / (doof ? 1.54 : 1.74))
}
export function sounds(ac, out, music) {
  let seed = 414,
    hero,
    started = false,
    prev = -1,
    drive = 0,
    slide = 0,
    prevSide = 0,
    nextHonk = 0,
    duck = 0,
    nitro = 0,
    rush = 0,
    lastSpeed = 0,
    gear = 0
  let skid = 0,
    pass = 0,
    hot = 0,
    gust = 0,
    prevCrest = 0,
    engine = 0,
    turn = 0,
    other = 0
  let contact = new WeakMap(),
    nearest = null
  const rand = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296
  const live = new Set(),
    loops = new Map(),
    previous = new Map()
  const debug = DEBUG ? { maxVoices: 0, counts: {}, kinds: {} } : null
  function count(key) {
    if (debug) debug.counts[key] = (debug.counts[key] || 0) + 1
  }
  function pick(names) {
    const old = previous.get(names)
    let k = Math.floor(rand() * names.length)
    if (k === old) k = (k + 1) % names.length
    previous.set(names, k)
    return names[k]
  }
  const decay = ac.createDelay(0.5),
    echo = ac.createGain(),
    eq = ac.createBiquadFilter()
  decay.delayTime.value = 0.093
  echo.gain.value = 0.078
  eq.type = 'highpass'
  eq.frequency.value = 373
  decay.connect(eq).connect(echo).connect(out)
  const direct = ac.createGain()
  direct.connect(out)
  direct.connect(decay)
  function voice(name, pan, repeat) {
    const src = ac.createBufferSource(),
      level = ac.createGain(),
      p = ac.createStereoPanner?.() || ac.createGain()
    src.buffer = sample(ac, name)
    src.loop = repeat
    level.gain.value = 0
    if (p.pan) p.pan.value = clamp(pan, -0.94, 0.94)
    src
      .connect(level)
      .connect(p)
      .connect(repeat ? out : direct)
    return { src, v: level.gain, rate: src.playbackRate, p: p.pan }
  }
  // Limit the short secondary noises by audio time. This also works when a
  // recording schedules a complete mix before OfflineAudioContext starts.
  function play(name, vol, pan = 0, pitch = 1, delay = 0, duration = 0, glide = 1) {
    if (vol < 0.007) return
    const now = ac.currentTime
    for (const q of live) if (q.end <= now) live.delete(q)
    if ((live.size >= 29 && vol < 0.2) || live.size >= 40) return
    const q = voice(name, pan, false)
    const start = now + delay,
      life = duration || q.src.buffer.duration / (pitch * min(1, glide))
    q.rate.setValueAtTime(pitch, start)
    if (glide !== 1) q.rate.exponentialRampToValueAtTime(pitch * glide, start + life * 0.83)
    q.v.setValueAtTime(0, start)
    q.v.linearRampToValueAtTime(vol, start + 0.0018)
    if (duration) {
      q.v.setValueAtTime(vol, start + life * 0.68)
      q.v.linearRampToValueAtTime(0, start + life)
    }
    q.end = start + life
    q.src.start(start)
    if (duration) q.src.stop(q.end + 0.01)
    live.add(q)
    if (debug) {
      debug.maxVoices = max(debug.maxVoices, live.size)
      debug.kinds[name] = (debug.kinds[name] || 0) + 1
    }
  }
  function bed(key, name, gain, pitch, pan = 0, lag = 0.056) {
    const at = ac.currentTime
    let q = loops.get(key)
    if (q && q.name !== name) {
      q.v.setTargetAtTime(0, at, 0.042)
      q.src.stop(at + 0.231)
      loops.delete(key)
      q = null
    }
    if (!q) {
      if (gain < 0.001) return
      q = voice(name, pan, true)
      q.name = name
      q.rate.value = pitch
      q.src.start(at, rand() * 0.227)
      loops.set(key, q)
    }
    if (q.silent && gain < 0.0005) {
      if (at - q.last > 0.75) {
        q.src.stop(at + 0.02)
        loops.delete(key)
      }
      return
    }
    const silent = gain < 0.0005
    if (q.vol === undefined || silent !== q.silent || abs(q.vol - gain) > 0.001) {
      q.vol = gain
      q.v.setTargetAtTime(silent ? 0 : gain, at, lag)
    }
    q.silent = silent
    q.last = at
    if (!silent && (q.pitch === undefined || abs(q.pitch - pitch) > 0.002)) {
      q.pitch = pitch
      q.rate.setTargetAtTime(pitch, at, 0.042)
    }
    if (!silent && q.p && (q.pan === undefined || abs(q.pan - pan) > 0.01)) {
      q.pan = pan
      q.p.setTargetAtTime(clamp(pan, -0.93, 0.93), at, 0.06)
    }
  }
  function start(h) {
    hero = h
    started = true
    nearest = null
    contact = new WeakMap()
    prev = -1
    lastSpeed = h.v
    gear = 0
    nitro = rush = duck = pass = turn = drive = slide = other = prevSide = hot = gust = prevCrest = 0
    nextHonk = 0.88
    skid = family(h)
    engine = family(h)
    const now = ac.currentTime
    for (const q of live) if (q.end > now) q.src.stop(now + 0.003)
    live.clear()
    for (const q of loops.values()) q.src.stop(now + 0.005)
    loops.clear()
    if (debug) {
      debug.maxVoices = 0
      debug.counts = {}
      debug.kinds = {}
    }
    music.gain.setTargetAtTime(1, now, 0.03)
  }
  function info(c) {
    if (!contact.has(c) || contact.get(c).rank !== c.rank)
      contact.set(c, {
        rank: c.rank,
        next: 0,
        rub: 0,
        grinding: 0,
        scratch: 0,
        lastStrike: -1,
        lastHorn: -10,
        jet: false,
        passing: 0,
      })
    return contact.get(c)
  }
  function horn(c, side, range, urgent = false, doppler = 0) {
    if (!started || !c) return
    const m = info(c)
    if (!urgent && (prev < nextHonk || prev - m.lastHorn < 5.7 || range > 19)) return
    const [bank, tune, phrase] = calls[c.id]
    const rate = tune * (0.978 + 0.037 * rand()) * (1 + clamp(doppler / 285, -0.065, 0.083))
    const vol = (urgent ? 0.568 : 0.403) * clamp(1.21 - range * 0.025, 0.52, 1.06) * (bank >= 5 ? 1.09 : 1)
    const slide = urgent ? 0.918 : 0.978 - 0.023 * rand()
    const name = 'bell' + bank
    if (phrase === 0 && !urgent) play(name, vol, side, rate, 0, 0, slide)
    else {
      const first = bank > 4 ? 0.257 : 0.142
      play(name, vol * 0.92, side, rate * 1.023, 0, first, 0.991)
      const wait = first + 0.061 + 0.094 * rand()
      play(name, vol, side * 0.75, rate, wait, phrase === 1 && !urgent ? first * 1.17 : 0, slide)
      if (phrase === 3) play('bell6', vol * 0.46, side * 0.58, rate * 1.053, wait + 0.168, 0, 0.953)
    }
    if (bank >= 4) play('gust', vol * 0.304, side, 1.51, 0, 0.291, 0.68)
    duck = max(duck, urgent ? 0.31 : 0.151)
    nextHonk = prev + (urgent ? 2.52 : 1.72 + rand() * 1.85)
    m.lastHorn = prev
    count(urgent ? 'warning' : 'horn')
  }
  function contactSound(a, b, nx, nz, closing, friction, side, depth) {
    if (!started) return
    const A = a.owner || a,
      B = b.owner || b
    const x = (a.x + b.x) * 0.5 - hero.x,
      z = (a.z + b.z) * 0.5 - hero.z
    const d = hypot(x, z)
    if (!A.player && (d > 18 || closing < 3.8 || other > prev)) return
    const lr = A.player
      ? clamp((nx * cos(hero.a) + nz * sin(hero.a)) * 0.79, -0.89, 0.89)
      : clamp((x * cos(hero.a) + z * sin(hero.a)) / 10, -0.91, 0.91)
    const m = info(B)
    const size = a.owner || b.owner ? 1 : clamp((B.mass + A.mass - 1.54) / 4.5)
    const weight = 1.174 - 0.335 * size
    if (A.player && side && friction > 0.82) {
      const power = clamp(0.192 + 0.059 * friction + 0.162 * (a.spike + b.spike))
      m.rub = prev + 0.124
      m.grinding = max(m.grinding, power)
      m.pan = lr
      if (prev > m.scratch) {
        m.scratch = prev + 0.071 + 0.093 * rand()
        play(
          pick(rings),
          0.132 + 0.142 * power,
          lr,
          (0.58 + 0.724 * rand()) * weight,
          0.009,
          0.128 + rand() * 0.137,
          0.72,
        )
        count('teeth')
      }
    }
    if (m.next > prev || (closing < 1.07 && !(side && friction > 1.5) && depth < 0.045)) return
    const scale = clamp(0.174 + closing * 0.079 + friction * 0.029)
    const vol = (0.202 + 0.478 * scale) * (A.player ? 1 : 0.38 * clamp(1 - d / 22))
    const pitch = weight * (0.823 + 0.261 * rand())
    m.next = prev + (A.player ? 0.187 : 0.48)
    if (!A.player) other = prev + 0.206
    const plate = pick(side ? sides : faces)
    play(plate, vol, lr, pitch, 0, 0, 0.937)
    play(pick(clang), vol * 0.86, lr * 0.61, (0.536 + 0.334 * rand()) * weight, 0.014 + 0.031 * rand())
    if (scale > 0.39 || side) {
      play(pick(rings), vol * 0.519, lr * 0.8, 1.072 * weight, 0.06 + 0.054 * rand())
      play('rattle1', vol * 0.437, lr * 0.58, 0.736 + 0.467 * rand(), 0.072 + 0.05 * rand(), 0.417)
    }
    if (A.player) {
      duck = max(duck, 0.163 + 0.219 * scale)
      count(side ? 'grind' : 'plate')
    } else count('distant')
  }
  function blast(c, side) {
    const s = family(c)
    play('panel' + (s === 0 ? 0 : 2), 0.419, side, 0.712 + 0.244 * rand())
    play('mechanical1', 0.374, side * 0.82, 0.604 + 0.47 * rand(), 0.075)
    play('thud2', 0.233, side, 0.68, 0.275)
    if (c.roll) play('panel1', 0.277, side * 0.85, 0.731 + 0.2 * rand(), 0.377)
    duck = max(duck, 0.257)
    count('wreck')
  }
  function blowout(pan, heavy) {
    const rate = (heavy ? 0.78 : 1.02) + 0.12 * rand()
    play('thud3', 0.39, pan, rate * 1.27, 0, 0.16, 0.67)
    play(pick(clang), 0.25, pan, rate, 0.012, 0.2, 0.82)
    play('spray' + Math.floor(rand() * 3), 0.31, pan, rate, 0.041, 0.4, 0.61)
    play('skid' + Math.floor(rand() * 3), 0.24, pan, rate * 1.45, 0.058, 0.49, 0.55)
  }
  function bounce(pan) {
    play(pick(clang), 0.23, pan, 0.79 + 0.35 * rand(), 0.016, 0.244)
    play('thud3', 0.231, pan * 0.38, 0.56 + 0.38 * rand())
  }
  function hit(pan, fatal) {
    const pitch = 0.763 + rand() * 0.673
    play(pick(rings), fatal ? 0.168 : 0.083, pan, pitch, 0.002, 0.084 + rand() * 0.065)
    if (fatal) play('mechanical2', 0.092, pan * 0.62, 0.818 + rand() * 0.34, 0.075, 0.127)
  }
  function volley(pan, alt, cycle, opening) {
    if (alt) {
      play('jet2', 0.548, pan * 0.48, 1.17, 0.007, 0.438, 0.764)
      play('mechanical2', 0.312, -pan * 0.52, 1.51, 0.105, 0.207)
    } else if (cycle % 3 === 1) {
      play('lightclunk1', 0.22, pan * 0.46, 1.351 + rand() * 0.28, 0.015, 0.109)
      if (opening) play('panel2', 0.179, pan, 0.886, 0.014, 0.294)
    } else {
      play('clink2', 0.132, pan * 0.546, 1.71 + rand() * 0.446, 0.042, 0.086)
      if (opening) play('mechanical2', 0.233, 0.25, 1.129, 0, 0.172)
    }
    count(alt ? 'arc' : cycle % 3 ? 'heavy' : 'fast')
  }
  function answer(c, side, d) {
    let vol = 0.256 / (1 + 0.045 * d)
    if (c.jet) play('jet1', vol * 1.717, side, 1.647, 0, 0.297, 0.571)
    else if (family(c) === 0) play('panel0', vol * 1.501, side, 0.812, 0.011, 0.221)
    else play('squeakyclick1', vol, side, 0.91 + 0.52 * rand(), 0.016, 0.206)
    count('reply')
  }
  function flame(c, d, lr, t) {
    if (!c.jet || c.dead) return
    const m = info(c),
      doof = c.jetpair || c.id === 'doof'
    const u = pulse(doof, t)
    const on = u > 0.005 && u < 0.995
    const power = clamp(1 - d / 28)
    if (on && !m.jet && power > 0.12) {
      play(
        'jet' + (((c.rank || 0) + Math.floor((t * 4) / 3)) % 3),
        (doof ? 0.386 : 0.292) * power,
        lr,
        doof ? 0.879 + rand() * 0.121 : 1.23 + rand() * 0.311,
        0,
        doof ? 0.626 : 0.513,
        0.881,
      )
      if (doof) play('jet2', 0.153 * power, lr - 0.252, 0.844, 0.045, 0.548)
      count('flame')
    }
    m.jet = on
  }
  function update(pack, t, steer, stall, weather) {
    if (!started) return
    const dt = clamp(t - prev, 0, 0.096),
      now = ac.currentTime
    prev = t
    const h = hero,
      S = sin(h.a),
      C = cos(h.a),
      v = h.v
    const ratio = clamp(v / 23),
      drag = clamp(stall / 0.73)
    const lateral = abs(h.dx * C + h.dz * S)
    const slip = clamp((lateral - 0.51) / 8.3 + 0.37 * abs(steer)) * clamp(v * 0.164)
    // A fast countersteer releases the loaded outside wheel before the other one bites.
    if (
      slip > 0.242 &&
      (slide <= 0.242 || (Math.sign(steer) !== prevSide && abs(steer) > 0.18)) &&
      t > turn
    ) {
      skid = (skid + 1 + Math.floor(rand() * 2)) % 3
      prevSide = Math.sign(steer)
      turn = t + 0.341
      play('spray' + skid, 0.197 + 0.089 * ratio, -prevSide * 0.51, 0.843 + rand() * 0.357)
      count('drift')
    }
    if (slide > 0.413 && slip <= 0.413 && v > 9)
      play('spray' + ((skid + 2) % 3), 0.129, -0.38 * prevSide, 0.783, 0, 0.342)
    slide = slip
    const ridge = clamp(abs(h.slope || 0) * 3.15),
      crest = (h.slope || 0) - prevCrest
    prevCrest = h.slope || 0
    const load = clamp(0.49 + 0.4 * steer * steer + (0.12 * (v - lastSpeed)) / max(0.01, dt))
    const g = v < 9 ? 0 : v < 17 ? 1 : 2
    if (g > gear && t > drive) {
      drive = t + 0.738
      play('lightclunk2', 0.097, 0, 0.66 + 0.28 * rand(), 0, 0.24)
    }
    gear = g
    lastSpeed = v
    const driveOut = h.boost || 0
    const overdrive = clamp((v - 26) / 19) * driveOut
    if (h.nitro > nitro) {
      play('jet2', 0.52, -0.24, 0.74, 0.04, 1.23, 1.68)
      play('motor' + engine, 0.35, 0.16, 0.61, 0.19, 1.41, 2.25)
      duck = max(duck, 0.33)
    }
    if ((driveOut > 0.38 && rush <= 0.38) || h.nitro > nitro) {
      play('thud2', 0.418, 0, 0.581)
      play('jet1', 0.413, -0.55, 1.25, 0.021, 0.68, 0.67)
      play('jet0', 0.387, 0.61, 0.72, 0.066, 0.87, 1.36)
      play('motor' + engine, 0.274, 0.1, 0.741, 0.081, 0.921, 2.18)
      play('gust', 0.248, -0.46, 1.35, 0.22, 0.75, 0.69)
      duck = max(duck, 0.22)
      count('boost')
    }
    nitro = h.nitro || 0
    rush = driveOut
    const rev = clamp(
      0.567 + 0.038 * v - 0.181 * gear + 0.219 * slip + 0.062 * load + 0.022 * sin(t * 17),
      0.518,
      1.774,
    )
    if (h.id === 'elvis')
      bed('twin', 'motor0', 0.143 * (0.92 + 0.08 * sin(t * 13)), rev * (0.924 + 0.015 * sin(t * 8)), 0.5)
    bed(
      'engine',
      'motor' + engine,
      (engine === 0 ? 0.222 : 0.189) * (0.67 + 0.34 * load + rush * 0.42) * (1 - drag * 0.68),
      rev * (engine === 2 ? 1.28 : engine === 0 ? 0.846 : 1),
      h.id === 'elvis' ? -0.5 : 0,
      0.035,
    )
    bed(
      'dune',
      'dune',
      (0.131 + 0.14 * ridge + 0.119 * slip) * ratio,
      0.683 + 0.546 * ratio + 0.136 * ridge,
      0.117 * sin(0.78 * t),
    )
    bed('grit', 'grit', (0.078 + 0.102 * ridge + 0.14 * slip) * ratio, 0.742 + 0.414 * ratio, -steer * 0.45)
    bed(
      'gust',
      'gust',
      (0.032 + 0.164 * weather + 0.19 * rush + 0.16 * overdrive) * (0.258 + 0.742 * ratio),
      0.801 + 0.13 * sin(0.61 * t) + 0.124 * ratio + 0.395 * overdrive,
      0.41 * sin(0.74 * t),
      0.147,
    )
    if ((crest > 0.0068 || ridge > 0.74) && v > 11 && t > gust) {
      gust = t + 0.472 + 0.81 * rand()
      play('spray' + Math.floor(3 * rand()), 0.082 + 0.074 * ridge, rand() - 0.5, 0.53 + 0.328 * rand())
      count('sand')
    }
    bed(
      'skid',
      'skid' + skid,
      (h.track ? 0.102 : 0.204) * slip ** 1.21,
      (0.726 + 0.365 * ratio + 0.068 * sin(t * 16)) * (engine === 0 ? 0.91 : 1.084),
      steer * 0.46,
      0.038,
    )
    let grind = 0,
      grindPan = 0,
      friction = 0,
      track = h.track ? 0.243 : 0,
      trackPan = 0,
      fire = 0,
      firePan = 0,
      loud = 0,
      best = 0,
      source = null,
      pan = 0,
      rel = 0
    flame(h, 0, 0.053, t)
    for (const c of pack) {
      const x = c.x - h.x,
        z = c.z - h.z,
        d = hypot(x, z),
        side = x * C + z * S,
        lr = clamp(side / max(6, d), -0.919, 0.919)
      const m = info(c),
        near = clamp(1 - d / 24),
        closing = -((c.dx - h.dx) * x + (c.dz - h.dz) * z) / max(0.2, d)
      if (c.stage === 2 || c.dead) {
        const f = near * (c.dead ? 0.212 : 0.126)
        if (f > fire) {
          fire = f
          firePan = lr
        }
      }
      if (c.dead) continue
      flame(c, d, lr, t)
      if (c.track && near * 0.187 > track) {
        track = near * 0.187
        trackPan = lr
      }
      if (m.rub > t && m.grinding > grind) {
        grind = m.grinding
        grindPan = m.pan
        friction = clamp(abs(c.v - v) / 12)
      }
      if (t > m.rub) m.grinding = 0
      const amount = near * (family(c) === 0 ? 1.05 : 0.806) * (0.82 + 0.18 * clamp(c.v / 22))
      const weight = amount * (nearest === c ? 1.22 : 1)
      if (weight > best) {
        best = weight
        source = c
        loud = amount
        pan = lr
        rel = closing
      }
      if (c.attack > 0 && !m.attacking && !c.cutoff && (closing > -0.68 || c.mass > 1.8) && d < 15)
        horn(c, lr, d, false, closing)
      m.attacking = c.attack > 0
      if (d < 10 && closing > 5.8 && t > pass && t > m.passing && c.age > 0.411) {
        pass = t + 0.919
        m.passing = t + 3.34
        play('gust', 0.216 * near, lr, 1.413, 0, 0.559, 0.538)
        if (c.track || c.mass >= 2) play('track', 0.102 * near, lr, 1.23, 0.05, 0.353, 0.73)
        count('pass')
      }
    }
    bed('tread', 'track', track * (h.track ? ratio : 1), 0.728 + 0.584 * ratio, trackPan)
    bed('burn', 'burn', fire, 1 + 0.041 * sin(8 * t), firePan, 0.119)
    if (grind > 0 && hot <= 0) {
      hot = 1
      pass = max(pass, t + 0.145)
      engine = family(h)
      count('scrape')
    }
    if (grind === 0) hot = 0
    const variant = grindPan < 0 ? 1 : h.spike > 0.45 ? 2 : 0
    bed(
      'rub',
      'spike' + variant,
      grind * 0.388,
      0.714 + 0.493 * friction + 0.144 * ratio + 0.04 * sin(75 * t),
      grindPan,
      0.031,
    )
    nearest = source
    bed(
      'convoy',
      source ? 'motor' + family(source) : loops.get('convoy')?.name || 'motor0',
      0.19 * loud * loud,
      (0.67 + 0.017 * (source?.v || 0)) * clamp(1 + rel * 0.009, 0.803, 1.18),
      pan,
      0.094,
    )
    music.gain.setTargetAtTime(1 - duck, now, duck > 0.19 ? 0.023 : 0.138)
    duck *= exp(-dt * 4.376)
  }
  return { start, update, horn, contactSound, blast, blowout, bounce, hit, volley, answer, debug }
}

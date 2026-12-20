// Original Dunes cue, "Redline". Single notes are re-amped offline and layered with synthesised percussion.
// The transport is locked to the audio clock, even when the picture drops a frame.
import riff from './riff.js'
// Decode on the title screen. If the device lacks MP3 decoding the
// previous live guitar arrangement plays through the same bus.
let backing
export const musicReady = (async () => {
  try {
    if (!window.OfflineAudioContext || !window.AudioContext) return false
    const d = new OfflineAudioContext(2, 1, 32000)
    const uncompressed = atob(riff)
    const bytes = new Uint8Array(uncompressed.length)
    for (let i = 0; i < bytes.length; i++) bytes[i] = uncompressed.charCodeAt(i)
    const result = await d.decodeAudioData(bytes.buffer)
    if (result.duration < 84 || result.numberOfChannels !== 2) return false
    backing = result
    return true
  } catch {
    return false
  }
})()
import { sample } from './bank.js'
import { strings } from './band.js'
const { sin, cos, exp, tanh, min, max, PI, abs, pow } = Math
const tau = PI * 2,
  sr = 22050
let seed = 4488314
const dice = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 2147483648 - 1
const fade = (v) => min(1, max(0, v))
function instruments(ac) {
  seed = 4488314
  const bank = {}
  function make(name, dur, sample, cut = 7400, roll = 38) {
    const b = ac.createBuffer(1, Math.round(sr * dur), sr)
    const data = b.getChannelData(0)
    const top = 1 - exp((-tau * cut) / sr),
      bot = 1 - exp((-tau * roll) / sr)
    let lp = 0,
      dark = 0,
      dc = 0,
      last = 0,
      peak = 0.001
    for (let i = 0; i < data.length; i++) {
      const t = i / sr
      const n = dice()
      const signal = sample(t, n, n - last)
      last = n
      lp += top * (signal - lp)
      dark += top * (lp - dark)
      dc += (dark - dc) * bot
      data[i] = (dark - dc) * fade(t * 1200) * fade((dur - t) * 36)
      peak = max(peak, abs(data[i]))
    }
    for (let i = 0; i < data.length; i++) data[i] /= peak
    bank[name] = b
  }
  // Detuned hides ring as a set of inharmonic modes under the beater click.
  function hide(name, hz, dur, scale) {
    let felt = 0
    make(
      name,
      dur,
      (t, n) => {
        felt += 0.37 * (n - felt)
        const p = tau * (hz * t + 1.48 * (1 - exp(-33 * t)) + 0.517 * (1 - exp(-289 * t)))
        let f = sin(p) * exp((-5 * t) / dur) + 0.46 * sin(p * 1.526 + 0.15) * exp((-6 * t) / dur)
        f += 0.274 * sin(2.136 * p) * exp((-9 * t) / dur) + 0.187 * sin(2.379 * p) * exp((-11 * t) / dur)
        f += scale * (felt * 1.47 * exp(-t * 13) + 0.57 * n * exp(-t * 130))
        return tanh(f * 1.47) + 0.119 * n * exp(-t * 13)
      },
      4100,
      32,
    )
  }
  hide('floor', 62, 1.246, 0.842)
  hide('skin', 106, 0.758, 1.188)
  make(
    'kick',
    0.611,
    (t, n) =>
      tanh(
        1.72 *
          sin(tau * (47 * t + 1.796 * (1 - exp(-62 * t)) + 0.473 * (1 - exp(-147 * t)))) *
          exp(-8.34 * t),
      ) +
      0.84 * n * exp(-141 * t),
    3200,
    29,
  )
  let body = 0
  make(
    'rack',
    0.527,
    (t, n, d) => {
      const p = tau * (174 * t + 0.816 * (1 - exp(-40 * t)))
      body += (n - body) * 0.42
      const buzz = (0.56 * body + d * 0.31 + 0.46 * n) * exp(-11.3 * t)
      return (
        tanh(0.889 * (sin(p) + 0.51 * sin(p * 1.69)) * exp(-26 * t) + buzz * 2.31) +
        0.373 * body * exp(-t * 8)
      )
    },
    7200,
    141,
  )
  make(
    'chain',
    0.39,
    (t, n, d) =>
      (0.59 * d + 0.177 * sin(tau * 2558 * t) + 0.17 * sin(tau * 4197 * t) + 0.096 * sin(tau * 1829 * t)) *
        exp(-17.7 * t) +
      0.43 * n * exp(-81 * t),
    8150,
    3147,
  )
  make(
    'crash',
    1.87,
    (t, n, d) =>
      (d * 0.43 +
        n * 0.6 +
        0.127 * sin(tau * 2354 * t + 2 * sin(tau * 907 * t)) +
        0.13 * sin(tau * 3588 * t + 3 * sin(tau * 527 * t))) *
      (0.27 * exp(-12 * t) + 0.67 * exp(-2.47 * t)),
    6860,
    2052,
  )
  make(
    'rail',
    1.261,
    (t, n) => {
      let u = 0.74 * n * exp(-46 * t)
      for (let j = 0; j < 6; j++)
        u +=
          sin(tau * t * [475, 911, 1627, 2484, 3243, 3792][j] + 0.317 * j) *
          exp(-(4.85 + j * 0.56) * t) *
          (0.18 + 0.081 * (j % 2))
      return tanh(u)
    },
    6800,
    638,
  )
  make(
    'sub',
    0.721,
    (t) => {
      const a = tau * 36.708 * t
      return tanh(1.95 * sin(a) + 0.64 * sin(a * 2.001) + 0.471 * sin(a * 3.003)) * exp(-4.54 * t)
    },
    410,
    26,
  )
  make(
    'brass',
    1.912,
    (t, n) => {
      const p = tau * 73.416 * (t - 0.006 * (1 - exp(-24 * t))) + 0.083 * sin(tau * 4 * t)
      const bite = 0.392 + 0.371 * exp(-3.1 * t)
      let f = 0
      for (let j = 1; j < 13; j++) {
        f +=
          ((sin(j * p) + 0.689 * sin(j * (p * 1.009 + 0.624)) + 0.581 * sin(j * (2.001 * p - 0.02))) *
            pow(bite, j * 0.47)) /
          Math.sqrt(j)
      }
      return (
        (tanh(0.61 * f) + n * 0.036) *
        fade(t * 11.3) *
        fade((1.795 - t) * 1.95) *
        (0.61 + 0.371 * exp(-1.89 * t))
      )
    },
    1832,
    59,
  )
  make(
    'bow',
    0.381,
    (t, n) => {
      const p = tau * 293.66 * t
      let voice = 0
      for (let j = 1; j < 9; j++)
        voice += (sin(j * p) + 0.808 * sin(j * p * 0.987 + 0.54) + 0.77 * sin(j * p * 1.012 + 2)) / j
      return (voice + n * 0.31) * fade(73 * t) * exp(-9.12 * t)
    },
    3800,
    164,
  )
  return bank
}
export function score(ac, out) {
  const samples = instruments(ac)
  const send = ac.createGain()
  const buses = []
  for (let i = 0; i < 5; i++) {
    const pan = ac.createStereoPanner?.() || ac.createGain()
    if (pan.pan) pan.pan.value = (i - 2) * 0.354
    pan.connect(send)
    buses.push(pan)
  }
  // Parallel early reflections, different arrival on each wall.
  for (let i = 0; i < 2; i++) {
    const delay = ac.createDelay(1),
      gain = ac.createGain(),
      pan = ac.createStereoPanner?.() || ac.createGain()
    if (pan.pan) pan.pan.value = i ? 0.87 : -0.87
    delay.delayTime.value = i ? 0.103 : 0.073
    gain.gain.value = 0.147
    const roll = ac.createBiquadFilter()
    roll.type = 'highpass'
    roll.frequency.value = 293
    send.connect(roll).connect(delay).connect(gain).connect(pan).connect(out)
    gain.connect(delay)
  }
  send.gain.value = 0.856
  send.connect(out)
  let step = 0,
    next = 0,
    last = -1,
    active = new Set()
  const tick = 60 / 160 / 4
  function hit(name, at, v, side = 2, pitch = 1, length = 0, route = null) {
    const src = ac.createBufferSource(),
      g = ac.createGain()
    src.buffer = samples[name] || sample(ac, name)
    src.playbackRate.value = pitch
    const time = max(ac.currentTime, at)
    g.gain.setValueAtTime(v, time)
    if (length) {
      g.gain.setValueAtTime(v, time + length)
      g.gain.linearRampToValueAtTime(0, time + length + 0.043)
    }
    src.connect(g).connect(route || buses[side])
    src.onended = () => active.delete(src)
    active.add(src)
    src.start(time)
    if (length) src.stop(time + length + 0.046)
    return { src, g }
  }
  const band = strings(ac, send, tick, hit)
  const note = (n) => pow(2, n / 12)
  const roots = [
    0, 0, 1, 0, 0, -2, 1, 0, 0, 3, 0, 1, 5, 3, 1, 0, 0, 0, -2, 1, 0, 3, 1, -2, 0, 1, 5, 3, 0, 0, 1, 0,
  ]
  // Four interlocking phrases. Spaces are deliberate, especially the bar before
  // the downbeat on the final section.
  function beat(i, at, heat) {
    const q = i % 16,
      bar = Math.floor(i / 16),
      part = bar % 32,
      b = bar % 4
    const root = roots[part],
      rise = heat >= 3 ? 1 : 0,
      peak = heat >= 4
    const gap = part === 15 || part === 31
    const breakbeat = part === 16 || part === 17
    const heavy = [0, 6, 10, 12].includes(q)
    const lift = bar % 8 === 7
    const t = at + (q % 2 ? 0.006 : 0) + 0.0028 * dice()
    if (q === 0 && bar % 4 === 0) hit('crash', at, 0.174, bar % 8 ? 3 : 1, 0.86)
    if (q === 0 && [0, 2, 5, 8, 11, 12, 16, 20, 23, 24, 27, 29].includes(part)) {
      hit('brass', at, 0.262, 1, note(root) * 0.998, part % 4 ? 6 * tick : 14 * tick)
      hit('brass', at + 0.032, 0.182, 3, note(root + 7), part % 4 ? 5 * tick : 13 * tick)
    }
    if (gap && q >= 12) {
      if (q === 12) hit('rail', t, 0.172, 1, 0.647)
      return
    }
    band(bar, q, root, t, heat)
    const pattern = b === 3 ? [0, 3, 5, 8, 10, 13, 14] : b === 1 ? [0, 2, 6, 8, 11, 14] : [0, 3, 6, 10, 12]
    if (pattern.includes(q)) {
      const big = q === 0 || q === 6 || q === 10
      hit('floor', t, big ? 0.633 : 0.333, 2, 0.94 + 0.019 * dice() + (q === 3 ? 0.17 : 0))
      if (big || q === 12) hit('kick', at, 0.498, 2, 1 + 0.021 * dice())
      hit('skin', t + 0.009, big ? 0.308 : 0.223, q % 4 === 0 ? 1 : 3, 0.973 + 0.049 * dice())
      if (heavy) hit('sub', t, 0.143, 2, note(root))
    }
    if (q === 8 || (!breakbeat && q === 4 && heat >= 2)) {
      hit('rack', t, 0.448)
      hit('skin', t + 0.011, 0.267, 1, 0.817)
      if (q === 8) hit('rail', t + 0.017, 0.103, 3, 0.724 + 0.062 * dice())
    }
    if ((lift && q >= 8 && q % 2 === 1) || (q === 15 && b === 1) || (rise && [5, 11].includes(q))) {
      hit('skin', t, 0.194 + 0.049 * dice(), q % 4 === 1 ? 0 : 4, [1.29, 1.14, 0.88, 0.783][(q >> 1) % 4])
    }
    if (!breakbeat && (q % 2 === 0 || (peak && q % 4 === 3)))
      hit('chain', t, (q % 4 === 0 ? 0.063 : 0.092) + 0.015 * dice(), q % 4 === 0 ? 1 : 3, 1 + 0.1 * dice())
    if (breakbeat && q !== 0) return
    const riff = [
      [0, 3, 6, 7, 10, 12, 14],
      [0, 2, 3, 6, 8, 11, 14],
      [0, 3, 6, 10, 12, 13],
      [0, 3, 5, 8, 10, 11, 14, 15],
    ][b]
    if (riff.includes(q) && (bar >= 2 || q === 0 || q === 6 || q === 12)) {
      const bend = root + (b === 3 && q >= 10 ? (q === 14 ? 3 : 1) : q === 14 && b === 0 ? -2 : 0)
      const long =
        (q === 0 && part % 4 === 0) || (q === 10 && b === 2) || (q === 8 && b === 1) || (bar === 0 && q === 6)
      const name = long ? 'open' : 'chug'
      const gain = (long ? 0.247 : 0.311) * (peak ? 1.067 : 1)
      hit(name + '0', t, gain, 0, note(bend), long ? 3.58 * tick : 0)
      hit(name + '1', t + 0.009, gain, 4, note(bend), long ? 3.43 * tick : 0)
    }
    if ((rise || bar >= 2) && q % 2 === 0 && part % 8 >= 2) {
      const lead = [
        [0, 7, 12, 10, 7, 0, 3, 7],
        [0, 7, 12, 15, 12, 10, 7, 3],
        [0, 7, 13, 12, 7, 1, 7, 10],
        [12, 10, 7, 5, 3, 1, 0, -2],
      ][b][q >> 1]
      hit('bow', t, q % 4 ? 0.053 : 0.072, q % 4 ? 3 : 1, note(lead - 12 + (peak ? 12 : 0)))
    }
  }
  let playing = false,
    base = 0
  const amp = ac.createGain(),
    hi = ac.createBiquadFilter()
  hi.type = 'lowpass'
  hi.frequency.value = 15300
  hi.connect(amp).connect(out)
  // Additional convoy percussion is played independently of the band.
  function drums(i, t, pressure, boost) {
    const q = i % 16,
      b = Math.floor(i / 16) % 8
    const level = 0.48 + 0.086 * pressure + 0.17 * boost
    if (q === 0 || q === 6 || q === 10 || q === 12) {
      hit('floor', t, (q === 0 ? 0.447 : 0.256) * level, 2, 0.93 + dice() * 0.026)
      if (q === 0 || q === 10) hit('kick', t, 0.315 * level)
    }
    if (q === 4 || q === 12) {
      hit('skin', t + 0.012, 0.238 * level, b % 2 ? 1 : 3, 0.886)
      hit('rail', t + 0.018, 0.063 * level, 3, 0.732)
    }
    if (q % 2 === 0 || (pressure >= 4 && b % 2))
      hit('chain', t, 0.057 * level, (q >> 1) % 2 ? 1 : 3, 0.913 + dice() * 0.129)
    if (b === 7 && q >= 10) hit('rack', t, 0.19 * level, (q + 1) % 4, 0.69 + q * 0.025)
    if (q === 0 && b === 0) hit('crash', t, 0.125, 3, 0.965)
  }
  return (elapsed, heat, stall, quiet, boost = 0) => {
    const now = ac.currentTime
    if (last < 0 || elapsed < last - 0.1) {
      for (const v of active) v.stop(now)
      active.clear()
      playing = false
      base = next = now + 0.021
      step = 0
    }
    if (backing && !playing) {
      const src = ac.createBufferSource()
      src.buffer = backing
      src.loop = true
      // Raw CBR MP3 has a single 1105-sample encoder delay.
      const pad = min(0.03453125, max(0, backing.duration - 84))
      src.loopStart = pad
      src.loopEnd = pad + 84
      src.connect(hi)
      src.start(max(now, base), pad + (max(0, now - base) % 84))
      active.add(src)
      playing = true
    }
    last = elapsed
    if (next < now - 0.09) next = now + 0.007
    const level = (quiet ? 0.649 : 1) * (0.846 + 0.027 * heat) * (1 - 0.63 * fade(stall))
    if (playing) {
      amp.gain.setTargetAtTime((1.19 + 0.035 * heat + 0.087 * boost) * (1 - 0.57 * fade(stall)), now, 0.102)
      hi.frequency.setTargetAtTime(14400 - 11600 * fade(stall), now, 0.096)
    }
    send.gain.setTargetAtTime(level, now, 0.13)
    while (next < now + 0.139) {
      if (playing) drums(step++, next, heat, boost)
      else beat(step++, next, heat)
      next += tick
    }
  }
}

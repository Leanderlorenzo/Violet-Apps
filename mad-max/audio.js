import { hitCues } from './hit-cues.js'
import { soundBank } from './reports.js'
import { score } from './score.js'
export { musicReady } from './score.js'
import { sounds } from './foley.js'
import { clamp, sin, max, min, abs } from './core.js'
let ac,
  music,
  out,
  motor,
  playReport,
  musicLevel,
  confirmations,
  silenceTimer,
  buffer,
  sfx,
  stopped = false
export function audioInfo() {
  return sfx?.debug
}
export function audioStart(hero) {
  clearTimeout(silenceTimer)
  stopped = false
  if (!ac) {
    if (!window.AudioContext) return
    ac = new AudioContext()
    const compressor = ac.createDynamicsCompressor()
    compressor.threshold.value = -11.4
    compressor.knee.value = 13
    compressor.ratio.value = 3.7
    compressor.attack.value = 0.007
    compressor.release.value = 0.114
    const guard = ac.createWaveShaper()
    // Soft knee just above the compressor's normal working range.
    guard.curve = Float32Array.from({ length: 4097 }, (_, i) => {
      let x = i / 2048 - 1
      return abs(x) < 0.63 ? x : Math.sign(x) * (0.63 + 0.24 * Math.tanh((abs(x) - 0.63) / 0.24))
    })
    compressor.connect(guard).connect(ac.destination)
    out = ac.createGain()
    out.gain.value = 0.394
    out.connect(compressor)
    motor = ac.createGain()
    motor.connect(out)
    const musicBus = ac.createGain()
    musicLevel = ac.createGain()
    confirmations = hitCues(ac)
    musicLevel.gain.value = 0.956
    musicBus.connect(musicLevel).connect(motor)
    sfx = sounds(ac, motor, musicBus)
    playReport = soundBank(ac, stereo)
    buffer = ac.createBuffer(1, ac.sampleRate * 2, ac.sampleRate)
    const a = buffer.getChannelData(0)
    for (let i = 0; i < a.length; i++) a[i] = Math.random() * 2 - 1
    music = score(ac, musicBus)
  } else if (ac.state !== 'running') ac.resume()
  motor.gain.setTargetAtTime(1, ac.currentTime, 0.029)
  if (hero) sfx.start(hero)
  out.gain.setTargetAtTime(0.394, ac.currentTime, 0.058)
}
export function audioUpdate(pack, elapsed, steer, stall, pressure, weather, boost) {
  if (!ac || stopped) return
  music(elapsed, pressure, stall, false, boost)
  sfx.update(pack, elapsed, steer, stall, weather)
}
export function horn(c, side, range, urgent) {
  sfx?.horn(c, side, range, urgent)
}
export function contactSound(a, b, x, z, approach, friction, side, depth) {
  if (!stopped) sfx?.contactSound(a, b, x, z, approach, friction, side, depth)
}
export function tyreSound(side, heavy) {
  if (!stopped) sfx?.blowout(side, heavy)
}
export function bodyHit(side) {
  sfx?.bounce(side)
}
export function wreckSound(c, side) {
  sfx?.blast(c, side)
}
export function audioStop() {
  if (!ac) return
  out.gain.setTargetAtTime(0, ac.currentTime, 0.058)
  stopped = true
  clearTimeout(silenceTimer)
  silenceTimer = setTimeout(() => {
    if (ac.state === 'running') ac.suspend().catch(() => {})
  }, 360)
}
function generator(shape, freq, level, filter = 'lowpass', hz = 390, q = 0.72, bus = out) {
  let osc = shape === 'noise' ? ac.createBufferSource() : ac.createOscillator(),
    gain = ac.createGain(),
    eq = ac.createBiquadFilter()
  if (shape === 'noise') {
    osc.buffer = buffer
    osc.loop = true
  } else {
    osc.type = shape
    osc.frequency.setValueAtTime(freq, ac.currentTime)
  }
  eq.type = filter
  eq.frequency.setValueAtTime(hz, ac.currentTime)
  eq.Q.value = q
  gain.gain.setValueAtTime(level, ac.currentTime)
  osc.connect(eq)
  eq.connect(gain)
  gain.connect(bus)
  osc.start()
  return { osc, gain: gain.gain, f: osc.frequency, cut: eq.frequency }
}
function stereo(pan) {
  if (!ac.createStereoPanner) return out
  const node = ac.createStereoPanner()
  node.pan.value = clamp(pan, -0.9, 0.9)
  node.connect(out)
  return node
}
export function backfire(beat) {
  if (!ac) return
  for (let i = 0; i < 2; i++) {
    const now = ac.currentTime + i * 0.062
    const to = stereo(i ? 0.58 : -0.58)
    const pop = generator('noise', 0, 0.0001, 'lowpass', 2181, 1, to)
    pop.gain.exponentialRampToValueAtTime(0.396, now + 0.004)
    pop.gain.exponentialRampToValueAtTime(0.0001, now + 0.151)
    pop.cut.exponentialRampToValueAtTime(183, now + 0.102)
    pop.osc.stop(now + 0.172)
    const bark = generator('triangle', 144 + 16 * sin(beat * 3.1), 0.0001, 'lowpass', 580, 0.91, to)
    bark.f.exponentialRampToValueAtTime(43, now + 0.103)
    bark.gain.exponentialRampToValueAtTime(0.369, now + 0.007)
    bark.gain.exponentialRampToValueAtTime(0.0001, now + 0.198)
    bark.osc.stop(now + 0.2)
  }
}
export function volley(pan, alternate, cycle, opening) {
  sfx?.volley(pan, alternate, cycle, opening)
  if (ac && (opening || alternate)) {
    const now = ac.currentTime
    const whomp = generator('sine', alternate ? 139 : 183, 0.0001, 'lowpass', 432, 0.72, stereo(pan * 0.34))
    whomp.f.exponentialRampToValueAtTime(alternate ? 41 : 63, now + 0.063)
    whomp.gain.linearRampToValueAtTime(alternate ? 0.48 : 0.326, now + 0.004)
    whomp.gain.exponentialRampToValueAtTime(0.0001, now + (alternate ? 0.24 : 0.153))
    whomp.osc.stop(now + 0.25)
  }
  if (ac && alternate) {
    const now = ac.currentTime
    const rush = generator('noise', 0, 0.01, 'bandpass', 1541, 0.94, stereo(pan * 0.37))
    rush.gain.linearRampToValueAtTime(0.611, now + 0.064)
    rush.cut.exponentialRampToValueAtTime(213, now + 0.209)
    rush.gain.exponentialRampToValueAtTime(0.001, now + 0.288)
    rush.osc.stop(now + 0.29)
  }
  if (playReport)
    playReport(
      alternate ? 3 : cycle % 3 === 1 ? 2 : 0,
      0.035 + pan * 0.51,
      0,
      alternate ? 0.827 : cycle % 3 === 1 ? 0.924 : 1.024,
      alternate ? 0.93 : cycle % 3 === 1 ? 0.81 : 0.905,
    )
}
export function movement(cue) {
  if (playReport) playReport(4 + cue, 0.21, 0)
}
export function replySound(pan, c, distance) {
  sfx?.answer(c, pan, distance)
  const heavy = c.mass > 1.6
  if (playReport)
    playReport(
      c.jet ? 3 : heavy ? 1 : c.bike ? 0 : 1,
      pan,
      distance,
      c.jet ? 1.24 : heavy ? 0.723 : c.bike ? 1.29 : 1.064,
      0.851,
    )
}
// Keep the physical metal impact panned toward the target. The shorter
// feedback stays closer to centre, even on one small phone speaker.
export function ping(n, pan, final, rider = false) {
  if (!ac || stopped) return
  sfx.hit(pan, final)
  const t = ac.currentTime
  const hit = ac.createBufferSource()
  const sounds = final ? (rider ? confirmations.rider : confirmations.wreck) : confirmations.hit
  hit.buffer = sounds[n % sounds.length]
  hit.playbackRate.value = 1 + (final ? 0.016 : 0.032) * sin(4.12 * n)
  const volume = ac.createGain()
  volume.gain.value = final ? (rider ? 0.85 : 1.01) : 0.635 + 0.025 * sin(n * 2.61)
  hit.connect(volume).connect(stereo(pan * (final ? 0.31 : 0.46)))
  hit.start(t)
  if (!final) return
  const level = musicLevel.gain
  level.cancelScheduledValues(t)
  level.setTargetAtTime(rider ? 0.765 : 0.61, t, 0.008)
  level.setTargetAtTime(0.956, t + 0.1, 0.06)
}

// A brief swell as the flame catches, then a softer, ragged tail.
export function burnSound(pan, distance) {
  if (!ac || distance > 28) return
  const bus = stereo(pan),
    now = ac.currentTime
  const level = 0.61 * clamp(1 - distance / 31)
  const air = generator('noise', 0, 0.0001, 'lowpass', 185, 0.81, bus)
  air.gain.exponentialRampToValueAtTime(level, now + 0.094)
  air.gain.linearRampToValueAtTime(level * 0.6, now + 0.235)
  air.gain.exponentialRampToValueAtTime(0.0001, now + 0.87)
  air.cut.exponentialRampToValueAtTime(765, now + 0.13)
  air.cut.exponentialRampToValueAtTime(116, now + 0.67)
  air.osc.stop(now + 0.89)
  const grit = generator('noise', 0, 0.0001, 'bandpass', 2830, 1.9, bus)
  for (const delay of [0.156, 0.307, 0.356, 0.501, 0.692]) {
    grit.gain.setValueAtTime(0.0001, now + delay)
    grit.gain.exponentialRampToValueAtTime(level * 0.211 * (1 - delay), now + delay + 0.004)
    grit.gain.exponentialRampToValueAtTime(0.0001, now + delay + 0.037)
  }
  grit.osc.stop(now + 0.75)
}
// A pair of short radio tones marks each change of pursuit level.
export function upgrade(level) {
  if (!ac) return
  for (let i = 0; i < 2; i++) {
    const time = ac.currentTime + i * 0.105
    const voice = generator('triangle', 485 + level * 56 + i * 249, 0.0001, 'lowpass', 1850)
    voice.gain.setValueAtTime(0.0001, time)
    voice.gain.linearRampToValueAtTime(0.097, time + 0.01)
    voice.gain.exponentialRampToValueAtTime(0.0001, time + 0.178)
    voice.osc.stop(time + 0.18)
  }
}
export function thunder(pan, scale) {
  if (!ac) return
  const bus = stereo(pan * 0.7),
    now = ac.currentTime
  for (const [type, f, peak, vol, life] of [
    ['sine', 123, 250, 0.71, 0.57],
    ['noise', 0, 3600, 0.58, 0.21],
    ['noise', 0, 348, 0.89, 0.89],
    ['triangle', 55, 108, 0.32, 1.04],
  ]) {
    const v = generator(type, f, 0.001, 'lowpass', peak, 0.84, bus)
    if (v.f) v.f.exponentialRampToValueAtTime(29, now + life * 0.55)
    v.cut.exponentialRampToValueAtTime(90, now + life)
    v.gain.linearRampToValueAtTime(vol * scale * 0.87, now + 0.009)
    v.gain.exponentialRampToValueAtTime(0.0001, now + life)
    v.osc.stop(now + life + 0.02)
  }
}

export function collapse() {
  if (!ac) return
  const at = ac.currentTime
  motor.gain.setTargetAtTime(0, at, 0.102)
  thunder(0, 1.15)
  for (const [side, delay, hz, length, peak] of [
    [-0.64, 0.16, 681, 1.64, 0.91],
    [0.61, 0.27, 1240, 1.46, 0.83],
    [0, 0.44, 205, 2.49, 1.29],
    [-0.3, 0.69, 2084, 2.1, 0.21],
  ]) {
    const voice = generator('noise', 0, 0.00001, 'lowpass', hz, 0.83, stereo(side))
    const t = at + delay
    voice.gain.setValueAtTime(0.00001, t)
    voice.gain.linearRampToValueAtTime(peak, t + 0.089)
    voice.gain.exponentialRampToValueAtTime(0.00001, t + length)
    voice.cut.setValueAtTime(hz, t)
    voice.cut.exponentialRampToValueAtTime(53, t + length)
    voice.osc.stop(t + length + 0.02)
  }
}

export function chromeHiss(side) {
  if (!ac || stopped) return
  const at = ac.currentTime
  const v = generator('noise', 0, 0.0001, 'bandpass', 5330, 1.75, stereo(0.61 * side))
  v.cut.exponentialRampToValueAtTime(2700, at + 0.251)
  v.gain.linearRampToValueAtTime(0.174, at + 0.026)
  v.gain.linearRampToValueAtTime(0.123, at + 0.18)
  v.gain.exponentialRampToValueAtTime(0.0001, at + 0.305)
  v.osc.stop(at + 0.32)
}

// A short rising wind and a falling cloth snap cross the stereo field.
export function rush(side) {
  if (!ac || stopped) return
  const now = ac.currentTime
  const bus = stereo(-side * 0.39)
  bus.pan?.linearRampToValueAtTime(side * 0.55, now + 0.94)
  for (const [start, top, vol, q] of [
    [132, 940, 0.49, 1.6],
    [580, 4600, 0.198, 2.2],
  ]) {
    const v = generator('noise', 0, 0.0001, 'bandpass', start, q, bus)
    v.cut.exponentialRampToValueAtTime(top, now + 0.28)
    v.cut.exponentialRampToValueAtTime(start * 1.4, now + 0.6)
    v.cut.exponentialRampToValueAtTime(top * 0.85, now + 0.94)
    v.gain.linearRampToValueAtTime(vol, now + 0.11)
    v.gain.exponentialRampToValueAtTime(vol * 0.14, now + 0.51)
    v.gain.linearRampToValueAtTime(vol, now + 0.927)
    v.gain.exponentialRampToValueAtTime(0.0001, now + 1.1)
    v.osc.stop(now + 1.12)
  }
}

// Two notes when the convoy falls behind.
export function signal() {
  if (!ac || stopped) return
  const now = ac.currentTime
  const notes = [293.66, 440]
  for (let i = 0; i < notes.length; i++) {
    const at = now + 0.114 * i
    const voice = generator(
      'triangle',
      notes[i],
      0.00001,
      'lowpass',
      1200,
      0.58,
      stereo((i % 2 ? 1 : -1) * 0.22),
    )
    const end = at + 0.81
    voice.gain.setValueAtTime(0.00001, at)
    voice.gain.linearRampToValueAtTime(0.099, at + 0.031)
    voice.gain.exponentialRampToValueAtTime(0.0001, end)
    voice.osc.stop(end + 0.01)
  }
}

// A short ignition thump with a rising induction hiss under the exhaust.
export function ignite(pan) {
  if (!ac || stopped) return
  const t = ac.currentTime
  const thump = generator('sine', 186, 0.0001, 'lowpass', 460, 0.75)
  thump.f.exponentialRampToValueAtTime(48, t + 0.144)
  thump.gain.exponentialRampToValueAtTime(0.59, t + 0.012)
  thump.gain.exponentialRampToValueAtTime(0.0001, t + 0.43)
  thump.osc.stop(t + 0.45)
  const rush = generator('noise', 1, 0.0001, 'bandpass', 460, 0.85, stereo(pan * 0.54))
  rush.gain.exponentialRampToValueAtTime(0.34, t + 0.05)
  rush.cut.exponentialRampToValueAtTime(2650, t + 0.29)
  rush.cut.exponentialRampToValueAtTime(940, t + 0.8)
  rush.gain.exponentialRampToValueAtTime(0.06, t + 0.68)
  rush.gain.exponentialRampToValueAtTime(0.0001, t + 1.18)
  rush.osc.stop(t + 1.2)
}

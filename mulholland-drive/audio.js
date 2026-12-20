import { soundBank } from './reports.js'
import { station, confirmation } from './radio.js'
let playReport, duck, stamp
import { clamp, TAU, min, max, sin, abs } from './core.js'
let silenceTimer, ac, out, bass, drive, buzz, road, rub, siren, band, buffer, brake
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
export function audioStart() {
  clearTimeout(silenceTimer)
  if (ac) {
    out.gain.setTargetAtTime(0.53, ac.currentTime, 0.04)
    ac.resume()
    return
  }
  if (!window.AudioContext) return
  ac = new AudioContext()
  let limiter = ac.createDynamicsCompressor()
  limiter.threshold.value = -12
  limiter.ratio.value = 5
  limiter.connect(ac.destination)
  out = ac.createGain()
  out.gain.value = 0.58
  out.connect(limiter)
  if (CROSSFIRE) {
    playReport = soundBank(ac, stereo)
    stamp = confirmation(ac)
    duck = station(ac, out)
  }
  buffer = ac.createBuffer(1, ac.sampleRate * 2, ac.sampleRate)
  let a = buffer.getChannelData(0)
  for (let i = 0; i < a.length; i++) a[i] = Math.random() * 2 - 1
  bass = generator('triangle', 60, 0.12)
  drive = generator('sawtooth', 77, 0.018, 'lowpass', 300)
  buzz = generator('square', 150, 0.013, 'bandpass', 225, 1.7)
  road = generator('noise', 0, 0.024, 'lowpass', 560)
  rub = generator('noise', 0, 0, 'bandpass', 1040, 2.7)
  brake = generator('triangle', 810, 0, 'bandpass', 896, 1.52)
  siren = generator('sine', 723, 0, 'lowpass', 1200)
  band = generator('triangle', 895, 0, 'lowpass', 1160)
}
export function audioStop() {
  if (!ac) return
  out.gain.setTargetAtTime(0, ac.currentTime, 0.058)
  clearTimeout(silenceTimer)
  silenceTimer = setTimeout(() => {
    if (ac.state === 'running') ac.suspend().catch(() => {})
  }, 360)
}
export function audioUpdate(t, speed, d, s, dist, stall = 0) {
  if (!ac) return
  let time = ac.currentTime,
    slide = abs(d),
    r = speed / 21,
    rev =
      (speed < 8 ? speed * 9 : speed < 15 ? 8 + speed * 4.47 : 10 + speed * 3.04) +
      34 +
      sin(t * 46) * 0.7 +
      abs(s) * 21
  function tune(p, v, k = 0.038) {
    p.setTargetAtTime(v, time, k)
  }
  tune(out.gain, 0.53, 0.17)
  const strain = clamp((stall - 0.12) * 1.28)
  const pulse = sin(t * 27 + sin(t * 9.6))
  rev += strain * (14 + pulse * 12)
  const firing = 1 - strain * clamp(0.46 - pulse * 0.68)
  tune(bass.f, rev * 0.77)
  tune(drive.f, rev * 1.536)
  tune(buzz.f, rev * 3.092)
  tune(drive.gain, (0.072 + 0.043 * (1 - slide)) * firing, 0.019)
  tune(bass.gain, (0.161 + 0.044 * r) * firing, 0.024)
  tune(drive.cut, 180 + 425 * r)
  tune(buzz.gain, (0.031 + 0.013 * slide) * firing)
  tune(road.gain, 0.051 + r * 0.093)
  tune(road.cut, 362 + 920 * r)
  tune(rub.gain, 0.412 * slide * r)
  tune(rub.cut, 819 + slide * 416 + sin(t * 12) * 86)
  tune(brake.gain, 0.032 * slide * r)
  tune(brake.f, 705 + 177 * slide + 58 * sin(t * 14.2))
  let k = clamp(1 - dist / 37) * (0.87 + 0.134 * sin(t * 2.386))
  tune(siren.gain, k * k * 0.044, 0.14)
  tune(band.gain, k * k * 0.021, 0.22)
  tune(siren.f, 885 + 277 * sin(t * 4.1) + 33 * sin(t * 2.1))
  tune(band.f, 938 + 221 * sin(t * 7.7 + 1.3))
}
export function impact(f, metal = false) {
  if (!ac) return
  let now = ac.currentTime
  for (let [wave, d, hz, vol] of [
    ['noise', 0.28, metal ? 2204 : 873, 0.76],
    ['sine', 0.207, 120, 0.46],
    ['noise', 0.54, 204, 0.61],
  ]) {
    let v = generator(wave, 106, vol * f, 'lowpass', hz)
    if (v.f) v.f.exponentialRampToValueAtTime(35, now + d)
    v.gain.exponentialRampToValueAtTime(0.0001, now + d)
    v.osc.stop(now + d + 0.01)
  }
}
// The police yelp starts with the wind-up, before the cruiser accelerates.
export function chargeSound() {
  if (!ac) return
  let now = ac.currentTime
  let voice = generator('triangle', 613, 0.0001, 'lowpass', 1950)
  for (let offset of [0, 0.19]) {
    let t = now + offset
    voice.f.setValueAtTime(655, t)
    voice.f.exponentialRampToValueAtTime(1215, t + 0.075)
    voice.f.exponentialRampToValueAtTime(799, t + 0.158)
    voice.gain.setValueAtTime(0.0001, t)
    voice.gain.exponentialRampToValueAtTime(0.092, t + 0.021)
    voice.gain.exponentialRampToValueAtTime(0.0001, t + 0.163)
  }
  voice.osc.stop(now + 0.39)
}

export function bodyHit(strength, side) {
  if (!ac) return
  const now = ac.currentTime
  const knock = generator('triangle', 117, 0.49 * strength, 'lowpass', 330)
  knock.f.exponentialRampToValueAtTime(44, now + 0.105)
  knock.gain.exponentialRampToValueAtTime(0.0001, now + 0.183)
  knock.osc.stop(now + 0.19)
  const scrape = generator('noise', 0, 0.0001, 'bandpass', 1320 + side * 1073, 1.46)
  const end = now + 0.105 + side * 0.251
  scrape.cut.exponentialRampToValueAtTime(575, end)
  scrape.gain.exponentialRampToValueAtTime(0.16 + 0.36 * strength, now + 0.029)
  scrape.gain.exponentialRampToValueAtTime(0.0001, end)
  scrape.osc.stop(end + 0.01)
}

// Horn voices share a muted attack and metallic overtones, with a different
// interval and length for each car. Pan is relative to the camera.
function stereo(pan) {
  if (!ac.createStereoPanner) return out
  const node = ac.createStereoPanner()
  node.pan.value = clamp(pan, -0.9, 0.9)
  node.connect(out)
  return node
}
export function horn(kind, pan, range, urgency, shift, twice) {
  if (!ac) return
  const now = ac.currentTime,
    bus = stereo(pan)
  const duration = 0.144 + 0.219 * urgency + (kind === 1 ? 0.065 : 0)
  const loudness = 0.193 * (0.45 + 0.55 * clamp(1 - range / 16))
  const notes = [
    [399, 497],
    [339, 422],
    [459, 548],
    [368, 459],
  ][kind]
  for (let i = 0; i < 2; i++) {
    const hz = notes[i] * (1 + shift)
    const v = generator('sawtooth', hz, 0.0001, 'lowpass', i ? 1470 : 1090, 1.2, bus)
    let end
    for (const [offset, length] of twice
      ? [
          [0, 0.12],
          [0.207, duration * 0.84],
        ]
      : [[0, duration]]) {
      const start = now + offset + i * 0.009
      end = start + length
      v.f.setValueAtTime(hz * 0.955, start)
      v.f.exponentialRampToValueAtTime(hz, start + 0.019)
      v.f.exponentialRampToValueAtTime(hz * (0.988 - shift * 1.6), end)
      v.gain.setValueAtTime(0.0001, start)
      v.gain.exponentialRampToValueAtTime(loudness * (i ? 0.77 : 1), start + 0.018)
      v.gain.linearRampToValueAtTime(loudness * (i ? 0.62 : 0.85), end - 0.016)
      v.gain.exponentialRampToValueAtTime(0.0001, end + 0.089)
    }
    v.osc.stop(end + 0.1)
  }
}

export function volley(pan, alternate) {
  if (playReport) playReport(alternate ? 3 : 0, 0.09 + pan * 0.24, 0)
}
export function movement(cue) {
  if (playReport) playReport(4 + cue, 0.21, 0)
}
export function replySound(pan, unit, distance) {
  if (playReport) playReport(unit === 1 ? 2 : 1, pan, distance)
}
export function ping(n, pan, final) {
  if (!ac) return
  const t = ac.currentTime
  if (final) {
    duck?.()
    const src = ac.createBufferSource(),
      level = ac.createGain()
    src.buffer = stamp
    src.playbackRate.value = 1 + 0.018 * sin(n * 1.77)
    level.gain.value = 0.92
    src.connect(level).connect(stereo(pan * 0.41))
    src.start()
    return
  }
  const p = stereo(pan)
  const tone = 1127 + 131 * sin(n * 4.2)
  for (const [shape, hz, amp, dur] of [
    ['noise', 0, 0.2, 0.092],
    ['sine', tone, 0.052, 0.109],
    ['triangle', tone * 1.69, 0.031, 0.07],
  ]) {
    const o = generator(shape, hz, amp, 'bandpass', hz || 3600, hz ? 0.95 : 1.43, p)
    if (o.f) o.f.exponentialRampToValueAtTime(hz * 0.87, t + dur)
    o.gain.exponentialRampToValueAtTime(0.0001, t + dur)
    o.osc.stop(t + dur + 0.013)
  }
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
let airMix
export function rotors(strength, side) {
  if (!ac) return
  const now = ac.currentTime
  if (!airMix) {
    if (strength <= 0) return
    const bus = stereo(0)
    const pulse = ac.createGain()
    pulse.gain.value = 0.57
    pulse.connect(bus)
    const beat = ac.createOscillator(),
      depth = ac.createGain()
    beat.type = 'triangle'
    beat.frequency.value = 12.52
    depth.gain.value = 0.457
    beat.connect(depth).connect(pulse.gain)
    beat.start()
    const beatBass = generator('sawtooth', 48, 0, 'lowpass', 146, 0.9, pulse)
    const wind = generator('noise', 0, 0, 'bandpass', 318, 1.6, pulse)
    const hum = generator('triangle', 284, 0, 'lowpass', 420, 0.71, bus)
    airMix = { bus, beat, beatBass, wind, hum }
  }
  const { bus, beat, beatBass, wind, hum } = airMix
  bus.pan?.setTargetAtTime(clamp(side, -0.8, 0.8), now, 0.13)
  beat.frequency.setTargetAtTime(11.85 + strength * 0.94, now, 0.18)
  beatBass.f.setTargetAtTime(46 + strength * 3.5, now, 0.12)
  beatBass.gain.setTargetAtTime(strength * 0.147, now, 0.078)
  wind.gain.setTargetAtTime(strength * 0.408, now, 0.095)
  hum.f.setTargetAtTime(254 + 23 * strength, now, 0.14)
  hum.gain.setTargetAtTime(strength * 0.017, now, 0.13)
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
    v.gain.linearRampToValueAtTime(vol * scale, now + 0.009)
    v.gain.exponentialRampToValueAtTime(0.0001, now + life)
    v.osc.stop(now + life + 0.02)
  }
}

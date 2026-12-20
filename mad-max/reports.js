// Game audio only. See NOTICES for the field recordings and Foley credits.
// Each voice has its own recorded material, envelope, pitch range and reflections.
// Audio is decoded in small chunks with no network request or codec dependency.
import cuts from './cuts.json'
const rate = 32000
const takes = 6
const cache = []
const curve = new Float32Array(256)
for (let i = 0; i < 256; i++) curve[i] = ((256 ** ((i & 127) / 127) - 1) / 255) * (i & 128 ? -1 : 1)

function cut(bank, index) {
  const list = cuts[bank]
  const n = index % list.length
  const group = (cache[bank] ||= [])
  if (!group[n]) {
    const data = atob(list[n])
    const pcm = new Float32Array(data.length)
    for (let i = 0; i < pcm.length; i++) pcm[i] = curve[data.charCodeAt(i)]
    group[n] = pcm
  }
  return group[n]
}

// Shape a recorded layer. The high pass removes wind and LF rumble. The
// return can be darker than the direct sound and approaches silence smoothly.
function layer(buf, source, time, speed, gain, body, decay, hp, lp) {
  const offset = Math.round(time * rate)
  const n = Math.min(buf.length - offset, Math.floor((source.length - 1) / speed))
  const k = Math.exp(-1 / (decay * rate))
  let air = 0,
    low = 0,
    envelope = 1
  for (let i = 0; i < n; i++) {
    const x = i * speed,
      j = x | 0
    const v = source[j] + (x - j) * (source[j + 1] - source[j])
    air += lp * (v - air)
    low += hp * (air - low)
    if (i > rate * body) envelope *= k
    buf[i + offset] += (air - low) * gain * envelope * Math.min(i / 8, 1, (n - i) / 300)
  }
}

export function imprint(kind, index) {
  let seed = 0x5f03ab ^ ((index + 1) * 72437) ^ (kind * 594443)
  function random() {
    seed ^= seed << 13
    seed ^= seed >>> 17
    seed ^= seed << 5
    return (seed >>> 0) / 4294967296
  }
  const buf = new Float32Array(Math.round(rate * [0.38, 0.53, 0.68, 0.76, 0.35, 0.31, 0.29][kind]))
  const pitch = 0.932 + random() * 0.144
  const metal = cut(4, 2)
  // Short, dry and forward. Let the last tail hang in the silence between runs.
  if (kind === 0) {
    layer(buf, cut(0, index), 0, 1.14 * pitch, 1.26, 0.006, 0.019, 0.022, 0.93)
    layer(buf, cut(2, index), 0.001 + random() * 0.002, 0.689 * pitch, 0.958, 0.01, 0.026, 0.021, 0.47)
    layer(buf, cut(2, index + 2), 0.042 + random() * 0.025, 0.85, 0.18, 0.02, 0.077, 0.036, 0.32)
    layer(buf, metal, 0.016 + random() * 0.017, 1.12 * pitch, 0.29, 0.04, 0.044, 0.18, 0.96)
  }
  // Passing patrols have a pinched, higher call and a detached, hollow slap.
  if (kind === 1) {
    layer(buf, cut(2, index), 0, 1.44 * pitch, 1.37, 0.014, 0.036, 0.052, 0.78)
    layer(buf, cut(0, index + 1), 0.073 + random() * 0.024, 1.14 * pitch, 0.36, 0.02, 0.077, 0.045, 0.41)
    layer(buf, cut(2, index + 3), 0.002, 0.86, 0.39, 0.017, 0.035, 0.015, 0.28)
  }
  // The interceptor is a thick double thud with a rattling, low tail.
  if (kind === 2) {
    layer(buf, cut(3, 0), 0, 0.887 * pitch, 1.24, 0.01, 0.039, 0.021, 0.43)
    layer(buf, cut(2, index), 0.018 + random() * 0.012, 0.74 * pitch, 0.89, 0.01, 0.046, 0.012, 0.51)
    layer(buf, cut(1, index), 0.119 + random() * 0.046, 0.89, 0.265, 0.036, 0.102, 0.021, 0.23)
  }
  // Slower passenger alternate. A weighty, open sound with a long street echo.
  if (kind === 3) {
    layer(buf, cut(1, index), 0, 0.886 * pitch, 1.35, 0.026, 0.069, 0.013, 0.97)
    layer(buf, cut(0, index + 2), 0.0004, 0.67 * pitch, 0.85, 0.011, 0.023, 0.011, 0.67)
    layer(buf, cut(2, index), 0.103 + random() * 0.017, 0.65, 0.44, 0.015, 0.123, 0.025, 0.35)
    layer(buf, cut(4, 1), 0.124 + random() * 0.022, 0.84 * pitch, 0.41, 0.06, 0.059, 0.064, 0.88)
  }

  if (kind < 4) {
    // Short pitched body under the recording so it still has weight in mono.
    const freq = [172, 246, 117, 99][kind] * pitch
    const level = [0.88, 0.41, 0.79, 0.96][kind]
    const fall = [0.024, 0.016, 0.034, 0.052][kind]
    let phase = 0,
      smooth = 0,
      slap = 0
    const snap = [0.64, 0.29, 0.48, 0.59][kind],
      shift = 0.024 + 0.012 * random()
    for (let i = 0; i < rate * 0.14; i++) {
      const t = i / rate
      phase += (2 * Math.PI * freq * (0.66 + 1.4 * Math.exp(-t * 213))) / rate
      // Bring the leading crack and the separate mechanical return
      // through on small speakers. Keep space between successive hits.
      const x = buf[i]
      smooth += (x - smooth) * 0.32
      const lead = (x - smooth) * Math.exp(-t * 94)
      const noise = random() * 2 - 1
      slap += (noise - slap) * 0.55
      const tail = Math.max(0, t - shift)
      const tick = (noise - slap) * Math.min(1, tail * 1600) * Math.exp(-tail * 154)
      const body = Math.sin(phase) + 0.38 * Math.sin(phase * 2.21) + 0.22 * Math.sin(phase * 3.07)
      buf[i] =
        x * (1 - 0.26 * Math.min(1, t * 16)) +
        snap * (lead * 2.1 + tick * 0.75) +
        level * body * Math.exp(-t / fall) * Math.min(1, i / 22)
    }
  } else {
    // The dips and returns use different cloth and metal accents, timed by
    // the passenger animation rather than setTimeout.
    let wind = 0,
      last = 0
    const speed = pitch * (0.81 + 0.06 * (index % 4))
    for (let i = 0; i < buf.length; i++) {
      wind += 0.15 * (random() * 2 - 1 - wind)
      last += 0.033 * (wind - last)
      buf[i] = (wind - last) * 0.5 * Math.sin((Math.PI * i) / buf.length) ** 3
    }
    if (kind === 4) {
      layer(buf, cut(4, 1), 0, speed, 0.95, 0.095, 0.064, 0.024, 0.87)
      layer(buf, metal, 0.11, 0.77 * speed, 0.44, 0.08, 0.055, 0.014, 0.98)
    } else if (kind === 5) {
      layer(buf, cut(4, 0), 0, speed, 0.86, 0.09, 0.05, 0.012, 0.87)
      layer(buf, cut(4, 1), 0.047, 0.67 * speed, 0.51, 0.09, 0.067, 0.055, 0.89)
    } else {
      layer(buf, metal, 0.006, speed, 0.93, 0.09, 0.05, 0.02, 0.91)
      layer(buf, cut(4, 1), 0.047, 1.22 * speed, 0.67, 0.09, 0.056, 0.02, 0.83)
    }
  }
  let peak = 0
  for (let i = 0; i < buf.length; i++) {
    buf[i] = Math.tanh(buf[i] * 1.22) * Math.min(1, (buf.length - i) / 260)
    peak = Math.max(peak, Math.abs(buf[i]))
  }
  for (let i = 0; i < buf.length; i++) buf[i] /= peak
  return buf
}

export function soundBank(ac, stereo) {
  const sets = Array.from({ length: 7 }, () => ({ clips: [], order: [], last: -1, time: -1 }))
  function get(kind, take) {
    const clips = sets[kind].clips
    if (!clips[take]) {
      const pcm = imprint(kind, take)
      const b = ac.createBuffer(1, pcm.length, rate)
      b.getChannelData(0).set(pcm)
      clips[take] = b
    }
    return clips[take]
  }
  // A dry centre and two short, filtered returns. Continuing bursts
  // feed less of the tail so the mix clears between volleys.
  const returns = []
  for (const [pan, time, freq, gain] of [
    [-0.83, 0.063, 3200, 0.194],
    [0.77, 0.119, 1970, 0.163],
  ]) {
    if (!ac.createDelay) break
    const tap = ac.createDelay(0.33),
      air = ac.createBiquadFilter(),
      send = ac.createGain()
    tap.delayTime.value = time
    air.type = 'lowpass'
    air.frequency.value = freq
    send.gain.value = gain
    tap.connect(air).connect(send).connect(stereo(pan))
    returns.push(tap)
  }
  let n = 0
  function warm() {
    get(n % 7, Math.floor(n / 7))
    if (++n < takes * 7) window.setTimeout(warm, 41)
  }
  window.setTimeout(warm, 30)
  return function play(kind, pan, distance, tune = 1, level = 1) {
    const set = sets[kind]
    if (!set.order.length) {
      for (let i = 0; i < takes; i++) set.order.splice(Math.floor(Math.random() * (i + 1)), 0, i)
      if (set.order[takes - 1] === set.last) set.order.reverse()
    }
    set.last = set.order.pop()
    const src = ac.createBufferSource()
    const opening = ac.currentTime - set.time > 0.43
    set.time = ac.currentTime
    src.buffer = get(kind, set.last)
    src.playbackRate.value = tune * (0.946 + 0.108 * Math.random())
    const amp = ac.createGain()
    amp.gain.value =
      (level *
        ([0.816, 0.712, 0.893, 0.941, 0.44, 0.57, 0.39][kind] *
          (opening ? 1.244 : 0.793 + 0.241 * Math.random()))) /
      (1 + distance * 0.042)
    if (distance > 0) {
      const eq = ac.createBiquadFilter()
      eq.type = 'lowpass'
      eq.Q.value = -0.7
      eq.frequency.value = 10700 / (1 + distance * 0.11)
      src.connect(eq)
      eq.connect(amp)
    } else src.connect(amp)
    if (kind < 4 && returns.length) {
      const space = ac.createGain()
      space.gain.value = kind === 3 ? 1.32 : opening ? 1.06 : kind === 1 ? 0.73 : 0.45
      amp.connect(space)
      for (const tap of returns) space.connect(tap)
    }
    amp.connect(stereo(pan))
    src.start()
  }
}

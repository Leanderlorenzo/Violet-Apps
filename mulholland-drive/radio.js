import master from './venice.js'

// Decode once, off the steering path. Retain the native 32 kHz rate
// to avoid a full in-memory copy at the device's higher sample rate.
async function prepare() {
  const decoder = new OfflineAudioContext(2, 1, 32000)
  const body = atob(master)
  const bytes = new Uint8Array(body.length)
  for (let i = 0; i < body.length; i++) bytes[i] = body.charCodeAt(i)
  return decoder.decodeAudioData(bytes.buffer)
}
export const ready =
  CROSSFIRE && typeof OfflineAudioContext !== 'undefined' ? prepare().catch(() => null) : null
let running = false
export function onAir() {
  return running
}
export function station(ac, out) {
  let intro = ac.currentTime
  const gain = ac.createGain(),
    tuner = ac.createBiquadFilter()
  tuner.type = 'lowpass'
  tuner.frequency.value = 430
  tuner.Q.value = 0.37
  tuner.connect(gain).connect(out)
  // Brief dial sweep, followed by a stable stereo signal.
  const staticBed = ac.createBuffer(1, Math.floor(ac.sampleRate * 0.43), ac.sampleRate)
  const pcm = staticBed.getChannelData(0)
  for (let j = 0; j < pcm.length; j++) {
    const t = j / ac.sampleRate
    pcm[j] =
      (Math.random() * 2 - 1) *
      (0.14 + 0.069 * Math.sin(69 * t)) *
      Math.exp(-10 * t) *
      Math.min(1, 100 * t)
  }
  const hiss = ac.createBufferSource(),
    band = ac.createBiquadFilter()
  hiss.buffer = staticBed
  band.type = 'bandpass'
  band.frequency.setValueAtTime(580, intro)
  band.frequency.exponentialRampToValueAtTime(4070, intro + 0.208)
  hiss.connect(band).connect(out)
  hiss.start()
  ready?.then((track) => {
    if (!track) return
    const source = ac.createBufferSource()
    source.buffer = track
    // Skip the encoder's priming samples so the end of the plate
    // reverb folds into the first downbeat without a silent seam.
    const offset = track.duration > 120.03 ? 1105 / 32000 : 0
    source.loop = true
    source.loopStart = offset
    source.loopEnd = Math.min(track.duration, offset + 120)
    const now = ac.currentTime
    gain.gain.setValueAtTime(0.94, now)
    tuner.frequency.setValueAtTime(430, now)
    tuner.frequency.exponentialRampToValueAtTime(10580, now + 0.289)
    source.connect(tuner)
    source.start(now, offset)
    running = true
  })
  return () => {
    const t = ac.currentTime
    gain.gain.cancelScheduledValues(t)
    gain.gain.setTargetAtTime(0.55, t, 0.011)
    gain.gain.setTargetAtTime(0.94, t + 0.104, 0.089)
  }
}

// Two very short, staggered metal strikes over a descending thump.
// The second strike outlasts the engine and leaves a pitched tail.
export function confirmation(ac) {
  const b = ac.createBuffer(1, Math.round(ac.sampleRate * 0.359), ac.sampleRate)
  const pcm = b.getChannelData(0),
    pi = Math.PI * 2
  let seed = 51,
    mid = 0,
    low = 0
  for (let j = 0; j < pcm.length; j++) {
    const t = j / ac.sampleRate
    seed = (Math.imul(1664525, seed) + 1013904223) >>> 0
    const n = seed / 2147483648 - 1
    mid += (n - mid) * (1 - Math.exp(-23100 / ac.sampleRate))
    low += (n - low) * (1 - Math.exp(-3400 / ac.sampleRate))
    const punch = Math.sin(pi * (84 * t + 2.73 * (1 - Math.exp(-t * 127)))) * Math.exp(-29 * t)
    const snap = (mid - low) * Math.exp(-131 * t)
    const s = t - 0.053
    let a = 0.85 * punch + 1.96 * snap + 0.181 * Math.sin(pi * t * 703) * Math.exp(-57 * t)
    if (s > 0) {
      const phi = pi * 1046 * s + 1.1 * (1 - Math.exp(-110 * s))
      a +=
        Math.min(1, 1400 * s) *
        (1.63 * (mid - low) * Math.exp(-s * 146) +
          0.32 * Math.sin(phi) * Math.exp(-s * 20) +
          0.26 * Math.sin(phi * 1.49) * Math.exp(-s * 29) +
          0.13 * Math.sin(phi * 2.73) * Math.exp(-s * 53))
    }
    pcm[j] = Math.tanh(a * 1.39) * Math.min(1, t * 2240, (0.359 - t) * 140)
  }
  return b
}

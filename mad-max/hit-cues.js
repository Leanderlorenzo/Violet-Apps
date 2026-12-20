import { sample } from './bank.js'
import click from './tick.json'

// A shared timing point for the four moving arms and the metal catch.
export const snapTime = (gold, rider) => (gold ? (rider ? 0.039 : 0.047) : 0.03)

// The 49 ms Freesound excerpt is mono, signed 16-bit little endian PCM.
// Assemble a small round-robin set once, before the first pursuit.
export function hitCues(ac) {
  const rate = 32000
  const bytes = Uint8Array.from(atob(click[1]), (c) => c.charCodeAt(0))
  const pcm = new DataView(bytes.buffer)
  const attack = Float32Array.from(
    { length: bytes.length / 2 },
    (_, i) => pcm.getInt16(i * 2, true) / 32768,
  )

  function renderCue(gold, rider, variant) {
    const snap = snapTime(gold, rider)
    const cue = ac.createBuffer(1, Math.ceil(rate * (gold ? (rider ? 0.198 : 0.241) : 0.079)), rate)
    const data = cue.getChannelData(0)
    const drift = [1, 1.056, 0.958, 1.024][variant]
    // Cut from inside each recording. Taper both ends of every splice,
    // including the tiny second strike on ordinary hits.
    function layer(key, at, offset, pitch, gain, decay) {
      const sound = key === 'tick' ? null : sample(ac, key)
      const src = sound ? sound.getChannelData(0) : attack
      const hz = sound ? sound.sampleRate : click[0]
      let p = offset * hz
      const step = (pitch * hz) / rate,
        start = Math.round(at * rate)
      for (let i = start; i < data.length && p < src.length - 1; i++, p += step) {
        const k = Math.floor(p),
          t = (i - start) / rate
        const y = src[k] + (src[k + 1] - src[k]) * (p - k)
        data[i] += y * gain * Math.min(1, t * 1900) * Math.exp(-t / decay)
      }
    }
    layer('tick', 0, 0.003, (gold ? 0.77 : 1.072) * drift, gold ? 1.24 : 1.38, 0.048)
    layer(
      variant % 2 ? 'mechanical2' : 'mechanical1',
      0,
      variant % 2 ? 0.4 : 0.237,
      drift * (gold ? 0.94 : 1.46),
      gold ? 0.65 : 0.54,
      0.021,
    )
    // A shorter catch on repeat hits leaves room for the next transient.
    if (gold) {
      layer('thud3', 0, 0.006, rider ? 1.27 : 0.86, 0.7, 0.043)
      layer('tick', snap - 0.006, 0.003, rider ? 1.36 : 1.155, 1.05, 0.032)
      layer(
        variant % 2 ? 'clink2' : 'clink1_0',
        snap,
        variant % 2 ? 0.021 : 0.001,
        rider ? 1.28 : 0.96,
        0.405,
        0.033,
      )
      layer('bing1', snap + 0.003, 0.009, rider ? 1.13 : 0.876, 0.179, 0.042)
    } else {
      layer('clink1_0', snap - 0.003, 0.002, 1.43 * drift, 0.42, 0.016)
    }
    // Resonance below the recorded metal. The higher partial opens
    // briefly at the catch so the second accent reads through the bass.
    const tau = Math.PI * 2
    let soft = 0
    for (let i = 0; i < data.length; i++) {
      const t = i / rate,
        s = t - snap,
        f = gold ? (rider ? 165 : 114) : 324
      const body = Math.sin(tau * (t * f * drift + 1.69 * (1 - Math.exp(-t * 220))))
      soft += 0.55 * (data[i] - soft)
      let value =
        data[i] * 0.41 + soft * 0.59 + body * (gold ? 0.56 : 0.304) * Math.exp(-t * (gold ? 37 : 85))
      if (s > 0) {
        const phase = tau * ((rider ? 1285 : gold ? 961 : 1570) * s + 0.32 * (1 - Math.exp(-s * 220)))
        const ring = Math.sin(phase) + 0.56 * Math.sin(1.5 * phase) + 0.24 * Math.sin(2.67 * phase)
        value += ring * (gold ? 0.181 : 0.12) * Math.min(1, s * 960) * Math.exp(-s * (gold ? 24 : 85))
      }
      data[i] = Math.tanh(value * 1.38) * Math.min(1, (data.length - 1 - i) / (rate * 0.009))
    }
    return cue
  }
  return {
    hit: Array.from({ length: 4 }, (_, i) => renderCue(false, false, i)),
    rider: [renderCue(true, true, 0), renderCue(true, true, 1)],
    wreck: [renderCue(true, false, 0), renderCue(true, false, 1)],
  }
}

// Lead lines are played against the bass and drums on a sixteenth-note grid.
// Each tuple gives entry, pitch above D, duration, bend and optional harmony.
const lines = [
  [
    [0, 12, 5, 2],
    [6, 10, 1.5],
    [8, 7, 4, -1],
    [13, 5, 1],
    [14, 7, 1.9],
  ],
  [
    [0, 10, 3],
    [3, 12, 1],
    [4, 15, 5, 1.9],
    [10, 12, 1.1],
    [11, 10, 1.12],
    [12, 7, 4, 0.37],
  ],
  [
    [0, 13, 3, 2],
    [4, 12, 1],
    [5, 10, 1],
    [6, 8, 2],
    [8, 7, 4, -2],
    [13, 5, 2.9],
  ],
  [
    [0, 0, 1],
    [1, 3, 1],
    [2, 5, 1],
    [3, 6, 1],
    [4, 7, 3],
    [7, 10, 1],
    [8, 12, 7, 2, 7],
  ],
  [
    [0, 19, 6, 1.92],
    [7, 17, 1],
    [8, 15, 1.5],
    [10, 12, 3.5, -1],
    [14, 10, 2],
  ],
  [
    [0, 12, 2],
    [2, 15, 1],
    [3, 17, 3, 2],
    [6, 15, 1],
    [7, 12, 1],
    [8, 10, 2],
    [10, 12, 5, 0.44, 7],
  ],
  [
    [0, 19, 1],
    [1, 20, 1],
    [2, 22, 1],
    [3, 24, 4, 1.04],
    [8, 22, 1],
    [9, 20, 1],
    [10, 19, 1],
    [11, 17, 1],
    [12, 15, 2],
    [14, 13, 2],
  ],
  [
    [0, 12, 6, -2, 7],
    [7, 7, 1],
    [8, 10, 1],
    [9, 12, 1],
    [10, 15, 1],
    [11, 17, 1],
    [12, 19, 4, 2],
  ],
  [
    [0, 7, 1],
    [1, 12, 1],
    [2, 15, 1],
    [3, 12, 1],
    [4, 7, 1],
    [5, 12, 1],
    [6, 15, 1],
    [7, 12, 1],
    [8, 17, 5, 2],
    [14, 15, 2],
  ],
  [
    [0, 14, 3, -1],
    [3, 12, 1],
    [4, 10, 1],
    [5, 7, 1],
    [6, 5, 2],
    [8, 7, 7, 0.92, 12],
  ],
  [
    [0, 12, 3],
    [3, 15, 1],
    [4, 17, 1],
    [5, 19, 1],
    [6, 20, 1],
    [7, 22, 1],
    [8, 24, 5, 0.92],
    [13, 22, 1],
    [14, 20, 1],
    [15, 19, 1],
  ],
  [
    [0, 17, 4, 2],
    [4, 15, 2],
    [6, 12, 5, 0.19, 12],
  ],
]
const motif = [
  [0, 0, 2.5],
  [4, 7, 1.3],
  [6, 10, 3, -1],
  [10, 7, 1],
  [12, 0, 3],
]
const midi = [57, 63, 66, 69, 72, 81]
const ratio = (n) => 2 ** (n / 12)
export function strings(ac, send, tick, play) {
  // Short filtered repeats in alternate channels. The dry lead stays just off centre.
  const lead = ac.createGain()
  lead.connect(send)
  for (const [offset, side, amp] of [
    [2.99, -0.71, 0.202],
    [5.02, 0.68, 0.123],
    [8.97, -0.51, 0.077],
  ]) {
    const roll = ac.createBiquadFilter(),
      gain = ac.createGain(),
      pan = ac.createStereoPanner?.() || ac.createGain(),
      echo = ac.createDelay(1.5)
    roll.type = 'lowpass'
    roll.frequency.value = 2850
    gain.gain.value = amp
    echo.delayTime.value = offset * tick
    if (pan.pan) pan.pan.value = side
    lead.connect(roll).connect(echo).connect(gain).connect(pan).connect(send)
  }
  let next = 0
  function solo(t, p, n, bend, volume, side = 0) {
    const key = midi.reduce((a, b) => (Math.abs(p - b) < Math.abs(p - a) ? b : a))
    const length = n * tick,
      start = Math.max(ac.currentTime, t)
    const { src, g } = play('lead' + key, start, volume, 2, ratio(p - key), length, side === 0 ? lead : null)
    const vibrato = side === 0 ? 5.38 : 5.76
    const steps = 8 + Math.ceil(length * 95)
    const curve = new Float32Array(steps)
    for (let j = 0; j < steps; j++) {
      const u = j / (steps - 1),
        s = length * u
      const amount =
        bend < 0 ? bend * (1 - u) ** 4 : bend * Math.min(1, Math.max(0, (u - 0.145) * 3.81)) ** 1.29
      const tail = Math.max(0, (u - 0.87) * 7.69)
      const shake =
        Math.min(1, Math.max(0, 6 * (s - 0.073))) *
        (0.202 + 0.057 * Math.sin(32 * s)) *
        Math.sin(6.283185 * vibrato * s)
      curve[j] = ratio(
        p - key + amount + shake + 0.078 * Math.exp(-64 * s) - tail * tail * (n > 4 ? 0.61 : 0.055),
      )
    }
    src.playbackRate.setValueCurveAtTime(curve, start, length)
    // Lean into long notes and leave small gaps before the next pick.
    if (n > 2) {
      g.gain.setValueAtTime(volume * 0.74, start + 0.069)
      g.gain.linearRampToValueAtTime(volume * 1.06, start + length * 0.79)
    }
  }
  return function beat(bar, q, root, t, heat) {
    const part = bar % 32,
      cycle = Math.floor(bar / 32)
    const breakbeat = part === 16 || part === 17
    const block = part >> 2
    const soloing = [1, 3, 5, 6, 7].includes(block)
    const bassPattern = breakbeat
      ? [0, 6, 8, 14]
      : [
          [0, 3, 6, 8, 10, 12, 15],
          [0, 2, 3, 6, 10, 11, 14],
          [0, 3, 5, 8, 11, 14],
          [0, 3, 5, 6, 8, 10, 12, 14],
        ][part % 4]
    if (bassPattern.includes(q)) {
      const note = root + (q === 15 ? -2 : q === 8 && part % 2 === 0 ? 12 : q === 11 ? 7 : 0)
      const duration = (q === 0 || q === 6 ? 2.81 : 1.57) * tick
      const v = play(
        'bass' + Number(q % 3 === 0 || part % 4 === 1),
        t + 0.009,
        (q === 0 ? 0.364 : 0.303) * (breakbeat ? 1.2 : 1),
        2,
        ratio(note),
        duration,
      )
      if (q === 14 && part % 2 === 1) {
        v.src.playbackRate.setValueAtTime(ratio(note), t + 0.05)
        v.src.playbackRate.exponentialRampToValueAtTime(ratio(note - 4), t + 0.164)
      }
    }
    const swap = cycle % 2 === 1 ? 4 : 0
    let row = soloing
      ? lines[
          (((block === 1 ? 0 : block === 3 ? 4 : block === 5 ? 0 : block === 6 ? 4 : 8) + swap) % 12) +
            (part % 4)
        ]
      : part === 2 || part === 10 || part === 18
        ? motif
        : null
    if (part === 0)
      row = [
        [6, 12, 5, 1.96],
        [12, 10, 1.8],
        [14, 7, 1.9],
      ]
    if (!row) return
    const gain = (soloing ? 0.246 : 0.193) * (1 + 0.018 * heat)
    for (const [at, n, d, bend = 0, harmony] of row) {
      if (at !== q) continue
      const k = 50 + n + (root === 1 && n === 12 ? 1 : root === -2 && n === 10 ? -2 : 0)
      solo(t + 0.008, k, d * 0.96, bend, gain * (next++ % 3 === 2 ? 0.89 : 1))
      if (harmony && part >= 12) solo(t + 0.018, k + harmony, d * 0.93, bend, gain * 0.414, 1)
    }
  }
}

// Small acoustic cues for the three browser games that had no audio.
// Create the context only on the first interaction. No background loop.
let context, out
export function tap(start, end, duration, volume = 0.07, delay = 0) {
  const Context = window.AudioContext || window.webkitAudioContext
  if (!Context || window.violetSound?.enabled === false) return
  try {
    if (!context) {
      context = new Context({ latencyHint: 'interactive' })
      out = context.createGain()
      out.connect(window.violetSound ? window.violetSound.output(context) : context.destination)
    }
    if (context.state === 'suspended') context.resume().catch(() => {})
    const time = context.currentTime + delay,
      gain = context.createGain(),
      osc = context.createOscillator()
    osc.type = 'triangle'
    osc.frequency.setValueAtTime(start, time)
    osc.frequency.exponentialRampToValueAtTime(end, time + duration)
    gain.gain.setValueAtTime(0, time)
    gain.gain.linearRampToValueAtTime(volume, time + 0.003)
    gain.gain.exponentialRampToValueAtTime(0.0001, time + duration)
    osc.connect(gain).connect(out)
    osc.start(time)
    osc.stop(time + duration + 0.005)
  } catch {}
}

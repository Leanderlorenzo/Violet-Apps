// A clean getaway buys a short stretch of open sand. The pursuit has no
// final wave, and pressure saturates rather than growing with the clock.
export function pursuit() {
  const run = {}
  function reset() {
    Object.assign(run, { wave: 0, phase: 'waiting', since: 0, breaking: 0 })
  }
  function start(t) {
    run.wave++
    run.since = t
    run.phase = 'chase'
    run.breaking = 0
  }
  function track(dt, t, h, angle, cars, boost) {
    if (run.phase !== 'chase') return false
    const cs = Math.cos(angle),
      sn = Math.sin(angle)
    let close = false,
      pressing = false
    for (const c of cars) {
      if (c.dead || c.blowout) continue
      const x = c.x - h.x,
        z = c.z - h.z
      const behind = z * cs - x * sn,
        across = Math.abs(x * cs + z * sn)
      if (behind < 17 && behind > -35 && across < 18) close = true
      if (!c.left && behind < 35 && across < 30) pressing = true
    }
    const age = t - run.since
    const clear = !close && (!pressing || (boost > 0.1 && h.v > 20))
    run.breaking = clear ? run.breaking + dt : 0
    const tier = Math.min(run.wave, 4)
    if (!((age > 7 && run.breaking > 0.55) || (age > 13 + tier * 1.4 && !close) || age > 16 + tier * 1.55))
      return false
    run.phase = 'clear'
    run.since = t
    for (const c of cars) {
      if (c.dead) continue
      c.retreat = true
      c.left = true
      c.exiting = c.attack = c.order = 0
      c.cutoff = false
      const side = (c.x - h.x) * cs + (c.z - h.z) * sn
      c.escapeHeading = angle + (side < 0 ? -1 : 1) * (1.02 + 0.094 * (c.rank % 5))
    }
    return true
  }
  function due(t) {
    return run.phase === 'clear' && t - run.since > Math.max(3.5, 5.35 - run.wave * 0.42)
  }
  function feeding(t) {
    return run.phase === 'chase' && t - run.since < 10 + Math.min(4, run.wave) * 1.6
  }
  function cue(t) {
    return run.phase === 'clear' && t - run.since < 1.5 ? 'Lost them' : ''
  }
  return Object.assign(run, { reset, start, track, due, feeding, cue })
}

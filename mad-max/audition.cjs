// Twelve short cues and two moving, sustained contacts. Use in an OfflineAudioContext.
// Function runs in the browser and references the same sound functions as a chase.
module.exports = function demo(ac, setTime) {
  // Advance the Web Audio scheduling clock in step with the mock vehicles.
  let now = 0
  for (const name of ['createBufferSource', 'createOscillator']) {
    const create = ac[name].bind(ac)
    ac[name] = () => {
      const node = create(),
        start = node.start.bind(node)
      node.start = (when, ...args) => start(when > 0 ? when : now, ...args)
      return node
    }
  }
  window.AudioContext = function () {
    return ac
  }
  const hero = { id: 'rig', player: true, mass: 3.3, a: 0, dx: 0, dz: -15, v: 15, x: 0, z: 0, spike: 0.47 }
  const rival = {
    ...hero,
    id: 'rock',
    player: false,
    rank: 1,
    x: 3.2,
    z: 1,
    dx: -4,
    dz: -8,
    v: 8,
    mass: 1.31,
    spike: 0.92,
    age: 1,
  }
  const truck = { ...rival, rank: 2, id: 'doof', mass: 3.52, jet: true, x: 5, z: 0 }
  track.audioStart(hero)
  const cues = new Map()
  function cue(time, cb) {
    cues.set(Math.round(time * 120), cb)
  }
  // First three priority calls, then the speaker truck.
  for (const [at, id, pan] of [
    [0.11, 'scout', -0.62],
    [1, 'nux', 0.45],
    [2.08, 'rig', -0.34],
    [3.69, 'doof', 0.56],
  ]) {
    cue(at, () => track.horn({ id }, pan, 8, true))
  }
  cue(5.39, () => track.contactSound(hero, rival, 0, -1, 6, 1, false, 0.1))
  cue(6.09, () => track.contactSound(hero, truck, 0, -1, 12, 2, false, 0.2))
  cue(15.44, () => track.burnSound(-0.46, 5))
  cue(16.69, () => track.movement(0))
  for (let i = 0; i < 7; i++) cue(17.1 + i * 0.084, () => track.volley(-0.42, false, 0, i === 0))
  cue(17.97, () => track.movement(1))
  for (let i = 0; i < 5; i++) cue(18.36 + i * 0.128, () => track.volley(0.56, false, 1, i === 0))
  for (let i = 0; i < 3; i++) cue(19.36 + i * 0.22, () => track.replySound(-0.61, truck, 5))
  cue(20.39, () => track.volley(0.54, true, 2, true))
  cue(20.94, () => {
    track.wreckSound(truck, 0.34)
    track.thunder(0.34, 0.848)
    track.burnSound(0.34, 2)
  })
  for (let i = 0; i < 22.67 * 120; i++) {
    now = i / 120
    setTime(now)
    cues.get(i)?.()
    if (now < 5.21) continue
    const rub = (now > 7.01 && now < 8.09) || (now > 8.63 && now < 9.47)
    const left = now > 8.49
    const turn = now > 10.08 && now < 13.91 ? Math.sin((now - 10.08) * 3.23) : 0
    rival.x = left ? -3.2 : 3.2
    rival.v = 10 + 3 * Math.sin(6 * now)
    hero.v = now < 14 ? 16 + 5 * Math.cos(4 * now) : Math.max(0, 21 - (now - 14) * 11)
    hero.dz = -hero.v
    hero.dx = turn * 6.9
    hero.slope = 0.067 * Math.sin(7 * now)
    if (rub) track.contactSound(hero, rival, left ? -1 : 1, 0, 3.4, 7 + 5 * Math.cos(8.77 * now), true, 0.08)
    track.effects(
      [...(now < 9.59 ? [rival] : now > 14.01 && now < 16.38 ? [truck] : [])],
      now,
      turn,
      now > 16 ? 0.74 : 0,
      now > 10 && now < 13 ? 0.56 : 0,
    )
  }
}

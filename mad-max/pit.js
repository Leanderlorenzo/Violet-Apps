import { Build, mesh, group, sin, cos, PI, clamp, max, abs } from './core.js'
import { signs, bar, coal, salt, red, bone, chrome, steel } from './hardware.js'
import { solo } from './solo.js'
// The rear platform is visible whenever the speaker truck pulls ahead.
const deck = new Build(),
  drummer = new Build(),
  arm = new Build()
deck.box(0, 3.064, 3.061, 2.997, 0.183, 1.685, steel, 3)
for (const s of signs) {
  const x = s * 0.697
  for (let j = 0; j < 2; j++) {
    let y = 3.526 - j * 0.014,
      u = x + 0.285 * (j * 2 - 1)
    bar(deck, [u, y - 0.289, 3.944], [u, y, 4.017], 0.306, red, 3, 10)
    bar(deck, [u, y, 4.017], [u, y + 0.052, 4.018], 0.314, chrome, 8, 10)
    bar(deck, [u, y + 0.052, 4.018], [u, y + 0.076, 4.018], 0.266, bone, 3, 10)
  }
  bar(deck, [s * 1.53, 2.37, 3.025], [s * 1.53, 3.986, 3.025], 0.047, salt)
  bar(deck, [s * 1.53, 3.953, 3.058], [s * 1.53, 3.641, 4.301], 0.036, salt)
  bar(deck, [s * 1.53, 3.651, 4.271], [s * 1.53, 2.471, 4.271], 0.056, salt)
  for (let j = 0; j < 2; j++) {
    let y = 4.776 + j * 0.684
    bar(deck, [x, y, -0.49], [x, y, 0.287], 0.389, coal, 3, 12)
    bar(deck, [x, y, 0.283], [x, y, 0.314], 0.355, salt, 8, 12)
    bar(deck, [x, y, 0.314], [x, y, 0.381], 0.304, coal, 3, 10)
    bar(deck, [x, y, 0.379], [x, y, 0.407], 0.161, steel, 8, 8)
  }
  bar(drummer, [s * 0.14, 0, 0], [s * 0.137, 0.312, -0.062], 0.083, coal)
  bar(drummer, [s * 0.137, 0.312, -0.062], [s * 0.1, 0.549, 0.026], 0.104, coal)
  bar(drummer, [s * 0.18, 0.863, 0.157], [-s * 0.128, 0.524, 0.136], 0.037, coal)
}
drummer.tube([0, 0.463, 0.011], [0, 0.896, 0.102], 0.168, 0.267, 0xb3815e, 0, 7, 0.691)
bar(drummer, [0, 0.874, 0.105], [0, 1.087, 0.163], 0.111, coal)
drummer.tube([0, 1.008, 0.148], [0, 1.169, 0.158], 0.097, 0.151, bone, 3, 7)
drummer.tube([0, 1.169, 0.158], [0, 1.254, 0.154], 0.151, 0.067, bone, 3, 7)
drummer.box(0, 1.108, 0.275, 0.237, 0.079, 0.053, coal)
bar(arm, [0, 0, 0], [0, -0.179, 0.163], 0.082, 0xba8662)
bar(arm, [0, -0.179, 0.163], [0, -0.146, 0.376], 0.061, coal)
bar(arm, [0, -0.146, 0.344], [0, -0.147, 0.697], 0.028, salt)
bar(arm, [0, -0.146, 0.672], [0, -0.146, 0.794], 0.062, bone)
const deckGeo = deck.geo(),
  man = drummer.geo(),
  beater = arm.geo()
const skin = new Build()
bar(skin, [0, 0, 0], [0, 0, 0.045], 0.427, bone, 3, 11)
skin.tube([0, 0, 0.044], [0, 0, 0.092], 0.327, 0.17, steel, 8, 10)
const cone = skin.geo()
export function band(parent) {
  const subs = [-1, 0, 1].map((x) => {
    const m = mesh(cone, parent)
    m.position.set(x * 0.957, 2.27, 4.323)
    m.rotation.x = -0.22
    return m
  })
  const play = solo(parent)
  mesh(deckGeo, parent)
  const bodies = signs.map((s, i) => {
    const g = mesh(man, parent)
    g.position.set(s * 0.697, 3.117, 3.182)
    const hands = signs.map((k) => {
      const m = mesh(beater, g)
      m.position.set(k * 0.21, 0.867, 0.105)
      m.rotation.y = k * 0.104
      return m
    })
    return { g, hands }
  })
  return (t, dead, intro, player) => {
    play(t, dead, intro, player)
    let beat = (t * 160) / 60
    for (let i = 0; i < subs.length; i++) {
      const phase = (beat * (i === 1 ? 1 : 2) + 1 - 0.055 * i) % 1
      subs[i].scale.z = dead ? 1 : 1 + 1.65 * Math.exp(-phase * 8) * sin(phase * 18)
    }
    for (let i = 0; i < 2; i++) {
      const { g, hands } = bodies[i],
        v = beat * 2 + i * 0.125
      g.rotation.x = 0.167 + 0.086 * cos(v * 2 * PI)
      for (let j = 0; j < 2; j++) {
        let u = (v + j) % 2
        hands[j].rotation.x = -0.535 + 0.834 * Math.pow(abs(cos(u * PI * 0.5)), 5)
      }
    }
  }
}

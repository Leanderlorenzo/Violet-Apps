const assert = require('node:assert/strict')
const { buildSync } = require('esbuild')
const clips = require('./bank.json')
const load = (name) =>
  new Function(
    'module',
    buildSync({
      entryPoints: [name],
      bundle: true,
      format: 'cjs',
      define: { DEBUG: 'true' },
      write: false,
    }).outputFiles[0].text + '\nreturn module.exports',
  )({})
const { calls, pulse, sounds } = load('foley.js')
const { sample } = load('bank.js')
const lineup = Array.from(
  require('fs')
    .readFileSync('fleet.js', 'utf8')
    .split('export const lineup = [')[1]
    .split('\n]')[0]
    .matchAll(/\['([a-z0-9]+)', '/g),
  (x) => x[1],
)
assert.equal(lineup.length, 34)
assert.deepEqual(Object.keys(calls).sort(), lineup.slice().sort())
assert.equal(new Set(Object.values(calls).map((a) => a.join('/'))).size, lineup.length)
let sources = 0,
  running = 0
function param() {
  return {
    value: 0,
    setValueAtTime(v, at) {
      assert(Number.isFinite(v + at) && at >= 0)
    },
    linearRampToValueAtTime(v, t) {
      this.setValueAtTime(v, t)
    },
    exponentialRampToValueAtTime(v, t) {
      assert(v > 0)
      this.setValueAtTime(v, t)
    },
    setTargetAtTime(v, t, k) {
      assert(k > 0)
      this.setValueAtTime(v, t)
    },
  }
}
function node() {
  return {
    gain: param(),
    frequency: param(),
    delayTime: param(),
    playbackRate: param(),
    pan: param(),
    connect(other) {
      return other
    },
    start(t, offset = 0) {
      assert(this.buffer && t >= 0 && offset < this.buffer.duration)
      sources++
    },
    stop(t) {
      assert(t >= 0)
    },
  }
}
const ac = {
  currentTime: 0,
  createBuffer(n, len, hz) {
    const data = new Float32Array(len)
    return {
      sampleRate: hz,
      duration: len / hz,
      getChannelData() {
        return data
      },
    }
  },
  createBufferSource: node,
  createStereoPanner: node,
  createDelay: node,
  createGain: node,
  createBiquadFilter: node,
}
const hashes = new Set()
for (let name of Object.keys(clips)) {
  const b = sample(ac, name)
  assert.equal(b, sample(ac, name))
  const y = b.getChannelData(0)
  assert(y.every((x) => Number.isFinite(x) && Math.abs(x) <= 1))
  assert(y.some((x) => Math.abs(x) > 0.92))
  hashes.add(require('crypto').createHash('sha256').update(y).digest('hex'))
}
assert.equal(hashes.size, Object.keys(clips).length)
const { hitCues, snapTime } = load('hit-cues.js')
const shapes = hitCues(ac)
const notes = new Set()
for (const [name, group] of Object.entries(shapes)) {
  const gold = name !== 'hit',
    snap = snapTime(gold, name === 'rider')
  for (const clip of group) {
    const pcm = clip.getChannelData(0)
    assert(pcm.every((x) => Number.isFinite(x) && Math.abs(x) <= 1))
    assert.equal(Math.abs(pcm.at(-1)), 0)
    assert(clip.duration < (gold ? 0.25 : 0.08))
    for (const t of [0, snap]) {
      const start = Math.floor(t * clip.sampleRate)
      const accent = pcm.slice(start, start + Math.floor(0.015 * clip.sampleRate))
      assert(
        accent.some((x) => Math.abs(x) > 0.15),
        name + ' missing accent at ' + t,
      )
    }
    notes.add(require('node:crypto').createHash('sha256').update(pcm).digest('hex'))
  }
}
assert.equal(notes.size, 8)
console.log('PASS. Eight short marker cues with timed accents and silent tails.')
const h = { x: 0, z: 0, dx: 0, dz: -15, v: 15, a: 0, mass: 3, id: 'rig', spike: 0.4, player: true }
const fx = sounds(ac, node(), node())
fx.start(h)
for (let i = 0; i < lineup.length; i++) {
  const c = { ...h, player: false, id: lineup[i], rank: i, mass: 1.25, age: 1, x: 2 }
  const now = ac.currentTime
  fx.horn(c, 0.76, 15, true)
  assert(sources > running)
  for (let k = 0; k < 150; k++) {
    ac.currentTime = now + k / 60
    if (k >= 42 && k < 59) fx.contactSound(h, c, 1, 0, 3, 10, true, 0.1)
    fx.update([c], ac.currentTime, k > 60 && k < 97 ? -0.89 : 0, 0, 0.35)
  }
  running = sources
}
assert(fx.debug.counts.warning === lineup.length)
assert(fx.debug.counts.scrape === lineup.length)
assert(fx.debug.counts.drift === lineup.length)
assert(fx.debug.maxVoices <= 40)
assert(pulse(true, 0.21) > 0.15 && pulse(true, 0.72) > 0.97)
console.log('PASS', hashes.size, 'unique sound buffers,', lineup.length, 'vehicle profiles.', fx.debug.counts)

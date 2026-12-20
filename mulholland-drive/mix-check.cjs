const assert = require('node:assert/strict')
const { buildSync } = require('esbuild')
const { imprint, soundBank } = new Function(
  'module',
  buildSync({
    entryPoints: ['reports.js'],
    bundle: true,
    format: 'cjs',
    write: false,
  }).outputFiles[0].text + '\nreturn module.exports',
)({})
// Check the actual PCM, plus playback selection including transitions
// across shuffled sets. Zero-delay timers are synchronous for this test.
let clips = 0
const data = new Set()
for (let kind = 0; kind < 7; kind++)
  for (let i = 0; i < 6; i++) {
    const pcm = imprint(kind, i)
    const peak = pcm.reduce((a, b) => Math.max(a, Math.abs(b)), 0)
    assert(Math.abs(peak - 1) < 1e-7 && Math.abs(pcm.at(-1)) < 0.0001)
    assert(pcm.slice(0, kind < 4 ? 256 : 3200).some((x) => Math.abs(x) > 0.26))
    assert.deepEqual(pcm, imprint(kind, i))
    data.add(require('node:crypto').createHash('sha256').update(pcm).digest('hex'))
  }
assert.equal(data.size, 42)
const received = []
global.window = { setTimeout: (f) => f() }
const ac = {
  currentTime: 0,
  createBuffer(channels, n, rate) {
    assert(channels === 1 && rate === 32000)
    const id = clips++,
      pcm = new Float32Array(n)
    return { id, getChannelData: () => pcm }
  },
  createBufferSource() {
    return {
      playbackRate: {},
      connect() {},
      start() {
        assert(this.playbackRate.value > 0.94 && this.playbackRate.value < 1.06)
        received.push(this.buffer.id)
      },
    }
  },
  createGain() {
    return { gain: {}, connect() {} }
  },
  createBiquadFilter() {
    return { Q: {}, frequency: {}, connect() {} }
  },
}
const play = soundBank(ac, () => null)
for (let k = 0; k < 7; k++) {
  let last = -1
  for (let j = 0; j < 30; j++) {
    const bank = new Set()
    for (let i = 0; i < 6; i++) {
      ac.currentTime += 0.1
      play(k, 0, k * 5)
      const next = received.at(-1)
      assert.notEqual(next, last)
      last = next
      bank.add(next)
    }
    assert.equal(bank.size, 6)
  }
}
assert.equal(clips, 42)
console.log('PASS. 42 distinct sounds, 1260 triggers without consecutive duplicates or extra buffers.')

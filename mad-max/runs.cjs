// Full-speed steering regressions in a browser. Geometry and collisions are
// live; a visual pass is optional. Test inputs are the only controls.
const { chromium } = require('playwright')
const { pathToFileURL } = require('node:url')
const { resolve } = require('node:path')
const assert = require('node:assert/strict')
;(async () => {
  const browser = await chromium.launch({
    channel: 'chrome',
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    const p = await browser.newPage({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true })
    const errors = []
    p.on('pageerror', (e) => errors.push(e.message))
    await p.addInitScript(() => {
      window.AudioContext = undefined
    })
    await p.goto(pathToFileURL(resolve('crossfire-test.html')).href + '?mode=endless#capture')
    await p.waitForFunction(() => window.md)
    const route = require('./controls.cjs')
    const n = process.argv.includes('--all') ? await p.evaluate(() => md.lineup.length) : 2
    for (let id = -1; id < n; id++) {
      const result = await p.evaluate(
        ([pick, controls]) => {
          md.select(Math.max(pick, 0))
          md.begin()
          let worst = 0,
            fast = 0,
            spawns = 0,
            leaders = 0,
            zero = 0,
            dry = 0
          const seen = new Map(),
            seq = new Map(),
            events = []
          for (let [at, k, n] of controls) {
            seq.set(at * 2, k)
            seq.set(2 * (at + n), 0)
          }
          // Continue driving after the recorded segment ends. Its last
          // input is at 57 seconds, short of the old distance threshold.
          const endOfRecording = Math.max(...seq.keys())
          let hits = 0,
            losses = 0,
            boosts = 0
          for (let i = 0; i < 16000 && md.state.mode === 'play'; i++) {
            if (pick === -1 && i <= endOfRecording) {
              if (seq.has(i)) seq.get(i) ? md.press(seq.get(i)) : md.lift()
            } else {
              if (i % 427 === 150) md.press(i % 854 < 427 ? 1 : -1)
              if (i % 427 === 233) md.lift()
            }
            md.advance()
            const { stats: s, speed, time, drive, camA } = md.state
            if (!Number.isFinite(speed + drive + camA + md.hero.y)) throw Error('Invalid player')
            fast = Math.max(fast, speed)
            const t = time.toFixed(2)
            if (hits !== s.collisions) events.push(t + ' hit')
            if (boosts !== s.boosts) events.push(t + ' boost')
            if (losses !== s.wrecks) events.push(t + ' wreck')
            hits = s.collisions
            losses = s.wrecks
            boosts = s.boosts
            let cars = 0
            for (const c of md.police) {
              const x = c.x - md.hero.x,
                z = c.z - md.hero.z
              const front = x * Math.sin(camA) - z * Math.cos(camA)
              if (!Number.isFinite(x + z + c.y + c.v + c.a + c.bank)) throw Error('Invalid vehicle')
              const prev = seen.get(c.rank)
              if (!prev && c.rank >= 5) {
                spawns++
                if (front > -32) throw Error('Vehicle appeared on camera ' + c.id + ' ' + front)
              }
              if (prev) {
                worst = Math.max(worst, Math.hypot(c.x - prev.x, c.z - prev.z))
                if (c.order === 3 && prev.o !== 3) {
                  if (!prev.a) throw Error('Overtake missing')
                  leaders++
                }
              }
              if (!c.dead && front > -10 && Math.abs(x * Math.cos(camA) + z * Math.sin(camA)) < 12) cars++
              seen.set(c.rank, { x: c.x, z: c.z, o: c.order, a: c.order === 1 || prev?.a })
            }
            if (!cars) {
              dry++
              zero = Math.max(zero, dry)
            } else dry = 0
          }
          const { distance, stats: s, time } = md.state
          return [
            md.hero.id,
            Math.floor(distance),
            Math.round(time),
            spawns,
            leaders,
            s.boosts,
            s.pieces,
            s.rebounds,
            s.wrecks,
            s.flips,
            s.collisions,
            Math.round(fast),
            worst.toFixed(2),
            (zero / 120).toFixed(1),
            pick === -1 ? events.slice(0, 38).join(' ') : '',
          ]
        },
        [id, route],
      )
      console.log(result.join(' '))
      assert(result[3] > 0 && result[5] > 0 && result[6] > 0 && result[12] < 1.65)
      assert(result[1] > 1800, 'Did not drive past the former finish in ' + result[0])
    }
    assert.deepEqual(errors, [])
  } finally {
    await browser.close()
  }
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})

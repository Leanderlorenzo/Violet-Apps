// Contacts use the real cab, hitch, pursuer and damage solver.
const { chromium, webkit } = require('playwright')
const { pathToFileURL } = require('node:url')
const assert = require('node:assert/strict')
;(async () => {
  for (const engine of [chromium, webkit]) {
    const b = await engine.launch(
      engine === chromium ? { channel: 'chrome', args: ['--enable-gpu', '--ignore-gpu-blocklist'] } : {},
    )
    try {
      const p = await b.newPage({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true })
      const errors = []
      p.on('pageerror', (e) => errors.push(e.message))
      p.on('console', (m) => {
        if (m.type() === 'error') errors.push(m.text().slice(-183))
      })
      await p.addInitScript(() => {
        window.AudioContext = undefined
      })
      await p.goto(pathToFileURL('crossfire-test.html') + '#capture')
      await p.waitForFunction(() => !!window.md)
      const results = await p.evaluate(() => {
        const m = window.md
        const hit = ({
          side = 1,
          closing = 11,
          slide = 0,
          nose = false,
          boost = 0,
          weak = false,
          tail = false,
          cross = false,
        } = {}) => {
          m.reset()
          m.begin()
          for (let i = 0; i < 240; i++) m.advance()
          const h = m.hero,
            c = m.police.find((o) => o.id === 'giga')
          if (!c || !h.rear || m.state.health !== 1) throw Error('Expected fresh starting convoy')
          Object.assign(h, { a: 0, x: 0, z: 0, dx: 0, dz: -22, yawRate: 0, tow: 0, boost })
          m.trailer(h, 0)
          const a = tail ? h.rear : h
          const gap = (cross ? c.L : c.W + c.spike * 0.67) + a.W + a.spike * 0.67 - 0.06
          Object.assign(c, {
            x: a.x + (nose ? 0 : side * gap),
            z: a.z - (nose ? a.L + c.L - 0.06 : 0),
            a: cross ? (-side * Math.PI) / 2 : 0,
            dx: nose ? 0 : -side * closing,
            dz: -22 + (nose ? closing : slide),
            hurt: 0,
            dead: 0,
            yawRate: 0,
            scars: weak ? c.limit - 0.1 : 0,
          })
          const pair = [a, c]
          m.solve(pair)
          if (
            m.state.stats.collisions !== 1 ||
            Math.abs(c.dx + side * closing) + Math.abs(c.dz + 22 - (nose ? closing : slide)) < 0.01
          )
            throw Error('Missing physical contact')
          if (weak) {
            if (!c.dead || m.state.stats.ramKills !== 1) throw Error('Expected ram kill')
            // Roll the shell into the opposite flank after the rebound cooldown.
            Object.assign(h, { a: 0, x: 0, z: 0, dx: 0, dz: -22, yawRate: 0 })
            Object.assign(c, {
              a: 0,
              x: -side * (h.W + c.W + (h.spike + c.spike) * 0.67 - 0.09),
              z: 0,
              dx: side * 12,
              dz: -22,
              spin: 0,
              rebound: 0,
              clearance: 0,
            })
            m.solve([h, c])
            if (!m.state.stats.rebounds) throw Error('No wreck rebound')
          }
          m.view(0.016)
          const { integrity, wound } = m.state
          if ((integrity === 1) !== wound.time < 0) throw Error('Skull feedback mismatch')
          if (integrity < 1 && !nose && side * wound.side <= 0) throw Error('Incorrect impact side')
          return +(100 * (1 - integrity)).toFixed(3)
        }
        const result = {
          left: hit({ side: -1 }),
          right: hit(),
          light: hit({ closing: 5 }),
          trailer: hit({ tail: true }),
          boosted: hit({ boost: 1 }),
          cross: hit({ cross: true, slide: 22 }),
          brush: hit({ closing: 0.6, slide: 16 }),
          glance: hit({ closing: 5, slide: 15 }),
          pullingAway: hit({ closing: -1, slide: 11 }),
          front: hit({ nose: true }),
          ram: hit({ nose: true, weak: true }),
          sideKill: hit({ weak: true }),
        }
        m.reset()
        m.begin()
        m.view(0.016)
        result.fresh =
          m.state.health === 1 &&
          m.state.wound.time < 0 &&
          document.querySelector('#health').getAttribute('aria-valuenow') === '100'
        return result
      })
      console.log(engine.name(), results)
      assert.equal(results.left, results.right)
      assert(results.left >= 4 && results.left <= 12 && results.cross >= 4)
      for (const n of ['light', 'trailer', 'boosted'])
        assert(results[n] > 0 && results[n] < results.right, n)
      for (const n of ['brush', 'glance', 'pullingAway', 'front', 'ram', 'sideKill'])
        assert.equal(results[n], 0, n)
      assert(results.fresh)
      assert.deepEqual(errors, [])
    } finally {
      await b.close()
    }
  }
})()

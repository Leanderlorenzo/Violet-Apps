const { chromium, webkit } = require('playwright')
const assert = require('node:assert/strict')
;(async () => {
  const engine = process.argv.includes('wk') ? webkit : chromium
  const b = await engine.launch(
    engine === webkit
      ? { headless: true }
      : { channel: 'chrome', headless: true, args: ['--enable-gpu', '--ignore-gpu-blocklist'] },
  )
  try {
    const p = await b.newPage({ viewport: { width: 432, height: 868 }, hasTouch: true, isMobile: true })
    const err = []
    p.on('console', (e) => {
      if (e.type() === 'error') {
        err.push(e.text())
        console.log('console', e.text().slice(-640))
      }
    })
    p.on('pageerror', (e) => {
      err.push(e.message)
      console.log('error', e.stack.slice(0, 480))
    })
    await p.goto('file://' + __dirname + '/crossfire-test.html#capture')
    await p.waitForFunction(() => !!window.md, null, { timeout: 13000 })
    await p.evaluate(() => {
      window.manual = true
      md.setRun(0)
      md.reset()
      md.begin()
      md.press(-1)
      window.i = 0
    })
    const frames = [
      1.09, 1.32, 4.18, 6.67, 9.9, 13.6, 16.6, 17.78, 18.6, 19.6, 20.6, 22.8, 25.06, 28.15, 29.55, 31.24,
      33.6, 35.48, 37.42, 39.7, 43.3, 45.43, 46.84, 48.5, 50.85, 53.95, 56.4, 58.72, 61.7, 64.5, 67.25,
      70,
    ]
    for (let j = 0; j < frames.length; j++) {
      let status = await p.evaluate((time) => {
        const end = Math.round(time * 60)
        while (i < end) {
          if (i === 33) md.lift()
          for (const [f, k, n] of [
            [1293, 1, 8],
            [1369, 1, 8],
            [2272, -1, 8],
            [2348, 1, 8],
            [2819, -1, 8],
            [2895, -1, 8],
            // Slip past the armored truck before the wrecks pin us at the crossing.
            [3340, 1, 13],
            [3618, 1, 8],
            [3694, -1, 8],
          ]) {
            if (i === f) md.press(k)
            if (i === f + n) md.lift()
          }
          md.advance()
          md.advance()
          for (const c of md.police)
            if (!c.dead && !Number.isFinite(c.x + c.z + c.v + c.a))
              throw Error('Nonfinite patrol at ' + i + ' slot ' + c.slot)
          i++
          if (i > end - 13 || i % 16 === 0) md.view(1 / 60)
        }
        const s = md.state
        return [
          s.time.toFixed(2),
          Math.round(s.distance),
          s.stats.stars,
          s.stats.hits,
          s.stats.fires,
          s.stats.police,
          s.stats.rollovers,
          s.waves,
          md.police
            .map(
              (c) =>
                (c.dead ? 'x' : ['C', 'S', 'M'][c.unit]) +
                Math.round(Math.hypot(md.hero.x - c.x, md.hero.z - c.z)),
            )
            .join(' '),
          md.hero.action.mark?.hp.toFixed(2),
          md.uni.activeLamps.value,
        ]
      }, frames[j])
      console.log(j, status.join(' '))
      const path = engine.name() + '-pass-' + j + '.png'
      let buf = await p.screenshot({ path })
      if (buf.length < 50000) {
        await p.evaluate(() => md.view(0))
        await p.screenshot({ path })
      }
    }
    const events = await p.evaluate(() => [
      md.state.stats.fires,
      md.state.stats.rollovers,
      md.state.stats.hits,
    ])
    assert(events[0] >= 2 && events[1] >= 1 && events[2] >= 26)
    assert.equal(await p.evaluate(() => md.state.stats.stars), 5)
    assert.equal(await p.evaluate(() => document.querySelectorAll('#wanted .lit').length), 5)
    assert.ok(
      await p.evaluate(
        () =>
          md.state.stats.armor > 1 &&
          md.state.stats.interceptors > 1 &&
          md.uni.pool.value.length === 1 &&
          md.state.stats.airHits >= 9 &&
          md.state.stats.airDown > 0 &&
          md.state.stats.blocks > 0 &&
          md.state.stats.replies > 0 &&
          md.state.stats.received > 0 &&
          md.state.stats.explosions > 0,
      ),
    )
    console.log('events', await p.evaluate(() => md.state.stats))
    const fresh = await p.evaluate(() => {
      md.reset()
      md.begin()
      md.advance()
      md.view(1 / 60)
      return [md.state.stats.fires, md.state.stats.hits, md.police.some((c) => c.stage || c.dead)]
    })
    assert.deepEqual(fresh, [0, 0, false])
    assert.equal(await p.evaluate(() => document.querySelectorAll('#wanted .lit').length), 1)
    assert.ok(await p.evaluate(() => md.uni.pool.value.every((v) => !v.w)))
    assert.deepEqual(err, [])
    console.log('PASS reset and damage, no render errors')
  } finally {
    await b.close()
  }
})()

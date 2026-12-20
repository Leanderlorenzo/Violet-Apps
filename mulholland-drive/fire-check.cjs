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
      1.2, 1.26, 1.32, 3.77, 4.35, 5.28, 6.01, 6.2, 6.32, 6.51, 6.72, 6.91, 7.13, 7.85, 10.07, 12.51, 13.22,
      14.32, 18.72,
    ]
    for (let j = 0; j < frames.length; j++) {
      let status = await p.evaluate((time) => {
        const end = Math.round(time * 60)
        while (i < end) {
          if (i === 33) md.lift()
          md.advance()
          md.advance()
          i++
          if (i > end - 13 || i % 16 === 0) md.view(1 / 60)
        }
        const s = md.state
        return [
          s.time.toFixed(2),
          s.stats.hits,
          s.stats.fires,
          s.stats.police,
          s.stats.rollovers,
          s.waves,
          md.police.map((c) => c.stage || 0).join('/'),
          md.hero.action.mark?.hp.toFixed(2),
          md.uni.activeLamps.value,
        ]
      }, frames[j])
      console.log(j, status.join(' '))
      const path = engine.name() + '-fire-' + j + '.png'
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
    const fresh = await p.evaluate(() => {
      md.reset()
      md.begin()
      md.advance()
      md.view(1 / 60)
      return [md.state.stats.fires, md.state.stats.hits, md.police.some((c) => c.stage || c.dead)]
    })
    assert.deepEqual(fresh, [0, 0, false])
    assert.deepEqual(err, [])
    console.log('PASS reset and damage, no render errors')
  } finally {
    await b.close()
  }
})()

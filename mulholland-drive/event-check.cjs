const { chromium, webkit } = require('playwright'),
  assert = require('node:assert/strict')
;(async () => {
  const engine = process.argv.includes('wk') ? webkit : chromium
  const b = await engine.launch(
    engine === webkit
      ? { headless: true }
      : { headless: true, channel: 'chrome', args: ['--enable-gpu', '--ignore-gpu-blocklist'] },
  )
  try {
    const p = await b.newPage({ viewport: { width: 432, height: 868 }, isMobile: true, hasTouch: true })
    const errors = []
    p.on('pageerror', (e) => {
      console.log(e)
      errors.push(e.message)
    })
    p.on('console', (m) => {
      if (m.type() === 'error') {
        errors.push(m.text())
        console.log(m.text().slice(0, 220))
      }
    })
    await p.goto('file://' + __dirname + '/crossfire-test.html#capture')
    await p.waitForFunction(() => !!window.md)
    for (const route of ['reentry', 'block', 'contact']) {
      await p.evaluate((route) => {
        window.manual = true
        md.setRun(0)
        md.reset()
        md.begin()
        window.i = 0
        window.past = false
        if (route === 'contact') {
          // Controlled collision to inspect the fallback reaction.
          const a = md.people[0],
            h = md.hero
          a.x = h.x + 2.44 * Math.sin(h.a)
          a.z = h.z - 2.44 * Math.cos(h.a)
        } else md.press(-1)
      }, route)
      const frames =
        route === 'reentry'
          ? [341, 389, 465, 603, 686, 709, 750, 773, 789, 811, 854, 910, 982]
          : route === 'contact'
            ? [2, 12, 26, 39, 52, 68]
            : [
                77, 81, 83, 86, 94, 101, 113, 204, 265, 694, 714, 728, 744, 756, 768, 779, 798, 826, 1074,
                1132, 1153, 1171, 1184, 1199, 1211, 1320, 1450, 1590, 1720, 1840, 1980,
              ]
      for (const f of frames) {
        let info = await p.evaluate(
          ([route, f]) => {
            while (i < f) {
              if (i === 33) md.lift()
              if (route === 'reentry' && i === 329) md.press(-1)
              if (i === 369) md.lift()
              md.advance()
              md.advance()
              i++
              if (i % 12 === 0 || i >= f - 6) md.view(1 / 60)
            }
            const s = md.state
            return [
              i,
              Math.round(s.distance),
              s.stats.escapes,
              s.stats.quiet,
              s.stats.sightings,
              s.stats.blocks,
              s.stats.received,
              s.stats.people,
              s.stats.airDown,
              md.police.some((c) => c.post === 'watch'),
              s.stats.explosions,
            ]
          },
          [route, f],
        )
        console.log(route, ...info)
        await p.screenshot({ path: engine.name() + '-' + route + '-' + f + '.png' })
      }
      const state = await p.evaluate(() => md.state.stats)
      if (route === 'reentry') assert.ok(state.sightings && state.escapes)
      if (route === 'block') assert.ok(state.blocks && state.replies && state.explosions && state.airDown)
      if (route === 'contact') assert.ok(state.people > 0)
    }
    assert.deepEqual(errors, [])
    console.log('PASS encounters')
  } finally {
    await b.close()
  }
})()

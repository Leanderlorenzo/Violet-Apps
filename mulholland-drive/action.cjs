const { chromium } = require('playwright')
const assert = require('node:assert/strict')
;(async () => {
  const b = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    const p = await b.newPage({ viewport: { width: 460, height: 820 }, hasTouch: true })
    const errors = []
    p.on('pageerror', (e) => {
      errors.push(e.message)
      console.log('ERR', e.message)
    })
    p.on('console', (e) => {
      if (e.type() === 'error') {
        errors.push(e.text())
        console.log('ERR', e.text().slice(0, 180))
      }
    })
    await p.goto('file://' + __dirname + '/crossfire-test.html#capture')
    await p.waitForFunction(() => !!window.md, null, { timeout: 9000 })
    await p.evaluate(() => {
      window.manual = true
      md.view(0.016)
    })
    await p.waitForTimeout(300)
    await p.screenshot({ path: 'variant.png' })
    const checks = []
    for (let [road, go] of [
      [0, -1],
      [0, 1],
      [0, 0],
      [1, 0],
      [2, 0],
      [3, 0],
      [4, 0],
      [5, 0],
    ]) {
      let result = await p.evaluate(
        ([road, go]) => {
          md.setRun(road)
          md.reset()
          md.begin()
          if (go) md.press(go)
          let first = 0,
            last = -1,
            delay = 0,
            calls = [],
            horns = 0,
            moved = 0
          for (let i = 0; i < 120 * 84 && md.state.mode === 'play'; i++) {
            if (i === 66) md.lift()
            md.advance()
            let s = md.state,
              a = md.hero.action
            if (s.stats.horns > horns) {
              calls.push(s.time.toFixed(2))
              horns++
            }
            if (!first && s.stats.shots) first = s.time
            if (a.age === 0) {
              delay = Math.max(delay, s.time - last)
              last = s.time
            }
            if (md.police.some((c) => !Number.isFinite(c.x + c.z + c.a + c.v + (c.bank || 0))))
              throw Error('Non-finite pose')
            if (s.stats.shots > s.stats.hits + 36 && s.time < 25) throw Error('No contact')
            if (i % 30 === 0 && s.time > 4) moved += 1
          }
          const s = md.state
          return {
            road,
            go,
            first: +first.toFixed(2),
            delay: +delay.toFixed(1),
            meters: Math.round(s.distance),
            duration: Math.round(s.time),
            waves: s.waves,
            ...s.stats,
          }
        },
        [road, go],
      )
      checks.push(result)
      console.log(JSON.stringify(result))
    }
    assert.equal(errors.length, 0)
    assert(checks.every((c) => c.shots > 0 && c.hits > 0 && c.hits <= c.shots))
    assert(checks.some((c) => c.rollovers > 0 && c.waves >= 2 && c.shots > 45))
    assert(checks.some((c) => c.horns > 0))
    assert(checks.some((c) => c.rams > 0))
  } finally {
    await b.close()
  }
})()

const { chromium } = require('playwright')
const assert = require('node:assert/strict')
;(async () => {
  const b = await chromium.launch({
    headless: true,
    channel: 'chrome',
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    const p = await b.newPage({ viewport: { width: 432, height: 868 }, isMobile: true, hasTouch: true })
    p.on('pageerror', (e) => console.log('ERR', e.message))
    await p.goto('file://' + __dirname + '/crossfire-test.html#capture')
    await p.waitForFunction(() => !!window.md)
    await p.evaluate(() => (window.manual = true))
    let results = []
    for (const k of [-1, 1])
      for (const start of [0, 1, 4]) {
        const a = await p.evaluate(
          ([k, start]) => {
            md.setRun(start)
            const out = []
            for (let delay = 3.4; delay < 14.6; delay += 0.52) {
              md.reset()
              md.begin()
              if (!start) md.press(-1)
              let at = Math.round(delay * 60),
                frame = 0,
                exit = 0,
                spot = 0,
                road = '',
                peak = 0,
                hit = false
              for (; frame < at + 900 && md.state.mode === 'play'; frame++) {
                if (frame === 33) md.lift()
                if (frame === at) {
                  md.press(k)
                  road = document.querySelector('#street').innerText
                }
                if (frame === at + 40) md.lift()
                md.advance()
                md.advance()
                const s = md.state
                if (s.stats.escapes && !exit) exit = frame
                if (s.stats.sightings && !spot) spot = frame
                if (s.stats.quiet && s.heat < 45) hit = true
                if (!exit && frame > at + 134) break
                if (spot && frame > spot + 118) break
              }
              if (exit)
                out.push({
                  at,
                  k,
                  start,
                  road,
                  exit,
                  spot,
                  hit,
                  armed: md.police.filter((c) => !c.dead && !c.post && !c.breaking).length,
                  meters: Math.round(md.state.distance),
                })
              if (out.filter((a) => a.spot).length >= 2) break
            }
            return out
          },
          [k, start],
        )
        console.log(JSON.stringify(a))
        results.push(...a)
      }
    assert.ok(results.length >= 2)
    assert.ok(results.some((x) => x.spot && x.armed > 0))
    assert.ok(results.every((x) => !x.hit))
  } finally {
    await b.close()
  }
})()

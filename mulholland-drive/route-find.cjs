const { chromium } = require('playwright')
;(async () => {
  const b = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    const p = await b.newPage({ viewport: { width: 430, height: 866 }, isMobile: true, hasTouch: true })
    p.on('pageerror', (e) => console.log('ERR', e.message))
    await p.goto('file://' + __dirname + '/crossfire-test.html#capture')
    await p.waitForFunction(() => window.md)
    await p.evaluate(() => (window.manual = true))
    for (const method of [0, 1, 2, 3, 4, 5, 6, 7, 8]) {
      const s = await p.evaluate((method) => {
        md.setRun(0)
        md.reset()
        md.begin()
        const inputs = [
          [0, -1, 33],
          [method % 2 === 1 ? 329 : 547, -1, 40],
        ]
        let next = 1000,
          dodges = 0,
          visible = [0, 0, 0, 0, 0, 0],
          frames = 0,
          started = 0,
          seen = 0,
          best = 0,
          gap = 0,
          passes = 0
        for (let j = 0; j < 64 * 60 && md.state.mode === 'play'; j++) {
          if (method > 2 && j > next) {
            const s = md.state,
              h = md.hero
            const x = md.roadFrame(h.x, h.z, s.drive)
            const danger = md.police.find(
              (c) =>
                !c.dead && (c.cut?.phase === 'brake' || (method >= 6 && c.charge > 0 && c.charge < 1.94)),
            )
            if (danger || s.stopped > 0.2 || (method === 8 && j > next + 288)) {
              const dir = x?.l > 0 ? -1 : 1
              const k = method === 4 || method === 7 ? -dir : dir
              const length = method === 5 ? 17 : 8
              inputs.push([j, k, length])
              dodges++
              next = j + 75
            }
          }
          for (const [t, k, l] of inputs) {
            if (t === j) md.press(k)
            if (j === t + l) md.lift()
          }
          md.advance()
          md.advance()
          if (j % 6) continue
          let s = md.state,
            h = md.hero
          let cars = md.police.filter((c) => !c.dead && Math.hypot(c.x - h.x, c.z - h.z) < 13.84)
          visible[s.stats.stars] += cars.length
          frames++
          if (cars.some((c) => c.unit === 2)) seen++
          if (cars.length) gap = 0
          else gap++
          best = Math.max(gap, best)
          if (s.stats.stars >= 4) started++
          if (s.stats.stars > 2 && md.police.some((c) => c.cut?.phase === 'brake')) passes++
        }
        const s = md.state
        return [
          method,
          Math.round(s.time),
          Math.round(s.distance),
          s.stats.stars,
          s.stats.police,
          s.stats.rams,
          s.stats.sightings,
          s.stats.blocks,
          s.stats.airDown,
          s.stats.explosions,
          +(visible.reduce((s, a) => s + a, 0) / frames).toFixed(2),
          seen + '/' + started,
          best / 10,
          passes / 10,
          inputs,
        ]
      }, method)
      console.log(JSON.stringify(s))
    }
  } finally {
    await b.close()
  }
})()

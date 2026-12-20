const { chromium } = require('playwright')
;(async () => {
  const b = await chromium.launch({
    headless: true,
    channel: 'chrome',
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    const p = await b.newPage({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true })
    await p.addInitScript(() => {
      window.AudioContext = undefined
    })
    await p.goto('file://' + __dirname + '/crossfire-test.html#capture')
    await p.waitForFunction(() => !!window.md)
    for (let i of [0, 5, 1, 2, 3, 8, 4]) {
      for (let pattern = 0; pattern < 3; pattern++) {
        let row = await p.evaluate(
          ([i, pattern]) => {
            md.select(i)
            md.begin()
            let slow = 0,
              home = 1,
              seen = new Set()
            for (let f = 0; f < 15600 && md.state.mode === 'play'; f++) {
              if (pattern === 1 && f % 427 === 150) md.press(f % 854 < 427 ? 1 : -1)
              if (pattern === 1 && f % 427 === 233) md.lift()
              if (pattern === 2 && f % 241 === 0) md.press(f % 482 < 241 ? -1 : 1)
              if (pattern === 2 && f % 241 === 44) md.lift()
              md.advance()
              if (f % 12 === 0) {
                for (let c of md.police) seen.add(c.id)
              }
              slow += md.state.speed < 4
              home = Math.min(home, md.state.health)
              if (!isFinite(md.state.speed + md.state.distance)) throw Error('non-finite vehicle')
            }
            const { stats, distance, time, mode } = md.state
            return [
              md.hero.id,
              pattern,
              mode,
              Math.round(distance),
              time.toFixed(1),
              seen.size,
              stats.wrecks,
              stats.ramKills,
              stats.collisions,
              stats.passes,
              slow,
              home.toFixed(2),
            ].join(' ')
          },
          [i, pattern],
        )
        console.log(row)
      }
    }
  } finally {
    await b.close()
  }
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})

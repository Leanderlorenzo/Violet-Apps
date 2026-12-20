const { chromium } = require('playwright')
;(async () => {
  const browser = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    const p = await browser.newPage({
      viewport: { width: 390, height: 844 },
      isMobile: true,
      hasTouch: true,
      deviceScaleFactor: 2,
    })
    p.on('pageerror', (err) => console.log('ERROR', err.message))
    p.on('console', (m) => {
      if (m.type() === 'error') console.log('ERROR', m.text().slice(-220))
    })
    await p.goto('file://' + __dirname + '/crossfire-test.html')
    await p.waitForFunction(() => !!window.md)
    const c = await p.context().newCDPSession(p)
    const touch = async (x) =>
      c.send('Input.dispatchTouchEvent', {
        type: x ? 'touchStart' : 'touchEnd',
        touchPoints: x ? [{ x, y: 603, id: 0 }] : [],
      })
    await p.evaluate(() => {
      let prev = performance.now()
      window.stats = [[], [], [], [], [], []]
      const tick = (t) => {
        const s = md.state
        if (s.mode === 'play' && s.time > 1) stats[s.stats.stars].push(t - prev)
        prev = t
        requestAnimationFrame(tick)
      }
      requestAnimationFrame(tick)
    })
    await touch(80)
    await p.waitForTimeout(522)
    await touch()
    let n = 0,
      last = 0,
      lastTime = 0
    while (n < 60) {
      await p.waitForTimeout(230)
      const s = await p.evaluate(() => {
        const s = md.state,
          r = md.roadFrame(md.hero.x, md.hero.z, s.drive)
        return [
          s.time,
          s.mode,
          s.stats.stars,
          s.distance,
          s.stats.police,
          s.stats.armor,
          md.police.some((c) => !c.dead && c.cut?.phase === 'brake') || s.stopped > 0.2,
          (r?.l || 0) > 0,
          md.police.filter((c) => !c.dead).length,
          document.querySelector('canvas').width,
        ]
      })
      if (s[1] !== 'play') break
      if (s[6] && s[0] > last + 1.25) {
        last = s[0]
        await touch(s[7] ? 70 : 330)
        await p.waitForTimeout(118)
        await touch()
      }
      if (s[0] > lastTime + 3.51) {
        console.log('chase', s)
        await p.screenshot({ path: 'drive-' + n + '.png', timeout: 6000 })
        lastTime = s[0]
      }
      n = Math.floor(s[0])
    }
    console.log(
      'timings',
      await p.evaluate(() =>
        stats.slice(1).map((a) => {
          a.sort((a, b) => a - b)
          return [a.length, a[a.length >> 1], a[Math.floor(0.95 * a.length)], a.filter((v) => v > 56).length]
        }),
      ),
    )
  } finally {
    await browser.close()
  }
})()

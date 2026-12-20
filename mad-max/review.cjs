const { chromium, webkit } = require('playwright')
;(async () => {
  const engine = process.argv.includes('wk') ? webkit : chromium
  const prefix = process.argv[2] || 'review'
  const b = await engine.launch(
    engine === webkit
      ? { headless: true }
      : { channel: 'chrome', headless: true, args: ['--enable-gpu', '--ignore-gpu-blocklist'] },
  )
  try {
    const p = await b.newPage({
      viewport: { width: 420, height: 840 },
      deviceScaleFactor: 1.5,
      hasTouch: true,
      isMobile: true,
    })
    p.on('pageerror', (e) => console.log('error', e.stack.slice(0, 500)))
    p.on('console', (e) => {
      if (['warning', 'error'].includes(e.type())) console.log(e.text().slice(0, 1180))
    })
    await p.goto('file://' + __dirname + '/crossfire-test.html#capture')
    await p.waitForFunction(() => !!window.md, null, { timeout: 9500 })
    await p.evaluate(async (route) => {
      window.manual = true
      md.reset()
      await document.fonts.ready
      const sequence = new Map()
      for (let [at, key, n] of route) {
        sequence.set(at, key)
        sequence.set(at + n, 0)
      }
      window.index = 0
      window.advanceTo = (n) => {
        if (n === 0) {
          md.idle(0.1)
          return
        }
        if (!index) md.begin()
        while (index < n * 60 && md.state.mode === 'play') {
          const input = sequence.get(index)
          if (input !== undefined) input ? md.press(input) : md.lift()
          md.advance()
          md.advance()
          index++
          if (index % 3 === 0 || index > n * 60 - 80) md.view(index > n * 60 - 80 ? 0.01667 : 0.05)
        }
        md.view(0.016)
        return [
          md.state.mode,
          md.state.distance,
          md.state.stats.pressure,
          md.hero.a.toFixed(2),
          Math.atan2(md.uni.sun.value.x, -md.uni.sun.value.z).toFixed(2),
        ]
      }
    }, require('./controls.cjs'))
    const list = process.argv
      .slice(3)
      .map(Number)
      .filter((n) => isFinite(n))
    for (const [j, n] of (list.length
      ? list
      : [0, 0.68, 1.55, 2.46, 4, 5.9, 8, 10, 15.4, 22, 30.6, 39, 51]
    ).entries()) {
      const info = await p.evaluate((t) => advanceTo(t), n)
      await p.waitForTimeout(j === 1 ? 300 : 60)
      const path = prefix + '-' + j + '.png'
      const data = await p.screenshot({ path })
      console.log(path, n, info, data.length)
    }
  } finally {
    await b.close()
  }
})()

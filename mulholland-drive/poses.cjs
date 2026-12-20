const { chromium } = require('playwright')
;(async () => {
  const b = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    const p = await b.newPage({ viewport: { width: 840, height: 496 }, hasTouch: true })
    p.on('pageerror', (e) => console.log(e.message))
    for (const version of ['crossfire-test']) {
      await p.goto('file://' + __dirname + '/' + version + '.html#capture')
      await p.waitForFunction(() => !!window.md)
      await p.evaluate(async () => {
        window.manual = true
        md.reset()
        md.begin()
        md.press(-1)
        for (let el of document.querySelectorAll('section')) el.style.display = 'none'
        window.index = 0
        window.closeShot = (n) => {
          while (index < n) {
            if (index === 66) md.lift()
            md.advance()
            if (index % 6 === 0) md.view(0.05)
            index++
            if (index % 6 === 0)
              md.hero.heads.forEach((a, i) => a.breeze(0.05, md.state.t, md.hero, a.rotation.y))
          }
          md.view(0.0167)
          const h = md.hero,
            c = md.camera
          const x = 2.32,
            z = 3.1,
            s = Math.sin(h.a),
            w = Math.cos(h.a)
          c.position.set(h.x + x * w - z * s, 3.04, h.z + x * s + z * w)
          c.lookAt(h.x + 0.35 * w, 1.45, h.z + 0.35 * s)
          md.draw(h.x, h.z, md.state.t, 0)
        }
      })
      for (let n of [170, 320, 344, 366, 390, 408, 433, 452, 690, 760, 810, 850]) {
        await p.evaluate((n) => closeShot(n), n)
        await p.waitForTimeout(80)
        const name = 'pose-' + n + '.png'
        let bytes = await p.screenshot({ path: name })
        if (bytes.length < 58000) {
          await p.evaluate((n) => closeShot(n), n)
          await p.screenshot({ path: name })
        }
        console.log(name, bytes.length)
      }
    }
  } finally {
    await b.close()
  }
})()

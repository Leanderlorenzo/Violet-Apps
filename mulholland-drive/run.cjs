const { chromium } = require('playwright'),
  fs = require('fs')
;(async () => {
  const browser = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-gpu', '--ignore-gpu-blocklist', '--disable-background-timer-throttling'],
  })
  try {
    let page = await browser.newPage({ viewport: { width: 1300, height: 748 }, hasTouch: true })
    page.on('console', (m) => console.log(m.text().slice(0, 700)))
    page.on('pageerror', (e) => console.log(e))
    await page.goto('file://' + __dirname + '/test.html')
    await page.waitForFunction(() => !!window.md, undefined, { timeout: 14000 })
    let shot = async (name) => page.screenshot({ path: __dirname + '/' + name + '.png' })
    await page.waitForTimeout(400)
    let report = async () =>
      console.log(
        await page.evaluate(() => {
          let s = md.state
          return [
            s.time,
            s.mode,
            s.distance,
            s.speed,
            s.health,
            s.heat,
            s.heading,
            s.drive,
            md.hero.x,
            md.hero.z,
            s.stats,
          ].map((a) => (typeof a === 'number' ? +a.toFixed(2) : a))
        }),
      )
    await page.evaluate(() => {
      window.spans = []
      let last = performance.now()
      function fps(t) {
        spans.push(t - last)
        last = t
        requestAnimationFrame(fps)
      }
      requestAnimationFrame(fps)
    })
    await shot('intro')
    let start = Date.now(),
      wait = async (t) => page.waitForTimeout(Math.max(0, t - (Date.now() - start)))
    await page.mouse.move(540, 470)
    await page.mouse.down()
    await wait(540)
    await page.mouse.up()
    await report()
    await shot('turn')
    await wait(1450)
    await report()
    await shot('corner')
    await wait(2800)
    await report()
    await shot('street')
    await wait(4150)
    await page.touchscreen.tap(760, 440)
    await report()
    await shot('tap')
    await wait(5830)
    await report()
    await shot('cop')
    await wait(8030)
    await report()
    await shot('after')
    console.log(
      'ms',
      await page.evaluate(() => {
        let a = spans.slice(1).sort((a, b) => a - b)
        return [a.length, a[Math.floor(a.length / 2)], a[Math.floor(a.length * 0.95)], a.at(-1)]
      }),
    )
  } finally {
    await browser.close()
  }
})()

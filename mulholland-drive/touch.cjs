const { webkit, chromium } = require('playwright')
;(async () => {
  for (let engine of [chromium, webkit]) {
    let browser
    try {
      browser = await engine.launch(
        engine === webkit
          ? { headless: true }
          : { channel: 'chrome', headless: true, args: ['--enable-gpu', '--ignore-gpu-blocklist'] },
      )
      let page = await browser.newPage({
        viewport: { width: 393, height: 852 },
        deviceScaleFactor: 2,
        hasTouch: true,
        isMobile: true,
      })
      let errors = []
      page.on('console', (m) => {
        if (m.type() === 'error' || m.type() === 'warning') console.log(m.text().slice(0, 600))
      })
      page.on('pageerror', (e) => {
        errors.push(String(e))
        console.log(e)
      })
      await page.goto('file://' + __dirname + '/test.html')
      await page.waitForFunction(() => !!window.md, undefined, { timeout: 9300 })
      let shot = async (name) => page.screenshot({ path: __dirname + '/' + engine.name() + name + '.png' })
      console.log(engine.name(), await page.evaluate(() => md.state.mode))
      await shot('portrait')
      await page.touchscreen.tap(322, 470)
      await page.waitForTimeout(613)
      await shot('firstTap')
      if (engine === chromium) {
        let s = await page.context().newCDPSession(page)
        let touch = (type, x) =>
          s.send('Input.dispatchTouchEvent', { type, touchPoints: x ? [{ x, y: 485, id: 0 }] : [] })
        await touch('touchStart', 82)
        await page.waitForTimeout(384)
        await touch('touchMove', 313)
        await page.waitForTimeout(358)
        await touch('touchEnd')
        console.log(await page.evaluate(() => md.state))
        await shot('reverse')
      }
      await page.setViewportSize({ width: 852, height: 393 })
      await page.waitForTimeout(1203)
      await shot('wide')
      await page.evaluate(() => md.finish(false))
      await page.waitForTimeout(800)
      await shot('over')
      await page.touchscreen.tap(653, 320)
      await page.waitForTimeout(1352)
      await shot('again')
      console.log(
        engine.name(),
        await page.evaluate(() => [md.state, document.querySelector('#street').textContent]),
        errors,
      )
    } catch (e) {
      console.log(String(e))
    } finally {
      if (browser) await browser.close()
    }
  }
})()

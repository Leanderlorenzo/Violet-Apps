const { chromium, webkit } = require('playwright')
const { pathToFileURL } = require('node:url')
const path = require('node:path')
const assert = require('node:assert/strict')
;(async () => {
  for (let engine of [chromium, webkit]) {
    const b = await engine.launch(
      engine === webkit
        ? { headless: true }
        : { channel: 'chrome', headless: true, args: ['--enable-gpu', '--ignore-gpu-blocklist'] },
    )
    try {
      const ctx = await b.newContext({
        viewport: { width: 1260, height: 712 },
        hasTouch: false,
        offline: engine === chromium,
      })
      await ctx.route(/^https?:/, (route) => route.abort())
      const p = await ctx.newPage()
      const errors = []
      p.on('pageerror', (e) => errors.push(e.message))
      p.on('console', (m) => {
        if (m.type() === 'error') errors.push(m.text().slice(0, 360))
      })
      p.on('request', (r) => {
        if (r.url().startsWith('http')) errors.push(r.url())
      })
      await p.goto(pathToFileURL(path.resolve('./dist/Violet.html')).toString())
      await p.waitForFunction(
        () => document.querySelector('#help').innerText.toLowerCase().includes('tap'),
        null,
        { timeout: 17000 },
      )
      assert(await p.evaluate(() => window.md === undefined))
      await p.waitForTimeout(560)
      assert(
        await p.evaluate(async () => {
          await document.fonts.ready
          let title = document.querySelector('h1').getBoundingClientRect()
          return document.fonts.check('20px Mulholland') && title.x > 0 && title.right < innerWidth
        }),
      )
      const lettering = await p.evaluate(() =>
        [...document.querySelectorAll('section,h1,h2,p,#status,#street,#score,#panel')].map((el) => {
          const style = getComputedStyle(el)
          return [el.id || el.tagName, style.color, style.backgroundColor, style.backgroundImage]
        }),
      )
      assert(lettering.length >= 11)
      for (let [id, ink, background, graphic] of lettering) {
        assert.equal(ink, 'rgb(255, 255, 255)', id)
        assert.equal(background, 'rgba(0, 0, 0, 0)', id)
        assert.equal(graphic, 'none', id)
      }
      console.log(engine.name(), lettering.length, 'white labels and transparent containers verified')
      // A 50px em restores the source pixel grid for the two specimen words.
      const specimen = await p.evaluate(() => {
        const title = document.querySelector('h1')
        const saved = title.style.cssText
        title.style.fontSize = '50px'
        const r = title.getBoundingClientRect()
        const family = [...document.querySelectorAll('h1,h2,p,#status,#street,#score')].map(
          (el) => getComputedStyle(el).fontFamily,
        )
        const bounds = { x: r.x, y: r.y, width: r.width, height: r.height }
        title.style.cssText = saved
        return { family, bounds }
      })
      assert(specimen.family.every((f) => f.includes('Mulholland')))
      console.log(engine.name(), 'title width on the specimen grid', specimen.bounds.width)
      assert(Math.abs(specimen.bounds.width - 392.3) < 2.1)
      const box = await p.locator('canvas').boundingBox()
      assert(Math.abs(box.width / box.height - 9 / 16) < 0.003)
      assert(Math.abs(box.x + box.width / 2 - 630) < 1)
      await p.screenshot({ path: engine.name() + '-launch.png' })
      await p.mouse.move(755, 507)
      await p.mouse.down()
      await p.waitForTimeout(545)
      await p.mouse.up()
      await p.waitForFunction(() => parseInt(document.querySelector('#score').innerText) > 19)
      assert(
        await p.evaluate(() => {
          let rect = document.querySelector('#panel').getBoundingClientRect()
          return (
            rect.top > innerHeight * 0.64 &&
            rect.bottom < innerHeight &&
            rect.x >= 0 &&
            rect.right < innerWidth
          )
        }),
      )
      await p.keyboard.press('p')
      await p.waitForSelector('#end.on')
      let dist = await p.locator('#score').textContent()
      await p.waitForTimeout(230)
      assert.equal(await p.locator('#score').textContent(), dist)
      await p.mouse.click(490, 535)
      await p.waitForFunction(
        (d) => parseInt(document.querySelector('#score').innerText) > d + 18,
        parseInt(dist),
      )
      await p.mouse.click(513, 315)
      await p.waitForTimeout(370)
      await p.screenshot({ path: engine.name() + '-drive.png' })
      console.log(
        engine.name(),
        await p.locator('#street').textContent(),
        await p.locator('#score').textContent(),
        'errors',
        errors,
      )
      assert.equal(errors.length, 0)
    } finally {
      await b.close()
    }
  }
})().catch((err) => {
  console.error(err)
  process.exitCode = 1
})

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
      await p.goto(pathToFileURL(path.resolve('index.html')).toString())
      await p.waitForFunction(
        () => document.querySelector('#help').innerText.toLowerCase().includes('play'),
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
      const title = await p.locator('h1').evaluate((el) => {
        const range = new Range()
        range.selectNodeContents(el.lastChild)
        const top = el.querySelector('span').getBoundingClientRect()
        const lower = range.getBoundingClientRect()
        return {
          words: el.innerText.trim().split(/\s+/),
          font: getComputedStyle(el).fontFamily,
          offset: lower.top - top.top,
          centres: (top.left + top.right - lower.left - lower.right) / 2,
          ratio: top.width / lower.width,
          gap: document.querySelector('#select').getBoundingClientRect().top - lower.bottom,
        }
      })
      assert.deepEqual(title.words, ['MAD', 'MAX'])
      assert(title.font.includes('Mulholland'))
      assert(title.offset > 30 && Math.abs(title.centres) < 1.5)
      assert(Math.abs(title.ratio - 1) < 0.055 && title.gap > -4)
      const turn = p.locator('.madmax-turn')
      const viewport = p.locator('main > canvas')
      const corner = await turn.boundingBox()
      const box = await viewport.boundingBox()
      assert(corner.x + corner.width < box.x + box.width && corner.x > box.x + box.width - 80)
      assert(corner.y >= box.y && corner.y < box.y + 32 && corner.width >= 44)
      assert.equal(await p.locator('main > .madmax-turn').count(), 1)
      assert(Math.abs(box.width / box.height - 9 / 16) < 0.003)
      assert(Math.abs(box.x + box.width / 2 - 630) < 1)
      await p.screenshot({ path: engine.name() + '-launch.png' })
      await p.mouse.move(755, 507)
      await p.mouse.down()
      await p.waitForTimeout(545)
      await p.mouse.up()
      await p.waitForFunction(() => parseInt(document.querySelector('#score').innerText) > 3)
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
      const before = parseInt(await p.locator('#score').textContent())
      await turn.click()
      await p.waitForTimeout(540)
      const wide = await viewport.boundingBox()
      assert.equal(wide.width, 1260)
      assert.equal(wide.height, 712)
      const rotated = await turn.boundingBox()
      assert(rotated.x > wide.x + wide.width - 94 && rotated.x + rotated.width < wide.x + wide.width)
      assert.equal(await turn.getAttribute('aria-pressed'), 'true')
      await p.waitForFunction((n) => parseInt(document.querySelector('#score').textContent) > n, before)
      await p.screenshot({ path: engine.name() + '-landscape.png' })
      await turn.click()
      await p.waitForTimeout(380)
      assert.equal((await viewport.boundingBox()).width, box.width)
      assert.equal(await p.locator('#hud').getAttribute('class'), 'on')
      assert.equal(await turn.getAttribute('aria-pressed'), 'false')
      console.log(engine.name(), 'landscape and return during a chase verified')
      assert.equal(errors.length, 0)
    } finally {
      await b.close()
    }
  }
})().catch((err) => {
  console.error(err)
  process.exitCode = 1
})

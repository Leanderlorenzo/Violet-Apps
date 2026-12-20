const { chromium, webkit } = require('playwright')
;(async () => {
  const wk = process.argv.includes('wk')
  const b = await (wk ? webkit : chromium).launch(
    wk
      ? { headless: true }
      : { headless: true, channel: 'chrome', args: ['--enable-gpu', '--ignore-gpu-blocklist'] },
  )
  try {
    const page = await b.newPage({
      viewport: { width: 390, height: 844 },
      deviceScaleFactor: 1.25,
      hasTouch: true,
      isMobile: true,
    })
    page.on('pageerror', (e) => console.log(e.stack.substring(0, 390)))
    page.on('console', (e) => {
      if (e.type() === 'error') console.log(e.text().slice(0, 650))
    })
    await page.goto('file://' + __dirname + '/crossfire-test.html#capture')
    await page.waitForFunction(() => !!window.md)
    await page.evaluate(() => document.fonts.ready)
    let n = await page.evaluate(() => md.lineup.length)
    for (let j = 0; j < n; j++) {
      let val = await page.evaluate((i) => {
        md.select(i)
        return [md.hero.id, md.hero.geo.index.count / 3, md.hero.wheels.length]
      }, j)
      await page.waitForTimeout(j === 0 ? 240 : 32)
      await page.screenshot({ path: process.argv[2] + '-' + j + '.png' })
      if (process.argv.includes('drive')) {
        let info = await page.evaluate(() => {
          md.begin()
          md.press(-1)
          for (let i = 0; i < 750; i++) {
            if (i == 48) md.lift()
            if (i % 45 === 0) md.view(0.096)
            md.advance()
          }
          md.view(0.016)
          return [
            md.state.distance | 0,
            md.state.stats.scrapes,
            md.state.stats.shots,
            md.state.stats.wrecks,
            md.state.mode,
          ]
        })
        console.log(j, val, info)
      } else console.log(j, val)
    }
  } finally {
    await b.close()
  }
})().catch((e) => {
  console.log(e)
  process.exitCode = 1
})

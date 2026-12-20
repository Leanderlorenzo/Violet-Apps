// Isolated in-engine garage photographs, using the same meshes, camera and light.
const { chromium } = require('playwright')
;(async () => {
  const b = await chromium.launch({
    headless: true,
    channel: 'chrome',
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    const page = await b.newPage({
      viewport: { width: 480, height: 920 },
      deviceScaleFactor: 1.25,
      isMobile: true,
      hasTouch: true,
    })
    page.on('pageerror', (e) => console.log(e.stack.slice(0, 320)))
    await page.goto('file://' + __dirname + '/crossfire-test.html#capture')
    await page.waitForFunction(() => !!window.md)
    await page.addStyleTag({
      content: `#intro {justify-content:start; padding:0} #intro>*:not(#select),#select button {display:none} #select{position:absolute;top:605px; font-size:28px;letter-spacing:.045em;white-space:nowrap} #vehicle{width:480px;text-align:center}`,
    })
    const n = await page.evaluate(async () => {
      await document.fonts.ready
      return md.lineup.length
    })
    for (let j = 0; j < n; j++) {
      let item = await page.evaluate((i) => {
        md.select(i)
        md.hero.root.visible = true
        // Pull out for long flags and the pole rider.
        md.camera.zoom =
          {
            rig: 0.94,
            doof: 0.82,
            giga: 0.89,
            pole: 0.562,
            digger: 0.88,
            fdk: 0.82,
            prince: 0.9,
            fire4: 0.9,
            carrier: 0.91,
          }[md.hero.id] || 1
        md.camera.updateProjectionMatrix()
        for (let c of md.police) c.root.visible = false
        md.idle(i === 10 ? 0.216 : 0.134)
        return md.lineup[i][1]
      }, j)
      await page.waitForTimeout(38)
      await page.screenshot({ path: 'plate-' + j + '.png', clip: { x: 0, y: 88, width: 480, height: 580 } })
      console.log(j, item)
    }
  } finally {
    await b.close()
  }
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})

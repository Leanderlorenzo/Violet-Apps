const { chromium } = require('playwright')
const assert = require('node:assert/strict')
;(async () => {
  const b = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-gpu', '--ignore-gpu-blocklist', '--force-device-scale-factor=2'],
  })
  try {
    const p = await b.newPage({
      viewport: { width: 360, height: 780 },
      deviceScaleFactor: 2,
      isMobile: true,
      hasTouch: true,
    })
    let errs = []
    p.on('pageerror', (e) => errs.push(e.message))
    await p.goto('file://' + __dirname + '/test.html')
    await p.waitForFunction(() => !!window.md)
    const session = await p.context().newCDPSession(p)
    const touches = (type, points = []) =>
      session.send('Input.dispatchTouchEvent', {
        type,
        touchPoints: points.map(([x, id]) => ({ x, y: 485, id })),
      })
    const state = () => p.evaluate(() => [md.state.mode, md.state.dir, md.state.distance])
    const dir = async (k) => {
      await p.waitForFunction((k) => md.state.dir === k, k, { timeout: 1500 })
      console.log(await state())
    }
    await touches('touchStart', [[97, 0]])
    await dir(-1)
    await touches('touchStart', [
      [97, 0],
      [292, 1],
    ])
    await dir(1)
    await touches('touchEnd', [[292, 1]])
    await dir(-1)
    await touches('touchMove', [[272, 0]])
    await dir(1)
    await touches('touchCancel')
    await dir(0)
    await p.waitForTimeout(1036)
    await p.keyboard.press('p')
    const frozen = await state()
    assert.equal(frozen[0], 'paused')
    await p.setViewportSize({ width: 780, height: 360 })
    await p.waitForTimeout(540)
    assert.deepEqual(frozen, await state())
    await p.screenshot({ path: 'pause-after-rotate.png' })
    await p.touchscreen.tap(420, 261)
    await p.waitForTimeout(475)
    const now = await state()
    assert(now[0] === 'play' && now[2] > frozen[2])
    await p.evaluate(() => md.finish(false))
    await p.waitForTimeout(800)
    await p.touchscreen.tap(97, 260)
    await p.waitForTimeout(650)
    assert((await state())[0] === 'play')
    assert.equal(errs.length, 0)
    console.log('Touch handoff, cancel, paused rotation, resume and restart passed.')
  } finally {
    await b.close()
  }
})()

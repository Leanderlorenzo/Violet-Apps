const { chromium, webkit } = require('playwright')
const { pathToFileURL } = require('node:url')
const { resolve } = require('node:path')
const assert = require('node:assert/strict')
;(async () => {
  const b = process.argv.includes('wk')
    ? await webkit.launch({ headless: true })
    : await chromium.launch({
        channel: 'chrome',
        headless: true,
        args: ['--enable-gpu', '--ignore-gpu-blocklist'],
      })
  try {
    const p = await b.newPage({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true })
    const errors = []
    p.on('pageerror', (e) => errors.push(e.message))
    await p.addInitScript(() => {
      window.runningMixes = 0
      const Context = window.AudioContext
      window.AudioContext = class extends Context {
        constructor(...args) {
          super(...args)
          window.runningMixes++
          window.soundEngine = this
          this.scheduled = 0
          this.tracks = 0
        }
        createBufferSource() {
          const v = super.createBufferSource(),
            fn = v.start.bind(v)
          v.start = (...args) => {
            if (v.buffer?.sampleRate === 22050 && args[0] > 0) this.scheduled++
            if (v.buffer?.duration >= 84 && v.buffer.numberOfChannels === 2 && v.loop) this.tracks++
            fn(...args)
          }
          return v
        }
      }
    })
    await p.goto(pathToFileURL(resolve('crossfire-test.html')).href)
    await p.waitForFunction(() => window.md?.state.mode === 'intro')
    assert(await p.evaluate(() => md.musicReady), 'Stereo backing did not decode')
    const state = () =>
      p.evaluate(() => [
        md.state.mode,
        soundEngine.state,
        window.runningMixes,
        soundEngine.scheduled,
        md.state.stats.pressure,
        md.state.distance,
        soundEngine.tracks,
      ])
    const button = p.locator('#pause')
    assert(await button.isHidden())
    await p.locator('#help').tap()
    await p.waitForFunction(() => md.state.time > 2)
    const start = await state()
    assert(start[3] > 10)
    assert.equal(start[6], 1)
    await p.getByRole('button', { name: 'Pause game' }).tap()
    await p.waitForFunction(() => soundEngine.state === 'suspended')
    const paused = await state()
    assert.equal(paused[0], 'paused')
    await p.waitForTimeout(180)
    assert.deepEqual(await state(), paused)
    await p.getByRole('button', { name: 'Resume game' }).tap()
    await p.waitForFunction(() => soundEngine.state === 'running' && md.state.mode === 'play')
    await p.waitForFunction((n) => soundEngine.scheduled > n + 7, paused[3])
    const again = await state()
    await p.keyboard.press('p')
    await p.waitForFunction(() => md.state.mode === 'paused')
    await p.touchscreen.tap(322, 594)
    await p.waitForFunction(() => md.state.mode === 'play')
    await p.evaluate(() => md.finish(false))
    assert(await button.isHidden())
    await p.waitForFunction(() => soundEngine.state === 'suspended')
    await p.waitForTimeout(480)
    await p.touchscreen.tap(270, 591)
    await p.waitForFunction((n) => md.state.mode === 'play' && soundEngine.scheduled > n + 16, again[3])
    const restart = await state()
    assert.equal(restart[2], 1)
    assert.equal(restart[4], 1)
    assert.equal(again[6], 1)
    assert.equal(restart[6], 2)
    assert.deepEqual(errors, [])
    console.log('Transport ok', JSON.stringify([start, paused, again, restart]))
  } finally {
    await b.close()
  }
})()

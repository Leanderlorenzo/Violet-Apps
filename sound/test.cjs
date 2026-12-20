// Run with Playwright installed. Local request interception keeps each release
// independent of its source folder while preserving same-origin storage.
const assert = require('node:assert/strict')
const path = require('node:path')
const { chromium, webkit } = require('playwright')
const games = require('./games.json')
const [engine = 'chrome', filter = '.', dist] = process.argv.slice(2)
const landscape = new Set([
  'out-of-office',
  'breakwater',
  'bare-knuckle',
  'ink-circuit',
  'inkfall',
  'knights-of-buda',
  'fog-fight',
])

async function check(browser, id) {
  const wide = landscape.has(id)
  const viewport = wide ? { width: 788, height: 390 } : { width: 390, height: 844 }
  const p = await browser.newPage({ viewport, isMobile: true, hasTouch: true })
  const errors = []
  p.on('pageerror', (e) => errors.push(e.message.slice(0, 135)))
  const url = 'http://localhost/games/' + id + '/index.html'
  const file = dist
    ? path.resolve(dist, 'games', id, 'index.html')
    : path.resolve(__dirname, '..', games[id])
  const button = p.locator('#violet-sound button')
  async function expectSound(on) {
    await p.waitForFunction(
      (on) => document.getElementById('violet-sound')?.dataset.sound === (on ? 'on' : 'off'),
      on,
      { timeout: 3000 },
    )
    assert.equal(await button.getAttribute('aria-pressed'), String(on))
    // Render an actual constant signal, including the saved state applied to
    // a new audio context. No system audio settings or devices are involved.
    const sample = await p.evaluate(async () => {
      const ac = new OfflineAudioContext(1, 3072, 48000)
      const tone = ac.createConstantSource()
      tone.connect(window.violetSound.output(ac))
      tone.start()
      return (await ac.startRendering()).getChannelData(0)[2048]
    })
    assert.ok(Math.abs(sample - Number(on)) < 0.01, 'Unexpected output ' + sample)
  }
  async function tap() {
    const rect = await button.boundingBox()
    assert.ok(rect && rect.width >= 44 && rect.height >= 44)
    assert.ok(
      rect.x >= -1 &&
        rect.y >= -1 &&
        rect.x + rect.width <= viewport.width + 1 &&
        rect.y + rect.height <= viewport.height + 1,
      JSON.stringify(rect),
    )
    await p.touchscreen.tap(rect.x + rect.width / 2, rect.y + rect.height / 2)
  }
  try {
    await p.route('**/*', (r) =>
      r.request().url() === url
        ? r.fulfill({ path: file, contentType: 'text/html;charset=utf-8' })
        : r.abort(),
    )
    await p.goto(url, { waitUntil: 'load' })
    await button.waitFor()
    await expectSound(true)
    await p.evaluate(() => {
      for (const k of ['pointerdown', 'touchstart', 'click'])
        window.addEventListener(k, () => (window.leak = k))
    })
    await tap()
    await expectSound(false)
    assert.equal(await p.evaluate(() => window.leak), undefined)
    await p.reload({ waitUntil: 'load' })
    await button.waitFor()
    await expectSound(false)
    await p.touchscreen.tap(viewport.width * 0.5, viewport.height * 0.5)
    await p.waitForTimeout(250)
    await expectSound(false)
    await tap()
    await expectSound(true)
    await tap()
    await expectSound(false)
    await p.keyboard.press('m')
    await expectSound(true)
    assert.deepEqual(errors, [])
  } finally {
    await p.close()
  }
}
async function run() {
  const browser =
    engine === 'wk'
      ? await webkit.launch()
      : await chromium.launch({ channel: 'chrome', args: ['--enable-gpu', '--ignore-gpu-blocklist'] })
  const selected = Object.keys(games).filter((k) => new RegExp(filter).test(k))
  try {
    assert.ok(selected.length, 'No matching games')
    for (const id of selected) {
      try {
        await check(browser, id)
        console.log(id, 'ok')
      } catch (err) {
        process.exitCode = 1
        console.error(id, 'FAILED', err.message.slice(0, 350))
      }
    }
  } finally {
    await browser.close()
  }
}
run().catch((err) => {
  console.error(err)
  process.exitCode = 1
})

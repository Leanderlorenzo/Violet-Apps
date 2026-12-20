// Exercise the real chase at its regular 120 Hz cadence, using only steering inputs.
const assert = require('node:assert/strict')
const { pathToFileURL } = require('node:url')
const { resolve } = require('node:path')
const { chromium, webkit } = require('playwright')

async function check(engine) {
  const b = await engine.launch(
    engine === chromium ? { channel: 'chrome', args: ['--enable-gpu', '--ignore-gpu-blocklist'] } : {},
  )
  try {
    const p = await b.newPage({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true })
    const errors = []
    p.on('pageerror', (e) => errors.push(e.message))
    p.on('console', (m) => { if (m.type() === 'error') errors.push(m.text().slice(-350)) })
    await p.addInitScript(() => { window.AudioContext = undefined })
    await p.goto(pathToFileURL(resolve('crossfire-test.html')).href + '?mode=endless#capture')
    await p.waitForFunction(() => !!window.md)
    const run = await p.evaluate(() => {
      const gauge = document.getElementById('health')
      md.begin()
      const full = gauge.getAttribute('aria-valuenow')
      let beyond, repaired = false, last = 1
      for (let i = 0; i < 120 * 310 && md.state.mode === 'play'; i++) {
        if (i % 427 === 150) md.press(i % 854 < 427 ? 1 : -1)
        if (i % 427 === 233) md.lift()
        md.advance()
        const s = md.state
        if (s.integrity > last) repaired = true
        last = s.integrity
        if (i % 1200 === 0) md.view(1 / 60)
        if (s.distance > 1900 && !beyond) {
          beyond = { gates: s.stats.gates, health: s.health, mode: s.mode, distance: Math.floor(s.distance) }
          md.pause()
          beyond.saved = +localStorage.getItem('madmax.convoy.distance')
          beyond.pause = document.querySelector('#record').textContent
          md.resume()
        }
      }
      const s = md.state
      const distance = Math.floor(s.distance)
      const record = document.querySelector('#record').textContent
      const empty = gauge.getAttribute('aria-valuenow')
      md.reset()
      md.begin()
      const restored = md.state.health
      // A hands-off retry can survive several cycles of the pursuit.
      for (let i = 0; i < 120 * 300 && md.state.mode === 'play'; i++) md.advance()
      return {
        full, beyond, distance, record, repaired, empty, restored,
        end: s.mode, health: s.health, gates: s.stats.gates,
        retry: Math.floor(md.state.distance), retryMode: md.state.mode,
        saved: +localStorage.getItem('madmax.convoy.distance'),
      }
    })
    console.log(engine.name(), run)
    assert.equal(run.full, '100')
    assert.equal(run.beyond?.mode, 'play')
    assert(run.beyond.health > 0 && run.beyond.health < 1)
    assert.equal(run.beyond.saved, run.beyond.distance)
    assert(run.beyond.pause.includes(String(run.beyond.distance)))
    assert(run.gates > run.beyond.gates && run.repaired)
    assert.equal(run.end, 'end')
    assert.equal(run.health, 0)
    assert.equal(run.empty, '0')
    assert.equal(run.restored, 1)
    assert.equal(run.retryMode, 'end')
    assert(run.retry < run.distance)
    assert.equal(run.saved, run.distance)
    assert.equal(run.record, 'New best  ' + run.distance + ' m')
    await p.reload()
    await p.waitForFunction(() => !!window.md)
    assert.equal(await p.locator('#best').textContent(), 'Best  ' + run.distance + ' m')
    assert.deepEqual(errors, [])
  } finally {
    await b.close()
  }
}
;(async () => {
  for (const engine of [chromium, webkit]) await check(engine)
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})

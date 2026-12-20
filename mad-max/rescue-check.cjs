// Replay the mission using only the regular controls and fixed simulation clock.
const assert = require('node:assert/strict')
const { pathToFileURL } = require('node:url')
const { resolve } = require('node:path')
const { chromium, webkit } = require('playwright')
async function check(engine) {
  const browser = await engine.launch(
    engine === chromium ? { channel: 'chrome', args: ['--enable-gpu', '--ignore-gpu-blocklist'] } : {},
  )
  try {
    const page = await browser.newPage({
      viewport: { width: 390, height: 844 },
      isMobile: true,
      hasTouch: true,
    })
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))
    page.on('console', (m) => {
      if (m.type() === 'error') errors.push(m.text().slice(0, 380))
    })
    await page.goto(pathToFileURL(resolve('crossfire-test.html')).href + '#capture')
    await page.waitForFunction(() => !!window.md)
    await page.evaluate(() => document.fonts.ready)
    assert(await page.locator('#run').isHidden())
    await page.locator('#help').tap()
    await page.waitForFunction(() => getComputedStyle(document.getElementById('objective')).opacity === '1')
    assert.equal((await page.locator('#objective').innerText()).toLowerCase(), 'save the chicks')
    assert(
      await page.evaluate(() => {
        md.view(0)
        const star = md.uni.beacon.value
        const height = star.y
        let low = star.z,
          high = star.z
        for (let i = 0; i < 16; i++) {
          for (let j = 0; j < 16; j++) md.advance()
          md.view(16 / 120)
          if (document.getElementById('bearing').hidden === false || Math.abs(star.y - height) > 0.001)
            throw Error('Beacon lost horizon')
          low = Math.min(low, star.z)
          high = Math.max(high, star.z)
        }
        for (let i = 0; i < 190; i++) md.advance()
        if (document.querySelector('#hud[data-objective]')) throw Error('Distance hidden after launch')
        md.pause()
        return low > 0.24 && high < 0.81 && high - low > 0.15
      }),
    )
    await page.locator('#garage').tap()
    await page.touchscreen.tap(60, 729)
    const wrongWay = await page.evaluate(() => {
      md.press(-1)
      for (let i = 0; i < 246; i++) md.advance()
      md.lift()
      md.view(0)
      const d = md.state.distance
      for (let i = 0; i < 130; i++) md.advance()
      const result = { progress: md.state.distance > d + 5, edge: !document.getElementById('bearing').hidden }
      md.pause()
      return result
    })
    assert.deepEqual(wrongWay, { progress: true, edge: true })
    await page.locator('#garage').tap()
    const result = await page.evaluate(() => {
      md.begin()
      let recovered = false,
        wheel,
        turning = 0,
        wave = 0,
        start = 0
      const gaps = [],
        scores = []
      let phase = '',
        clear = 0
      for (let i = 0; i < 120 * 103 && md.state.mode === 'play'; i++) {
        if (i % 427 === 150) md.press(i % 854 < 427 ? 1 : -1)
        // Release one tick earlier to clear the covered pit after the first pass.
        if (i % 427 === 232) md.lift()
        md.advance()
        const m = md.mission
        if (m.phase !== phase) {
          phase = m.phase
          if (phase === 'clear') clear = md.state.time
          else if (phase === 'chase') {
            if (clear) gaps.push(md.state.time - clear)
            wave = m.wave
          }
        }
        const c = md.police.find((o) => o.blowout)
        if (c && !wheel) {
          wheel = c
          start = c.a
          if (!c.hubLoss || c.wheels.every((w) => w.m.visible)) throw Error('Attached wheel')
          if (!md.scene.children.some((p) => p.name === 'Loose wheel')) throw Error('Missing rolling debris')
        }
        if (wheel?.blowout) turning = Math.max(turning, Math.abs(wheel.a - start))
        if (wheel && !wheel.blowout) {
          if (!wheel.dead && wheel.grip < 1) recovered = true
          wheel = null
        }
        if (i % 120 === 0) {
          md.view(1 / 60)
          const score = parseInt(document.querySelector('#score').textContent)
          if (Math.abs(score - md.state.distance) > 2 || score < scores.at(-1))
            throw Error('Distance not increasing')
          scores.push(score)
          if (md.uni.beacon.value.y !== 0.83) throw Error('Horizon drift')
        }
      }
      const { distance, mode, stats } = md.state
      md.pause()
      const best = +localStorage.getItem('madmax.convoy.distance')
      md.resume()
      return {
        distance: Math.floor(distance),
        best,
        mode,
        wave,
        gaps: gaps.map((x) => +x.toFixed(1)),
        blowouts: stats.blowouts,
        rolls: stats.tripRolls,
        turning,
        recovered,
      }
    })
    console.log(engine.name(), result)
    assert.equal(result.mode, 'play')
    assert(result.distance > 2000 && result.wave > 3 && result.gaps.length >= 3)
    assert(result.gaps.every((t) => t >= 3.5 && t < 5.1))
    assert.equal(result.best, result.distance)
    assert(result.recovered, 'No pursuer recovered with reduced grip')
    assert(result.blowouts > 1 && result.rolls > 0 && result.turning > 0.35)
    assert.deepEqual(errors, [])
  } finally {
    await browser.close()
  }
}
;(async () => {
  for (const engine of [chromium, webkit]) await check(engine)
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})

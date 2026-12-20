// Fixed input route. The camera responds to real overtakes, not a scripted zoom.
const { chromium } = require('playwright')
const { pathToFileURL } = require('node:url')
const { resolve } = require('node:path')
const assert = require('node:assert/strict')

;(async () => {
  const browser = await chromium.launch({
    channel: 'chrome',
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    const page = await browser.newPage({
      viewport: { width: 360, height: 800 },
      isMobile: true,
      hasTouch: true,
    })
    await page.addInitScript(() => {
      window.AudioContext = undefined
    })
    await page.goto(pathToFileURL(resolve('crossfire-test.html')).href + '?mode=endless#capture')
    await page.waitForFunction(() => !!window.md)
    for (const id of ['rig', 'pursuit', 'scout']) {
      const result = await page.evaluate((id) => {
        md.select(md.lineup.findIndex((v) => v[0] === id))
        md.begin()
        const v = md.hero.root.position.clone()
        let last = md.state.zoom,
          change = 0,
          close = 1,
          wide = 0,
          full = 0,
          alone = 0,
          packs = 0,
          empty = 0
        let visible = 0,
          nearby = 0,
          sum = 0,
          samples = 0
        for (let tick = 0; tick < 120 * 130 && md.state.mode === 'play'; tick++) {
          if (tick % 427 === 150) md.press(tick % 854 < 427 ? 1 : -1)
          if (tick % 427 === 233) md.lift()
          md.advance()
          const zoom = md.state.zoom
          change = Math.max(change, Math.abs(zoom - last))
          last = zoom
          if (tick % 60 !== 0) continue
          md.view(0.016)
          const h = md.hero,
            cam = md.camera
          const cars = md.police.filter((c) => !c.dead && Math.hypot(c.x - h.x, c.z - h.z) < 25)
          for (const c of cars) {
            v.set(c.x, c.y + c.height * 0.45, c.z).project(cam)
            if (v.z < 1 && Math.abs(v.x) < 0.96 && Math.abs(v.y) < 0.82) visible++
          }
          nearby += cars.length
          v.set(h.x, h.y + h.height * 0.45, h.z).project(cam)
          if (cam.view?.enabled || Math.abs(v.x) > 0.3 || Math.abs(v.y) > 0.4 || !Number.isFinite(v.z))
            throw Error('Lost vehicle centre')
          samples++
          sum += zoom
          if (cars.length >= 4) {
            packs++
            full += zoom
          }
          if (cars.length <= 1) {
            empty++
            alone += zoom
          }
          wide = Math.max(wide, zoom)
          close = Math.min(close, zoom)
        }
        return {
          id,
          wide,
          close,
          change,
          crowded: full / packs,
          sparse: alone / empty,
          nearby,
          visible,
          avg: sum / samples,
        }
      }, id)
      console.log(JSON.stringify(result))
      assert(result.change < 0.018 && result.wide > 0.8 && result.close < 0.4)
      assert(result.crowded > result.sparse + 0.12)
    }
  } finally {
    await browser.close()
  }
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})

const { chromium } = require('playwright')
;(async () => {
  let browser = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    let page = await browser.newPage({ viewport: { width: 1120, height: 638 }, hasTouch: true })
    page.on('console', (m) => console.log(m.text().slice(0, 200)))
    page.on('pageerror', (e) => console.log(e))
    await page.goto('file://' + __dirname + '/test.html')
    await page.waitForFunction(() => !!window.md, undefined, { timeout: 14000 })
    await page.evaluate(() => {
      window.manual = true
    })
    let sn = async (name) => {
      await page.evaluate(() => md.view(0))
      await page.waitForTimeout(280)
      await page.screenshot({ path: __dirname + '/' + name + '.png' })
    }
    const advance = async (steps = 0, dir = 0) =>
      page.evaluate(
        ([n, k]) => {
          if (k) md.press(k)
          else md.lift()
          for (let i = 0; i < n && md.state.mode === 'play'; i++) {
            md.advance()
            // Advance the camera occlusion fades too, even in fast-forward.
            if (i % 6 === 5) md.view(1 / 20)
          }
          let h = md.hero,
            s = md.state
          let road = md.city.closest(h.x, h.z, h.a),
            lat = md.city.lateral(road, h.x, h.z)
          if (!Number.isFinite(h.x + h.z + h.y + h.a + lat)) throw Error('invalid state')
          return [
            s.mode,
            road.name,
            s.time,
            s.distance,
            h.a,
            s.speed,
            lat,
            s.heat,
            s.health,
            s.stats.traffic,
            s.stats.police,
            s.stats.poles,
            s.stats.walls,
            s.stats.people,
            s.waves,
          ].map((x) => (typeof x === 'number' ? +x.toFixed(2) : x))
        },
        [steps, dir],
      )
    let reset = async (i) =>
      page.evaluate((i) => {
        md.setRun(i)
        md.reset()
        md.begin()
      }, i)
    if (process.argv[2] === 'laps') {
      for (let i = 0; i < 6; i++) {
        await reset(i)
        await sn('level' + i)
        console.log('route', i, await advance(470))
        await sn('level' + i + 'b')
        console.log('route', i, await advance(1350))
        await sn('level' + i + 'c')
        console.log('route', i, await advance(2400))
      }
    } else {
      for (let [i, dir] of [1, 19, 36, 52, 60, 73, 87, 96, 112, 140].flatMap((i) => [
        [i, 1],
        [i, -1],
      ])) {
        await reset(0)
        await advance(i, dir)
        let state = await advance(205 - i)
        console.log(i * dir, state.join(' '))
        if (i === 73 || i === 140) await sn('side' + dir + 'x' + i)
      }
      for (let i = 0; i < 5; i++) {
        await reset(i)
        await advance(55)
        await advance(86, 1)
        console.log('first', await advance(120))
        await advance(77, -1)
        console.log('second', await advance(90))
        await sn('cross' + i)
      }
    }
  } finally {
    await browser.close()
  }
})()

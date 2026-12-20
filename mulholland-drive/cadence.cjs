const { chromium } = require('playwright')
;(async () => {
  const browser = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: [
      '--enable-gpu',
      '--ignore-gpu-blocklist',
      '--disable-background-timer-throttling',
      '--window-size=630,1207',
    ],
  })
  // Play the preview route at fixed simulation steps.
  try {
    const p = await browser.newPage({ viewport: null })
    p.on('pageerror', (m) => console.log('ERROR', m.message))
    p.on('console', (m) => {
      if (m.type() === 'error') console.log(m.text().slice(0, 340))
    })
    const fork = process.argv.includes('crossfire')
    await p.goto('file://' + __dirname + (fork ? '/crossfire-test.html#capture' : '/test.html#capture'))
    await p.waitForFunction(() => !!window.md)
    await p.evaluate(() => document.fonts.ready)
    const size = await p.evaluate(() => [innerWidth, innerHeight])
    console.log('Camera viewport', size)
    if (size[0] !== 630 || size[1] !== 1120) await p.setViewportSize({ width: 630, height: 1120 })
    let controls = fork
      ? [
          [0, -1, 33],
          [329, -1, 40],
          [1119, -1, 8],
          [1474, -1, 8],
          [1550, -1, 8],
          [1695, -1, 8],
          [1917, -1, 8],
          [2235, -1, 8],
          [2514, -1, 8],
          [2590, -1, 8],
          [2704, -1, 8],
          [2780, -1, 8],
          [2978, 1, 8],
          [3138, 1, 8],
          [3538, 1, 8],
          [3614, 1, 8],
          [3697, 1, 8],
          [3773, 1, 8],
        ]
      : require('./routes.json').at(-1).controls
    const output = await p.evaluate((controls) => {
      window.manual = true
      md.reset()
      md.begin()
      const route = new Map()
      for (const [j, k, d] of controls) {
        route.set(2 * j, k)
        route.set(2 * (j + d), 0)
      }
      let was = 0,
        previous = 0,
        log = [],
        poses = []
      let fast = [],
        slow = []
      let maxSlot = 0
      for (let j = 0; j < 120 * 56 && md.state.mode === 'play'; j++) {
        if (route.has(j)) route.get(j) ? md.press(route.get(j)) : md.lift()
        const a = md.hero.action
        const transition = a.transition
        md.advance()
        for (const c of md.police)
          if (!c.dead) {
            maxSlot = Math.max(maxSlot, c.slot)
            if (!Number.isFinite(c.x + c.z + c.v + c.a))
              throw Error('Invalid pursuit position at ' + j + ' slot ' + c.slot)
          }
        if (a.count > was) {
          if (transition && transition.t < 1) throw Error('Interrupted change')
          let gap = j - previous
          if (gap < 50) (a.alternate ? slow : fast).push(gap)
          if (gap > 50) log.push([(j / 120).toFixed(2), a.alternate ? 'alt' : 'auto', a.left + 1])
          previous = j
          was = a.count
        }
        if (!transition && a.transition) poses.push([j, a.transition.change ? 'swap' : 'dip'])
      }
      const s = md.state
      const results = {
        maxSlot,
        time: s.time,
        meters: s.distance,
        stars: s.stats.stars,
        air: s.stats.airDown,
        hits: s.stats.hits,
        changes: s.stats.changes,
        reloads: s.stats.reloads,
        poses,
        log: log.slice(0, 18),
        fast: fast.slice(0, 15),
        slow: slow.slice(0, 15),
      }
      md.reset()
      md.begin()
      if (md.hero.action.transition || md.hero.action.alternate || md.hero.action.count)
        throw Error('Restart did not reset the hands')
      return results
    }, controls)
    console.log(JSON.stringify(output))
    if (!output.changes || !output.reloads || !output.fast.length || !output.slow.length)
      throw Error('Missing action')
  } finally {
    await browser.close()
  }
})()

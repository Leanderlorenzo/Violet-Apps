const { chromium } = require('playwright')
;(async () => {
  let b = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    let p = await b.newPage({ viewport: { width: 1010, height: 620 } })
    p.on('pageerror', (m) => console.log('ERR', m))
    await p.goto('file://' + __dirname + '/test.html')
    await p.waitForFunction(() => !!window.md)
    console.log('Launch, dodge delay, direction, hold, duration, range, walls, crashes, peak yaw')
    const result = await p.evaluate(() => {
      window.manual = true
      let out = []
      let rounds = [
        [0, 0, 0, 0],
        [-1, 0, 0, 0],
        [1, 0, 0, 0],
      ]
      for (let start of [0, -1, 1])
        for (let delay of [0.19, 0.36])
          for (let sign of [-1, 1])
            for (let hold of [0.09, 0.32]) {
              rounds.push([start, delay, sign, hold])
            }
      for (let [start, delay, sign, hold] of rounds) {
        md.reset()
        md.begin()
        let peak = 0,
          h = 0,
          changed = 0
        for (let j = 0; j < 18 * 120 && md.state.mode === 'play'; j++) {
          if (start && j === 0) md.press(start)
          if (j === 66) md.lift()
          if (!changed && md.police.some((c) => c.charge > 0)) {
            changed = j
            h = md.state.camA
          }
          if (changed) {
            if (j === changed + Math.round(120 * delay)) md.press(sign)
            if (j === changed + Math.round(120 * (delay + hold))) md.lift()
            if (!md.state.crash && j < changed + 120) peak = Math.max(peak, Math.abs(md.state.camA - h))
          }
          md.advance()
        }
        let s = md.state
        out.push(
          [
            start,
            delay,
            sign,
            hold,
            +s.time.toFixed(2),
            Math.round(s.distance),
            s.stats.walls,
            s.stats.traffic,
            +peak.toFixed(3),
          ].join(' '),
        )
      }
      return out
    })
    console.log(result.join('\n'))
    const lines = result.map((r) => r.split(' ').map(Number))
    const initial = lines.find((r) => r[0] === -1 && r[1] === 0)
    const clear = lines.find((r) => r[0] === -1 && r[1] === 0.36 && r[2] === 1 && r[3] === 0.09)
    if (!(initial[4] === 18 && clear[4] === 18)) throw Error('The patrol or lane-change scenario has changed')
  } finally {
    await b.close()
  }
})()

const { chromium } = require('playwright')
;(async () => {
  const b = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    const p = await b.newPage({ viewport: { width: 450, height: 800 } })
    p.on('pageerror', (e) => console.log('ERROR', e.message))
    await p.goto('file://' + __dirname + '/test.html#capture')
    await p.waitForFunction(() => !!window.md)
    await p.evaluate(() => {
      window.manual = true
    })
    for (const [n, k] of [
      [0, 0],
      [0, -1],
      [0, 1],
      [1, 0],
      [2, 0],
      [3, 0],
      [4, 0],
      [5, 0],
    ]) {
      const rec = await p.evaluate(
        ([n, k]) => {
          md.setRun(n)
          md.reset()
          md.begin()
          let rows = [],
            ram = 0,
            prev = '',
            peak = 0,
            warn = 0
          if (k) md.press(k)
          for (let j = 0; j < 120 * 95 && md.state.mode === 'play'; j++) {
            if (j === 66) md.lift()
            md.advance()
            let s = md.state
            let cur = md.police.map((c) => c.cut?.phase || '-').join('/')
            if (s.stopped > 0.2 && !warn) warn = s.time
            if (s.stats.rams !== ram || cur !== prev) {
              let h = md.hero,
                road = md.roadFrame(h.x, h.z, s.drive)
              const f = (v) => Math.round(v * 10) / 10
              const offset = (o) =>
                [
                  f((o.x - h.x) * Math.sin(s.drive) - (o.z - h.z) * Math.cos(s.drive)),
                  f((o.x - h.x) * Math.cos(s.drive) + (o.z - h.z) * Math.sin(s.drive)),
                  f(o.v),
                  f(o.stun || 0),
                  o.hp || 0,
                ].join(' ')
              rows.push(
                [
                  f(s.time),
                  f(s.distance),
                  s.stats.rams,
                  cur,
                  'lane',
                  f(road?.l),
                  '|',
                  ...md.police.map(offset),
                  '|',
                  md.police.map((c) => c.cut?.side || '-').join('/'),
                ].join(' '),
              )
            }
            ram = s.stats.rams
            prev = cur
            peak = Math.max(peak, s.stopped)
          }
          const s = md.state
          return [
            rows,
            'RUN ' +
              [
                n,
                k,
                Math.round(s.time),
                Math.round(s.distance),
                s.stats.rams,
                Math.round(warn),
                peak.toFixed(2),
                s.mode,
              ].join(' '),
          ]
        },
        [n, k],
      )
      console.log(rec[0].join('\n'))
      console.log(rec[1])
    }
  } finally {
    await b.close()
  }
})()

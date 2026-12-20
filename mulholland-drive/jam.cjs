const { chromium } = require('playwright')
const assert = require('node:assert/strict')
;(async () => {
  const browser = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    const p = await browser.newPage({ viewport: { width: 450, height: 800 } })
    const err = []
    p.on('pageerror', (e) => err.push(e.message))
    await p.goto('file://' + __dirname + '/test.html#capture')
    await p.waitForFunction(() => !!window.md)
    await p.evaluate(() => {
      window.manual = true
      window.fresh = (n = 0) => {
        md.setRun(n)
        md.reset()
        md.begin()
      }
      window.pin = () => {
        let c = md.police[0],
          h = md.hero
        const d = c.L + h.L - 0.25
        Object.assign(c, {
          x: h.x + d * Math.sin(h.a),
          z: h.z - d * Math.cos(h.a),
          a: h.a,
          v: 0,
          cut: {
            direction: h.a,
            phase: 'brake',
            line: h.x * Math.cos(h.a) + h.z * Math.sin(h.a),
            age: 0,
            time: 0,
          },
          stun: 0,
          cool: 0,
        })
      }
      window.row = () => {
        const s = md.state
        return [
          s.time,
          s.distance,
          s.speed,
          s.progress,
          s.stopped,
          s.stats.rams,
          ...md.police.map((c) => c.cut?.phase || '-'),
          s.mode,
        ]
          .map((a) => (typeof a === 'number' ? Math.round(a * 10) / 10 : a))
          .join(' ')
      }
    })
    const trials = []
    for (let [name, n, start, jam, steer] of [
      ['stuck', 0, 0, true, 0],
      ['escape', 0, 0, true, 1],
      ['straight', 0, 0, false, 0],
      ['left', 0, -1, false, 0],
      ['right', 0, 1, false, 0],
      ['ocean', 1, 0, false, 0],
      ['hollywood', 2, 0, false, 0],
      ['rescue', 2, 0, false, 1],
    ]) {
      const trial = await p.evaluate(
        ({ name, n, start, jam, steer }) => {
          fresh(n)
          if (jam) pin()
          if (start) md.press(start)
          const rows = []
          let turn = -1200,
            peak = 0,
            firstHit = 0,
            approach = '',
            contact = '',
            warn = false,
            latched = false
          for (let i = 0; i < (jam ? 6 : 45) * 120 && md.state.mode === 'play'; i++) {
            if (i === 66) md.lift()
            if (steer && turn < 0 && md.state.stopped > 0.54) {
              md.press(steer)
              turn = i
            }
            if (i === turn + 9) md.lift()
            md.advance()
            let s = md.state,
              k = md.police.map((c) => c.cut?.phase || '-').join(',')
            peak = Math.max(peak, s.stopped)
            if (s.stats.rams && !firstHit) firstHit = s.time
            if (
              i % 240 === 0 ||
              k !== approach ||
              (s.stopped > 0 && i % 30 === 0) ||
              s.mode !== 'play' ||
              s.stats.rams !== contact
            )
              rows.push(row())
            approach = k
            contact = s.stats.rams
            if (document.getElementById('status').textContent === 'Steer out') warn = true
            if (s.crash) latched = true
          }
          let s = md.state
          md.view(1 / 60)
          return {
            name,
            rows,
            mode: s.mode,
            time: s.time,
            ram: s.stats.rams,
            firstHit,
            peak,
            distance: s.distance,
            warn,
            latched,
            turn,
          }
        },
        { name, n, start, jam, steer },
      )
      if (jam) await p.waitForTimeout(380)
      if (jam) await p.screenshot({ path: 'jam-' + name + '.png' })
      console.log(trial.rows.join('\n'))
      delete trial.rows
      trials.push(trial)
      console.log(JSON.stringify(trial))
    }
    assert.deepEqual(err, [])
    assert(trials[0].warn && trials[0].mode === 'end' && trials[0].time > 2.78 && trials[0].time < 4)
    assert(trials[1].warn && trials[1].mode === 'play' && trials[1].distance > 12 && !trials[1].latched)
    assert(trials.some((t) => t.ram >= 1 && t.time > t.firstHit + 2))
    const free = trials.find((t) => t.name === 'rescue'),
      blocked = trials.find((t) => t.name === 'hollywood')
    assert(blocked.warn && blocked.mode === 'end' && blocked.time > blocked.firstHit + 3)
    assert(
      free.warn && free.turn > 0 && free.ram > 0 && free.distance > blocked.distance + 100 && !free.latched,
    )
  } finally {
    await browser.close()
  }
})()

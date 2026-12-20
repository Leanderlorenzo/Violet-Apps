const { chromium } = require('playwright')
const assert = require('node:assert/strict')
;(async () => {
  const b = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    let p = await b.newPage({ viewport: { width: 1344, height: 776 } })
    let err = []
    p.on('pageerror', (e) => err.push(e.message))
    p.on('console', (m) => {
      if (m.type() === 'error') err.push(m.text().slice(0, 150))
    })
    await p.goto('file://' + __dirname + '/test.html')
    await p.waitForFunction(() => !!window.md)
    await p.evaluate(() => {
      window.manual = true
      window.resetDrive = () => {
        md.setRun(0)
        md.reset()
        md.begin()
      }
    })
    console.log(
      'ms / road / max yaw speed / max frame displacement / wall count / ending yaw / slide count / state',
    )
    let summary = await p.evaluate(() => {
      let res = []
      for (let side of [-1, 1])
        for (let frames of [1, 23, 36, 50, 59, 68, 76, 86, 97, 110, 128]) {
          resetDrive()
          md.press(side)
          let rate = 0,
            jump = 0,
            maxRotation = 0,
            drift = 0
          for (let j = 0; j < 428; j++) {
            if (j === frames) md.lift()
            let { camA, heading } = md.state,
              { x, z } = md.hero
            md.advance()
            rate = Math.max(rate, Math.abs(md.state.camA - camA) * 120)
            maxRotation = Math.max(maxRotation, Math.abs(md.state.camA - 0.94))
            jump = Math.max(jump, Math.hypot(md.hero.x - x, md.hero.z - z))
          }
          let s = md.state
          res.push([
            Math.round((side * frames * 1000) / 120),
            md.city.closest(md.hero.x, md.hero.z).name,
            +rate.toFixed(2),
            +jump.toFixed(3),
            s.stats.walls,
            +s.drive.toFixed(2),
            s.stats.slides,
            s.mode,
            +maxRotation.toFixed(2),
          ])
        }
      return res
    })
    for (let s of summary) console.log(s.join(' '))
    assert(summary.every((s) => s[2] <= 1.37 && s[3] < 0.38))
    let check = await p.evaluate(() => {
      function remove() {
        md.traffic.splice(0).forEach((c) => c.root.removeFromParent())
        md.police.splice(0).forEach((c) => c.root.removeFromParent())
      }
      function direct(type, d, speed, turn) {
        resetDrive()
        remove()
        let h = md.hero
        md.setPose(h.x, h.z, h.a, 11)
        let c = md.car(type, 0x707070)
        Object.assign(c, {
          x: h.x + d * Math.sin(h.a),
          z: h.z - d * Math.cos(h.a),
          a: h.a + turn,
          v: speed,
          hp: 3,
          cool: 0,
          stun: 0,
        })
        md.collision(c)
        let { health, crash } = md.state
        if (crash) for (let i = 0; i < 115; i++) md.advance()
        return [type, health, !!crash, md.state.mode, c.dead || 0]
      }
      let tests = [
        direct('sedan', 4.6, 8, Math.PI),
        direct('police', 4.7, 1, 0),
        direct('police', -4.7, 11.99, 0),
        direct('police', -4.7, 18.1, 0),
      ]
      return tests
    })
    console.log('contacts', check)
    assert.deepEqual(
      check.map((r) => r[1]),
      [100, 100, 100, 100],
    )
    assert.equal(check[3][3], 'play')
    let free = await p.evaluate(() => {
      resetDrive()
      md.police.splice(0).forEach((c) => c.root.removeFromParent())
      let turn = 0,
        maxHeadingStep = 0,
        jump = 0
      for (let i = 0; i < 5400; i++) {
        if (i % 197 === 0) md.press(turn++ % 2 ? 1 : -1)
        if (i % 197 === 137) md.lift()
        let { heading } = md.state,
          { x, z } = md.hero
        md.advance()
        maxHeadingStep = Math.max(maxHeadingStep, Math.abs(md.state.heading - heading))
        jump = Math.max(jump, Math.hypot(md.hero.x - x, md.hero.z - z))
      }
      return [md.state.mode, md.state.health, md.state.stats, md.state.distance, maxHeadingStep, jump]
    })
    console.log('civilian only', free)
    assert.equal(free[0], 'play')
    assert.equal(free[1], 100)
    assert(free[2].walls >= 1)
    console.log('errors', err)
    assert.equal(err.length, 0)
  } finally {
    await b.close()
  }
})()

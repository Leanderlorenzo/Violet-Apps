const { chromium } = require('playwright')
const assert = require('node:assert/strict')
;(async () => {
  const b = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-gpu', '--ignore-gpu-blocklist', '--disable-background-timer-throttling'],
  })
  try {
    const p = await b.newPage({ viewport: { width: 490, height: 875 }, hasTouch: true })
    const errors = []
    p.on('console', (e) => {
      if (e.type() === 'error') {
        errors.push(e.text().slice(0, 840))
        console.log(errors.at(-1))
      }
    })
    p.on('pageerror', (e) => {
      errors.push(e.stack.slice(0, 460))
      console.log(errors.at(-1))
    })
    for (const edition of ['crossfire-test', 'test']) {
      await p.goto('file://' + __dirname + '/' + edition + '.html#capture')
      await p.waitForFunction(() => !!window.md, null, { timeout: 9000 })
      await p.evaluate(() => {
        window.manual = true
        md.setRun(0)
        md.reset()
        md.begin()
        md.press(-1)
      })
      let snapshots = 0
      for (let n = 0; n < 30; n++) {
        let note = await p.evaluate(() => {
          let name = ''
          if (!window.captures) window.captures = {}
          function shoot(id) {
            if (!captures[id]) {
              name = id
              captures[id] = true
            }
          }
          for (let n = 0; n < 120 * 8 && md.state.mode === 'play'; n++) {
            if (md.state.time >= 0.55) md.lift()
            const before = { ...md.state.stats }
            md.advance()
            const s = md.state,
              a = md.hero.action,
              c = md.police.find((c) => c.flip)
            if (s.time >= 0.59) shoot('turn')
            if (s.stats.horns > before.horns) shoot('horn')
            if (s.stats.shots >= 2 && s.stats.shots > before.shots) shoot('flash')
            if (s.stats.hits >= 2 && s.stats.hits > before.hits) shoot('mark')
            if (a?.age > 0.07 && s.stats.hits > 3) shoot('fade')
            if (md.police.some((c) => c.stage === 2 && !c.dead)) shoot('dent')
            if (c?.flip.age > 0.33 && c.flip.age < 0.38) shoot('start-roll')
            if (c?.flip.age > 0.54 && c.flip.age < 0.59) shoot('air')
            if (c?.flip.age > 0.89 && c.flip.age < 0.98) shoot('land')
            if (s.time > 14) shoot('long')
            if (name) break
          }
          md.view(1 / 60)
          const s = md.state
          return [
            name,
            s.time.toFixed(2),
            s.mode,
            Math.round(s.distance),
            s.stats.shots,
            s.stats.hits,
            s.stats.police,
            s.stats.rollovers,
            s.stats.horns,
            s.stats.rams,
          ]
        })
        console.log(edition, note.join(' '))
        if (note[0] && snapshots++ < 15) {
          await p.waitForTimeout(120)
          await p.evaluate(() => md.view(0))
          await p.screenshot({ path: edition + '-' + note[0] + '.png' })
        }
        if (note[2] !== 'play' || Number(note[1]) > 62) break
      }
      console.log('errors', errors.length)
    }
    assert.equal(errors.length, 0)
  } finally {
    await b.close()
  }
})()

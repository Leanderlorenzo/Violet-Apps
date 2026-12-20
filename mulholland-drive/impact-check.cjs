const { chromium, webkit } = require('playwright')
const assert = require('node:assert/strict')
const { pathToFileURL } = require('node:url')
;(async () => {
  for (const engine of [chromium, webkit]) {
    const b = await engine.launch(
      engine === webkit ? {} : { channel: 'chrome', args: ['--enable-gpu', '--ignore-gpu-blocklist'] },
    )
    try {
      const p = await b.newPage({
        viewport: { width: 390, height: 844 },
        isMobile: true,
        hasTouch: true,
        offline: engine === chromium,
      })
      await p.route(/^https?:/, (r) => r.abort())
      const errors = []
      p.on('pageerror', (e) => errors.push(e.message))
      p.on('console', (m) => {
        if (m.type() === 'error') errors.push(m.text().slice(-180))
      })
      await p.goto(pathToFileURL('crossfire-test.html') + '#capture')
      await p.waitForFunction(() => !!window.md)
      const info = await p.evaluate(async () => {
        window.manual = true
        md.setRun(0)
        md.reset()
        const a = await md.radioReady
        return [a?.duration, a?.numberOfChannels]
      })
      assert(info[0] >= 120 && info[0] < 120.2)
      assert.equal(info[1], 2)
      await p.touchscreen.tap(110, 622)
      await p.waitForFunction(() => md.onAir())
      const result = await p.evaluate(() => {
        const h = md.hero
        const parts = () =>
          md.scene.children.filter((m) => m.name === 'Loose wheel' || m.name === 'Torn metal')
        const clean = () =>
          !parts().length &&
          [h, ...md.police, ...md.traffic].every(
            (c) => !c.missing?.size && c.shell.geometry === c.geo && c.wheels.every((w) => w.visible),
          )
        const start = () => {
          md.reset()
          md.begin()
        }
        start()
        // A stationary disabled cruiser across the player's left bumper.
        const c = md.police[0]
        md.setPose(h.x, h.z, 0, 18)
        for (const [i, t] of [...md.police, ...md.traffic].entries()) {
          t.x = h.x + 9 + i * 6
          t.z = h.z
        }
        Object.assign(c, { x: h.x - 0.52, z: h.z - c.L - h.L + 0.73, v: 0, a: 0 })
        md.wreck(c)
        c.rv = 0
        const from = parts().map((m) => m.position.clone())
        md.aftershocks(1 / 120)
        const depth = md.overlap(c, h)?.[2] || 0
        const contact = [depth, c.dz, c.rv, md.state.stats.rebounds, md.state.stats.confirmations]
        for (let j = 0; j < 15; j++) md.aftershocks(1 / 120)
        const moved = parts().filter((m, i) => from[i] && m.position.distanceTo(from[i]) > 0.1).length
        const split =
          c.shell.geometry !== c.geo &&
          c.missing.size > 1 &&
          c.wheels.some((w) => !w.visible) &&
          parts().some((m) => m.name === 'Loose wheel')
        start()
        const restored = clean()
        const a = md.people[0]
        a.x = h.x + 2.44 * Math.sin(h.a)
        a.z = h.z - 2.44 * Math.cos(h.a)
        for (let i = 0; i < 29; i++) md.advance()
        md.view(1 / 60)
        const spray = md.scene.getObjectByName('Impact spray')
        const count = spray.count
        const positions = spray.instanceMatrix.array.slice()
        for (let i = 0; i < 10; i++) md.advance()
        md.view(1 / 60)
        const flowed = positions.some((v, i) => v !== spray.instanceMatrix.array[i])
        start()
        const cleared = spray.count === 0
        md.press(-1)
        let peak = 0,
          first = false,
          confirm = 0
        for (let i = 0; i < 780; i++) {
          if (i === 66) md.lift()
          md.advance()
          if (i % 15 === 0) md.view(1 / 60)
          if (md.state.stats.confirmations > confirm) {
            const mark = h.action.mark
            if (!mark?.down || !mark.car.dead || mark.car.type !== 'police')
              throw Error('Unexpected confirmation')
            confirm++
          }
          const loose = parts()
          if (loose.some((m) => !Number.isFinite(m.position.lengthSq() + m.quaternion.lengthSq())))
            throw Error('Invalid debris pose')
          peak = Math.max(peak, loose.length)
          if (md.state.stats.hits > 0 && !confirm) first = true
        }
        const { glass, ricochets, pieces } = md.state.stats
        start()
        return {
          contact,
          moved,
          split,
          restored,
          count,
          flowed,
          cleared,
          peak,
          first,
          confirm,
          glass,
          ricochets,
          pieces,
          fresh: clean(),
        }
      })
      console.log(engine.name(), JSON.stringify(result))
      const [depth, v, spin, hits, markers] = result.contact
      assert(depth < 0.003 && v < -1 && Math.abs(spin) > 0.05 && hits === 1 && markers === 0)
      assert(result.split && result.moved >= 6 && result.restored)
      assert(result.flowed && result.count > 20 && result.count <= 192 && result.cleared)
      assert(result.peak <= 52 && result.pieces > 15 && result.glass && result.ricochets)
      assert(result.first && result.confirm && result.fresh)
      assert.deepEqual(errors, [])
    } finally {
      await b.close()
    }
  }
})()

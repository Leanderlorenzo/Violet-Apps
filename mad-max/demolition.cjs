// Exercise real chase bodies with controlled contacts that a steering replay
// cannot reliably reproduce. The last test drives with normal inputs only.
const { chromium, webkit } = require('playwright')
const { pathToFileURL } = require('node:url')
const { resolve } = require('node:path')
const controls = require('./controls.cjs')
;(async () => {
  const wk = process.argv.includes('wk')
  const browser = wk
    ? await webkit.launch()
    : await chromium.launch({ channel: 'chrome', args: ['--enable-gpu', '--ignore-gpu-blocklist'] })
  try {
    const page = await browser.newPage({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      isMobile: true,
    })
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))
    page.on('console', (m) => {
      if (m.type() === 'error') errors.push(m.text().slice(0, 240))
    })
    await page.addInitScript(() => {
      window.AudioContext = undefined
    })
    await page.goto(pathToFileURL(resolve('crossfire-test.html')).href + '?mode=endless#capture')
    await page.waitForFunction(() => window.md)
    const report = await page.evaluate((controls) => {
      const check = (ok, msg) => {
        if (!ok) throw Error(msg)
      }
      const m = window.md
      const select = (id) => m.select(m.lineup.findIndex(([i]) => i === id))
      const advance = (n) => {
        for (let j = 0; j < n; j++) m.advance()
      }
      select('doof')
      const stage = m.hero.root.getObjectByName('Stage swivel')
      const guitar = m.hero.root.getObjectByName('Ivory electric')
      m.idle(0.55)
      const chord = guitar.rotation.z
      m.idle(0.31)
      check(Math.abs(chord - guitar.rotation.z) > 0.025 && !stage.rotation.y, 'Guitar pose')
      m.begin()
      advance(110)
      m.view(0.016)
      check(stage.rotation.y > 0.82 && stage.rotation.y < 2 && m.police.length === 0, 'Stage not turning')
      advance(125)
      m.view(0.016)
      check(Math.abs(stage.rotation.y - Math.PI) < 0.001, 'Stage must face rear')
      // Verify the contact solver once the award has already been consumed,
      // at speeds below impact sound threshold and after tumble time expires.
      select('rock')
      m.begin()
      advance(240)
      const h = m.hero,
        wreck = m.police.find((c) => c.rear)
      check(wreck, 'No articulated enemy')
      Object.assign(h, { x: 0, z: 0, a: 0, dx: 0, dz: -2, yawRate: 0 })
      Object.assign(wreck, {
        x: 0,
        z: 0,
        a: 0,
        tow: 0,
        dx: 0,
        dz: 0,
        dead: 0.00001,
        spin: 0,
        clearance: 0,
        rebound: -1,
        touched: new Set([h]),
      })
      m.trailer(wreck, 0)
      const hitch = wreck.rear.z
      wreck.z = -hitch - wreck.rear.L - h.L + 0.14
      m.trailer(wreck, 0)
      const bodies = [h, wreck, wreck.rear]
      const depth = (a, b) => m.overlap(a, b)?.depth || 0
      check(depth(h, wreck.rear) > 0.1, 'Fixture out of range')
      let peak = 0
      for (let i = 0; i < 160; i++) {
        h.dz = -2
        h.z += h.dz / 120
        wreck.dz *= 0.94
        wreck.z += wreck.dz / 120
        m.trailer(wreck, 0)
        m.solve(bodies)
        peak = Math.max(peak, depth(h, wreck.rear))
        check(h.z > wreck.rear.z && Math.abs(wreck.rear.z - wreck.z - hitch) < 0.001, 'Detached trailer')
      }
      check(peak < 0.005 && wreck.dz < -0.5, 'Sustained contact failed')
      const sliding = wreck.dz
      // Check a direct high-speed ram and a second hit against a cooling shell.
      for (const cooldown of [0, 0.09]) {
        Object.assign(h, { z: 0, x: 0.28, dx: 0, dz: -29 })
        Object.assign(wreck, {
          z: -wreck.L - h.L + 0.179,
          x: 0,
          dx: 0,
          dz: 0,
          spin: 0,
          rebound: cooldown,
        })
        m.trailer(wreck, 0)
        m.solve([h, wreck])
        check(depth(h, wreck) < 0.005 && wreck.dz < -1 && h.dz > -28, 'Wreck passed through')
      }
      // Measure all contacts in a real run, including the moving trailer.
      select('rig')
      const keys = new Map()
      for (const [at, d, n] of controls) {
        keys.set(at * 2, d)
        keys.set((at + n) * 2, 0)
      }
      m.begin()
      let pair = '',
        maxDepth = 0,
        near = 0,
        visible = 0,
        wheel = 0,
        panels = 0,
        rider = 0
      const count = (name) => m.scene.children.filter((c) => c.visible && c.name === name).length
      const seen = new Map()
      const lofted = new Set(),
        landed = new Set()
      let cliffMatrix,
        firstWall,
        firstWhirl,
        high = 0
      const sampled = new Set()
      const lessMotion = matchMedia('(prefers-reduced-motion: reduce)').matches
      for (let i = 0; i < 26 * 120 && m.state.mode === 'play'; i++) {
        if (keys.has(i)) keys.get(i) ? m.press(keys.get(i)) : m.lift()
        m.advance()
        if (i % 23 === 0) {
          m.view(5 / 120)
          const wall = m.scene.getObjectByName('Sandstone')
          const whirl = m.scene.getObjectByName('Fire whirl')
          if (wall.visible) {
            firstWall ??= m.uni.reveal.value.x
            const matrix = wall.instanceMatrix.array
            cliffMatrix ??= matrix.slice(0, 16)
            check(
              cliffMatrix.every((v, i) => v === matrix[i]),
              'Canyon moved during approach',
            )
          }
          if (whirl.visible) firstWhirl ??= m.uni.reveal.value.y
          for (const c of m.police)
            if (c.whirled) {
              lofted.add(c.rank)
              high = Math.max(high, c.clearance)
              if (c.landed) landed.add(c.rank)
            }
          for (const cue of m.feedback.children) {
            if (!cue.visible) {
              seen.delete(cue)
              continue
            }
            const { gold, stroke } = cue.material.uniforms
            if (gold.value) visible++
            const label = gold.value ? 'gold' : 'white'
            const { x: gap, y: span, z: width, w: alpha } = stroke.value
            check(
              span > 0 && width > 0 && width < 3 && gap > 2 && alpha >= 0 && alpha <= 1,
              'Marker size or opacity',
            )
            if (seen.get(cue) > gap + 0.5) sampled.add(label + ' snap')
            if (alpha < 0.8) sampled.add(label + ' fade')
            seen.set(cue, gap)
          }
          wheel = Math.max(wheel, count('Loose wheel'))
          panels = Math.max(panels, count('Torn metal'))
          rider += m.police.filter((c) => c.riderOut && !c.rider.g.visible).length
          check(wheel <= 64 && count('Torn metal') + count('Loose wheel') <= 64, 'Fragment budget')
          check(!m.uni.gust.value && (m.state.time >= 8 || !m.uni.gale.value), 'Early storm')
        }
        const all = [m.hero, ...m.police].flatMap((c) => (c.rear ? [c, c.rear] : [c]))
        for (let j = 0; j < all.length; j++)
          for (let k = j + 1; k < all.length; k++) {
            const a = all[j],
              b = all[k],
              A = a.owner || a,
              B = b.owner || b
            if (A === B || (A.dead && A.clearance > B.height) || (B.dead && B.clearance > A.height)) continue
            const d = depth(a, b)
            if (d > 0) {
              near++
              if (d > maxDepth) {
                pair = [
                  i,
                  A.id,
                  !!a.owner,
                  A.dead,
                  B.id,
                  !!b.owner,
                  B.dead,
                  B.age,
                  Math.round(B.z - m.hero.z),
                  Math.round(A.z - m.hero.z),
                ]
                maxDepth = d
              }
            }
          }
        check(Number.isFinite(m.hero.x + m.hero.z + m.state.health), 'Nonfinite physics')
      }
      const { stats: s } = m.state
      check(maxDepth < 0.01, 'Hull overlap ' + maxDepth + ' for ' + JSON.stringify(pair))
      for (const key of ['white', 'gold']) {
        check(sampled.has(key + ' fade'), 'Missing fade on ' + key)
        if (!lessMotion) check(sampled.has(key + ' snap'), 'Missing snap on ' + key)
      }
      check(firstWall < 0.08 && firstWhirl < 0.08, 'Abrupt reveal on the horizon')
      check(high > 6 && lofted.size > 0 && landed.size === lofted.size, 'Incomplete vehicle flight')
      const result = {
        peak,
        sliding,
        maxDepth,
        near,
        wheel,
        panels,
        visible,
        rider,
        high,
        firstWall,
        firstWhirl,
        stats: s,
      }
      check(
        visible && rider && wheel && panels > 6 && s.ricochets > 0 && s.confirmations >= 2,
        'Missed effects ' + JSON.stringify(result),
      )
      select('doof')
      check(
        !m.feedback.children.some((cue) => cue.visible) && !count('Torn metal') && !count('Loose wheel'),
        'Debris survived reset',
      )
      return result
    }, controls)
    if (errors.length) throw Error(errors[0])
    console.log(wk ? 'WebKit' : 'Chrome', report)
  } finally {
    await browser.close()
  }
})().catch((e) => {
  console.error(e.stack.slice(0, 840))
  process.exitCode = 1
})

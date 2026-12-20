// Check the two new trucks, a hit and a clean dodge using only the regular controls and fixed simulation clock.
const assert = require('node:assert/strict')
const { pathToFileURL } = require('node:url')
const { resolve } = require('node:path')
const { chromium, webkit } = require('playwright')
async function check(engine) {
  const browser = await engine.launch(
    engine === chromium ? { channel: 'chrome', args: ['--enable-gpu', '--ignore-gpu-blocklist'] } : {},
  )
  try {
    const page = await browser.newPage({
      viewport: { width: 390, height: 844 },
      isMobile: true,
      hasTouch: true,
    })
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))
    page.on('console', (m) => {
      if (m.type() === 'error') errors.push(m.text().slice(0, 380))
    })
    await page.goto(pathToFileURL(resolve('crossfire-test.html')).href + '#capture')
    await page.waitForFunction(() => !!window.md)
    await page.evaluate(() => document.fonts.ready)

    const selected = []
    for (let i = 0; i < 9; i++) {
      selected.push((await page.locator('#vehicle').innerText()).toLowerCase())
      await page.locator('#next').tap()
    }
    assert.deepEqual(selected, [
      'war rig',
      'jawbreaker',
      'bristleback',
      'doof wagon',
      'gigahorse',
      'plymouth rock',
      'nux car',
      'bigfoot',
      'polecat',
    ])
    const results = await page.evaluate(() => {
      const jaw = md.lineup.findIndex(([id]) => id === 'jaw')
      // The heavier rig meets the first fire whirl after the nitro burst.
      md.select(0)
      md.begin()

      let peak = 0,
        spin = 0,
        seen = false,
        plunge = 0,
        enemyGone = false,
        refraction = false,
        tumble = false
      let surgeTicks = 0,
        topSpeed = 0,
        rockResponse = false
      const cans = new Map()
      let minY = Infinity,
        maxY = -Infinity,
        lens = 0,
        portCount = 0
      let hidden = false,
        opening = false,
        exposed = false,
        rearStrike = false
      for (let i = 0; i < 5900 && md.state.mode === 'play'; i++) {
        md.advance()
        const h = md.hero
        if (!h.flight) {
          minY = Math.min(minY, h.y)
          maxY = Math.max(maxY, h.y)
        }
        if (h.strike?.cause === 'rock' && h.strike.rear) rearStrike = true
        if (md.state.stats.pickups === 1 && h.nitro > 0) {
          surgeTicks++
          topSpeed = Math.max(topSpeed, h.v)
        }
        if (h.strike?.cause === 'rock' && h.strike.age < 0.03 && Math.abs(h.impactRoll) > 0.01)
          rockResponse = true
        peak = Math.max(peak, h.clearance)
        spin = Math.max(spin, Math.abs(h.rollAir))
        for (const c of md.police) {
          if (c.pin && !c.pin.wrecked) {
            plunge = Math.max(plunge, c.pin.drop)
            if (c.pin.hit && !c.root.visible) enemyGone = true
          }
        }
        for (const p of md.petrol.pieces) {
          if (!p.m.visible) continue
          refraction ||= p.flash.visible
          const q = cans.get(p)
          if (!q || p.age < q.age) cans.set(p, { age: p.age, rotation: p.m.quaternion.clone() })
          else if (q.rotation.angleTo(p.m.quaternion) > 0.8) tumble = true
        }
        if (i % 14 === 0) {
          md.view(14 / 120)
          if (h.nitro > 2) {
            lens = Math.max(lens, md.camera.fov)
            const jets = h.shell.children.filter((o) => o.name === 'Exhaust flame' && o.visible)
            portCount = Math.max(
              portCount,
              jets.filter((j, i) => j.position.toArray().every((x, k) => x === h.ports[i].p[k])).length,
            )
          }
          if (md.scene.getObjectByName('Ridge rider')) throw Error('Unexpected canyon flyover')
          if (md.ravine.walls.length) seen = true
        }
      }
      const { caught, chrome, pickups, salutes, snags, rows } = md.state.stats
      const grounded = !md.hero.flight && md.hero.clearance === 0
      md.select(0)
      md.begin()
      let tailLag = false,
        fall = 0
      for (let i = 0; i < 1200 && md.state.mode === 'play'; i++) {
        if (i === 710) {
          hidden = !!md.traps.pit && md.uni.breach.value.z === 0
          md.press(1)
        }
        if (i === 749) md.lift()
        md.advance()
        const h = md.hero
        if (h.pin) {
          const wave = md.uni.breach.value.z
          if (wave > 0 && wave < 1) opening = true
          if (wave === 1) exposed = true
          if (h.pin.drop > 1 && h.rear.slope > h.slope + 0.1) tailLag = true
          fall = Math.max(fall, h.pin.drop)
        }
        if (i % 6 === 0) md.view(0.05)
      }
      const fatal =
        md.state.mode === 'end' && md.state.health === 0 && md.hero.pin?.hit && md.state.stats.impaled === 1
      md.select(jaw)
      md.begin()
      const fresh =
        !md.traps.pit &&
        !md.scene.getObjectByName('Sunken basin').visible &&
        md.hero.nitro === 0 &&
        !md.hero.pin &&
        !md.hero.flight &&
        !md.petrol.pieces.some((p) => p.m.visible)
      return {
        rows,
        surgeTicks,
        heightRange: maxY - minY,
        lens,
        portCount,
        hidden,
        opening,
        exposed,
        rearStrike,
        topSpeed,
        rockResponse,
        caught,
        chrome,
        pickups,
        salutes,
        snags,
        plunge,
        enemyGone,
        refraction,
        tumble,
        peak,
        spin,
        grounded,
        seen,
        tailLag,
        fall,
        fatal,
        fresh,
      }
    })
    console.log(engine.name(), results)
    assert.equal(results.surgeTicks, 4 * 120)
    assert(results.heightRange > 10 && results.lens > 73 && results.portCount === 4)
    assert(results.hidden && results.opening && results.exposed && results.rearStrike)
    assert(results.topSpeed > 42 && results.rockResponse && results.rows >= 2)
    assert(results.caught && results.chrome && results.pickups && results.salutes === 1)
    assert(results.plunge > 6 && results.enemyGone && results.snags === 0)
    assert(results.peak > 1.8 && results.spin > 0.42 && results.grounded && results.seen)
    assert(results.fall > 6 && results.fatal && results.tailLag && results.fresh)
    assert(results.refraction && results.tumble)
    assert.deepEqual(errors, [])
  } finally {
    await browser.close()
  }
}
;(async () => {
  for (const engine of [chromium, webkit]) await check(engine)
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})

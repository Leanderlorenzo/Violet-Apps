// Check the material changes, mesh exposures and actual heavy-wreck sequence
// along the same steering route used by the recorded run.
const { chromium, webkit } = require('playwright')
const { pathToFileURL } = require('node:url')
const { resolve } = require('node:path')
const assert = require('node:assert/strict')
const controls = require('./controls.cjs')
;(async () => {
  const wk = process.argv.includes('wk')
  const browser = wk
    ? await webkit.launch()
    : await chromium.launch({ channel: 'chrome', args: ['--enable-gpu', '--ignore-gpu-blocklist'] })
  try {
    const p = await browser.newPage({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      isMobile: true,
    })
    const errors = []
    p.on('pageerror', (e) => errors.push(e.message))
    p.on('console', (m) => {
      if (m.type() === 'error') errors.push(m.text().slice(0, 360))
    })
    await p.addInitScript(() => {
      window.AudioContext = undefined
    })
    await p.goto(pathToFileURL(resolve('crossfire-test.html')).href + '?mode=endless#capture')
    await p.waitForFunction(() => !!window.md)
    await p.evaluate(() => document.fonts.ready)
    await p.evaluate(() => md.idle(0.44))
    const speaker = await p.evaluate(() => {
      const c = md.pack.find((c) => c.id === 'doof')
      const point = c.root.position.clone()
      point.y += c.height * 0.74
      point.project(md.camera)
      return [((1 + point.x) * innerWidth) / 2, ((1 - point.y) * innerHeight) / 2]
    })
    await p.touchscreen.tap(...speaker)
    assert.equal(await p.evaluate(() => md.hero.id), 'doof')
    const stats = await p.evaluate((controls) => {
      for (let i = 0; i < md.lineup.length; i++) {
        md.select(i)
        const jets = md.hero.shell.children.filter((part) => part.name === 'Exhaust flame')
        if (
          !jets.length ||
          jets.length !== md.hero.ports.length ||
          jets.some((jet, j) =>
            jet.position.toArray().some((x, k) => !Number.isFinite(x) || x !== md.hero.ports[j].p[k]),
          )
        )
          throw Error('Missing exhaust on ' + md.hero.id)
        const ids = new Set([md.hero, ...md.pack].map((c) => c.id))
        if (ids.size !== md.lineup.length || md.pack.length !== md.lineup.length - 1)
          throw Error('Missing convoy member')
        if (md.uni.ochre.value !== 1 || md.uni.twilight.value !== 0) throw Error('Incorrect garage sky')
      }
      md.select(md.lineup.findIndex(([id]) => id === 'doof'))
      const guitar = md.hero.root.getObjectByName('Guitar flame')
      const fireCells = new Set()
      let rests = 0
      for (let i = 0; i < 52; i++) {
        md.idle(1 / 16)
        if (guitar.visible) fireCells.add(guitar.geometry.uuid)
        else rests++
      }
      if (fireCells.size < 5 || !rests) throw Error('Missing guitar accent or rest')
      const before = md.hero.wheels[0].m.rotation.x
      const sand = md.scene.getObjectByName('Suspended sand')
      if (!sand.visible || sand.count > sand.instanceMatrix.count) throw Error('Invalid convoy dust')
      const jet = md.hero.root.getObjectByName('Flame jet')
      const poses = new Set()
      for (let i = 0; i < 12; i++) {
        md.idle(1 / 16)
        poses.add(jet.geometry.uuid)
      }
      if (md.hero.wheels[0].m.rotation.x === before) throw Error('Static front wheel')
      const sky = document.getElementById('sky')
      sky.click()
      if (md.uni.ochre.value !== 0 || md.uni.twilight.value !== 1) throw Error('Night run lighting changed')
      sky.click()
      md.select(0)
      const clouds = md.scene.getObjectByName('Blast plumes')
      const trails = md.scene.getObjectByName('Blast trails')
      const keys = new Map()
      for (const [at, k, frames] of controls) {
        keys.set(at * 2, k)
        keys.set((at + frames) * 2, 0)
      }
      md.begin()
      if (md.pack.length !== 0 || md.police.length !== 0) throw Error('Convoy was not released')
      const flashes = new Set()
      let peak = 0,
        streaks = 0
      const sparks = md.scene.getObjectByName('Wheel sparks')
      let chips = 0
      let skyAtFive,
        airborne = false,
        flash = false
      for (let tick = 0; tick < 120 * 9; tick++) {
        if (keys.has(tick)) keys.get(tick) ? md.press(keys.get(tick)) : md.lift()
        md.advance()
        if (
          tick < 239 &&
          (md.police.length || md.state.stats.shots || md.state.stats.collisions || md.state.health !== 1)
        )
          throw Error('Head start interrupted')
        if (
          tick === 239 &&
          (md.police.length !== 5 ||
            md.police.some(
              (c) =>
                (c.x - md.hero.x) * Math.sin(md.state.drive) - (c.z - md.hero.z) * Math.cos(md.state.drive) >
                -12,
            ))
        )
          throw Error('Pack did not enter behind at two seconds')
        chips = Math.max(chips, sparks.count)
        if (tick < 239 && sparks.count) throw Error('Sparks before contact')
        if (sparks.count > sparks.instanceMatrix.count) throw Error('Spark budget exceeded')
        if (tick === 599) skyAtFive = md.uni.ochre.value
        if (tick % 2 === 0) {
          md.view(1 / 60)
          if (tick < 8 * 120 && (md.uni.gale.value || md.scene.getObjectByName('Windborne grit').visible))
            throw Error('Opening obscured')
          if (md.uni.dustLoad.value) throw Error('Dust obscured the start')
          const rider = md.leap.root
          if (
            rider.visible &&
            md.leap.active.phase > 0.25 &&
            md.leap.active.phase < 0.72 &&
            rider.position.y > 6
          )
            airborne = true
          md.scene.traverseVisible((part) => {
            if (part.name === 'Flash') flashes.add(part.geometry.uuid)
          })
          peak = Math.max(peak, clouds.count)
          streaks = Math.max(streaks, trails.geometry.instanceCount)
          if (clouds.count > clouds.instanceMatrix.count) throw Error('Puff budget exceeded')
          if (trails.geometry.instanceCount > trails.geometry.getAttribute('motion').count)
            throw Error('Trail budget exceeded')
        }
      }
      for (let i = 0; i < 120 * 2; i++) md.advance()
      md.view(1 / 60)
      if (!chips) throw Error('Missing wheel sparks')
      if (!airborne || !(md.state.stats.evaded + md.state.stats.landings)) throw Error('No completed vault')
      if (!(md.uni.gale.value > 0.1 && md.uni.gale.value < 0.45)) throw Error('Storm not approaching')
      for (let i = 0; i < 120 * 8; i++) {
        md.advance()
        if (i % 8 === 0) {
          md.view(1 / 15)
          flash ||= md.uni.squallLight.value.z > 0.03
        }
      }
      if (!flash || md.uni.gale.value < 0.95 || !md.scene.getObjectByName('Windborne grit').visible)
        throw Error('Storm did not arrive')
      if (
        md.uni.dustLoad.value < 0.98 ||
        md.scene.getObjectByName('Windborne grit').geometry.instanceCount < 3500
      )
        throw Error('No airborne storm')
      if (md.gust(43) < 0.4 || md.storm(88) < 0.9) throw Error('Missing late weather')
      const metres = md.state.distance
      md.finish()
      let finale = 0
      for (let i = 0; i < 120 * 4; i++) {
        md.advance()
        if (i % 8 === 0) {
          md.view(1 / 15)
          if (i === 120) {
            md.press(1)
            if (md.state.mode !== 'end' || document.getElementById('end').className)
              throw Error('Ending skipped')
          }
          finale = Math.max(finale, clouds.count)
          if (!md.camera.projectionMatrix.elements.every(Number.isFinite)) throw Error('Invalid lens')
        }
      }
      if (md.state.distance !== metres || !document.querySelector('#end.on') || md.hero.root.visible)
        throw Error('Invalid summary')
      md.press(1)
      md.view(0)
      if (!md.hero.root.visible || md.state.health !== 1 || md.state.mode !== 'play' || clouds.visible)
        throw Error('Retry still wrecked')

      for (let i = 0; i < 239; i++) md.advance()
      if (md.police.length) throw Error('Missing head start on retry')
      md.advance()
      if (md.police.length !== 5) throw Error('Missing pursuit on retry')
      md.select(0)
      if (
        clouds.visible ||
        trails.visible ||
        md.uni.afterglow.value.w ||
        md.uni.dustLoad.value ||
        md.leap.root.visible ||
        md.uni.gale.value
      )
        throw Error('Effects remained after reset')
      md.begin()
      for (let i = 0; i < 120 * 13; i++) {
        md.advance()
        const q = md.leap.active
        if (q && (q.a === md.hero || q.b !== md.hero)) throw Error('Reversed jump')
      }
      if (!md.state.stats.landings || md.state.integrity >= 1) throw Error('Missing spear impact damage')
      md.select(0)
      return {
        vehicles: md.lineup.length,
        poses: poses.size,
        guitarCells: fireCells.size,
        wheelSparks: chips,
        flashPoses: flashes.size,
        peak,
        streaks,
        skyAtFive,
        finale,
      }
    }, controls)
    assert(stats.finale >= 230)
    assert.equal(stats.poses, 12)
    assert(stats.flashPoses >= 9)
    assert(stats.peak >= 60 && stats.streaks >= 24)
    assert(stats.skyAtFive > 0.55 && stats.skyAtFive < 0.8)
    assert.deepEqual(errors, [])
    console.log(wk ? 'WebKit' : 'Chromium', stats)
  } finally {
    await browser.close()
  }
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})

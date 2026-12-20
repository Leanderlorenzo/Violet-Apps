const assert = require('node:assert/strict')
const { pathToFileURL } = require('node:url')
const { resolve } = require('node:path')
const { chromium, webkit } = require('playwright')

// Read actual motion and damage at 120 Hz. Do not change the car or the collision state.
async function check(engine) {
  const b = await engine.launch(
    engine === chromium ? { channel: 'chrome', args: ['--enable-gpu', '--ignore-gpu-blocklist'] } : {},
  )
  try {
    const page = await b.newPage({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true })
    const errors = []
    page.on('pageerror', (e) => errors.push(e.message))
    page.on('console', (m) => {
      if (m.type() === 'error') errors.push(m.text().slice(-300))
    })
    await page.addInitScript(() => {
      window.AudioContext = undefined
    })
    await page.goto(pathToFileURL(resolve('crossfire-test.html')).href + '#capture')
    await page.waitForFunction(() => !!window.md)
    await page.evaluate(() => document.fonts.ready)
    const data = await page.evaluate(() => {
      const speed = [],
        armor = []
      const el = (id) => document.getElementById(id)
      const hitGrades = new Set()
      let jumpers = 0,
        rebounds = 0,
        trailer = 0,
        landed = 0
      for (let i = 0; i < md.lineup.length; i++) {
        md.select(i)
        const h = md.hero,
          tune = h.handling
        for (const name of ['speed', 'armor']) {
          const meter = el(name)
          if (
            +meter.getAttribute('aria-valuenow') !== tune[name] ||
            meter.firstElementChild.textContent.length !== tune[name] ||
            meter.textContent.length !== 5
          )
            throw Error('Garage mismatch ' + h.id)
        }
        const box = el('ratings').getBoundingClientRect()
        if (box.left < 0 || box.right > innerWidth || box.bottom > el('help').getBoundingClientRect().top + 1)
          throw Error('Garage overlap ' + h.id)
        md.begin()
        for (let n = 0; n < 232; n++) md.advance()
        speed[tune.speed - 1] = md.state.speed
        armor[tune.armor - 1] = tune.damage
        for (let n = 232; n < 120 * 23 && md.state.mode === 'play'; n++) {
          md.advance()
          const q = md.leap.active
          if (q?.p) {
            if (q.a === h || q.b !== h || q.latched || q.board) throw Error('Unexpected jumper')
            jumpers++
          }
          if (n % 8 === 0 && /board|jump|dodge|shake|spear/i.test(el('status').textContent))
            throw Error('Unexpected jump prompt')
          if (h.strike?.cause !== 'jumper') continue
          const { rear } = h.strike
          if (rear) trailer++
          if (Math.abs(md.state.wound.loss - 0.082 * tune.damage) > 1e-6)
            throw Error('Wrong armour on ' + h.id)
          hitGrades.add(tune.armor)
          landed++
          md.view(1 / 60)
          if (md.uni.blast.value.w < 2.25) throw Error('Missing flash on ' + h.id)
          const swing = []
          for (let j = 0; j < 110 && md.state.mode === 'play'; j++) {
            md.advance()
            if (j % 6 === 3) {
              md.view(0.05)
              swing.push(h.shell.position.x)
            }
          }
          if (
            h.strike ||
            Math.abs(h.shell.position.x) > 0.001 ||
            (h.tank && Math.abs(h.tank.position.y) > 0.001)
          )
            throw Error('Residual tilt ' + h.id)
          if (Math.min(...swing) < -0.02 && Math.max(...swing) > 0.02) rebounds++
          break
        }
      }
      return {
        speed: speed.map((v) => +v.toFixed(2)),
        armor,
        jumpers,
        landed,
        rebounds,
        trailer,
        grades: [...hitGrades].sort(),
      }
    })
    console.log(engine.name(), data)
    assert.equal(data.speed.length, 5)
    assert.equal(data.armor.length, 5)
    for (let i = 1; i < 5; i++) {
      assert(data.speed[i] > data.speed[i - 1])
      assert(data.armor[i] < data.armor[i - 1])
    }
    assert(data.trailer > 0 && data.landed >= 5 && data.landed === data.rebounds && data.grades.length >= 3)
    assert.deepEqual(errors, [])
  } finally {
    await b.close()
  }
}
;(async () => {
  for (const engine of [chromium, webkit]) await check(engine)
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})

const { launch, view } = require('./show.cjs')
const assert = require('node:assert/strict')
// Coordinates measured on the rendered key faces, independent of the DOM targets.
const letters = 'QWERTYUIOPASDFGHJKL'
const names = [...letters, 'Shift', ...'ZXCVBNM', 'Backspace', '123', 'Smile', 'Space', 'Enter']
const points = [
  ...Array.from({ length: 10 }, (_, i) => [81 + 141 * i, 326]),
  ...Array.from({ length: 9 }, (_, i) => [150 + 141 * i, 500]),
  [110, 674, 190],
  ...Array.from({ length: 7 }, (_, i) => [290 + 141 * i, 674]),
  [1321, 674, 190],
  [110, 848, 190],
  [290, 848],
  [718, 848, 684],
  [1244, 848, 338],
]
;(async () => {
  const kit = !!process.env.KIT
  const b = await launch(kit)
  try {
    for (const [w, h] of [
      [390, 844],
      [320, 568],
      [360, 800],
      [1280, 720],
    ]) {
      const p = await view(b, 'typewriter', w, h, w < 400 ? 2 : 1)
      p.setDefaultTimeout(4500)
      const errors = []
      p.on('pageerror', (e) => errors.push(e.message))
      await p.evaluate(() => localStorage.setItem('violet4.machine', '2'))
      await p.reload()
      await p.locator('.machine').waitFor()
      await p.waitForTimeout(230)
      assert.equal(await p.locator('.choose,[data-model-id]').count(), 0)
      const box = await p.locator('.bed').boundingBox()
      const centres = points.map(([x, y]) => ({
        x: box.x + (box.width * x) / 1440,
        y: box.y + (box.height * y) / 1084,
      }))
      const misses = await p.evaluate(
        ({ centres, box, names, points }) => {
          const gaps = []
          const who = (x, y) =>
            document.elementFromPoint(x, y)?.closest('.typeKeys button')?.getAttribute('aria-label')
          for (const [i, { x, y }] of centres.entries()) {
            const dx = (((points[i][2] || 130) / 2 - 5) * box.width) / 1440,
              dy = (55 * box.height) / 1084
            for (const [a, b] of [
              [x, y],
              [x - dx, y],
              [x + dx, y],
              [x, y - dy],
              [x, y + dy],
            ])
              if (who(a, b) !== names[i]) gaps.push([names[i], a, b, who(a, b)])
          }
          for (let x = Math.ceil(box.x + 1); x < box.x + box.width - 1; x += 1)
            for (const row of [326, 420, 500, 594, 674, 768, 848]) {
              const y = box.y + (row * box.height) / 1084
              if (!who(x, y)) gaps.push([x, y])
            }
          return gaps.slice(0, 6)
        },
        { centres, box, names, points },
      )
      assert.deepEqual(misses, [])
      const tap = async (i) => p.touchscreen.tap(centres[i].x, centres[i].y)
      const text = () => p.locator('.paper canvas').getAttribute('aria-label')
      const check = async (want) => {
        await p.waitForTimeout(245)
        assert.equal(await text(), want)
      }
      for (let i = 0; i < 27; i++) if (i !== 19) await tap(i)
      const abc = 'qwertyuiopasdfghjklzxcvbnm'
      await check(abc)
      for (const i of [30, 19, 0, 28, 0, 19, 0, 28, 29, 0, 28]) await tap(i)
      await check(abc + ' Q1[☺')
      for (const i of [27, 31, 2, 2, 2, 2, 2, 2]) await tap(i)
      const want = abc + ' Q1[\neeeeee'
      await check(want)
      const space = centres[30]
      await p.mouse.move(space.x, space.y)
      await p.mouse.down()
      await p.waitForTimeout(540)
      await p.mouse.move(33, 37)
      await p.mouse.up()
      await p.waitForTimeout(190)
      const stopped = await text()
      assert.ok(stopped.startsWith(want + '  '))
      await check(stopped)
      if (!kit && w === 390) {
        const c = await p.context().newCDPSession(p)
        const fingers = (...ids) => ids.map((i) => ({ id: i + 1, ...centres[i] }))
        const send = (type, ...ids) =>
          c.send('Input.dispatchTouchEvent', { type, touchPoints: fingers(...ids) })
        await send('touchStart', 19)
        await send('touchStart', 19, 0)
        await send('touchStart', 19, 0, 21)
        const shift = p.locator('.typeKeys button').nth(19)
        assert.equal(await shift.getAttribute('aria-pressed'), 'true')
        await send('touchEnd')
        assert.equal(await shift.getAttribute('aria-pressed'), 'false')
        await tap(21)
        await check(stopped + 'QXx')
        await send('touchStart', 27)
        await send('touchCancel')
        await p.waitForTimeout(650)
        await check(stopped + 'QX')
        await p.keyboard.down('n')
        await p.keyboard.down('m')
        await p.keyboard.up('n')
        await p.keyboard.up('m')
        await check(stopped + 'QXnm')
        await p.keyboard.down('Shift')
        await p.evaluate(() => window.dispatchEvent(new Event('blur')))
        assert.equal(await shift.getAttribute('aria-pressed'), 'false')
        await p.keyboard.up('Shift')
        await tap(19)
        await tap(19)
        await tap(4)
        await tap(4)
        await tap(19)
        await tap(4)
        await check(stopped + 'QXnmTTt')
        const restored = await p.evaluate(async () => {
          const canvas = document.querySelector('.machine')
          const gl = canvas.getContext('webgl2')
          const ext = gl.getExtension('WEBGL_lose_context')
          if (!ext) return false
          return new Promise((resolve) => {
            canvas.addEventListener('webglcontextlost', () => setTimeout(() => ext.restoreContext(), 120), {
              once: true,
            })
            canvas.addEventListener(
              'webglcontextrestored',
              () => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))),
              { once: true },
            )
            setTimeout(() => resolve(false), 4000)
            ext.loseContext()
          })
        })
        if (restored) {
          await p.screenshot({ path: 'studio-restored.png' })
          await tap(0)
          await check(stopped + 'QXnmTTtq')
          console.log('Shift lock, blur and WebGL restoration passed')
        }
      }
      assert.deepEqual(errors, [])
      console.log(
        kit ? 'WebKit' : 'Chrome',
        w,
        'all 32 targets, edge probes, layers, slide-off, held and rapid taps passed',
      )
      await p.close()
    }
  } finally {
    await b.close()
  }
})().catch((e) => {
  console.error(e)
  process.exitCode = 1
})

const { chromium } = require('playwright')
;(async () => {
  const browser = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: ['--enable-gpu', '--ignore-gpu-blocklist'],
  })
  try {
    const p = await browser.newPage({
      viewport: { width: 390, height: 844 },
      isMobile: true,
      hasTouch: true,
      deviceScaleFactor: 2,
    })
    p.on('pageerror', (err) => console.log('ERROR', err.message))
    p.on('console', (m) => {
      if (m.type() === 'error') console.log('ERROR', m.text().slice(-220))
    })
    const monitor = process.argv.includes('--monitor')
    if (monitor)
      await p.addInitScript(() => {
        const ctx = window.AudioContext
        window.AudioContext = class extends ctx {
          constructor(...args) {
            super(...args)
            const game = this.createMediaStreamDestination(),
              chunks = []
            const tape = new MediaRecorder(game.stream, {
              mimeType: 'audio/webm;codecs=opus',
              audioBitsPerSecond: 192000,
            })
            tape.ondataavailable = (e) => chunks.push(e.data)
            window.saveTape = () =>
              new Promise((resolve) => {
                tape.onstop = async () => {
                  const audio = new Uint8Array(await new Blob(chunks).arrayBuffer())
                  let result = ''
                  for (let i = 0; i < audio.length; i += 16384)
                    result += String.fromCharCode(...audio.subarray(i, i + 16384))
                  resolve(btoa(result))
                }
                tape.stop()
              })
            const attach = AudioNode.prototype.connect
            AudioNode.prototype.connect = function (target, ...rest) {
              if (target instanceof AudioDestinationNode) attach.call(this, game)
              return attach.call(this, target, ...rest)
            }
            tape.start()
          }
        }
      })
    await p.goto('file://' + __dirname + '/crossfire-test.html')
    await p.waitForFunction(() => !!window.md)
    const c = await p.context().newCDPSession(p)
    const touch = async (x) =>
      c.send('Input.dispatchTouchEvent', {
        type: x ? 'touchStart' : 'touchEnd',
        touchPoints: x ? [{ x, y: 603, id: 0 }] : [],
      })
    await p.evaluate(() => {
      let prev = performance.now()
      window.stats = [[], [], [], [], [], []]
      const tick = (t) => {
        const s = md.state
        if (s.mode === 'play' && s.time > 1) stats[s.stats.pressure].push(t - prev)
        prev = t
        requestAnimationFrame(tick)
      }
      requestAnimationFrame(tick)
    })
    await p.locator('#next').tap()
    if (!(await p.evaluate(() => md.hero.id === 'doof'))) throw Error('next button')
    await p.locator('#sky').tap()
    await p.waitForTimeout(180)
    await p.screenshot({ path: 'doof-night.png' })
    await p.locator('#prev').tap()
    if (!(await p.evaluate(() => md.hero.id === 'rig' && md.uni.twilight.value === 1)))
      throw Error('night or prev button')
    await p.screenshot({ path: 'war-night.png' })
    await p.locator('#sky').tap()
    await touch(80)
    await p.waitForTimeout(522)
    await touch()
    let n = 0,
      last = 0,
      lastTime = 0
    while (n < 60) {
      await p.waitForTimeout(230)
      const s = await p.evaluate(() => {
        const s = md.state,
          gate = md.police.find((c) => c.cutoff && !c.dead)
        return [
          s.time,
          s.mode,
          s.stats.pressure,
          Math.floor(s.distance),
          s.stats.passes,
          s.stats.wrecks,
          (gate?.age > 0.451 && gate?.age < 1.45) || s.health < 0.97,
          gate?.lane === 1,
          md.police.filter((c) => !c.dead).length,
          document.querySelector('canvas').width,
        ]
      })
      if (s[1] !== 'play') break
      if (s[6] && s[0] > last + 1.25) {
        last = s[0]
        await touch(s[7] ? 70 : 330)
        await p.waitForTimeout(518)
        await touch()
      }
      if (s[0] > lastTime + 3.51) {
        console.log('chase', s.join(' '))
        await p.screenshot({ path: 'drive-' + n + '.png', timeout: 6000 })
        lastTime = s[0]
      }
      n = Math.floor(s[0])
    }
    if (monitor)
      require('fs').writeFileSync('live.webm', Buffer.from(await p.evaluate(() => saveTape()), 'base64'))
    console.log('audio voices', await p.evaluate(() => md.audioInfo()))
    console.log(
      'timings',
      await p.evaluate(() =>
        stats.slice(1).map((a) => {
          a.sort((a, b) => a - b)
          return [a.length, a[a.length >> 1], a[Math.floor(0.95 * a.length)], a.filter((v) => v > 56).length]
        }),
      ),
    )
  } finally {
    await browser.close()
  }
})()

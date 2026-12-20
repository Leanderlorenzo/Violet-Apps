const { chromium } = require('playwright'),
  fs = require('fs')
const { spawn } = require('child_process')
const { once } = require('events')
;(async () => {
  const browser = await chromium.launch({
    channel: 'chrome',
    headless: true,
    args: [
      '--enable-gpu',
      '--ignore-gpu-blocklist',
      '--disable-background-timer-throttling',
      '--window-size=630,1207',
    ],
  })
  const mixOnly = process.argv.includes('--audio')
  const picture = process.argv.includes('--picture')
  const fps = 60,
    length = process.argv.includes('crossfire') ? 56 : 22,
    lead = 70
  let enc, closed
  try {
    const p = await browser.newPage({ viewport: null })
    p.on('pageerror', (m) => console.log('ERROR', m.message))
    p.on('console', (m) => {
      if (m.type() === 'error') console.log(m.text().slice(0, 340))
    })
    const fork = process.argv.includes('crossfire')
    await p.goto('file://' + __dirname + (fork ? '/crossfire-test.html#capture' : '/test.html#capture'))
    await p.waitForFunction(() => !!window.md)
    await p.evaluate(() => document.fonts.ready)
    if (!(await p.evaluate(() => md.musicReady))) throw Error('Score did not decode')
    const size = await p.evaluate(() => [innerWidth, innerHeight])
    console.log('Camera viewport', size)
    if (size[0] !== 630 || size[1] !== 1120) await p.setViewportSize({ width: 630, height: 1120 })
    let controls = require('./controls.cjs')
    await p.evaluate(
      ({ fps, length, lead, controls, mixOnly, picture }) => {
        window.manual = true
        md.reset()
        let schedule = new Map()
        for (let [at, k, n] of controls) {
          schedule.set(at, k)
          schedule.set(at + n, 0)
        }
        window.clock = 0
        let ac = (window.mixdown = new OfflineAudioContext(2, 48000 * length, 48000))
        Object.defineProperty(ac, 'currentTime', {
          get() {
            return clock
          },
        })
        for (let name of ['createBufferSource', 'createOscillator']) {
          let fn = ac[name].bind(ac)
          ac[name] = () => {
            let node = fn(),
              start = node.start.bind(node)
            node.start = (when, ...args) => start(when > 0 ? when : clock, ...args)
            return node
          }
        }
        window.AudioContext = function () {
          return ac
        }
        if (picture) window.AudioContext = undefined
        const intro = document.getElementById('intro'),
          hud = document.getElementById('hud')
        intro.style.transition = hud.style.transition = 'none'
        window.sampleFrame = (j) => {
          clock = j / fps
          let i = j - lead
          if (i < 0) {
            if (!mixOnly) md.idle(1 / fps)
          } else {
            if (schedule.has(i)) {
              let k = schedule.get(i)
              if (k) md.press(k)
              else md.lift()
            }
            if (md.state.mode === 'play') {
              for (let sub = 0; sub < 120 / fps; sub++) {
                clock = (j + (sub * fps) / 120) / fps
                md.advance()
              }
            }
            if (!mixOnly) md.view(1 / fps)
            if (i <= 16) {
              let a = Math.min(1, i / 15)
              intro.style.opacity = 1 - a
              hud.style.opacity = a
            }
          }
          return [md.state.mode, md.state.time, md.state.health, md.state.distance]
        }
      },
      { fps, length, lead, controls, mixOnly, picture },
    )
    if (mixOnly) {
      const data = await p.evaluate(
        ({ length, fps }) => {
          let frames = []
          for (let j = 0; j < length * fps; j++) {
            const state = sampleFrame(j)
            if (j % 120 === 0) frames.push([j, state[3]])
          }
          return { frames, stats: md.state.stats, sound: md.audioInfo() }
        },
        { length, fps },
      )
      fs.writeFileSync('mix-events.json', JSON.stringify(data, null, 2))
      console.log('Events:', JSON.stringify(data.sound))
    } else {
      enc = spawn(
        'ffmpeg',
        [
          '-loglevel',
          'error',
          '-f',
          'mjpeg',
          '-framerate',
          String(fps),
          '-i',
          'pipe:0',
          '-vf',
          'format=yuv420p,fade=out:st=' + (length - 0.44) + ':d=0.4',
          '-c:v',
          'libx264',
          '-threads',
          '5',
          '-preset',
          'fast',
          '-crf',
          '20',
          '-y',
          'take.mp4',
        ],
        { stdio: ['pipe', 'inherit', 'inherit'] },
      )
      closed = once(enc, 'close')
      const client = await p.context().newCDPSession(p)
      for (let j = 0; j < fps * length; j++) {
        let state = await p.evaluate((j) => sampleFrame(j), j)
        let { data } = await client.send('Page.captureScreenshot', {
          clip: { x: 0, y: 0, width: 630, height: 1120, scale: 1 },
          captureBeyondViewport: false,
          format: 'jpeg',
          quality: 96,
          optimizeForSpeed: true,
          fromSurface: true,
        })
        let frame = Buffer.from(data, 'base64')
        for (let tries = 0; frame.length < 45000 && tries < 8; tries++) {
          console.log('Resampling', j, frame.length)
          await p.evaluate(
            () =>
              new Promise((resolve) =>
                requestAnimationFrame(() => {
                  md.view(0)
                  requestAnimationFrame(() => resolve())
                }),
              ),
          )
          const r = await client.send('Page.captureScreenshot', {
            clip: { x: 0, y: 0, width: 630, height: 1120, scale: 1 },
            captureBeyondViewport: false,
            format: 'jpeg',
            quality: 96,
            optimizeForSpeed: true,
            fromSurface: true,
          })
          frame = Buffer.from(r.data, 'base64')
          if (tries === 7 && frame.length < 45000) throw Error('Frame missing on retry')
        }
        if ([20, 44, 51, 62].includes(j)) {
          await p.evaluate(() => md.view(0))
          const cover = await client.send('Page.captureScreenshot', {
            format: 'png',
            captureBeyondViewport: false,
            fromSurface: true,
          })
          let bytes = Buffer.from(cover.data, 'base64')
          if (bytes.length > 140000)
            fs.writeFileSync(
              fork ? './dist/MAD MAX.png' : './dist/Mulholland Drive.png',
              bytes,
            )
        }
        if (j % 120 === 0) {
          console.log(j, Date.now(), state)
          fs.writeFileSync('still' + j + '.jpg', frame)
        }
        if (!enc.stdin.write(frame)) await once(enc.stdin, 'drain')
      }
      enc.stdin.end()
      const [code] = await closed
      if (code !== 0) throw Error('Video encoding failed')
    }
    if (picture) return
    let audio = await p.evaluate(async () => {
      const mix = await mixdown.startRendering()
      const left = mix.getChannelData(0),
        right = mix.getChannelData(1)
      let track = new Float32Array(left.length * 2)
      for (let i = 0; i < left.length; i++) {
        track[i * 2] = left[i]
        track[i * 2 + 1] = right[i]
      }
      let u8 = new Uint8Array(track.buffer),
        s = ''
      for (let j = 0; j < u8.length; j += 16384) s += String.fromCharCode(...u8.subarray(j, j + 16384))
      return btoa(s)
    })
    fs.writeFileSync('take.f32', Buffer.from(audio, 'base64'))
    console.log('Mix rendered', length, 'seconds')
  } finally {
    if (enc && !enc.stdin.writableEnded) enc.stdin.end()
    await browser.close()
  }
})()

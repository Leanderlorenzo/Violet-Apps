// Standalone stereo performance of the adaptive chase cue, using the same
// instruments and sequencer as the game. Render in Chrome, then encode to AAC.
const { chromium } = require('playwright')
const { buildSync } = require('esbuild')
const { mkdirSync, readFileSync } = require('node:fs')
const effects = process.argv.includes('--effects')
const { execFileSync } = require('node:child_process')
;(async () => {
  const browser = await chromium.launch({ channel: 'chrome', headless: true })
  try {
    const p = await browser.newPage()
    const src = buildSync({
      ...(effects
        ? {
            stdin: {
              contents:
                readFileSync('audio.js', 'utf8') + '\nexport function effects(...args){sfx.update(...args)}',
              resolveDir: process.cwd(),
            },
          }
        : { entryPoints: ['score.js'] }),
      define: { DEBUG: 'false', CROSSFIRE: 'true' },
      bundle: true,
      format: 'iife',
      globalName: 'track',
      write: false,
    }).outputFiles[0].text
    await p.addScriptTag({ content: src })
    if (effects) await p.addScriptTag({ content: 'window.demo = ' + require('./audition.cjs').toString() })
    const total = await p.evaluate(async (effects) => {
      const sr = 48000,
        duration = 84
      const ac = new OfflineAudioContext(2, Math.round((effects ? 22.67 : duration) * sr), sr)
      let cursor = 0
      Object.defineProperty(ac, 'currentTime', {
        get() {
          return cursor
        },
      })
      if (effects)
        window.demo(ac, (t) => {
          cursor = t
        })
      else {
        const master = ac.createGain(),
          compressor = ac.createDynamicsCompressor()
        master.gain.value = 0.645
        compressor.threshold.value = -11
        compressor.ratio.value = 4
        compressor.attack.value = 0.007
        compressor.release.value = 0.185
        master.connect(compressor).connect(ac.destination)
        if (!(await track.musicReady)) throw Error('Music missing')
        const play = track.score(ac, master)
        for (cursor = 0; cursor < duration - 0.072; cursor += 0.025) {
          const bar = (cursor * 160) / 240
          play(cursor, bar < 4 ? 1 : bar < 8 ? 2 : bar < 16 ? 3 : bar < 24 ? 4 : 5, 0, bar >= 16 && bar < 18)
        }
      }
      const result = await ac.startRendering()
      const f = new Float32Array(result.length * 2)
      for (let i = 0; i < 2; i++) {
        const a = result.getChannelData(i)
        for (let j = 0; j < a.length; j++) f[2 * j + i] = a[j]
      }
      window.stereo = new Uint8Array(f.buffer)
      return stereo.length
    }, effects)
    const chunks = []
    for (let n = 0; n < total; n += 1024 * 1024) {
      const s = await p.evaluate((at) => {
        let block = stereo.subarray(at, at + 1024 * 1024),
          b = ''
        for (let j = 0; j < block.length; j += 8192) b += String.fromCharCode(...block.subarray(j, j + 8192))
        return btoa(b)
      }, n)
      chunks.push(Buffer.from(s, 'base64'))
    }
    mkdirSync('./dist', { recursive: true })
    execFileSync(
      'ffmpeg',
      [
        '-loglevel',
        'error',
        '-f',
        'f32le',
        '-ar',
        '48000',
        '-ac',
        '2',
        '-i',
        'pipe:0',
        '-af',
        effects
          ? 'afade=t=out:st=21.92:d=0.72,volume=1.63,alimiter=limit=0.87:level=false:latency=true'
          : 'afade=t=out:st=82.4:d=1.59,alimiter=limit=0.861:level=false:latency=true',
        '-c:a',
        'aac',
        '-b:a',
        '256k',
        '-metadata',
        effects ? 'title=Sound Check' : 'title=The Wreck (MAD MAX Mix)',
        '-metadata',
        'album=MAD MAX',
        '-metadata',
        effects
          ? 'comment=Edited excerpts from Gunshot Sounds by Tabasco (Vincent Sevedge) https://opengameart.org/content/gunshot-sounds CC BY 3.0 https://creativecommons.org/licenses/by/3.0/ . Mechanical and metal sounds from Brian MacIntosh (CC0).'
          : 'comment=The Wreck by Zander Noriega (https://soundcloud.com/zander-noriega), https://opengameart.org/content/the-wreck . Edited, rearranged, filtered and mixed with original percussion. CC BY 3.0 https://creativecommons.org/licenses/by/3.0/',
        '-movflags',
        'faststart',
        '-y',
        effects ? './dist/MAD MAX - Sound Check.m4a' : './dist/MAD MAX - The Wreck.m4a',
      ],
      { input: Buffer.concat(chunks) },
    )
    console.log(effects ? 'Rendered sound check' : 'Rendered stereo score', total / 384000, 'seconds')
  } finally {
    await browser.close()
  }
})()

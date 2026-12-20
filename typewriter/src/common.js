import { instrumentAudio } from './audio.js'
import k1 from './sounds/key_1.wav'
import k2 from './sounds/key_2.wav'
import k3 from './sounds/key_3.wav'
import paper from './sounds/paper_select.wav'
import carriage from './sounds/return.wav'
export const app = document.querySelector('#app'),
  sheet = document.querySelector('#sheet')
export const clamp = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x))
export const reduced = matchMedia('(prefers-reduced-motion:reduce)')
export const ease = (x) => clamp(x) ** 2 * (3 - 2 * clamp(x))
export function spring(x, f = 17, d = 7) {
  return 1 - Math.exp(-d * x) * (Math.cos(f * x) + (d / f) * Math.sin(f * x))
}
export const read = (k, d) => {
  try {
    return JSON.parse(localStorage.getItem('violet4.' + k)) ?? d
  } catch {
    return d
  }
}
export function write(k, v) {
  try {
    localStorage.setItem('violet4.' + k, JSON.stringify(v))
    return true
  } catch {
    return false
  }
}
export function buzz(ms = 8) {
  if (!reduced.matches && navigator.userActivation?.hasBeenActive) navigator.vibrate?.(ms)
}
export const $ = (s) => app.querySelector(s)
export const menuButton =
  '<button class="gridBtn" aria-label="Apps" title="Apps"><span></span><span></span><span></span><span></span></button>'
export function modal(content) {
  sheet.innerHTML = '<section>' + content + '</section>'
  if (!sheet.open) sheet.showModal()
}
sheet.addEventListener('click', (e) => {
  if (e.target === sheet || e.target.closest('[data-close]')) sheet.close()
})
export function action(label, data = '') {
  return '<button ' + data + '>' + label + '</button>'
}
export function download(data, name) {
  const a = document.createElement('a')
  a.href = data
  a.download = name
  a.click()
}
let loaded = {},
  ctx,
  master,
  muted = read('silent', false)
export function mute(m) {
  if (m !== undefined) {
    muted = m
    write('silent', m)
    if (master) master.gain.setTargetAtTime(m ? 0 : 0.78, ctx.currentTime, 0.008)
  }
  return muted
}
export function prime() {
  if (!ctx) {
    ctx = instrumentAudio()
    if (!ctx) return
    master = ctx.createGain()
    master.gain.value = muted ? 0 : 0.78
    master.connect(ctx.destination)
    for (const [key, url] of Object.entries({ k1, k2, k3, paper, carriage })) {
      const raw = Uint8Array.from(atob(url.split(',')[1]), (c) => c.charCodeAt(0))
      ctx.decodeAudioData(raw.buffer).then((b) => (loaded[key] = b))
    }
  }
  if (ctx.state !== 'running') ctx.resume().catch(() => {})
  return ctx
}
for (const e of ['pointerdown', 'keydown', 'touchend'])
  addEventListener(e, prime, { capture: true, passive: true })
export function hit(key, g = 1, rate = 1, offset = 0, delay = 0, pan = 0, duration = 2) {
  if (!ctx || muted) return
  if (!loaded[key]) {
    setTimeout(() => {
      if (loaded[key]) hit(key, g, rate, offset, 0, pan, duration)
    }, 20)
    return
  }
  const s = ctx.createBufferSource(),
    gain = ctx.createGain(),
    p = ctx.createStereoPanner()
  s.buffer = loaded[key]
  s.playbackRate.value = rate
  gain.gain.value = g
  p.pan.value = clamp(pan, -1, 1)
  s.connect(gain).connect(p).connect(master)
  const t = ctx.currentTime + delay
  gain.gain.setTargetAtTime(0, t + Math.max(0, duration - 0.022), 0.005)
  s.start(t, offset, duration)
}
export function tone(freq = 140, volume = 0.09, time = 0.12, end = 50, delay = 0) {
  if (!ctx || muted) return
  const t = ctx.currentTime + delay,
    o = ctx.createOscillator(),
    g = ctx.createGain()
  o.frequency.setValueAtTime(freq, t)
  o.frequency.exponentialRampToValueAtTime(end, t + time * 0.9)
  g.gain.setValueAtTime(0.0001, t)
  g.gain.linearRampToValueAtTime(volume, t + 0.003)
  g.gain.exponentialRampToValueAtTime(0.0001, t + time)
  o.connect(g).connect(master)
  o.start(t)
  o.stop(t + time + 0.02)
}

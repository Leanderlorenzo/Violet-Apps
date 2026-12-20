import {
  app,
  $,
  sheet,
  modal,
  action,
  read,
  write,
  clamp,
  hit,
  tone,
  buzz,
  reduced,
  menuButton,
  download,
  mute,
  spring,
  ease,
} from './common.js'
import { machine, places, zones, rows, numerals, symbols, faces } from './machine.js'
const words =
  'the to and a of you in i is that it for my on we are with be this have as your at me can not just was like what do will good about love morning night see one hey how hello here there they thank thanks so dear violet again letter write happy day little home back come please want would when very today time from pocket pockets pocketbook pocketed world wonderful welcome weather water words work well tomorrow morning yes saturday sunday soon hope best wishes yours truly friend make take typewriter typing paper music more always miss nice beautiful sweet wish rainy sunshine sky'.split(
    ' ',
  )
const cols = 34
const empty = () => ({ id: Date.now(), text: '' })
const cell = 975 / cols,
  line = cell * 2.1
function lines(text) {
  const lines = ['']
  for (const l of text) {
    if (l === '\n') {
      lines.push('')
      continue
    }
    if ([...lines.at(-1)].length === cols) lines.push('')
    lines[lines.length - 1] += l
  }
  return lines
}
function rng(a) {
  const x = Math.sin(a * 459.71 + 1.2) * 21374.51
  return x - Math.floor(x)
}
// Impression varies by slug, pressure and the number of passes on the ribbon.
function print(ctx, list, base) {
  ctx.fillStyle = '#1c1c24'
  ctx.textBaseline = 'alphabetic'
  ctx.textAlign = 'center'
  list.forEach((s, j) => {
    const y = base - (list.length - 1 - j) * line
    if (y < -line || y > 10000) return
    let i = 0
    for (let c of s) {
      const n = c.codePointAt(0),
        a = n * 23 + j * 41 + i
      ctx.save()
      ctx.translate(81 + cell * (0.5 + i), y + 1.4 * (rng(n) - 0.5) + 1.1 * (rng(a) - 0.5))
      ctx.rotate((rng(a + 3) - 0.5) * 0.042)
      ctx.font = '48px CourierPrime,monospace'
      ctx.globalAlpha = 0.75 + 0.2 * rng(a + 21)
      ctx.fillText(c, 0, 0, cell + 4)
      ctx.globalAlpha = 0.33
      ctx.fillText(c, 0.87, 0.26, cell + 4)
      ctx.restore()
      i++
    }
  })
}
function wear(c, w, h) {
  const im = c.getImageData(0, 0, w, h),
    p = im.data
  let seed = 27
  for (let i = 3; i < p.length; i += 4)
    if (p[i]) {
      seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0
      p[i] *= seed % 83 < 3 ? 0.23 : 0.8 + (0.2 * (seed % 11)) / 10
    }
  c.putImageData(im, 0, 0)
}
export function typewriter(open) {
  app.innerHTML =
    '<div class="writer"><div class="station"><div class="paper"><canvas aria-label="Typed page"></canvas></div><div class="sheetTools"><button aria-label="Sheets" title="Sheets and export">•••</button><button aria-label="New sheet" title="New sheet">+</button></div></div><div class="bed"><canvas class="machine"></canvas><div class=predict>' +
    menuButton +
    '<button></button><button></button><button></button></div><div class="typeKeys"></div></div></div>'
  const page = $('.paper canvas'),
    paper = $('.paper'),
    station = $('.station'),
    tools = $('.sheetTools')
  const handle = document.createElement('button')
  handle.className = 'returnLever'
  handle.type = 'button'
  handle.title = 'Carriage return'
  handle.setAttribute('aria-label', 'Carriage return')
  station.append(handle)
  let leverStart = null,
    leverThrow = 0
  function lineFeed() {
    if (sheet.open) return
    handle.blur()
    queue.length = 0
    press(31, 'Enter')
  }
  handle.onpointerdown = (e) => {
    if (leverStart) return
    e.preventDefault()
    handle.setPointerCapture(e.pointerId)
    leverStart = { x: e.clientX, y: e.clientY, p: e.pointerId }
    leverThrow = 0.26
    buzz(3)
    wake()
  }
  handle.onpointermove = (e) => {
    if (e.pointerId !== leverStart?.p) return
    leverThrow = clamp(0.26 + (e.clientX - leverStart.x + e.clientY - leverStart.y) / 52)
    wake()
  }
  handle.onpointerup = (e) => {
    if (e.pointerId !== leverStart?.p) return
    const ok = leverThrow > 0.58 || Math.hypot(e.clientX - leverStart.x, e.clientY - leverStart.y) < 9
    leverStart = null
    if (ok) lineFeed()
    wake()
  }
  handle.onlostpointercapture = () => {
    leverStart = null
    wake()
  }
  handle.onclick = (e) => {
    if (!e.detail) lineFeed()
  }
  const display = $('.machine')
  const kb = machine(display)
  // A dormant phone may lose its WebGL context while in the background.
  display.addEventListener('webglcontextrestored', wake)
  const ctx = page.getContext('2d', { willReadFrequently: true })
  const keyLayer = $('.typeKeys')
  const keys = zones.map(({ left, right, top, bottom }, i) => {
    const b = document.createElement('button')
    b.type = 'button'
    keyLayer.appendChild(b)
    b.style.cssText =
      'left:' +
      left / 14.4 +
      '%;top:' +
      top / 10.84 +
      '%;width:' +
      (right - left) / 14.4 +
      '%;height:' +
      (bottom - top) / 10.84 +
      '%'
    b.onpointerdown = (e) => {
      if (e.button !== 0) return
      e.preventDefault()
      if (b.hasPointerCapture(e.pointerId) === false) {
        try {
          b.setPointerCapture(e.pointerId)
        } catch {
          /* the contact already ended */
        }
      }
      queue.length = 0
      press(i, null, e.pointerId)
      if (i === 27 || i === 30) repeat(i, e.pointerId)
    }
    b.onpointerup = b.onpointercancel = b.onlostpointercapture = (e) => release(e.pointerId)
    // Enter/Space or assistive activation has no pointerdown.
    b.onclick = (e) => {
      if (!e.detail && !e.pointerType) press(i)
    }
    return b
  })
  $('.gridBtn').onclick = open
  const suggest = [...app.querySelectorAll('.predict button:not(.gridBtn)')]
  let sheets = read('sheets', [empty()]),
    doc = sheets[0],
    shift = 0,
    layout = rows,
    lastShift = -400,
    scroll = 0,
    h = 0,
    list = lines(doc.text),
    drag,
    frame = 0,
    dead = false
  const held = new Map(),
    motion = places.map(() => ({ t: -1e4, up: -1e4, from: 0 })),
    steps = [],
    queue = [],
    down = Array(32).fill(0)
  let col = [...list.at(-1)].length,
    at = col,
    prev = at,
    target = at,
    stamp = -500,
    slide = -1000,
    duration = 100,
    travel = 0,
    side = 0,
    nextTime = 0,
    repeats = new Map(),
    hardShift = false
  function save() {
    if (!write('sheets', sheets)) tools.firstChild.title = 'Storage full · Export this page'
  }
  function paint() {
    ctx.clearRect(0, 0, page.width, page.height)
    ctx.save()
    ctx.scale(page.width / 1137, page.width / 1137)
    print(ctx, list, h - 93 + scroll * line)
    if (!scroll && col < cols) {
      ctx.fillStyle = '#ac302f'
      ctx.fillRect(85 + cell * col, h - 88, cell - 5, 3)
    }
    ctx.restore()
    const band = Math.min(page.height, Math.ceil(((list.length * line + 120) * page.width) / 1137))
    if (band > 0) {
      let a = ctx.getImageData(0, page.height - band, page.width, band),
        u = a.data
      for (let j = 3; j < u.length; j += 4) if (u[j]) u[j] *= rng(j * 0.0012) < 0.065 ? 0.34 : 0.96
      ctx.putImageData(a, 0, page.height - band)
    }

    page.setAttribute('aria-label', doc.text || 'Blank sheet')
  }
  function predict() {
    let last = doc.text.match(/[a-zA-Z]+$/)?.[0] || ''
    let choices = last
      ? [
          ...new Set([
            last,
            ...words.filter((w) => w.startsWith(last.toLowerCase()) && w !== last.toLowerCase()),
            'and',
            'the',
            'you',
          ]),
        ].slice(0, 3)
      : doc.text
        ? ['the', 'and', 'you']
        : ['I', 'Hello', 'Dear']
    suggest.forEach((b, i) => {
      let v = choices[i]
      if (last[0] && last[0] === last[0].toUpperCase()) v = v[0].toUpperCase() + v.slice(1)
      b.textContent = i === 0 && last ? '“' + v + '”' : v
      b.onclick = () => {
        b.blur()
        queue.length = 0
        feed(v.toLowerCase().startsWith(last.toLowerCase()) ? v.slice(last.length) + ' ' : ' ' + v + ' ')
      }
    })
  }
  function shifted() {
    return Boolean(shift || hardShift || (layout === rows && [...held.values()].includes(19)))
  }
  function update() {
    kb.labels(layout, shifted())
    keys.forEach((b, i) => b.setAttribute('aria-label', layout[i] === ' ' ? 'Space' : layout[i]))
    keys[19].setAttribute('aria-pressed', String(shifted()))
    keys[29].setAttribute('aria-pressed', String(layout === faces))
    predict()
    wake()
  }
  function resize() {
    page.width = Math.ceil(Math.min(1650, Math.max(1080, page.clientWidth * devicePixelRatio * 1.17)))
    h = (1137 * page.clientHeight) / page.clientWidth
    page.height = Math.round((h * page.width) / 1137)
    kb.resize()
    paint()
    wake()
  }
  function select(d) {
    flushStrikes()
    queue.length = steps.length = scroll = 0
    sheets = [d, ...sheets.filter((q) => q.id !== d.id && q.text)]
    doc = d
    list = lines(doc.text)
    col = at = target = prev = [...list.at(-1)].length
    slide = -1000
    travel = 0
    stamp = -1000
    nextTime = 0
    sheet.close()
    save()
    paint()
    update()
    if (!reduced.matches)
      paper.animate(
        [
          { translate: '0 76%', rotate: '-2deg', opacity: 0 },
          { offset: 0.7, translate: '0 -2%' },
          { translate: '0 0', rotate: '0deg' },
        ],
        { duration: 530, easing: 'cubic-bezier(.19,.77,.19,1)' },
      )
    hit('paper', 2.2)
  }
  function library() {
    flushStrikes()
    queue.length = 0
    modal(
      '<header>Sheets' +
        action('×', 'data-close aria-label="Close"') +
        '</header><div class=list>' +
        action('New sheet', 'id=newDoc') +
        action('Save as image', 'id=picture') +
        action('Save as text', 'id=saveText') +
        action(mute() ? 'Turn sound on' : 'Turn sound off', 'id=sound') +
        '</div><h3>On this device</h3><div class=list id=docs></div>',
    )
    const q = (s) => sheet.querySelector(s)
    q('#newDoc').onclick = () => select(empty())
    q('#picture').onclick = () => {
      let c = document.createElement('canvas')
      c.width = 1592
      c.height = Math.ceil(Math.max(2050, (210 + line * list.length) * 1.4))
      const g = c.getContext('2d', { willReadFrequently: true })
      g.scale(1.4, 1.4)
      print(g, list, 155 + (list.length - 1) * line)
      wear(g, c.width, c.height)
      g.globalCompositeOperation = 'destination-over'
      g.fillStyle = '#fffefa'
      g.fillRect(0, 0, c.width, c.height)
      download(c.toDataURL(), 'Violet-' + doc.id + '.png')
    }
    q('#saveText').onclick = () =>
      download('data:text/plain;charset=utf-8,' + encodeURIComponent(doc.text), 'Violet-' + doc.id + '.txt')
    q('#sound').onclick = () => {
      mute(!mute())
      library()
    }
    for (const d of sheets) {
      const btn = document.createElement('button')
      btn.textContent = d.text.trim().slice(0, 65) || 'Blank sheet'
      btn.className = 'doc' + (doc === d ? ' selected' : '')
      btn.onclick = () => select(d)
      q('#docs').append(btn)
    }
  }
  tools.firstChild.onclick = library
  tools.lastChild.onclick = () => select(empty())
  page.onpointerdown = (e) => {
    page.setPointerCapture(e.pointerId)
    drag = [e.clientY, scroll]
  }
  page.onpointermove = (e) => {
    if (drag) review(drag[1] + ((e.clientY - drag[0]) * 1137) / (page.clientWidth * line))
  }
  page.onlostpointercapture = () => (drag = null)
  page.onwheel = (e) => review(scroll - e.deltaY / 38)
  function review(n) {
    scroll = clamp(Math.round(n), 0, Math.max(0, list.length - 1))
    paint()
    wake()
  }
  function mark(key) {
    const before = list.length
    if (key === 'Backspace') {
      doc.text = doc.text.slice(0, -(doc.text.codePointAt(doc.text.length - 2) > 65535 ? 2 : 1))
    } else doc.text += key === 'Enter' ? '\n' : key
    list = lines(doc.text)
    col = [...list.at(-1)].length
    scroll = 0
    const t = performance.now()
    prev = at
    target = Math.min(col, cols - 1)
    slide = t
    travel = clamp(list.length - before, -1, 1)
    duration = (travel ? Math.min(360, 168 + Math.abs(prev - target) * 6) : 92) * 0.85
    if (reduced.matches) duration = 1
    if ((travel > 0 && key !== 'Enter') || (col === cols - 4 && key !== 'Backspace'))
      hit('carriage', 0.32, 1.12, 0, 0, 0, 0.48)
    if (travel && !reduced.matches) {
      const y = ((page.clientWidth * line) / 1137) * travel
      page.animate(
        [
          { translate: '0 ' + y + 'px' },
          { offset: 0.81, translate: '0 ' + -0.03 * y + 'px' },
          { translate: '0 0' },
        ],
        { duration: Math.min(duration, 215), easing: 'cubic-bezier(.28,.68,.28,1)' },
      )
    }
    save()
    paint()
    predict()
  }
  function release(id) {
    let i = held.get(id)
    if (i == null) return
    held.delete(id)
    if (![...held.values()].includes(i)) motion[i].up = performance.now()
    clearTimeout(repeats.get(id))
    repeats.delete(id)
    if (i === 19 && !dead && layout === rows) update()
    wake()
  }
  function repeat(i, id) {
    clearTimeout(repeats.get(id))
    function next() {
      if (held.get(id) !== i) return
      press(i, null, id)
      repeats.set(id, setTimeout(next, 73))
    }
    repeats.set(id, setTimeout(next, 380))
  }
  function sound(i, k) {
    const pan = (places[i].x / 720 - 1) * 0.41
    const vary = (0.97 + Math.random() * 0.077 + ((i % 7) - 3) * 0.012) * 1.12
    hit('k2', 0.22, 1.39, 0.021, 0.019, pan, 0.052)
    if (k === 'Enter') {
      hit('carriage', 0.39, 1.12, 0, 0, -0.09, 0.63)
      const ticks = 2 + Math.floor(col / 5)
      for (let z = 0; z < ticks; z++)
        hit(
          'k1',
          0.094,
          0.94 + z * 0.035,
          0.006,
          0.079 + (0.18 * z) / ticks,
          -0.23 + (0.4 * z) / ticks,
          0.04,
        )
      hit('k3', 0.54, 0.97, 0.109, 0.244)
      return
    }
    if (k === ' ') {
      hit('k3', 0.42, vary * 0.84, 0.112, 0, pan)
      tone(157, 0.056, 0.081, 82)
      return
    }
    if (k === 'Backspace') {
      hit('k1', 0.68, vary * 0.74, 0, 0, pan)
      hit('k3', 0.21, 1.45, 0.108, 0.021)
      return
    }
    hit('k1', 0.58, vary, 0, 0, pan)
    if (k.length === 1) {
      hit('k2', 0.34, vary * (1 + ((i % 4) - 2) * 0.023), 0.014, 0.007, pan)
      if (i % 3 !== 0) hit('k3', 0.16, vary * 1.28, 0.112, 0.035, pan)
    }
  }
  function flushStrikes() {
    while (steps.length) mark(steps.shift().value)
  }
  function press(i, override, id) {
    if (dead) return
    const k = override ?? layout[i],
      t = performance.now()
    if (id != null) held.set(id, i)
    const before = motion[i]
    // A repeated key never teleports to its rest pose.
    const from = down[i] / (reduced.matches ? 0.35 : 1)
    const ratchet = before.up === Infinity && t - before.t > 48 && from > 0.95
    motion[i] = { t, up: id == null ? t : Infinity, from, ratchet }
    sound(i, k)
    buzz(k === 'Enter' ? 17 : 6)
    if (!override && k === 'Shift' && layout === faces) {
      layout = rows
      shift = 0
      update()
      return
    }
    if (!override && k === 'Shift') {
      shift = shift === 2 ? 0 : t - lastShift < 290 ? 2 : 1 - shift
      lastShift = t
      update()
      return
    }
    lastShift = -400
    if (!override && ['123', 'ABC', '#+=', 'Smile'].includes(k)) {
      layout =
        k === '123' ? numerals : k === 'ABC' ? rows : k === '#+=' ? symbols : layout === faces ? rows : faces
      shift = 0
      update()
      return
    }
    let value = k
    if (override == null && layout === rows && k.length === 1) value = shifted() ? k : k.toLowerCase()
    if (shift === 1 && i < 27) {
      shift = 0
      update()
    }
    steps.push({ value, time: t + (reduced.matches ? 0 : 35) })
    if (value !== ' ' && value !== 'Backspace' && value !== 'Enter') {
      stamp = t
      side = (places[i].x - 720) / 720
    }
    wake()
  }
  function feed(value) {
    queue.push(...[...value.replace(/\r\n?/g, '\n')].slice(0, 4000))
    wake()
  }
  function commit(c, id) {
    const v = c === '\n' ? 'Enter' : c
    const index = [layout, rows, numerals, symbols, faces]
      .map((bank) => bank.indexOf(v.length === 1 ? v.toUpperCase() : v))
      .find((n) => n >= 0)
    press(index ?? 30, v, id)
  }
  function keydown(e) {
    if (sheet.open || e.altKey || e.metaKey || e.ctrlKey || e.isComposing || e.key === 'Tab') return
    if (e.key === 'Escape') {
      e.preventDefault()
      if (queue.length) {
        queue.length = 0
        return
      }
      open()
      return
    }
    if (e.key === 'Shift') {
      hardShift = true
      update()
      return
    }
    if (e.target.matches('button:focus-visible') && ['Enter', ' '].includes(e.key)) return
    if (e.key.length === 1 || ['Backspace', 'Enter'].includes(e.key)) {
      e.preventDefault()
      if (e.target.matches('button')) e.target.blur()
      queue.length = 0
      commit(e.key, e.code || e.key)
    }
  }
  function keyup(e) {
    if (e.key === 'Shift') {
      hardShift = false
      update()
    }
    release(e.code || e.key)
  }
  function blur() {
    for (const id of held.keys()) release(id)
    if (hardShift) {
      hardShift = false
      if (!dead) update()
    }
    for (const timer of repeats.values()) clearTimeout(timer)
    repeats.clear()
  }
  function paste(e) {
    if (!sheet.open) {
      e.preventDefault()
      feed(e.clipboardData.getData('text/plain'))
    }
  }
  function suspend() {
    blur()
    flushStrikes()
  }
  const endContact = (e) => release(e.pointerId)
  const events = {
    keydown,
    keyup,
    blur,
    paste,
    resize,
    pointerup: endContact,
    pointercancel: endContact,
    pagehide: suspend,
    pageshow: wake,
  }
  for (const [name, fn] of Object.entries(events)) window.addEventListener(name, fn)
  function wake() {
    if (!dead && !frame) frame = requestAnimationFrame(tick)
  }
  function tick() {
    frame = 0
    const t = performance.now()
    if (queue.length && t >= nextTime) {
      commit(queue.shift())
      nextTime = t + 58
    }
    let active = !!(queue.length || steps.length)
    while (steps.length && steps[0].time <= t) mark(steps.shift().value)
    for (let i = 0; i < 32; i++) {
      const a = motion[i],
        x = t - a.t,
        z = t - Math.max(a.t + 50, a.up)
      // Fast dip, cushioned stop, then a small damped overshoot on release.
      let v
      if (x < 32) {
        const phase = clamp(x / 32)
        v = a.from + (1 - a.from) * ease(phase) - (a.ratchet ? 0.26 * Math.sin(Math.PI * phase) : 0)
      } else if (z < 0) v = 1 - 0.036 * Math.sin(Math.PI * clamp((x - 32) / 18))
      else if (z < 204) v = 1 - spring(z / 1000, 34, 31)
      else v = 0
      if (x < 50 || (z >= 0 && z < 204)) active = true
      down[i] = v * (reduced.matches ? 0.35 : 1)
    }
    const u = clamp((t - slide) / duration)
    if (u < 1) active = true
    const frac = travel
      ? ease(u) + 0.024 * Math.sin(12 * u) * Math.sin(Math.PI * u)
      : 1 - (1 - u) ** 3 * Math.cos(u * 4)
    at = prev + (target - prev) * frac
    const offs = (16.5 - at) * cell * 0.215
    const sw = paper.clientWidth / station.clientWidth
    paper.style.transform = 'translateX(' + offs / 11.37 + '%)'
    const carriage = 720 + (((at - 16.5) * cell + offs) * 1440 * sw) / 1137
    handle.style.left = clamp(14.5 + (offs * sw) / 11.37, 7, 24) + '%'
    if (!leverStart && leverThrow > 0) {
      leverThrow = Math.max(0, leverThrow - 0.105)
      active = true
    }
    const dt = t - stamp
    let power = dt < 35 ? ease(dt / 35) : 1 - ease((dt - 35) / 75)
    if (dt < 112) active = true
    kb.draw(
      down,
      carriage,
      reduced.matches ? 0 : power,
      side,
      reduced.matches ? 0 : Math.max(leverThrow, travel ? Math.sin(Math.PI * Math.sqrt(u)) : 0),
      (offs * sw * 1440) / 1137,
    )
    if (active) wake()
  }
  resize()
  update()
  document.fonts.load('48px CourierPrime').then(() => {
    if (!dead) paint()
  })
  return () => {
    flushStrikes()
    dead = true
    blur()
    cancelAnimationFrame(frame)
    display.removeEventListener('webglcontextrestored', wake)
    kb.destroy()
    for (const [name, fn] of Object.entries(events)) removeEventListener(name, fn)
  }
}

// Inlined once per standalone game, before the game installs its input listeners.
;(() => {
  const script = document.currentScript
  const id = script.dataset.violetSound
  const key = 'violet.audio.' + id
  let preference
  try {
    preference = localStorage.getItem(key)
  } catch {}
  let enabled = preference !== 'off'
  let native, host, button, speaker, waves, slash
  const outputs = new Map()

  // Route only this game's final mix. Keep clocks, transport and game-specific
  // levels intact during a mute or an audio-context rebuild.
  function output(context) {
    if (!outputs.has(context)) {
      const gain = context.createGain()
      gain.gain.value = enabled ? 1 : 0
      gain.connect(context.destination)
      outputs.set(context, gain)
      context.addEventListener('statechange', () => {
        if (context.state === 'closed') outputs.delete(context)
      })
    }
    return outputs.get(context)
  }
  function paint(animate) {
    if (!button) return
    button.setAttribute('aria-pressed', String(enabled))
    button.title = enabled ? 'Mute sound (M)' : 'Turn sound on (M)'
    host.dataset.sound = enabled ? 'on' : 'off'
    waves.hidden = !enabled
    slash.hidden = enabled
    if (!animate || matchMedia('(prefers-reduced-motion:reduce)').matches) return
    speaker.animate?.(
      [
        { transform: 'scale(.83) rotate(-6deg)' },
        { transform: 'scale(1.09) rotate(2deg)' },
        { transform: 'none' },
      ],
      { duration: 190, easing: 'ease-out' },
    )
    const mark = enabled ? waves : slash
    mark.animate?.(
      enabled
        ? [
            { transform: 'translateX(-4px)', opacity: 0 },
            { transform: 'none', opacity: 1 },
          ]
        : [{ clipPath: 'inset(0 0 100% 0)' }, { clipPath: 'inset(0)' }],
      { duration: 170, easing: 'ease-out' },
    )
  }
  function set(on, remember = true) {
    if (enabled === on) return
    enabled = on
    if (remember) {
      preference = enabled ? 'on' : 'off'
      try {
        localStorage.setItem(key, preference)
      } catch {}
    }
    for (const [context, bus] of outputs) {
      const now = context.currentTime
      bus.gain.cancelScheduledValues(now)
      if (context.state !== 'running') {
        bus.gain.value = enabled ? 1 : 0
        continue
      }
      bus.gain.setValueAtTime(bus.gain.value, now)
      bus.gain.linearRampToValueAtTime(enabled ? 1 : 0, now + 0.014)
    }
    paint(remember)
  }
  function sync() {
    if (native) set(!!native.read())
  }
  function bind(read, flip) {
    native = { read, flip }
    if (preference && enabled !== !!read()) flip()
    set(!!read(), false)
  }
  function toggle() {
    if (native) {
      native.flip()
      sync()
    } else set(!enabled)
  }
  window.violetSound = {
    output,
    bind,
    sync,
    get enabled() {
      return enabled
    },
  }

  // The host isolates the little ink stamps from game canvas and button CSS.
  // Stop just these events at capture so a tap cannot also launch or steer.
  function guard(e) {
    const keyboard = e.type.startsWith('key')
    if (
      keyboard &&
      e.code === 'KeyM' &&
      !e.altKey &&
      !e.ctrlKey &&
      !e.metaKey &&
      !e.target?.matches?.('input,textarea,[contenteditable=true]')
    ) {
      e.preventDefault()
      e.stopImmediatePropagation()
      if (e.type === 'keydown' && !e.repeat) toggle()
      return
    }
    if (host && e.target === host && (!keyboard || ['Enter', 'Space'].includes(e.code))) {
      e.stopImmediatePropagation()
      if (e.type === 'click') {
        toggle()
        if (e.detail) button.blur()
      }
    } else if (native && (e.type === 'click' || e.type === 'pointerup' || e.type === 'keyup')) {
      requestAnimationFrame(sync)
    }
  }
  for (const type of [
    'pointerdown',
    'pointerup',
    'pointercancel',
    'pointermove',
    'touchstart',
    'touchend',
    'touchcancel',
    'touchmove',
    'mousedown',
    'mouseup',
    'click',
    'dblclick',
    'keydown',
    'keyup',
  ])
    addEventListener(type, guard, { capture: true, passive: !type.startsWith('key') })

  // Pencil marks at 32 x 28. Uneven edges are intentional. Stamps use
  // distinct layers so the cone stays put while the waves come in.
  const cone = [
    '           .##',
    '          ###@',
    '         ###.#',
    '        ##. .#',
    '       ##   ##',
    '      ##    ##',
    '     ##     .#',
    ' ####@      .#',
    '#####       ##',
    '##  #       ##',
    '#.  #       .#',
    '##  @.      ##',
    '##  ##       #',
    '##  .#       #',
    '.####@       #',
    '  ####@     ##',
    '      ##    ##',
    '       ##   .#',
    '        ##   #',
    '         ##. #',
    '          ##@#',
    '           ###',
    '            #.',
  ]
  const echo = [
    '      ##',
    '      .##',
    '        ##',
    '         ##',
    '##.      .#',
    ' ##       ##',
    '  ##      ##',
    '  .#       #',
    '   ##      #',
    '   ##      ##',
    '   .#      ##',
    '   ##      #',
    '   ##      #',
    '  .#      ##',
    '  ##      ##',
    ' .##     .#',
    ' ##      ##',
    ' .      ##',
    '       ##',
    '      .#',
  ]
  function stamp(rows, x, y) {
    const c = document.createElement('canvas')
    c.width = 32
    c.height = 28
    const pen = c.getContext('2d')
    pen.fillStyle = script.dataset.ink === 'dark' ? '#221e1b' : '#fffdf4'
    rows.forEach((row, j) =>
      [...row].forEach((mark, i) => {
        if (mark === ' ') return
        pen.globalAlpha = mark === '.' ? 0.44 : mark === '@' ? 0.77 : 1
        pen.fillRect(x + i, y + j, 1, 1)
      }),
    )
    button.append(c)
    return c
  }
  function mount() {
    const dock = script.dataset.dock
    const frame = dock && document.querySelector(dock)
    const root = document.createElement('violet-speaker')
    host = root
    root.id = 'violet-sound'
    const shadow = root.attachShadow({ mode: 'open' })
    const style = document.createElement('style')
    style.textContent = `
    :host{display:block;position:fixed;z-index:2147483600;width:44px;height:44px;pointer-events:auto;
      user-select:none;-webkit-user-select:none;-webkit-tap-highlight-color:transparent;touch-action:manipulation}
    button{display:grid;place-items:center;width:100%;height:100%;padding:0;margin:0;appearance:none;border:0;
      background:transparent;cursor:pointer;touch-action:manipulation;outline-offset:-3px;outline-color:currentColor;
      color:${script.dataset.ink === 'dark' ? '#302820' : '#fff'}}
    canvas{pointer-events:none;grid-area:1/1;display:block;width:var(--speaker-width,27px);height:auto;
      filter:${script.dataset.ink === 'dark' ? 'drop-shadow(0 0 1px #fff) drop-shadow(0 1px 1px #fffd)' : 'drop-shadow(0 1px 1px #180e08ee) drop-shadow(0 0 2px #1a0d08bb)'}}
    canvas[hidden],button[data-raster=true] canvas{display:none}
    button[data-raster=true]{cursor:pointer}
    button:active{transform:scale(.91)}
    `
    button = document.createElement('button')
    button.type = 'button'
    button.setAttribute('aria-label', 'Sound')
    shadow.append(style, button)
    speaker = stamp(cone, 2, 2)
    waves = stamp(echo, 18, 4)
    slash = stamp(
      [
        '##       ##',
        ' ##     ##',
        '  ##   ##',
        '   ## ##',
        '    ###',
        '    ###',
        '   #####',
        '  ##  ###',
        ' ##    ##',
        '##      ##',
      ],
      18,
      9,
    )
    for (const c of button.children) c.setAttribute('aria-hidden', 'true')
    paint(false)
    const inline = id === 'mad-max' && !!frame
    const slot = document.querySelector(script.dataset.slot || 'violet-null')
    if (slot) {
      slot.style.visibility = 'hidden'
      slot.tabIndex = -1
      slot.setAttribute('aria-hidden', 'true')
    }
    function locate() {
      const parent = document.fullscreenElement || (inline ? frame : document.body)
      if (host.parentElement !== parent) parent.append(host)
      if (inline) return
      const rect = (slot || frame)?.getBoundingClientRect()
      const width = document.documentElement.clientWidth,
        height = document.documentElement.clientHeight
      if (id === 'violet-chess' && rect) {
        const scale = rect.width / 360
        const cx = rect.right - 23 * scale
        const cy = rect.top + (frame.height >= 392 ? 18 : 10) * scale
        root.style.left = Math.max(0, Math.min(width - 44, cx - 22)) + 'px'
        root.style.top = Math.max(0, Math.min(height - 44, cy - 22)) + 'px'
        // The rasterizer owns this mark so it shares the game's pixel grid.
        button.dataset.raster = 'true'
        return
      }
      const western = id === 'dead-west' || id === 'night-hunt'
      const menu = western ? frame?.querySelector('.high-moon') : null
      const playing = menu?.dataset.state === 'play'
      if (menu && !root.dataset.tracking) {
        new MutationObserver(locate).observe(menu, { attributes: true, attributeFilter: ['data-state'] })
        root.dataset.tracking = 'true'
      }
      if (menu) {
        // Night Hunt draws a physical speaker in its title raster. While
        // riding, put the live control opposite the pause target.
        button.dataset.raster = String(id === 'night-hunt' && !playing)
        root.style.left = root.style.right = 'auto'
      }
      const left = script.dataset.left !== undefined || playing
      const y = menu
        ? Math.max(0, rect.height * 0.06125 - 22)
        : id === 'chesstable'
          ? -50
          : +(script.dataset.top || 4)
      const x = +(script.dataset.inset || 5)
      const x0 = left ? rect?.left || 0 : width - (rect?.right || width)
      const edge = left ? 'left' : 'right'
      const start = slot ? (rect.width - 44) / 2 : x
      const top = (rect?.top || 0) + (slot ? (rect.height - 44) / 2 : y)
      root.style[edge] =
        'max(env(safe-area-inset-' + edge + '),' + Math.max(0, Math.round(x0 + start)) + 'px)'
      root.style.top = 'max(env(safe-area-inset-top),' + Math.max(0, Math.round(top)) + 'px)'
    }
    const resize = () => requestAnimationFrame(locate)
    if ((frame || slot) && window.ResizeObserver) new ResizeObserver(resize).observe(slot || frame)
    addEventListener('resize', resize)
    addEventListener('pageshow', resize)
    document.addEventListener('fullscreenchange', locate)
    locate()
  }
  if (document.readyState === 'loading')
    document.addEventListener('DOMContentLoaded', mount, { once: true })
  else mount()
})()

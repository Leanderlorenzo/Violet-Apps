// Launcher adapter for Violet's 360 × 800 glass. The iframe never gets
// recreated, navigated or reparented when turning the handset.
export function desktopTurn({ stage, glass, rig, frame, draw, reduced }) {
  let progress = 0,
    job = 0,
    closing = false
  // The button travels with the app inside the glass. Only the active
  // game frame can request the host's handset animation.
  function notify(wide) {
    frame.contentWindow?.postMessage({ type: 'violet:madmax-orientation', wide }, '*')
  }
  function request(e) {
    if (
      e.source !== frame.contentWindow ||
      e.data?.type !== 'violet:madmax-turn' ||
      typeof e.data.wide !== 'boolean'
    )
      return
    toggle(e.data.wide)
  }
  window.addEventListener('message', request)
  notify(false)
  const smooth = (x) => (x <= 0 ? 0 : x >= 1 ? 1 : x * x * (3 - 2 * x))
  const px = (x) => x + 'px'
  function toggle(next) {
    if (closing) return
    cancelAnimationFrame(job)
    notify(next)
    const t0 = performance.now(),
      from = progress,
      to = +next
    const duration = (next ? 878 : 744) * Math.sqrt(Math.abs(to - from))
    function tick(now) {
      const t = reduced.matches || !duration ? 1 : Math.min(1, (now - t0) / duration)
      progress = from + (to - from) * t
      draw()
      if (t < 1) job = requestAnimationFrame(tick)
      else if (stage.getRootNode().activeElement !== frame) frame.focus({ preventScroll: true })
    }
    tick(t0)
  }
  const hand = rig.querySelector(':scope > canvas')
  const tools = stage.querySelector('.grip-tools')
  function resize(wide, box, pop) {
    if (wide) {
      const { width, height, unitX, unitY, fit } = box
      // The game renders native landscape pixels. Reveal them with the edges
      // of the glass so the WebGL buffers change size only once per turn.
      frame.style.width = px(width)
      frame.style.height = px(height)
      frame.style.left = '180px'
      frame.style.top = '400px'
      frame.style.transformOrigin = '50% 50%'
      frame.style.transform =
        'translate(-50%,-50%) rotate(90deg) scale(' + 1 / (unitY * fit) + ',' + 1 / (unitX * fit) + ')'
      glass.style.overflow = 'visible'
      glass.style.contain = 'layout'
      const sx = Math.max(0, (width - 800 * unitY * fit) * 0.5) * (1 - pop)
      const sy = Math.max(0, (height - 360 * unitX * fit) * 0.5) * (1 - pop)
      frame.style.clipPath =
        pop === 1
          ? 'none'
          : 'inset(' + px(sy) + ' ' + px(sx) + ' round ' + px(29 * unitX * fit * (1 - pop)) + ')'
    } else if (frame.style.width) {
      for (const key of ['width', 'height', 'left', 'top', 'transformOrigin', 'transform', 'clipPath'])
        frame.style[key] = ''
      glass.style.overflow = glass.style.contain = ''
    }
    if (hand) hand.style.opacity = pop ? String(1 - pop) : ''
    tools?.toggleAttribute('data-madmax-wide', wide)
  }
  function apply(box, launch) {
    const u = progress * launch
    if (!u) {
      if (frame.style.width) resize(false, box, 0)
      return false
    }
    const { x, y, x1, y1, fit, scale } = box
    const angle = smooth((u - 0.03) / 0.77)
    const wide = angle >= 0.5
    const zoom = smooth((u - 0.25) / 0.75)
    const pop = smooth((u - 0.64) / 0.36)
    const tilt = -90 * angle - 1.6 * Math.sin(Math.PI * smooth((u - 0.6) / 0.4))
    const size = (scale + (fit - scale) * zoom) * (1 - 0.11 * Math.sin(Math.PI * angle))
    const cx = x + (x1 - x) * smooth(launch)
    // The stock handset sits at 50.2% of the stage. Level it at full bleed.
    const cy = y + (y1 - y - box.height * 0.002 * pop) * smooth(launch) + 8 * Math.sin(Math.PI * angle)
    rig.style.transform =
      'translate(' +
      px(cx) +
      ',' +
      px(cy) +
      ') rotate(' +
      tilt +
      'deg) scale(' +
      (1 + (size - 1) * smooth(launch)) +
      ') translate(' +
      px(-x) +
      ',' +
      px(-y) +
      ')'
    resize(wide, box, pop)
    frame.toggleAttribute('data-upright', !wide)
    frame.style.opacity = String(smooth(Math.abs(angle - 0.5) / 0.27) * smooth((launch - 0.44) / 0.44))
    frame.style.pointerEvents = launch === 1 && progress === 1 ? 'auto' : 'none'
    return true
  }
  return {
    apply,
    close() {
      cancelAnimationFrame(job)
      window.removeEventListener('message', request)
      closing = true
    },
    destroy() {
      cancelAnimationFrame(job)
      resize(false, null, 0)
      window.removeEventListener('message', request)
    },
  }
}

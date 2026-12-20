import { camera, uni, clamp, cos, wrap } from './core.js'

// A bearing at infinity. Translation, pitch and pursuit zoom can't make
// the light grow or shift, and there is no destination to collide with.
const direction = 0.27
export function horizonGuide() {
  const corner = document.getElementById('bearing')
  function hide() {
    uni.beacon.value.set(0, 0, 0, 0)
    corner.hidden = true
  }
  function show(t, camA) {
    const angle = wrap(direction - camA)
    const u = 0.5 + (Math.tan(clamp(angle, -1.53, 1.53)) * 0.86) / Math.max(0.92, camera.aspect)
    const off = u < 0.035 || u > 0.965
    const pulse = 0.5 + 0.5 * cos(t * 2.42)
    const glow = 0.38 + 0.17 * pulse + 0.24 * pulse ** 3 * (0.72 + 0.28 * cos(t * 1.23))
    uni.beacon.value.set(clamp(u, 0.044, 0.956), 0.83, glow * (off ? 0.54 : 1), off ? 0.37 : 0.88)
    if (corner.hidden === off) corner.hidden = !off
    if (off) {
      const right = u > 0.5
      const arrow = right ? '›' : '‹'
      if (corner.textContent === arrow) return
      corner.textContent = arrow
      corner.style.left = right ? 'auto' : '2.1%'
      corner.style.right = right ? '2.1%' : 'auto'
    }
  }
  return { show, hide }
}

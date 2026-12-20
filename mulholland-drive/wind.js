import { T, clamp, damp, sin, cos } from './core.js'

// The shared portrait geometry stays immutable. Keep the crown attached
// and move the longer locks in the head's local coordinates.
export function windRig(head, index) {
  const g = (head.geometry = head.geometry.clone()),
    source = g.getAttribute('position')
  const coords = new Float32Array(source.count * 3)
  const ends = []
  for (let i = 0; i < source.count; i++) {
    const x = source.getX(i),
      y = source.getY(i),
      z = source.getZ(i),
      j = i * 3
    coords[j] = x
    coords[j + 1] = y
    coords[j + 2] = z
    if (g.getAttribute('kind').getX(i) !== 19 || y > 0.086) continue
    const w = clamp((0.087 - y) / (index ? 0.3 : 0.235))
    const weight = w * w * clamp((z + 0.1) * 8 + 0.4)
    ends.push({ j, x, y, z, weight, phase: index * 2.3 + x * 16 + z * 6 - w * 2.75 })
  }
  const pos = new T.BufferAttribute(coords, 3).setUsage(T.DynamicDrawUsage)
  g.setAttribute('position', pos)
  g.boundingSphere.radius += 0.34
  let air = 0,
    cross = 0,
    lag = 0
  return (dt, t, car, yaw) => {
    if (car.v === 0 && t === 0) air = cross = lag = 0
    air = damp(air, clamp(car.v / 17), 6.2, dt)
    cross = damp(cross, clamp(car.roll * 7.4 + car.steer * 0.27, -1, 1), 6, dt)
    lag = damp(lag, cross, 8, dt)
    const left = cos(yaw),
      front = sin(yaw),
      cycle = t * (index ? 10.73 : 12.09)
    const wind = air * (index ? 0.157 : 0.131)
    const swing = (lag * 0.122 + sin(t * 5.17 + index) * 0.024) * air
    for (const { j, x, y, z, weight: w, phase: k } of ends) {
      const gust = sin(cycle + k) + 0.36 * sin(t * 19.35 + k * 2)
      const arm = swing + 0.024 * air * gust + 0.004 * sin(2.7 * t + k)
      const trail = wind * (1 + 0.135 * sin(t * 6.37 + k) + 0.063 * gust)
      coords[j] = x + w * (arm * left - trail * front)
      coords[j + 1] = y + w * air * (0.081 + 0.026 * gust + 0.019 * sin(cycle * 0.6 + k) + car.pitch * 0.2)
      coords[j + 2] = z + w * (trail * left + arm * front)
    }
    pos.needsUpdate = true
  }
}

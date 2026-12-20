import {
  T,
  feedbackScene,
  scene,
  camera,
  Build,
  group,
  mesh,
  uni,
  PI,
  cos,
  sin,
  clamp,
  exp,
  max,
  min,
} from './core.js'
import { smoke } from './effects.js'

// Each lobe has a triangular core and an irregular shell. Twist the outer
// tongues into a fresh silhouette as the hot centre collapses.
export function flame(parent, i) {
  const b = new Build()
  for (let j = 0; j < 9; j++) {
    const a = (j * PI * 2) / 9,
      b0 = a + (PI * 2) / 9
    function point(f, r, z) {
      return [cos(f) * r, sin(f) * r, z]
    }
    const L = i ? 0.54 : 1.08
    const root = point(a, 0.054, 0),
      root1 = point(b0, 0.054, 0)
    const p = point(a, 0.139, -0.26 * L),
      q = point(b0, 0.139, -0.26 * L)
    const tip = point(a + 0.3, 0.019, -L * (0.74 + 0.11 * sin(j * 5.1)))
    b.q(root, root1, q, p, 0xfffce9, 40)
    b.tri(p, q, tip, 0xffce64, 40)
    b.tri(p, q, point(a + 0.11, 0.216, -(0.38 + 0.23 * cos(j * 7)) * L), 0xff8a29, 41)
  }
  const o = b.done(parent)
  o.layers.set(3)
  return o
}
export function strobes(h) {
  const finish = confirmations()
  const parent = group(h.rider.tip)
  parent.scale.setScalar(1.134)
  const jets = Array.from({ length: 6 }, (_, i) => flame(parent, i))
  // A segmented white hit marker built out of small beveled prisms in
  // the same world space as the metal chips. Buildings occlude it.
  const marker = group(scene)
  // Each notch has a charcoal edge behind the raised white face so it
  // stays legible against orange fire, pale roofs and dark asphalt.
  function blade(length, w, tip) {
    const b = new Build()
    b.tube([0, -0.023, -0.066], [0, length + 0.027, -0.066], w + 0.027, tip + 0.024, 0x150d13, 0, 6)
    b.tube([0, 0, 0], [0, length, 0], w, tip, 0xffffff, 42, 6)
    return b.geo()
  }
  const notch = blade(0.31, 0.044, 0.066),
    point = blade(0.111, 0.068, 0.054)
  const arms = Array.from({ length: 4 }, (_, i) => {
    const piece = mesh(notch, marker),
      tip = mesh(point, marker)
    const a = -PI * 0.25 - i * PI * 0.5
    piece.rotation.z = tip.rotation.z = a
    piece.layers.set(3)
    tip.layers.set(3)
    return { piece, tip, x: -sin(a), y: cos(a) }
  })
  const sight = new T.Vector3()
  let previous = null,
    localX = 0,
    localZ = 0
  const streak = new Build().tube([0, 0, 0], [0, 1, 0], 0.008, 0.029, 0xffd593, 40, 5).done(scene)
  streak.layers.set(3)
  const origin = new T.Vector3(),
    target = new T.Vector3(),
    dir = new T.Vector3(),
    up = new T.Vector3(0, 1, 0)
  let serial = 0,
    tick = 0,
    hitId = -1,
    age = 1
  function reset() {
    finish.reset()
    tick = serial = 0
    hitId = -1
    age = 1
    previous = null
    streak.visible = marker.visible = parent.visible = false
    uni.flare.value.w = uni.strike.value.w = 0
  }
  reset()
  return {
    reset,
    confirm: finish.add,
    draw(dt, s) {
      if (!s) {
        reset()
        return
      }
      finish.draw(dt)
      const a = uni.flare.value,
        b = uni.strike.value
      if (serial !== s.count) {
        serial = s.count
        tick = 0
        h.rider.tip.getWorldPosition(origin)
        if (serial % 3 === 1) smoke(origin.x, origin.y, origin.z, sin(h.a) * h.v * 3, -cos(h.a) * h.v * 3)
      } else tick += dt
      if (hitId !== s.hitId) {
        age = 0
        hitId = s.hitId
      } else age += dt
      a.w = b.w = 0
      const life = s.alternate ? 0.108 : 0.048
      parent.visible = serial > 0 && tick < life
      streak.visible = false
      if (parent.visible) {
        const k = tick / life
        h.rider.tip.getWorldPosition(origin)
        const factor = (s.alternate ? 1.26 : 0.87) + 0.16 * sin(serial * 13)
        for (let j = 0; j < jets.length; j++) {
          const f = jets[j],
            theta = j * 1.257 + serial * 5.93
          const open = j ? 0.98 + 0.29 * sin(j * 4 + serial) + k * 0.62 : 0
          f.rotation.set(open * cos(theta), open * sin(theta), theta + k * 3.41)
          const len = j ? 0.83 + 0.44 * sin(j * 2.35 + serial * 12.9) : factor
          const r = (j ? 1.23 : 2.04) * (1 - k ** 1.86)
          f.scale.set(r, r, (j ? 2.38 : 1.88) * len * (1 - k ** 1.42) * (1 + 0.14 * sin(k * 5.2)))
        }
        a.set(origin.x, origin.y, origin.z, (s.alternate ? 2.58 : 1.81) * (1 - k) ** 1.52 * factor)
        if (s.aim && tick < 0.043 && (s.lock?.aircraft || serial % 3 !== 1)) {
          const aim = s.aim
          target.set(aim.x, aim.y, aim.z)
          dir.subVectors(target, origin)
          const u = clamp(0.15 + tick * 13.2)
          streak.position.copy(origin).addScaledVector(dir, u)
          streak.scale.y = min(s.lock?.aircraft ? 3.25 : 2.16, dir.length() * 0.32)
          streak.quaternion.setFromUnitVectors(up, dir.normalize())
          streak.visible = true
        }
      }
      const duration = 0.163
      marker.visible = !!s.mark && age < duration
      if (marker.visible) {
        const { car, dx, dz, down, hp } = s.mark
        const u = age / duration,
          w = cos(car.a),
          q = sin(car.a)
        const x = car.x + dx * w - dz * q,
          z = car.z + dx * q + dz * w
        b.set(x, car.aircraft ? car.y : 1.23, z, 1.19 * max(0, 1 - age / 0.075) ** 2)
        // Soften the travel between hits in one burst while keeping the
        // flash and the shower of metal precisely at the contact point.
        const lag = previous === car ? 1 - exp(-dt * 31) : 1
        previous = car
        localX += (dx * 0.63 - localX) * lag
        localZ += ((dz - 1.45) * 0.5 - localZ) * lag
        marker.visible = !down
        marker.position.set(
          car.x + localX * w - localZ * q,
          car.aircraft ? car.y + 0.61 : car.unit ? 1.91 : 1.31,
          car.z + localX * q + localZ * w,
        )
        sight.subVectors(camera.position, marker.position).normalize()
        marker.position.addScaledVector(sight, car.aircraft ? 2.51 : 1.91)
        marker.quaternion.copy(camera.quaternion)
        const size = clamp(camera.position.distanceTo(marker.position) / 84, 0.72, 1.32)
        const snap = 1 - clamp(age / 0.054)
        const pop = 1.09
        marker.scale.setScalar(size * pop)
        const exit = clamp((u - 0.57) / 0.43)
        const spread = 0.135 + 0.157 * snap * snap + exit * exit * 0.123
        const remain = Math.ceil(hp * 4)
        for (let i = 0; i < 4; i++) {
          const { piece, tip, x, y } = arms[i]
          piece.position.set(x * spread, y * spread, 0)
          piece.scale.set((1.02 + 0.19 * snap) * (1 - exit ** 3), 1 - exit ** 2, 1 - exit ** 2)
          tip.visible = i < remain
          if (tip.visible) {
            const r = spread + 0.42
            tip.position.set(x * r, y * r, 0)
            tip.scale.setScalar(1 - exit ** 2)
          }
        }
      } else previous = null
    },
  }
}

// The red break is a separate world-space effect. A new white hit cannot
// replace it, and the hot core of the explosion cannot erase its outline.
function confirmations() {
  const outline = new Build(),
    red = new Build(),
    flecks = new Build()
  for (let i = 0; i < 4; i++) {
    const a = PI * (0.25 + i * 0.5),
      p = (r) => [r * cos(a), r * sin(a), 0]
    outline.tube(p(0.064), p(0.789), 0.11, 0.158, 0x25060b, 0, 6)
    red.tube(p(0.117), p(0.734), 0.065, 0.102, 0xff1723, 0, 6)
    flecks.tube(p(0.858), p(1.037), 0.084, 0.033, 0xff3631, 0, 5)
  }
  const material = new T.ShaderMaterial({
    vertexShader: `attribute vec3 tint; varying vec3 ink;void main(){ink=tint;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`,
    fragmentShader: `varying vec3 ink;void main(){gl_FragColor=vec4(ink,1.);}`,
    depthWrite: false,
    depthTest: false,
    transparent: true,
    side: T.DoubleSide,
  })
  material.forceSinglePass = true
  const geos = [outline.geo(), red.geo(), flecks.geo()]
  const slots = Array.from({ length: 3 }, () => {
    const node = group(feedbackScene)
    node.name = 'Red confirmation'
    node.renderOrder = 200
    const parts = geos.map((g, i) => {
      const m = mesh(g, node, material)
      m.layers.set(3)
      m.renderOrder = 200 + i
      return m
    })
    return { node, parts }
  })
  let cursor = 0
  return {
    reset() {
      for (const q of slots) q.node.visible = false
    },
    add(car) {
      const q = slots[cursor++ % slots.length]
      q.node.visible = true
      q.age = 0
      q.car = car
    },
    draw(dt) {
      for (const q of slots) {
        if (!q.node.visible) continue
        const { node, parts, car } = q
        const u = q.age / 0.429
        q.age += dt
        if (u >= 1) {
          node.visible = false
          continue
        }
        const lift = car.aircraft ? car.y + 0.42 : (car.unit ? 1.84 : 1.4) + min(1, car.y || 0)
        node.position.set(car.x, lift + 0.48 * u, car.z)
        node.quaternion.copy(camera.quaternion)
        const size = camera.position.distanceTo(node.position) * Math.tan((camera.fov * PI) / 360) * 0.046
        const punch = 1 - clamp(u / 0.187),
          exit = clamp((u - 0.65) / 0.35)
        node.scale.setScalar(
          size * (1 + 0.43 * punch ** 2 + 0.089 * sin(PI * clamp(u / 0.57))) * (1 - exit ** 2),
        )
        parts[2].visible = u < 0.39
        parts[2].scale.setScalar(0.87 + 1.54 * u)
      }
    },
  }
}

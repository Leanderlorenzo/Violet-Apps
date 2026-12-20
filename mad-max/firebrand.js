// Effects for the two fictional salvage props. The heavy firebrand has its
// own, visibly longer air time and an arcing trail of hot fragments.
import { T, Build, scene, mat, sin, cos, TAU, clamp, min } from './core.js'
export function makeFirebrand(b) {
  const shell = 0x913219,
    black = 0x33272a,
    cream = 0xf3c18a
  b.tube([0, 0.038, -0.34], [0, 0.038, -0.878], 0.121, 0.158, shell, 3, 9)
  for (const z of [-0.42, -0.691, -0.873])
    b.tube([0, 0.038, z], [0, 0.038, z - 0.051], 0.168, 0.159, black, 8, 10)
  for (let s of [-1, 1]) {
    b.tube([s * 0.137, 0.057, -0.456], [s * 0.212, 0.119, -1.113], 0.034, 0.016, cream, 8, 5)
    b.tube([s * 0.126, -0.016, -0.56], [s * 0.306, -0.091, -0.744], 0.051, 0.009, 0xb47a4e, 8, 6)
  }
  b.tube([0, 0.037, -0.914], [0, 0.038, -1.074], 0.099, 0.073, 0xff7222, 40, 8)
  b.tube([0, 0.037, -1.076], [0, 0.039, -1.172], 0.071, 0.001, cream, 40, 7)
}
export function makeRattler(b) {
  for (let j = 0; j < 5; j++) {
    const t = (j * TAU) / 5
    b.tube(
      [0.093 * cos(t), 0.093 * sin(t), -0.491],
      [0.096 * cos(t), 0.096 * sin(t), -0.782],
      0.041,
      0.039,
      0xa67b4e,
      8,
      6,
    )
  }
  for (let s of [-1, 1]) {
    b.tube([s * 0.099, 0.019, -0.27], [s * 0.128, 0.019, -0.27], 0.132, 0.146, 0x622820, 3, 8)
    b.tube([s * 0.129, 0.019, -0.27], [s * 0.134, 0.019, -0.27], 0.081, 0.075, 0xf76626, 8, 7)
  }
  b.tube([0, 0, -0.697], [0, 0, -0.746], 0.147, 0.142, 0x352827, 8, 9)
}
export function fireTrail(h) {
  const b = new Build()
  b.tube([0, -0.33, 0], [0, 0.24, 0], 0.104, 0.127, 0xfd4a09, 41, 6)
  b.tube([0, 0.24, 0], [0, 0.744, 0], 0.185, 0, 0xffed8a, 40, 6)
  for (let i = 0; i < 5; i++) {
    let a = (i * TAU) / 5
    b.tube(
      [0.103 * cos(a), -0.27, 0.103 * sin(a)],
      [0.219 * cos(a), -0.48, 0.219 * sin(a)],
      0.076,
      0.016,
      0x382829,
      0,
      4,
    )
  }
  const dart = b.done(scene)
  dart.layers.set(3)
  const tail = new Build()
  tail.tube([0, -0.5, 0], [0, 0.5, 0], 0.033, 0.104, 0xffb12b, 40, 5)
  tail.tube([0, -0.59, 0], [0, 0.32, 0], 0.019, 0.129, 0xfe5011, 41, 5)
  const stream = new T.InstancedMesh(tail.geo(), mat, 16)
  stream.frustumCulled = false
  stream.layers.set(3)
  scene.add(stream)
  const start = new T.Vector3(),
    end = start.clone(),
    here = start.clone(),
    last = start.clone(),
    along = start.clone()
  const obj = new T.Object3D(),
    Y = new T.Vector3(0, 1, 0)
  let owner = null
  function fly(f) {
    const live = !!f?.alternate
    stream.visible = dart.visible = live
    if (!live) {
      owner = null
      return
    }
    const { dx, dz, c } = f,
      co = cos(c.a),
      sn = sin(c.a),
      u = clamp(1 - f.after / f.span)
    if (owner !== f) {
      owner = f
      h.rider.tip.getWorldPosition(start)
    }
    end.set(
      c.x + dx * co - dz * sn,
      c.aircraft ? c.y : f.contact ? c.y + c.height * 0.64 : 0.04,
      c.z + dx * sn + dz * co,
    )
    const curve = (out, v) => {
      out.lerpVectors(start, end, v)
      out.y += v * (1 - v) * 3.65
    }
    curve(here, u)
    curve(last, u - 0.04)
    along.subVectors(here, last)
    dart.position.copy(here)
    dart.quaternion.setFromUnitVectors(Y, along.normalize())
    dart.rotateY(u * 17)
    stream.count = 0
    const length = min(0.657, u)
    for (let i = 0; i < 12; i++) {
      const v = i / 12
      curve(last, u - (length * (i + 1)) / 12)
      last.x += 0.144 * v * sin(7.4 * i - u * 15)
      last.z += 0.117 * v * cos(11.4 * i - u * 13)
      last.y += 0.141 * v * sin(i * 3 + u * 11)
      along.subVectors(here, last)
      obj.position.lerpVectors(last, here, 0.5)
      const radius = (1 - v) * 1.737
      obj.scale.set(radius, along.length() * (1.24 - 0.591 * v), radius)
      obj.quaternion.setFromUnitVectors(Y, along.normalize())
      obj.updateMatrix()
      stream.setMatrixAt(stream.count++, obj.matrix)
      here.copy(last)
    }
    stream.instanceMatrix.needsUpdate = true
  }
  fly(null)
  return fly
}

import { burn } from './pigment.js'
// Volumetric fire cycles. Each pose is built once. Swap complete shapes on
// exposure boundaries, while the parent follows the vehicle at render speed.
import { T, uni, mesh, TAU, sin, cos, clamp, rng } from './core.js'

const paint = new T.ShaderMaterial({
  side: T.DoubleSide,
  uniforms: uni,
  vertexShader: `
    attribute float heat;
    varying float h;
    varying vec3 pos;
    void main(){
      h=heat;
      pos=position;
      gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
    }`,
  fragmentShader: burn,
})

// Sweep a succession of unequal sections along the tongue. A transported
// cross section lets the tips curl back, rather than just stretching a cone.
function sculpture() {
  const vertices = [],
    index = [],
    heat = []
  const tangent = new T.Vector3(),
    right = new T.Vector3(),
    other = new T.Vector3()
  function tip(path, seed, sides = 7) {
    right.set(1, 0, 0)
    for (let i = 0; i < path.length; i++) {
      const a = path[i ? i - 1 : 0],
        b = path[i === path.length - 1 ? i : i + 1]
      tangent.set(b[0] - a[0], b[1] - a[1], b[2] - a[2]).normalize()
      if (Math.abs(tangent.dot(right)) > 0.984) right.set(0, 1, 0)
      other.crossVectors(tangent, right).normalize()
      right.crossVectors(other, tangent)
      const [x, y, z, r, h] = path[i],
        base = heat.length
      for (let j = 0; j < sides; j++) {
        const angle = (TAU * j) / sides + 0.13 * i + seed,
          rough =
            r * (1 + 0.113 * cos(seed + j * 7.39 + i * 1.42) + 0.066 * sin(j * 12.3 + seed * 2.1 - i)),
          u = cos(angle) * rough,
          v = sin(angle) * rough
        vertices.push(
          x + right.x * u + other.x * v,
          y + right.y * u + other.y * v,
          z + right.z * u + other.z * v,
        )
        heat.push(h + 0.106 * sin(seed + j * 3.41 + i * 0.86) + 0.075 * cos(2.1 * j - i * 0.84))
        if (i) {
          const c = base + j,
            d = base + ((j + 1) % sides)
          index.push(c - sides, d - sides, d, c - sides, d, c)
        }
      }
      if (i === 0 || i === path.length - 1)
        for (let j = 1; j < sides - 1; j++) index.push(base, base + j, base + j + 1)
    }
  }
  function finish() {
    const g = new T.BufferGeometry()
    g.setAttribute('position', new T.Float32BufferAttribute(vertices, 3))
    g.setAttribute('heat', new T.Float32BufferAttribute(heat, 1))
    g.setIndex(index)
    g.computeBoundingSphere()
    return g
  }
  return { tip, finish }
}

// Twelve drawings. Read across to follow the swelling waist, pinched neck,
// trailing pocket and hooked tip. Read down to follow the surge downwind.
const shapes = [
  //     waist neck  roll  lift   hook   length  break
  [0.73, 0.55, 0.19, 0.06, 0.12, 0.78, 0.22],
  [0.86, 0.6, 0.22, 0.11, 0.03, 0.84, 0.17],
  [0.95, 0.75, 0.29, 0.18, -0.04, 0.9, 0.16],
  [0.91, 0.89, 0.42, 0.25, -0.1, 0.98, 0.14],
  [0.82, 0.92, 0.61, 0.33, -0.08, 1.03, 0.09],
  [0.76, 0.79, 0.78, 0.42, 0.01, 1.08, 0.05],
  [0.69, 0.64, 0.84, 0.46, 0.13, 1.12, 0.03],
  [0.81, 0.53, 0.79, 0.43, 0.22, 1.16, 0.02],
  [0.89, 0.58, 0.63, 0.37, 0.32, 1.18, 0.05],
  [0.88, 0.66, 0.46, 0.27, 0.36, 0.68, 0.24],
  [0.81, 0.71, 0.33, 0.14, 0.31, 0.7, 0.29],
  [0.72, 0.65, 0.24, 0.07, 0.24, 0.74, 0.27],
]
function torch(frame) {
  const { tip, finish } = sculpture()
  const [waist, neck, roll, lift, hook, len, breakup] = shapes[frame],
    phase = (frame * TAU) / 12
  const curve = (u) => 0.12 * sin(phase - 5 * u) * u
  tip(
    [
      [0, 0, 0.018, 0.066, 1.15],
      [0, 0, -0.38, 0.196, 1.16],
      [curve(0.2), 0.032, -1, 0.334, 1.01],
      [curve(0.3), 0.067, -1.57, 0.484 * waist, 0.87],
      [curve(0.4), 0.11, -2.14, 0.61 * neck, 0.76],
      [curve(0.5), lift * 0.55, -2.79, 0.526 * neck, 0.59],
      [curve(0.6), lift, -3.28, 0.63 * roll, 0.45],
      [curve(0.7), lift + 0.13, -3.55, 0.395 * roll, 0.39],
      [curve(0.83) + hook, 0.67 + lift, -3.81 * len - 0.64, 0.011, 0.13],
    ],
    phase * 0.33,
    10,
  )
  // Back-rolling tongues shed into the slipstream, with individual phases.
  for (let j = 0; j < 9; j++) {
    const turn = j * 2.399 + sin(phase - j) * 0.23,
      rise = sin(turn),
      side = cos(turn),
      u = ((frame + 3 * j + Math.floor(j / 2)) % 12) / 12,
      r = 0.22 * Math.pow(sin(Math.PI * u), 0.71) + 0.054,
      d = 0.36 + 2.59 * u,
      reach = (0.96 + 0.59 * sin(Math.PI * u)) * (j % 2 ? 0.81 : 1.13)
    const root = 0.075 + 0.13 * u,
      span = 0.204 + 0.54 * u
    function knot(t, w, offset, h) {
      const angle = turn + 0.44 * sin(t * 5.6 + phase + j)
      const v = root + (span - root) * offset
      return [
        curve(u) + v * cos(angle) + 0.062 * sin(phase + j * 1.5),
        v * sin(angle) + 0.219 * u + 0.33 * t * t + lift * u * u,
        -d - t * reach,
        w * r,
        h - 0.27 * u,
      ]
    }
    tip(
      [
        knot(0, 0.21, 0.06, 0.93),
        knot(0.25, 0.9, 0.47, 0.816),
        knot(0.43, 1, 0.96, 0.624),
        knot(0.63, 0.79, 1.09, 0.54),
        knot(0.78, 0.4, 0.88, 0.466),
        knot(1, 0.016, 1.26, 0.31),
      ],
      j + 0.7 * phase,
    )
    const peel = 0.5 + 0.5 * sin(phase + 2.86 * j)
    if (peel > 0.06) {
      const along = 3.16 + 1.86 * u + breakup,
        x = side * (0.36 + 0.69 * u),
        y = rise * (0.29 + 0.373 * u) + lift + 0.47 * u
      const w = peel * (0.056 + 0.063 * sin(Math.PI * u))
      tip(
        [
          [x, y, -along, 0.014, 0.61],
          [x + w, y + w * 0.77, -along - 0.16, w, 0.57],
          [x + w * 0.94, y + w * 1.53, -along - 0.32, w * 0.61, 0.39],
          [x + w * 2, y + w * 2.7, -along - 0.58, 0.003, 0.23],
        ],
        turn,
        5,
      )
    }
  }
  // Fine split tongues joining and breaking away over twelve exposures.
  for (let j = 0; j < 16; j++) {
    const u = ((j * 5 + frame) % 12) / 12
    const angle = j * 2.4 + 0.33 * sin(phase - j + u)
    const ribbon = []
    for (let k = 0; k <= 7; k++) {
      const v = k / 7
      const a = angle + 0.46 * sin(v * 4 + phase - j)
      const depth = 0.49 + u * 2.9 + v * (0.71 + 0.91 * u)
      const radius = (0.26 + 0.47 * u) * (0.57 + 1.08 * v) + 0.087 * cos(phase * 2 + v * 6)
      const thickness = 0.008 + (0.063 + 0.085 * sin(u * Math.PI)) * Math.pow(sin(v * Math.PI), 1.3)
      ribbon.push([
        radius * cos(a) + hook * v,
        radius * sin(a) + 0.58 * u + 0.29 * v * v,
        -depth,
        thickness,
        0.84 - 0.45 * v - 0.26 * u,
      ])
    }
    tip(ribbon, j, 5)
  }
  return finish()
}

// The flash opens on a bright asymmetric star. The second exposure peels
// the core apart. The last two leave only curls and incandescent chips.
function flare(pose, variant) {
  const { tip, finish } = sculpture()
  const random = rng(843 + variant * 399)
  const width = [0.36, 0.43, 0.28, 0.121, 0.03][pose]
  const length = [1.51, 1.76, 1.17, 0.68, 0.38][pose]
  const offset = [0, 0.04, 0.21, 0.43, 0.74][pose]
  if (pose < 4)
    tip(
      [
        [0, 0, -offset, 0.09, 1.2],
        [0, 0, -offset - 0.21, width * 0.84, 1.28],
        [0, 0.012, -offset - length * 0.39, width, 1.18 - 0.12 * pose],
        [0.04, 0.023, -offset - length * 0.61, width * 0.66, 0.93 - 0.114 * pose],
        [0.042, 0.056, -offset - length * 0.86, width * 0.26, 0.76 - 0.093 * pose],
        [0, 0.076, -length - offset, 0.002, 0.48 - 0.05 * pose],
      ],
      variant,
      9,
    )
  for (let j = 0; j < 9; j++) {
    const a = j * 2.399 + variant * 0.712 + 0.32 * random()
    const d = (0.57 + 0.977 * random()) * (j % 3 === 0 ? 1 : 0.73)
    const lean = 0.14 + 0.91 * random(),
      curve = 0.35 * random() - 0.19
    const width = (0.069 + 0.104 * random()) * [0.967, 1, 0.73, 0.449, 0.24][pose]
    const skip = random()
    if (pose > 1 && skip < 0.15 * (pose - 1)) continue
    const r = [0.04, 0.106, 0.335, 0.663, 0.917][pose],
      size = [0.86, 1.05, 0.87, 0.507, 0.283][pose]
    function knot(t, w, heat, bend) {
      const k = r + t * size
      return [
        cos(a) * k * d + curve * bend,
        sin(a) * k * d + t * t * 0.085 + pose * 0.023,
        -0.12 - k * lean - 0.27 * pose * 0.5 + curve * t,
        width * w,
        heat - pose * 0.108 - 0.26 * t,
      ]
    }
    tip(
      [
        knot(0, 0.36, 1.25, 0),
        knot(0.233, 1, 1.06, 0.3),
        knot(0.49, 0.77, 0.94, 0.57),
        knot(0.62, 0.47, 0.78, 0.36),
        knot(1, 0.014, 0.71, 1),
      ],
      a,
      6,
    )
  }
  return finish()
}
const jets = shapes.map((_, i) => torch(i))
const star = Array.from({ length: 3 }, (_, i) => Array.from({ length: 5 }, (_, j) => flare(j, i)))
function model(parent, geo) {
  const m = mesh(geo, parent, paint)
  m.layers.set(3)
  return m
}
export function torchMesh(parent) {
  const jet = model(parent, jets[0])
  jet.name = 'Flame jet'
  return jet
}
export function expose(m, t, offset) {
  m.geometry = jets[(Math.floor(t * 16) + offset) % 12]
}
export function flashMesh(parent) {
  const flash = model(parent, star[0][0])
  flash.name = 'Flash'
  return flash
}
export function strike(m, t, serial) {
  m.geometry = star[serial % 3][t < 0.172 ? 0 : t < 0.367 ? 1 : t < 0.58 ? 2 : t < 0.788 ? 3 : 4]
  m.rotation.z = serial * 2.171
}

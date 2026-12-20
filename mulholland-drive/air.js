import { smoke } from './effects.js'
import {
  T,
  scene,
  Build,
  group,
  mesh,
  uni,
  PI,
  TAU,
  sin,
  cos,
  atan2,
  abs,
  min,
  max,
  clamp,
  damp,
  exp,
  wrap,
} from './core.js'
import { rotors } from './audio.js'

// Fuselage loft, glazed nose, engine cowls and skids. Negative Z is forward.
function model() {
  const root = group(scene)
  root.visible = false
  const b = new Build(),
    white = 0xe0dfd4,
    dark = 0x18202b,
    paint = 0x364357,
    accent = white,
    glass = 0x121e2b,
    alloy = 0x9e9d90,
    rubber = 0x1d1b21
  const ribs = [
    [-2.99, 0.22, -0.19, 0.26],
    [-2.71, 0.68, -0.19, 0.59],
    [-2.02, 1.002, -0.056, 0.954],
    [-1.22, 1.106, 0.008, 1.098],
    [-0.36, 1.123, 0.012, 1.125],
    [0.71, 1.09, 0.013, 1.118],
    [1.46, 0.967, 0.11, 0.952],
    [2.15, 0.645, 0.227, 0.684],
    [2.831, 0.296, 0.299, 0.31],
    [4.88, 0.18, 0.55, 0.214],
    [6.61, 0.11, 0.831, 0.127],
  ]
  const point = (i, j, sign, lift = 1) => {
    const [z, w, y, h] = ribs[i],
      a = (PI * j) / 8
    return [sign * w * sin(a) * lift, y + h * cos(a) * lift, z]
  }
  for (let s of [-1, 1]) {
    for (let i = 0; i < ribs.length - 1; i++) {
      for (let j = 0; j < 8; j++) {
        const window = i >= 1 && i <= 5 && j >= (i <= 2 ? 0 : 2) && j <= (i === 1 ? 5 : 4)
        const color = window
          ? glass
          : i >= 8
            ? j < 4
              ? accent
              : paint
            : j === 5
              ? accent
              : j > 5
                ? dark
                : i === 4 || i === 5
                  ? accent
                  : paint
        b.q(
          point(i, j, s),
          point(i + 1, j, s),
          point(i + 1, j + 1, s),
          point(i, j + 1, s),
          color,
          window ? 4 : 3,
        )
        if (window && ((i >= 3 && i <= 5) || i === 1 || j === 0))
          b.tube(point(i, j, s, 1.008), point(i, j + 1, s, 1.008), 0.041, 0.042, paint, 3, 5)
        if ((j === 5 && i < 6) || (j === 0 && i < 3))
          b.tube(point(i, j, s, 1.01), point(i + 1, j, s, 1.01), 0.039, 0.04, alloy, 8, 5)
      }
    }
    for (let i = 0; i < 5; i++) b.tube(point(6, i, s), point(6, i + 1, s), 0.045, 0.045, paint, 3, 5)
    // Linked landing runners.
    for (let z of [-1.31, 1.02]) {
      b.tube([s * 0.6, -0.561, z], [s * 1.23, -1.39, z + 0.17], 0.071, 0.071, alloy, 8)
      b.tube([0, -0.77, z], [0.83 * s, -0.8, z], 0.066, 0.064, paint, 3)
    }
    b.tube([s * 1.23, -1.39, 1.99], [s * 1.23, -1.39, -1.896], 0.09, 0.092, dark, 3)
    b.tube([s * 1.23, -1.39, -1.896], [s * 1.23, -1.19, -2.318], 0.092, 0.065, alloy, 8)
    b.tube([s * 0.41, 1.04, -0.707], [s * 0.45, 1.026, 0.118], 0.143, 0.352, paint, 3, 9)
    b.tube([s * 0.45, 1.026, 0.118], [s * 0.412, 0.95, 1.39], 0.352, 0.29, paint, 3, 9)
    b.tube([s * 0.412, 0.95, 1.39], [s * 0.413, 0.926, 1.719], 0.25, 0.213, alloy, 8)
    b.tube([s * 0.413, 0.926, 1.718], [s * 0.413, 0.926, 1.75], 0.174, 0.168, rubber, 0)
    for (let i = 0; i < 4; i++)
      b.box(s * 0.445, 1.345 - i * 0.014, 0.13 + i * 0.153, 0.231, 0.039, 0.052, dark)
    b.box(1.124 * s, -0.13, 0.443, 0.058, 0.059, 0.281, dark)
    b.tube([s * 0.79, -0.118, 1.1], [s * 1.18, -0.092, 1.18], 0.058, 0.068, paint)
    b.box(1.194 * s, -0.09, 1.18, 0.152, 0.102, 0.164, s < 0 ? 0xff2424 : 0x49e1ac, 30)
    b.q([0, 0.537, 4.63], [s * 1.56, 0.723, 5.01], [s * 1.53, 0.724, 5.38], [0, 0.54, 5.224], accent, 3)
    b.box(s * 1.54, 0.753, 5.16, 0.076, 0.175, 0.423, paint)
  }
  b.tube([0, -0.19, -2.99], [0, -0.19, -3.016], 0.258, 0.211, paint, 3)
  b.tube([0, -0.679, -2.104], [0, -0.956, -2.104], 0.251, 0.263, dark, 3, 9)
  b.tube([0, -0.954, -2.104], [0, -1.035, -2.104], 0.222, 0.179, 0xfffceb, 40, 10)
  b.tube([0, 1, 0], [0, 1.751, 0], 0.145, 0.1, alloy, 8)
  b.tube([0, 1.602, 0], [0, 1.732, 0], 0.385, 0.369, dark, 3)
  b.q([0, 0.78, 5.84], [0, 2.086, 6.459], [0, 2.086, 6.874], [0, 0.78, 6.664], paint, 3)
  b.q([0, 0.78, 5.84], [0, -0.008, 6.46], [0, -0.008, 6.753], [0, 0.78, 6.664], accent, 3)
  b.box(0, 2.069, 6.65, 0.102, 0.159, 0.526, accent, 3)
  b.tube([-0.274, 0.907, 6.29], [0.262, 0.907, 6.29], 0.084, 0.087, alloy, 8)
  b.done(root)
  const beacon = new Build().box(0, 2.207, 6.61, 0.146, 0.138, 0.175, 0xff1810, 30).done(root)
  const fan = new Build()
  for (let i = 0; i < 4; i++) {
    const a = i * PI * 0.5
    fan.origin(0, 0, 0, cos(a), sin(a))
    fan.box(0.574, 0, 0, 0.954, 0.08, 0.162, alloy, 8)
    fan.q([0.77, 0, -0.131], [5.58, 0.013, 0.18], [5.58, 0.019, 0.391], [0.77, 0.014, 0.131], rubber, 3)
    fan.q([5.32, 0.023, 0.17], [5.58, 0.027, 0.18], [5.58, 0.028, 0.39], [5.32, 0.024, 0.379], accent, 3)
  }
  const rotor = fan.done(root)
  rotor.position.y = 1.766
  const tail = new Build()
    .box(0, 0, 0, 0.048, 1.861, 0.111, dark)
    .box(0, 0, 0, 0.048, 0.11, 1.86, dark)
    .done(root)
  tail.position.set(0.276, 0.91, 6.29)
  // The cone is a translucent volume in the scene. Its pool of light is
  // computed separately at each surface, including roofs and moving cars.
  const strength = { value: 0 }
  const volume = mesh(
    new T.CylinderGeometry(0.159, 3.72, 1, 24, 1, true),
    scene,
    new T.ShaderMaterial({
      transparent: true,
      depthWrite: false,
      blending: T.AdditiveBlending,
      side: T.FrontSide,
      uniforms: { strength },
      vertexShader: `varying float v; varying vec3 d,n;
    void main(){ vec4 p=modelViewMatrix*vec4(position,1.);
      d=p.xyz; n=normalMatrix*normal; v=uv.y; gl_Position=projectionMatrix*p;}`,
      fragmentShader: `varying float v;varying vec3 d,n;uniform float strength;
    void main(){float soft=abs(dot(normalize(d),normalize(n)));
      float a=(.059+.192*v*v+.43*pow(v,16.))*smoothstep(0.,.54,soft)*strength;
      gl_FragColor=vec4(.66,.81,1.,a);}`,
    }),
  )
  root.traverse((o) => o.layers.set(3))
  volume.layers.set(3)
  volume.visible = false
  return { root, beacon, rotor, tail, volume, strength }
}

const up = new T.Vector3(0, 1, 0),
  origin = new T.Vector3(),
  end = new T.Vector3(),
  axis = new T.Vector3()
export function airSupport(h, fx) {
  const c = model()
  const aircraft = { aircraft: true, x: 0, y: 0, z: 0, a: 0, dead: false, scars: 0, limit: 9 }
  let age = 0,
    wait = 0,
    side = 1,
    visible = false,
    track = false,
    gain = 0,
    balance = 0
  let departure = 0,
    roll = 0,
    fall = 0,
    tilt = 0,
    tail = 0,
    power = 0,
    cross = 0,
    front = 0,
    angle = 0
  function hide() {
    c.root.visible = c.volume.visible = visible = track = false
    gain = power = 0
    uni.pool.value[0].w = 0
  }
  function reset() {
    departure = age = wait = fall = roll = tilt = tail = 0
    side = 1
    aircraft.dead = false
    aircraft.scars = 0
    hide()
    rotors(0, 0)
  }
  function step(dt, stats, cameraA) {
    if (stats.quiet && visible && departure < 1.68) {
      departure += dt
      age += dt
      track = false
      aircraft.x += dt * (sin(aircraft.a) * 17 + 5 * side * cos(aircraft.a))
      aircraft.z += dt * (-cos(aircraft.a) * 17 + 5 * side * sin(aircraft.a))
      aircraft.y += dt * 3.8
      gain *= exp(-dt * 3)
      power *= exp(-dt * 5)
      return null
    }
    if (stats.stars < 3 || stats.quiet) {
      if (visible) {
        hide()
        age = 0
        wait = stats.quiet ? 2 : 0
        fall = 0
        aircraft.scars = 0
        aircraft.dead = false
      }
      return null
    }
    departure = 0
    if (wait > 0) {
      wait -= dt
      return null
    }
    age += dt
    angle = cameraA
    const phase = age * 0.513
    const x = -side * (13.19 * cos(phase) + 0.74 * sin(phase * 2))
    const lead = 5.79 + 1.26 * cos(phase * 2) + 1.43 * sin(phase * 0.72)
    const vx = side * 7.73 * sin(phase)
    const pass = clamp((abs(x) - 5) * 0.116)
    const a = aircraft
    if (!a.dead) {
      a.x = h.x + sin(angle) * lead + cos(angle) * x
      a.z = h.z - cos(angle) * lead + sin(angle) * x
      a.y = 10.42 + 0.94 * sin(phase * 1.83) + 0.17 * sin(age * 3.6)
      a.a = angle + atan2(vx, 10.4 + 0.38 * h.v) + 0.17 * sin(phase * 2)
      power = clamp(age * 0.94) * (0.99 - 0.64 * pass) * (a.scars > 4 ? 0.82 + 0.14 * sin(age * 36) : 1)
      cross = sin(phase * 3.06) * 1.63 + 3.94 * pass * side + 1.04 * sin(age * 2.26)
      front = 1 + 3.16 * cos(phase * 2.18) + pass * 4
      roll = -0.24 * side * cos(phase) - 0.047 * sin(age * 2) + sin(age * 11) * a.scars * 0.012
      tilt = -0.099 + 0.041 * cos(phase * 2)
      track = abs(x) < 8.57
      if (!visible) stats.airPasses++
    } else {
      fall += dt
      power *= exp(-dt * 15)
      roll += dt * 3.2 * side
      tilt -= dt * 0.84
      a.x += dt * (sin(angle) * h.v * 0.55 + side * cos(angle) * 6.1)
      a.z += dt * (-cos(angle) * h.v * 0.55 + side * sin(angle) * 6.1)
      a.a += dt * side * 3.6
      a.y -= dt * fall * 12
      if (fall > 1.18) {
        fx.erupt(a.x, a.y, a.z, 0, 0, 1.35)
        hide()
        wait = 13
        age = fall = 0
        side = -side
        a.dead = false
        a.scars = 0
        return null
      }
    }
    if ((a.scars >= 4 || a.dead) && (tail -= dt) <= 0) {
      tail = a.dead ? 0.045 : 0.12
      smoke(a.x - sin(a.a), a.y + 0.36, a.z + cos(a.a), 0, 0, true)
    }
    visible = true
    balance = x / 15
    gain = a.dead ? clamp(1 - fall) : power
    return track && !a.dead ? a : null
  }
  function hit(stats, msg) {
    const a = aircraft
    stats.airHits++
    if (a.scars < a.limit) return
    a.dead = true
    track = false
    fall = 0
    stats.airDown++
    fx.erupt(a.x, a.y, a.z, 0, 0, 1.14)
    msg('Helicopter down', 1.13)
  }
  function view() {
    rotors(gain, balance)
    if (!visible) return
    const a = aircraft
    c.root.visible = true
    c.volume.visible = power > 0.02
    c.root.position.set(a.x, a.y, a.z)
    c.root.rotation.set(tilt, -a.a, roll, 'YXZ')
    c.rotor.rotation.y = age * 19.7 - fall * fall * 6
    c.tail.rotation.x = -age * 31.6
    c.beacon.visible = !a.dead && (age % 1.23 < 0.105 || (age + 0.162) % 1.23 < 0.067)
    end.set(h.x + sin(angle) * front + cos(angle) * cross, 0, h.z - cos(angle) * front + sin(angle) * cross)
    c.root.localToWorld(origin.set(0, -1.036, -2.104))
    axis.subVectors(origin, end)
    c.volume.position.lerpVectors(origin, end, 0.5)
    c.volume.scale.y = axis.length()
    c.volume.quaternion.setFromUnitVectors(up, axis.normalize())
    c.strength.value = power
    uni.pool.value[0].set(end.x, end.z, origin.y, power)
    uni.overhead.value[0].copy(origin)
  }
  return { step, view, reset, hit }
}

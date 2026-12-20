import { vertex as vsh, wash as fsh, outline } from './ink.js'
import * as T from 'three'
import { blowingSand } from './haboob.js'
export { T }
export const { sin, cos, atan2, hypot, abs, min, max, floor, PI, sqrt, exp, round } = Math,
  TAU = PI * 2
export const clamp = (v, a = 0, b = 1) => min(b, max(a, v)),
  mix = (a, b, t) => a + (b - a) * t,
  damp = (a, b, s, dt) => mix(a, b, 1 - exp(-s * dt)),
  wrap = (a) => atan2(sin(a), cos(a))
export function rng(s) {
  return () => ((s = (Math.imul(1664525, s) + 1013904223) | 0) >>> 0) / 4294967296
}
export const tone = (c, t) =>
  (min(255, (c >> 16) * t) << 16) + (min(255, ((c >> 8) & 255) * t) << 8) + (min(255, (c & 255) * t) | 0)
export const pick = (r, list) => list[floor(r() * list.length)]
export function group(p) {
  let g = new T.Group()
  if (p) p.add(g)
  return g
}
export const scene = new T.Scene(),
  feedback = new T.Scene(),
  feedbackDepth = { value: null },
  camera = new T.PerspectiveCamera(64, 1, 0.25, 690)
const random = rng(986),
  size = 64,
  data = Uint8Array.from({ length: size ** 3 }, () => random() * 256)
const noise = new T.Data3DTexture(data, size, size, size)
noise.wrapS = noise.wrapT = noise.wrapR = T.RepeatWrapping
noise.format = T.RedFormat
noise.magFilter = noise.minFilter = T.LinearFilter
noise.needsUpdate = true
export const uni = {
  centre: { value: new T.Vector3() },
  reveal: { value: new T.Vector2() },
  parade: { value: 0 },
  gust: { value: 0 },
  gale: { value: 0 },
  basin: { value: new T.Vector4() },
  breach: { value: new T.Vector4() },
  nitroLight: { value: new T.Vector4() },
  liftVeil: { value: 0 },
  dustLoad: { value: 0 },
  thermal: { value: new T.Vector4() },
  beacon: { value: new T.Vector4() },
  squallLight: { value: new T.Vector3() },
  sun: { value: new T.Vector3() },
  ochre: { value: 0 },
  evening: { value: 0 },
  twilight: { value: 0 },
  twinJet: { value: new T.Vector3() },
  stageFire: { value: new T.Vector4() },
  afterglow: { value: new T.Vector4() },
  blast: { value: new T.Vector4(0, 0, 0, 0) },
  reply: { value: new T.Vector4(0, 0, 0, 0) },
  pool: { value: [new T.Vector4(0, 0, 0, 0)] },
  overhead: { value: [new T.Vector3()] },
  flare: { value: new T.Vector4(0, 0, 0, 0) },
  strike: { value: new T.Vector4(0, 0, 0, 0) },
  salt: { value: noise },
  sources: { value: Array.from({ length: 24 }, () => new T.Vector4()) },
  glow: { value: Array.from({ length: 24 }, () => new T.Vector3()) },
  activeLamps: { value: 0 },
  vehicleLight: { value: Array.from({ length: 14 }, () => new T.Vector4()) },
  vehicles: { value: 0 },
  depth: { value: null },
  time: { value: 0 },
  lightVP: { value: new T.Matrix4() },
  brake: { value: 0 },
  cars: { value: Array.from({ length: 14 }, () => new T.Vector4(1e6, 0, 1, 0)) },
  feet: { value: Array.from({ length: 18 }, () => new T.Vector4(1e6, 0, 1e6, 0)) },
  patrol: { value: Array.from({ length: 4 }, () => new T.Vector3(1e6, 0, 0)) },
}
export const mat = new T.ShaderMaterial({
  uniforms: uni,
  vertexShader: vsh,
  fragmentShader: fsh,
  side: T.DoubleSide,
})
export function mesh(geo, parent, material = mat) {
  let o = new T.Mesh(geo, material)
  if (parent) parent.add(o)
  return o
}
// Depth-prime the nearest surface before fading a whole formation through dust.
// Otherwise each overlapping face adds opacity and the distant silhouette pops.
// Keep the alpha channel for the ink pass, independent of RGB coverage.
export function throughDust(body, order, axis) {
  const src = body.material
  const params = {
    uniforms: uni,
    vertexShader: src.vertexShader,
    fragmentShader: src.fragmentShader,
    side: src.side,
    transparent: true,
    forceSinglePass: true,
  }
  const veil = new T.ShaderMaterial({
    ...params,
    blending: T.CustomBlending,
    blendSrc: T.ConstantAlphaFactor,
    blendDst: T.OneMinusConstantAlphaFactor,
    blendSrcAlpha: T.OneFactor,
    blendDstAlpha: T.ZeroFactor,
  })
  const depth = new T.InstancedMesh(body.geometry, new T.ShaderMaterial({ ...params, colorWrite: false }), 0)
  depth.frustumCulled = depth.visible = false
  depth.instanceMatrix = body.instanceMatrix
  depth.layers.set(3)
  depth.renderOrder = order
  body.renderOrder = order + 1
  scene.add(depth)
  return (a) => {
    uni.reveal.value[axis] = a
    body.visible = a > 0.001 && body.count > 0
    depth.visible = body.visible && a < 0.999
    depth.count = body.count
    depth.instanceColor = body.instanceColor
    veil.blendAlpha = a
    body.material = depth.visible ? veil : src
  }
}
export class Build {
  constructor() {
    this.a = []
    this.ii = []
    this.origin()
  }
  origin(x = 0, y = 0, z = 0, c = 1, s = 0) {
    this.x = x
    this.y = y
    this.z = z
    this.c = c
    this.s = s
    return this
  }
  pt(p, color, k = 0, u = p[0], v = p[2], f = 1) {
    let [x, y, z] = p
    this.a.push(
      this.x + this.c * x - this.s * z,
      this.y + y,
      this.z + this.s * x + this.c * z,
      ((color >> 16) * f) / 255,
      (((color >> 8) & 255) * f) / 255,
      ((color & 255) * f) / 255,
      k,
      u,
      v,
    )
  }
  q(a, b, c, d, C, k = 0, f = 1, g = 1) {
    let i = this.a.length / 9
    this.pt(a, C, k, a[3], a[4], f)
    this.pt(b, C, k, b[3], b[4], f)
    this.pt(c, C, k, c[3], c[4], g)
    this.pt(d, C, k, d[3], d[4], g)
    this.ii.push(i, i + 1, i + 2, i, i + 2, i + 3)
    return this
  }
  tri(a, b, c, C, k = 0) {
    let i = this.a.length / 9
    this.pt(a, C, k)
    this.pt(b, C, k)
    this.pt(c, C, k)
    this.ii.push(i, i + 1, i + 2)
    return this
  }
  box(x, y, z, w, h, l, C, k = 0) {
    let a = x - w / 2,
      b = x + w / 2,
      d = y - h / 2,
      e = y + h / 2,
      f = z - l / 2,
      g = z + l / 2,
      i = this.a.length / 9
    for (let Y of [d, e])
      for (let Z of [f, g]) for (let X of [a, b]) this.pt([X, Y, Z], C, k, X, Z, Y == d ? 0.91 : 1)
    this.ii.push(
      i,
      i + 1,
      i + 5,
      i,
      i + 5,
      i + 4,
      i + 2,
      i + 3,
      i + 7,
      i + 2,
      i + 7,
      i + 6,
      i,
      i + 2,
      i + 6,
      i,
      i + 6,
      i + 4,
      i + 1,
      i + 3,
      i + 7,
      i + 1,
      i + 7,
      i + 5,
      i + 4,
      i + 5,
      i + 7,
      i + 4,
      i + 7,
      i + 6,
      i,
      i + 1,
      i + 3,
      i,
      i + 3,
      i + 2,
    )
    return this
  }
  tube(a, b, r, R, C, k = 0, N = 7, aspect = 1) {
    let x = b[0] - a[0],
      y = b[1] - a[1],
      z = b[2] - a[2],
      len = hypot(x, y, z) || 1
    x /= len
    y /= len
    z /= len
    let m = hypot(x, z),
      u = m > 1e-6 ? z / m : 1,
      w = m > 1e-6 ? -x / m : 0
    let i = this.a.length / 9
    for (let j = 0; j < N; j++) {
      let o = (TAU * (j + 0.5)) / N,
        U = cos(o),
        V = sin(o) * aspect,
        dx = u * U + y * w * V,
        dy = (z * u - x * w) * V,
        dz = w * U - y * u * V
      this.pt([a[0] + dx * r, a[1] + dy * r, a[2] + dz * r], C, k, 0, 0, 0.92)
      this.pt([b[0] + dx * R, b[1] + dy * R, b[2] + dz * R], C, k)
      let p = i + 2 * j,
        q = i + 2 * ((j + 1) % N)
      this.ii.push(p, p + 1, q, p + 1, q, q + 1)
      if (j > 0 && j < N - 1) this.ii.push(i, p, q, i + 1, p + 1, q + 1)
    }
    return this
  }
  geo() {
    let g = new T.BufferGeometry(),
      v = new T.InterleavedBuffer(new Float32Array(this.a), 9)
    for (let [name, n, start] of [
      ['position', 3, 0],
      ['tint', 3, 3],
      ['kind', 1, 6],
      ['uv', 2, 7],
    ])
      g.setAttribute(name, new T.InterleavedBufferAttribute(v, n, start))
    g.setIndex(this.ii)
    g.computeBoundingSphere()
    return g
  }
  done(parent) {
    return mesh(this.geo(), parent)
  }
}
export const mobile =
  matchMedia('(pointer:coarse)').matches ||
  (navigator.maxTouchPoints > 0 && Math.min(screen.width, screen.height) < 1024)
export function setup(canvas) {
  const hosted = parent !== window && new URLSearchParams(location.search).get('phone') === '1'
  document.documentElement.classList.toggle('upright', !mobile && !hosted)
  document.documentElement.classList.toggle('desktop', !mobile)
  const renderer = new T.WebGLRenderer({
    canvas,
    powerPreference: 'high-performance',
    alpha: false,
    antialias: false,
    preserveDrawingBuffer: DEBUG && location.hash === '#capture',
  })
  renderer.autoClear = true
  renderer.setClearColor(0x050811, 0)
  const sw = mobile ? 1024 : 1536,
    sh = sw
  const shadow = new T.WebGLRenderTarget(sw, sh),
    beam = new T.OrthographicCamera(-39, 39, 39, -39, 0.1, 210)
  beam.layers.enable(1)
  beam.layers.enable(2)
  camera.layers.enable(3)
  shadow.depthTexture = new T.DepthTexture(sw, sh)
  shadow.depthTexture.compareFunction = T.LessEqualCompare
  shadow.depthTexture.magFilter = shadow.depthTexture.minFilter = T.LinearFilter
  uni.depth.value = shadow.depthTexture
  const flat = new T.MeshBasicMaterial({ side: T.DoubleSide, colorWrite: false })
  const frame = new T.WebGLRenderTarget(2, 2, { depthTexture: new T.DepthTexture(2, 2) })
  const postScene = new T.Scene(),
    postCam = new T.OrthographicCamera(-1, 1, 1, -1, 0, 2)
  const stormAir = blowingSand(T, uni, mobile, camera, postCam)
  const post = new T.ShaderMaterial({
    defines: { SAMPLES: mobile ? 4 : 6 },
    uniforms: {
      ...stormAir.uniforms,
      pic: { value: frame.texture },
      reveal: uni.reveal,
      beacon: uni.beacon,
      tight: { value: null },
      broad: { value: null },
      zbuf: { value: frame.depthTexture },
      px: { value: new T.Vector2() },
      impact: { value: 0 },
    },
    vertexShader: `
 void main(){gl_Position=vec4(position.xy,0.,1.);}`,
    fragmentShader: outline,
  })
  postScene.add(new T.Mesh(new T.PlaneGeometry(2, 2), post))
  postCam.position.z = 1
  // Cap the GPU render area independently of the DOM. Text stays at screen resolution.
  let quality = 1,
    debt = 0,
    recovery = 0,
    cooldown = 0
  let lastW = 0,
    lastH = 0
  function resize() {
    let w = max(1, canvas.clientWidth),
      h = max(1, canvas.clientHeight)
    const scale =
      min(devicePixelRatio, (mobile ? 1152 : 1560) / max(w, h), sqrt((mobile ? 615000 : 1460000) / (w * h))) *
      quality
    camera.aspect = w / h
    camera.updateProjectionMatrix()
    w = max(1, round(w * scale))
    h = max(1, round(h * scale))
    if (w === lastW && h === lastH) return
    lastW = w
    lastH = h
    renderer.setSize(w, h, false)
    frame.setSize(w, h)
    stormAir.resize(w, h)
    post.uniforms.px.value.set(1 / w, 1 / h)
  }
  function adapt(ms) {
    // Ignore startup, hidden-tab gaps and the deliberately throttled title.
    if (ms <= 0 || ms > 155 || (DEBUG && window.manual)) return
    if (cooldown > 0) {
      cooldown -= ms
      return
    }
    debt = max(0, debt + (ms > 26 ? min(ms, 58) : -ms * 1.65))
    recovery = ms < 20 ? recovery + ms : max(0, recovery - ms * 6)
    if (debt > 650 && quality > 0.65) quality = max(0.64, quality * 0.83)
    else if (recovery > 5400 && quality < 1) quality = min(1, quality * 1.125)
    else return
    cooldown = 1800
    recovery = debt = 0
    resize()
  }
  resize()
  addEventListener('resize', resize)
  feedbackDepth.value = frame.depthTexture
  const visibleCue = (cue) => cue.visible
  function draw(x, z, t, hit, dial) {
    uni.time.value = t
    post.uniforms.impact.value = hit
    const sx = round(x * 12) / 12,
      sz = round(z * 12) / 12
    beam.position.set(sx - 66, 92, sz - 57)
    beam.lookAt(sx, 0, sz)
    beam.updateMatrixWorld()
    uni.lightVP.value.multiplyMatrices(beam.projectionMatrix, beam.matrixWorldInverse)
    renderer.setRenderTarget(shadow)
    scene.overrideMaterial = flat
    renderer.render(scene, beam)
    scene.overrideMaterial = null
    renderer.setRenderTarget(frame)
    renderer.render(scene, camera)
    if (dial) {
      // Keep the metalwork in the same ink pass as the convoy.
      renderer.autoClear = false
      dial.render(renderer)
      renderer.autoClear = true
    }
    stormAir.draw(renderer)
    renderer.setRenderTarget(null)
    renderer.render(postScene, postCam)
    // Subpixel bevels need their own coverage, outside the chassis ink
    // pass. Keep the world camera and the original scene depth for hits.
    if (feedback.children.some(visibleCue)) {
      renderer.autoClear = false
      renderer.render(feedback, camera)
      renderer.autoClear = true
    }
  }
  draw.adapt = adapt
  return draw
}

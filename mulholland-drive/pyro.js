import { T, scene, uni, PI, TAU, clamp, abs, exp, sin, cos, rng, max, min, hypot } from './core.js'
import { burst, smoke } from './effects.js'
import { splatter } from './spray.js'
import { thunder } from './audio.js'
// Independent, rising fire lobes use one instanced draw, including their dark
// outer smoke. A few fast fragments travel ahead of the expanding flame.
export function pyro(h) {
  const material = new T.ShaderMaterial({
    vertexShader: `
    varying vec3 color,local;
    void main(){
      color=instanceColor;
      local=position;
      gl_Position=projectionMatrix*modelViewMatrix*instanceMatrix*vec4(position,1.);
    }`,
    fragmentShader: `
    varying vec3 color,local;
    void main(){
      vec3 n=normalize(cross(dFdx(local),dFdy(local)));
      float grain=sin(local.x*8.+local.y*3.)*sin(local.y*9.+local.z*3.)*.054;
      float light=dot(n,vec3(.35,.8,-.4))*.14;
      float t=clamp(color.r+grain+light-local.y*.116,0.,1.);
      vec3 c=mix(vec3(.092,.081,.082),vec3(.22,.17,.132),t*2.);
      c=mix(c,vec3(1.03,.225,.023),smoothstep(.18,.55,t));
      c=mix(c,vec3(1.33,.813,.144),smoothstep(.46,.857,t));
      c=mix(c,vec3(1.41,1.21,.876),smoothstep(.8,1.,t));
      gl_FragColor=vec4(c,smoothstep(.25,.92,t)*.98);
    }`,
  })
  const mesh = new T.InstancedMesh(new T.IcosahedronGeometry(1, 1), material, 72)
  mesh.instanceMatrix.setUsage(T.DynamicDrawUsage)
  mesh.setColorAt(0, new T.Color(1, 0, 0))
  mesh.frustumCulled = false
  mesh.layers.set(3)
  const spray = splatter(h)
  scene.add(mesh)
  const obj = new T.Object3D(),
    col = new T.Color()
  let seed = rng(383),
    plumes = []
  function reset() {
    plumes.length = 0
    seed = rng(383)
    mesh.count = 0
    mesh.visible = false
    spray.reset()
    uni.blast.value.w = 0
  }
  reset()
  function erupt(x, y, z, vx, vz, force = 1) {
    const d = hypot(h.x - x, h.z - z)
    if (d > 24) return false
    if (plumes.length >= 4) plumes.shift()
    const lobes = []
    for (let i = 0; i < 17; i++) {
      const a = i * 2.399,
        r = i === 0 ? 0 : 0.25 + seed() * 0.82
      lobes.push({
        x: cos(a) * r,
        z: sin(a) * r,
        r: i === 0 ? 1 : 0.35 + seed() * 0.46,
        shift: i === 0 ? 0 : seed() * 0.09,
        up: seed() * 1.68,
        spin: seed() * 3.5,
      })
    }
    plumes.push({ x, y, z, vx, vz, force, age: 0, lobes })
    thunder(clamp(((x - h.x) * cos(h.a) + (z - h.z) * sin(h.a)) / 9, -1, 1), 1 - d * 0.027)
    burst(x, y, z, 18, vx, vz)
    for (let j = 0; j < 5; j++) smoke(x + seed() - 0.5, y + 0.44 + seed(), z + seed() - 0.5, vx, vz, true)
    return true
  }
  function step(dt) {
    for (const p of plumes) {
      p.age += dt
      p.x += p.vx * dt
      p.z += p.vz * dt
      p.vx *= exp(-3.9 * dt)
      p.vz *= exp(-3.9 * dt)
    }
    while (plumes.length && plumes[0].age > 1) plumes.shift()
    spray.step(dt)
  }
  function draw() {
    let n = 0
    const flash = uni.blast.value
    flash.w = 0
    for (const p of plumes) {
      const power = p.force * (1.1 + sin(p.age * 21) * 0.15) * exp(-p.age * 5.63)
      if (power > flash.w) flash.set(p.x, p.y + 0.62, p.z, power)
      for (const q of p.lobes) {
        let t = p.age - q.shift
        if (t < 0 || t > 0.87) continue
        const lift = 1 - exp(-t * 9.7)
        const radius = q.r * (0.28 + lift * 1.06) * clamp((0.87 - t) * 2.18) * p.force
        obj.position.set(
          p.x + q.x * lift * p.force,
          p.y + lift * (0.36 + q.up * t) + t * t * 1.47,
          p.z + q.z * lift * p.force,
        )
        obj.rotation.set(q.spin * t, t * 0.95, q.spin + 0.73 * t)
        obj.scale.set(radius, radius * (0.9 + t * 0.78), radius * 0.92)
        obj.updateMatrix()
        mesh.setMatrixAt(n, obj.matrix)
        mesh.setColorAt(n++, col.setRGB(1.25 - t * 2.67 - 0.22 * (q.up + q.r) + 0.21 * lift, 0, 0))
      }
    }
    mesh.count = n
    mesh.visible = n > 0
    if (n) {
      mesh.instanceMatrix.needsUpdate = true
      mesh.instanceColor.needsUpdate = true
    }
    spray.draw()
  }
  return { reset, draw, step, erupt, shards: spray.emit }
}

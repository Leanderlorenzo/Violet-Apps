import { crown } from './finale.js'
import { bloomPaint, bloomVertex } from './pigment.js'
import { T, camera, scene, uni, TAU, clamp, sin, cos, rng, exp, max, min, hypot } from './core.js'
import { burst, smoke } from './effects.js'
import { level } from './sand.js'
import { thunder } from './audio.js'

const limit = 4,
  smooth = (x) => (x <= 0 ? 0 : x >= 1 ? 1 : x * x * (3 - 2 * x))
const roll = (x) => 1 - Math.pow(1 - clamp(x), 3)

// A hot interior, ragged incandescent rim and rolling smoke cap. The
// silhouette boils on held drawings while the plume travels continuously.
function clouds() {
  const material = new T.ShaderMaterial({
    uniforms: uni,
    vertexShader: bloomVertex,
    fragmentShader: bloomPaint,
  })
  const m = new T.InstancedMesh(new T.IcosahedronGeometry(1, 3), material, limit * 152 + 348)
  m.name = 'Blast plumes'
  m.instanceMatrix.setUsage(T.DynamicDrawUsage)
  const dummy = new T.Object3D(),
    color = new T.Color()
  m.setColorAt(0, color)
  m.instanceColor.setUsage(T.DynamicDrawUsage)
  m.layers.set(3)
  m.frustumCulled = false
  scene.add(m)
  let index = 0
  return {
    puff(x, y, z, r, stretch, tilt, spin, temperature, seed, light) {
      if (index >= m.instanceMatrix.count || r < 0.008) return
      dummy.position.set(x, y, z)
      dummy.scale.set(r, r * stretch, r * 0.932)
      dummy.rotation.set(tilt, spin, tilt * 0.73)
      dummy.updateMatrix()
      m.setMatrixAt(index, dummy.matrix)
      m.setColorAt(index++, color.setRGB(temperature, seed, light))
    },
    flush() {
      m.count = index
      m.visible = index > 0
      if (index) m.instanceColor.needsUpdate = m.instanceMatrix.needsUpdate = true
      index = 0
    },
  }
}

// Narrow, curved wakes. Each is a closed volume sampled along a ballistic
// arc, so a fragment can pass in front of or behind the other vehicles.
function streaks() {
  const g = new T.InstancedBufferGeometry()
  const points = [],
    ids = []
  const sides = 5
  for (let i = 0; i <= 9; i++)
    for (let j = 0; j < sides; j++) {
      const a = (j * TAU) / sides
      points.push(cos(a), sin(a), i / 9)
      const n = i * sides + j,
        m = i * sides + ((j + 1) % sides)
      if (i) ids.push(n - sides, m - sides, n, m - sides, m, n)
    }
  g.setAttribute('position', new T.Float32BufferAttribute(points, 3))
  g.setIndex(ids)
  const make = (name) => {
    const buf = new T.InstancedBufferAttribute(new Float32Array((limit * 36 + 74) * 4), 4)
    buf.setUsage(T.DynamicDrawUsage)
    g.setAttribute(name, buf)
    return buf
  }
  const anchor = make('origin'),
    speed = make('motion'),
    color = make('tone')
  const material = new T.ShaderMaterial({
    side: T.DoubleSide,
    vertexShader: `
    attribute vec4 origin,motion,tone;
    varying float heat;
    void main(){
      float u=position.z;
      float time=mix(max(.0,origin.w-tone.x),origin.w,u);
      float t=(1.-exp(-time*2.6))*.384615;
      vec3 v=motion.xyz;
      vec3 dir=normalize(v*exp(-time*2.6)-vec3(0.,time*16.,0.));
      vec3 right=normalize(cross(dir,vec3(.0,1.,.012)));
      vec3 up=cross(right,dir);
      float r=motion.w*(.105+.86*sin(u*3.05)+.82*smoothstep(.78,.99,u))*(1.+.24*sin(21.*u+tone.y));
      float scroll=sin(u*16.-tone.y)*r*.77;
      vec3 pt=origin.xyz+t*v-vec3(0.,8.*time*time,0.);
      pt+=right*(r*position.x+scroll)+up*(r*position.y+.7*scroll);
      heat=tone.z+u*1.19+.13*position.y+.35*smoothstep(.74,.97,u);
      gl_Position=projectionMatrix*viewMatrix*vec4(pt,1.);
    }`,
    fragmentShader: `
    varying float heat;
    void main(){
      vec3 c=mix(vec3(.145,.067,.048),vec3(.92,.148,.017),smoothstep(.09,.2,heat));
      c=mix(c,vec3(1.,.712,.09),smoothstep(.47,.51,heat));
      c=mix(c,vec3(1.,1.,.782),smoothstep(.85,.91,heat));
      gl_FragColor=vec4(c,.896);
    }`,
  })
  const m = new T.Mesh(g, material)
  m.name = 'Blast trails'
  m.layers.set(3)
  m.frustumCulled = false
  scene.add(m)
  let index = 0
  return {
    arc(p, q, t) {
      if (index >= anchor.count) return
      if (t < 0 || t >= q.life) return
      const u = t / q.life
      anchor.setXYZW(index, p.x0, p.y, p.z0, t)
      speed.setXYZW(index, q.dx, q.dy, q.dz, q.size * (1 - u * u))
      color.setXYZW(index++, q.tail, q.spin + Math.floor(t * 16) * 0.39, q.heat - u * 0.57, 0)
    },
    flush() {
      m.visible = index > 0
      g.instanceCount = index
      if (index) anchor.needsUpdate = speed.needsUpdate = color.needsUpdate = true
      index = 0
    },
  }
}

export function pyro(h) {
  const fire = clouds(),
    trail = streaks(),
    plumes = []
  let random
  function reset() {
    plumes.length = 0
    random = rng(383)
    fire.flush()
    trail.flush()
    uni.blast.value.w = uni.afterglow.value.w = 0
  }
  reset()
  function erupt(x, y, z, vx, vz, force = 1, car = null, direct = false) {
    const d = hypot(h.x - x, h.z - z)
    if (d > 29) return false
    const heavy = car ? clamp((car.mass - 1.8) / 1.42) : 0
    // Preserve a major wreck if several small flashes coincide.
    if (plumes.length >= limit) {
      const at = plumes.findIndex((p) => !p.direct && (p.heavy < 0.1 || p.age > 0.86))
      if (at < 0 && !heavy && !direct) return false
      const replace = at < 0 ? plumes.findIndex((p) => !p.direct || p.age > 0.32) : at
      if (replace < 0) return false
      plumes.splice(replace, 1)
    }
    const size = force * (1 + 0.61 * heavy),
      pan = clamp(((x - h.x) * cos(h.a) + (z - h.z) * sin(h.a)) / 9, -1, 1)
    const lobes = [],
      dust = [],
      rays = []
    const after = direct ? 0.109 : 0.175 + 0.071 * random()
    const count = direct ? 35 : heavy > 0 ? 48 : force >= 0.65 ? 21 : 10
    // A second pocket rolls out of the back of the wreck after the hot centre.
    const tail = car ? min(car.L * 0.91, 3.5) : 0
    const offsetX = direct ? vx * 0.07 : heavy ? -sin(car.a) * tail : 0,
      offsetZ = direct ? vz * 0.07 : heavy ? cos(car.a) * tail : 0
    for (let i = 0; i < count; i++) {
      const late = i >= 24
      const j = late ? i - 24 : i
      const core = j === 0,
        a = j * 2.4 + (late ? 1.2 : 0)
      const shell = j > 8,
        r = core ? 0 : (shell ? 1.04 : 0.56) + random() * 0.658
      lobes.push({
        steam: shell && j % 3 !== 0,
        x: r * cos(a),
        z: r * sin(a),
        radius: core ? 0.85 : (shell ? 0.265 : 0.465) + random() * 0.41,
        height: core ? 0.79 : 0.13 + random() * 1.46,
        phase: random() * 6.28,
        late,
        delay: (late ? after : 0) + (core ? 0 : random() * 0.084),
        life: (0.734 + 0.276 * random() + heavy * 0.483 + (shell ? 0.125 : 0)) * (force < 0.65 ? 0.58 : 1),
        offset: core ? 0.22 : random() * 0.458 - (shell ? 0.37 : 0.161),
      })
    }
    for (let i = 0; i < (heavy ? 31 : force >= 0.81 ? 15 : 0); i++) {
      const a = (TAU * (i + random() * 0.67)) / (heavy ? 31 : 15)
      dust.push({
        x: cos(a),
        z: sin(a),
        r: 0.214 + random() * 0.484,
        delay: 0.011 + random() * 0.087,
        speed: 1 + random() * 0.29,
        phase: random() * 6.28,
      })
    }
    const n = direct ? 25 : heavy ? 32 : force >= 0.8 ? 15 : 6
    for (let j = 0; j < n; j++) {
      const a = j * 2.399 + random() * 0.24
      const scale = Math.sqrt(size)
      const run = (10 + random() * 15) * scale
      const pillar = j % 3 === 0
      rays.push({
        dx: vx * 0.55 + cos(a) * run,
        dy: (2 + random() * 13 + (pillar ? 11 : 0)) * scale,
        dz: vz * 0.55 + sin(a) * run,
        delay: j > 22 ? after * 0.71 : random() * 0.064,
        size: (pillar ? 0.132 : 0.042 + random() * 0.051) * scale,
        tail: pillar ? 0.259 : 0.043 + random() * 0.046,
        spin: random() * 6,
        life: (0.237 + random() * 0.42 + (pillar ? 0.345 : 0)) * min(scale, 1.18),
        heat: pillar ? -0.162 : 0.51,
      })
    }
    const sign = (x - h.x) * cos(h.a) + (z - h.z) * sin(h.a) < 0 ? -1 : 1
    plumes.push({
      x,
      y,
      z,
      direct,
      x0: x,
      z0: z,
      sideX: sign * cos(h.a),
      sideZ: sign * sin(h.a),
      vx,
      vz,
      heavy,
      size,
      force,
      age: 0,
      pan,
      after,
      offsetX,
      offsetZ,
      lobes,
      dust,
      rays,
    })
    thunder(pan, 1 - d * 0.027)
    burst(x, y, z, 18, vx, vz)
    for (let j = 0; j < 4; j++)
      smoke(x + random() - 0.5, y + 0.44 + random(), z + random() - 0.5, vx, vz, true)
    return true
  }
  function step(dt) {
    for (let i = plumes.length - 1; i >= 0; i--) {
      const p = plumes[i]
      if (p.age < p.after && p.age + dt >= p.after) {
        if (p.direct) thunder(p.pan, 0.47)
        else if (p.heavy > 0) thunder(p.pan, 0.34 * p.heavy)
      }
      p.age += dt
      p.x += p.vx * dt
      p.z += p.vz * dt
      // Follow the roof through the first beat, then lose momentum to the slipstream.
      const drag = exp(-(p.direct && p.age < 0.119 ? 0.76 : 3.24) * dt)
      p.vx *= drag
      p.vz *= drag
      if (p.age > (p.heavy ? 1.98 : 1.24)) plumes.splice(i, 1)
    }
  }
  // A gust carries the cap to the outside of the wreck. Let the near-side
  // billows break up sooner as the player overtakes the burning chassis.
  const line = new T.Vector3(),
    anchor = new T.Vector3(),
    away = new T.Vector3()
  function draw(ending = -1) {
    if (plumes.length) {
      anchor.set(h.x, h.y + h.height * 0.49, h.z)
      line.subVectors(camera.position, anchor).normalize()
    }
    const flash = uni.blast.value,
      shade = uni.afterglow.value
    flash.w = shade.w = 0
    for (const p of plumes) {
      const { age, size, heavy } = p
      const power =
        size * (1.76 * exp(-age * 8.91) + (age > p.after ? heavy * 1.31 * exp(-(age - p.after) * 6.67) : 0))
      const light = p.direct ? power * 1.66 + 1.38 * exp(-Math.abs(age - p.after) * 25) : power
      if (light > flash.w) flash.set(p.x, p.y + 0.38, p.z, light)
      const shadow = size * (1 - smooth((age - 0.54) / 0.73)) * roll(age * 4)
      if (shadow > shade.w) shade.set(p.x, age, p.z, shadow)
      for (const q of p.lobes) {
        const t = age - q.delay
        if (t < 0 || t > q.life) continue
        const u = t / q.life
        const swell = roll(t / (p.direct ? 0.172 : 0.245 + 0.142 * heavy))
        const s = size * (q.late ? 0.68 + 0.18 * heavy : 1)
        let r =
          s *
          q.radius *
          (q.steam ? 0.81 : 1) *
          (0.18 + swell * 1.06 + 0.139 * u) *
          (1 - smooth((u - 0.445) / 0.555))
        const rise = s * (swell * (0.29 + 0.646 * q.height) + u * (0.23 + q.height) + u * u * 1.676)
        const travel = s * (swell + (q.steam ? 0.62 : 0.18) * u)
        const sweep = s * (0.18 + 0.62 * heavy) * smooth((age - 0.04) / 0.88)
        const x = p.x + q.x * travel + (q.late ? p.offsetX : 0) + sweep * p.sideX + 0.389 * t * t
        const z = p.z + q.z * travel + (q.late ? p.offsetZ : 0) + sweep * p.sideZ
        away.set(x, p.y + rise, z).sub(anchor)
        const dot = away.dot(line)
        const separation = away.addScaledVector(line, -dot).length()
        const clear = smooth((dot + 0.25) / 3.5) * (1 - smooth((separation - 0.61) / (r + 2.24)))
        // Keep the hit readable even on the trailer. Open a sightline
        // back to the cab as the burning plume rolls into the wake.
        r *= 1 - 0.934 * clear * (p.direct ? smooth((age - 0.11) / 0.25) : 1)
        if (r < 0.03) continue
        const phase = q.phase + 0.29 * Math.floor(t * 15)
        const temp =
          (q.steam ? 0.69 : 1.175) +
          q.offset -
          (q.steam ? 3.17 : 1.958) * u -
          0.089 * q.height +
          0.093 * sin(phase * 2.3)
        fire.puff(
          x,
          p.y + rise,
          z,
          r,
          1 + u * 0.37,
          0.47 * sin(q.phase + t * 3.62),
          q.phase + t * 1.32,
          temp,
          phase,
          q.steam ? -0.74 - 0.24 * sin(q.phase) : clamp(1.18 - u * 1.46),
        )
        if (q.steam) {
          for (let j = 0; j < 2; j++) {
            const a = q.phase + 2.8 * j + t * 2.1
            const puff = r * (0.42 + 0.117 * sin(q.phase + j))
            fire.puff(
              x + r * 0.85 * sin(a),
              p.y + rise + r * (0.46 + 0.38 * j),
              z + r * 0.83 * cos(a),
              puff,
              1.06,
              0.32 * cos(a),
              a,
              temp - 0.17,
              phase + 2 * j,
              -0.96,
            )
          }
        }
        if (heavy && q.radius > 0.67 && !q.late) {
          fire.puff(
            x + r * 0.71 * sin(q.phase),
            p.y + rise + r * 0.77,
            z + r * 0.64 * cos(q.phase),
            r * 0.42,
            1.07,
            0,
            phase,
            temp - 0.327,
            phase + 1,
            clamp(1 - u),
          )
        }
      }
      for (const q of p.dust) {
        const t = age - q.delay
        if (t < 0 || t > 1.12) continue
        const u = t / (0.61 + heavy * 0.448)
        if (u >= 1) continue
        const dist = (0.52 + roll(u * 0.86) * 2.81) * size * q.speed
        const r = q.r * size * (0.11 + 1.015 * roll(u * 3.4)) * (1 - smooth((u - 0.41) / 0.59))
        const x = p.x0 + q.x * dist,
          z = p.z0 + q.z * dist
        const light = uni.twilight.value * (1 - 0.84 * exp(-t * 3.4))
        const floor = level(x, z)
        fire.puff(
          x,
          floor + r * 0.18,
          z,
          r,
          0.34 + 0.27 * u,
          0.018,
          q.phase,
          light,
          q.phase + 0.2 * Math.floor(12 * t),
          2,
        )
      }
      for (const ray of p.rays) trail.arc(p, ray, p.age - ray.delay)
    }
    if (ending >= 0) crown(fire, trail, h, ending)
    fire.flush()
    trail.flush()
  }
  return { reset, draw, step, erupt }
}

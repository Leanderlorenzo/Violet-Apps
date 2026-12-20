import { burnSound } from './audio.js'
import { T, scene, uni, PI, TAU, damp, min, max, clamp, sin, cos, exp, abs, rng } from './core.js'

// All the flames and hot metal share one dynamic 3D mesh. Hue follows
// temperature down each twisted strand, fading to red as it breaks up.
const sides = 5,
  sections = 6,
  perCar = 16,
  cap = 4 * perCar * (sections + 1) * sides + 164 * 6
function incandescent() {
  const g = new T.BufferGeometry()
  const data = new Float32Array(cap * 4)
  const buf = new T.InterleavedBuffer(data, 4).setUsage(T.DynamicDrawUsage)
  g.setAttribute('position', new T.InterleavedBufferAttribute(buf, 3, 0))
  g.setAttribute('heat', new T.InterleavedBufferAttribute(buf, 1, 3))
  const ids = new Uint16Array(cap * 6)
  const index = new T.BufferAttribute(ids, 1).setUsage(T.DynamicDrawUsage)
  g.setIndex(index)
  const m = new T.ShaderMaterial({
    side: T.DoubleSide,
    vertexShader: `
      attribute float heat;
      varying float temperature;
      void main(){
        temperature=heat;
        gl_Position=projectionMatrix*viewMatrix*vec4(position,1.);
      }`,
    fragmentShader: `
      varying float temperature;
      void main(){
        float h=clamp(temperature,0.,1.25);
        vec3 rgb=mix(vec3(.38,.033,.004),vec3(1.18,.218,.015),smoothstep(.04,.39,h));
        rgb=mix(rgb,vec3(1.26,.69,.096),smoothstep(.39,.80,h));
        rgb=mix(rgb,vec3(1.31,1.08,.74),smoothstep(.79,1.11,h));
        gl_FragColor=vec4(rgb,.17+.67*smoothstep(.11,.90,h));
      }`,
  })
  const obj = new T.Mesh(g, m)
  obj.layers.set(3)
  obj.frustumCulled = false
  obj.visible = false
  scene.add(obj)
  let p = 0,
    n = 0
  function vertex(x, y, z, h) {
    data[p++] = x
    data[p++] = y
    data[p++] = z
    data[p++] = h
  }
  function face(a, b, c) {
    ids[n++] = a
    ids[n++] = b
    ids[n++] = c
  }
  function ring(x, y, z, r, f, temperature, connect) {
    const start = p / 4
    for (let j = 0; j < sides; j++) {
      const a = f + (j * TAU) / sides
      vertex(x + r * cos(a), y + 0.07 * r * sin(3 * a), z + r * sin(a), temperature + 0.043 * sin(a * 3.1))
      if (connect) {
        const k = start + j,
          l = start + ((j + 1) % sides)
        face(k, l, k - sides)
        face(l, l - sides, k - sides)
      }
    }
  }
  function chip(x, y, z, dx, dy, dz, r, heat) {
    const i = p / 4
    vertex(x + dx, y + dy, z + dz, heat)
    vertex(x + r, y, z, heat * 0.92)
    vertex(x, y + r, z, heat)
    vertex(x - r, y, z, heat * 0.92)
    vertex(x, y - r, z + r, heat)
    vertex(x - dx * 0.72, y - dy * 0.72, z - dz * 0.72, heat * 0.42)
    for (let j = 0; j < 4; j++) {
      const k = i + 1 + j,
        l = i + 1 + ((j + 1) % 4)
      face(i, k, l)
      face(i + 5, l, k)
    }
  }
  function close() {
    obj.visible = n > 0
    g.setDrawRange(0, n)
    if (n) {
      buf.clearUpdateRanges()
      buf.addUpdateRange(0, p)
      buf.needsUpdate = true
      index.clearUpdateRanges()
      index.addUpdateRange(0, n)
      index.needsUpdate = true
    }
    p = n = 0
  }
  return { ring, chip, close }
}

// A low-poly plume uses drifting, rotating volumes. Lit bottoms stay
// close to the flame while the cooler smoke breaks away down the street.
function plume() {
  const material = new T.ShaderMaterial({
    transparent: true,
    depthWrite: false,
    vertexShader: `
      attribute vec3 ash;
      varying vec3 tint;
      varying float alpha;
      void main(){
        vec3 v=position;
        vec4 point=instanceMatrix*vec4(v,1.);
        float light=clamp(.43+.32*v.y+.16*v.x+.075*v.z,0.,1.);
        tint=mix(vec3(.047,.044,.056),vec3(.305,.281,.275),light);
        tint+=vec3(.68,.218,.044)*ash.y*(.62-.39*v.y);
        alpha=ash.x;
        gl_Position=projectionMatrix*viewMatrix*point;
      }`,
    fragmentShader: `
      varying vec3 tint;
      varying float alpha;
      void main(){gl_FragColor=vec4(tint,alpha);}`,
  })
  const geometry = new T.IcosahedronGeometry(1, 0)
  const attr = new T.InstancedBufferAttribute(new Float32Array(3 * 54), 3).setUsage(T.DynamicDrawUsage)
  geometry.setAttribute('ash', attr)
  const clouds = new T.InstancedMesh(geometry, material, 54)
  clouds.instanceMatrix.setUsage(T.DynamicDrawUsage)
  clouds.layers.set(3)
  clouds.frustumCulled = false
  clouds.visible = false
  clouds.count = 0
  scene.add(clouds)
  const o = new T.Object3D()
  return function draw(smoke) {
    let index = 0
    for (const a of smoke) {
      if (!a.life) continue
      const t = a.life / a.duration,
        u = 1 - t
      const size = a.r * (0.47 + u * 1.17)
      o.position.set(a.x, a.y, a.z)
      o.rotation.set(a.phase + u * 0.71, u * 2.43 + a.phase, u * 0.19 + a.phase * 0.74)
      o.scale.set(size, size * 0.88, size * 1.17)
      o.updateMatrix()
      clouds.setMatrixAt(index, o.matrix)
      attr.setXYZ(index++, a.opacity * min(1, u * 9) * t ** 1.04, a.lit * t ** 5, 0)
    }
    clouds.visible = index > 0
    clouds.count = index
    if (index) {
      clouds.instanceMatrix.needsUpdate = true
      attr.needsUpdate = true
    }
  }
}

export function vehicleFire(hero, police) {
  const mesh = incandescent(),
    clouds = plume()
  const sparks = Array.from({ length: 164 }, () => ({ life: 0 })),
    smoke = Array.from({ length: 54 }, () => ({ life: 0 }))
  let serial = 0,
    puff = 0,
    random = rng(608),
    time = 0
  const sources = [{}, {}, {}, {}]
  const strands = Array.from({ length: perCar }, (_, i) => {
    const a = i * 2.39996,
      offset = i < 3 ? 0.115 : 0.15 + random() * 0.55
    return {
      seed: a,
      dx: cos(a) * offset,
      dz: sin(a) * offset * 0.64,
      frequency: 2.67 + random() * 1.25,
      ht: i < 3 ? 1.02 : 0.5 + random() * 0.67,
      girth: i < 3 ? 0.315 : 0.108 + random() * 0.151,
      core: i < 3,
    }
  })
  function reset() {
    time = serial = puff = 0
    random = rng(608)
    for (let p of sparks) p.life = 0
    for (let p of smoke) p.life = 0
    for (let s of sources) {
      s.car = null
      s.intensity = s.age = s.puff = s.emb = 0
      s.wrecked = false
    }
    mesh.close()
    clouds(smoke)
  }
  reset()
  function particle(x, y, z, vx, vy, vz, r, life, gravity) {
    let p = sparks[serial++ % sparks.length]
    p.x = x
    p.y = y
    p.z = z
    p.vx = vx
    p.vy = vy
    p.vz = vz
    p.r = r
    p.duration = p.life = life
    p.gravity = gravity
  }
  function contact(c, x, y, z, down) {
    // Contact chips leave the surface at different angles. A few hot
    // pieces keep travelling after the white marker contracts.
    const n = down ? 23 : 8,
      q = sin(c.a),
      w = cos(c.a)
    const bias = random() * TAU
    for (let i = 0; i < n; i++) {
      const a = bias + i * 2.4 + random() * 0.51
      const f = (down ? 7.9 : 4.5) * (1 + random())
      particle(
        x,
        y,
        z,
        c.v * q * 0.75 + cos(a) * f,
        1.3 + random() * 4.4,
        -c.v * w * 0.75 + sin(a) * f,
        0.018 + random() * 0.022,
        (down ? 0.19 : 0.085) + random() * (down ? 0.244 : 0.117),
        17.8,
      )
    }
  }
  function step(dt, stats) {
    time += dt
    for (let p of sparks) {
      if (!p.life) continue
      p.life = max(0, p.life - dt)
      p.vy -= p.gravity * dt
      p.x += p.vx * dt
      p.z += p.vz * dt
      p.y += p.vy * dt
      if (p.y < 0.06) {
        p.y = 0.06
        p.vy = abs(p.vy) * 0.38
        p.vx *= 0.71
        p.vz *= 0.71
      }
    }
    for (let p of smoke) {
      if (!p.life) continue
      p.life = max(0, p.life - dt)
      p.vx *= exp(-1.97 * dt)
      p.vz *= exp(-1.97 * dt)
      p.y += p.vy * dt
      p.x += dt * (p.vx + 0.21 * sin(time * 5 + p.phase))
      p.z += dt * p.vz
    }
    // Keep a fire attached to the same wreck when the patrol pool changes order.
    for (const c of police) {
      if (c.dead < 0 || (!c.dead && c.stage !== 2) || sources.some((s) => s.car === c)) continue
      const slot = sources.find((s) => !s.car)
      if (slot) slot.pending = c
      if (slot) slot.car = c
    }
    for (let i = 0; i < sources.length; i++) {
      const s = sources[i],
        c = s.car
      const destroyed = c && c.dead > 0
      if (!c || !police.includes(c) || c.dead < 0 || (!destroyed && c.stage !== 2)) {
        s.car = null
        s.age = s.intensity = s.emb = s.puff = 0
        s.wrecked = false
        continue
      }
      if (s.pending) {
        s.pending = null
        s.phase = 4.12 * i + time * 0.21
        s.side = (c.scars || 0) % 2 === 0 ? 1 : -1
        stats.fires++
      }
      if (destroyed && !s.wrecked) {
        s.wrecked = true
        s.ignition = time
        s.puff = 0
        s.emb = 0
        const dx = c.x - hero.x,
          dz = c.z - hero.z
        burnSound((dx * cos(hero.a) + dz * sin(hero.a)) / 10, Math.hypot(dx, dz))
      }
      s.age += dt
      const bank = c.bank || 0,
        q = sin(c.a),
        w = cos(c.a)
      const frac = clamp(s.age * 1.27)
      const offset = s.side * (0.47 - 0.24 * frac)
      const lateral = offset * cos(bank) - 1.115 * sin(bank)
      // Let fire climb over the edge of the crushed front end, even
      // when it is turning over. Heat rises in world space.
      const inverted = clamp(0.49 - cos(bank) * 0.78)
      const forward = destroyed ? 1.61 + 0.34 * inverted : 1.71
      s.x = c.x + forward * q + lateral * w
      s.z = c.z - forward * w + lateral * q
      s.y = max(
        0.37,
        (c.y || 0) +
          max(
            0.16 * inverted + 0.41 * abs(sin(bank)),
            (c.unit === 2 ? 1.41 : c.unit ? 1.24 : 1.09) * cos(bank) + offset * sin(bank),
          ),
      )
      s.windX = destroyed ? -c.dx : -q * c.v
      s.windZ = destroyed ? -c.dz : w * c.v
      s.q = q
      s.w = w
      const falloff = destroyed ? clamp(c.dead * 1.36) : 1
      const target = destroyed
        ? (1 + 0.47 * exp(-((time - s.ignition - 0.16) ** 2) / 0.017)) * falloff
        : 0.28 + 0.26 * frac
      s.intensity = damp(s.intensity, target, destroyed ? 14 : 5.8, dt)
      const heat = s.intensity
      if (heat < 0.025 || abs(s.x - hero.x) + abs(s.z - hero.z) > 41) continue
      s.emb -= dt
      s.puff -= dt
      if (s.emb <= 0) {
        s.emb = (0.016 + 0.022 * random()) / max(0.3, heat)
        particle(
          s.x + random() * 0.56 - 0.28,
          s.y + 0.32 * heat,
          s.z + random() * 0.56 - 0.28,
          -s.windX * 0.38 + random() * 3 - 1.5,
          1.7 + random() * 3.25,
          -s.windZ * 0.38 + random() * 3 - 1.5,
          0.021 + 0.021 * random(),
          0.18 + 0.46 * random(),
          2.3,
        )
      }
      if (s.puff <= 0) {
        s.puff = (0.043 + random() * 0.018) / max(0.66, heat)
        const p = smoke[puff++ % smoke.length]
        p.duration = p.life = 0.77 + random() * 0.72
        p.phase = random() * TAU
        p.lit = heat
        p.opacity = 0.52 + 0.3 * random()
        p.x = s.x + random() * 0.38 - 0.19 + s.windX * 0.021
        p.y = s.y + 0.28 + 0.38 * heat
        p.z = s.z + random() * 0.38 - 0.19 + s.windZ * 0.021
        p.vx = -s.windX * 0.52 + random() - 0.5
        p.vz = -s.windZ * 0.52 + random() - 0.5
        p.vy = 1.32 + random() * 1.77
        p.r = (0.65 + random() * 0.37) * (0.51 + heat * 0.63)
      }
    }
  }
  function draw() {
    let used = 0
    for (const s of sources) {
      if (!s.car || s.intensity < 0.022 || abs(s.x - hero.x) + abs(s.z - hero.z) > 41) continue
      const f = time * 16.5 + s.phase
      const strength = s.intensity * (0.97 + 0.067 * sin(f) + 0.039 * sin(f * 2.48))
      // Borrow the least influential light slots only while burning.
      const slot = min(uni.activeLamps.value, uni.sources.value.length - 1 - used)
      uni.activeLamps.value = max(uni.activeLamps.value, slot + 1)
      used++
      uni.sources.value[slot].set(s.x, s.y + 0.39 * strength, s.z, 3.2 + strength * 2.24)
      uni.glow.value[slot].set(1.91 * strength, 0.586 * strength, 0.106 * strength)
      for (const b of strands) {
        const v = time * b.frequency + b.seed + s.phase
        const u = v - Math.floor(v)
        const sweep = sin(PI * u)
        const p = b.core ? 0.89 + 0.12 * sin(v * 5) : 0.45 + 0.7 * sweep
        const reach = (0.35 + 1.19 * strength) * b.ht * p
        const w = (0.53 + 0.47 * min(1, strength)) * b.girth * (b.core ? 1 : sweep)
        const dx = b.dx * (0.39 + 0.86 * strength),
          dz = b.dz * (0.48 + 0.74 * strength)
        const x = s.x + dx * s.w - dz * s.q,
          z = s.z + dx * s.q + dz * s.w
        for (let j = 0; j <= sections; j++) {
          const t = j / sections
          const flick = f + b.seed - 3.6 * t
          const along = reach * t
          const sway = (0.083 + 0.184 * t) * along
          const drift = along * (0.047 + 0.069 * t)
          const radius =
            w *
            (j === sections ? 0.009 : (0.59 + 0.55 * sin(t * PI * 1.07)) * (1 - t * 0.66)) *
            (1 + 0.14 * cos(flick * 2.14))
          const y = s.y - 0.042 + along - 0.081 * min(1, strength)
          const heat = (b.core ? 1.31 : 0.94) - t * 0.86 + 0.093 * sin(flick * 2.07)
          mesh.ring(
            x + s.windX * drift + sway * sin(flick),
            y,
            z + s.windZ * drift + sway * cos(flick * 1.21),
            radius,
            b.seed + t * 0.83,
            heat,
            j > 0,
          )
        }
      }
    }
    for (const p of sparks) {
      if (!p.life) continue
      const t = p.life / p.duration
      const length = p.gravity > 10 ? 0.016 : 0.008
      mesh.chip(
        p.x,
        p.y,
        p.z,
        p.vx * length,
        p.vy * length,
        p.vz * length,
        p.r * min(1, t * 3),
        0.13 + 1.24 * t,
      )
    }
    mesh.close()
    clouds(smoke)
  }
  return { reset, step, contact, draw }
}

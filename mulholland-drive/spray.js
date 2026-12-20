import { T, scene, uni, TAU, cos, sin, abs, exp, hypot, max, min, clamp, rng } from './core.js'
import { sides, lateral, along } from './city.js'

// Use the same curb profile as the road mesh. Only query it near touchdown.
export function pavement(x, z) {
  for (const edge of sides) {
    const depth = lateral(edge, x, z)
    if (depth < 0 || depth > (edge.wide ? 4.8 : 1.5)) continue
    const u = along(edge, x, z)
    if (u >= edge.left * depth && u <= edge.len + edge.right * depth) return 0.157
  }
  return 0.009
}
export function splatter(h) {
  const limit = 192
  const material = new T.ShaderMaterial({
    uniforms: uni,
    vertexShader: `
      varying vec3 pigment,N,P;
      void main(){
        vec4 world=modelMatrix*instanceMatrix*vec4(position,1.);
        N=normalize(mat3(instanceMatrix)*normal);
        P=world.xyz;
        pigment=instanceColor;
        gl_Position=projectionMatrix*viewMatrix*world;
      }`,
    fragmentShader: `
      varying vec3 pigment,N,P;
      uniform vec4 cars[14];
      void main(){
        vec3 n=normalize(N),eye=normalize(cameraPosition-P);
        vec2 d=P.xz-cars[0].xy;
        float beam=smoothstep(1.,3.,dot(d,vec2(cars[0].w,-cars[0].z)))*(1.-smoothstep(1.,5.,abs(dot(d,cars[0].zw))));
        float shine=pow(max(0.,dot(n,normalize(eye+vec3(.3,.84,-.36)))),13.);
        gl_FragColor=vec4(pigment*(.56+.36*max(0.,n.y)+.29*beam)+vec3(.186,.084,.075)*shine,.0);
      }`,
  })
  const beads = new T.InstancedMesh(new T.IcosahedronGeometry(1, 0), material, limit)
  beads.frustumCulled = false
  beads.layers.set(3)
  beads.name = 'Impact spray'
  beads.instanceMatrix.setUsage(T.DynamicDrawUsage)
  beads.setColorAt(0, new T.Color())
  scene.add(beads)
  const axis = new T.Vector3(0, 1, 0),
    dir = new T.Vector3(),
    obj = new T.Object3D(),
    ink = new T.Color()
  let bits = [],
    dice
  function reset() {
    bits.length = 0
    dice = rng(9517)
    beads.count = 0
    beads.visible = false
  }
  function emit(x, y, z, vx, vz, edge = 0, secondary = false) {
    const speed = hypot(vx, vz),
      energy = clamp(speed / 14, 0.15, 1)
    const dx = vx / (speed || 1),
      dz = vz / (speed || 1)
    const count = secondary ? 12 : Math.ceil(22 + 37 * energy)
    for (let i = 0; i < count; i++) {
      const a = TAU * dice(),
        radius = (0.7 + dice() ** 1.6 * 4.6) * (0.58 + 0.58 * energy)
      const fan = sin(a) * radius + edge * 1.95
      const carry = cos(a) * radius * 0.77 + speed * (0.035 + 0.51 * dice())
      const scale = secondary ? 0.53 : 1
      bits.push({
        x,
        y: y + dice() * 0.206 * scale,
        z,
        vx: (dx * carry - dz * fan) * scale,
        vz: (dz * carry + dx * fan) * scale,
        vy: (0.43 + dice() ** 1.4 * (3.02 + energy * 2.5)) * scale,
        size: (0.024 + dice() ** 2 * 0.055) * scale,
        shade: 0.7 + 0.34 * dice(),
        age: 0,
        ground: false,
        picked: secondary,
        life: 3.7 + dice() * 2.2,
      })
    }
    if (bits.length > limit) bits.splice(0, bits.length - limit)
  }
  function step(dt) {
    const sn = sin(h.a),
      cs = cos(h.a)
    for (let j = bits.length - 1; j >= 0; j--) {
      const p = bits[j],
        x = p.x - h.x,
        z = p.z - h.z
      p.age += dt
      if (p.age > p.life || x * x + z * z > 49 * 49) {
        bits.splice(j, 1)
        continue
      }
      if (p.ground) {
        const side = x * cs + z * sn,
          along = z * cs - x * sn
        if (!p.picked && h.v > 4 && abs(abs(side) - h.W + 0.1) < 0.19 && abs(abs(along) - h.A) < 0.28) {
          p.picked = true
          p.ground = false
          p.vy = 0.74 + dice() * 1.43
          p.vx = -sn * h.v * 0.19 + cs * side
          p.vz = cs * h.v * 0.19 + sn * side
          p.size *= 0.76
        }
        continue
      }
      p.vy -= 15.7 * dt
      p.vx *= exp(-dt * 0.81)
      p.vz *= exp(-dt * 0.81)
      p.x += p.vx * dt
      p.y += p.vy * dt
      p.z += p.vz * dt
      if (p.vy >= 0 || p.y > 0.21) continue
      const floor = pavement(p.x, p.z)
      if (p.y > floor + p.size * 0.44) continue
      p.y = floor + 0.013
      p.ground = true
      p.angle = Math.atan2(p.vx, p.vz)
      p.spread = clamp(0.9 + hypot(p.vx, p.vz) * 0.23, 1.05, 2.98)
    }
  }
  function draw() {
    beads.visible = !!bits.length
    beads.count = bits.length
    if (!bits.length) return
    for (let i = 0; i < bits.length; i++) {
      const p = bits[i],
        size = p.size * clamp((p.life - p.age) * 1.72)
      obj.position.set(p.x, p.y, p.z)
      if (p.ground) {
        obj.rotation.set(0, p.angle, 0)
        obj.scale.set(size * 1.29, 0.016, size * p.spread)
      } else {
        dir.set(p.vx, p.vy, p.vz)
        obj.scale.set(size, size * (1 + min(2.8, dir.length() * 0.29)), size)
        obj.quaternion.setFromUnitVectors(axis, dir.normalize())
      }
      obj.updateMatrix()
      const f = p.shade * (p.ground ? 0.63 : 1)
      beads.setMatrixAt(i, obj.matrix)
      beads.setColorAt(i, ink.setRGB(0.865 * f, 0.046 * f, 0.064 * f))
    }
    beads.instanceMatrix.needsUpdate = beads.instanceColor.needsUpdate = true
  }
  reset()
  return { emit, draw, step, reset }
}

import { T, sin, cos, clamp, mix, camera, uni, scene, rng } from './core.js'
import { vehicle, release, trailer, lineup } from './fleet.js'
import { level, surface } from './sand.js'

// In the tracking shot the camera travels with the lead truck. Positions
// are offsets from that moving frame, so the heads of the ranks can jostle
// independently without ever accumulating drift or needing a loop cut.
const lanes = [
  ['nux', 3.32, 5.9],
  ['giga', -3.79, 7.55],
  ['doof', 4.64, 16.5],
  ['peace', -6.86, 13.95],
  ['pole', -3, 16.7],
  ['pursuit', 7.2, 12.2],
  ['big', 1.42, 22.85],
  ['fdk', -8.55, 24.3],
  ['rock', -4.97, 22.63],
  ['mack', -1.44, 28.13],
  ['bug', 8.64, 21.88],
  ['razor', -10.86, 17.46],
  ['scout', 11.51, 14.38],
  ['digger', 12.47, 26.41],
  ['blitz', -11.83, 29.1],
  ['carrier', 4.9, 33.76],
  ['elvis', -6.48, 34.81],
  ['jerry', -14.96, 23.42],
  ['rhino', 15.68, 19.64],
  ['buick', -16.42, 32.3],
  ['frank', -12.94, 37.52],
  ['eater', -8.57, 43.2],
  ['dodge', -3.86, 40.6],
  ['claw', 1.02, 38.21],
  ['bones', 9.24, 35.31],
  ['fire4', 13.51, 37.39],
  ['plough', 17.82, 31.85],
  ['prince', -19.28, 26.46],
  ['med', 20.38, 22.5],
  ['jaw', -2.5, 50.8],
  ['royal', 4.4, 44.8],
  ['cathedral', -13.9, 52.8],
  ['bristle', 10.21, 46.3],
]
export function procession() {
  const pack = []
  const picker = new T.Raycaster()
  function clear() {
    for (const c of pack) release(c)
    pack.length = 0
  }
  function open(lead) {
    for (const [id] of lanes) pack.push(vehicle(id === lead.id ? 'rig' : id))
  }
  function pick(lead, x, y) {
    picker.setFromCamera({ x, y }, camera)
    const hits = picker.intersectObjects([lead.root, ...pack.map((c) => c.root)], true)
    for (const hit of hits) {
      let p = hit.object
      while (p && p.parent !== scene) p = p.parent
      if (p === lead.root) return -1
      const other = pack.find((c) => c.root === p)
      if (other) return lineup.findIndex(([id]) => id === other.id)
    }
    return -1
  }
  function drive(h, t) {
    const width = clamp((camera.aspect - 0.46) / 0.98)
    const tall = h.jetpair
    const extra = clamp((h.W - 1) * 1.6)
    const back = h.rear ? 1 : 0
    const scale = mix(1.01, 1.47, width)
    for (let i = -1; i < pack.length; i++) {
      const c = i < 0 ? h : pack[i],
        lead = i < 0
      const phase = i * 2.23
      const s = sin(t * 0.8 + phase),
        shift = sin(t * 1.72 + phase)
      const [_, x, z] = lead ? ['', 0, 0] : lanes[i]
      c.x = lead ? 0.08 * s : (x + Math.sign(x) * extra * 0.44) * scale + 0.28 * s + 0.103 * shift
      c.z = lead
        ? 0.11 * shift
        : z + sin(t * 0.89 + phase * 1.37) * (i < 2 ? 0.92 : 1.27) + 0.4 * shift + back
      c.a = lead ? -0.061 + 0.031 * sin(0.95 * t) : -0.014 * x + 0.058 * cos(t * 0.76 + phase)
      c.tow = c.a + (lead ? 0.14 : 0.02) + 0.026 * shift
      c.traveled = t * 18.2 - c.z
      c.v = 18.2
      c.bounce = 0.026 * sin(t * 9 + phase) + 0.038 * shift
      c.bank = 0.014 * s
      trailer(c, 0)
      surface(c, level)
      if (c.rear) surface(c.rear, level)
    }
    const len =
      (h.bike ? 15.36 : 17.55 + 5.27 * extra + (h.id === 'cathedral' ? 5.7 : tall ? 2.85 : 0)) +
      width * 0.51 +
      Math.max(0, 0.45 / camera.aspect - 1) * 6
    const alt =
      (h.bike ? 5.06 : 6.26 + 1.93 * extra + (h.rear ? 0.64 : tall ? 1.12 : 0)) + 0.128 * sin(0.86 * t)
    const yaw = 0.009 + 0.024 * sin(0.47 * t)
    const pitch = Math.atan2(alt, len - h.L - 0.69) - 0.052
    camera.position.set(Math.sin(yaw) * len, h.y + alt, -Math.cos(yaw) * len)
    camera.lookAt(0, h.y + alt - Math.tan(pitch) * len, 0)
  }
  return { open, clear, pack, pick, drive }
}

// Dust rolls outwards from each wheel track. Each puff is a 3D ellipsoid
// with turbulent extinction through its thickness. Keep the sand visible
// below the grit by preserving material IDs in the alpha channel.
export function spindrift() {
  const mat = new T.ShaderMaterial({
    uniforms: uni,
    transparent: true,
    depthWrite: false,
    blending: T.CustomBlending,
    blendSrc: T.SrcAlphaFactor,
    blendDst: T.OneMinusSrcAlphaFactor,
    blendSrcAlpha: T.ZeroFactor,
    blendDstAlpha: T.OneFactor,
    vertexShader: `
   varying vec3 local,shade; varying float thickness;
   void main(){
    vec4 p=instanceMatrix*vec4(position,1.);
    vec3 n=normalize(mat3(instanceMatrix)*(position/vec3(dot(instanceMatrix[0].xyz,instanceMatrix[0].xyz),dot(instanceMatrix[1].xyz,instanceMatrix[1].xyz),dot(instanceMatrix[2].xyz,instanceMatrix[2].xyz))));
    thickness=clamp(dot(n,normalize(cameraPosition-p.xyz)),0.,1.);
    shade=instanceColor; local=position;
    gl_Position=projectionMatrix*viewMatrix*p;
   }`,
    fragmentShader: `
    uniform highp sampler3D salt;
    uniform float twilight,time,ochre;
    varying vec3 local,shade;varying float thickness;
    void main(){
      vec3 p=local*vec3(3.2,2.1,2.8)+vec3(shade.y*47.,-time*.83,shade.z*7.);
      float f=texture(salt,p/64.).r+.47*texture(salt,p*2.57/64.).r+.19*texture(salt,p*6.4/64.).r;
      float alpha=clamp(shade.x*smoothstep(.11,.87,thickness)*smoothstep(.32,1.14,f+.17*thickness),0.,.96);
      vec3 warm=mix(vec3(1.,.758,.454),vec3(.869,.77,.641),ochre);
      vec3 tint=mix(warm,vec3(.122,.29,.437),twilight);
      gl_FragColor=vec4(tint*(.89+.147*local.y+.13*f),alpha);
    }`,
  })
  const grit = windGrains()
  const mesh = new T.InstancedMesh(new T.IcosahedronGeometry(1, 1), mat, 352)
  mesh.frustumCulled = false
  mesh.layers.set(3)
  mesh.name = 'Suspended sand'
  mesh.instanceMatrix.setUsage(T.DynamicDrawUsage)
  scene.add(mesh)
  const m = new T.Matrix4(),
    col = new T.Color(),
    r = rng(794)
  const seeds = Array.from({ length: 352 }, () => r())
  function add(x, y, z, w, h, d, a, seed, u) {
    m.makeScale(w, h, d).setPosition(x, y, z)
    mesh.setMatrixAt(mesh.count, m)
    mesh.setColorAt(mesh.count++, col.setRGB(a, seed, u))
  }
  return (h, cars, t, intro, wind) => {
    grit(wind, intro)
    mesh.count = 0
    if (intro)
      for (let i = 0; i < cars.length; i++) {
        const c = cars[i]
        for (let s of [-1, 1])
          for (let j = 0; j < (i < 4 ? 8 : 4); j++) {
            const seed = seeds[mesh.count],
              u = (t * (0.97 + seed * 0.31) + (j + seed * 0.46) / (i < 4 ? 8 : 4)) % 1
            const size = 0.37 + u * (2.31 + seed)
            const z = c.z + -c.L * 0.49 + u * 13.8
            const x = c.x + s * (c.W * 1.18 + u * (1.66 + seed * 2.64)) + u * u * 2.7
            add(
              x,
              level(x, z) + size * (0.18 + seed * 0.46),
              z,
              size * 1.31,
              size * (0.62 + seed * 0.31),
              size * 1.98,
              (0.69 - 0.58 * u) * Math.min(1, u * 19, (1 - u) * 5),
              seed,
              u,
            )
          }
      }
    if (wind > 0)
      for (let i = 0; i < 64; i++) {
        const seed = seeds[i],
          a = seeds[i + 48]
        const u = (t * (0.128 + a * 0.094) + seed) % 1
        const x = h.x + u * 91 - 46,
          z = h.z + (a - 0.51) * 78 + (intro ? 13 : 0)
        const high = i % 4 === 0
        const y = level(x, z) + (high ? 1.82 : 0.32) + 0.85 * seed
        add(
          x,
          y,
          z,
          6 + 9 * a,
          high ? 1.46 + seed * 2.1 : 0.19 + a * 0.65,
          1.95 + 4 * seed,
          wind * (high ? 0.51 : 0.74) * Math.sin(Math.PI * u),
          a,
          u,
        )
      }
    // A few thinner eddies get high enough to catch the light across
    // the road during a gust. Keep the steering corridor visible.
    if (wind > 0 && !intro) {
      for (let i = 0; i < 16; i++) {
        const seed = seeds[i + 71],
          v = seeds[i + 39]
        const u = (t * (0.58 + 0.28 * seed) + v) % 1
        const side = (u - 0.5) * 58,
          along = seed * 34 - 3
        const x = h.x + side * cos(h.a) + along * sin(h.a)
        const z = h.z + side * sin(h.a) - along * cos(h.a)
        add(
          x,
          level(x, z) + v * 3.1,
          z,
          4 + v * 4,
          0.21 + 0.78 * v,
          1.14 + 1.92 * v,
          wind * 0.84 * Math.sin(Math.PI * u),
          seed,
          u,
        )
      }
    }
    mesh.visible = !!mesh.count
    if (mesh.visible) mesh.instanceMatrix.needsUpdate = mesh.instanceColor.needsUpdate = true
  }
}

// Tiny elongated grains, with depth testing and perspective falloff.
// Their speed and colour change with the crosswind and day/night cycle.
function windGrains() {
  const r = rng(713)
  const g = new T.InstancedBufferGeometry().copy(new T.OctahedronGeometry(1, 0))
  const grains = Array.from({ length: 4600 }, () => [r(), r(), r(), r()])
  g.setAttribute('seed', new T.InstancedBufferAttribute(new Float32Array(grains.flat()), 4))
  const mat = new T.ShaderMaterial({
    uniforms: uni,
    vertexShader: `
    uniform vec3 centre;uniform float time,gust,parade,gale;
    attribute vec4 seed;
    varying float tint;
    void main(){
      // A second, finer cloud fills the space between the camera and
      // the wheels. Wrap particles in world space outside the lens.
      if(gl_InstanceID>=720){
        float vortex=sin(seed.y*43.+time*2.4);
        vec3 span=vec3(43.,30.,43.);
        vec3 wind=vec3(18.+seed.z*12.,1.2,-4.);
        vec3 shift=vec3(.55*vortex,1.4*vortex+.64*sin(time*5.+seed.z*41.),.83*vortex);
        vec3 p=mod(seed.xyz*span+time*wind+shift-cameraPosition+span*.5,span)-span*.5;
        float dist=length(p);
        float envelope=smoothstep(.48,.97,gale)*smoothstep(1.6,5.8,dist)*(1.-smoothstep(12.,21.,dist));
        envelope*=1.-smoothstep(11.,15.,abs(p.y));
        float size=(.008+.017*seed.w*seed.w)*envelope;
        float reach=1.22+4.5*seed.z;
        p+=size*vec3(position.x*reach,position.y+position.x*vortex,position.z-.48*position.x);
        tint=fract(seed.y*46.73);
        gl_Position=projectionMatrix*viewMatrix*vec4(cameraPosition+p,1.);
        return;
      }
      float a=fract(seed.x+time*(.18+.19*seed.z));
      float drift=sin(13.*a+seed.w*29.);
      vec3 p=vec3(74.*a-37.,seed.y*seed.y*(9.+7.*gale)+.46*drift+.29,seed.z*64.-31.+a*6.);
      float run=smoothstep(.0,.2,a)*(1.-smoothstep(.8,1.,a));
      float radius=(.008+.021*seed.w)*run*smoothstep(.1,.55,max(gust,gale)+.18*parade);
      tint=seed.w;
      p+=position*vec3(5.+8.*seed.w+9.*gale,1.,1.)*radius;
      p.y+=radius*position.x*drift;
      gl_Position=projectionMatrix*viewMatrix*vec4(centre+p,1.);
    }`,
    fragmentShader: `
    uniform float twilight,ochre,gale;
    varying float tint;
    void main(){
      vec3 sand=mix(vec3(.773,.469,.242),vec3(1.,.873,.633),tint);
      sand=mix(sand,vec3(.684,.583,.437)+tint*.29,ochre);
      sand=mix(sand,vec3(.107,.239,.363)+tint*.19,twilight);
      sand=mix(sand,mix(vec3(.291,.087,.037),vec3(1.,.724,.341),tint),gale);gl_FragColor=vec4(sand,.98);
    }`,
  })
  const m = new T.Mesh(g, mat)
  m.frustumCulled = false
  m.name = 'Windborne grit'
  m.layers.set(3)
  scene.add(m)
  return (wind, intro) => {
    m.visible = wind > 0.1
    g.instanceCount = intro
      ? 231
      : Math.min(720, Math.round(wind * 1040)) + (uni.gale.value > 0.48 ? 3880 : 0)
  }
}

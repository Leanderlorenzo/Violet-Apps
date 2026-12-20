import {
  T,
  scene,
  feedback,
  feedbackDepth,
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
import { snapTime } from './hit-cues.js'
import { smoke } from './effects.js'
import { flashMesh, strike } from './cels.js'
export function strobes(h) {
  const finish = confirmations()
  const parent = group(h.rider.tip)
  parent.scale.setScalar(1.21)
  // Two shells of embers. Each cluster expands at a different rate
  // after the incandescent centre collapses, even at low refresh rates.
  const sprays = Array.from({ length: 2 }, (_, k) => {
    const b = new Build()
    for (let j = 0; j < 9; j++) {
      const a = j * 2.4 + k * 2.066,
        d = 0.27 + 0.59 * Math.abs(sin(j * 11.27 + k * 4.7))
      const x = cos(a) * d,
        y = sin(a) * d,
        z = -0.36 - 0.126 * (j % 5)
      b.tube(
        [x * 0.69, y * 0.69, z * 0.71],
        [x, y, z],
        0.018 + 0.016 * (j % 2),
        0.003,
        j % 3 === 0 ? 0xffe591 : k === 0 ? 0xff8332 : 0xffbf62,
        40,
        4,
      )
    }
    const m = b.done(parent)
    m.layers.set(3)
    return m
  })
  const core = flashMesh(parent)
  const marker = cue(false)
  const sight = new T.Vector3()
  let previous = null,
    localX = 0,
    localZ = 0
  const streak = new Build().tube([0, 0, 0], [0, 1, 0], 0.012, 0.056, 0xffb532, 40, 5).done(scene)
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
      const life = s.alternate ? 0.158 : 0.084
      parent.visible = serial > 0 && tick < life
      streak.visible = false
      if (parent.visible) {
        const phase = tick / life
        strike(core, phase, serial)
        core.scale.setScalar((s.alternate ? 1.63 : 1.234) + 0.087 * sin(serial * 12.19))
        for (let j = 0; j < sprays.length; j++) {
          const m = sprays[j],
            u = phase * j * 0.151 + phase
          m.visible = u < 1
          m.rotation.z = serial * 2.17 + j * 1.31 + 0.29 * phase
          m.position.set(0, 0.052 + u * u * 0.13, -0.17 - 0.48 * phase)
          const d = (s.alternate ? 1.26 : 0.87) * (0.69 + 1.24 * u)
          m.scale.set(d, d, d * (1.04 - 0.28 * j))
        }
        h.rider.tip.getWorldPosition(origin)
        const factor = (s.alternate ? 1.49 : 1.09) + 0.16 * sin(serial * 13)
        a.set(origin.x, origin.y, origin.z, (s.alternate ? 3.61 : 2.44) * (1 - phase) ** 2.21 * factor)
        if (!s.alternate && s.aim && tick < 0.043 && (s.lock?.aircraft || serial % 3 !== 1)) {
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
      const duration = 0.141
      marker.visible = !!s.mark && !s.mark.down && !s.mark.car.dead && age < duration
      if (marker.visible) {
        const { car, dx, dz, hp, hub } = s.mark
        const w = cos(car.a),
          q = sin(car.a)
        const x = car.x + dx * w - dz * q,
          z = car.z + dx * q + dz * w
        b.set(x, car.y + (hub ?? car.height * 0.64), z, 1.19 * max(0, 1 - age / 0.075) ** 2)
        // Soften the travel between hits in one burst while keeping the
        // flash and the shower of metal precisely at the contact point.
        const lag = previous === car ? 1 - exp(-dt * 31) : 1
        previous = car
        localX += (dx * 0.63 - localX) * lag
        localZ += ((dz - 1.45) * 0.5 - localZ) * lag
        marker.position.set(
          car.x + localX * w - localZ * q,
          car.y + (hub ? hub + 0.27 : car.height * 0.74),
          car.z + localX * q + localZ * w,
        )
        sight.subVectors(camera.position, marker.position).normalize()
        marker.position.addScaledVector(sight, car.aircraft ? 2.51 : 1.91)
        pulse(marker, age, duration, Math.ceil(hp * 4))
      } else previous = null
    },
  }
}

// The four strikes and their loose tips share one set of bevelled prisms.
// Transform them in a single draw, with a soft outer edge just under a pixel.
const steel = new Build()
for (let i = 0; i < 8; i++) steel.tube([0, 0, 0], [0, 1, 0], 1, 1, 0xffffff, i, 8)
const dies = steel.geo()
const reduced = matchMedia('(prefers-reduced-motion: reduce)')
function cue(gold) {
  const material = new T.ShaderMaterial({
    uniforms: {
      worldDepth: feedbackDepth,
      gold: { value: gold },
      stroke: { value: new T.Vector4() },
      fleck: { value: new T.Vector4() },
      gleam: { value: 0 },
    },
    vertexShader: `
      attribute float kind;
      uniform vec4 stroke,fleck;
      varying vec4 face;
      varying vec3 bevel;
      void main(){
        float i=mod(kind,4.);
        bool chip=kind>3.5;
        float span=chip?fleck.y:stroke.y;
        float r=chip?fleck.x:stroke.x;
        float halfWidth=.5*stroke.z*(chip?.88:1.);
        float opacity=stroke.w*(chip?fleck.z*step(i+.5,fleck.w):1.);
        float along=mix(-1.7,span+1.7,position.y);
        float across=position.x*(halfWidth+1.75)/.92387953;
        float a=.785398163+i*1.570796327;
        vec2 xy=mat2(cos(a),sin(a),-sin(a),cos(a))*vec2(r+along,across);
        face=vec4(across,along,span,opacity);
        bevel=vec3(halfWidth,position.z,chip?1.:0.);
        gl_Position=projectionMatrix*modelViewMatrix*vec4(xy,position.z*halfWidth,1.);
      }`,
    fragmentShader: `
      uniform highp sampler2D worldDepth;
      uniform bool gold;
      uniform float gleam;
      varying vec4 face;
      varying vec3 bevel;
      void main(){
        // Thin raised enamel, narrower toward the centre of the cross.
        float t=clamp(face.y/max(.01,face.z),0.,1.);
        float edge=max(abs(face.x)-bevel.x*mix(.78,1.08,t),max(-face.y,face.y-face.z));
        float feather=clamp(fwidth(edge)*.43,.24,.73);
        float rim=gold?.92:.69;
        float alpha=face.w*(1.-smoothstep(rim-feather,rim+feather,edge));
        if(alpha<.006)discard;
        if(!gold&&gl_FragCoord.z>texelFetch(worldDepth,ivec2(gl_FragCoord.xy),0).r+.00004)discard;
        float inside=1.-smoothstep(-feather,feather,edge);
        vec3 metal=gold?mix(vec3(1.,.88,.32),vec3(1.,.638,.095),t):vec3(1.,.998,.968);
        metal=mix(metal,vec3(1.,1.,.91),gleam*.4+bevel.z*.145);
        metal*=.88+.14*abs(bevel.y);
        gl_FragColor=vec4(mix(vec3(.145,.086,.07),metal,inside),alpha*mix(.84,1.,inside));
      }`,
    transparent: true,
    depthWrite: false,
    depthTest: false,
    side: T.BackSide,
  })
  const m = mesh(dies, feedback, material)
  m.name = gold ? 'Yellow confirmation' : 'White hit'
  m.renderOrder = gold ? 2 : 1
  m.visible = false
  m.frustumCulled = false
  return m
}
const viewPoint = new T.Vector3(),
  cameraAxis = new T.Vector3()
function pulse(m, age, duration, remain = 4, rider = false) {
  const { gold, stroke, fleck, gleam } = m.material.uniforms
  const heavy = gold.value,
    u = clamp(age / duration)
  const motion = reduced.matches ? 0 : 1
  // Gather, stop on the second click, then ease apart and lose the tips.
  const attack = snapTime(heavy, rider)
  const squeeze = clamp(1 - age / attack) ** 2
  const kick = clamp((age - attack) / (heavy ? 0.09 : 0.055))
  const recoil = sin(PI * kick) * (1 - kick)
  const exit = clamp((u - (heavy ? 0.5 : 0.39)) / (heavy ? 0.5 : 0.61))
  const fade = exit * exit * (3 - 2 * exit)
  const gap =
    (heavy ? 3.7 : 2.95) +
    motion * ((heavy ? 3.9 : 2.4) * squeeze + 1.18 * recoil + fade * (heavy ? 3.1 : 1.65))
  const length = (heavy ? 8.35 : 5.75) * (1 + motion * (0.12 * recoil - 0.14 * squeeze - 0.48 * fade))
  const weight = (heavy ? 2.36 : 1.87) * (1 + 0.12 * recoil - 0.15 * fade)
  stroke.value.set(gap, length, weight, (1 - fade) * (heavy ? 1 : 0.965))
  const shed = clamp((u - 0.09) / (heavy ? 0.51 : 0.72))
  fleck.value.set(
    gap + length + (heavy ? 2.36 : 1.95) + motion * shed * (heavy ? 4.6 : 1.65),
    heavy ? 2.3 : 1.32,
    (1 - shed * shed) * (heavy ? 0.95 : 0.81),
    remain,
  )
  gleam.value = heavy ? clamp(1 - Math.abs(age - attack) / 0.06) : 0
  m.quaternion.copy(camera.quaternion)
  if (heavy) m.rotateZ(motion * (-0.113 * squeeze + 0.036 * recoil))
  // Measure in the camera plane so cues at the sides keep their weight
  // when the camera pulls back or the GPU trims its render resolution.
  const depth = viewPoint
    .copy(camera.position)
    .sub(m.position)
    .dot(cameraAxis.set(0, 0, 1).applyQuaternion(camera.quaternion))
  if (depth <= camera.near) {
    m.visible = false
    return
  }
  const units = (2 * depth * Math.tan((camera.fov * PI) / 360)) / clamp(innerHeight, 585, 1050)
  m.scale.setScalar(units * (rider ? 0.86 : 1))
}

function confirmations() {
  const cues = Array.from({ length: 4 }, () => ({ pivot: cue(true) }))
  let cursor = 0
  return {
    reset() {
      cursor = 0
      for (const q of cues) {
        q.pivot.visible = false
        q.car = null
      }
    },
    add(car, rider) {
      // A wreck upgrades a recent crew hit on the same truck in place.
      const q = cues.find((c) => c.pivot.visible && c.car === car) || cues[cursor++ % cues.length]
      q.car = car
      q.rider = rider
      q.pivot.visible = true
      q.age = -1
    },
    draw(dt) {
      for (const q of cues) {
        const { pivot, car, rider } = q
        if (!pivot.visible) continue
        q.age = q.age < 0 ? 0 : q.age + dt
        const duration = rider ? 0.266 : 0.338
        const u = q.age / duration
        if (u >= 1) {
          pivot.visible = false
          q.car = null
          continue
        }
        const x = rider ? car.seat[0] : 0,
          y = rider ? car.seat[1] : min(car.height * 0.68, 2.76),
          z = rider ? car.seat[2] : 0
        const rise = 0.38 + (reduced.matches ? 0 : 0.39 * u * (2 - u))
        pivot.position.set(
          car.x + x * cos(car.a) - z * sin(car.a),
          car.y + y + rise,
          car.z + x * sin(car.a) + z * cos(car.a),
        )
        pulse(pivot, q.age, duration, 4, rider)
      }
    },
  }
}

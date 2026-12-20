import { Build, T, mesh, group, sin, cos, TAU, clamp, PI } from './core.js'
import { torchMesh, expose } from './cels.js'
import { coal, steel, salt, brass, chrome, signs } from './hardware.js'

// A slung player at the front of the sound truck. All dimensions here
// are relative to the belt buckle, except for the two fixed outriggers.
const coat = 0xe5360e,
  boot = 0x281e24,
  hide = 0x9d583a,
  ivory = 0xffedb6
const rig = new Build(),
  chest = new Build(),
  face = new Build(),
  instrument = new Build()
const link = new Build(),
  leg = new Build(),
  upper = new Build(),
  lower = new Build(),
  fist = new Build()
const chainTop = 8.19
const support = new Build()
for (const s of signs) {
  support.tube([s * 1.87, 5.85, -1.56], [0, 8.17, 0], 0.054, 0.064, salt, 8, 6)
  support.tube([s * 1.48, 3.36, 1.84], [0, 8.17, 0], 0.078, 0.055, steel, 8, 6)
}
support.tube([0, 5.9, 0], [0, 8.23, 0], 0.113, 0.119, steel, 3, 8)
support.tube([0, 7.99, 0], [0, 8.29, 0], 0.24, 0.2, brass, 8, 9)
const hub = support.geo()

for (const s of signs) {
  const top = [1.57 * s, chainTop, -2.95]
  rig.tube([0, 8.24, 0], top, 0.064, 0.057, steel, 3, 6)
  rig.tube([0, 8.33, -2.94], top, 0.063, 0.05, salt, 8, 6)
  rig.tube([s * 1.57, 8.04, -2.95], top, 0.101, 0.08, brass, 8, 7)
  rig.tube([s * 1.57, 7.98, -2.95], [s * 1.78, 8.32, -2.95], 0.069, 0.005, chrome, 8, 6)
  // Crossed leather shoulder belts and riveted pads.
  chest.tube([s * 0.195, 0.571, -0.117], [-s * 0.119, 0.069, -0.15], 0.037, 0.042, coal, 0, 6)
  chest.tube([s * 0.216, 0.587, 0.065], [-s * 0.137, 0.089, 0.114], 0.038, 0.043, boot, 0, 6)
  chest.tube([s * 0.19, 0.523, 0], [s * 0.34, 0.55, -0.018], 0.147, 0.111, coat, 0, 7)
  chest.tube([s * 0.222, 0.641, 0], [s * 0.299, 0.654, 0], 0.081, 0.063, steel, 8, 7)
  chest.tube([s * 0.214, 0.6, -0.052], [s * 0.302, 0.677, -0.048], 0.036, 0.031, brass, 8, 6)
  face.tube([s * 0.067, 0.18, -0.122], [s * 0.067, 0.187, -0.175], 0.066, 0.058, boot, 0, 8)
  face.tube([s * 0.067, 0.187, -0.173], [s * 0.067, 0.189, -0.19], 0.048, 0.041, 0x88eeef, 36, 8)
}
rig.tube([0, 8.33, -2.94], [0, 8.32, 0], 0.085, 0.089, steel, 3, 6)
chest.tube([0, -0.075, 0], [0, 0.095, 0], 0.169, 0.175, boot, 0, 7)
chest.tube([0, 0.053, 0], [0, 0.536, 0], 0.163, 0.305, coat, 0, 8, 0.63)
chest.tube([0, 0.517, 0], [0, 0.666, -0.053], 0.273, 0.097, coat, 0, 8, 0.66)
chest.tube([0, 0.569, -0.039], [0, 0.738, -0.062], 0.122, 0.083, hide, 0, 6)
chest.tube([0, 0.043, 0], [0, 0.12, 0], 0.196, 0.193, coal, 0, 8, 0.88)
chest.box(0, 0.083, -0.16, 0.14, 0.089, 0.036, brass, 8)
face.tube([0, 0.005, -0.025], [0, 0.151, 0], 0.084, 0.16, hide, 0, 8)
face.tube([0, 0.145, 0], [0, 0.292, 0.039], 0.157, 0.128, 0x29191b, 0, 8)
face.tube([0, 0.007, -0.013], [0, 0.126, -0.036], 0.105, 0.14, 0xc52911, 0, 7)
face.tube([0, 0.198, 0.019], [0, 0.246, 0.027], 0.166, 0.157, 0xf79729, 0, 9)
for (let j = 0; j < 6; j++) {
  const z = j * 0.054 - 0.092
  face.tube(
    [0, 0.25, z],
    [0.035 * sin(j * 2), 0.399 + 0.1 * cos(j * 0.53), z + 0.16],
    0.079,
    0.015,
    0x1b1520,
    0,
    5,
  )
}
leg.tube([0, 0.009, 0], [0.226, -0.4, -0.19], 0.139, 0.092, boot, 0, 7)
leg.tube([0.226, -0.379, -0.185], [0.294, -0.817, 0.002], 0.084, 0.115, 0x53372c, 3, 7)
leg.tube([0.208, -0.339, -0.226], [0.23, -0.469, -0.212], 0.099, 0.088, steel, 8, 6)
leg.tube([0.269, -0.619, -0.084], [0.289, -0.746, -0.026], 0.124, 0.122, boot, 0, 6)
leg.box(0.3, -0.838, -0.057, 0.205, 0.134, 0.341, coal)
leg.box(0.3, -0.866, -0.186, 0.21, 0.075, 0.135, salt, 8)
// Tapered wrist cuffs and a leather fingerless glove.
upper.tube([0, 0, 0], [0, 0.78, 0], 0.124, 0.105, coat, 0, 7)
upper.tube([0, 0.7, 0], [0, 1, 0], 0.106, 0.084, hide, 0, 6)
lower.tube([0, 0, 0], [0, 0.64, 0], 0.092, 0.076, hide, 0, 6)
lower.tube([0, 0.44, 0], [0, 1, 0], 0.091, 0.067, boot, 0, 7)
lower.tube([0, 0.68, 0], [0, 0.78, 0], 0.094, 0.091, salt, 8, 6)
fist.tube([0, -0.064, 0], [0, 0.066, 0], 0.085, 0.078, hide, 0, 7)
fist.box(0, 0.02, -0.054, 0.119, 0.096, 0.048, coal)
// Solid offset-V body with a cutaway and a bevel around its edge.
const contour = [
  [-0.235, 0.106],
  [-0.424, 0.259],
  [-0.051, 0.212],
  [0.536, 0.341],
  [0.283, 0.012],
  [0.619, -0.411],
  [-0.009, -0.211],
  [-0.292, -0.208],
  [-0.188, -0.089],
]
for (let i = 0; i < contour.length; i++) {
  const [x, y] = contour[i],
    [a, b] = contour[(i + 1) % contour.length]
  instrument.tri([0.052, 0, -0.076], [x, y, -0.076], [a, b, -0.076], ivory)
  instrument.tri([0.052, 0, 0.072], [a, b, 0.072], [x, y, 0.072], 0x9e3320)
  instrument.q([x, y, -0.076], [x, y, 0.072], [a, b, 0.072], [a, b, -0.076], i % 2 ? brass : steel, 8)
}
instrument.box(-0.69, 0, 0, 1.22, 0.129, 0.104, ivory)
instrument.box(-0.624, 0, -0.079, 1.196, 0.097, 0.027, coal)
instrument.box(0.1, 0, -0.089, 0.341, 0.185, 0.023, 0xa3260e)
instrument.tube([-1.17, 0, -0.016], [-1.51, 0.086, -0.017], 0.106, 0.048, ivory, 0, 6)
for (let k = 0; k < 4; k++)
  instrument.box(-1.21 - k * 0.073, 0.115 + k * 0.014, -0.01, 0.04, 0.106, 0.036, chrome, 8)
for (let k = 0; k < 13; k++)
  instrument.box(-0.219 - k * 0.047 - k * k * 0.002, 0, -0.095, 0.017, 0.108, 0.008, salt, 8)
for (let k = 0; k < 2; k++) instrument.box(0.018 + k * 0.169, 0, -0.11, 0.06, 0.158, 0.018, coal)
for (let k = -1; k <= 1; k++) instrument.box(-0.509, 0.029 * k, -0.122, 1.492, 0.007, 0.007, 0xffebc4)
// Alternating interlocked steel links along a local Y axis.
for (let j = 0; j < 12; j++) {
  const t = j / 12,
    w = j % 2 ? 0.026 : 0.053,
    d = j % 2 ? 0.053 : -0.026
  const path = [
    [0, t - 0.008, 0],
    [w, t + 0.017, d],
    [w, t + 0.069, d],
    [0, t + 0.09, 0],
    [-w, t + 0.069, -d],
    [-w, t + 0.017, -d],
  ]
  for (let i = 0; i < 6; i++)
    link.tube(path[i], path[(i + 1) % 6], 0.026, 0.026, i < 3 ? steel : chrome, 8, 4)
}
// Painted stage pieces catch the warm light under the swivel at night.
for (const part of [chest, upper, face, lower, leg, instrument, link]) {
  for (let i = 6; i < part.a.length; i += 9) if (part.a[i] === 0 || part.a[i] === 8) part.a[i] = 43
}
const geo = [rig, chest, face, leg, instrument, upper, lower, fist, link].map((m) => m.geo())
const Y = new T.Vector3(0, 1, 0),
  axis = new T.Vector3()
function span(m, a, b) {
  axis.subVectors(b, a)
  m.position.copy(a)
  m.scale.y = axis.length()
  m.quaternion.setFromUnitVectors(Y, axis.normalize())
}
export function solo(shell) {
  mesh(hub, shell)
  const parent = group(shell)
  parent.name = 'Stage swivel'
  const V = T.Vector3
  mesh(geo[0], parent)
  const belt = group(parent),
    torso = mesh(geo[1], belt),
    head = mesh(geo[2], torso),
    axe = mesh(geo[4], torso)
  belt.name = 'Suspended guitarist'
  axe.name = 'Ivory electric'
  const fire = torchMesh(axe)
  fire.name = 'Guitar flame'
  fire.position.set(-1.5, 0.086, -0.017)
  fire.visible = false
  head.position.set(0, 0.656, -0.086)
  belt.scale.setScalar(1.29)
  const sides = signs.map((s) => {
    const leg = mesh(geo[3], belt)
    leg.scale.x = s
    leg.position.x = s * 0.099
    const cable = mesh(geo[8], parent)
    cable.name = 'Shoulder chain'
    return {
      s,
      leg,
      cable,
      high: new V(s * 1.57, chainTop, -2.95),
      shoulder: new V(s * 0.259, 0.54, -0.039),
      a: mesh(geo[5], torso),
      b: mesh(geo[6], torso),
      hand: mesh(geo[7], torso),
    }
  })
  const elbow = new V(),
    strap = new V()
  return (t, dead, intro, player) => {
    // Swing around the cabinets during the first two clear seconds.
    const u = intro ? 0 : player ? clamp((t - 0.08) / 1.79) : 1
    const arc = u * u * (3 - 2 * u)
    const swingOut = sin(arc * PI)
    parent.rotation.y = PI * arc + 0.049 * sin(arc * 2 * PI)

    const beat = (t * 160) / 60,
      phase = TAU * beat,
      swing = sin(phase * 0.25)
    const drop = dead ? clamp((3.6 - dead) * 3) : 0,
      drive = 1 - drop
    const hit = Math.max(0, cos(phase)) ** 4 * drive
    belt.position.set(
      0.24 * swing,
      6.08 - 0.39 * arc + 0.091 * cos(phase * 0.5) + 0.054 * hit,
      -3.181 - 0.28 * swingOut + 0.127 * sin(phase * 0.25 - 0.59),
    )
    belt.rotation.set(
      0.092 * sin(phase * 0.5),
      -0.147 * swing - 0.18 * swingOut,
      0.136 * sin(phase * 0.25 - 0.22) + 0.32 * sin(arc * TAU),
    )
    torso.rotation.z = -0.083 * swing + 0.07 * sin(phase * 0.5)
    torso.rotation.x = -0.48 * drop
    head.rotation.set(
      -0.19 - 0.411 * hit + 0.091 * sin(phase + 0.53),
      0.281 * sin(phase * 0.25 - 0.67),
      0.17 * sin(phase * 0.5),
    )
    axe.rotation.set(-0.096, 0.091 * swing, -0.53 - 0.176 * cos(phase * 0.5) - 0.09 * hit + 0.73 * drop)
    // A short lick alternating with a long accent every two bars.
    const bar = (beat + (intro ? 6.55 : 2.55)) % 16
    const age = bar % 8
    const length = bar < 8 ? 1.58 : 1.02
    const lick = dead ? 0 : clamp(age * 6) * clamp((length - age) * 1.65)
    // Start hoisting the neck before ignition, then settle after the flare.
    const lift = (age + 0.49) % 8
    if (!dead)
      axe.rotation.z -= 0.54 * Math.sin(0.5 * PI * clamp(lift / 0.66)) * clamp((length + 1.05 - lift) / 0.84)
    // A kick away from the cabinets and a head toss on the long accents.
    const kick = lick * clamp(1 - age / length)
    head.rotation.x += 0.58 * kick
    torso.rotation.x -= 0.19 * kick
    belt.position.y += 0.137 * kick
    fire.visible = lick > 0
    if (fire.visible) {
      expose(fire, t, 5)
      const reach = (bar < 8 ? 0.82 : 0.59) * lick * (1 + 0.09 * sin(phase * 2))
      fire.rotation.set(0, 1.43 + 0.12 * swing, -0.13 + 0.15 * age, 'ZYX')
      fire.scale.setScalar(0.58 * Math.sqrt(lick))
      fire.scale.z = reach
    }
    axe.position.set(0.21, 0.097 + 0.029 * hit, -0.33)
    for (const { s, leg, cable, high, shoulder, a, b, hand } of sides) {
      leg.rotation.set(
        0.151 * s * cos(phase * 0.5) + 0.09 * swing + (s > 0 ? 0.45 : -0.23) * kick,
        0.186 * s,
        0.088 * s * (1 + sin(phase * 0.5)),
      )
      strap
        .set(s * 0.26, 0.659, 0)
        .applyQuaternion(torso.quaternion)
        .multiplyScalar(1.29)
        .applyQuaternion(belt.quaternion)
        .add(belt.position)
      span(cable, strap, high)
      // The wrist on the neck travels with the chord. Derive both elbows
      // from the new wrist positions so the hands never leave the guitar.
      const pick = s > 0
      if (pick) hand.position.set(0.082 + 0.048 * cos(phase * 2), 0.123 * sin(phase * 2) * drive, -0.16)
      else hand.position.set(-0.754 - 0.125 * sin(phase * 0.25) - 0.062 * cos(phase * 0.5), -0.01, -0.091)
      hand.position.applyQuaternion(axe.quaternion).add(axe.position)
      elbow.lerpVectors(shoulder, hand.position, 0.5)
      elbow.x += s * (pick ? 0.188 : 0.083)
      elbow.y -= pick ? 0.01 : 0.232
      elbow.z += pick ? 0.025 : 0.066
      span(a, shoulder, elbow)
      span(b, elbow, hand.position)
    }
  }
}

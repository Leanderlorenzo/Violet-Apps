// The hot side of the front carries a column of ash, inside-out flame
// and scraps. The axis moves across the ground independently of the chase.
import { T, scene, camera, uni, throughDust, clamp, rng, cos, sin, hypot } from './core.js'
import { pigment } from './pigment.js'
import { level } from './sand.js'
import { thunder } from './audio.js'
const smooth = (x) => clamp(x) ** 2 * (3 - 2 * clamp(x))
const material = new T.ShaderMaterial({
  uniforms: uni,
  vertexShader: `
 varying vec3 cell,paint,world,normalEye;
 void main(){
    vec4 point=instanceMatrix*vec4(position,1.);
    cell=position;
    paint=instanceColor;
    world=point.xyz;
    normalEye=normalize(mat3(instanceMatrix)*normal);
    gl_Position=projectionMatrix*viewMatrix*point;
 }`,
  fragmentShader: `
 ${pigment}
 uniform float time,gale,twilight;
 uniform vec3 centre;
 varying vec3 cell,paint,world,normalEye;
 void main(){
  float tick=floor(time*16.)*.0625;
  vec3 p=cell*2.9+vec3(paint.y,tick*-2.1,paint.y*.69);
  float roll=wash(p);
  float dry=dab(p*5.9+.73*roll);
  float edge=abs(dot(normalize(cameraPosition-world),normalize(normalEye)));
  if(edge+.34*roll+.15*dry<.12)discard;
  float t=paint.x+.45*roll+.121*dry-.25*(1.-edge);
  vec3 soot=mix(vec3(.116,.048,.058),vec3(.483,.141,.037),smoothstep(-.37,.17,t));
  soot+=vec3(.15,.069,.022)*smoothstep(.0,.45,normalEye.y+roll);
  vec3 color=mix(soot,flame(t,dry),smoothstep(-.045,.125,t));
  if(paint.z>.5)color=paint.z>1.5?vec3(.101,.061,.062):vec3(1.,.82,.41);
  // The head of the funnel is buried in the same moving dust front.
  float farBank=smoothstep(27.,155.,length(world.xz-centre.xz));
  vec3 bank=mix(vec3(.74,.5,.32),vec3(.56,.185,.074),gale);
  bank=mix(bank,vec3(.09,.13,.18),twilight*(1.-gale));
  color=mix(color,bank+.09*roll,farBank*.74);
  gl_FragColor=vec4(color,.854);
 }`,
})
export function vortex() {
  const cells = new T.InstancedMesh(new T.IcosahedronGeometry(1, 1), material, 306)
  cells.frustumCulled = false
  cells.layers.set(3)
  cells.name = 'Fire whirl'
  cells.visible = false
  cells.instanceMatrix.setUsage(T.DynamicDrawUsage)
  scene.add(cells)
  const reveal = throughDust(cells, -6, 'y')
  const o = new T.Object3D(),
    tint = new T.Color(),
    rand = rng(534)
  const seeds = Array.from({ length: 306 }, () => [rand(), rand(), rand(), rand()])
  let spot, next
  function reset() {
    spot = null
    next = 9.4
    reveal(0)
    uni.thermal.value.w = 0
  }
  function step(dt, t, h, heading, cars, combat, stats) {
    if (t >= next) {
      const side = stats.whirls % 2 ? 1 : -1
      const lead = 106
      spot = {
        x: h.x + lead * sin(heading) + side * cos(heading) * 10,
        z: h.z - lead * cos(heading) + side * sin(heading) * 10,
        angle: heading,
        start: t,
        side,
        touched: new Set(),
      }
      stats.whirls++
      next += stats.whirls % 2 ? 69.9 : 34.1
    }
    if (!spot) return
    const q = spot,
      u = t - q.start
    if (u > 15.4) {
      spot = null
      return
    }
    // Travel with the storm across the driver's path rather than materialising on it.
    const sn = sin(q.angle),
      cs = cos(q.angle)
    q.x += (sn * 8.25 - q.side * cs * 2.55) * dt
    q.z += (-cs * 8.25 - q.side * sn * 2.55) * dt
    const r = hypot(q.x - h.x, q.z - h.z)
    q.strength = smooth(u / 5.3) * (1 - smooth((u - 10.8) / 4.6))
    q.cover = smooth(u / 3.7) * (1 - smooth((u - 11.25) / 4.15)) * (1 - smooth((r - 72) / 122))
    if (r < 46 && !q.heard) {
      thunder(q.side * 0.73, 0.63)
      q.heard = true
    }
    if (r > 65 || q.strength < 0.62) return
    for (const c of [h, ...cars]) {
      const key = c === h ? h : c.rank
      if (q.touched.has(key) || c.whirled || c.pin) continue
      const x = q.x - c.x,
        z = q.z - c.z,
        d = hypot(x, z)
      const player = c === h
      const radius = player ? 14 : 23
      if (d >= radius) continue
      const gust = smooth(1 - d / radius) * q.strength
      const wind = (dt * gust * (player ? 14 : 47 / Math.sqrt(c.mass))) / Math.max(0.6, d)
      c.dx += wind * (x * 0.86 - z * 0.51 * q.side)
      c.dz += wind * (z * 0.86 + x * 0.51 * q.side)
      if (!player && !c.dead) c.impactRoll += q.side * gust * dt * 0.94
      if (player) {
        if (d < 6.3 + c.W * 0.48 && !c.flight && !c.pin) {
          q.touched.add(key)
          const scale = clamp(1.17 / Math.sqrt(c.mass), 0.67, 1.14)
          c.flight = { age: 0, side: q.side, scale, rise: 12.6 * scale }
          c.dx += cs * q.side * 7.4 * scale
          c.dz += sn * q.side * 7.4 * scale
          combat.hazard(c, h, q.side, 0.061, true)
          stats.playerToss++
          stats.scorched++
        }
      } else if (c.rear) {
        if (d < 6.4) {
          q.touched.add(key)
          combat.hazard(c, h, q.side, 0.058, true)
          stats.scorched++
        }
      } else if (d < 8.6 + Math.min(2, c.W) && (!c.dead || c.dead > 1.1)) {
        // Only actual cars crossing the wind field can be caught.
        q.touched.add(key)
        combat.loft(c, q, x, z)
        stats.scorched++
        stats.thrown++
      }
    }
  }
  function draw(t) {
    uni.thermal.value.w = 0
    if (!spot || spot.cover <= 0.001) {
      reveal(0)
      return
    }
    const { x, z, strength: w } = spot,
      base = level(x, z)
    uni.thermal.value.set(x, base, z, w * spot.cover * smooth((w - 0.4) / 0.6))
    const tick = Math.floor(t * 24) / 24
    let count = 0
    for (let i = 0; i < seeds.length; i++) {
      const [a, b, c, d] = seeds[i]
      const ember = i > 204,
        heel = i < 33
      const u = heel ? 0.012 * b : (a + t * (ember ? 0.25 + b * 0.17 : 0.116 + 0.05 * b)) % 1
      const rise = u * 39
      const axisX = 3 * u + sin(7 * u + tick * 1.51) * u * 3
      const axisZ = cos(6 * u + tick * 1.24) * u * 3
      const width = 1.02 + 10.71 * u * u + 2.21 * Math.exp(-15 * u)
      const r = width * (heel ? 1.1 + b * 0.45 : ember ? 1.34 + d * 1.48 : 0.68 + b * 0.49)
      const spin = (i % 3) * 2.094 + u * 9.57 + tick * 2.93 + (c - 0.5) * (ember ? 5.1 : 1.54)
      const live = heel ? 1 : smooth(u * 24) * (1 - smooth((u - 0.84) / 0.16))
      // Condense down from the cloud deck, then break the contact at the foot first.
      const column = smooth((w + 0.65 * u - 0.52) / 0.48)
      const size =
        column *
        live *
        (ember ? 0.03 + 0.107 * d : heel ? 0.78 + 0.6 * c : (0.89 + 0.43 * width) * (0.54 + 0.66 * d))
      if (size < 0.012) continue
      o.position.set(
        x + axisX + (0.5 + 0.5 * column) * r * cos(spin),
        base - 0.27 + rise + Number(heel) * b,
        z + axisZ + (0.5 + 0.5 * column) * r * sin(spin),
      )
      o.scale.set(size * (ember ? 4 : 1.28), size * (heel ? 0.72 : ember ? 0.52 : 1.65), size)
      o.rotation.set(0.25, -spin + 1.57, ember ? 0.38 : -0.56, 'YXZ')
      o.updateMatrix()
      cells.setMatrixAt(count, o.matrix)
      const heat = heel ? 0.12 + 0.39 * d : (i % 3 === 0 ? 0.87 : 0.42) - 0.78 * u + 0.25 * (b - 0.5)
      cells.setColorAt(count++, tint.setRGB(heat, 182 * b, ember ? (b > 0.75 ? 2 : 1) : 0))
    }
    cells.count = count
    const toEye = uni.centre.value
    const ax = camera.position.x - toEye.x,
      az = camera.position.z - toEye.z
    const span = Math.max(0.01, hypot(ax, az))
    const behind = ((x - toEye.x) * ax + (z - toEye.z) * az) / span
    const cross = Math.abs((x - toEye.x) * az - (z - toEye.z) * ax) / span
    // Thin the curtain if the moving funnel is between the camera and truck.
    reveal(spot.cover * (1 - 0.86 * smooth((behind + 3) / 12) * (1 - smooth((cross - 3) / 10))))
    cells.instanceMatrix.needsUpdate = true
    if (cells.instanceColor) cells.instanceColor.needsUpdate = true
  }
  return {
    draw,
    reset,
    step,
    get spot() {
      return spot
    },
  }
}

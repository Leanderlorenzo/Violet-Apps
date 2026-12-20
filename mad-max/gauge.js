// Single lit relief, projected through the same contour pass as the trucks.
// Each side reads from the skull outwards, so losing health leaves a
// symmetrical silhouette even when only the last few teeth are lit.
import { T, Build, clamp, cos, sin, max, exp, mesh } from './core.js'

function emblem() {
  const b = new Build()
  const ivory = 0xffffff,
    shadow = 0x19191e,
    half = 0xe0e0e1
  for (const sign of [-1, 1]) {
    const pt = (x, y, z) => [112 + sign * x, y, z]
    // Sweep the plates back like a pair of raked exhaust banks.
    for (let i = 0; i < 8; i++) {
      const offset = 15.9 + i * 11.52
      const depth = 5.95 - 0.029 * (offset - 16)
      const a = pt(offset - 1.1, -depth, 1)
      const d = pt(offset + 3.92, 6, 1.5)
      const c = pt(offset + 13.35, 6, 1.5)
      const e = pt(offset + 8.36, -depth + 0.25, 1)
      const f = pt(offset + 8.36, -depth - 1.34, 0)
      const g = pt(offset - 1.1, -depth - 1.59, 0)
      b.q(a, e, c, d, ivory, 1)
      b.q(g, f, e, a, shadow)
      b.q(e, f, pt(offset + 14.1, 5, 0), c, shadow)
    }

    // Facets of the cranium, zygomatic arch, brow and jaw.
    const mid = pt(0, 4.7, 4.5),
      top = pt(0, 14.2, 2.6),
      temple = pt(12.1, 6, 2.1),
      brow = pt(9.6, 4.15, 5),
      inner = pt(1.3, 1.15, 5.6)
    b.q(top, pt(6.9, 13.2, 2.8), pt(10.9, 9.6, 2.7), mid, ivory, 2)
    b.q(mid, pt(10.9, 9.6, 2.7), temple, brow, ivory, 2)
    b.tri(mid, brow, inner, ivory, 2)
    b.tri(mid, inner, pt(0, -1.6, 5), ivory, 2)
    const rim = pt(11.05, 0, 2.2),
      jaw = pt(10.2, -5.4, 2.64),
      tooth = pt(6.1, -7.3, 3.2)
    const outer = pt(8.72, -1.25, 4.3),
      floor = pt(4.35, -3.55, 4.13),
      socket = pt(2.21, -2.31, 4.5)
    b.q(inner, brow, outer, pt(5.65, 0, 2.4), shadow, 3)
    b.tri(inner, pt(5.65, 0, 2.4), socket, shadow, 3)
    b.q(socket, pt(5.65, 0, 2.4), outer, floor, shadow, 3)
    b.q(brow, temple, rim, outer, half, 2)
    b.q(outer, rim, jaw, floor, ivory, 2)
    b.tri(floor, jaw, tooth, half, 2)
    const nose = pt(0, -1.6, 5),
      notch = pt(2.04, -6.7, 5.5)
    b.q(nose, inner, socket, notch, ivory, 2)
    b.q(notch, socket, floor, tooth, ivory, 2)
    b.tri(nose, notch, pt(0, -6.1, 5), shadow, 3)
    b.q(pt(0, -6.1, 5), notch, tooth, pt(0, -8.6, 4.6), ivory, 2)
    b.q(pt(0.65, -7, 4.5), pt(3.09, -7.2, 4.3), pt(2.92, -13.6, 3.8), pt(0.7, -14.1, 4), ivory, 4)
    b.q(pt(4.14, -7, 3.9), tooth, pt(6, -11.4, 3), pt(4.08, -12.6, 3.2), ivory, 4)
  }
  return b.geo()
}
const vertexShader = `
attribute vec3 tint;
attribute float kind;
uniform vec4 recoil;
varying vec3 bone;
varying vec2 pos;
varying float part;
void main(){
  pos=position.xy;
  part=kind;
  bone=tint;
  vec3 p=position;
  if(kind>1.5){
    // The socket faces, nose and teeth share the brow's pivot. The ends
    // of the teeth trail the first knock while the vanes remain still.
    vec2 local=p.xy-vec2(112.,1.8);
    if(kind>3.5) local.y-=recoil.w*smoothstep(7.,12.,-p.y);
    float c=cos(recoil.z),s=sin(recoil.z);
    local*=1.+.042*max(0.,-recoil.y);
    p.xy=vec2(112.,1.8)+recoil.xy+mat2(c,s,-s,c)*local;
  }
  gl_Position=projectionMatrix*modelViewMatrix*vec4(p,1.0);
}`
const fragmentShader = `
uniform float life, trail, blow, repair, alarm;
varying vec3 bone;
varying vec2 pos;
varying float part;
void main(){
  float along = abs(pos.x-112.)-.43*pos.y;
  float x=clamp((along-17.24)/90.2,0.,1.);
  vec3 col=bone;
  if(part>.5 && part<1.5){
    float live=1.-smoothstep(life-.005,life+.005,x);
    float fall=(1.-smoothstep(trail-.005,trail+.005,x))*.39;
    float pulse=1.-alarm*.33;
    vec3 steel=mix(vec3(.19,.19,.21),vec3(.29,.29,.31),step(4.5,pos.y));
    col=mix(steel,vec3(1.),max(fall,live*pulse));
    col+=vec3(.4)*repair*exp(-abs(life-x)*15.);
  } else if(part>1.5){
    col*=1.-.115*blow;
  }
  gl_FragColor=vec4(col,.31);
}`
export function gauge(node) {
  const group = new T.Scene()
  const lens = new T.OrthographicCamera(-1, 1, 1, -1, 0.1, 1000)
  lens.position.z = 34
  const kick = new T.Vector4(0, 0, 0, 0)
  const uniforms = { recoil: { value: kick } }
  for (const name of ['life', 'trail', 'blow', 'alarm', 'repair']) uniforms[name] = { value: 0 }
  const dial = mesh(
    emblem(),
    group,
    new T.ShaderMaterial({ uniforms, vertexShader, fragmentShader, side: T.DoubleSide }),
  )
  const quiet = matchMedia('(prefers-reduced-motion: reduce)')
  let dirty = true,
    last = 0,
    hold = 0,
    percent = 100
  const resize = () => {
    dirty = true
  }
  window.addEventListener('resize', resize)
  new ResizeObserver(resize).observe(node)
  return {
    reset() {
      node.hidden = true
      node.setAttribute('aria-valuenow', '100')
      uniforms.life.value = uniforms.trail.value = 1
      kick.set(0, 0, 0, 0)
      percent = 100
      last = hold = 0
      dirty = true
    },
    update(h, time, damage, heal) {
      if (node.hidden) node.hidden = false
      const dt = max(time - last, 0)
      const u = uniforms
      if (u.life.value - h > 0.002) hold = time + 0.18
      last = time
      u.life.value = h
      if (quiet.matches || h > u.trail.value) u.trail.value = h
      else if (time > hold) u.trail.value = h + (u.trail.value - h) * exp(-dt * 9)
      const age = max(0, time - damage.time)
      if (!quiet.matches && age < 0.42 && damage.loss > 0) {
        const strength = 0.34 + 0.66 * clamp(damage.loss / 0.072)
        const travel = strength * exp(-10.5 * age) * sin(28 * age) * 1.67
        const lag = max(0, age - 0.023)
        const jaw = strength * exp(-13 * lag) * sin(35 * lag) * 1.54
        kick.set(-damage.side * travel * 1.56, -1.19 * travel, 0.159 * damage.side * travel, jaw)
        u.blow.value = strength * exp(-age * 16)
      } else {
        kick.set(0, 0, 0, 0)
        u.blow.value = 0
      }
      u.repair.value = exp(-max(0, time - heal) * 3)
      u.alarm.value = clamp((0.34 - h) * 8) * (quiet.matches ? 0.86 : 0.71 + 0.27 * cos(8 * time))
      const next = Math.ceil(h * 100)
      if (next !== percent) {
        percent = next
        node.setAttribute('aria-valuenow', String(next))
      }
    },
    render(renderer) {
      if (dirty) {
        const r = node.getBoundingClientRect()
        const c = renderer.domElement.getBoundingClientRect()
        if (!r.width || !c.height) return
        const scale = 224 / r.width
        lens.left = (c.left - r.left) * scale
        lens.right = lens.left + c.width * scale
        lens.top = (r.top - c.top + r.height / 2) * scale
        lens.bottom = lens.top - c.height * scale
        lens.updateProjectionMatrix()
        dirty = false
      }
      renderer.render(group, lens)
    },
  }
}

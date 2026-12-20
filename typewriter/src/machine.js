import * as T from 'three'
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js'
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js'
import { clamp } from './common.js'
// One unit is one pixel in the original 1440-wide keyboard. +Z points out of the case.
export const rows = [
  ...'QWERTYUIOPASDFGHJKL',
  'Shift',
  ...'ZXCVBNM',
  'Backspace',
  '123',
  'Smile',
  ' ',
  'Enter',
]
export const numerals = [
  ...'1234567890-/:;()$&@',
  '#+=',
  ...".,?!'”“",
  'Backspace',
  'ABC',
  'Smile',
  ' ',
  'Enter',
]
export const symbols = [
  ...'[]{}#%^*+=',
  ...'_\\|~<>€£¥',
  '123',
  ...'…«»‘’—•',
  'Backspace',
  'ABC',
  'Smile',
  ' ',
  'Enter',
]
export const faces = [
  ...'☺☻♥♡★☆☀☂☁☾✿❀✦☃♪♫☕♣♠',
  'Shift',
  ...'←↑→↓✉✓✕',
  'Backspace',
  'ABC',
  'Smile',
  ' ',
  'Enter',
]
export const places = rows.map((k, i) => {
  const r = i < 10 ? 0 : i < 19 ? 1 : i < 28 ? 2 : 3
  let x =
    r == 0
      ? 81 + i * 141
      : r == 1
        ? 150 + (i - 10) * 141
        : r == 2
          ? i == 19
            ? 110
            : i == 27
              ? 1321
              : 290 + (i - 20) * 141
          : [110, 290, 718, 1244][i - 28]
  return {
    k,
    x,
    y: 326 + r * 174,
    w: [19, 27, 28].includes(i) ? 190 : i == 30 ? 684 : i == 31 ? 338 : 130,
    r,
  }
})
// Share the resting position in screen space. The moving metal is never a
// moving touch target. Divide the gaps at the midpoint of adjacent rims.
export const zones = places.map(({ x, y, w, r }, i) => {
  const prev = places[i - 1],
    next = places[i + 1]
  const left = prev?.r === r ? (prev.x + prev.w / 2 + x - w / 2) / 2 : 0
  const right = next?.r === r ? (next.x - next.w / 2 + x + w / 2) / 2 : 1440
  const top = prevRow(r - 1) ?? y - 110
  const bottom = prevRow(r) ?? y + 138
  function prevRow(index) {
    if (index < 0 || index >= 3) return
    const upper = places.find((p) => p.r === index),
      lower = places.find((p) => p.r === index + 1)
    return (upper.y + lower.y) / 2 + 7
  }
  return { left, top, right, bottom }
})
const slope = 0.37
const font = 'Georgia, "Times New Roman",serif'
const commonVS = `
varying vec3 vN,vP;
varying vec2 vUv;
void main(){
  vUv=uv;
  vec4 p=modelMatrix*vec4(position,1.);
  vP=p.xyz;vN=normalize(normalMatrix*normal);
  // Three-quarter view. Compensation at the tops of the keys preserves hit testing.
  p.y+=${slope}*p.z;
  gl_Position=projectionMatrix*viewMatrix*p;
}`
const lighting = `
varying vec3 vN,vP;
varying vec2 vUv;
uniform float kind;

uniform vec3 tint;
uniform vec3 keys[32];
float cap(vec2 p,float w) {p.x-=clamp(p.x,-w,w);return length(p);}
float sq(float t){return t*t;}
float occlusion(vec3 pos){
 vec2 p=vec2(pos.x,-pos.y);
 float v=0.;
 for(int i=0;i<32;i++){
   vec3 k=keys[i];
   vec2 delta=p-k.xy;
   if(abs(delta.y)>240.)continue;
   float wide=i==30?277.:i==31?104.:(i==19||i==27||i==28)?30.:0.;
   float h=clamp((k.z-pos.z)*.009,0.,1.1);
   vec2 off=delta-vec2(18.,18.)*h;
   float d=cap(off,wide);
   v+=(1.-smoothstep(24.,111.*h+28.,d))*.86*h;
   float a=cap(delta-vec2(7.,15.)*h,wide);
   v+=(1.-smoothstep(25.,128.,a))*.48;
 }
 return exp(-v*.246);
}
// Sample the main light at the actual depth of each key and fitting. A
// higher blocker casts a wider penumbra. Machine units map directly to the atlas.
uniform sampler2D relief;
float metalNoise(vec2 q){
 vec3 m=fract(vec3(q.xyx)*vec3(.1041,.1031,.0571));
 m+=dot(m,m.yzx+33.33);
 return fract((m.x+m.y)*m.z);
}
float castShadowAt(vec3 p,vec3 n) {
 vec2 uv=(p.xy+vec2(.19,-.16)*p.z+vec2(180.,1320.))/1800.;
 float bias=(1.-max(n.z,0.))*6.+1.9;
 float oc=0.;
 float start=metalNoise(floor(p.xy*.95))*6.283;vec2 v=vec2(cos(start),sin(start));
 for(int i=0;i<16;i++){
   float r=(float(i)+.5)/16.;
   float dz=texture2D(relief,uv+v*r*.022).r*360.-p.z;
   float w=1.-smoothstep(.53,1.6,39.*r/(max(0.,dz)*.37+1.));
   oc+=smoothstep(bias,bias+3.,dz)*w;
   v=mat2(-.737,.676,-.676,-.737)*v;
 }
 return 1.-.49*min(1.,oc*.074);
}
vec3 steel(vec3 n,vec3 p){
 vec3 eye=normalize(vec3((720.-p.x)*.00027,(p.y+530.)*-.00022-.31,1.));
 vec3 v=reflect(-eye,n);
 float h=v.y+.19*v.x+.12*sin(v.z*3.2);
 float b=v.x+.48*v.z-.05*v.y;
 float q=.114+.22*smoothstep(-.65,.63,h)+.088*(1.+v.z);
 q+=.41*smoothstep(.33,.68,h)+.39*exp(-sq((h+.62)*6.));
 q-=.26*exp(-sq((h+.21)*7.));
 q+=.46*exp(-sq((b+.52)*4.1))+.83*exp(-sq((b+.34)*26.));
 q+=.7*exp(-sq((b-.59)*14.))+.61*exp(-sq((h+.79)*31.));
 q+=.19*sin(v.x*12.-v.y*4.)*smoothstep(.17,.9,abs(v.x));
 float satin=(metalNoise(floor(p.xy*1.5))-.5)*.024;
 return mix(vec3(1.07,.984,.9),vec3(.95,.992,1.058),smoothstep(-.18,.53,v.y))*clamp(q+satin,.079,1.06);
}
`
const fs =
  lighting +
  `
uniform sampler2D glyph;
uniform float wide;
void main(){
 vec3 n=normalize(vN),p=vP;
 float lit=dot(n,normalize(vec3(-.46,.72,.80)));
 vec3 c=tint;
 if(kind==0.){
   float d=abs(p.x-720.);
   float dy=-p.y;
   float mask=(1.-smoothstep(611.,720.,d))*(1.-smoothstep(899.,1083.,dy))*smoothstep(-54.,121.,dy);
   float under=smoothstep(225.,445.,dy)*(1.-smoothstep(834.,1046.,dy));
   vec3 floor=vec3(.92941,.91373,.88235);
   c=mix(floor,floor*vec3(.965,.953,.935)*(.996-.118*under)*pow(occlusion(p),.77),mask);
   float inDeck=smoothstep(290.,426.,dy);
   float w=smoothstep(0.,52.,720.-d)*smoothstep(-192.,-51.,dy)*(1.-smoothstep(942.,1066.,dy));
   c*=mix(1.,castShadowAt(p,n),w*(1.-.58*inDeck));
 }else if(kind==1.||kind==2.||kind==5.){
   c=(steel(n,p)*.84+vec3(.069))*tint;
   if(kind==2.)c*=vec3(.78,.785,.776)*(.53*occlusion(p)+.52);
   if(kind==5.)c=mix(tint*(.72+.25*lit),c,.09);
 }else if(kind==3.){
   vec2 local=vec2((vUv.x-.5)*wide,(vUv.y-.5)*112.);
   vec2 radial=local;
   radial.x-=clamp(local.x,56.-.5*wide,.5*wide-56.);
   float dst=length(radial);
   float mark=texture2D(glyph,vUv).a;
   bool light=tint.g>.52;
   // The rolled edge shades the enamel under the glass. Lighting stays
   // attached to the curved cap, including when the key rocks during a press.
   float lip=smoothstep(39.,55.,dst);
   float roll=dot(radial/54.,vec2(-.45,.89));
   float ambient=1.-.20*lip-.115*roll*lip;
   float enamel=.95+.048*lit+.037*roll-.029*sq(dst/53.);
   vec3 ink=light?vec3(.084,.068,.046):vec3(.99,.91,.78);
   vec3 paper=tint*enamel;
   c=mix(paper,ink,mark)*ambient;
   vec3 eye=normalize(vec3(.00016*(720.-p.x),-.37,1.));
   vec3 R=reflect(-eye,n);
   float window=R.y-.45*R.x-.00021*(p.x-720.);
   float sky=smoothstep(.47,.56,window)*(1.-smoothstep(.58,.78,window));
   float glint=exp(-sq((window-.553)*49.));
   c+=vec3(1.,.992,.974)*(.083*sky+.068*glint+.051*pow(max(0.,roll),6.))*(1.-.77*mark);
   c+=vec3(.026,.021,.015)*exp(-sq((dst-49.)*.88));
 }else if(kind==7.){
   // Turned metal key skirt. Its polished shoulders and dark fluted waist
   // are separate parts of the cross-section.
   vec3 shine=steel(n,p);
   float reflected=clamp(.68+.27*n.y-.14*n.x+.29*n.z,.24,1.);
   c=(vec3(.097,.084,.072)+.51*shine)*reflected;
 }else if(kind==8.){
   // Nickel trim with the dark reflection of the keyboard on its inner edge.
   vec3 silver=steel(n,p);
   float soft=clamp(.83+.22*lit+.07*n.z,.48,1.06);
   c=(vec3(.146,.14,.132)+silver*vec3(.849,.844,.826))*soft;
 }else if(kind==6.){
    vec2 local=vec2(abs(p.x-720.)-464.,p.y+159.);
    float radius=length(local);
    float az=atan(local.x,local.y);
    float ring=.4+.38*cos(az*2.-.72)+.16*cos(az*4.+.31);
    float edge=1.-smoothstep(93.,106.,radius);
    float oc=mix(.57,1.,smoothstep(29.,58.,radius));
    c=(tint*(.4+.86*ring)+.027*sin(radius*2.8))*oc;
    c+=vec3(.3)*exp(-sq((radius-102.)/1.55))*(.16+ring);
    c*=.66+.34*edge;
 }else if(kind==4.){c=tint*clamp(.83+.21*lit,.47,1.12);}
 if(kind>0.&&kind<7.&&kind!=3.) c*=mix(castShadowAt(p,n),1.,.37*smoothstep(250.,450.,-p.y));
 gl_FragColor=vec4(c,1.);
}`
// Cross-sections are revolved with a straight bridge for the long enamel keys.
function shell(profile, w, segments = 64) {
  const pos = [],
    idx = [],
    uv = [],
    normals = [],
    s = Math.max(0, (w - 130) / 2),
    N = segments + (s > 0 ? 2 : 0)
  for (let j = 0; j < profile.length; j++) {
    const [r, h] = profile[j]
    const [ra, ha] = profile[Math.max(0, j - 1)],
      [rb, hb] = profile[Math.min(profile.length - 1, j + 1)]
    // Analytic ring normals avoid a crease where the round ends meet a
    // straight span, regardless of the length of the spacebar.
    const length = Math.hypot(hb - ha, ra - rb)
    const radial = r === 0 ? 0 : (hb - ha) / length
    const vertical = r === 0 ? Math.sign(ra - rb) : (ra - rb) / length
    for (let i = 0; i < N; i++) {
      const left = s > 0 && i > segments / 2,
        th = ((i - (left ? 1 : 0)) * Math.PI * 2) / segments - Math.PI / 2,
        x = (left ? -s : s) + r * Math.cos(th),
        y = r * Math.sin(th)
      normals.push(radial * Math.cos(th), radial * Math.sin(th), vertical)
      pos.push(x, y, h)
      uv.push(0.5 + x / (112 + 2 * s), 0.5 + y / 112)
      if (j) {
        const a = (j - 1) * N + i,
          b = (j - 1) * N + ((i + 1) % N)
        idx.push(a, b, a + N, b, b + N, a + N)
      }
    }
  }
  const g = new T.BufferGeometry()
  g.setAttribute('position', new T.Float32BufferAttribute(pos, 3))
  g.setAttribute('uv', new T.Float32BufferAttribute(uv, 2))
  g.setIndex(idx)
  g.setAttribute('normal', new T.Float32BufferAttribute(normals, 3))
  return g
}
function printLabel(text, w) {
  const cv = document.createElement('canvas')
  cv.width = Math.round((w - 18) * 2)
  cv.height = 224
  const g = cv.getContext('2d')
  g.scale(2, 2)
  g.translate((w - 18) * 0.5, 56)
  g.fillStyle = g.strokeStyle = '#121212'
  const mark = text
  const isIcon = ['Shift', 'Enter', 'Backspace', 'Smile'].includes(text)
  const size = mark.length > 1 ? 68 : /[A-Z]/.test(mark) ? 68 : 64

  if (text === '123') g.scale(1.04, 1.04)

  if (!isIcon) {
    g.font = '500 ' + size + 'px ' + (/^[0-9]/.test(text) ? '"Times New Roman",serif' : font)
    g.textAlign = 'center'
    const m = g.measureText(mark),
      y = (m.actualBoundingBoxAscent - m.actualBoundingBoxDescent) * 0.5
    g.lineWidth = /^[0-9]/.test(text) ? 2.8 : 1.12
    g.lineJoin = 'round'
    g.strokeText(mark, 0, y, w - 36)
    g.fillText(mark, 0, y, w - 36)
    // Rounded key legends are stamped in the cap's own coordinates.
  } else {
    const im = g.createImageData(cv.width, cv.height)
    for (let i = 0; i < im.data.length; i += 4) {
      const x = (((i / 4) % cv.width) - cv.width * 0.5) / 2,
        y = (Math.floor(i / 4 / cv.width) - cv.height * 0.5) / 2
      const u = Math.abs(x),
        v = Math.abs(y),
        r = Math.hypot
      let q = 100
      if (text === 'Enter') {
        q = Math.min(
          r(x - clamp(x, -31, 25), y - 10),
          r(x - 34, y - clamp(y, -21, 1)),
          r(x - clamp(x, 8, 25), y + 30),
        )
        if (x >= 25 && y > 1) q = Math.min(q, Math.abs(r(x - 25, y - 1) - 9))
        if (x >= 25 && y <= -21) q = Math.min(q, Math.abs(r(x - 25, y + 21) - 9))
        const a = Math.abs(y - 10),
          t = clamp((a + x + 34) / 2, 0, 20)
        q = Math.min(q, r(x + 34 - t, a - t)) - 3.7
      } else if (text === 'Backspace') {
        const b = clamp((x + 36 + v) / 2, 0, 25)
        const z = clamp((Math.abs(x - 6) + v) * 0.5, 0, 11)
        q = Math.min(
          r(x + 36 - b, v - b),
          r(x - clamp(x, -11, 28), v - 25),
          r(x - 35, v - clamp(v, 0, 18)),
          r(Math.abs(x - 6) - z, v - z),
        )
        if (x >= 28 && v >= 18) q = Math.min(q, Math.abs(r(x - 28, v - 18) - 7))
        q -= 3.1
      } else if (text === 'Smile') {
        q = Math.min(Math.abs(r(x, y) - 28) - 2.6, r(u - 9, y + 6) - 3.6)
        if (y > 3 && u < 17) q = Math.min(q, Math.abs(y - 6) - 2.2, Math.abs(r(x, y + 1) - 17) - 2.4)
      } else {
        const z = clamp((u + y + 31) * 0.5, 0, 30)
        q =
          Math.min(
            r(u - z, y + 31 - z),
            r(u - clamp(u, 14, 30), y + 1),
            r(u - 14, y - clamp(y, -1, 30)),
            r(u - Math.min(14, u), y - 30),
          ) - 2.35
      }
      im.data[i + 3] = 255 * clamp(0.5 - 2 * q)
    }
    g.putImageData(im, 0, 0)
  }
  const tex = new T.CanvasTexture(cv)
  tex.anisotropy = 4
  return tex
}
export function machine(canvas) {
  const extra = 195
  const renderer = new T.WebGLRenderer({
    canvas,
    alpha: true,
    antialias: true,
    powerPreference: 'low-power',
  })
  const scene = new T.Scene(),
    cam = new T.OrthographicCamera(0, 1440, 158 + extra, -1084, 1, 1800)
  cam.position.z = 1000
  const atlas = new T.WebGLRenderTarget(1536, 1536, { magFilter: T.LinearFilter, minFilter: T.LinearFilter })
  const depthMat = new T.ShaderMaterial({
    side: T.DoubleSide,
    vertexShader: `
  varying float z;
  void main(){
   vec4 p=modelMatrix*vec4(position,1.);
   z=p.z/360.;
   vec2 sun=(p.xy+vec2(.19,-.16)*p.z+vec2(180.,1320.))/900.-1.;
   gl_Position=vec4(sun,1.-2.*z,1.);
  }`,
    fragmentShader: `
  varying float z;
  void main(){gl_FragColor=vec4(z,z,z,1.);}`,
  })
  const keys = places.map((q) => new T.Vector3(q.x, q.y, 125))
  const mats = [],
    textures = []
  function mat(kind = 1, tint = [1, 1, 1]) {
    const m = new T.ShaderMaterial({
      vertexShader: commonVS,
      fragmentShader: fs,
      side: T.DoubleSide,
      uniforms: {
        kind: { value: kind },
        relief: { value: atlas.texture },

        tint: { value: new T.Vector3(...tint) },
        keys: { value: keys },
        glyph: { value: null },
        wide: { value: 112 },
      },
    })
    mats.push(m)
    return m
  }
  const bright = mat(),
    steel = mat(2),
    dark = mat(2, [0.53, 0.54, 0.55]),
    chrome = mat(1, [0.95, 0.97, 1]),
    black = mat(5, [0.166, 0.17, 0.19]),
    rubber = mat(5, [0.09, 0.092, 0.11]),
    red = mat(4, [0.92, 0.18, 0.21])
  function mesh(g, m, x = 0, y = 0, z = 0, parent = scene) {
    const a = new T.Mesh(g, m)
    a.position.set(x, -y, z)
    parent.add(a)
    return a
  }
  const group = () => {
    let g = new T.Group()
    scene.add(g)
    return g
  }
  const box = (x, y, z, w, h, d, r, m, parent) =>
    mesh(new RoundedBoxGeometry(w, h, d, 3, r), m, x, y, z, parent)
  const shaft = (x, y, z, a, b, c, r, m, parent, N = 20) => {
    let e = new T.Vector3(a - x, y - b, c - z),
      q = mesh(new T.CylinderGeometry(r, r, e.length(), N), m, (x + a) / 2, (y + b) / 2, (z + c) / 2, parent)
    q.quaternion.setFromUnitVectors(new T.Vector3(0, 1, 0), e.normalize())
    return q
  }
  mesh(new T.PlaneGeometry(1440, 1084 + extra), mat(0, [0.875, 0.879, 0.906]), 720, 542 - extra / 2, 0)

  const carriage = group()
  // The rail, black platen and independent feed rollers stand up behind the keybed.
  for (let x of [27, 1220]) shaft(x, -44, 25, x + 193, -44, 25, 36, black, scene, 56)
  for (let x of [5, 1375]) shaft(x, -44, 25, x + 60, -44, 25, 19, chrome)
  for (let s of [1, -1]) {
    const x = s === 1 ? 54 : 1386
    shaft(x - 26, -44, 25, x + 26, -44, 25, 54, rubber, scene, 60)
    for (let j = -20; j <= 20; j += 5) shaft(x + j - 1, -44, 25, x + j + 1, -44, 25, 55, black, scene, 64)
    box(x + s * 40, -26, 45, 31, 97, 45, 14, chrome)
    shaft(x + s * 40, -60, 60, x + s * 40, -60, 72, 10, black)
    shaft(x + s * 40, -60, 70, x + s * 40, -60, 75, 6, chrome)
  }
  shaft(86, -32, 62, 1354, -32, 62, 7, chrome)
  for (let x of [193, 1247]) {
    shaft(x - 43, -32, 62, x + 43, -32, 62, 19, bright)
    shaft(x - 32, -32, 62, x + 32, -32, 62, 24, rubber)
    for (let j = -27; j <= 27; j += 6) shaft(x + j, -32, 62, x + j + 1, -32, 62, 24.3, black)
  }
  for (let obj of [...scene.children])
    if (obj.isMesh && obj.material.uniforms.kind.value !== 0) {
      obj.position.y += extra - 12
      carriage.add(obj)
    }
  const guide = group(),
    striker = group()
  for (let x of [-1, 1]) {
    const piece = box(x * 23, -52, 90, 10, 53, 7, 3, bright, guide)
    piece.rotation.z = x * 0.12
    shaft(x * 22, -68, 88, x * 23, -76, 88, 5.1, red, guide)
    box(x * 19, -27, 86, 14, 22, 10, 5, chrome, guide)
  }
  box(0, -30, 85, 64, 16, 9, 4, bright, guide)
  box(0, -32, 91, 6, 14, 5, 2, red, guide)
  box(0, 29, 98, 9, 68, 10, 2, bright, striker)
  box(0, -4, 98, 28, 35, 11, 3, black, striker)
  box(0, 1, 108, 21, 29, 8, 3, bright, striker)
  // Escapement levers. Each one swings from its own fulcrum.
  // The full-size machines have a graduated escapement and a sprung return handle.
  const drums = [],
    typebars = []
  let lever
  {
    const ivory = mat(4, [0.93, 0.899, 0.824]),
      nickel = mat(1, [1, 0.94, 0.83]),
      brass = mat(1, [1.36, 1.05, 0.6])
    const warm = nickel
    const enamel = mat(4, [0.135, 0.134, 0.135]),
      wine = mat(4, [0.63, 0.09, 0.086])
    lever = group()
    lever.position.set(87, 193, 103)
    carriage.add(lever)
    shaft(0, 0, 0, 93, 8, 12, 9, nickel, lever)
    shaft(93, 8, 12, 174, 8, 12, 9, nickel, lever)
    box(144, 8, 14, 93, 26, 28, 13, enamel, lever)
    for (let j = -2; j <= 2; j++) box(144 + j * 16, 8, 28, 4, 23, 4, 2, black, lever)
    // Calibrated rail. Ticks are raised metal, with a shuttle on the rack.
    box(720, -8, 39, 1284, 38, 24, 10, nickel)
    for (let j = -25; j <= 25; j++) {
      const L = j % 5 === 0 ? 23 : 11
      box(720 + j * 24, -13 + L / 2, 53, j % 5 === 0 ? 3 : 2, L, 2, 1, enamel)
    }
    box(0, 182, 96, 18, 35, 5, 2, red, guide)
    box(0, 196, 97, 60, 12, 9, 4, warm, guide)
    function disk(x, y, z, r, h, m, parent = scene) {
      return shaft(x, y, z, x, y, z + h, r, m, parent, 64)
    }
    {
      const hub = mat(6, [0.27, 0.267, 0.26]),
        voidMat = mat(4, [0.034, 0.031, 0.029])
      // Curved segment casting and the two rails carrying the slugs
      const arc = (r, wire, z, m) => {
        const c = mesh(new T.TorusGeometry(r, wire, 10, 88, 1.91), m, 720, 56, z)
        c.rotation.z = -Math.PI / 2 - 0.955
      }
      arc(187, 11, 17, dark)
      arc(184, 3, 28, warm)
      arc(317, 13, 15, black)
      arc(318, 3.7, 29, steel)
      for (let i = -1; i <= 1; i += 2) {
        shaft(720 + i * 260, 233, 24, 720 + i * 315, 121, 19, 10, steel)
        shaft(720 + i * 315, 122, 11, 720 + i * 315, -8, 12, 6, dark)
      }
      // Steel type slugs fan out over the segment, flanked by slotted take-up reels.
      for (let j = -19; j <= 19; j++) {
        const a = j * 0.047
        let bar = group()
        bar.position.set(720, 56, 31)
        bar.rotation.z = a
        shaft(0, 183, 10, 0, 330, -12, 5.1, steel, bar)
        box(0, 280, 4, 12, 48, 17, 4, nickel, bar)
        box(0, 284, 13, 9, 7, 3, 1, dark, bar)
        bar.userData.angle = a
        typebars.push(bar)
      }
      for (let s of [-1, 1]) {
        let x = 720 + s * 464,
          y = 159
        disk(x, y, 2, 127, 13, dark)
        disk(x, y, 14, 119, 15, rubber)
        disk(x, y, 27, 109, 15, warm)
        disk(x, y, 40, 105, 7, hub)
        mesh(new T.TorusGeometry(114, 5, 9, 72), dark, x, y, 31)
        mesh(new T.TorusGeometry(107, 3, 9, 72), nickel, x, y, 44)
        const reel = group()
        reel.position.set(x, -y, 47)
        drums.push(reel)
        for (let i = 0; i < 5; i++) {
          const a = (2 * Math.PI * i) / 5
          const u = 69 * Math.cos(a),
            v = 69 * Math.sin(a)
          disk(u, v, 0, 23, 3, steel, reel)
          disk(u, v, 2, 21, 3, voidMat, reel)
          mesh(new T.TorusGeometry(21, 2.4, 7, 36), dark, u, v, 5, reel)
        }
        disk(0, 0, 2, 36, 10, warm, reel)
        mesh(new T.TorusGeometry(33, 4, 9, 54), warm, 0, 0, 12, reel)
        disk(0, 0, 10, 25, 8, dark, reel)
        disk(0, 0, 16, 17, 11, nickel, reel)
        box(0, 0, 27, 24, 5, 3, 1, black, reel)
        const end = 720 + s * 315
        shaft(x, 150, 14, end, 121, 21, 18, dark)
        let tape = box(720 + s * 363, 137, 24, 125, 27, 6, 2, rubber)
        tape.rotation.z = -s * 0.31
        const edging = box(720 + s * 363, 145, 27, 127, 9, 3, 1, wine)
        edging.rotation.z = -s * 0.31
        disk(end, 121, 10, 24, 49, chrome)
        disk(end, 121, 60, 16, 7, black)
        shaft(end, 121, 65, end, 121, 69, 7, nickel)
        box(720 + s * 622, 262, 25, 94, 16, 18, 5, brass)
        disk(720 + s * 622, 262, 34, 10, 3, black)
      }
      for (let side of [-1, 1]) {
        const strip = box(720 + side * 207, 96, 61, 181, 31, 6, 2, rubber)
        strip.rotation.z = -side * 0.31
        const bottom = box(720 + side * 207, 104, 67, 181, 10, 2, 1, wine)
        bottom.rotation.z = -side * 0.31
      }
      box(720, 64, 61, 248, 34, 6, 2, rubber)
      box(720, 74, 66, 248, 12, 2, 1, wine)
    }
  }
  // Main action. Each key drives a fork and a return spring.
  for (let i = 0; i < 10; i++) {
    const x = 81 + 141 * i
    let y = 449
    shaft(x - 14, y, 48, x + 14, y, 48, 13, steel)
    for (let k = -2; k <= 2; k++) shaft(x + k * 4 - 1, y, 48, x + k * 4 + 1, y, 48, 14, chrome)
    shaft(x - 7, 441, 49, x - 7, 485, 41, 4, chrome)
    shaft(x + 7, 441, 49, x + 7, 485, 41, 4, chrome)
  }
  const rockers = []
  for (let j = 0; j < 17; j++) {
    let x = 710 + 53 * (j - 8),
      g = group()
    g.position.set(x, -682, 18)
    g.scale.y = 0.815
    let dx = (j - 8) * 0.76
    box(dx, -135, 15, 15.4, 558, 16, 5.8, steel, g)
    shaft(dx, -405, 14, 0, -440, -12, 8.8, steel, g)
    shaft(dx, -338, 14, dx, -404, 15, 8, steel, g)
    shaft(dx - 12, 56, 12, dx + 12, 56, 12, 13, dark, g)
    shaft(dx, 118, 15, dx, 171, -16, 7.9, dark, g)
    rockers.push(g)
  }
  for (const [x, y, w] of [
    [65, 554, 1310],
    [211, 690, 1006],
    [69, 876, 1301],
  ]) {
    shaft(x, y, 35, x + w, y, 35, 8, dark)
    for (let j = 0; j < 2; j++) {
      const a = x + j * w
      shaft(a - 10, y, 35, a + 10, y, 35, 17, steel)
      shaft(a - 7, y, 35, a + 7, y, 35, 18, dark)
      shaft(a - 14, y, 35, a - 9, y, 35, 14, steel)
      shaft(a + 9, y, 35, a + 14, y, 35, 14, steel)
      shaft(a, y, 35, a, y + (y === 876 ? 22 : 181), 32, 9, steel)
    }
  }
  for (let x of [442, 606, 869, 978]) {
    shaft(x, 874, 35, x, 1007, 18, 7.7, steel)
    shaft(x - 5, 1007, 16, x + 5, 1007, 16, 14, steel)
  }
  for (let x of [498, 918]) {
    box(x, 961, 16, 112, 58, 28, 12, steel)
    for (let j = -2; j <= 2; j++) shaft(x + j * 11, 923, 42, x + j * 11, 986, 25, 4.5, j % 2 ? dark : steel)
    for (let j of [-1, 1]) shaft(x + j * 39, 962, 26, x + j * 39, 962, 35, 7, dark)
  }
  // Shared pivot rails. The space bar and return have two lower
  // stabilisers each so the long keys travel level above the fulcrum.
  for (let r = 0; r < 4; r++) {
    const y = 326 + 174 * r + 54 + (r === 3 ? 61 : 99)
    const first = [81, 150, 110, 110][r],
      last = [1350, 1278, 1321, 1331][r]
    shaft(first - 14, y, 29, last + 14, y, 29, 6.5, steel)
    for (const x of [first, last]) {
      shaft(x - 18, y, 29, x + 18, y, 29, 12.8, steel)
      shaft(x - 10, y, 29, x + 10, y, 29, 14.8, chrome)
      box(x, y - 15, 19, 19, 44, 24, 6, dark)
    }
  }
  const normalColor = [0.965, 0.92, 0.82]
  const skirt = mat(7),
    lip = mat(8)
  // Rolled chrome rim, enclosed dark skirt and convex glass all share
  // one key stem. Local Z is relative to the underside of the glass.
  const bezel = [
    [61, -21],
    [64.7, -19],
    [65.5, -16],
    [65.5, -13],
    [64, -11],
    [64.3, -9],
    [65.6, -8],
    [66, -4],
    [65, 0],
    [62.9, 3.2],
    [60.2, 4.9],
    [58.7, 5.1],
    [56.1, 4.1],
    [54.6, 2],
    [54, -1],
    [54, -6],
  ]
  const glass = [
    [54.5, -2],
    [53.6, 0.9],
    [52, 2.7],
    [48, 4],
    [42, 5.2],
    [33, 6.4],
    [22, 7.2],
    [11, 7.71],
    [0, 7.9],
  ]
  const barrel = [
    [0, -51],
    [47, -51],
    [53, -49],
    [58, -46],
    [60, -41],
    [61, -33],
    [61, -29],
    [59.5, -27],
    [61.5, -26],
    [62, -21],
    [63.5, -18],
    [62.4, -16],
  ]
  const profiles = new Map()
  const plungers = group()
  const caps = places.map(({ x, y, w, r }, i) => {
    const head = group()
    const face = mat(3, i === 27 ? [0.696, 0.118, 0.069] : normalColor)
    face.uniforms.wide.value = w - 18
    // All keys of a given width reuse the same machined profiles.
    if (!profiles.has(w)) {
      profiles.set(w, [
        shell(bezel, w),
        shell(glass, w),
        shell(barrel, w),
        shell(
          [
            [58, -44],
            [60.4, -42],
            [61, -40],
            [60.6, -38],
            [59, -37],
          ],
          w,
        ),
      ])
    }
    const shapes = profiles.get(w)
    for (const [j, material] of [lip, face, skirt, steel].entries()) mesh(shapes[j], material, 0, 0, 0, head)
    // Linkages hinge below the cap. Neither a neighbouring fork nor the
    // stabilisers under the spacebar can enter the key's swept volume.
    const sockets = i === 30 ? [-208, 208] : i === 31 ? [-87, 87] : [0]
    const stems = sockets.map((off) => {
      const anchorY = y + 54
      const footX = x + off
      const hingeY = anchorY + (r === 3 ? 61 : 99)
      shaft(footX, anchorY, 41, footX + 3, hingeY, 30, 8.9, dark)
      shaft(footX - 17, hingeY, 28, footX + 17, hingeY, 28, 10.6, steel)
      shaft(footX - 14, hingeY, 28, footX + 14, hingeY, 28, 12.6, dark)
      shaft(footX, anchorY, 33, footX, anchorY, 58, 16, steel)
      const rod = shaft(0, 0, 0, 0, 1, 0, 9.6, chrome, plungers)
      return { footX, anchorY, rod }
    })
    return { head, face, stems }
  })
  // Merge only rigid fittings. The plungers stay independent so that
  // each one's two endpoints follow its own key.

  for (const base of [scene, carriage, lever, guide, ...drums]) {
    for (const m of new Set(base.children.filter((o) => o.isMesh).map((o) => o.material))) {
      const parts = base.children.filter((x) => x.material === m)
      if (parts.length < 2) continue
      const geometries = parts.map((a) => {
        a.updateMatrix()
        a.geometry.applyMatrix4(a.matrix)
        const g = a.geometry.index ? a.geometry.toNonIndexed() : a.geometry
        base.remove(a)
        a.geometry.dispose()
        return g
      })
      mesh(mergeGeometries(geometries), m, 0, 0, 0, base)
      geometries.forEach((g) => g.dispose())
    }
  }
  let labelKey, oldShift
  function labels(layout, shift) {
    if (layout === labelKey && shift === oldShift) return
    caps.forEach(({ face }, i) => {
      if (layout[i] !== labelKey?.[i]) {
        textures[i]?.dispose()
        textures[i] = printLabel(layout[i], places[i].w)
        face.uniforms.glyph.value = textures[i]
      }
      if (i === 19 || i === 29)
        face.uniforms.tint.value.set(
          ...((i === 19 && shift) || (i === 29 && layout === faces) ? [0.68, 0.24, 0.12] : normalColor),
        )
    })
    labelKey = layout
    oldShift = shift
  }
  labels(rows, false)
  const arm = shaft(0, 0, 0, 0, -1, 0, 5.9, chrome)
  const unitY = new T.Vector3(0, 1, 0)
  let lastHit = 0,
    reelAngle = 0
  function draw(down, at = 274, hit = 0, swing = 0, feed = 0, shiftX = 0) {
    if (hit > lastHit) reelAngle += (hit - lastHit) * 0.095
    lastHit = hit
    drums.forEach((g, j) => (g.rotation.z = reelAngle + j * 0.18))
    if (lever) lever.rotation.z = -feed * 0.145
    const liveIndex = Math.round(19 + swing * 19)
    for (let i = 0; i < typebars.length; i++) {
      const bar = typebars[i]
      bar.visible = i !== liveIndex || hit <= 0.04
    }
    guide.position.y = extra - 36
    carriage.position.x = shiftX

    guide.position.x = at
    striker.visible = hit > 0.04
    striker.position.set(at + swing * (1 - hit) * 88, extra + hit * 110 - 51, 5)
    striker.rotation.z = (1 - hit) * swing * 0.65
    striker.rotation.x = (1 - hit) * 0.8

    arm.visible = striker.visible
    if (arm.visible) {
      const angle = typebars[liveIndex]?.userData.angle || 0
      const joint = new T.Vector3(720 + Math.sin(angle) * 318, 56 - Math.cos(angle) * 318, 36)
      const printAt = new T.Vector3(at, extra + 48, 105)
      const lift = 0.5 - 0.5 * Math.cos(Math.PI * hit)
      const point = new T.Vector3(720 + Math.sin(angle) * 258, 56 - Math.cos(angle) * 258, 58).lerp(
        printAt,
        lift,
      )
      point.z += Math.sin(Math.PI * lift) * 124
      striker.position.copy(point)
      striker.position.z -= 98
      striker.rotation.z = (1 - lift) * angle
      striker.rotation.x = 0
      arm.position.lerpVectors(joint, point, 0.5)
      const offset = point.sub(joint)
      arm.scale.y = offset.length()
      arm.quaternion.setFromUnitVectors(unitY, offset.normalize())
    }
    rockers.forEach((a) => (a.rotation.x = 0))
    for (let i = 0; i < 32; i++) {
      const p = places[i],
        v = caps[i],
        d = down[i] || 0
      const topZ = 191 - 6 * p.r
      const z = topZ - 50 * d
      // Project the centre of the glass onto precisely the same resting
      // point used for input. Only the physical cap travels, by about 6px.
      const anchor = p.y + slope * (topZ + 7.9) + 4 * d
      v.head.position.set(p.x, -anchor, z)
      v.head.rotation.x = -0.042 - 0.009 * p.r - 0.103 * d
      v.head.rotation.y = 0.000055 * (p.x - 720) + 0.009 * d * ((i % 3) - 1)
      for (const { footX, anchorY, rod } of v.stems) {
        const dy = anchorY - anchor + 5,
          dz = z - 43 - 47
        rod.position.set(footX, -anchorY + 0.5 * dy, 47 + 0.5 * dz)
        rod.rotation.x = Math.atan2(dz, dy)
        rod.scale.y = Math.hypot(dy, dz)
      }
      keys[i].set(p.x, anchor, z)
      if (d > 0) rockers[(i * 7 + 1) % 17].rotation.x = 0.088 * d
    }
    renderer.setRenderTarget(atlas)
    scene.overrideMaterial = depthMat
    renderer.render(scene, cam)
    renderer.setRenderTarget(null)
    scene.overrideMaterial = null
    renderer.render(scene, cam)
  }
  function resize() {
    // Let the carriage run past the rails on wide screens. The key centres stay fixed.
    const bleed = canvas.closest('.writer') && innerWidth > canvas.parentNode.clientWidth + 2 ? 144 : 0
    if (canvas.closest('.writer')) {
      canvas.style.width = bleed ? '120%' : '100%'
      canvas.style.left = bleed ? '-10%' : '0'
    }
    cam.left = -bleed
    cam.right = 1440 + bleed
    cam.updateProjectionMatrix()
    const w = Math.min(
      1980,
      Math.ceil(canvas.clientWidth * Math.min(3, Math.max(devicePixelRatio * 1.35, 2))),
    )
    renderer.setSize(w, Math.round((w * (1242 + extra)) / (1440 + 2 * bleed)), false)
  }
  resize()
  draw([])
  return {
    resize,
    draw,
    labels,
    destroy() {
      textures.forEach((t) => t.dispose())
      const geometries = new Set()
      scene.traverse((o) => {
        if (o.geometry) geometries.add(o.geometry)
      })
      geometries.forEach((g) => g.dispose())
      mats.forEach((m) => m.dispose())
      atlas.dispose()
      depthMat.dispose()
      renderer.dispose()
      renderer.forceContextLoss()
    },
  }
}

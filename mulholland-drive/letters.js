import { T, min } from './core.js'
import { FontLoader } from 'three/examples/jsm/loaders/FontLoader.js'
import fontData from './signs.json'
const font = new FontLoader().parse(fontData),
  letterCache = new Map()
export function lettering(b, str, x, y, z, w, h, c, facing = 1, kind = 36) {
  let list = [],
    len = 0
  for (let ch of str
    .toUpperCase()
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')) {
    if (!letterCache.has(ch)) {
      let g = new T.ExtrudeGeometry(font.generateShapes(ch, 1), {
        depth: 0.084,
        bevelEnabled: false,
        curveSegments: 2,
      })
      letterCache.set(ch, [
        g.attributes.position.array,
        (fontData.glyphs[ch] || fontData.glyphs['?']).ha / fontData.resolution + 0.012,
      ])
    }
    let [a, size] = letterCache.get(ch)
    list.push([a, len])
    len += size
  }
  let sx = min(w / len, h * 1.03),
    sy = min(h, sx * 1.72)
  for (let [a, u] of list) {
    let at = (i) => [
      x + facing * (u + a[i] - len / 2) * sx,
      y + (a[i + 1] - 0.5) * sy,
      z + facing * a[i + 2] * sy,
    ]
    for (let i = 0; i < a.length; i += 9) b.tri(at(i), at(i + 3), at(i + 6), kind === 0 ? c : 0xffffff, kind)
  }
}

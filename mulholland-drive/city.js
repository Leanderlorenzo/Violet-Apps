import {
  Build,
  uni,
  beginCover,
  coverage,
  T,
  group,
  mesh,
  scene,
  PI,
  TAU,
  sin,
  cos,
  hypot,
  sqrt,
  atan2,
  min,
  max,
  floor,
  abs,
  clamp,
  mix,
  damp,
  pick,
  tone,
  rng,
  round,
  wrap,
} from './core.js'
import { person, stride } from './people.js'
import { lettering } from './letters.js'
const ink = 0x1b1a18,
  iron = 0x343238,
  gold = 0xd19b23,
  walk = 0x9b9b93
const tiles = new Map(),
  nodes = new Map(),
  BIN = 32
const key = (x, z) => floor(x / BIN) * 65536 + floor(z / BIN)
function bin(x, z) {
  let n = key(x, z)
  if (!tiles.has(n)) tiles.set(n, { roads: [], sides: [] })
  return tiles.get(n)
}
function node(x, z) {
  let k = round(x * 10) * 1000000 + round(z * 10)
  if (!nodes.has(k)) nodes.set(k, { x, z, links: [], w: 0 })
  return nodes.get(k)
}
function register(d, type) {
  let last = null
  for (let i = 0; i <= Math.ceil(d.len / 12); i++) {
    let t = i / Math.ceil(d.len / 12),
      b = bin(d.x + t * d.dx, d.z + t * d.dz)
    if (last !== b) b[type].push(d)
    last = b
  }
}
// Store the entire county extract compactly. Hydrate a sliding window around the car.
// Each coarse cell references integer street IDs. We keep the original order in the
// smaller physics bins so junctions, seeded city geometry and traffic are repeatable.
const blocks = new Map(),
  localRoads = new Map()
let streets,
  curbs,
  names,
  centerX = Infinity,
  centerZ = Infinity
const CELL = 3200
function block(x, z) {
  return floor(x / CELL) * 65536 + floor(z / CELL)
}
function index(id, x, z, X, Z) {
  for (let i = floor(min(x, X) / CELL); i <= floor(max(x, X) / CELL); i++)
    for (let j = floor(min(z, Z) / CELL); j <= floor(max(z, Z) / CELL); j++) {
      const key = i * 65536 + j
      let refs = blocks.get(key)
      if (!refs) blocks.set(key, (refs = []))
      refs.push(id)
    }
}
export function loadMap(bytes) {
  let at = 0,
    x = 0,
    z = 0
  function num() {
    let value = 0,
      b,
      shift = 0
    do {
      b = bytes[at++]
      value |= (b & 127) << shift
      shift += 7
    } while (b & 128)
    return (value >>> 1) ^ -(value & 1)
  }
  const size = num()
  names = JSON.parse(new TextDecoder().decode(bytes.subarray(at, at + size)))
  at += size
  const count = num()
  streets = new Int32Array(6 * count)
  for (let i = 0; i < count; i++) {
    const p = i * 6
    streets[p] = x += num()
    streets[p + 1] = z += num()
    streets[p + 2] = x += num()
    streets[p + 3] = z += num()
    streets[p + 4] = num()
    streets[p + 5] = num()
    index(i, streets[p], streets[p + 1], x, z)
  }
  const n = num()
  curbs = new Int32Array(n * 5)
  for (let p = 0; p < curbs.length; ) {
    const code = num(),
      start = p,
      end = p + (code >> 1) * 5
    for (; p < end; p += 5) {
      curbs[p] = x += num()
      curbs[p + 1] = z += num()
      curbs[p + 2] = p === start ? end - 5 : p - 5
      curbs[p + 3] = p + 5 === end ? start : p + 5
      curbs[p + 4] = code & 1
    }
    for (let q = start; q < end; q += 5) {
      const next = curbs[q + 3]
      index(count + q / 5, curbs[q], curbs[q + 1], curbs[next], curbs[next + 1])
    }
  }
  if (at !== bytes.length) throw Error('Incomplete city data')
}
function edge(p) {
  let q = curbs[p + 3],
    x = curbs[p] / 10,
    z = curbs[p + 1] / 10
  let dx = curbs[q] / 10 - x,
    dz = curbs[q + 1] / 10 - z,
    len = hypot(dx, dz) || 0.01
  return {
    x,
    z,
    dx,
    dz,
    len,
    ux: dx / len,
    uz: dz / len,
    wide: curbs[p + 4],
    id: streets.length / 6 + p / 5 + 1,
  }
}
export function refreshRoad(r) {
  return localRoads.get(r.id) || r
}
function neighborhood(x, z) {
  if (abs(centerX - x) < 112 && abs(centerZ - z) < 112) return
  centerX = x
  centerZ = z
  tiles.clear()
  nodes.clear()
  localRoads.clear()
  const selected = new Set(),
    count = streets.length / 6
  const X = round(x * 10),
    Z = round(z * 10),
    radius = 2050
  for (let i = floor((X - radius) / CELL); i <= floor((X + radius) / CELL); i++)
    for (let j = floor((Z - radius) / CELL); j <= floor((Z + radius) / CELL); j++) {
      const ids = blocks.get(i * 65536 + j)
      if (!ids) continue
      for (let id of ids) {
        if (selected.has(id)) continue
        const data = id < count ? streets : curbs,
          p = id < count ? id * 6 : (id - count) * 5,
          q = id < count ? p + 2 : data[p + 3]
        if (
          max(data[p], data[q]) < X - radius ||
          min(data[p], data[q]) > X + radius ||
          max(data[p + 1], data[q + 1]) < Z - radius ||
          min(data[p + 1], data[q + 1]) > Z + radius
        )
          continue
        selected.add(id)
      }
    }
  // Long roads can reach junctions outside this window. Include the other arms of
  // those junctions for road markings and vehicles deciding where to turn.
  const connected = new Set()
  for (let id of selected)
    if (id < count) {
      for (let d = 6 * id; d <= 6 * id + 2; d += 2) {
        const a = streets[d],
          b = streets[d + 1]
        for (let k of blocks.get(block(a, b))) {
          if (k >= count) break
          const j = k * 6
          if ((streets[j] === a && streets[j + 1] === b) || (streets[j + 2] === a && streets[j + 3] === b))
            connected.add(k)
        }
      }
    }
  for (let id of connected) selected.add(id)
  for (let id of [...selected].sort((a, b) => a - b)) {
    if (id < count) {
      const p = id * 6,
        x = streets[p] / 10,
        z = streets[p + 1] / 10,
        X = streets[p + 2] / 10,
        Z = streets[p + 3] / 10
      const dx = X - x,
        dz = Z - z,
        len = hypot(dx, dz),
        w = streets[p + 4] / 10
      const r = {
        id: id + 1,
        x,
        z,
        dx,
        dz,
        len,
        w,
        ux: dx / len,
        uz: dz / len,
        name: names[streets[p + 5]],
        A: node(x, z),
        B: node(X, Z),
        a: atan2(dx, -dz),
      }
      for (let n of [r.A, r.B]) {
        n.links.push(r)
        n.w = max(w, n.w)
      }
      localRoads.set(r.id, r)
      register(r, 'roads')
    } else {
      const p = (id - count) * 5,
        e = edge(p)
      const shift = (f) =>
        clamp((f.uz * e.ux - f.ux * e.uz) / max(0.05, 1 + f.ux * e.ux + f.uz * e.uz), -3.36, 3.36)
      e.left = shift(edge(curbs[p + 2]))
      e.right = shift(edge(curbs[p + 3]))
      register(e, 'sides')
    }
  }
}
export function along(r, x, z) {
  return (x - r.x) * r.ux + (z - r.z) * r.uz
}
export function lateral(r, x, z) {
  return (x - r.x) * r.uz - (z - r.z) * r.ux
}
export function dist(r, x, z) {
  let u = clamp(along(r, x, z), 0, r.len)
  return hypot(x - r.x - r.ux * u, z - r.z - r.uz * u)
}
function nearby(x, z, radius) {
  const roads = new Set(),
    sides = new Set()
  for (let u = floor((x - radius) / BIN) - 1; u <= floor((x + radius) / BIN) + 1; u++)
    for (let v = floor((z - radius) / BIN) - 1; v <= floor((z + radius) / BIN) + 1; v++) {
      let b = tiles.get(u * 65536 + v)
      if (!b) continue
      for (let r of b.roads) if (dist(r, x, z) < radius) roads.add(r)
      for (let e of b.sides) if (dist(e, x, z) < radius) sides.add(e)
    }
  return [[...roads], [...sides]]
}
export let roads = [],
  sides = [],
  props = [],
  walls = [],
  lots = [],
  anchors = []
export function closest(x, z, dir = null) {
  let score = 1e9,
    ans = null
  for (let r of roads) {
    let s = dist(r, x, z) + (dir == null ? 0 : (1 - abs(cos(dir - r.a))) * 4)
    if (s < score) {
      score = s
      ans = r
    }
  }
  return ans
}
let prevX = 1e9,
  prevZ = 1e9,
  clock = 0
const cache = new Map(),
  built = new Map(),
  pending = [],
  smashed = new Set()
function destroy(obj) {
  obj.traverse((p) => {
    if (p.geometry && !p.userData.shared) p.geometry.dispose()
  })
  obj.removeFromParent()
}
export function nearUpdate(x, z, force = false) {
  if (!force && hypot(x - prevX, z - prevZ) < 5.6) return
  prevX = x
  prevZ = z
  neighborhood(x, z)
  clock++
  ;[roads, sides] = nearby(x, z, 64)
  let live = new Set(),
    list = []
  function enqueue(e, t, d) {
    let key = e.id * 65536 + t
    live.add(key)
    if (!built.has(key)) list.push({ e, t, key, d })
  }
  for (let r of roads) if (dist(r, x, z) < 46) enqueue(r, -1, dist(r, x, z))
  for (let e of sides) {
    let n = Math.ceil(e.len / 15.8)
    let u = clamp(along(e, x, z), 0, e.len),
      l = e.len / n
    for (let t = max(0, floor((u - 48) / l)); t < min(n, 1 + floor((u + 48) / l)); t++) {
      let s = (t + 0.5) * l,
        d = hypot(e.x + e.ux * s - x, e.z + e.uz * s - z)
      if (d < 51) enqueue(e, t, d - l * 0.5)
    }
  }
  for (let [k, b] of built)
    if (!live.has(k)) {
      destroy(b.root)
      built.delete(k)
    }
  pending.length = 0
  pending.push(...list.sort((a, b) => b.d - a.d))
  props = []
  walls = []
  lots = []
  anchors = []
  for (let b of built.values()) {
    props.push(...b.props)
    walls.push(...b.walls)
    lots.push(...b.lots)
    anchors.push(...b.anchors)
  }
  stream(force ? 1e5 : 3)
}
export function stream(n = 2) {
  while (pending.length && (n-- > 0 || pending.at(-1).d < 31)) {
    let { e, t, key } = pending.pop(),
      obj = { root: group(scene), props: [], walls: [], lots: [], anchors: [], id: key }
    built.set(key, obj)
    if (t < 0) road(e, obj)
    else side(e, t, obj)
    props.push(...obj.props)
    walls.push(...obj.walls)
    lots.push(...obj.lots)
    anchors.push(...obj.anchors)
  }
}
export function clearCity() {
  for (let b of built.values()) destroy(b.root)
  built.clear()
  smashed.clear()
  prevX = 1e9
}
export function breakProp(o) {
  coverage(o.model, 1)
  smashed.add(o.id)
  o.broken = true
}
const mark = 0xcac7bc
function road(r, o) {
  const { x, z, ux, uz, len, w, A, B } = r
  if (r.name === 'Windward Ave' && abs(r.B.x - 49.3) < 0.11) {
    let u = len - 8.88,
      b = new Build().origin(x + ux * u, 0, z + uz * u, -uz, ux)
    function sag(j) {
      return 5.522 + j * j * 0.0148
    }
    for (let s of [-1, 1]) {
      b.tube([11 * s, 0.157, 0], [11 * s, sag(11) + 0.18, 0], 0.083, 0.061, 0x423e39, 8, 7)
      b.tube([11 * s, 0.158, 0], [11 * s, 0.914, 0], 0.149, 0.113, iron, 0, 6)
    }
    for (let j = -11; j < 11; j++)
      b.tube([j, sag(j), 0], [j + 1, sag(j + 1), 0], 0.024, 0.024, 0x252326, 0, 5)
    for (let i = 0; i < 6; i++) {
      let j = (i - 2.5) * 1.582
      b.tube([j, sag(j), 0], [j, sag(j) - 0.261, 0], 0.023, 0.023, iron)
      lettering(b, 'VENICE'[i], j, sag(j) - 0.753, 0, 1.248, 1.044, 0x252224, 1, 0)
      lettering(b, 'VENICE'[i], j, sag(j) - 0.753, 0.069, 1.202, 1.008, 0xffffff, 1, 37)
    }
    let model = b.done(o.root)
    o.props.push({ type: 'sign', x: x + ux * u, z: z + uz * u, ux, uz, model, id: o.id * 100 + 49 })
  }
  let b = new Build().origin(x, 0, z, ux, uz),
    major = w > 6,
    j = A.links.length >= 3,
    k = B.links.length >= 3
  // Leave a longer unpainted throat where two streets meet at an acute angle.
  function clearance(node, sign) {
    let gap = node.w + 0.54
    for (let branch of node.links) {
      if (branch === r) continue
      const c = sign * (branch.A === node ? 1 : -1) * (branch.ux * ux + branch.uz * uz)
      if (c > 0.46 && c < 0.99) {
        gap = max(gap, min(3.1 * node.w, (branch.w + w * c) / sqrt(1 - c * c)))
      }
    }
    return gap
  }
  let start = j ? clearance(A, 1) : 0,
    end = k ? len - clearance(B, -1) : len
  if (end - start > 0)
    b.q(
      [start, 0.003, -w, 0, start],
      [end, 0.003, -w, 0, end],
      [end, 0.003, w, 2 * w, end],
      [start, 0.003, w, 2 * w, start],
      0x807c79,
      1,
    )
  function strip(a, d, l, h, c, y = 0.016, m = 9) {
    b.q([a, y, l], [d, y, l], [d, y, h], [a, y, h], c, m)
  }
  if (end - start > 1) {
    let width = major ? 0.134 : 0.089
    for (let s of [-1, 1]) {
      strip(start, end, s * (w - 0.344), s * (w - 0.203), mark)
      if (major)
        for (let a = start + 1; a < end - 0.45; a += 5.66)
          strip(a, min(end, a + 2.6), w * s * 0.476 - width * 0.5, w * s * 0.476 + width * 0.5, 0xd3d1c5)
    }
    if (major) {
      for (let s of [-1, 1]) strip(start, end, s * 0.075, s * 0.169, 0xb4a06b)
    } else if (w > 4)
      for (let a = start; a < end; a += 5.6) strip(a, min(a + 2.39, end), -0.057, 0.057, 0xcbb888)
    for (let s of [-1, 1]) {
      let nd = s < 0 ? A : B
      if (nd.links.length < 3 || nd.w < 6 || end - start < 6.3) continue
      let cross = nd.links.some((rr) => abs(ux * rr.ux + uz * rr.uz) < 0.51)
      if (!cross) continue
      let u = s < 0 ? start : end
      if ((r.id % 3 === 1 || r.name === 'Windward Ave') && r.w >= 6) {
        let q = u - s * 1.131
        o.anchors.push({
          x: x + q * ux,
          z: z + q * uz,
          u: -uz,
          v: ux,
          id: -(r.id * 2 + s + 2),
          dist: w + 0.839,
          crossing: true,
        })
      }
      for (let i = -w + 0.53; i < w - 0.5; i += 0.994)
        strip(u - s * 0.035, u - s * 1.997, i, i + 0.473, 0xbcbab1, 0.023)
      strip(u - s * 2.59, u - s * 2.84, 0, w * s, 0xccc9c1, 0.024)
    }
    if (len > 27 && r.id % 2 === 0) {
      let u = mix(start, end, 0.61)
      b.tube([u, 0.012, 1.147], [u, 0.028, 1.147], 0.364, 0.353, 0x4d4a47, 0, 12)
      for (let i = -2; i <= 2; i++) b.box(u + i * 0.099, 0.031, 1.147, 0.026, 0.006, 0.483, 0x2c2c2a)
    }
  }
  if (b.a.length) b.done(o.root)
}
const plaster = [
  0xada18e, 0x826c60, 0x92938e, 0x7d8582, 0xb6a18b, 0x827972, 0x999079, 0x767170, 0xb2ada3, 0x977765,
  0x666a6b,
]
const shops = [
  'LIQUOR',
  'MARKET',
  'DRY CLEANERS',
  'PHARMACY',
  'COFFEE SHOP',
  'RECORDS',
  'DELI',
  'LAUNDRY',
  'VIDEO',
  'FURNITURE',
  'PACIFIC HOTEL',
  'CAFE',
  'PAWN',
  'SURF SHOP',
  'CAMERA',
  'BOOKS',
  'PIZZA',
  'FINE FOODS',
  'MOTEL',
  'FLOWERS',
]
const shopSigns = [
  [0x822f24, 0xe0c494],
  [0xd1a54d, 0x882d19],
  [0x34473c, 0xdaceac],
  [0x2e3846, 0xd2cbc0],
  [0x763f30, 0xd9be87],
  [0xc1b797, 0x412d22],
  [0x343335, 0xdcd3bf],
]
function building(o, seed, x, z, ux, uz, w, major, coast, startMiter, endMiter) {
  let r = rng(seed),
    b = new Build(),
    c = pick(r, plaster),
    [sign, text] = pick(r, shopSigns),
    columns = max(1, round(w / 3.43)),
    cell = w / columns
  let stories = 1 + floor(r() * (major ? 4 : 2.88)),
    H = 3.92 + stories * 2.956,
    edge = w / 2,
    shop = major || r() < 0.43
  let store = pick(r, shops)
  let windward = hypot(x - 28.61, z + 18.59) < 0.12
  if (hypot(x - 49, z + 19) < 34) shop = true
  if (z < -12000 && x < 15000 && seed % 2 === 0)
    store = pick(r, ['THE ROXY', 'CINEMA', 'RECORDS', 'HOLLYWOOD', 'DINER', 'MOTEL'])
  if (x > 17400) store = pick(r, ['PARKING', 'FASHION', 'BANK', 'GRAND HOTEL', 'CLEANERS', 'DELI'])
  let beach = x < -280 || (abs(x - z * 0.665) < 360 && x < 1350),
    downtown = x > 17400,
    cinema = z < -11250 && z > -13400 && x > 6800 && x < 15000
  if (beach) {
    stories = seed % 8 === 0 ? 3 : seed % 3 === 0 ? 2 : 1
    H = 3.92 + stories * 2.956
    c = pick(r, [0xbeb09b, 0xb8b3a6, 0xb09e87, 0xa08f83, 0xa39980, 0x958378])
    store = pick(r, [
      'SODA',
      'SURF SHOP',
      'PIZZA',
      'VACANCY',
      'CAFE',
      'BICYCLES',
      'RECORDS',
      'SEAFOOD',
      'MARKET',
      'LIQUOR',
      'VIDEO',
      'BEACH HOTEL',
    ])
  }
  if (downtown) {
    c = pick(r, [0x686b6e, 0x8a8985, 0x999288, 0x67767c])
    stories = 5
    H = 3.92 + stories * 2.956
    shop = true
  }
  if (windward) {
    sign = 0xcfaa55
    text = 0x773223
    store = 'CAFE'
  }
  // Window occupancy is tied to the lot, independent of the chase simulation.
  const indoors = rng(seed ^ 130978)
  function windowKind() {
    let n = indoors()
    return n < 0.51 ? 34 : n < 0.87 ? 32 : 33
  }
  const warm = windward || seed % 5 !== 1
  let dark = tone(c, 0.62),
    trim = tone(c, 1.13),
    base = pick(r, [0x41484c, 0x68625b, 0x706e6a, 0x484646, 0x575153, 0x62594e])
  if (downtown) base = pick(r, [0x3e474d, 0x515259, 0x646360])
  if (beach) base = tone(c, 0.842)
  const counter = w > 7 && shop && (windward || (seed % 5 === 0 && !cinema))
  const frame = pick(rng(seed + 281), [0x6a625b, 0x605145, 0x575757, 0x78746b])
  if (windward) base = 0x958274
  b.box(0, (H + 0.14) / 2, -4, w, H - 0.14, 8, c, 5)
  b.box(0, 1.99, 0.044, w, 3.76, 0.138, base, 5)
  b.box(0, 0.326, 0.151, w, 0.341, 0.3, tone(base, 0.625), 5)
  b.box(0, 3.899, 0.154, w, 0.211, 0.324, trim, 5)
  b.box(0, 3.749, 0.121, w, 0.094, 0.261, dark)
  b.box(0, H - 0.143, 0.073, w, 0.243, 0.318, trim, 5)
  let style = r()
  for (let j = 0; j < columns; j++) {
    let X = (j + 0.5) * cell - edge,
      D = j === 0,
      G = cell - 0.489,
      v = pick(r, [0x202125, 0x17191a, 0x272622, 0x171719])
    b.box(X, 1.786, 0.127, G, 2.81, 0.065, ink)
    b.box(X, 1.772, 0.169, G - 0.147, 2.623, 0.035, v, shop ? (warm ? 21 : 35) : 34)
    for (let i of [-1, 1]) {
      b.box(X + i * (G / 2 - 0.052), 1.84, 0.213, 0.094, 2.83, 0.093, 0x393433, 8)
      if (D || r() < 0.47) b.box(X + i * 0.52, 1.665, 0.225, 0.05, 2.57, 0.08, 0x5c5750, 8)
    }
    b.box(X, 2.627, 0.206, G, 0.066, 0.067, 0x55504a)
    b.box(X, 0.398, 0.222, G, 0.219, 0.122, 0x474340)
    if (D) {
      b.box(X, 1.29, 0.28, 0.796, 2.2, 0.146, 0x171719, 4)
      b.box(X + 0.281, 1.28, 0.376, 0.048, 0.329, 0.061, chrome)
    }
    if (j > 0 && r() < 0.6) {
      let items = rng(seed + j * 262)
      for (let t = 0; t < 6; t++) {
        let shift = (r() - 0.5) * G * 0.021,
          sy = 0.22 + r() * 0.34,
          sw = 0.054 + r() * 0.16,
          depth = 0.093 + r() * 0.039,
          product = pick(r, [0x755d48, 0x65524b, 0x585853, 0x806f58])
        if (!counter || j !== 1) {
          let place = X + G * (t - 2.5) * 0.135 + shift,
            level = 0.612
          b.box(place, level + sy * 0.5, 0.231, sw, sy, depth, product, 5)
          b.box(place, level + sy * 0.55, 0.235, sw * 0.96, sy * 0.329, depth + 0.009, 0x978570)
          if (items() < 0.65)
            b.tube([place, level + sy, 0.232], [place, level + sy + 0.084, 0.232], sw * 0.302, 0.028, product)
        }
      }
      b.box(X, 0.575, 0.24, G - 0.117, 0.074, 0.193, tone(frame, 0.84))
    }
    if (shop && G > 1.45) {
      b.box(X, 2.37, 0.209, G, 0.062, 0.072, frame, 8)
      for (let s of [-1, 1]) b.box(X + s * G * 0.469, 1.478, 0.202, 0.041, 1.796, 0.058, frame, 8)
      if (D) {
        b.box(X, 2.319, 0.345, 1.04, 0.094, 0.187, frame, 8)
        b.box(X, 0.323, 0.352, 0.869, 0.263, 0.073, frame, 8)
        b.box(X - 0.047, 1.738, 0.369, 0.361, 0.16, 0.033, tone(frame, 1.38))
        b.box(X - 0.047, 1.741, 0.39, 0.318, 0.118, 0.017, 0x41342a)
        b.box(X, 1.153, 0.36, 0.788, 0.034, 0.043, frame, 8)
      } else if (j === 1 && counter) kiosk(b, X, G, frame)
      else if ((j + seed) % 3 !== 0) {
        b.box(X, 1.098, 0.227, G - 0.06, 0.067, 0.085, frame, 8)
        if ((j + seed) % 2 === 0) {
          for (let l = 0; l < 6; l++) b.box(X, 2.319 - l * 0.055, 0.22, G - 0.174, 0.047, 0.028, 0x51483c, 5)
          b.box(X, 1.924, 0.226, G - 0.17, 0.053, 0.039, 0x726450)
        }
      }
    }
    for (let k = 0; k < stories; k++) {
      let y = 5.296 + 2.956 * k,
        A = cell * (style > 0.54 ? 0.56 : 0.46)
      b.box(X, y, 0.041, A + 0.238, 2.047, 0.116, dark, 5)
      b.box(X, y, 0.103, A, 1.858, 0.052, pick(r, [0x282729, 0x27292a, 0x45413f, 0x16191a]), windowKind())
      b.box(X, y - 0.973, 0.142, A + 0.243, 0.145, 0.377, trim, 5)
      b.box(X, y + 0.076, 0.159, A, 0.055, 0.073, tone(c, 0.784))
      b.box(X, y, 0.148, 0.056, 1.881, 0.083, tone(c, 0.9))
      if (r() < 0.28) b.box(X, y + 0.64, 0.145, A - 0.013, 0.512, 0.054, 0x7c7366)
    }
  }
  for (let j = 0; j <= columns; j++) {
    let X = clamp(j * cell - edge, -edge + 0.102, edge - 0.102)
    b.box(X, 1.967, 0.192, 0.285, 3.693, 0.289, tone(base, 1.174), 5)
    if (style > 0.43)
      for (let i = 0; i < 9; i++) b.box(X, 0.359 + i * 0.391, 0.328, 0.298, 0.025, 0.034, tone(base, 0.623))
    if (style < 0.45) b.box(X, H * 0.5 + 1.989, 0.016, 0.187, H - 4, 0.22, trim, 5)
  }
  if (downtown && w > 4.5) {
    for (let i = 0; i <= columns; i++) {
      let X = cell * i - edge
      b.box(X, 0.459, 0.313, 0.648, 0.64, 0.704, base, 5)
      b.box(X, 0.826, 0.352, 0.54, 0.146, 0.622, trim, 5)
      b.tube([X, 0.86, 0.331], [X, 3.608, 0.331], 0.241, 0.193, c, 5, 9)
      b.box(X, 3.597, 0.298, 0.562, 0.276, 0.62, trim, 5)
      b.box(X, H * 0.5 + 1.992, 0.078, 0.248, H - 4, 0.313, tone(c, 0.972), 5)
    }
  }
  if (beach && w > 7 && seed % 4 === 0) {
    b.box(0, 4.417, 0.461, w, 0.168, 1.17, trim, 5)
    for (let j = 0; j <= w / 0.351; j++) b.box(j * 0.351 - edge, 4.879, 0.966, 0.037, 0.871, 0.036, iron)
    b.box(0, 5.305, 0.978, w, 0.065, 0.066, iron)
  }
  if (((cinema && seed % 4 === 0) || store === 'MOTEL' || store === 'BEACH HOTEL') && w > 5.36) {
    let sx = edge - 0.682,
      vert = cinema ? 'CINEMA' : store === 'MOTEL' ? 'MOTEL' : 'HOTEL'
    b.box(sx, 5.94, 0.596, 1.12, 4.888, 0.77, 0x5a3027)
    b.box(sx, 5.94, 1, 1.043, 4.761, 0.071, 0xa3432c, 38)
    for (let s of [-1, 1]) b.box(sx + s * 0.496, 5.94, 1.064, 0.04, 4.72, 0.053, 0xe1c27e)
    for (let j = 0; j < vert.length; j++)
      lettering(b, vert[j], sx, 7.829 - (j * 3.81) / (vert.length - 1), 1.062, 0.72, 0.615, 0xf0d593)
  }
  if (cinema && w > 6.7 && seed % 4 === 0) {
    b.box(0, 3.157, 1.111, w - 0.261, 1.056, 2.21, 0x73503a)
    b.box(0, 3.157, 2.232, w - 0.414, 0.778, 0.054, 0x48222b)
    for (let j = 0; j < floor(w / 0.328) - 1; j++)
      for (let m of [-1, 1])
        b.box(j * 0.328 - edge + 0.452, 3.157 + 0.46 * m, 2.237, 0.061, 0.064, 0.047, 0xfce4ac, 7)
    lettering(b, 'MATINEE    2 PM    5 PM', 0, 3.169, 2.272, w - 1.42, 0.408, 0x34251c)
  } else if (shop) {
    let width = min(w - 0.464, max(2.17, store.length * 0.439 + 0.716))
    b.box(0, 3.321, 0.359, width, 0.858, 0.238, tone(sign, 0.56), 38)
    b.box(0, 3.731, 0.471, width + 0.046, 0.058, 0.071, tone(sign, 1.4))
    if (w > 3) {
      // Narrow tubular lights recessed under the storefront lintel.
      for (let j = 0; j < columns; j++) {
        let u = (j + 0.5) * cell - edge
        b.box(u, 2.792, 0.295, cell * 0.715, 0.11, 0.269, 0x353433)
        b.tube(
          [u - cell * 0.337, 2.738, 0.416],
          [u + cell * 0.337, 2.738, 0.416],
          0.033,
          0.033,
          warm ? 0xffd197 : 0xa4d6ff,
          30,
          6,
        )
      }
    }
    lettering(b, store, 0, 3.326, 0.486, width - 0.353, 0.554, text)
    if (r() < 0.57 && !windward) {
      for (let j = 0; j < columns; j++) {
        let a = j * cell - edge + 0.086
        let n = style > 0.54 ? 7 : 1
        for (let i = 0; i < n; i++) {
          let l = a + ((cell - 0.173) * i) / n,
            h = a + ((cell - 0.173) * (i + 1)) / n,
            col = i % 2 === 0 ? sign : 0xb6a892
          b.q([l, 2.91, 0.24], [h, 2.91, 0.24], [h, 2.631, 1.179], [l, 2.631, 1.179], col, 5)
          b.box((l + h) * 0.5, 2.533, 1.144, h - l, 0.195, 0.076, col)
        }
      }
    }
  }
  if (w > 8 && stories >= 2 && r() < (downtown ? 0.77 : beach ? 0.136 : 0.372)) {
    let x = cell / 2 - edge + 1
    for (let i = 0; i < stories; i++) {
      let y = 4.29 + i * 2.956
      b.box(x, y, 0.722, 3.171, 0.112, 1.328, ink)
      for (let j = -7; j <= 7; j++) b.box(x + j * 0.218, y + 0.47, 1.355, 0.033, 0.92, 0.038, ink)
      b.box(x, y + 0.915, 1.355, 3.162, 0.054, 0.06, ink)
      if (i > 0) {
        for (let s of [-1, 1])
          b.tube(
            [x - 1.39, y - 2.956, 0.73 + s * 0.282],
            [x + 1.34, y, 0.73 + s * 0.282],
            0.056,
            0.056,
            ink,
            0,
            4,
          )
        for (let j = 0; j < 11; j++)
          b.box(x - 1.39 + j * 0.248, y - 2.956 + j * 0.269, 0.73, 0.278, 0.063, 0.61, ink)
      }
    }
  }
  // Secondary elevations face the street when the camera passes a corner.
  // Use shallow reveals, sills, downpipes and a service entrance on the same mesh.
  const rear = tone(c, 0.845)
  if (w > 1.8) {
    b.box(0, 0.543, -8.048, w, 0.821, 0.144, dark, 5)
    b.box(0, 3.766, -8.06, w, 0.104, 0.156, dark, 5)
    b.box(0, 3.87, -8.101, w, 0.158, 0.224, trim, 5)
    let bayCount = Math.max(1, Math.round(w / 3.99))
    let bay = w / bayCount
    for (let k = 0; k < bayCount; k++) {
      let u = -edge + (k + 0.5) * bay
      let pane = min(bay * 0.594, 1.524)
      if (k === 0) {
        b.box(u, 1.398, -8.109, 1.265, 2.502, 0.114, dark, 5)
        b.box(u, 1.347, -8.182, 1.081, 2.382, 0.054, 0x3b3c3a)
        b.box(u, 1.873, -8.223, 0.641, 0.643, 0.044, iron)
        b.box(u, 1.873, -8.252, 0.539, 0.541, 0.021, 0x191e24, 4)
        b.box(u - 0.378, 1.241, -8.223, 0.067, 0.234, 0.077, 0xa69883, 8)
        b.box(u, 2.711, -8.205, 1.454, 0.144, 0.591, trim, 5)
      } else {
        b.box(u, 1.983, -8.098, pane + 0.075, 1.39, 0.236, dark, 5)
        b.box(u, 1.98, -8.239, pane - 0.09, 1.21, 0.033, 0x24282a, 4)
        for (let j = -2; j <= 2; j++) b.box(u + j * pane * 0.15, 1.98, -8.285, 0.031, 1.24, 0.054, iron)
      }
      for (let j = 0; j < stories; j++) {
        let v = 5.31 + j * 2.956
        b.box(u, v, -8.065, pane + 0.24, 1.82, 0.167, rear, 5)
        b.box(u, v, -8.163, pane, 1.667, 0.064, 0x25262a, windowKind())
        b.box(u, v - 0.91, -8.22, pane + 0.298, 0.167, 0.41, trim, 5)
        b.box(u, v + 0.804, -8.22, pane + 0.09, 0.099, 0.21, dark, 5)
        b.box(u, v + 0.229, -8.205, pane, 0.061, 0.049, frame)
        b.box(u, v, -8.213, 0.046, 1.604, 0.058, frame)
      }
    }
    b.tube([edge - 0.288, 0.413, -8.205], [edge - 0.288, H, -8.205], 0.081, 0.073, iron, 8, 6)
    for (let j = 0; j < stories + 1; j++)
      b.box(edge - 0.288, 1.161 + 2.975 * j, -8.207, 0.209, 0.112, 0.201, dark, 8)
    for (let s of [-1, 1]) {
      b.box(s * (edge + 0.041), 0.573, -4, 0.116, 0.845, 7.971, dark, 5)
      b.box(s * (edge + 0.046), 3.892, -4, 0.152, 0.191, 7.982, trim, 5)
      for (let j = 0; j < stories; j++) {
        let y = 5.326 + 2.956 * j
        for (let z of [-2.16, -5.856]) {
          b.box(s * (edge + 0.022), y, z, 0.114, 1.86, 1.566, dark, 5)
          b.box(s * (edge + 0.1), y, z, 0.066, 1.68, 1.404, 0x222727, windowKind())
          b.box(s * (edge + 0.139), y, z, 0.035, 1.679, 0.046, frame)
          b.box(s * (edge + 0.14), y + 0.227, z, 0.05, 0.062, 1.404, frame)
          b.box(s * (edge + 0.136), y - 0.903, z, 0.376, 0.121, 1.682, trim, 5)
        }
      }
    }
  }
  function roofDetail(b, y, unit) {
    if (w < 1.85) return
    b.box(0, y + 0.012, -4, w - 0.147, 0.041, 7.86, 0x736d64, 26)
    for (let i of [0, -7.974]) {
      b.box(0, y + 0.142, i, w, 0.276, 0.178, tone(c, 0.8), 5)
      b.box(0, y + 0.296, i, w + 0.05, 0.069, 0.254, trim, 5)
    }
    for (let i of [-1, 1]) {
      b.box(i * (edge - 0.084), y + 0.149, -3.998, 0.17, 0.281, 7.949, tone(c, 0.91), 5)
      b.box(i * (edge - 0.084), y + 0.296, -3.998, 0.239, 0.068, 7.982, trim, 5)
    }
    if (!unit || w < 3.3) return
    let u = -edge + 0.984 + (seed % 5) * 0.16
    b.box(u, y + 0.099, -2.851, 1.514, 0.137, 1.932, 0x3c3b38, 5)
    b.box(u, y + 0.412, -2.851, 1.337, 0.564, 1.719, 0x8b8a82, 5)
    b.box(u, y + 0.69, -2.851, 1.394, 0.077, 1.777, 0xaaa99f, 8)
    b.tube([u, y + 0.72, -2.684], [u, y + 0.754, -2.684], 0.536, 0.51, 0x38393b, 0, 10)
    b.tube([u, y + 0.753, -2.684], [u, y + 0.797, -2.684], 0.129, 0.126, 0x888a86, 8, 8)
    for (let j = -3; j <= 3; j++)
      b.box(u + 0.118 * j, y + 0.772, -2.684, 0.033, 0.026, 0.99 - 0.03 * j * j, 0x8b8b85, 8)
    for (let j = 0; j < 5; j++) b.box(u, y + 0.222 + j * 0.082, -1.988, 1.188, 0.046, 0.047, 0x3b3938)
    b.box(u + 0.912, y + 0.086, -5.776, 0.098, 0.086, 4.202, 0x42403e, 8)
    b.box(u + 0.756, y + 0.086, -3.716, 0.382, 0.086, 0.096, 0x42403e, 8)
  }
  roofDetail(b, H, true)
  const model = b.done(o.root)
  model.position.set(x, 0, z)
  model.rotation.y = -atan2(uz, ux)
  // A real lower roof keeps foreground architecture from obscuring the road.
  const low = new Build()
  low.box(0, 0.481, -4, w, 0.673, 8, tone(base, 0.695), 5)
  low.box(0, 0.862, -0.11, w, 0.204, 0.293, trim, 5)
  low.box(0, 0.77, -0.05, w, 0.202, 0.346, base, 5)
  for (let s of [-1, 1]) low.box(s * (w / 2 - 0.09), 0.87, -3.93, 0.18, 0.193, 7.8, base, 5)
  if (w > 5 && seed % 3 > 0)
    for (let j = 0; j < 3; j++) {
      let u = (j - 1) * 1.2
      low.box(u, 0.998, -2.052, 1.039, 0.38, 1.435, 0x52514e, 5)
      low.box(u, 1.216, -2.052, 0.817, 0.063, 1.215, 0x384049, 4)
      low.box(u, 1.257, -2.052, 0.042, 0.052, 1.237, 0x6a6662, 8)
    }
  roofDetail(low, 0.816, w < 8 || seed % 3 === 0)
  const deck = low.done(o.root)
  deck.layers.set(3)
  deck.position.copy(model.position)
  deck.rotation.y = model.rotation.y
  // Follow the angle bisectors into the lot. Rear corners must never extend across the other street.
  if (startMiter || endMiter) {
    let limit = 8
    if (startMiter > endMiter) limit = min(limit, (0.98 * w) / (startMiter - endMiter))
    for (let d = 0.24; d < limit; d += 0.42) {
      let unsafe = false
      for (let j of [0, 0.5, 1]) {
        let u = mix(-edge + startMiter * d, edge + endMiter * d, j)
        let X = x + u * ux + d * uz,
          Z = z + u * uz - d * ux
        if (roads.some((rr) => dist(rr, X, Z) < rr.w + 2.91)) {
          unsafe = true
          break
        }
      }
      if (unsafe) {
        limit = max(0.21, d - 0.42)
        break
      }
    }
    for (let m of [model, deck]) {
      let pos = m.geometry.attributes.position
      for (let i = 0; i < pos.count; i++) {
        let u = pos.getX(i),
          depth = -pos.getZ(i)
        if (depth <= 0) continue
        depth = min(limit, depth * max(0.11, limit / 8))
        let shift = mix(startMiter, endMiter, clamp(0.5 + u / w)) * depth
        pos.setX(i, u + shift)
        pos.setZ(i, -depth)
      }
      m.geometry.computeBoundingSphere()
    }
  }
  let attendant = null
  if (counter) {
    attendant = person(19, model)
    attendant.root.traverse((part) => {
      part.userData.shared = true
    })
    attendant.location = cell * 1.5 - edge - 0.087
    attendant.hips.visible = false
  }
  const emitters = []
  if (shop) {
    const count = w > 8.5 ? 2 : 1
    for (let i = 0; i < count; i++) {
      let u = (i - (count - 1) * 0.5) * w * 0.447
      emitters.push({
        x: x + u * ux - uz * 0.933,
        y: 2.68,
        z: z + u * uz + ux * 0.933,
        color: warm ? (windward ? [1.27, 0.805, 0.46] : [1.02, 0.636, 0.342]) : [0.435, 0.804, 0.994],
        radius: 6.65,
      })
    }
  }
  o.lots.push({ model, deck, x, z, ux, uz, w, H, attendant, emitters })
}
// A recessed service window, a counter with a register, and a rack of folded papers.
function kiosk(b, x, g, c) {
  let w = min(2.18, g - 0.09)
  b.box(x, 1.469, 0.314, w + 0.127, 2.235, 0.162, tone(c, 0.85), 5)
  b.box(x, 1.711, 0.391, w, 1.213, 0.039, 0x352d27)
  b.box(x, 0.774, 0.448, w, 0.735, 0.335, tone(c, 0.96), 5)
  b.box(x, 1.134, 0.551, w + 0.149, 0.08, 0.638, 0xaba18d, 8)
  for (let i = 0; i < 6; i++) b.box(x + ((i - 2.5) * w) / 6, 0.779, 0.614, 0.022, 0.596, 0.033, tone(c, 0.66))
  for (let j = 0; j < 3; j++) {
    b.box(x, 2.339 + 0.071 * j, 0.421, w, 0.051, 0.081, 0x4d4237, 5)
    b.box(x, 1.532 + 0.275 * j, 0.418, w - 0.09, 0.047, 0.036, 0x55493e)
    for (let i = 0; i < 5; i++) {
      let col = [0x44352a, 0x50483f, 0x693831, 0x514634, 0x7d6a56][(j * 3 + i) % 5]
      b.box(x + w * (i - 2) * 0.166, 1.678 + 0.27 * j, 0.421, 0.216, 0.245, 0.028, col, 5)
    }
  }
  b.box(x - 0.552, 1.235, 0.564, 0.441, 0.117, 0.276, 0x7e7e70, 5)
  b.box(x - 0.557, 1.326, 0.515, 0.333, 0.168, 0.181, 0xa29985, 5)
  b.box(x - 0.553, 1.356, 0.614, 0.233, 0.059, 0.018, 0x3d443f)
  for (let i = 0; i < 6; i++)
    b.box(x + 0.24 + i * 0.017, 1.19 + 0.029 * i, 0.561, 0.354, 0.022, 0.294, i % 2 ? 0xd0c6ac : 0xafa896, 5)
  b.box(x + w * 0.408, 1.581, 0.468, 0.307, 0.379, 0.036, 0xba4c2f, 5)
  lettering(b, 'CASH', x + w * 0.408, 1.664, 0.49, 0.269, 0.081, 0x4a2e20)
  lettering(b, 'ONLY', x + w * 0.408, 1.532, 0.49, 0.253, 0.081, 0x4a2e20)
  let X = x + w * 0.5 + 0.253
  b.box(X, 0.719, 0.578, 0.69, 1.14, 0.368, 0x493f36, 5)
  b.box(X, 1.199, 0.777, 0.62, 0.124, 0.047, 0xb3aa96)
  for (let j = 0; j < 3; j++) {
    let y = 0.294 + j * 0.281
    b.box(X, y, 0.793, 0.698, 0.045, 0.204, c, 8)
    b.box(X, y + 0.133, 0.811, 0.544, 0.215, 0.117, 0xb6ac97, 5)
    b.box(X, y + 0.19, 0.871, 0.448, 0.046, 0.01, 0x46403a)
    b.box(X, y + 0.082, 0.86, 0.643, 0.029, 0.121, c, 8)
    b.box(X - 0.104, y + 0.138, 0.872, 0.233, 0.029, 0.012, 0x7f7068)
  }
  for (let i = 0; i < 2; i++) {
    let xx = x - 0.816 + i * 0.136,
      y = 0.301 + i * 0.284
    b.box(xx, y, 0.889, 0.384, 0.292, 0.371, 0xa16b40, 5)
    b.box(xx, y + 0.132, 0.889, 0.41, 0.052, 0.392, 0xb67b4a, 5)
    b.box(xx, y, 1.078, 0.178, 0.092, 0.016, 0x804732)
  }
}
const chrome = 0xb3aa98
function propGeo(type, seed, name) {
  let r = rng(seed),
    b = new Build(),
    c = 0x373634
  if (type === 'light' || type === 'signal') {
    let traffic = type === 'signal',
      color = traffic ? 0xb98f26 : 0x393735,
      h = traffic ? 4.368 : 4.83
    b.tube([0, 0.145, 0], [0, 0.422, 0], 0.166, 0.133, color, 0, 8)
    b.tube([0, 0.301, 0], [0, h, 0], 0.091, 0.064, color, 8, 7)
    if (traffic) {
      for (let s of [-1, 1]) {
        b.origin(0, 0, 0, s, 0)
        b.box(0.292, 3.855, 0, 0.494, 0.062, 0.113, color)
        b.box(0.399, 3.889, 0, 0.353, 0.846, 0.333, 0xd2a636)
        b.box(0.399, 3.889, 0.17, 0.276, 0.76, 0.062, 0x342b1f)
        for (let i = 0; i < 3; i++) {
          let y = 4.14 - i * 0.251
          b.tube([0.399, y, 0.181], [0.399, y, 0.245], 0.113, 0.096, 0x262321)
          let col = i == 0 ? 0xeb4421 : i == 1 ? 0x725013 : 0x45b578,
            u = (seed % 2) * 0.5 + i * 0.25
          b.q(
            [0.325, y - 0.077, 0.248, u, 0],
            [0.473, y - 0.077, 0.248, u, 0],
            [0.473, y + 0.077, 0.248, u, 0],
            [0.325, y + 0.077, 0.248, u, 0],
            col,
            i === 1 ? 0 : 16,
          )
        }
      }
      b.origin()
      b.box(0, 4.557, 0, 2.001, 0.323, 0.092, 0x23465b)
      for (let side of [-1, 1]) lettering(b, name, 0, 4.562, side * 0.047, 1.881, 0.194, 0xe9e5dc, side)
    }
    // Bent steel arm and a shallow cobra-head housing. The working light sits inside the lens.
    const steel = traffic ? 0x665d46 : 0x626365
    b.tube([0, h - 0.14, 0], [0, 5.664, 0], 0.074, 0.063, steel, 8, 7)
    b.tube([0, 5.644, 0], [0, 6.094, 0.367], 0.067, 0.064, steel, 8, 7)
    b.tube([0, 6.094, 0.357], [0, 6.328, 1.042], 0.067, 0.057, steel, 8, 7)
    b.tube([0, 6.328, 1.042], [0, 6.363, 2.243], 0.058, 0.047, steel, 8, 7)
    b.tube([0, 6.35, 2.36], [0, 6.454, 2.36], 0.274, 0.164, 0x5c5e60, 8, 8, 1.62)
    b.tube([0, 6.248, 2.36], [0, 6.36, 2.36], 0.273, 0.277, 0x888781, 8, 8, 1.622)
    b.tube([0, 6.049, 2.36], [0, 6.261, 2.36], 0.193, 0.272, 0xffd196, seed % 8 === 2 ? 39 : 31, 8, 1.676)
    b.tube([0, 5.37, 0], [0, 6.313, 1.234], 0.026, 0.026, steel, 8, 5)
  } else if (type === 'hydrant') {
    let red = 0xa54120
    b.tube([0, 0.147, 0], [0, 0.817, 0], 0.136, 0.122, red, 0, 9)
    for (let y of [0.215, 0.646, 0.778])
      b.tube([0, y, 0], [0, y + 0.052, 0], 0.17, 0.166, tone(red, 0.85), 0, 9)
    b.tube([0, 0.806, 0], [0, 0.895, 0], 0.154, 0.061, red, 0, 9)
    b.tube([-0.239, 0.539, 0], [0.239, 0.539, 0], 0.083, 0.083, red)
    b.tube([0, 0.474, 0], [0, 0.474, 0.207], 0.108, 0.113, tone(red, 0.77))
    b.tube([0, 0.892, 0], [0, 0.947, 0], 0.051, 0.051, tone(red, 0.73), 5, 5)
    b.tube([0, 0.474, 0.203], [0, 0.474, 0.243], 0.064, 0.057, tone(red, 1.21), 5, 6)
    for (let s of [-1, 1])
      b.tube([s * 0.21, 0.539, 0], [s * 0.255, 0.539, 0], 0.064, 0.059, tone(red, 0.82), 5, 6)
  } else if (type === 'bin') {
    b.tube([0, 0.15, 0], [0, 1.023, 0], 0.25, 0.328, 0x282928, 0, 8)
    b.tube([0, 1.024, 0], [0, 1.058, 0], 0.329, 0.326, 0x414140, 0, 8)
    b.tube([0, 1.058, 0], [0, 1.061, 0], 0.294, 0.294, 0x101111, 0, 8)
  } else if (type === 'paper') {
    c = pick(r, [0x255655, 0x9a632d, 0x384751, 0x813928])
    b.box(0, 0.512, 0, 0.486, 0.672, 0.379, c)
    b.box(0, 1.037, 0, 0.618, 0.564, 0.509, c)
    b.box(0, 1.047, 0.259, 0.51, 0.374, 0.051, 0x353838)
    b.box(0, 1.02, 0.29, 0.376, 0.211, 0.018, 0x939084)
    b.box(0, 1.324, 0, 0.671, 0.071, 0.559, tone(c, 1.23))
    b.box(0, 1.166, 0.291, 0.436, 0.048, 0.031, 0xb1afa8)
    b.box(0, 1.078, 0.302, 0.313, 0.029, 0.012, 0x514945)
    b.box(-0.112, 1.009, 0.302, 0.084, 0.069, 0.012, 0x504d46)
    b.box(0, 0.84, 0.298, 0.36, 0.027, 0.092, 0x606562, 8)
    b.box(0, 0.231, 0, 0.536, 0.149, 0.455, tone(c, 0.7), 5)
  } else if (type === 'tree') {
    b.tube([0, 0.15, 0], [0, 2.706, 0], 0.198, 0.135, 0x56432f)
    b.box(0, 0.243, 0, 0.87, 0.213, 0.93, 0x686459, 5)
    b.box(0, 0.353, 0, 0.704, 0.047, 0.796, 0x362e21)
    b.tube([0, 1.794, 0], [0, 3.241, 0], 0.537, 1.349, 0x4f543c, 6, 7, 0.929)
    b.tube([0, 3.241, 0], [0.113, 4.913, 0.026], 1.347, 0.281, 0x676c4d, 6, 7, 0.931)
  } else if (type === 'palm') {
    let h = 4.84 + r() * 2.44
    b.tube([0, 0.143, 0], [0.127, h, 0], 0.175, 0.117, 0x70533e, 22, 8)
    b.tube([0, 0.15, 0], [0.017, 0.619, 0], 0.257, 0.159, 0x594331, 22, 8)
    b.tube([0, 0.151, 0], [0, 0.161, 0], 0.386, 0.368, 0x534839, 5, 8)
    for (let i = 0; i < 14; i++) {
      let y = h - i * 0.114
      b.tube([0.127, y, 0], [0.122, y - 0.113, 0], 0.191 - i * 0.003, 0.143, 0x593d26, 0, 6)
    }
    for (let i = 0; i < 18; i++) {
      let a = i * 2.4,
        L = 1.8 + r() * 1.175,
        d = i < 9 ? 0.987 : i < 15 ? 0.28 : -0.201
      b.origin(0.13, h, 0, cos(a), sin(a))
      let p = (t, j = 0) => [
        t * L,
        (1.563 - d) * sin(t * 2.64) - d * t - 0.194 * abs(j),
        j * 0.303 * sin(PI * t),
      ]
      let leaf = pick(r, [0x5a623a, 0x54592f, 0x494f2f, 0x777546])
      for (let j = 0; j < 11; j++)
        for (let s of [-1, 1]) {
          let tip = p((j + 0.78) / 11, s * 1.16)
          tip[0] += 0.157 + 0.089 * r()
          tip[1] -= 0.145 + 0.108 * r()
          b.q(
            p(j / 11),
            p((j + 1) / 11),
            tip,
            p(j / 11, s * 0.727),
            tone(leaf, 0.847 + r() * 0.268),
            6,
            1.108,
            0.753,
          )
        }
    }
  }
  return b.geo()
}
function prop(o, type, x, z, ux, uz, idx, seed, name = '') {
  let id = o.id * 100 + idx
  if (smashed.has(id)) return

  let key = type + (type === 'signal' ? name + (seed % 8) : seed % 8)
  if (!cache.has(key)) cache.set(key, propGeo(type, seed, name))
  let p = mesh(cache.get(key), o.root)
  p.userData.shared = true
  p.position.set(x, 0, z)
  p.rotation.y = -atan2(uz, ux)
  const light =
    type === 'light' || type === 'signal'
      ? {
          x: x - uz * 2.36,
          y: 6.133,
          z: z + ux * 2.36,
          radius: 13.41,
          color:
            seed % 8 === 2
              ? [0.954, 1.158, 1.34]
              : seed % 3 === 0
                ? [1.735, 1.069, 0.513]
                : [1.72, 1.241, 0.723],
        }
      : null
  o.props.push({ x, z, type, id, model: p, broken: false, base: p.rotation.y, light })
}
function side(e, t, o) {
  const { x, z, len, ux, uz, left, right, wide } = e,
    n = Math.ceil(len / 15.8),
    h = wide ? 4.47 : 1.17,
    r = rng((e.id * 3913 + t * 73199) ^ 123456)
  const b = new Build().origin(x, 0, z, ux, uz),
    p = (d, k, y) => {
      let u = mix(left * d, len + right * d, k / n)
      return [u, y, -d, u + e.u, d]
    }
  let curb = pick(r, [0x93918d, 0x81817d, 0x959389, 0x908e85])
  for (let [a, l, D, Y, C, K] of [
    [-0.338, 0.007, 0, 0.011, 0x746f68, 23],
    [0, -0.06, 0, 0.15, 0x696864, 5],
    [0, 0.15, 0.218, 0.157, curb, 23],
    [0.218, 0.157, 0.243, 0.149, 0x4b4440, 0],
    [0.243, 0.149, h + 0.33, 0.15, walk, 2],
  ]) {
    b.q(p(a, t, l), p(a, t + 1, l), p(D, t + 1, Y), p(D, t, Y), C, K)
  }
  if (wide) {
    let stop = left > right ? min(16, len / (left - right)) : 16
    if (stop > h + 0.29)
      b.q(
        p(h + 0.29, t, 0.131),
        p(h + 0.29, t + 1, 0.131),
        p(stop, t + 1, 0.113),
        p(stop, t, 0.113),
        0x494845,
        5,
      )
  }
  b.done(o.root)
  let u0 = p(h, t, 0)[0],
    u1 = p(h, t + 1, 0)[0],
    mid = (u0 + u1) / 2,
    w = u1 - u0
  let X = x + ux * mid + uz * h,
    Z = z + uz * mid - ux * h
  let alongRd = closest(x + ux * mid, z + uz * mid),
    major = alongRd && alongRd.w >= 6
  let coast = alongRd && alongRd.name.includes('Ocean Front') && uz < 0
  let park = alongRd && alongRd.name === 'Ocean Ave' && X < -1680 && uz < 0
  let nearSea = X < -400 || (abs(X - Z * 0.665) < 1150 && X < 2300)
  let palms = nearSea && (major || r() < 0.73)
  let garden = nearSea && !coast && !park && (e.id * 37 + t * 3) % 9 < 2 && hypot(X - 28.61, Z + 18.59) > 2
  if (wide && w > 0.36) {
    let hill = Z < -13700 && X < 19900
    if (!hill && !coast && !park && !garden)
      building(
        o,
        e.id * 2037 + t * 25073,
        X,
        Z,
        ux,
        uz,
        w + 0.039,
        major,
        coast,
        t === 0 ? left : 0,
        t === n - 1 ? right : 0,
      )
    else {
      let v = new Build()
      v.box(0, 0.171, -7, w, 0.14, 14, coast ? 0xc0a77c : 0x707147, 5)
      if (garden) {
        // Low stucco courtyard, terracotta caps, hedge and planted fan palms.
        v.box(0, 0.244, -2.8, w, 0.127, 5.6, 0x727044, 5)
        v.box(0, 0.67, 0, w, 1.05, 0.32, 0xb6a289, 5)
        v.box(0, 1.21, 0, w, 0.11, 0.412, 0x9d6f55, 5)
        for (let s of [-1, 1]) {
          v.box(s * (w * 0.5 - 0.19), 0.86, 0, 0.41, 1.43, 0.46, 0xd0bda3, 5)
          v.box(s * (w * 0.5 - 0.19), 1.61, 0, 0.495, 0.119, 0.512, 0x955d44, 5)
        }
        for (let j = -w / 2 + 0.49; j < w / 2; j += 1.12) {
          let ht = 1.19 + 0.89 * r()
          v.tube([j, 0.24, -0.919], [j, ht * 0.87, -0.88], 0.69, 0.822, 0x465038, 6, 6)
          v.tube([j, ht * 0.87, -0.88], [j, ht, -0.88], 0.822, 0.456, 0x687144, 6, 6)
        }
        if (w > 4.9) prop(o, 'palm', X + uz * 2, Z - ux * 2, ux, uz, 5, e.id + t)
        v.box(0, 1.97, -5.86, w, 3.74, 3.6, 0xc0ac8d, 5)
        v.box(0, 3.81, -5.86, w, 0.278, 4.18, 0x8f5a44, 5)
        for (let j = -w / 2 + 1; j < w / 2 - 0.49; j += 2.74) {
          v.box(j, 2.26, -4.01, 1.21, 1.67, 0.17, 0x3d3936, 4)
          v.box(j, 2.88, -3.9, 1.32, 0.052, 0.124, 0xb1a38a, 5)
        }
      } else if (park || coast) {
        for (let j = -w / 2; j < w / 2; j += 1.91) v.box(j, 0.666, 0, 0.097, 1.126, 0.107, 0xb9b2a3, 5)
        for (let y of [0.53, 1.062]) v.box(0, y, 0, w, 0.086, 0.085, 0xb9b2a3, 5)
        if (park) {
          v.box(0, 0.232, -3, w, 0.042, 1.672, 0xb5ad95, 5)
          for (let j = -w / 2 + 1; j < w / 2; j += 3.3)
            v.tube([j, 0.12, -5], [j, 1.14, -5], 1.51, 1.2, 0x636441, 6, 7)
        }
      }
      if (coast) v.box(0, 0.18, -17, w, 0.11, 7, 0x486571, 14)
      else if (!park && !garden) v.tube([0, 0, -9], [0, 5.8, -10], 9, 4.36, 0x625e41, 6, 7)
      let obj = v.done(o.root)
      obj.position.set(X, 0, Z)
      obj.rotation.y = -atan2(uz, ux)
    }
    o.walls.push({ x: X - ux * w * 0.5, z: Z - uz * w * 0.5, ux, uz, len: w, dx: ux * w, dz: uz * w })
  }
  if (w < 2.7 || !wide) return
  if (hypot(X - 28.61, Z + 18.59) < 0.12) {
    // A few customers wait at the cafe window and at the corner.
    for (let [j, [pos, depth, yaw, style]] of [
      [-1.58, 1.37, 3.05, 9],
      [-3.342, 1.53, 2.659, 11],
      [2.985, 3.06, -0.38, 0],
      [2.005, 2.89, -1.21, 2],
      [3.484, 2.127, -0.94, 6],
    ].entries()) {
      o.anchors.push({
        x: X + ux * pos - uz * depth,
        z: Z + uz * pos + ux * depth,
        u: ux,
        v: uz,
        id: o.id * 12 + 7 + j,
        dist: 2.65,
        waiting: true,
        heading: atan2(uz, ux) + PI + yaw,
        style,
      })
    }
  }
  let u = p(1, t, 0)[0],
    v = p(1, t + 1, 0)[0],
    D = v - u
  function at(pos, offset = 0.878) {
    return [x + ux * pos + uz * offset, z + uz * pos - ux * offset]
  }
  let hasSignal = t === 0 && major && len > 8
  if (D > 4.01) {
    prop(
      o,
      hasSignal
        ? 'signal'
        : palms || (nearSea && r() < 0.58)
          ? 'palm'
          : pick(r, major ? ['light', 'light', 'palm', 'tree', 'light'] : ['tree', 'palm', 'light', 'palm']),
      ...at(u + 1.099),
      ux,
      uz,
      1,
      e.id + t,
      alongRd?.name || '',
    )
    if (D > 7.4)
      prop(o, pick(r, ['bin', 'paper', 'hydrant', 'paper']), ...at(v - 1.451), ux, uz, 2, e.id * 58 + t)
    if ((palms && hasSignal && D > 6.8) || (D > 11 && r() < 0.62))
      prop(
        o,
        (palms && hasSignal) || (nearSea && r() < 0.47)
          ? 'palm'
          : pick(r, ['palm', 'bin', 'tree', 'hydrant']),
        ...at(u + D * 0.52),
        ux,
        uz,
        3,
        e.id + t * 5,
      )
  }
  // A separate row of working street lamps between the palms.
  if (D > 7.75 && !hasSignal && (palms || nearSea || (t + e.id) % 2 === 0) && !o.props.some((p) => p.light)) {
    let site = u + D * 0.743
    prop(o, 'light', ...at(site, 0.703), ux, uz, 4, e.id * 13 + t * 79)
  }
  if (D > 3) {
    let count = round(D * (major ? (nearSea ? 0.169 : 0.233) : 0.129) + r())
    for (let j = 0; j < count; j++) {
      let d = 1.6 + r() * 1.87,
        u2 = p(d, t, 0)[0],
        v2 = p(d, t + 1, 0)[0],
        y = at(mix(u2, v2, (j + r() * 0.67 + 0.11) / count), d)
      o.anchors.push({ x: y[0], z: y[1], u: ux, v: uz, id: o.id * 12 + j, dist: D / count })
    }
  }
}
function smooth(x) {
  x = clamp(x)
  return x * x * (3 - 2 * x)
}
// Continuous view corridor. Project the roof and facade along the line of sight;
// start fading several metres before the silhouette could cover the convertible.
export function mask(cx, cz, vx, vz, height, px, pz, t = 0, dt = 1 / 60, travel = 0) {
  beginCover()
  collectLights(px, pz, vx, vz)
  let slope = hypot(cx - px, cz - pz) / height
  let hx = sin(travel),
    hz = -cos(travel)
  for (let b of lots) {
    let dx = b.x - px,
      dz = b.z - pz
    let reach = b.H * slope
    let across = b.uz * vx - b.ux * vz,
      along = b.ux * vx + b.uz * vz
    let front = dx * vx + dz * vz
    let occlusion = 0
    // A trajectory and the two chase lanes are tested against the projected footprint.
    for (let k = -1; k <= 3; k++) {
      let x = dx - hx * k * 3.45,
        z = dz - hz * k * 3.45
      let u = x * b.ux + z * b.uz,
        v = x * b.uz - z * b.ux
      let q = clamp(-v * across - u * along, 0, reach)
      for (let j of [0, q, reach]) {
        let edge = max(0, abs(u + along * j) - b.w * 0.5)
        let side = max(0, abs(v + across * j + 3.9) - 4.1)
        let gap = hypot(edge, side)
        let zone = k === 0 ? 2.77 : 2.04
        occlusion = max(occlusion, smooth((zone + 4.39 - gap) / 4.39))
      }
    }
    // Keep high backs facing the camera from cutting across the approaching lane.
    let back = (cx - b.x) * b.uz - (cz - b.z) * b.ux
    let span = abs(along) * b.w * 0.5
    let lateral = abs((dx + b.uz * 4) * vz - (dz - b.ux * 4) * vx) - abs(across) * b.w * 0.5 - abs(along) * 4
    occlusion = max(
      occlusion,
      smooth((back + 3) / 9) * smooth((6 + span - front) / 10) * smooth((11.7 - lateral) / 6.4),
    )
    let target = 1 - smooth((occlusion - 0.109) / 0.627)
    let last = b.opacity ?? target
    let weight = target < last ? 10.7 : 5.6
    b.opacity = clamp(damp(last, target, weight, dt), last - dt * 4.65, last + dt * 3.24)
    coverage(b.model, b.opacity)
    b.deck.visible = b.opacity < 0.995
    let a = b.attendant
    if (a && b.opacity > 0.001) stride(a, a.location, 0.158, 0.506, PI, 0, 0, 0, 0, t + b.z)
  }
  for (let p of props) {
    if (p.type === 'sign') {
      let a = (px - p.x) * p.ux + (pz - p.z) * p.uz
      let side = abs((px - p.x) * p.uz - (pz - p.z) * p.ux)
      let top = a - slope * 4.68 * (vx * p.ux + vz * p.uz)
      let fade = smooth((6.8 - min(abs(a), abs(top))) / 3.72) * smooth((11.8 - side) / 5.39)
      p.opacity = damp(p.opacity ?? 1, 1 - 0.968 * fade, 10.5, dt)
      coverage(p.model, p.opacity)
      continue
    }
    if (p.broken || !['palm', 'tree', 'light', 'signal'].includes(p.type)) continue
    let dx = p.x - px,
      dz = p.z - pz,
      f = dx * vx + dz * vz,
      r = abs(dx * vz - dz * vx)
    let leaf = p.type === 'palm' || p.type === 'tree'
    let reach = leaf ? (p.type === 'palm' ? 5.89 : 3.33) : 6.29
    let screen = f + reach * slope
    let gap = hypot(r, screen * 0.75)
    let cover = smooth(((leaf ? 3.54 : 2.33) - gap) / (leaf ? 1.53 : 1.32))
    cover = max(cover, smooth((2.24 - r) / 1.76) * smooth((1.24 - f) / 1.93) * smooth((screen + 2.7) / 2.46))
    if (leaf) {
      // Allow the leading fronds to clear the bonnet at cruising speed.
      const lx = dx - 1.72 * hx,
        lz = dz - 1.72 * hz
      const gapAhead = hypot(lx * vz - lz * vx, (lx * vx + lz * vz + slope * (reach - 0.71)) * 0.76)
      cover = max(cover, smooth(((p.type === 'palm' ? 4.12 : 3.61) - gapAhead) / 1.73))
    }
    if (p.light) {
      // Include the overhang. Lead the car a short distance so a fast pass
      // has time to fade before the lamp reaches the windscreen.
      const ex = p.light.x - px,
        ez = p.light.z - pz
      for (const lead of [0, 1.57]) {
        const lx = ex - lead * hx,
          lz = ez - lead * hz
        const offset = hypot(lx * vz - lz * vx, (lx * vx + lz * vz + slope * 5.57) * 0.789)
        cover = max(cover, smooth((4.132 - offset) / 1.933))
      }
    }
    let target = 1 - cover
    p.opacity = damp(p.opacity ?? target, target, 13.13, dt)
    coverage(p.model, p.opacity)
  }
}

// Rank by influence on the visible corridor. The last slots transition to zero
// at the edge of the set, keeping distant changes from flickering at junctions.
const nearLights = []
function collectLights(x, z, vx, vz) {
  nearLights.length = 0
  const add = (source) => {
    const dx = source.x - x,
      dz = source.z - z
    let d = hypot(dx - vx * 4.45, dz - vz * 4.45)
    let score = d - source.radius * 0.72
    if (score < 31) {
      source.score = score
      nearLights.push(source)
    }
  }
  for (const p of props) if (p.light && !p.broken) add(p.light)
  for (const lot of lots) for (const source of lot.emitters) add(source)
  nearLights.sort((a, b) => a.score - b.score)
  const count = min(nearLights.length, uni.sources.value.length)
  let horizon = nearLights[count]?.score ?? 31
  for (let i = 0; i < count; i++) {
    const q = nearLights[i]
    uni.sources.value[i].set(q.x, q.y, q.z, q.radius)
    let w = smooth((horizon - q.score) / 4.28)
    uni.glow.value[i].set(q.color[0] * w, q.color[1] * w, q.color[2] * w)
  }
  uni.activeLamps.value = count
}

// Coordinates stay in integer decimetres. Most consecutive street endpoints are shared.
// The loop order is significant: its indices also seed storefronts and street furniture.
const fs = require('node:fs'),
  zlib = require('node:zlib')
module.exports = function pack(file) {
  const [names, roads, loops] = JSON.parse(fs.readFileSync(file, 'utf8'))
  const bytes = []
  function num(v) {
    if (!Number.isSafeInteger(v)) throw Error('City data must use integer units')
    v = ((v << 1) ^ (v >> 31)) >>> 0
    while (v >= 128) {
      bytes.push((v & 127) | 128)
      v >>>= 7
    }
    bytes.push(v)
  }
  const text = Buffer.from(JSON.stringify(names))
  num(text.length)
  for (const b of text) bytes.push(b)
  num(roads.length)
  let x = 0,
    z = 0
  function point(a, b) {
    num(a - x)
    num(b - z)
    x = a
    z = b
  }
  for (const [a, b, c, d, w, name] of roads) {
    if (a === c && b === d) throw Error('Empty street')
    point(a, b)
    point(c, d)
    num(w)
    num(name)
  }
  let count = 0,
    rings = []
  for (const row of loops) {
    const ring = []
    for (let j = 1; j < row.length; j += 2) {
      if (row[j] !== ring.at(-2) || row[j + 1] !== ring.at(-1)) ring.push(row[j], row[j + 1])
    }
    if (ring.length < 6) continue
    rings.push([row[0], ring])
    count += ring.length / 2
  }
  num(count)
  for (const [wide, ring] of rings) {
    num(ring.length + wide)
    for (let j = 0; j < ring.length; j += 2) point(ring[j], ring[j + 1])
  }
  return zlib.gzipSync(Buffer.from(bytes), { level: 9 }).toString('base64')
}

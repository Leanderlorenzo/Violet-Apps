// 8-bit logarithmic PCM. Decode each voice once, independent of browser codecs.
import compressed from './bank.json'
const contexts = new WeakMap()
const lut = Float32Array.from(
  { length: 256 },
  (_, i) => ((256 ** ((i & 127) / 127) - 1) / 255) * (i & 128 ? -1 : 1),
)
export function sample(ac, name) {
  let cache = contexts.get(ac)
  if (!cache) {
    cache = new Map()
    contexts.set(ac, cache)
  }
  if (cache.has(name)) return cache.get(name)
  const [rate, encoded] = compressed[name],
    data = atob(encoded)
  const b = ac.createBuffer(1, data.length, rate),
    x = b.getChannelData(0)
  for (let i = 0; i < data.length; i++) x[i] = lut[data.charCodeAt(i)]
  cache.set(name, b)
  return b
}

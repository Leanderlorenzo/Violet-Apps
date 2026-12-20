// One offline copy per release. After a standalone rebuild run
// node sound/pack.cjs [game-id ...] from the collection root.
const fs = require('node:fs')
const path = require('node:path')
const routes = require('./games.json')
const source = fs.readFileSync(path.join(__dirname, 'control.js'), 'utf8').trim()
const left = new Set([
  'ink-circuit',
  'inkfall',
  'night-shift',
  'night-shift-ink',
  'sunfall',
  'roadkill',
  'sunslip',
  'bare-knuckle',
  'the-hunted',
  'knights-of-buda',
  'sandwake',
  'sandwake-ink',
  'sandwake/ochre',
  'arrakis',
  'arrakis-ink',
])
const ink = new Set([
  'chess',
  'tic-tac-toe',
  'pairs',
  'meld',
  'ink-circuit',
  'roadkill',
  'violet-chess',
  'chesstable',
])
const toolbar = { breakwater: '#sound', 'fog-fight': '#sound', 'midnight-chess': '.night-mute' }
function control(id) {
  const dock =
    id === 'mad-max' ? 'main' : routes[id].includes('standalone') && id !== 'inkfall' ? '.os-app' : 'canvas'
  const attrs = {
    'violet-sound': id,
    inset: id === 'night-hunt' ? 12 : undefined,
    dock,
    slot: toolbar[id],
    left: left.has(id) ? '' : undefined,
    ink: ink.has(id) ? 'dark' : undefined,
    top: {
      'night-shift': 38,
      'night-shift-ink': 38,
      sunfall: 38,
      roadkill: 5,
      'knights-of-buda': 31,
      'night-hunt': 16,
      'dead-west': 9,
      'bare-knuckle': 4,
      'the-hunted': 4,
    }[id],
  }
  const settings = Object.entries(attrs)
    .filter(([, v]) => v !== undefined)
    .map(([k, v]) => 'data-' + k + '="' + v + '"')
    .join(' ')
  return '<script ' + settings + '>\n' + source + '\n</script>\n'
}
function prepare(id, html) {
  const open = html.indexOf('<script data-violet-sound=')
  if (open >= 0) {
    const end = html.indexOf('</script>', open)
    if (end < 0) throw Error('Truncated sound control: ' + id)
    html = html.slice(0, open) + html.slice(end + 10)
  }
  // Route final Web Audio connections through a gain per context. This also
  // covers the Three listener's disconnect calls without patching Web APIs.
  html = html.replace(
    /(\.(?:dis)?connect\()([\w$]+(?:\.[\w$]+)*)\.destination\)/g,
    '$1window.violetSound.output($2))',
  )
  if (
    !html.includes('violetSound.output(') ||
    (!routes[id].includes('standalone/') && html.includes('.destination)'))
  )
    throw Error('Check final mix for ' + id)
  const tag = html.indexOf('<script')
  if (tag < 0) throw Error('Missing script in ' + id)
  return html.slice(0, tag) + control(id) + html.slice(tag)
}
function pack(id) {
  const file = path.resolve(__dirname, '..', routes[id])
  const old = fs.readFileSync(file, 'utf8')
  const html = prepare(id, old)
  if (html !== old) fs.writeFileSync(file, html)
}
module.exports = { prepare, pack }
if (require.main === module) {
  const ids = process.argv.slice(2)
  for (const id of ids.length ? ids : Object.keys(routes)) pack(id)
}

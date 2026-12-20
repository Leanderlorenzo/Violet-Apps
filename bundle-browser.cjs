// Package the small browser-host games as self-contained HTML files.
// Run from the games root with Node.js and esbuild installed.
const fs = require('node:fs')
const path = require('node:path')
const { buildSync } = require('esbuild')
const { pack } = require('./sound/pack.cjs')
const entries = [
  'dead-west',
  'night-hunt',
  'chess',
  'midnight-chess',
  'meld',
  'pairs',
  'roadkill',
  'tic-tac-toe',
]
const read = (file) => fs.readFileSync(file, 'utf8')
const opts = {
  bundle: true,
  write: false,
  platform: 'browser',
  minify: true,
  format: 'iife',
  target: 'es2022',
}
const worker = buildSync({ ...opts, entryPoints: ['chess/chess-worker.js'] }).outputFiles[0].text
const workerURL = 'data:text/javascript;base64,' + Buffer.from(worker).toString('base64')
// A worker loaded from file:// cannot import a second local module.

for (const id of entries) {
  const folder = path.resolve(id)
  const source = read(path.join(folder, 'index.html'))
  const template = source
    .replace(/  <script data-violet-sound=[^>]+><\/script>\n/, '')
    .replace(
      /<link rel="stylesheet" href="([^"]+)">/g,
      (_, href) => '<style>' + read(path.resolve(folder, href)) + '</style>',
    )
  const entry = template.match(/<script type="module">([\s\S]+?)<\/script>/)[1]
  const js = buildSync({
    ...opts,
    stdin: { contents: entry, resolveDir: folder },
    format: 'esm',
  }).outputFiles[0].text.replace(
    /new URL\(["']\.\/chess-worker\.js["'],\s*import\.meta\.url\)/g,
    JSON.stringify(workerURL),
  )
  if (id.includes('chess') && !js.includes(workerURL)) throw new Error('Missing chess worker')
  const target = path.join(folder, 'standalone')
  fs.mkdirSync(target, { recursive: true })
  const code = js.replace(/<\/script/gi, '<\\/script')
  fs.writeFileSync(
    path.join(target, 'index.html'),
    template.replace(
      /<script type="module">[\s\S]*?<\/script>/,
      () => '<script type="module">' + code + '</script>',
    ),
  )
  pack(id)
}

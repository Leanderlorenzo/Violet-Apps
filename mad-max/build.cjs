const fs = require('node:fs')
const esbuild = require('esbuild')
const read = (file) => fs.readFileSync(file, 'utf8')
const { prepare } = require('../sound/pack.cjs')
const fixture = process.argv.includes('test')
const js = esbuild.buildSync({
  entryPoints: ['game.js'],
  bundle: true,
  minify: true,
  write: false,
  format: 'iife',
  target: 'es2022',
  define: { CROSSFIRE: 'true', DEBUG: String(fixture) },
}).outputFiles[0].text

const html = read('shell.html')
  .replace('/*ENGINE*/', () => js.replace(/<\/script/gi, '<\\/script'))
  .replace('@TYPEFACE@', () => fs.readFileSync('Mulholland.ttf').toString('base64'))
  .replace('LICENSES', () => read('NOTICES.txt'))

fs.mkdirSync('dist', { recursive: true })
fs.writeFileSync(fixture ? 'crossfire-test.html' : 'index.html', prepare('mad-max', html))

const fs = require('fs'),
  pack = require('./pack.cjs'),
  esbuild = require('esbuild')
const read = (f) => fs.readFileSync(f, 'utf8')
const data = pack('city.json')
for (const fork of [false, true]) {
  let js = esbuild.buildSync({
    entryPoints: ['game.js'],
    bundle: true,
    minify: true,
    write: false,
    format: 'iife',
    target: 'es2022',
    define: { CROSSFIRE: String(fork), DEBUG: process.argv.includes('test') ? 'true' : 'false' },
  }).outputFiles[0].text

  let html = read('shell.html')
    .replace('/*ENGINE*/', () => js.replace(/<\/script/gi, '<\\/script'))
    .replace('@TYPEFACE@', () => fs.readFileSync('Mulholland.ttf').toString('base64'))
    .replace('@CITY@', () => data)
    .replace('LICENSES', () => (fork ? read('NOTICES.txt') : read('node_modules/three/LICENSE')))
  fs.mkdirSync('./dist', { recursive: true })
  if (fork) {
    html = html
      .replace('</style>', () => read('stars.css') + '</style>')
      .replace('<title>Mulholland Drive', '<title>Mulholland Drive · Crossfire')
      .replace('</h1>', '</h1><div class="edition">Crossfire</div>')
      .replace(
        '</style>',
        '.edition {color:white;font-weight:400;line-height:1.1;font-size:clamp(17px,min(6cqw,5.2vh),52px);letter-spacing:.17em;padding-left:.17em;text-shadow:0 .08em .14em #020311;margin:.035em 0 .18em}</style>',
      )
      .replace('Drive. Tap', 'Drive, Crossfire. The passenger fires automatically. Tap')
  }
  const name = process.argv.includes('test')
    ? fork
      ? 'crossfire-test.html'
      : 'test.html'
    : fork
      ? './dist/Mulholland Drive - Crossfire.html'
      : './dist/Mulholland Drive - Classic.html'
  if (fork && !process.argv.includes('test')) {
    fs.writeFileSync('./dist/Violet.html', html)
    fs.writeFileSync('index.html', html)
  }
  fs.writeFileSync(name, html)
}

import {build} from 'esbuild'
import fs from 'node:fs'
import {Path} from 'three'

// Use the same hand as More Apps. The standalone archive carries the
// same pen module beside this script. Bundle only the caption's spines.
const {letteringPrint}=await import('./violet-script.mjs')
const caption=letteringPrint('Turn sideways',1).flatMap(letter=>letter.match(/M[^M]+/g)).map(line=>{
 const path=new Path()
 for(const [,op,args] of line.matchAll(/([MLQC])([^MLQC]+)/g)){
  const method={M:'moveTo',L:'lineTo',Q:'quadraticCurveTo',C:'bezierCurveTo'}[op]
  path[method](...args.trim().split(/\s+/).map(Number))
 }
 return path.getPoints(7).map(p=>[+(p.x-110).toFixed(2),+(41-p.y).toFixed(2)])
})
let prod=process.argv.includes('--release'),entry=process.argv[2]||'main'
const r=await build({entryPoints:['src/'+entry+'.js'],bundle:true,write:false,format:'iife',minify:prod,target:['es2020'],define:{TURN_CAPTION:JSON.stringify(caption),DEV:prod?'false':'true'},legalComments:'inline'})
const licenses=fs.readFileSync('licenses/MakeHuman.md','utf8')+'\n'+fs.readFileSync('licenses/MakeHuman-CC0.md','utf8')+'\n'+['three','@dimforge/rapier3d-compat'].map(name=>name+'\n'+fs.readFileSync('node_modules/'+name+'/LICENSE','utf8')).join('\n')
const html=`<!doctype html><html lang=en><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover,user-scalable=no"><title>Out of Office</title><style>*{margin:0;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none;touch-action:none}html{--top:env(safe-area-inset-top,0px);--side:env(safe-area-inset-left,0px);--right:env(safe-area-inset-right,0px);--safe:env(safe-area-inset-bottom,0px);overscroll-behavior:none}body{display:grid;place-items:center;width:100vw;height:100vh;overflow:hidden;background:#080908}canvas{display:block;width:100vw;height:100vh;cursor:none;touch-action:none}</style></head><body><!--${licenses}--><script>${r.outputFiles[0].text.replaceAll('</script','<\\/script')}</script></body></html>`
fs.writeFileSync(prod?'Violet.html':'test.html',html)

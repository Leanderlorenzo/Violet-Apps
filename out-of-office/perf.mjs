import {start} from './browser.mjs'
const [file='test.html',tag='new']=process.argv.slice(2)
const {page:p,browser}=await start(file,1440,860)
await p.waitForFunction(()=>!!window.test)
await p.waitForTimeout(600)
await p.screenshot({path:tag+'-idle.png'})
console.log('idle',await p.evaluate(()=>{let {calls,tri,geos}=test.status();return {calls,tri,geos}}))
console.log('play',await p.evaluate(async()=>{
 let d=[],first=performance.now(),t=first,j=0,tri=0,calls=0
 let steps=[[0,'KeyK'],[1720,'-KeyK'],[2600,'KeyS'],[2920,'-KeyS'],[3000,'KeyJ'],[4200,'-KeyJ'],[4370,'KeyK'],[6050,'-KeyK'],[6450,'KeyJ'],[7850,'-KeyJ'],[7950,'KeyK'],[9450,'-KeyK']]
 return await new Promise(resolve=>{
 function collect(n){
 if(n>t)d.push(n-t);t=n;let ms=n-first
 while(steps.length&&ms>=steps[0][0]){
 let code=steps.shift()[1];dispatchEvent(new KeyboardEvent(code.startsWith('-')?'keyup':'keydown',{code:code.replace('-','')}))}
 let s=test.status()
 j++;tri+=s.tri;calls+=s.calls
 if(ms<10400)return requestAnimationFrame(collect)
 d.sort((a,b)=>a-b)
 resolve({fps:+(d.length*1000/ms).toFixed(2),median:d[Math.floor(d.length*.5)],p95:d[Math.floor(d.length*.95)],long:d.filter(a=>a>50).length,tri:Math.round(tri/j),calls:Math.round(calls/j),hits:s.stats.hits,pieces:s.physics.pieces})
 }requestAnimationFrame(collect)})
}))
await browser.close()

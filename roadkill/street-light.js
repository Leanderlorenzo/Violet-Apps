// Cell animation, independent of the camera. Only the ink inside a beam
// exposes the drawing underneath it. Reuse one sheet for the entire run.
export function streetLights(c){
 const sheet=document.createElement('canvas')
 sheet.width=540;sheet.height=1200
 const g=sheet.getContext('2d')
 g.scale(1.5,1.5)
 const beams=[
  'M0 -2 Q43 -7 81 -20 L76 -16 L100 -21 Q108 -6 99 17 L91 14 L96 18 Q46 6 0 2Z',
  'M0 -2 L57 -12 L54 -9 Q84 -18 99 -19 Q106 -2 99 20 L81 14 L87 18 Q38 6 0 2Z',
  'M0 -2 L68 -15 L61 -11 L97 -22 Q108 -4 101 18 L72 13 L79 16 L0 2Z',
  'M0 -2 Q45 -8 90 -20 L83 -16 L99 -20 Q108 0 97 20 L91 16 L92 19 Q50 8 0 2Z',
  'M0 -2 L74 -16 L66 -12 L99 -20 Q109 -2 100 20 L77 13 L79 16 L0 2Z'
 ].map(d=>new Path2D(d))
 const glints=[
  'M-4-1L-9-3M0-5L1-9M4 0L12 1M1 4L-1 6',
  'M-3 2L-7 4M2-4L5-7M4 0L9-1M1 4L3 8',
  'M-4 0L-7 0M0-4L-1-7M4-1L15-2M2 4L3 6'
 ].map(d=>new Path2D(d))
 const streaks=[
  'M6 -3L40 -9M29 2L59 9M61 -14L74 -17',
  'M4 2L26 6M39 -8L65 -14M53 11L72 15',
  'M7 -3L23 -6M15 1L48 7M51 -11L82 -19'
 ].map(d=>new Path2D(d))
 // Five drawings for the spill of the headlamp. One solid core with
 // overlapping dry strokes outside it. Bake once at the longest throw.
 const tile=document.createElement('canvas')
 tile.width=116*4;tile.height=58*5*4
 const ink=tile.getContext('2d')
 ink.scale(4,4)
 const wash=ink.createLinearGradient(0,0,100,0)
 for(const [x,a] of [[0,1],[.13,.94],[.38,.65],[.63,.30],[.85,.065],[1,0]])wash.addColorStop(x,'rgba(255,218,119,'+a+')')
 let exposed=false
 function expose(){
  ink.fillStyle=ink.strokeStyle=wash
  ink.lineCap='round'
  for(let i=0;i<5;i++){
   ink.save();ink.translate(2,i*58+29)
   ink.globalAlpha=.91;ink.fill(beams[i])
   ink.save();ink.scale(.82,.53);ink.globalAlpha=.78;ink.fill(beams[(i+1)%5]);ink.restore()
   ink.globalAlpha=.48;ink.lineWidth=.92
   ink.stroke(streaks[i%3])
   ink.globalAlpha=.43;ink.scale(1,1.23)
   ink.stroke(streaks[(i+1)%3])
   ink.restore()
  }
  exposed=true
 }
 function finish(lights,dusk,painted,frame){
  if(!dusk)return
  if(!exposed)expose()
  g.clearRect(0,0,360,800)
  const evening=4*dusk*(1-dusk)
  if(painted){
   g.fillStyle='rgba(233,117,83,'+evening*.22+')'
   g.fillRect(0,0,360,800)
  }
  g.fillStyle=painted?'#04091c':'#060606'
  g.globalAlpha=.925*dusk
  g.fillRect(0,0,360,800)
  g.globalCompositeOperation='destination-out'
  for(const l of lights){
   if(l.kind==='walker')continue
   const torch=l.kind==='torch',i=(Math.floor(frame/2)+(l.phase||0)+(torch?3:0))%5
   g.save();g.translate(l.x,l.y);g.rotate(l.angle)
   g.scale(l.span/100,l.span/(torch?90:120))
   g.globalAlpha=1
   g.drawImage(tile,0,i*232,464,232,-2,-29,116,58)
   // A second, warm pass follows the exact same cel and fades into
   // the exposed paper. Leave unlit snow and traffic in shadow.
   g.globalCompositeOperation='source-over'
   g.globalAlpha=.42*dusk
   g.drawImage(tile,0,i*232,464,232,-2,-29,116,58)
   g.restore()
  }
  g.globalCompositeOperation='source-over';g.globalAlpha=1
  c.drawImage(sheet,0,0,360,800)
  c.save()
  c.strokeStyle=c.fillStyle='#ffeaad'
  for(const l of lights){
   if(l.kind==='walker'||l.x< -85||l.x>445||l.y< -85||l.y>885)continue
   c.save();c.translate(l.x,l.y);c.rotate(l.angle)
   c.globalAlpha=Math.min(1,dusk*1.55)
   c.beginPath();c.ellipse(0,0,2.2,3.1,0,0,6.29);c.fill()
   // Brief pencil flares at the actual lamp, in the same exposure as
   // its beam. The police lens and the locomotive have a different gait.
   c.globalAlpha=dusk*.85;c.lineWidth=1.02
   c.stroke(glints[(Math.floor(frame/3)+(l.phase||0))%3])
   c.globalAlpha=dusk*.47;c.lineWidth=.84
   c.stroke(streaks[(Math.floor(frame/2)+(l.phase||0))%3]);c.restore()
  }
  c.restore()
 }
 return {finish}
}

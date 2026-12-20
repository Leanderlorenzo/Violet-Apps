// Pen strokes instead of typeset outlines. Each entry has its own advance.
// Overshoots, doubled lines and open loops are intentional.
const lettering={
 A:[41,'M0 56Q9 23 19 0L36 55M4 36L34 30M18 3L23 10'],
 B:[38,'M6 2Q5 26 8 56M1 5C40-10 44 16 9 26C41 18 48 54 3 55'],
 C:[39,'M34 7Q25-6 12 7C-8 29 5 68 35 49'],
 D:[40,'M7 2L8 55M1 3C52-3 45 54 3 55M8 45L6 57'],
 E:[36,'M33 1L5 5L5 56L34 50M0 29L29 25M5 14L4 3'],
 G:[43,'M35 10C30-5 0 2 4 37C7 67 43 54 38 29L19 31M38 31L37 42'],
 H:[39,'M4 0L6 56M32 2L34 54M0 31L35 26'],
 I:[21,'M2 4L18 2M10 3L12 55M2 56L20 53'],
 K:[40,'M6 0L5 56M34-1L5 32L13 26L38 55M19 35L28 46'],
 L:[33,'M4 0Q3 28 6 55L33 51M7 56L14 54'],
 M:[49,'M2 54L6 2L22 36L39 1L45 56M22 34L27 22'],
 N:[41,'M5 55L4 2Q14 20 34 54L36-1M4 3L5 19'],
 O:[43,'M25 2C1-5-3 49 15 54C48 64 42 0 22 3L16 6'],
 P:[36,'M6 1L7 57M1 6C42-13 44 30 7 30M13 29L22 28'],
 R:[40,'M6-1Q4 25 7 56M0 5C40-10 39 21 6 27Q17 31 37 55M5 30L6 52'],
 S:[38,'M33 8C28-9-7 8 7 20C12 27 38 30 32 44Q24 63 1 51'],
 X:[39,'M0 1L35 56M34 0L1 56'],
 T:[37,'M0 5L37 0M16 4Q16 25 21 55'],
 U:[41,'M4 2C0 33 3 61 20 55Q36 53 36 1'],
 V:[40,'M2 3L17 56L37 0M16 46L17 54'],
 W:[55,'M1 3L12 55L26 17L39 54L52-1M13 50L17 42'],
 Y:[39,'M2 1L18 29L36 0M18 29L19 56'],
 0:[39,'M24 3C4-8-6 52 16 55C39 60 42 2 20 3'],
 1:[27,'M0 18L17 2L18 54M3 56L26 54'],
 2:[38,'M2 11C9-6 39-2 30 18Q26 31 3 55L36 52'],
 3:[38,'M3 7C38-11 39 17 12 24C42 16 45 63 1 52'],
 4:[39,'M21 1L1 38L38 34M28 15L28 56'],
 5:[36,'M34 1L6 3L5 25C47 8 39 66 1 51'],
 6:[39,'M30 0C7 9-11 59 18 55C43 53 35 14 7 33'],
 7:[36,'M1 5L34 2L12 55M9 30L31 28'],
 8:[38,'M13 26C50 0 7-8 5 11C2 25 39 26 32 45C24 69-18 49 18 23'],
 9:[38,'M34 22C7 57-6 10 15 3Q47-9 26 56'],
 ' ':[20,'']
}
const letters=new Map()
export function print(c,str,x,y,width,height,ink,weight=5,nib){
 const glyphs=Array.from(str,ch=>lettering[ch]||lettering[' '])
 const size=glyphs.reduce((n,[advance])=>n+advance+5,0)-5
 c.save();c.translate(x-width/2,y);c.scale(width/size,height/56)
 c.lineCap=c.lineJoin='round';c.strokeStyle=ink
 for(let i=0;i<glyphs.length;i++){
  const [advance,d]=glyphs[i]
  if(!letters.has(d))letters.set(d,new Path2D(d))
  c.save();c.translate(1,[1,-1,1.5,-.5,-1.5][i%5])
  c.rotate([-.065,.045,-.032,.03,-.03][i%5])
  c.lineWidth=weight*[1.05,1,.95,1.14,.92][i%5];c.stroke(nib?nib(d):letters.get(d))
  c.restore();c.translate(advance+5,0)
 }
 c.restore()
}
export function masthead(c,ink,nib){
 c.save();c.translate(178,109);c.rotate(-.066)
 c.lineJoin=c.lineCap='round';c.strokeStyle=ink;c.lineWidth=3.7
 // One continuous scribble under the title, with the pen lifted on the right.
 const underline='M-139 70Q-85 63 132 69L79 72M-110 74L-38 70M-145 30L-155 21M-143 42L-158 42M144 25L156 16M146 36L158 35'
 c.stroke(nib?nib(underline):new Path2D(underline))
 print(c,'ROADKILL',0,0,267,54,ink,nib?4.45:5.1,nib)
 if(nib){
  c.lineWidth=1.34
  c.stroke(nib('M-132 22L-132-2M-129 4Q-117-4-107 5M-94 16Q-99 30-92 43M-60 54L-54 31M-24 44L-23 58M22 23L21 3M62 58L75 55M81 38L82 54M114 38L115 55M-130 75Q-38 64 58 68M-144 45L-152 43'))
 }
 c.restore()
}
export function gameOver(){
 return '<canvas aria-hidden="true" width="616" height="392"></canvas>'
}
export function drawOver(panel,caught=false){
 const key=caught?'caught':'over'
 if(panel.dataset.printed===key)return
 panel.querySelector('h2').setAttribute('aria-label',caught?'Busted!':'Game over')
 const c=panel.querySelector('canvas').getContext('2d')
 c.setTransform(2,0,0,2,0,0);c.clearRect(0,0,308,196);c.translate(147,23);c.rotate(-.073)
 if(caught){
  print(c,'BUSTED',5,69,255,79,'white',6)
 }else{
  print(c,'GAME',0,0,208,67,'white',6.2)
  print(c,'OVER',4,82,214,68,'white',6.1)
  c.lineWidth=3.2;c.lineCap='round';c.strokeStyle='white'
  c.stroke(new Path2D('M-121 73L-143 65M-120 82L-139 91M122 71L142 59M123 84L141 90'))
 }
 const b=panel.querySelector('button canvas').getContext('2d')
 b.setTransform(2,0,0,2,0,0);b.clearRect(0,0,210,60)
 b.fillStyle='#fff'
 b.fill(new Path2D('M3 7L112 6L203 3L207 52L143 54L6 56Z'))
 print(b,'PLAY AGAIN',107,18,156,24,'#151515',5.7)
 panel.dataset.printed=key
}
export function replay(){return '<canvas aria-hidden="true" width="420" height="120"></canvas>'}
export function setSign(node,label){
 const text=String(label)
 if(node.textContent===text&&node.firstElementChild)return
 const value=document.createElement('span')
 value.textContent=text
 const sign=document.createElement('canvas')
 sign.className='vh-sign';sign.setAttribute('aria-hidden','true')
 node.replaceChildren(value,sign)
 paintSign(node)
}
export function paintSign(node){
 const text=node.textContent.toUpperCase(),hint=node.classList.contains('vh-hint')
 const board=node.querySelector('canvas')
 const w=hint?268:text.replace(' ','').length*19+12
 board.width=w*3;board.height=126
 const ctx=board.getContext('2d')
 ctx.scale(3,3)
 if(hint){
  print(ctx,text,w/2,6,w-35,22,'#141414',5.6)
  ctx.lineWidth=1.9;ctx.strokeStyle='#141414'
  ctx.stroke(new Path2D('M29 37Q105 33 241 35M55 39L79 36'))
 }else{
  print(ctx,text,w/2,6,w-11,29,'white',13)
  print(ctx,text,w/2,6,w-11,29,'#151515',7.3)
 }
}

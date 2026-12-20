import {signature,write,ice,red,coal,plate,ridgePlate,edition} from './lettering.js'
import {paper,line,stroke,clamp} from './ink.js'
import {puppet} from './widow.js'
import {names} from './game.js'
import {action,underline} from './buttons.js'
const soft='#c9c9c9'
function sound(c,on,x,y){
 if(window.violetSound)return
 c.save();c.translate(x,y);c.lineJoin='round'
 line(c,ice,1.9,-12,-3,-7,-3,-2,-8,-2,9,-7,4,-12,3,-12,-3)
 if(on){
   for(const r of [6,11]){
     c.beginPath();c.arc(0,0,r,-1.01,1.01);c.lineWidth=1.65;c.strokeStyle=ice;c.stroke()
   }
 }else{line(c,ice,1.65,3,-4,11,4);line(c,ice,1.65,3,4,11,-4)}
 c.restore()
}
function dark(c){
 c.fillStyle='#111';c.fillRect(0,0,360,800)
 c.save();c.globalAlpha=.44
 for(let i=0;i<4;i++){
   c.save();c.translate(0,i*200);if(i%2){c.translate(0,200);c.scale(1,-1)}
   c.drawImage(plate,0,0,1140,384,0,0,360,200);c.restore()
 }
 c.restore()
}
export function cover(){
 const sign=signature(),prints=new Map()
 const image=paper(380,800,2)
 let last=-1,previous
 return function print(c,w,time,down,best,on,g,still=false){
   // A mode change can happen between cels, including under reduced motion.
   // Keep the lettering clock running and reuse the cutouts on a return visit.
   const art=g.nightmare?'ridge':edition
   const moon=art==='moon',ridge=art==='ridge'
   const t=still?0:Math.floor(time*16)/16
   if(last!==t||previous!==art){
     if(!prints.has(art))prints.set(art,puppet(art,ridge?ridgePlate:plate))
     prints.get(art)(image,t)
     last=t;previous=art
   }
   c.save();c.translate(w*.5,0);c.scale(Math.min(w,390)/360,1);c.translate(-180,0)
   if(ridge)c.drawImage(image.canvas,-10,0,380,800)
   else if(moon){
     c.drawImage(image.canvas,-10,-52,380,800)
     c.save();c.translate(-10,1496);c.scale(1,-1);c.drawImage(image.canvas,0,-52,380,800);c.restore()
     const shade=c.createLinearGradient(0,531,0,800)
     shade.addColorStop(0,'#0000');shade.addColorStop(.36,'#000b');shade.addColorStop(.78,'#000e');shade.addColorStop(1,'#090909')
     c.fillStyle=shade;c.fillRect(0,531,360,269)
   }else{
     c.drawImage(image.canvas,-10,-72,380,740)
     for(let i=0;i<3;i++){
       c.save();c.translate(-10,668+i*54)
       if(i%2===0){c.translate(0,54);c.scale(1,-1)}
       c.drawImage(image.canvas,0,1484,760,116,0,0,380,54);c.restore()
     }
   }
   if(best>0)write(c,'BEST WAVE '+best,47,28,13,ice,68)
   sound(c,on,329,36)
   const clock=still?5:time
   if(moon)sign(c,180,165,227,clock)
   else if(ridge)sign(c,163,101,188,clock)
   else sign(c,180,94,184,clock)
   const current=g.nightmare?2:g.night?1:0
   const ink=ridge?coal:ice
   for(const [i,[s,x]] of [['DUSK',65],['NIGHT',158],['NIGHTMARE',269]].entries()){
     const selected=current===i
     c.save();c.translate(x,624)
     c.globalAlpha=selected||down===13+i?1:.63
     write(c,s,0,0,selected?24:19,ink,122,.096)
     if(selected)underline(c,18,s.length*13,ridge)
     c.restore()
   }
   action(c,180,694,'RIDE OUT',down===1,32,284,ridge)
   write(c,'DRAG TO RUN   /   RELEASE TO FIRE',180,754,14,ink,270,.119)
   c.restore()
 }
}

const descriptions=['HEAVY SINGLE','RAPID FIRE','LONG REACH','WIDE SPREAD','HEAVY BURST','ALTERNATING','SLOW TO MOVE','SWEEPING FIRE','BLAST RADIUS']
const perks=[
 ['FAST RELOAD','40% SHORTER RELOADS'],['MORE DAMAGE','26% MORE DAMAGE'],['HORSE','RIDE UNTIL HIT'],
 ['RAPID FIRE','25% LESS SHOT DELAY'],['PIERCE','HIT A SECOND FOE'],['HEAL','RESTORE TWO LIVES'],
 ['DOUBLE SHOT','FIRE TWO AT ONCE'],['LONG REACH','25% MORE RANGE'],['QUICK FEET','RUN 18% FASTER'],
 ['EXTRA LIFE','SURVIVE A FATAL HIT'],['HEAVY HITS','42% MORE DAMAGE'],['EXTRA AMMO','HOLD 50% MORE']
]
// Retain the inventory illustrations and perk emblems from the original
// game. Only the unlabelled regions of the Rust panel are transferred.
function engravings(g){
 const api=g.cast.api
 const ptr=api.panel(0,0,0,true)
 const d=new Uint8ClampedArray(api.memory.buffer,ptr,720*1600*4)
 const buf=document.createElement('canvas').getContext('2d',{willReadFrequently:true})
 buf.canvas.width=720;buf.canvas.height=1600
 buf.putImageData(new ImageData(d,720,1600),0,0)
 const items=[]
 const guns=g.mode==='rack'
 for(let i=0;i<(guns?names.length:3);i++){
   const w=guns?280:125,h=guns?122:148,x=guns?(i===8?360:192+336*(i%2)):150,y=guns?449+228*(i>>1):548+280*i
   const bytes=buf.getImageData(x-w/2|0,y-h/2,w,h)
   for(let k=0;k<bytes.data.length;k+=4){
     const a=bytes.data[k]
     bytes.data[k+3]=clamp((a-24)/219)*255
     bytes.data[k]=246;bytes.data[k+1]=240;bytes.data[k+2]=225
   }
   const s=paper(w,h)
   s.putImageData(bytes,0,0)
   if(guns)s.clearRect(0,0,22,21)
   items.push(s.canvas)
 }
 return items
}
export function menus(){
 let last,icons
 return (c,w,g,down,best,on)=>{
   c.save();c.translate(w/2,0);c.scale(Math.min(w,390)/360,1);c.translate(-180,0)
   dark(c)
   const label=(s,y,h,color=ice,span=313,x=180,gap=.088)=>write(c,s,x,y,h,color,span,gap)
   const rule=y=>stroke(c,'#82746d',33,y+1,327,y-.7,.64,.25)
   const heading=(s,y)=>{label(s,y,54,ice,281,180,.05)}
   sound(c,on,327,45)
   const stats=y=>label(g.dead+' DOWN    /    '+g.earned+' GOLD',y,17,soft)
   const mode=g.mode,key=g.serial+'-'+mode+'-'+g.wave
   if(last!==key&&['rack','pick'].includes(mode))icons=engravings(g)
   last=key
   if(mode==='pause'){
     heading('PAUSED',142);stats(207);rule(245)
     label(names[g.player.slot],282,21);action(c,180,330,'CHANGE GUN',down===4,25)
     label('PERKS',403,17,red)
     if(!g.perks.length)label('FIRST CHOICE AFTER THIS FIGHT',455,16,soft)
     g.perks.forEach((p,i)=>label(perks[p][0],439+29*i,21))
     action(c,180,611,'RESUME',down===9)
     action(c,180,695,'END RIDE',down===3,21,201)
   }else if(mode==='rack'){
     heading('CHANGE GUN',100);label('TAP TO EQUIP AND RESUME',155,15,soft);rule(182)
     icons.forEach((art,i)=>{
       const featured=i===8
       const x=featured?102:96+168*(i%2),y=featured?674:225+114*(i>>1),picked=g.player.slot===i
       c.save();c.translate(x,y)
       if(down===20+i)c.scale(.94,.94)
       c.drawImage(art,-60,-28,120,52)
       if(picked||down===20+i){
         action(c,featured?148:0,featured?-9:37,names[i],false,16,161)
       }else write(c,names[i],featured?148:0,featured?-9:37,19,ice,145)
       write(c,picked?'EQUIPPED':descriptions[i],featured?148:0,featured?16:62,12.4,picked?ice:soft,130)
       write(c,String(i+1),-66,-26,11,soft,10)
       c.restore()
     })
     rule(641);rule(710)
     action(c,180,748,g.returnTo==='pause'?'BACK':'RESUME',down===8,23,220)
   }else if(mode==='pick'){
     heading('PICK ONE',113)
     label('RIDE UPGRADE',167,16,soft)
     icons.forEach((art,i)=>{
       const y=275+140*i,[a,b]=perks[g.offer+i]
       rule(y-70)
       c.save();c.translate(180,y)
       if(down===10+i)c.scale(.975,.975)
       c.drawImage(art,-139,-37,62,74)
       action(c,21,-15,a,false,21,198)
       write(c,b,21,23,15,soft,164)
       line(c,red,2,128,-8,137,0,129,9)
       c.restore()
     })
     rule(625)
   }else{
     const won=mode==='won',hi=Math.max(30,best)
     heading(won?'DAWN':'FALLEN',90);stats(144)
     label('YOUR WAVE   '+g.wave,206,33);label('HIGH SCORE   /   WAVE '+hi,245,16,soft)
     rule(270)
     const board=[['LEANDER LORENZO',30],['WANDA DOG',27],['YOUR BEST',best]]
     board.sort((a,b)=>b[1]-a[1]).forEach(([name,wave],i)=>{
       const tint=name==='YOUR BEST'?red:ice,y=301+38*i
       label('0'+(i+1),y,15,soft,27,51)
       label(name,y,19,tint,161,149)
       label('WAVE '+wave,y,17,tint,76,283)
     })
     rule(409);action(c,180,472,won?'RIDE ON':'RIDE AGAIN',down===1,25)
     action(c,180,552,'TITLE',down===3,21,172)
     label('TWO HOUSE SCORES   /   YOUR BEST ON THIS DEVICE',632,12.8,soft)
   }
   c.restore()
 }
}

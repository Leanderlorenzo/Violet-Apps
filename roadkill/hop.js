import {tap} from '../taps.js'
import {follow} from './pursuit.js'
import {streetLights} from './street-light.js'
import {roadArt,develop} from './road-art.js'
import {gameOver,setSign,replay,drawOver,paintSign} from './hop-print.js'
import {edgeOffer} from './edge-offer.js'
// Roadkill. Coordinates are measured in tiles, time in seconds.
// Keep only the section of the town currently near the player.
const mod=(n,m)=>(n%m+m)%m
const pick=a=>a[Math.floor(Math.random()*a.length)]
export function hop(host,os){
 host.innerHTML='<section class="vh-hop"><canvas width="720" height="1600" tabindex="0" aria-label="Roadkill. Tap to cross or use WASD or the arrow keys."></canvas><header><span class="vh-wallet" aria-label="Collected coins"><svg viewBox="0 0 32 32" aria-hidden="true"><path d="M12 3Q29 1 29 16Q29 30 13 29M14 3C-1 3-1 30 14 29C30 28 28 3 14 3Z" fill="none"/><path d="M14 10Q15 15 19 16Q15 17 14 22Q13 17 9 16Q13 15 14 10Z"/></svg><b>0</b></span><strong aria-label="Distance">0</strong><small></small></header><div class="vh-hint"></div><div class="vh-end" hidden><h2 aria-label="Game over">'+gameOver()+'</h2><button aria-label="Restart Roadkill">'+replay()+'</button></div></section>'
 const get=q=>host.querySelector(q),canvas=get('canvas'),c=canvas.getContext('2d',{alpha:false}),counter=get('strong'),panel=get('.vh-end')
 let patrol,rows,cam,x,y,step,queued,best,score,time,frame,then,paused,down,stage,high=os.settings.hopBest||0
 let mods,active=false,wallet=os.settings.hopCoins||0,landed=-1
 let facing='back'
 let cover=true,crash=null,prize=null,coinAfter,elapsed=0
 let scene,painted,lastInput=0,lastDrawing=-1,lastMotion=-1,wash,started
 const upgrades={meadow:'Add color',cars:'Wilder cars',logs:'Better logs'}
 const hint=get('.vh-hint'),purse=get('.vh-wallet b')
 setSign(hint,matchMedia('(pointer:coarse)').matches?'Tap or swipe to start':'Tap or use WASD')
 const duration=.237
 const state=get('.vh-hop')
 const lights=[],prints=[]
 let clock=0,pursuit=0
 const reduced=matchMedia('(prefers-reduced-motion:reduce)').matches
 let night
 // The sky follows play time, independent of the impact slow motion.
 // Short retries share the same evening until the game is closed.
 function dusk(){
  const a=Math.max(0,Math.min(1,(clock-13)/23))
  return a*a*(3-2*a)
 }
 function upgrade(id,from){
  if(!Object.hasOwn(upgrades,id)||paused||mods.has(id)||!active)return
  paused=true;down=null;signal();cancelAnimationFrame(frame)
  os.set('hopMods',[...mods,id])
  resume()
 }
 const offer=edgeOffer(state,upgrade)
 const fromPower=e=>upgrade(e.detail)
 function tools(){
  // Keep the old storage key so installed players retain the color upgrade.
  const prior=mods
  mods=new Set(os.settings.hopMods)
  if(os.settings.holiday)mods.add('santa')
  // The art comparison link never changes a visitor's saved upgrades.
  if(globalThis.__hopMeadow)mods.add('meadow')
  if(cover&&!reduced&&prior&&!prior.has('meadow')&&mods.has('meadow')){
   wash=develop(canvas);started=elapsed
   state.setAttribute('data-wash','')
  }
  if(!scene||painted!==mods.has('meadow')){
   painted=mods.has('meadow');scene=roadArt(c,painted,reduced)
  }
  if(state.hasAttribute('data-meadow')!==!!painted){
   state.toggleAttribute('data-meadow',!!painted)
   for(const el of [purse,counter,get('small')])if(el.firstElementChild)paintSign(el)
  }
  lastDrawing=-1
  const next=painted?Object.keys(upgrades).filter(id=>!mods.has(id)):['meadow']
  offer.show(next.map(id=>({id,label:upgrades[id]})))
 }
 const rand=(a,b)=>a+Math.random()*(b-a)
 function add(type){
  let id=stage++,water=type==='river',rail=type==='train'
  const gap=rail?36:water?4.55:rand(6,8.1)
  const speed=pick([1,-1])*(rail?10:water?rand(.75,1.36):rand(1.2,2.15)+Math.min(1,id*.012))
  const trees=[]
  if(type==='grass'){
   for(let i=-10;i<=10;i++)if((Math.abs(i)>4&&Math.random()<.25)||(Math.abs(i)===3&&id>3&&Math.random()<.18))trees.push(i)
  }
  if(type==='grass'&&id%3===0)trees.push(id%2?4:-4)
  const coin=type==='grass'&&id>=coinAfter?(id===1?0:pick([-2,-1,0,1,2])):null
  if(coin!==null)coinAfter=id+pick([5,6,7])
  const vehicle=id===2?1:id===-3?2:(id%4+4)%4
  rows.set(id,{id,type,vehicle,delay:0,brake:0,trees,speed,gap,coin,length:water?2.53:rail?9:2.02,offset:Math.random()*gap})
 }
 function fill(){
  while(stage<y+26){
   const kind=stage===2?'road':stage<6?'river':stage<11?'train':pick(['road','road','river','train'])
   for(let k=0,n=kind==='train'||stage===2?1:pick([1,1,2]);k<n;k++)add(kind)
   add('grass');if(Math.random()<.62)add('grass')
  }
  for(const i of rows.keys())if(i<best-19)rows.delete(i)
 }
 function reset(){
  facing=state.dataset.facing='back'
  state.dataset.terrain='grass'
  patrol=[{x:-1,y:-4,partner:0},{x:2,y:-5,partner:1}]
  pursuit=2;prints.length=0
  state.dataset.patrol='2'
  if(clock<=13)state.removeAttribute('data-night')
  delete state.dataset.caught
  x=y=cam=score=best=time=0;crash=prize=null;landed=-1;coinAfter=1;stage=-18;rows=new Map()
  step=queued=down=null;panel.hidden=true
  setSign(purse,wallet);tools()
  setSign(get('small'),'Best '+high)
  setSign(counter,0);hint.hidden=!cover;state.dataset.phase=cover?'title':'run'
  while(stage<2)add(stage===-3||stage===-6?'road':stage===-7?'train':'grass')
  lastInput=elapsed
  fill();if(navigator.userActivation?.hasBeenActive)canvas.focus({preventScroll:true})
 }
 function stamp(x,y,side){
  if(rows.get(Math.round(y))?.type!=='grass')return
  prints.push({x,y,side,at:time})
  if(prints.length>48)prints.shift()
 }
 // The car and its tyres use the same displacement as collision checks.
 // Shed speed, stand still while the door opens, then pull away again.
 function checkpoint(r,dt){
  const age=time-r.halt
  const stopping=Math.max(0,Math.min(1,age/.41,(2.38-age)/.66))
  r.brake=stopping;r.delay+=dt*r.speed*stopping
  if(!r.sent&&age>=.58){
   r.sent=true
   const exit=r.stopX-distance(r,r.stopX)
   if(patrol.length>=5)patrol.splice(2,1)
   patrol.push({x:exit,y:r.id,partner:pursuit++,joined:time})
   state.dataset.patrol=String(patrol.length)
  }
 }
 function land(lane,px){
  const offset=distance(lane,px)
  if(Math.abs(offset)>lane.length/2)return
  // Two officers can hit different logs on the same river. Don't let
  // their splash cancel the player's spring on the neighbouring deck.
  lane.hits=(lane.hits||[]).filter(hit=>time-hit.at<1.25&&Math.abs(hit.center+lane.speed*(time-hit.at)-px+offset)>.1)
  lane.hits.push({at:time,offset,center:px-offset})
 }
 function chase(dt){
  if(time<1.81)return
  const world={time,dt,x,y,rows,best,patrol,stamp,land}
  for(const cop of patrol){
   if(follow(cop,world)&&!step){
    state.dataset.phase='impact';state.dataset.caught='yes';queued=null
    tap(224,54,.38,.1)
    crash={t:0,caught:true,officer:cop,text:'Busted!',push:cop.x>x?-1:1}
    return
   }
  }
  for(let i=patrol.length-1;i>=0;i--)if(patrol[i].gone){
   patrol.splice(i,1);state.dataset.patrol=String(patrol.length)
  }
 }
 function lose(text){
  if(crash)return
  const row=rows.get(y),dir=Math.sign(row.speed),speed=Math.abs(row.speed)
  // The rear axle has to travel beyond the player, even if he
  // landed in the middle of a train. Measure from this actual collision.
  const offset=distance(row)*dir,clearance=offset+row.length/2+1.13
  const pass=Math.max(.48,Math.min(1.07,clearance/speed))
  tap(163,38,.28,.117)
  crash={text,t:0,water:row.type==='river',dir,speed,start:time,offset,clearance,pass}
  state.dataset.phase='impact'
  queued=null
 }
 function resolve(){
  const text=crash.text
  panel.hidden=false;state.dataset.phase='over'
  panel.querySelector('button').setAttribute('aria-label',text+' Play again')
  drawOver(panel,crash.caught)
 }
 function clearWash(){
  wash=null;state.removeAttribute('data-wash')
 }
 function move(dx,dy){
  if(!panel.hidden||paused||crash)return
  lastInput=elapsed
  if(cover){
   clearWash();cover=false;lastDrawing=-1;state.dataset.phase='run';hint.hidden=true;time=0
   state.dispatchEvent(new Event('hop-start',{bubbles:true}))
  }
  if(step){queued=[dx,dy];return}
  facing=state.dataset.facing=dx<0?'left':dx>0?'right':dy>0?'back':'front'
  const X=Math.round(x)+dx,Y=y+dy
  if(Math.abs(X)>3||Y<Math.max(-1,best-7)||rows.get(Y)?.trees.includes(X))return
  get('.vh-hint').hidden=true
  lastDrawing=-1
  tap(210,dy?434:316,.082,.054)
  step={x,y,X,Y,start:time}
 }
 function distance(row,px=x){return mod(px-row.offset-row.speed*time+row.delay+row.gap/2,row.gap)-row.gap/2}
 function update(dt){
  if(cover)return
  if(crash){
   crash.t+=dt
   if(crash.caught){
    // Freeze the last valid footfalls. Distant officers stay on their
    // side of each obstacle while the arrest drawing plays.
    if(crash.t>=(reduced?.18:1.16))resolve()
    return
   }
   if(crash.water){
    time+=dt
    if(crash.t>=(reduced?.18:1.17))resolve()
   }else{
    const {start,t,pass,speed,clearance}=crash
    // One short catch on contact. Move the whole lane on the same clock
    // so no car jumps a tile or overtakes the one in front.
    const u=reduced?1:Math.min(1,Math.max(0,(t-.054)/pass))
    // The first tyre reaches the player on the last smear drawing.
    time=start+clearance*u*(1+.4*(1-u))/speed
    if(u===1&&!reduced)time+=Math.min(.5,t-.054-pass)*Math.min(1,1.4/speed)
    if(t>=(reduced?.18:pass+.59))resolve()
   }
   return
  }
  // One displacement shared by drawing, hit testing and wheel travel.
  // The lane slows when someone is waiting at the kerb.
  clock+=dt
  for(const lane of rows.values()){
   if(lane.type!=='road')continue
   if(lane.halt!=null&&time-lane.halt<2.4){checkpoint(lane,dt);continue}
   if(!mods.has('cars')||(lane.id!==y+1&&lane.brake===0))continue
   const ahead=distance(lane)*Math.sign(lane.speed)
   const braking=lane.id===y+1&&ahead>1.05&&ahead<2.65
   lane.brake+=((braking?1:0)-lane.brake)*(1-Math.exp(-dt*7))
   if(lane.brake<.002)lane.brake=0
   lane.delay+=lane.speed*dt*.42*lane.brake
  }
  time+=dt
  if(step&&time-step.start>=duration){
   const prev=rows.get(y)
   if(step.Y>y&&prev.type==='road'&&prev.vehicle===1&&prev.halt==null){
    prev.halt=time;prev.stopX=x
    parent.postMessage({type:'violet:skid'},'*')
   }
   stamp(x,y,-1);stamp((x*2+step.X)/3,y+(step.Y-y)*.34,1)
   x=step.X;y=step.Y;step=null
   const lane=rows.get(y)
   state.dataset.terrain=lane.type
   if(lane.type==='river')land(lane,x)
   landed=time
   if(x===lane.coin){
    prize={x,y,start:elapsed};wallet++;os.set('hopCoins',wallet);lane.coin=null
   }
   if(y>best){best=y;fill()}
   score=best;setSign(counter,score)
   if(score>high){high=score;os.set('hopBest',high);setSign(get('small'),'Best '+high)}
  }
  if(!step){
   const r=rows.get(y)
   if(r.type==='river'){
    if(Math.abs(distance(r))>r.length/2)return lose('Splash!')
    x+=r.speed*dt
    if(Math.abs(x)>3.76)return lose('Swept away')
   }else if(r.type!=='grass'&&Math.abs(distance(r))<r.length/2+.13)return lose(r.type==='train'?'Last train!':'Flat as paper!')
   if(queued){const q=queued;queued=null;move(...q)}
  }
  chase(dt)
  const target=step?y+(step.Y-y)*Math.min(1,(time-step.start)/duration):y
  cam+=(target-cam)*(1-Math.exp(-dt*9))
 }
 // An orthographic paper stage. Brush contours are cut once, then reused
 // for every snow bank, wheel and train window, even on a long run.
 const black='#141414',paper='#fff'
 const shapes=new Map()
 function ink(d,fill=null,w=1.75,stroke=black){
  let path=shapes.get(d)
  if(!path){path=new Path2D(d);shapes.set(d,path)}
  if(fill){c.fillStyle=fill;c.fill(path)}
  if(w){c.lineWidth=w;c.strokeStyle=stroke;c.stroke(path)}
 }
 function dot(x,y,r,color=black){
  c.beginPath();c.arc(x,y,r,0,Math.PI*2);c.fillStyle=color;c.fill()
 }
 function brush(d,color=black,width=1.6){ink(d,null,width,color)}
 const noise=n=>mod(Math.sin(n*173.177+3.7)*17777,1)
 function player(jump,phase,view){scene.player(jump,phase,view,step||crash||rows.get(y)?.type!=='grass'?0:elapsed-lastInput)}
 function fir(s){scene.pine(s)}
 function raftPose(r,u){
  const hit=r.hits?.find(h=>time-h.at<1.25&&Math.abs(u-h.center-r.speed*(time-h.at))<.09)
  const age=hit?time-hit.at:-1
  const near=age>=0
  const load=!reduced&&near?Math.exp(-age*4)*Math.sin(age*14):0
  return {drop:load*9,tilt:load*(hit?.offset||0)*.15,age:near?age:-1,dir:Math.sign(r.speed)}
 }
 function deckHeight(id,px=x){
  const lane=rows.get(id)
  if(lane?.type!=='river')return 0
  const delta=distance(lane,px),pose=raftPose(lane,px-delta)
  return 14-pose.drop-pose.tilt*delta*40-(reduced?0:Math.sin(Math.floor(elapsed*16)*.25)*.7)
 }
 function coin(){
  const angle=reduced?.67:elapsed*3.14,edge=Math.sin(angle)
  const w=Math.max(.9,Math.abs(Math.cos(angle))*10.2)
  brush('M-7 1Q0 -1 7 1',black,1.5)
  c.translate(0,-15+Math.sin(angle)*1.6)
  c.rotate(-.1)
  // The thickness survives a side view. Hatch the rim with a white nib.
  const dx=edge*2.6
  c.fillStyle=black
  c.beginPath()
  c.ellipse(-dx,0,w+1,11.8,0,0,2*Math.PI)
  c.ellipse(dx,0,w+1,11.8,0,0,2*Math.PI)
  c.fillRect(-Math.abs(dx),-11.8,2*Math.abs(dx),23.6);c.fill()
  if(Math.abs(dx)>1.5){
   const sign=Math.sign(dx)
   c.beginPath()
   for(let j=-2;j<=2;j++){
    const rim=-sign*w*Math.sqrt(1-(j/3)**2)
    c.moveTo(rim-dx*.67,j*3.55);c.lineTo(rim+dx*.7,j*3.55-1)
   }
   c.strokeStyle=paper;c.lineWidth=.73;c.stroke()
  }
  c.translate(dx,0);c.scale(w/10.2,1)
  dot(0,0,9.45,painted?'#ffbc25':paper)
  brush('M-7 -2Q-6 -6 -2 -7M2 6Q5 5 6 1',black,1.35)
  ink('M0 -5Q1 -1 4 0Q1 1 0 5Q-1 2 -4 0Q-1 -2 0 -5',black,1)
 }
 function signalPost(side){
  c.rotate(.173);c.scale(side,1);c.translate(0,15)
  const pale=painted?'#ffe6a4':paper,dark=painted?'#27291a':black
  brush('M-6 1L6 1M0 0V-17',dark,3.5)
  brush('M0 -5V-8M0 -12V-14',pale,2)
  ink('M-6 -16L-6 -24Q0 -29 6 -24L6 -16Z',dark,1.4,dark)
  brush('M-7 -24L7 -24',pale,1.4)
  const lit=reduced||Math.sin(time*9)>-.22
  dot(0,-20,lit?3.3:2.1,painted?(lit?'#ff8e47':'#a54527'):pale)
  if(lit){
   dot(-.6,-20.7,1.45,paper)
   brush('M-8 -20L-13 -19M-7 -25L-11 -28',painted?'#ffd269':black,1.45)
  }
 }
 const props=[]
 function draw(){
  c.lineCap=c.lineJoin='round'
  lastDrawing=Math.floor(elapsed*16)
  scene.begin(lastDrawing,mods)
  if(cover){
   scene.cover(elapsed-lastInput)
   if(wash&&!wash(c,elapsed-started))clearWash()
   return
  }
  const ox=180-cam*10,oy=513+cam*39
  props.length=0;lights.length=0
  const dark=dusk()
  if(state.hasAttribute('data-night')!==(dark>.64))state.toggleAttribute('data-night',dark>.64)
  c.fillStyle=paper;c.fillRect(0,0,360,800)
  function put(u,v,fn,value){
   const px=ox+u*40+v*10,py=oy+u*7-v*39
   if(px< -95||px>455||py< -10||py>888)return
   props.push({px,py,fn,value})
  }
  for(const [v,r] of rows){
   const y0=oy-ox*.175-v*40.75
   if(y0< -100||y0>902)continue
   const water=r.type==='river',green=r.type==='grass',rail=r.type==='train'
   // Every mark belongs to a tile, including its hatch and grass.
   // Rebase the repeating surface by one exact period to avoid float drift.
   const left=mod(ox+v*10,480)-480
   c.save();c.transform(1,.175,0,1,left,y0+left*.175)
   if(y0<824){
    c.save();scene.lane(r,left);c.restore()
    if(water){c.translate(-left,0);scene.current(left,r.speed)}
   }
   c.restore()
   for(const u of r.trees){
    if(Math.abs(u)===4&&(v%3===0||(v%7===0&&u<0)))continue
    if(u< -4&&(v%7===0||(v+1)%7===0))continue
    if(Math.abs(u)<=4||noise(55*u+v)<.62)put(u,v,fir,.77+noise(v+u)*.41)
   }
   if(green){
    // Edge details scroll with the street. Keep the usable crossing open.
    if(v%7===0&&!r.trees.includes(-3))put(-3.78,v,scene.sign)
    if((v%3===0||v%5===1)&&v%7!==0&&(v+1)%7!==0)put(v%2?4.32:-4.25,v,fir,1.46)
    if(v%4===0)put(4.05,v,fir,1.31)
    // Dress the verge, never introduce a new obstacle in a walkable cell.
    else if((mod(v,11)===2||mod(v,11)===7)&&v%3!==0&&!r.trees.includes(4)&&!r.trees.includes(3))
     put(4.12,v,scene.verge,mod(v,2))
   }
   if(r.coin!=null)put(r.coin,v,coin)
   if(green)continue
   const middle=(180-ox-v*10)/40
   for(let u=middle-distance(r,middle)-r.gap*2;u<middle+13;u+=r.gap){
    if(water)put(u,v,scene.raft,raftPose(r,u))
    else if(rail){
     const dir=Math.sign(r.speed)
     if(dark)lights.push({kind:'head',phase:Math.abs(v)*5,x:ox+u*40+v*10+dir*174,y:oy+u*7-v*39+dir*30-20,span:155,angle:dir>0?.175:Math.PI+.175})
     for(let n=0;n<5;n++)put(u+(3.6-1.8*n)*dir,v,()=>scene.trainCar(n,dir,Math.abs(r.speed)*time*40))
    }else put(u,v,()=>{
     const dir=Math.sign(r.speed)
     c.transform(dir,.175*dir,0,1,0,0)
     if(dark)lights.push({kind:'head',phase:Math.abs(v)*5,x:ox+u*40+v*10+dir*39,y:oy+u*7-v*39+dir*7-11,span:117,angle:dir>0?.175:Math.PI+.175})
     c.scale(1.13,1.13)
     scene.car(r.vehicle,crash&&!crash.caught&&v===y?(u-x)*40*dir:null,Math.abs(r.speed*time-r.delay)*40,r.brake,r.halt!=null?time-r.halt:-1)
    })
   }
   if(rail){
    // The trackside lantern is anchored to its sleeper, away from the
    // crossing. Its beam faces the oncoming train, clear of the player.
    const side=Math.sign(r.speed),u=-side*3.35
    const approaching=distance(r,u)*side
    if(approaching>-4.5&&approaching<10)put(u,v,signalPost,side)
   }
  }
  const t=step?Math.min(1,(time-step.start)/duration):0,travel=t*t*(3-2*t)
  const a=step?x+(step.X-x)*travel:x,b=step?y+(step.Y-y)*travel:y
  const deck=deckHeight(y)*(1-travel)+(step?deckHeight(step.Y)*travel:0)
  for(const mark of prints){
   const age=time-mark.at
   if(age>8)continue
   c.save()
   c.translate(ox+mark.x*40+mark.y*10+mark.side*4,oy+mark.x*7-mark.y*39)
   c.rotate(mark.side*.27);c.globalAlpha=.6*Math.min(1,(8-age)*.4)
   ink('M-2 0Q-3-6 0-6Q4-5 2 0ZM-2 2H2Q1 6-2 4Z',painted?'#8796a7':'#555',0)
   c.restore()
  }
  const spring=time-landed,dip=spring<.26&&!reduced?.135*Math.sin(spring/.26*Math.PI*2)*Math.exp(-spring*8):0
  // Sort the watercraft on their own plane. The player on the left end
  // of a sloping log must still paint over the right end, never behind it.
  for(const cop of patrol){
   cop.caught=!!crash?.caught
   cop.tackle=cop===crash?.officer&&!reduced?crash.t:0
   const m=cop.move,phase=m?Math.min(1,Math.max(0,(time-m.start)/m.d)):0
   cop.height=m?deckHeight(m.y,m.x)*(1-phase)+deckHeight(m.Y,m.X)*phase:deckHeight(cop.y,cop.x)
   if(!reduced)cop.height+=23*(cop.arc||0)
   const hand=cop.face<-.12?-1:1
   cop.beam=Math.atan2(7*(a-cop.x)-39*(b-cop.y)-6+cop.height-deck,40*(a-cop.x)+10*(b-cop.y)-hand*18)
     +(reduced?0:.13*Math.sin(elapsed*3+cop.partner))
   put(cop.x,cop.y,scene.officer,cop)
   if(dark){
    const len=Math.hypot(a-cop.x,b-cop.y)*40
    lights.push({kind:'torch',phase:cop.partner*3,x:ox+cop.x*40+cop.y*10+hand*18+10*Math.cos(cop.beam),
     y:oy+cop.x*7-cop.y*39-18-cop.height+10*Math.sin(cop.beam),
     angle:cop.beam,span:Math.max(103,Math.min(202,len*1.35))})
   }
  }
  put(a,b,player,reduced?0:Math.sin(t*Math.PI))
  const depth=p=>p.fn===player&&crash?.caught?Infinity:p.py+(p.fn===scene.officer?18:p.fn===player?(crash&&!crash.caught&&!crash.water?-18:20):0)
  props.sort((p,q)=>depth(p)-depth(q))
  if(crash?.water){
   // The outer wake travels behind the passing logs, even as a log
   // begins to cover the spot where the driver went under.
   c.save();c.translate(ox+x*40+y*10,oy+x*7-y*39);c.rotate(.173)
   const age=crash.t
   if(!reduced){
    ring(age/.96,60,painted?'#ade4bf':paper,1.7)
    ring((age-.13)/.93,51,painted?'#fffadf':paper,1.55)
    ring((age-.48)/.69,37,painted?'#ade4bf':paper,1.3)
   }
   c.restore()
  }
  for(const p of props){
   c.save();c.translate(p.px,p.py)
   if(p.fn===player){
    if(crash){
     if(crash.caught){
      c.translate(0,-deck)
      if(!reduced){
       const dir=crash.push
       const k=Math.min(1,Math.max(0,(crash.t-.1)/.39)),hit=Math.sin(k*Math.PI)
       const bounce=Math.max(0,crash.t-.49)
       const skid=9*Math.exp(-bounce*10)*Math.abs(Math.sin(bounce*22))
       c.translate(dir*26*k,-hit*30-skid)
       c.rotate(dir*(-k*1.5-.11*hit))
       c.scale(1-.4*skid/9,1+.17*hit)
      }
      scene.player(0,0,'front',0,true)
     }else if(crash.water)plunge(crash.t)
     else{
      const advance=(time-crash.start)*crash.speed-crash.offset
      scene.flat(crash.dir,crash.t,advance)
     }
     c.restore();continue
    }
    c.translate(0,-deck)
    c.save();c.rotate(.173);c.scale(1-p.value*.38,1)
    scene.footing();c.restore()
    if(rows.get(y)?.type==='grass'&&!step)scene.powder(spring)
    c.scale(1+dip,1-dip)
    player(p.value,t,facing)
   }else{
    p.fn(p.value)
   }
   c.restore()
  }
  if(dark){
   night??=streetLights(c)
   night.finish(lights,dark,painted,reduced?0:lastDrawing)
   // Keep the playable silhouette legible in the unlit gaps.
   if(!crash){
    c.save();c.globalAlpha=.64*dark
    c.translate(ox+a*40+b*10,oy+a*7-b*39-deck)
    c.scale(1+dip,1-dip)
    player(reduced?0:Math.sin(t*Math.PI),t,facing)
    c.restore()
   }
  }
  if(crash?.caught){
   scene.arrest(ox+x*40+y*10,oy+x*7-y*39-deck,crash.t)
  }else if(crash){
   const px=ox+x*40+y*10,py=oy+x*7-y*39
   if(!crash.water){
    impact(px,py)
    if(!reduced&&crash.t>.115){
     const u=Math.min(1,(crash.t-.115)/.62)
     const jump=4*u*(1-u)
     c.save()
     c.translate(px+crash.dir*(18+38*u),py-25-49*jump+24*u)
     c.rotate(crash.dir*(u*6.64-.38))
     scene.cap();c.restore()
    }
   }
   scene.punch(px,py,crash.t,crash.water,rows.get(y).type==='train')
  }
  if(prize)collect(ox+prize.x*40+prize.y*10,oy+prize.x*7-prize.y*39)
 }

 function collect(px,py){
  const t=reduced?1:Math.min(1,(elapsed-prize.start)/.67),u=t*t*(3-2*t)
  c.save()
  c.translate(px+(33-px)*u+35*Math.sin(Math.PI*t),py+(77-py)*u)
  c.scale(1+.53*Math.sin(Math.PI*t),1+.53*Math.sin(Math.PI*t))
  coin()
  c.restore()
  if(t>=1){
   prize=null;setSign(purse,wallet)
   if(!reduced)get('.vh-wallet').animate([{scale:'1'},{scale:'1.28',rotate:'-6deg',offset:.35},{scale:'1',rotate:'0deg'}],{duration:318})
  }
 }
 function ring(age,radius,col,weight){
   if(age<=0||age>=1)return
   c.save();c.scale(radius*Math.sqrt(age),radius*.27*Math.sqrt(age))
   c.beginPath();c.ellipse(0,0,1,1,0,.33,2.56);c.moveTo(Math.cos(3.11),Math.sin(3.11));c.ellipse(0,0,1,1,0,3.11,5.97)
   // Stroke in stage coordinates to keep the pen width constant.
   c.restore()
   c.strokeStyle=col;c.lineWidth=weight*(1-age)+.45;c.stroke()
  }
 // The waterline is on the lane's tilted plane. The rear wave sits behind
 // the ears, the near lip hides the feet, then folds back over the crown.
 function plunge(t){
  if(reduced)return
  const foam=painted?'#fffadf':paper,shade=painted?'#133e38':black
  const face=painted?'#63aea0':paper,crest=painted?'#ade4bf':paper
  const pi=Math.PI
  c.rotate(.173)
  if(t<.73){
   c.beginPath();c.ellipse(0,0,21*Math.sin(pi*t/.73),5,0,0,pi*2)
   c.fillStyle=shade;c.fill()
  }
  const fan=Math.min(1,t/.59)
  if(fan<1){
   for(const s of [-1,1]){
    c.save();c.translate(s*(8+fan*20),0)
    c.scale(s,Math.sin(pi*Math.sqrt(fan))*(s===1?1:.7))
    ink('M-12 0Q-4 -9 -14 -30Q-3 -25 1 -15C4 -24 5 -35 18 -39Q10 -24 11 -10Q16 -16 23 -13Q16 -10 14 0Z',face,1,crest)
    brush('M1 -15Q5 -27 9 -28M11 -11Q15 -15 20 -14',foam,1.75)
    c.restore()
   }
  }
  if(t<.65){
   // A quick plunge, then the cap floats free.
   const f=Math.min(1,t/.26),last=Math.max(0,(t-.32)/.31)
   const depth=-10+52*Math.sin(f*1.92)-5*Math.sin(pi*last)+37*last*last
   c.save();c.beginPath();c.rect(-57,-112,114,114);c.clip()
   c.rotate(-.173);c.translate(0,depth);c.rotate(-.17*Math.sin(11*t))
   scene.player(0,Math.min(1,t/.55),facing,0,true);c.restore()
  }
  if(t>.28){
   const k=Math.min(1,(t-.28)*2.2)
   c.save();c.translate(17*k,-4+4*Math.cos(k*7));c.rotate(-.45+.8*k);c.scale(.65,.65)
   scene.cap();c.restore()
  }
  const lip=Math.sin(pi*Math.min(1,t/.73))
  if(lip>0){
   c.save();c.translate(0,1);c.scale(.48+.64*lip,lip)
   ink('M-27 -2Q-18 -5 -14 -13L-12 -4Q-6 -2 -4 -8Q2 3 10 -8Q13 -5 14 -14Q18 -5 26 -4Q22 5 1 6Q-19 5 -27 -2Z',face,1,crest)
   brush('M-22 -3Q-15 1 -11 -1M-5 3Q5 5 14 0M17 -1L22 -3',foam,1.44)
   c.restore()
  }
  // Each drop follows its own arc and leaves a short impact ring.
  for(let j=0;j<10;j++){
   const s=j%2?1:-1,u=(t-.016*(j%4))/(.37+.09*(j%5))
   if(u<=0||u>1.22)continue
   const dx=18+noise(12+j)*30,dy=14+noise(j+41)*34
   c.save();c.translate(s*(11+dx*Math.min(1,u)),j%3*4-3)
   if(u<1){
    c.translate(0,-4*dy*u*(1-u))
    c.rotate(Math.atan2(s*dx,4*dy*(2*u-1)))
    c.scale(1,1+1.15*Math.abs(2*u-1))
    dot(0,0,1.2+j%3*.4,j%3?foam:crest)
   }else ring((u-1)/.22,6,foam,1)
   c.restore()
  }
  for(let j=0;j<3;j++){
   const u=(t-.49-j*.133)/.32
   if(u<=0||u>=1)continue
   c.save();c.translate([-7,8,0][j],j-4)
   if(u<.79){
    const r=(5-j)*Math.sin(u*2.1)
    dot(0,-r*.63,r,shade);c.beginPath();c.arc(0,-r*.63,r,0,6.29);c.strokeStyle=crest;c.lineWidth=1;c.stroke()
    dot(-r*.25,-r,r*.25,foam)
   }else ring((u-.79)/.21,8,foam,1)
   c.restore()
  }
 }
 function impact(px,py){
  const t=Math.min(1,crash.t/.285)
  if(reduced||t>=1)return
  c.save();c.translate(px,py);c.globalAlpha=Math.sin(Math.PI*t)
  for(let j=0;j<9;j++){
   c.save();c.rotate(-Math.PI+.23+j*.34)
   c.translate(15+t*(25+j%3*12),0)
   if(j%3!==1){
    c.scale(1.65-t,1)
    brush('M0 0Q8 1 15 -1',paper,5);brush('M0 0Q8 1 15 -1',black,2.1)
   }
   c.restore()
  }
  c.restore()
 }
 const away=()=>globalThis.__heroAway||document.hidden
 function visibility(){
  cancelAnimationFrame(frame)
  down=null
  if(!active||paused||!panel.hidden||away())return
  // Do not advance the chase by the time spent looking at the website.
  then=performance.now()
  frame=requestAnimationFrame(tick)
 }
 function tick(now){
  if(away())return
  if(!paused&&panel.hidden){
   let dt=Math.min(.12,Math.max(0,(now-then)/1000))
   elapsed+=dt
   // Integrate short slices on slow devices so collisions stay reliable.
   while(dt>.025&&panel.hidden){update(.025);dt-=.025}
   if(panel.hidden)update(dt)
   // Keep the cutout poses on sixteenths. Expose in-betweens for
   // jumps, camera motion and impacts to keep the controls responsive.
   const motion=Math.floor(elapsed*32)
   const moving=step||crash||prize||Math.abs(cam-y)>.03||time-landed<.21
   if(lastDrawing!==Math.floor(elapsed*16)||!panel.hidden||moving&&motion!==lastMotion){
    lastMotion=motion;draw()
   }
  }
  then=now
  if(!paused&&panel.hidden)frame=requestAnimationFrame(tick)
 }
 const restart=()=>{cancelAnimationFrame(frame);reset();then=performance.now();tick(then)}
 canvas.onpointerdown=e=>{
  if(down||e.button!==0)return
  if(e.isTrusted)canvas.setPointerCapture(e.pointerId)
  down=[e.clientX,e.clientY,e.pointerId]
 }
 canvas.onpointercancel=canvas.onlostpointercapture=e=>{if(down?.[2]===e.pointerId)down=null}
 // Commit once as soon as a swipe has a direction. A tap still hops on lift.
 canvas.onpointermove=canvas.onpointerup=e=>{
  if(!down||down[2]!==e.pointerId)return
  const dx=e.clientX-down[0],dy=e.clientY-down[1]
  if(e.type==='pointermove'&&Math.max(Math.abs(dx),Math.abs(dy))<17)return
  down=null
  if(Math.max(Math.abs(dx),Math.abs(dy))<13)move(0,1)
  else if(Math.abs(dx)>Math.abs(dy))move(Math.sign(dx),0)
  else move(0,-Math.sign(dy))
 }
 const directions={w:[0,1],a:[-1,0],s:[0,-1],d:[1,0],arrowup:[0,1],arrowleft:[-1,0],arrowdown:[0,-1],arrowright:[1,0],' ':[0,1]}
 function handle(key){
  const v=directions[key.toLowerCase()]
  if(!active||paused||away()||!v)return false
  if(!panel.hidden)restart()
  else move(...v)
  return true
 }
 const keys=e=>{if(!e.metaKey&&!e.altKey&&!e.ctrlKey&&!(e.target.closest?.('button')&&e.key===' ')&&handle(e.key))e.preventDefault()}
 const relay=e=>{if(e.source===parent&&e.data?.type==='hop-key')handle(e.data.key)}
 const signal=()=>parent.postMessage({type:'violet:hop',active:active&&!paused},'*')
 function resume(){
  if(!active)return
  paused=false
  tools();signal();if(navigator.userActivation?.hasBeenActive)canvas.focus({preventScroll:true})
  if(!panel.hidden)return restart()
  then=performance.now();cancelAnimationFrame(frame);tick(then)
 }
 get('.vh-end button').onclick=restart
 c.scale(2,2)
 reset();draw()
 return {onOpen(){
  // A genuine launch starts on the title. Pausing for a Violet upgrade
  // instead calls resume() on the same live board.
  if(!active&&!cover){cover=true;reset()}
  document.addEventListener('visibilitychange',visibility)
  window.addEventListener('violet-visibility',visibility)
  active=true;window.addEventListener('keydown',keys);window.addEventListener('message',relay);window.addEventListener('hop-resume',resume);window.addEventListener('hop-build',fromPower);resume()
 },onClose(){
  clock=0;night=null;clearWash();active=false;paused=true;down=null;cancelAnimationFrame(frame);signal()
  document.removeEventListener('visibilitychange',visibility)
  window.removeEventListener('violet-visibility',visibility)
  window.removeEventListener('keydown',keys);window.removeEventListener('message',relay);window.removeEventListener('hop-resume',resume);window.removeEventListener('hop-build',fromPower)
 }}
}

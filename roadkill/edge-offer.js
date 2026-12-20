import {edgeOutline} from './liquid-edge.js'

// Keep the ring within the glass. Reveal the label on hover, keyboard
// focus or a first touch. The hardware switch accepts the same offer.
export function edgeOffer(host,run){
 const edge=document.createElement('button')
 edge.type='button'
 edge.className='vs-liquid'
 edge.hidden=true
 edge.innerHTML='<svg aria-hidden="true" viewBox="0 0 360 800"><path/></svg><span><os-ring mode="listen" points="114"></os-ring><b></b></span>'
 host.append(edge)
 const path=edge.querySelector('path'),text=edge.querySelector('b')
 const motion=matchMedia('(prefers-reduced-motion:reduce)')
 const game=host.classList.contains('vh-hop')
 if(!game)edge.dataset.suggest=''
 let promoted=false,visible=false,timer,items=[],index=0,hover=false,pressed=false,hint,revealing=false
 function geometry(width=parseFloat(getComputedStyle(edge).width)){
  const from={reach:width,mid:edge.offsetTop+22}
  path.setAttribute('d',edgeOutline(from))
  return from
 }
 new ResizeObserver(([entry])=>{
  if(entry.contentRect.width)geometry(entry.contentRect.width)
 }).observe(edge)
 function render(){
  const {id,label}=items[index]
  if(game)edge.dataset.mod=id
  host.dataset.offer=id
  text.textContent=label
  edge.setAttribute('aria-label',label)
  edge.style.setProperty('--reach',(text.offsetWidth||Math.ceil(label.length*7.6))+59+'px')
 }
 const screen=host.closest('.os-screen')
 const busy=()=>screen?.dataset.workshop==='listen'||screen?.dataset.workshop==='code'
 const paused=()=>!visible||edge.hidden||edge.classList.contains('covered')||host.closest('[hidden]')||busy()||hover||pressed||edge.matches(':focus-visible')
 function clear(){
  clearTimeout(timer)
  hint?.cancel()
  hint=null
 }
 function expand(){
  clear()
  edge.removeAttribute('data-tucked')
 }
 function schedule(){
  clear()
  if(paused()||!items.length)return
  if(game&&!promoted&&items[index].id==='meadow'&&edge.hasAttribute('data-tucked')){
   timer=setTimeout(()=>{
    if(paused())return
    promoted=true;expand();schedule()
    if(!motion.matches)edge.querySelector('span').animate([{translate:'0'},{translate:'-5px 0'},{translate:'2px 0'},{translate:'0'}],{delay:260,duration:560,easing:'ease-in-out'})
   },2050)
   return
  }
  if(!edge.hasAttribute('data-tucked')){
   timer=setTimeout(()=>{
    if(paused())return
    edge.setAttribute('data-tucked','')
    schedule()
   },2700)
   return
  }
  timer=setTimeout(()=>{
   if(paused())return
   index=(index+1)%items.length
   render()
   schedule()
   if(!motion.matches){
    // Animate the width so the liquid silhouette stays joined to the bezel.
    hint=edge.animate([46,53,46,48,46].map(w=>({width:w+'px',easing:'ease-in-out'})),
     {duration:790})
   }
  },host.dataset.phase==='run'?6700:4750)
 }
 new IntersectionObserver(([entry])=>{
  visible=entry.isIntersecting
  if(visible&&items.length)render()
  schedule()
 }).observe(edge)
 if(screen)new MutationObserver(schedule).observe(screen,{attributes:true,attributeFilter:['data-workshop']})
 edge.onpointerenter=e=>{
  if(e.pointerType==='mouse'){hover=true;expand()}
 }
 edge.onpointerleave=e=>{
  if(e.pointerType==='mouse'){hover=false;pressed=false;edge.setAttribute('data-tucked','');schedule()}
 }
 edge.onpointerdown=e=>{
  revealing=e.pointerType!=='mouse'&&edge.hasAttribute('data-tucked')
  pressed=true
  expand()
 }
 edge.onpointerup=edge.onpointercancel=()=>{pressed=false;schedule()}
 edge.onfocus=()=>{if(edge.matches(':focus-visible'))expand()}
 edge.onblur=()=>{hover=pressed=false;edge.setAttribute('data-tucked','');schedule()}
 edge.onclick=e=>{
  if(edge.hidden||!items.length)return
  // A first touch on the ring reveals the request before accepting.
  if(revealing&&e.detail){revealing=false;expand();schedule();return}
  const from=geometry()
  from.label=text.textContent
  from.opacity=Number(getComputedStyle(text).opacity)
  from.outline=t=>edgeOutline(from,t)
  clear()
  hover=pressed=false
  run(items[index].id,from)
 }
 return {
  cover(value){
   if(edge.classList.contains('covered')===value)return
   edge.classList.toggle('covered',value)
   if(value)hover=pressed=false
   schedule()
  },
  show(offers){
   const previous=items[index]?.id
   items=offers
   edge.setAttribute('data-tucked','')
   edge.hidden=!items.length
   if(edge.hidden){clear();host.dataset.offer='';delete edge.dataset.mod;return}
   index=Math.max(0,items.findIndex(b=>b.id===previous))
   render()
   schedule()
  }
 }
}

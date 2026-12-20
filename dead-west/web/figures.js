import bytes from './actors-data.js'

// Compile only when Dead West opens. No downloads or separate .wasm URL in the phone.
let module, pending
export function prepare(){
  return pending??=WebAssembly.compile(Uint8Array.from(atob(bytes),s=>s.charCodeAt(0))).then(m=>{module=m})
}
export function actors(seed){
  const api=new WebAssembly.Instance(module).exports
  api.begin(seed)
  // A Wasm allocation may grow memory. Read the buffer after each native call.
  const read=(offset,n)=>new Float32Array(api.memory.buffer,offset,n)
  return {api,
    move:(...args)=>read(api.chase(...args),6),
    fire:gap=>read(api.fire(gap),2)
  }
}
// Keep the living rig and its settled poses registered to the same foot origin.
export const hunterSheet=[664,928,659]
export function painter(){
  // Isolate canvas uploads per actor. WebKit can defer drawing an image until
  // the next frame. Never reuse another actor's pixel store or a live WASM view.
  let rider
  function layer(w,h,base){
    const surface=document.createElement('canvas')
    surface.width=w;surface.height=h
    const ctx=surface.getContext('2d')
    const pixels=ctx.createImageData(w,h)
    let complete=false
    return (c,api,id,x,y,age,scale,behind,underpaint)=>{
      if(id>-10||!complete){
        const ptr=api.frame(id,age)
        pixels.data.set(new Uint8ClampedArray(api.memory.buffer,ptr,w*h*4))
        ctx.putImageData(pixels,0,0);complete=true
      }
      // Wash the ink away locally where the near side of a large hunter
      // hides the rider. Keep its feet, contact shadows and silhouette intact.
      if(id===-1)rider={surface,scale}
      if(behind&&rider){
        const s=rider.scale
        const x0=Math.round(w*.5+(behind.x-x)*2-216*s)
        const y0=Math.round(base+(behind.y-y)*2-261*s)
        ctx.save()
        ctx.globalCompositeOperation='destination-out'
        const pass=(u,v)=>ctx.drawImage(rider.surface,x0+u,y0+v,432*s,404*s)
        ctx.globalAlpha=.35
        pass(3,0);pass(-3,0);pass(0,-3);pass(0,3)
        ctx.globalAlpha=.61;pass(0,0)
        ctx.restore()
      }
      if(underpaint)underpaint(pixels.data,w,base)
      c.drawImage(surface,x-w*scale/4,y-base*scale/2,w*scale/2,h*scale/2)
    }
  }
  const people=new Map(),hero=layer(432,404,261)
  let hunter
  function person(id){
    if(!people.has(id)) people.set(id,layer(272,288,171))
    return people.get(id)
  }
  return (c,api,id,x,y,age=0,scale=1,behind=null,underpaint=null)=>(id===-2?(hunter??=layer(...hunterSheet)):id===-1?hero:person(id))(c,api,id,x,y,age,scale,behind,underpaint)
}

export const span=8.1, drop=3.06, run=5.94, steps=18
export const route=['floor','board','coffee','stairs','records','server','design','lift','reception','trading','print','stairs','garden','dining','directors']
export const last=route.length-1, endX=span*(last+1), liftX=span*route.indexOf('lift')
export const elevator={y:-drop,door:0,side:0,exit:0,state:'waiting',t:0,delta:0}
export function resetLift(lower){
 Object.assign(elevator,{y:lower?-2*drop:-drop,door:0,side:lower?1:0,exit:lower?1:0,state:lower?'open':'waiting',t:0,delta:0})
}
export function ground(x,solid=false){
 let y=0
 for(const i of [3,7,11]){
  const d=x-span*i
  if(i===7){
   if(d< -span/2)break
   if(d<span/2)return elevator.y
  }else{
   if(d < -run/2)break
   if(d < run/2){
    let fraction=.5+d/run
    return y-drop*(solid?Math.round(fraction*steps)/steps:fraction)
   }
  }
  y-=drop
 }
 return y
}
export function onStairs(x){return Math.abs(x-3*span)<run*.5+.32||Math.abs(x-11*span)<run*.5+.32}
export function level(j){return -drop*(+(j>3)+ +(j>7)+ +(j>11))}

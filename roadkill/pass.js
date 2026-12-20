// The lift to nowhere. Keep the cable and its little car on one curve.
// Pen strokes are shared across both editions, including the snow cutouts.
export function alpine({at,pop,cut,pen,oval,plate},ink,colour){
 const snow='#fff',ruby=colour?'#c8422b':snow,timber=colour?'#986044':snow
 const pine=colour?'#006654':ink,glass=colour?'#89d4e1':snow
 const line=(d,w=1.24)=>pen(d,ink,w)
 const dry=d=>pen(d,colour?'#172813a6':'#18181896',.88)
 function village(){
  for(const [x,y,z] of [[231,331,.57],[159,335,.66],[199,336,.99]]){
   at(x,y,-.046,z)
   cut('M-22-2L-21-20L-12-33L16-27L21-14L20 0Z',timber)
   cut('M5-24L5-38L10-37L11-23Z',ruby)
   cut('M-26-14L-12-34L17-32L25-13L-1-14L-12-26L-21-13Z',snow)
   line('M-25-13L-13-28L0-13L24-13M-3-12L-3 0M-11-20L-12-17M-16-2L-15-13L-8-12L-8 0M2-8L6-8M12-8L16-8',2)
   dry('M4-39L11-38M5-28L12-20L10-26L15-21M-17-29L-10-34M0-5L18-3')
   cut('M-29 2Q-21-5-4-2Q10-6 27 0L26 3L-27 4',snow,0)
   line('M-30 2Q-21-5-4-2Q10-6 27 0M-10 3L11 2',1.14)
   pop()
  }
  // Crossbars, tension wires and a second, broken pencil line.
  line('M-4 239Q119 296 364 201M-4 235Q119 291 364 198',1.03)
  dry('M9 243L28 251M140 260Q194 256 228 246M323 214L367 199')
  for(const [x,y,floor] of [[34,251,317],[299,224,306]]){
   at(x,y,-.015)
   line('M-7-4L8-5M-1-6L-2 '+(floor-y)+' M2 0L3 '+(floor-y)+' M-5 1L0 7L6-1',1.5)
   pop()
  }
 }
 function lift(t){
  const cycle=t*.041+.42,i=Math.floor(cycle)%2,f=(cycle%1)*1.26-.13
  at(-4+246*f+122*f*f,239+114*f-152*f*f,.096*Math.sin(3*t+5*i))
  plate('cabin'+i,-20,-6,43,39,()=>{
   line('M-5 0L5-1M-1-1L1 8L-6 10',1.8)
   cut('M-11 9Q-15 13-12 25L-9 28L10 27L14 22L12 10Z',i?timber:ruby)
   cut('M-10 12L-2 11L-2 19L-11 20ZM1 12L10 12L11 18L2 19Z',glass,1)
   oval(i?5:-6,16,2,2,ink)
   line('M-11 9L10 8M-8 28L5 28M-9 21L-6 20M9 20L11 19',1.1)
   pen('M-10 23L11 22',colour?snow:ink,1.1)
   if(!i)line('M12 24L18 8M14 24L19 12',.98)
  })
  pop()
  // Smoke curls uphill in three ink exposures, no particle allocation.
  at(206,292,.02)
  dry(['M0 0Q-8-3-1-7Q10-12 3-17M1-18L-5-20','M-1 0Q6-4-1-10Q-7-14 2-18M6-19L8-23','M0 0Q9-5 5-9Q-3-12 1-17M-1-18L-4-20'][Math.floor(t*4)%3])
  pop()
 }
 function verge(which){
  at(0,0,-.06)
  plate('post'+which,-24,-53,48,61,()=>{
   dry('M-21 2L-6 0L-14 4L6 0L-3 5L16 1L9 5L21 3')
   if(which===1){
    cut('M-4-2L-2-25L3-31L2 0Z',timber)
    cut('M-15-20Q-16-36-8-36L9-35Q16-34 14-18Z',ruby)
    cut('M-16-21Q-15-44-6-33Q-4-31-6-20Z',snow)
    line('M-13-27L-8-27M4-24L4-42L11-42L10-38L4-38',1.9)
    cut('M7-20L11-29L22-26L18-16Z',snow,.88)
    line('M11-28L14-21L21-25',.91)
    cut('M-20 1Q-11-6 0-3Q12-6 20 1',snow,.98)
   }else{
    line('M-6-12L-19-24L-20-29M-19-24L-22-24M6-13L19-21L19-27M18-21L23-22',1.5)
    cut('M-13 0Q-21-12-9-21Q0-30 10-21Q21-13 13 1Q0 5-13 0Z',snow)
    cut('M6-21L19-19L15-16L20-13L11-11Z',ruby)
    cut('M-10-23Q-13-16 5-17L11-21L10-25Z',ruby)
    cut('M-10-23Q-15-39-2-40Q12-41 9-25Q6-18-10-23Z',snow)
    cut('M-10-35L-9-47L4-50L8-39Z',pine)
    line('M-15-34L13-40M-8-30L-8-31M1-32L1-31M0-12L0-11M-1-6L-1-5',2.2)
    cut('M-4-30L-16-26L-4-27Z',timber,.85)
    dry('M-12-11L-8-14L-11-8M6-6L9-8M-10 1L7 2')
   }
  },3)
  pop()
 }
 return {village,lift,verge}
}

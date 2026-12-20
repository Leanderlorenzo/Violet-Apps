// Dress the title figure for the chase. Keep the torch in the same
// coordinates as its light even while the figure leans or jumps.
export function deputies({cut,pen,at,pop},ink,paper,reduced,kid,footing,clock){
 return function officer(cop){
  const {partner=0,face=0,spawn=1,beam=-1.4}=cop
  const walking=!cop.caught&&cop.move&&!cop.move.jump&&!reduced
  const phase=walking?cop.stride*.5:0
  const hop=reduced?0:cop.arc||0
  const rise=reduced?1:Math.min(1,spawn*2.4)
  const hand=face<-.12?-1:1
  const y=-(cop.height||0)-39*rise*(1-rise)
  at(0,y,0,.84+.16*rise)
  if(!hop)footing()
  // Plant, shoulder through the arrest, rock back onto both heels.
  const thrust=[-.09,-.18,.31,.47,.29,.14,-.13,-.05][Math.floor(cop.tackle*18)]||0
  const hit=cop.tackle?thrust:0
  at(hand*hit*10,-Math.abs(Math.sin(phase*2*Math.PI))*1.55,hand*hit*.53,hand*(1+hit*.21),1-(cop.squash||0)*.14-hit*.24)
  kid.pose(clock()+partner*.71,false,reduced,hop,phase,'front',0,false,false,cop)
  pop()
  at(18*hand,-18,0,hand,1)
  at(0,0,hand===1?beam:Math.PI-beam)
  cut('M-6-2L4-2L8-4L11-4L10 4L7 4L4 2L-6 2Z',ink,.85)
  pen('M9-3L9 3',paper,1.55)
  pop()
  cut('M-5-1C-6-6 4-5 4 0Q2 5-3 4Q-6 3-5-1',paper,1.28)
  pen('M-5 0L-2 0M-4 3L-1 4',ink,.88)
  pop();pop()
 }
}

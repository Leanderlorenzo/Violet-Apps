import {write,ice,coal} from './lettering.js'
import {line,stroke} from './ink.js'
export function engraved(c,cache,name,x,light,room){
 const tint=light?ice:coal
 write(c,name,x,40,18,tint,room)
 write(c,'CHANGE',x-6,61,12.5,tint,room*.52,.13)
 line(c,tint,1.35,x+21,59,x+26,63,x+31,59)
 stroke(c,tint,x-32,71,x+34,69,.29,.78)
}

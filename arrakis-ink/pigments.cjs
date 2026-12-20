// Sample pigment indices and the dune profile from the reference.
const fs = require("fs"), raw=fs.readFileSync("ref42.raw");
const offset=(x,y,t=0)=>3*(x+640*(y+640*t))
const gold=p=>raw[p]>217&&raw[p+1]>171&&raw[p+2]<153
const range=n=>Array.from({length:n},(_,i)=>i)
let ridge=range(640).map(x=>{
 for(let y=74;y<320;y++)if(gold(offset(x,y))&&gold(offset(x,y+4)))return y-2
})
ridge=ridge.map((_,x)=>Math.round(range(11).reduce((s,i)=>s+ridge[Math.max(0,Math.min(639,x-5+i))],0)/11))
let data="// Dune profile and pigments from the supplied 42-frame loop.\n"
function emit(t,id,xs){
 data+='static const '+t+' '+id+'[]={\n'
 for(let i=0;i<xs.length;i+=56)data+=xs.slice(i,i+56).join(',')+',\n'
 data+='};\n'
}
emit('uint16_t','crestY',ridge)
let sky=[],dyes=[],goldleaf=[]
for(let y=0;y<300;y++)for(let x=0;x<640;x++){
 let X=x,Y=y
 let floor=ridge[X]-11
 if(Y>floor)Y=Math.abs((Y-floor)%(floor*2)-floor)
 if((X>=180&&X<=246&&Y>=158)||Y<0){X-=69;Y=Math.max(0,Y-16)}
 let p=offset(X,Y)
 let c=raw[p+2]+256*raw[p+1]+65536*raw[p]
 if(raw[p]<142||raw[p+1]<174||raw[p+2]<163)c=0xebeec1
 if(!dyes.includes(c))dyes.push(c)
 sky.push(dyes.indexOf(c))
}
emit('U','cloudDye',dyes.map(c=>'0xff'+c.toString(16)))
emit('B','cloudField',sky)
for(let y=0;y<320;y++)for(let x=0;x<320;x++){
 let X=2*x,Y=Math.max(2*y,ridge[X]+15)
 let p=offset(X,Y)
 if(!gold(p))p=offset(X,Math.min(635,Y+19))
 goldleaf.push(raw[p]<240?0:raw[p]<248?1:raw[p]<252?2:3)
}
emit("B","ochre",goldleaf)
fs.writeFileSync('pigments.h',data)
console.log('dyes',dyes.length,ridge.slice(197,211))

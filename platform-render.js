/* Standalone VioletOS platform prototype. Original Roadkill is unmodified.
 * Canvas is an operation sink in this milestone. No rasterizer is claimed. */
var window=globalThis, parent=globalThis;
var innerWidth=720,innerHeight=1600,devicePixelRatio=2;
var now=0, callbacks=[], listeners={},draws={},local={};
var performance={now:()=>now};
var navigator={userActivation:{hasBeenActive:false},maxTouchPoints:1};
var location={search:"",hash:"",origin:"violet:"};
var localStorage={getItem:k=>cmd("storageGet",{key:k}),setItem:(k,v)=>cmd("storageSet",{key:k,value:v})};
function addEventListener(k,fn){(listeners[k]??=[]).push(fn)}
function removeEventListener(){}
function postMessage(){}
function requestAnimationFrame(fn){callbacks.push(fn);return callbacks.length}
function cancelAnimationFrame(){}
function setTimeout(fn){return 1}
function clearTimeout(){}
function matchMedia(){return {matches:false,addEventListener(){},removeEventListener(){}}}
class Observer{observe(){}disconnect(){}}
var ResizeObserver=Observer,IntersectionObserver=Observer,MutationObserver=Observer;

var trace=[], draws={}, surfaceId=0;
var nativeCommands=[], pathHandles=new Map(), nextPathHandle=1;
function cmd(op,more){
 if(op==="measure"||op==="storageGet"||op==="storageSet")return nativeCanvas(JSON.stringify({op,...more}));
 if(more.path!==undefined){
  if(pathHandles.size>=4096){pathHandles.clear();nativeCommands.push({op:"resetPaths"});}

  let pid=pathHandles.get(more.path);
  if(pid===undefined){pid=nextPathHandle++;pathHandles.set(more.path,pid);nativeCommands.push({op:"pathDef",pid,path:more.path});}
  more={...more,pid};delete more.path;
 }
 nativeCommands.push({op,...more});
}
function flushCanvas(){if(nativeCommands.length){nativeCanvas(JSON.stringify({op:"batch",commands:nativeCommands}));nativeCommands=[]}}

class Path2D {
 constructor(path){this.path=path instanceof Path2D?path.path:(path||"")}
 moveTo(x,y){this.path+=" M"+x+" "+y}
 lineTo(x,y){this.path+=" L"+x+" "+y}
 closePath(){this.path+=" Z"}
 bezierCurveTo(a,b,c,d,e,f){this.path+=" C"+[a,b,c,d,e,f].join(" ")}
 quadraticCurveTo(a,b,c,d){this.path+=" Q"+[a,b,c,d].join(" ")}
 rect(x,y,w,h){this.path+=" M"+x+" "+y+" h"+w+" v"+h+" h"+(-w)+" Z"}
 ellipse(x,y,rx,ry,rotation,start,end,ccw){
 let delta=end-start;
 if(Math.abs(delta)>=Math.PI*2)delta=ccw?-Math.PI*2:Math.PI*2;
 else if(ccw&&delta>0)delta-=Math.PI*2;else if(!ccw&&delta<0)delta+=Math.PI*2;
 let count=Math.max(1,Math.ceil(Math.abs(delta)/(Math.PI/2)));
 const point=t=>[x+Math.cos(rotation)*rx*Math.cos(t)-Math.sin(rotation)*ry*Math.sin(t),y+Math.sin(rotation)*rx*Math.cos(t)+Math.cos(rotation)*ry*Math.sin(t)];
 const deriv=t=>[-Math.cos(rotation)*rx*Math.sin(t)-Math.sin(rotation)*ry*Math.cos(t),-Math.sin(rotation)*rx*Math.sin(t)+Math.cos(rotation)*ry*Math.cos(t)];
 let a=point(start);if(!this.path)this.moveTo(...a);else this.lineTo(...a);
 for(let i=0;i<count;i++){let t0=start+delta*i/count,t1=start+delta*(i+1)/count,k=4/3*Math.tan((t1-t0)/4),p0=point(t0),p1=point(t1),d0=deriv(t0),d1=deriv(t1);this.bezierCurveTo(p0[0]+k*d0[0],p0[1]+k*d0[1],p1[0]-k*d1[0],p1[1]-k*d1[1],...p1)}
 }
 arc(x,y,r,start,end,ccw){this.ellipse(x,y,r,r,0,start,end,ccw)}
}
function makeContext(canvas) {
 let path=new Path2D(),values={fillStyle:"#000",strokeStyle:"#000",globalAlpha:1,lineWidth:1};
 let id=canvas.surfaceId??=++surfaceId;
 let priorWidth=0,priorHeight=0;
 const send=(op,more={})=>{
 draws[op]=(draws[op]||0)+1;
 if(canvas.width!==priorWidth||canvas.height!==priorHeight){cmd("size",{id,w:canvas.width,h:canvas.height});priorWidth=canvas.width;priorHeight=canvas.height}
 return cmd(op,{id,...more});
 };
 let jsStack=[];
 const methods={
 canvas,
 beginPath(){path=new Path2D()},
 fill(p){send("set",{key:"fillStyle",value:values.fillStyle});send("fill",{path:(p instanceof Path2D?p:path).path})},
 stroke(p){send("set",{key:"strokeStyle",value:values.strokeStyle});send("stroke",{path:(p instanceof Path2D?p:path).path})},
 clip(p){send("clip",{path:(p instanceof Path2D?p:path).path})},
 drawImage(src,...args){send("image",{src:src.surfaceId,args})},
 createLinearGradient(...args){return {args,stops:[],addColorStop(at,color){this.stops.push([at,color])}}},
 };
 for(let name of ["moveTo","lineTo","rect","arc","ellipse","bezierCurveTo","quadraticCurveTo","closePath"])methods[name]=(...args)=>path[name](...args);
 methods.save=()=>{jsStack.push({...values});send("save")};methods.restore=()=>{let old=jsStack.pop();if(old)values=old;send("restore")};
 for(let name of ["scale","translate","rotate","transform","setTransform","fillRect","clearRect"])methods[name]=(...args)=>send(name,{args});
 return new Proxy(methods,{get(o,k){return k in o?o[k]:values[k]},set(o,k,value){values[k]=value;send("set",{key:k,value});return true}});
}
var elements={};
class Element {
 constructor(name){this.name=name;this.style={setProperty(){}};this.dataset={};this.classList={add(){},remove(){},toggle(){},contains(){return false}};this.children=[];this.attributes={};this.hidden=false;this.width=720;this.height=1600;this.offsetWidth=360;this.offsetHeight=800;this.parentElement=this;this.innerHTML="";this.textContent=""}
 querySelector(q){
 let key=this.name+" "+q;
 if(!elements[key]) {
   let node=new Element(key);
   if(q==="canvas"&&this.name.endsWith(".vh-end")){node.width=616;node.height=392}
   if(q==="button canvas"){node.width=420;node.height=120}
   elements[key]=node;
 }
 return elements[key];
}
 querySelectorAll(){return []}
 getContext(){return this.context??=makeContext(this)}
 getBoundingClientRect(){return {x:0,y:0,left:0,top:0,right:720,bottom:1600,width:720,height:1600}}
 addEventListener(k,fn){(this.listeners??={})[k]=fn}
 removeEventListener(){}
 setAttribute(k,v){this.attributes[k]=v}
 getAttribute(k){return this.attributes[k]??""}
 hasAttribute(k){return k in this.attributes}
 removeAttribute(k){delete this.attributes[k]}
 toggleAttribute(k,v){if(v)this.attributes[k]="";else delete this.attributes[k]}
 append(...children){this.children.push(...children)}
 appendChild(child){this.append(child);return child}
 replaceChildren(...children){this.children=children}
 getTotalLength(){return cmd("measure",{path:this.attributes.d||""}).length}
 getPointAtLength(t){return cmd("measure",{path:this.attributes.d||"",at:t})}
 closest(){return null}
 animate(){return {cancel(){},finished:Promise.resolve()}}
 dispatchEvent(){} focus(){} blur(){} click(){} setPointerCapture(){}remove(){}attachShadow(){return this}
}
var HTMLElement=Element,CustomEvent=class {constructor(type,o){this.type=type;this.detail=o?.detail}},Event=CustomEvent;
var root=new Element("root");root.dataset.app="roadkill";
var document={querySelector:q=>q===".os-app"?root:(elements[q]??=new Element(q)),createElement:n=>new Element(n),createElementNS:(ns,n)=>new Element(n),addEventListener,removeEventListener,hidden:false,visibilityState:"visible",documentElement:new Element("html"),body:new Element("body")};
var customElements={define(){}};
function getComputedStyle(){return {getPropertyValue:()=>"",width:"720px",height:"1600px"}}

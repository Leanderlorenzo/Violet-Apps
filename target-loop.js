var endOverlayVisible=false;
function standaloneFrame(events,elapsed){
 now=elapsed;
 for(let e of events){
 if(e.kind===7){if(e.value!==1&&e.value!==2)continue;document.hidden=e.value!==1;document.visibilityState=e.value===1?"visible":"hidden";for(let fn of listeners.visibilitychange||[])fn({});continue}
 let canvas=root.querySelector("canvas");
 let eventName=e.kind===1?"pointerdown":e.kind===2?"pointermove":"pointerup";let fn=canvas["on"+eventName]||canvas.listeners?.[eventName];
 if(e.kind===3&&!root.querySelector(".vh-end").hidden&&e.y>780&&e.y<1120){root.querySelector(".vh-end button").onclick?.();continue}
 if(fn&&e.kind<=3)fn({type:e.kind===1?"pointerdown":e.kind===2?"pointermove":"pointerup",pointerId:1,button:0,isTrusted:false,clientX:e.x,clientY:e.y,target:canvas,preventDefault(){},stopImmediatePropagation(){}});
 }
 let queue=callbacks;callbacks=[];for(let fn of queue)fn(now);
 let end=root.querySelector(".vh-end"),canvas=root.querySelector("canvas"),ctx=canvas.getContext("2d");
 ctx.save();ctx.setTransform(1,0,0,1,0,0);
 if(!end.hidden){
 if(!endOverlayVisible){endOverlayVisible=true;
   ctx.fillStyle="rgba(9,9,9,.73)";ctx.fillRect(0,0,720,1600);
   ctx.drawImage(end.querySelector("canvas"),83,490,554,353);
   ctx.drawImage(end.querySelector("button canvas"),166,862,389,111);
 }
 }else{
   endOverlayVisible=false;
   let counter=root.querySelector("strong").querySelector("canvas");
   if(counter.surfaceId)ctx.drawImage(counter,550,60,Math.min(145,counter.width/2),63);
   let hint=root.querySelector(".vh-hint");
   if(!hint.hidden){let hc=hint.querySelector("canvas");if(hc.surfaceId)ctx.drawImage(hc,101,1340,518,81);}
 }
 ctx.restore();flushCanvas();
}

import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
const addr=process.argv[2]||'http://127.0.0.1:7373';
const agent='Mozilla/5.0 (VioletOS; Mobile) Ladybird/1.0 Mobile';
const get=async (url,warm=true)=>{
 const req=await fetch(addr+url,{headers:{'User-Agent':warm?agent:'Browser'}});
 assert.equal(req.status,200,url);
 return req;
};
const page=async (url,warm)=> {
 const t=await (await get(url,warm)).text();
 assert(!t.includes('<script>'));
 const links=Object.fromEntries([...t.matchAll(/href="(\/p\/[^"]+)"/g)].map(m=>[m[1].split('/').pop(),m[1]]));
 const images=[...t.matchAll(/src="(\/f\/[^"]+)"/g)].map(m=>m[1]);
 return {img:images[0],previews:images.slice(1),links};
};
async function load(url){
 const req=await get(url);
 assert.match(req.headers.get('content-type'),/^image\/(png|jpeg)$/);
 const data=Buffer.from(await req.arrayBuffer());
 assert(data.length>5000);
 return [createHash('sha256').update(data).digest('hex'),data.length];
}
assert((await (await get('/',false)).text()).includes('WebAssembly.instantiate'));
let a=await page('/'),b=await page('/v',false);
let n=0,total=0,frames=0;
for(const key of ['begin','hunt','hunt','hunt','hunt','dive','go','dive','left','right','sky','sky','reset','back','reset','new','go']){
 const [actual,size]=await load(a.img);total+=size;frames++;
 assert.equal(actual,(await load(b.img))[0]);
 const preload=new Map();
 for(const p of a.previews){preload.set(p,(await load(p))[0]);n++}
 assert(a.links[key]);
 const prev=a.links[key];
 a=await page(prev);b=await page(b.links[key],false);
 assert.equal((await page(prev)).img,a.img);
 if(preload.has(a.img))assert.equal((await load(a.img))[0],preload.get(a.img));
}
console.log('VioletOS browser passed',frames,'actions and',n,'isolated frame predictions. Identical to uncached play, duplicate taps ignored. Mean frame',Math.round(total/frames),'bytes');

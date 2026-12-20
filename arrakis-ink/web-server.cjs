// Arrakis on VioletOS. Only the game, its frames and game actions are served.
'use strict';
const http=require('node:http'), os=require('node:os'), crypto=require('node:crypto'),fs=require('node:fs'),zlib=require('node:zlib');
const html=fs.readFileSync(fs.existsSync('Arrakis.html')?'Arrakis.html':'dist/Arrakis.html','utf8');
const engine=new WebAssembly.Module(Buffer.from(html.match(/atob\('([A-Za-z0-9+/=]+)'\)/)[1],'base64'));
const port=Number(process.env.ARRAKIS_PORT||7373);
const privateIP=ip=>/^(127\.|192\.168\.|10\.|172\.(1[6-9]|2[0-9]|3[01])\.|169\.254\.)/.test(ip);
const ips=Object.entries(os.networkInterfaces()).sort(([a],[b])=>a==='en0'?-1:b==='en0'?1:0)
 .flatMap(([_,v])=>v).filter(v=>v.family==='IPv4'&&!v.internal&&privateIP(v.address)).map(v=>v.address);
const allowed=new Set(['localhost','127.0.0.1','10.0.2.2',...ips]);
const W=516,H=675;
const {spawnSync}=require('node:child_process');
// Use the local libjpeg-turbo encoder when available. A PNG path keeps
// the launcher portable on Macs that have Node alone.
const jpeg=!process.env.ARRAKIS_PNG&&['/opt/homebrew/bin/cjpeg','/usr/local/bin/cjpeg','/usr/bin/cjpeg'].find(p=>fs.existsSync(p));
function frame(g){
 const p=Buffer.from(g.memory.buffer,g.pixels(),W*H*4);
 if(jpeg){
  const hdr='P6\n'+W+' '+H+'\n255\n';
  const input=Buffer.allocUnsafe(hdr.length+W*H*3);
  input.write(hdr);
  for(let i=0,j=hdr.length;i<p.length;i+=4){input[j++]=p[i];input[j++]=p[i+1];input[j++]=p[i+2]}
  const enc=spawnSync(jpeg,['-quality','87','-optimize'],{input,timeout:950,maxBuffer:1024*1024});
  if(enc.status===0&&enc.stdout?.length>200)return {bytes:enc.stdout,ext:'jpg',type:'image/jpeg'};
 }
 return {bytes:png(p),ext:'png',type:'image/png'};
}
const crcTable=Uint32Array.from({length:256},(_,n)=>{
 for(let i=0;i<8;i++)n=(n&1)?0xedb88320^(n>>>1):n>>>1;
 return n>>>0;
});
function chunk(type,bytes){
 const b=Buffer.allocUnsafe(bytes.length+12);
 b.writeUInt32BE(bytes.length);b.write(type,4);bytes.copy(b,8);
 let crc=-1;for(let i=4;i<b.length-4;i++)crc=crcTable[(crc^b[i])&255]^(crc>>>8);
 b.writeUInt32BE((crc^-1)>>>0,b.length-4);return b;
}
function png(p,W=516,H=675){
 const raw=Buffer.allocUnsafe(H*(1+W*3));
 for(let y=0,i=0,o=0;y<H;y++){
  raw[o++]=1;
  let r=0,b=0,k=0;
  for(let x=0;x<W;x++,i+=4){
   raw[o++]=p[i]-r;raw[o++]=p[i+1]-k;raw[o++]=p[i+2]-b;
   r=p[i];k=p[i+1];b=p[i+2];
  }
 }
 const header=Buffer.alloc(13);header.writeUInt32BE(W);header.writeUInt32BE(H,4);header[8]=8;header[9]=2;
 return Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),chunk('IHDR',header),chunk('IDAT',zlib.deflateSync(raw,{level:2})),chunk('IEND',Buffer.alloc(0))]);
}
const actions=['frame','begin','left','go','right','dive','hunt','next','view','sky','reset','new','back'];
const sessions=new Map();
// Warm the browser image cache for likely actions. Simulation and rendering of
// a preview happen on a private copy and never advance the real player's hunt.
const preview=new WebAssembly.Instance(engine).exports;
function choices(s){
 const g=s.g,mode=g.status(0);
 return mode===0||mode===4?['begin']:mode===3?['back']:g.status(27)?['next']:['hunt','go','dive'];
}
function predict(s,a){
 if(!choices(s).includes(a))return;
 if(s.previews.has(a))return s.previews.get(a);
 new Uint8Array(preview.memory.buffer).set(new Uint8Array(s.g.memory.buffer));
 preview.browserStep(actions.indexOf(a));
 const img=frame(preview);
 s.previews.set(a,img);
 return img;
}
function imageURL(id,n,action){return '/f/'+id+'/'+n+'/'+action+'.'+(jpeg?'jpg':'png')}

function turn(s,action){
 s.below=s.g.browserStep(actions.indexOf(action));
 s.image=s.previews?.get(action)||frame(s.g);
 s.previews=new Map();s.last=action;
 s.n++;s.used=Date.now();
}
function create(){
 if(sessions.size>=6){
  const oldest=[...sessions.values()].sort((a,b)=>a.used-b.used)[0];
  sessions.delete(oldest.id);
 }
 const g=new WebAssembly.Instance(engine).exports;
 g.size(W,H);g.boot(1,0);
 const s={g,id:crypto.randomBytes(10).toString('hex'),n:-1};
 turn(s,'frame');sessions.set(s.id,s);return s;
}
setInterval(()=>{for(const s of sessions.values())if(Date.now()-s.used>3600000)sessions.delete(s.id)},60000).unref();
const legends=['Begin hunt','New hunt','Keep playing','Continue','Left','Hunt','Right','Ahead','Breach','Dive','View','Change sky','Restart','Hunt follows prey. Dive to evade larger worms.'];
const cards=new Map();
function caption(text,style){
 const n=legends.indexOf(text);
 if(n<0)return text;
 const key=n+'-'+style;
 if(cards.has(key))return cards.get(key);
 const width=style===3?656:style===2||n===1||n===2?284:n===0||n===3?420:184;
 // Prediction copies all state just before each turn. Here the spare
 // instance can render fixed UI labels without advancing any active game.
 preview.buttonMark(n,style,width);
 const bytes=png(Buffer.from(preview.memory.buffer,preview.pixels(),width*44*4),width,44);
 const html='<img width="'+(width/2)+'" height="22" alt="'+text+'" src="data:image/png;base64,'+bytes.toString('base64')+'">';
 cards.set(key,html);return html;
}
function page(s,warm){
 const {g,id,n}=s,mode=g.status(0),shot=g.status(27),base='/p/'+id+'/'+n+'/';
 let tap='go',rows=[],help='';
 if(!mode){
  tap='begin';rows=[[['begin','Begin hunt']]];
  help='Hunt follows prey. Dive to evade larger worms.';
 }else if(mode===4){
  tap='begin';rows=[[['begin','New hunt']]];
 }else if(mode===3){
  tap='back';rows=[[['back','Keep playing'],['new','New hunt']]];
 }else if(shot){
  tap='next';rows=[[['next','Continue']]];
 }else{
  rows=[[['left','Left'],['hunt','Hunt'],['right','Right']],[['go','Ahead'],['dive',s.below?'Breach':'Dive']],[['sky','Change sky'],['reset','Restart']]];
 }
 // A narrow divider loads each upcoming image into Ladybird's decoded
 // image cache. Unlike browsers with a preload API, it loads only img tags.
 const dividers=warm&&jpeg?choices(s).map(a=>'<img width="344" height=".5" alt="" src="'+imageURL(id,n+1,a)+'">'):[];
 const table=rows.map((r,i)=>'<table><tr>'+r.map(([a,t])=>'<td colspan="'+(6/r.length)+'"><a class="'+(i===2?'minor':a==='hunt'||a==='begin'||a==='next'?'gold':'key')+'" href="'+base+a+'">'+caption(t,i===2?2:a==='hunt'||a==='begin'||a==='next'?1:0)+'</a></td>').join('')+'</tr></table>'+(dividers[i]||'')).join('');
 return '<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Arrakis</title>'+
 '<style>html,body{background-color:#211711;color:#f6d9b0;margin:0;padding:0;text-align:center;font-family:sans-serif}main{max-width:344px;margin:0 auto}img{max-width:100%;height:auto}td img,p img{vertical-align:middle}table{width:100%;border-spacing:3px;table-layout:fixed}td{padding:1px;text-align:center}a{display:block;text-decoration:none;text-align:center}.key,.gold,.minor{font-size:16px;font-weight:bold;padding:14px 0;color:#ffe2b6;background-color:#543221}.gold{color:#2f1c13;background-color:#f4c88a}.minor{font-weight:normal;font-size:14px;color:#e9bd8e;background-color:#352218;padding:12px 0}p{font-size:13px;color:#e9bd8e}</style></head><body><main>'+
 '<a href="'+base+tap+'"><img width="344" height="450" alt="Arrakis" src="'+imageURL(id,n,s.last)+'"></a>'+table+(help?'<p>'+caption(help,3)+'</p>':'')+'</main></body></html>';
}
const server=http.createServer((req,res)=>{
 const send=(status,body,type='text/html; charset=utf-8')=>{
  res.writeHead(status,{'Content-Type':type,'Cache-Control':'private, no-store','Content-Length':Buffer.byteLength(body),'Referrer-Policy':'no-referrer','X-Content-Type-Options':'nosniff','X-Frame-Options':'DENY'});res.end(body);
 };
 try{
  const warm=/VioletOS|Ladybird/i.test(req.headers['user-agent']);
  const path=req.url.split('?')[0];
  if(!privateIP(req.socket.remoteAddress)||!allowed.has((req.headers.host||'').split(':')[0]))return send(403,'Local network only.');
  if(req.method!=='GET'&&req.method!=='HEAD')return send(405,'GET only');
  if(process.env.ARRAKIS_TRACE)console.log(Date.now(),req.method,path.replace(/[a-f0-9]{20}/,'session'),req.headers['user-agent']?.slice(0,68));
  if((path==='/'&&/VioletOS|Ladybird/i.test(req.headers['user-agent']))||path==='/v'||path==='/v/')return send(200,page(create(),warm));
  if(path==='/'||path==='/Arrakis.html')return send(200,html);
  let m=path.match(/^\/f\/([a-f0-9]{20})\/(\d+)\/([a-z]+)\.(?:png|jpg)$/);
  if(m){
   const s=sessions.get(m[1]);
   const rev=Number(m[2]),action=m[3];
   const img=!s?null:rev===s.n&&s.last===action?s.image:rev===s.n+1?predict(s,action):null;
   return img?send(200,img.bytes,img.type):send(410,'Frame expired.');
  }
  m=path.match(/^\/p\/([a-f0-9]{20})\/(\d+)\/([a-z]+)$/);
  if(!m||!actions.includes(m[3]))return send(404,'Not found');
  const s=sessions.get(m[1]);
  if(!s)return send(200,page(create(),warm));
  // A retry, double tap or history traversal never moves the worm twice.
  if(req.method==='GET'&&Number(m[2])===s.n)turn(s,m[3]);
  return send(200,page(s,warm));
 }catch(e){console.error(e.message);if(!res.headersSent)send(500,'<a href="/v">Open Arrakis</a>');}
});
server.on('error',e=>{console.error(e.code==='EADDRINUSE'?'Port '+port+' is already in use. Check for an existing Arrakis window.':e.message);process.exitCode=1});
server.listen(port,'0.0.0.0',()=>{
 console.log('\n  A R R A K I S    /    VioletOS\n\n  On the same Wi-Fi, open Ladybird and type\n');
 for(const address of ips)console.log('  http://'+address+':'+port+'/');
 if(!ips.length)console.log('  Connect to Wi-Fi and reopen this launcher.');
 console.log('\n  This Mac   http://127.0.0.1:'+port+'/\n  Leave this window open while playing. Press Control-C to stop.\n');
});

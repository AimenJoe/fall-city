'use strict'
// Private art comparison only. Width and height are in sprite pixels, zero-based.
const sharp=require('sharp'),fs=require('fs'),path=require('path'),assert=require('assert/strict')
const sha=b=>require('crypto').createHash('sha256').update(b).digest('hex')
const root=path.resolve(process.argv[2]||'review-out')
const input=fs.readFileSync(path.join(__dirname,'../gait_original/jump-animated.gif'))
const sheet=require('../jump_pack/frames.json')
const picks=[[9,298,154],[10,292,151],[11,292,149],[12,292,148],[13,292,147],[14,292,148],[15,292,150],[16,292,153],[17,292,156],[18,292,164],[22,299,188],[26,310,171]]
const raw={width:192,height:192,channels:4}
const png=async(b,opts)=>sharp(b,{raw:opts||raw}).png({compressionLevel:9}).toBuffer()
function removePaper(p){
 const width=640,n=640*360
 const light=i=>p[i*4]*.21+p[i*4+1]*.72+p[i*4+2]*.07
 const bg=new Uint8Array(n)
 for(let t=0;t<n;t++)if(!bg[t]&&light(t)>197&&p[t*4]-p[t*4+2]<28){
  const q=[t];bg[t]=1
  for(let i=0;i<q.length;i++)for(let d of [-1,1,-width,width]){
   const j=q[i]+d
   if(j>=0&&j<n&&!bg[j]&&Math.abs(j%width-q[i]%width)<=1&&light(j)>197&&p[j*4]-p[j*4+2]<28){bg[j]=1;q.push(j)}
  }
  if(t>0&&(t<width*105||q.length<12))for(let j of q)bg[j]=2
 }
 for(let t=0;t<n;t++){
  const line=Math.floor(t/640)===327&&light(t)>112
  if(bg[t]===1||line)p.fill(0,4*t,4*t+4)
  else if([t-1,t+1,t-width,t+width].some(k=>bg[k]===1)){
   const a=Math.max(.12,Math.min(1,(237-light(t))/170))
   for(let c=0;c<3;c++)p[4*t+c]=Math.max(0,Math.min(255,Math.round((p[4*t+c]-237*(1-a))/a)))
   p[4*t+3]=Math.round(255*a)
  }
 }
 // GIF palette speckles outside the outlined figure. Keep its largest connected component.
 const visited=new Uint8Array(n)
 let main=[]
 for(let i=0;i<n;i++)if(p[4*i+3]&&!visited[i]){
  const q=[i];visited[i]=1
  for(let j=0;j<q.length;j++)for(let d of [-641,-640,-639,-1,1,639,640,641]){
   const k=q[j]+d
   if(!visited[k]&&p[4*k+3]&&Math.abs(k%640-q[j]%640)<2){visited[k]=1;q.push(k)}
  }
  if(q.length>main.length)main=q
 }
 assert(main.length>11000)
 visited.fill(0);for(const i of main)visited[i]=1
 for(let i=0;i<n;i++)if(!visited[i])p.fill(0,4*i,4*i+4)
 return p
}
function bbox(b,from=0,to=191,left=0,right=191){
 let xs=[],ys=[]
 for(let y=from;y<=to;y++)for(let x=left;x<=right;x++)if(b[4*(y*192+x)+3]>=128){xs.push(x);ys.push(y)}
 assert(xs.length>0)
 return [Math.min(...xs),Math.min(...ys),Math.max(...xs),Math.max(...ys)]
}
function read(b){
 const body=bbox(b),legs=bbox(b,134),helmet=bbox(b,body[1],body[1]+8)
 return {body,legs,helmet,legSpan:legs[2]-legs[0]+1,headWidth:helmet[2]-helmet[0]+1}
}
async function decode(bytes,expected){
 const src=sharp(bytes,{animated:true}),{width,pageHeight,pages,delay,loop}=await src.metadata()
 assert.equal(sha(bytes),expected)
 assert.deepEqual([width,pageHeight,pages,loop],[640,360,30,0])
 assert.deepEqual(delay,Array(30).fill(100))
 const rgba=await src.ensureAlpha().raw().toBuffer()
 const all=Array.from({length:30},(_,i)=>rgba.subarray(i*921600,(i+1)*921600))
 const hashes=all.map(sha)
 assert.equal(new Set(hashes).size,30)
 return {all,meta:{source:sha(bytes),widthSource:width,pageHeight,pages,delay,loop,hashes}}
}
async function downsample(bytes,cx,cy,top,name){
 const b=removePaper(Buffer.from(bytes))
 const crop={left:cx-156,top:cy-143,width:312,height:325}
 const sample=Buffer.alloc(312*325*4)
 for(let j=0;j<325&&j+crop.top<360;j++){
  const pos=((j+crop.top)*640+crop.left)*4
  b.copy(sample,j*312*4,pos,pos+312*4)
 }
 fs.writeFileSync(path.join(root,'cut-'+name+'.png'),await png(sample,{width:312,height:325,channels:4}))
 const small=await sharp(sample,{raw:{width:312,height:325,channels:4}}).resize(72,75,{kernel:'lanczos3'}).raw().toBuffer()
 const c=Buffer.alloc(192*192*4)
 for(let y=0;y<75;y++)small.copy(c,((top+y)*192+60)*4,y*288,y*288+288)
 for(let j=0;j<c.length;j+=4)if(c[j+3]<8)c.fill(0,j,j+4)
 require('../gait_pack/mask.cjs').clean(c,192)
 return {c,crop}
}
const readSheet=(ref,x,y)=>sharp(ref).extract({left:x,top:y,width:192,height:192}).raw().toBuffer()
const exporter=require('../breathing_pack/common.cjs')
async function leap(){
 const {all,meta}=await decode(input,'524c7476f95791ecc53c0a9c53d7175d57bfd4e6087627beaa2e580394d1fbdf')
 const ref=fs.readFileSync(path.join(__dirname,'../jump_pack/jump.png'))
 assert.equal(sha(ref),sheet.atlasSHA256)
 const cells=[],frames=[]
 for(let [index,[gifFrame,cx,cy]] of picks.entries()){
  const top=index<10?78:index===10?84:80
  const {c,crop}=await downsample(all[gifFrame],cx,cy,top,'jump-'+gifFrame)
  const [x,y]=sheet.frames[index].atlas
  const current=await readSheet(ref,x,y)
  const trial=read(c),existing=read(current)
  const boots=p=>[bbox(p,140,160,60,99)[3],bbox(p,140,160,100,130)[3]]
  if(index>=10){trial.soles=boots(c);existing.soles=boots(current)}
  const f={index,gifFrame,crop,poseInclusive:sheet.frames[index].poseInclusive,belt:[96,top+33],trial,existing}
  cells.push(c);frames.push(f)
 }
 const dest=path.join(root,'jump');fs.mkdirSync(dest,{recursive:true})
 await exporter(dest,'trial-only',cells,4,{...meta,sheet:sha(ref),frames})
}
function motion(cells){
 const f=n=>+n.toFixed(3)
 return cells.map((c,i)=>{
  const next=cells[(i+1)%cells.length]
  let a=0,rgb=0,width=0,upperEdge=0
  for(let j=0;j<c.length;j+=4){
   const u=c[j+3]/255,v=next[j+3]/255,y=Math.floor(j/768)
   if(y>=98&&y<106)width+=u/8
   if(y<109)upperEdge+=Math.abs(u-v)
   a+=Math.abs(u-v)
   for(let k=0;k<3;k++)rgb+=Math.abs(u*c[j+k]-v*next[j+k])/765
  }
  return {chest:f(width),edge:f(a),upperEdge:f(upperEdge),color:f(rgb)}
 })
}
async function breathe(){
 const original=fs.readFileSync(path.join(__dirname,'../gait_original/breathing-animated.gif'))
 const {all,meta}=await decode(original,'3484a3b86e2d4e3c09323458e1b80aa57661741bad894032e2b7d5e67f300f31')
 const ref=fs.readFileSync(path.join(__dirname,'../breathing_pack/breathing.png'))
 assert.equal(sha(ref),require('../breathing_pack/frames.json').atlasSHA256)
 const idle=await readSheet(path.join(__dirname,'../idle_pack/idle.png'),0,0)
 const frames=[],cells=[],base=[]
 for(let [i,gifFrame] of [2,7,12,17,22,27].entries()){
  const {c,crop}=await downsample(all[gifFrame],311,153,76,'breath-'+gifFrame)
  const before=bbox(c)
  for(let y=0;y<192;y++)for(let x=0;x<192;x++)if(y<94||y>=109){
   const j=(y*192+x)*4;idle.copy(c,j,j,j+4)
  }
  assert.deepEqual(bbox(c),[88,79,108,150])
  frames.push({index:i,gifFrame,crop,top:76,before})
  cells.push(c);base.push(await readSheet(ref,i*192,0))
 }
 const trial=motion(cells),existing=motion(base)
 frames.forEach((f,i)=>Object.assign(f,{trial:trial[i],existing:existing[i]}))
 console.log(trial,existing)
 const dest=path.join(root,'breath');fs.mkdirSync(dest,{recursive:true})
 await exporter(dest,'breathing',cells,6,{...meta,sheet:sha(ref),frames})
}
;(async()=>{fs.mkdirSync(root,{recursive:true});await leap();await breathe()})().catch(e=>{console.error(e);process.exitCode=1})

'use strict'
const fs=require('node:fs'),path=require('node:path'),sharp=require('sharp'),assert=require('node:assert/strict')
const sha=b=>require('node:crypto').createHash('sha256').update(b).digest('hex')
const out=path.resolve(process.argv[2]||'breath-export')
const raw={width:135,height:351,channels:4},cell={width:192,height:192,channels:4}
const png={compressionLevel:9,adaptiveFiltering:false}
const write=(f,b)=>fs.writeFileSync(path.join(out,f),b)
const save=async(f,p,s=cell)=>write(f,await sharp(p,{raw:s}).png(png).toBuffer())
function cut(p){
 const w=135,H=351,bg=new Uint8Array(w*H),q=[0,303*w+68]
 const light=i=>p[i*4]*.21+p[i*4+1]*.72+p[i*4+2]*.07
 for(const i of q){assert(light(i)>200);bg[i]=1}
 for(let t=0;t<q.length;t++)for(const d of [-1,1,-w,w]){
 const i=q[t]+d
 if(i>=0&&i<bg.length&&!bg[i]&&light(i)>197){q.push(i);bg[i]=1}
 }
 for(let i=0;i<bg.length;i++)if(bg[i])p.fill(0,4*i,4*i+4)
 else if(bg[i-1]||bg[i+1]||bg[i-w]||bg[i+w]){
 const a=Math.max(.1,Math.min(1,(234-light(i))/184))
 for(let c=0;c<3;c++)p[i*4+c]=Math.max(0,Math.min(255,Math.round((p[i*4+c]-234*(1-a))/a)))
 p[i*4+3]=Math.round(255*a)
 }
 return p
}
const extent=(b,x0,y0,x1,y1)=>{
 let x=[],y=[]
 for(let j=y0;j<y1;j++)for(let i=x0;i<x1;i++)if(b[(192*j+i)*4+3]>=128){x.push(i);y.push(j)}
 return [Math.min(...x),Math.min(...y),Math.max(...x),Math.max(...y)]
}
;(async()=>{
 fs.mkdirSync(out,{recursive:true})
 const source=fs.readFileSync(path.join(__dirname,'../gait_original/breathing-gemini.webp'))
 assert.equal(sha(source),'08cdfed05987e76fd75b2ace1443a95774934211832bc5cb2decc86e74cedf0a')
 const ref=fs.readFileSync(path.join(__dirname,'../idle_pack/idle.png'))
 assert.equal(sha(ref),'43d4f8281b0038e78b2ffcbc0bf2b965b79a04f0e8c7284c568a3f89ea06dded')
 const idle=await sharp(ref).raw().toBuffer()
 const frames=[],cells=[],originals=[]
 for(let i=0;i<6;i++){
 const crop={left:[214,595,975][i%3],top:i<3?21:381,width:135,height:351}
 const p=cut(await sharp(source).extract(crop).ensureAlpha().raw().toBuffer())
 await save('source-'+i+'.png',p,raw)
 const tiny=await sharp(p,{raw}).resize(30,78,{kernel:'lanczos3'}).raw().toBuffer()
 const b=Buffer.alloc(192*192*4)
 for(let y=0;y<78;y++)tiny.copy(b,((75+y)*192+81)*4,y*120,y*120+120)
 for(let j=0;j<b.length;j+=4)if(b[j+3]<8)b.fill(0,j,j+4)
 require('../gait_pack/mask.cjs').clean(b,192)
 await save('raw-'+i+'.png',b)
 originals.push(b)
 const aligned=Buffer.from(b)
 for(let y=0;y<192;y++)for(let x=0;x<192;x++){
 const pin=y<94||y>=124||(y>=109&&x>=96&&x<103)
 if(pin){let j=(y*192+x)*4;idle.copy(aligned,j,j,j+4)}
 }
 await save('cell-'+i+'.png',aligned)
 cells.push(aligned)
 frames.push({index:i,crop,beginTick:i*18,endExclusive:i*18+18,rawBody:extent(b,0,0,192,192),rawHelm:extent(b,80,75,111,85),body:extent(aligned,0,0,192,192),chest:extent(aligned,80,98,112,106),soleNear:extent(aligned,87,139,99,151),soleFar:extent(aligned,101,139,110,151)})
 }
 console.log(frames.map(f=>[f.rawBody,f.rawHelm,f.chest]))
 const montage=async(name,arr)=>{
 let tiles=[]
 for(let [i,b] of arr.entries())tiles.push({input:await sharp(b,{raw:cell}).extract({left:76,top:74,width:42,height:80}).resize(126,240,{kernel:'nearest'}).png().toBuffer(),left:i*126,top:0})
 await sharp({create:{width:arr.length*126,height:240,channels:3,background:'#8aa3ae'}}).composite(tiles).png().toFile(out+'/'+name)
 }
 await montage('raw.png',[idle,...originals]);await montage('proof.png',[idle,...cells])
 for(const [i,b] of cells.entries()){
  const next=cells[(i+1)%6]
  let width=0,change=0,edge=0
  for(let t=0;t<b.length;t+=4){
   const y=Math.floor(t/768),a=b[t+3]/255,u=next[t+3]/255
   if(y>=98&&y<106)width+=a/8
   for(let c=0;c<3;c++)change+=Math.abs(b[t+c]*a-next[t+c]*u)/765
   edge+=Math.abs(u-a)
  }
  const f=frames[i],r=x=>+x.toFixed(3)
  assert.deepEqual(f.body,[88,79,108,150])
  assert.equal(f.soleNear[3],150);assert.equal(f.soleFar[3],150)
  assert(b.subarray(0,94*768).equals(idle.subarray(0,94*768)))
  assert(b.subarray(124*768).equals(idle.subarray(124*768)))
  f.meanChestWidth=r(width);f.nextAlphaL1=r(edge);f.nextPremultRgbL1=r(change)
  console.log(i,f.meanChestWidth,f.nextAlphaL1,f.nextPremultRgbL1)
 }
 await require('./common.cjs')(out,'breathing',cells,6,{source:sha(source),idle:sha(ref),ticks:108,hz:60,frames})
})().catch(e=>{console.error(e);process.exitCode=1})

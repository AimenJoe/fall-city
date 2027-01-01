'use strict'
const sharp=require('sharp'),fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),hash=x=>require('node:crypto').createHash('sha256').update(x).digest('hex')
const root=path.resolve(process.argv[2]||'export'),manifest=require(root+'/frames.json')
const file=s=>fs.readFileSync(root+'/'+s)
const raws=async s=>sharp(file(s)).ensureAlpha().raw().toBuffer()
function islands(b,w,threshold){
 const alpha=Uint8Array.from({length:b.length/4},(_,i)=>+(b[i*4+3]>=threshold))
 let sizes=[]
 for(let k=0;k<alpha.length;k++)if(alpha[k]){
 const q=[k];alpha[k]=0
 for(let i=0;i<q.length;i++)for(let d of [-1,1,-w,w,-w-1,-w+1,w-1,w+1]){
 const j=q[i]+d;if(alpha[j]){alpha[j]=0;q.push(j)}
 }
 sizes.push(q.length)}
 sizes.sort((a,b)=>b-a);return sizes.slice(1).reduce((a,b)=>a+b,0)
}
;(async()=>{
 const common=await raws('gait-bare.png')
 assert.equal(hash(file('gait-bare.png')),manifest.candidateSha256)
 const data={}
 for(let [tag,m] of Object.entries(manifest.modes)){
 let cells=[],bounds=[],detached=[],crowns=[],bright=[],widths=[],contact=[]
 for(let f of m.frames){
 const id=String(f.index).padStart(2,'0'),key=tag+'/cell192/'+id+'.png',big=tag+'/rgba640/'+id+'.png'
 assert.equal(hash(file(key)),f.cellSha256);assert.equal(hash(file(big)),f.rgba640Sha256)
 const a=await raws(key),b=await raws(big)
 cells.push(a)
 assert.equal(a.length,192*192*4);assert.equal(b.length,640*360*4)
 const [l,t,r,d,n]=f.opaqueBoundsAndCount
 bounds.push([l,t,r,d,n]);detached.push([islands(a,192,8),islands(a,192,128),islands(b,640,128)])
 let x0=640,x1=0,light=0
 for(let i=0;i<640*360;i++)if(b[i*4+3]){
 const x=i%640,y=i/640|0
 if(y<=f.measure.top+35){x0=Math.min(x0,x);x1=Math.max(x1,x);light+=+(b[i*4]>185&&b[i*4+1]>155&&b[i*4+3]>=128)}
 if(y>=f.measure.line[0])assert(b[(i-640)*4+3]>0)
 }
 bright.push(light);crowns.push((x0+x1)/2);widths.push(x1-x0+1)
 }
 const test=(data,cols,ids,off=0)=>{for(let [i,k] of ids.entries()){
 let pos=i+off
 for(let y=0;y<192;y++){
 const p=(((pos/cols|0)*192+y)*192*cols+(pos%cols)*192)*4
 assert(cells[k].subarray(y*768,(y+1)*768).equals(data.subarray(p,p+768)))
 }}}
 test(await raws(tag+'/all30.png'),6,cells.map((_,k)=>k))
 test(await raws(tag+'/loop.png'),6,m.nativeLoop.frames)
 test(await raws(tag+'/phase16.png'),4,m.cycle.map(c=>c.source))
 test(common,16,m.cycle.map(c=>c.source),tag==='walk'?0:16)
 const range=x=>[Math.min(...x),Math.max(...x)]
 data[tag]={duration:m.totalMs,cellCount:cells.length,identicalSheetPixels:true,sourceCrownMidX:range(crowns),helmetWidth:range(widths),brightPixels:range(bright),height128:range(bounds.map(b=>b[3]-b[1]+1)),detachedMaxAt8_128_full128:[0,1,2].map(i=>Math.max(...detached.map(row=>row[i]))),detachedFrames:detached.map((a,i)=>[i,...a]).filter(x=>x.slice(1).some(Boolean)),supportBottom:m.cycle.map(c=>[c.source,c.stance,bounds[c.source][3]])}
 }
 fs.writeFileSync(root+'/checks.json',JSON.stringify(data,null,2)+'\n')
 console.log(JSON.stringify(data))
})().catch(e=>{console.error(e);process.exitCode=1})

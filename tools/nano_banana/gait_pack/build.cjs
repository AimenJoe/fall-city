'use strict'
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),sharp=require('sharp'),isolate=require('./mask.cjs')
const dir=path.resolve(process.argv[2]||'export'),source=path.resolve(__dirname,'../gait_original')
if([source,__dirname].includes(dir))throw Error('choose a separate output directory')
const sha=b=>crypto.createHash('sha256').update(b).digest('hex')
const png={compressionLevel:9,adaptiveFiltering:false}
const raw={width:640,height:360,channels:4},width=192,height=192,scale=146/640
const round=n=>+n.toFixed(4),id=n=>String(n).padStart(2,'0')
const cfg={
 walk:{hash:'1754295dbd33cfdb4f93a373ed32af3273b97c89ba72e4cb7dfd75c3369e6bc4',
  sequence:[0,1,2,3,5,6,7,8,9,10,11,12,13,14,15,16],loop:[0,17],distance:66,ground:339,pelvisX:292,
  support:[[337,322,310,294,271,254,242,224,213],[329,317,301,290,273,261,250,233,218]],
  toe:[[388,375,364,347,324,306,295,277,265],[384,373,356,344,326,318,303,286,272]]},
 run:{hash:'dad674cfa2e98d11820548fe2b402a8501f6105fecae3b49e1d52530d47d7087',
  sequence:[10,11,12,13,14,1,2,2,3,4,5,6,7,8,9,9],loop:[1,15],distance:132,ground:335,pelvisX:293,
  support:[[333,288,260,226,205],[324,296,268,224,203]],
  toe:[[385,344,315,268,236],[376,351,322,280,251]]}
}
const out=(name,b)=>{const f=path.join(dir,name);fs.mkdirSync(path.dirname(f),{recursive:true});fs.writeFileSync(f,b)}
async function atlas(tiles,cols){
 const w=width*cols,h=height*Math.ceil(tiles.length/cols),pixels=Buffer.alloc(w*h*4)
 for(const [i,tile] of tiles.entries()){
  const data=await sharp(tile).raw().toBuffer()
  for(let y=0;y<height;y++){
   const dest=((Math.floor(i/cols)*height+y)*w+(i%cols)*width)*4
   data.copy(pixels,dest,y*width*4,(y+1)*width*4)
  }
 }
 return sharp(pixels,{raw:{width:w,height:h,channels:4}}).png(png).toBuffer()
}
function overlap(a,b){
 let both=0,either=0
 for(let i=3;i<a.length;i+=4){let u=a[i]>=128,v=b[i]>=128;both+=u&&v;either+=u||v}
 return round(both/either)
}
function bounds(p,w,threshold){
 let x0=w,x1=0,y0=Infinity,y1=0,count=0
 for(let i=0;i<p.length/4;i++)if(p[4*i+3]>=threshold){
 let x=i%w,y=(i/w)|0;x0=Math.min(x,x0);x1=Math.max(x,x1);y0=Math.min(y,y0);y1=Math.max(y,y1);count++}
 return [x0,y0,x1,y1,count]
}
function drift(c){
 const half=c.distance/16,result=[]
 for(let side=0;side<2;side++){
 let roll=c.distance===66?5:2
 for(const part of ['heel','toe']){
 let track=(part==='heel'?c.support:c.toe)[side].map((x,i)=>round((x-c.pelvisX)*scale+half*i))
 let window=part==='heel'?track.slice(0,roll+1):track.slice(roll)
 result.push({side:side?'near':'far',part,nominalContactX:window,span:round(Math.max(...window)-Math.min(...window))})
 }}
 return result
}
;(async()=>{
 const manifest={reviewOnly:true,sourceDate:'2027-01-01',source:'User-supplied Nano Banana, original GIFs in ../gait_original',toolchain:{node:process.version,sharp:sharp.versions.sharp,vips:sharp.versions.vips},
  pixelFormat:'straight alpha RGBA8',cell:[192,192],pivot:[96,151],base:41,resize:[146,82],paste:[29,74],threshold:128,coordinates:'zero-based pixel indices, bounds inclusive, y down',modes:{}}
 let combined=[]
 for(const [mode,c] of Object.entries(cfg)){
 const gif=fs.readFileSync(path.join(source,mode+'.gif'))
 if(sha(gif)!==c.hash)throw Error('source mismatch')
 const v=sharp(gif,{animated:true}),m=await v.metadata()
 if(m.width!==640||m.pageHeight!==360||m.pages!==30||m.loop!==0||m.delay.length!==30||m.delay.some(d=>d!==100))throw Error('invalid source')
 const all=await v.ensureAlpha().raw().toBuffer(),frames=[],masks=[],tiles=[]
 for(let i=0;i<30;i++){
 const p=all.subarray(i*921600,(i+1)*921600)
 const {output,measure}=isolate(p,640,360)
 isolate.clean(output,640)
 if(measure.line.at(-1)!==c.ground||measure.other>10)throw Error(mode+i+' mask')
 const full=await sharp(output,{raw}).png(png).toBuffer()
 out(mode+'/rgba640/'+id(i)+'.png',full)
 const resized=await sharp(output,{raw}).resize(146,82,{fit:'fill',kernel:'lanczos3'}).raw().toBuffer()
 const cell=Buffer.alloc(192*192*4)
 for(let y=0;y<82;y++)resized.copy(cell,((74+y)*192+29)*4,y*146*4,(y+1)*146*4)
 for(let j=0;j<cell.length;j+=4)if(cell[j+3]<8)cell.fill(0,j,j+4)
 isolate.clean(cell,192)
 const tile=await sharp(cell,{raw:{width,height,channels:4}}).png(png).toBuffer()
 out(mode+'/cell192/'+id(i)+'.png',tile)
 const box=bounds(cell,192,128)
 if(box[0]<4||box[1]<4||box[2]>187||box[3]>151)throw Error(mode+i+' cell')
 frames.push({index:i,timeMs:i*100,durationMs:m.delay[i],measure,opaqueBoundsAndCount:box,sourceDecodedSha256:sha(p),rgba640Sha256:sha(full),cellSha256:sha(tile)})
 masks.push(output); tiles.push(tile)
 }
 const [start,end]=c.loop
 const ious=(ids)=>ids.map((i,j)=>overlap(masks[i],masks[ids[(j+1)%ids.length]]))
 const native=Array.from({length:end-start},(_,i)=>i+start)
 const cycle=c.sequence.map((i,j)=>({phase:j,source:i,slot:(mode==='walk'?32:48)+j,travel:j*c.distance/16,stance:mode==='walk'?([0,7,8].includes(j)?'both':j<8?'far':'near'):j%8>=5?'air':j<8?'far':'near',held:j>0&&c.sequence[j-1]===i}))
 const selected=c.sequence.map(i=>tiles[i])
 out(mode+'/all30.png',await atlas(tiles,6))
 out(mode+'/loop.png',await atlas(native.map(i=>tiles[i]),6))
 out(mode+'/phase16.png',await atlas(selected,4))
 manifest.modes[mode]={sourceSha256:c.hash,sourceCanvas:[640,360],loopCount:m.loop,totalMs:m.delay.reduce((a,b)=>a+b),frames,sourcePivotEstimate:[c.pelvisX,c.ground+1],nativeLoop:{start,endExclusive:end,frames:native,ms:native.length*100,anchorIoU:overlap(masks[start],masks[end]),adjacentIoUIncludingSeam:ious(native)},distance:c.distance,cycle,phaseIoUIncludingSeam:ious(c.sequence),heelXEstimate:c.support,toeXEstimate:c.toe,driftEstimate:drift(c)}
 combined.push(...selected)
 }
 const full=await atlas(combined,16)
 out('gait-bare.png',full)
 manifest.candidateSha256=sha(full)
 out('frames.json',Buffer.from(JSON.stringify(manifest,null,2)+'\n'))
 console.log(manifest.candidateSha256)
})().catch(e=>{console.error(e);process.exitCode=1})

'use strict'
const fs=require('node:fs'),path=require('node:path'),sharp=require('sharp'),assert=require('node:assert/strict')
const sha=b=>require('node:crypto').createHash('sha256').update(b).digest('hex')
const out=path.resolve(process.argv[2]||'jump-export')
const w=196,h=266,raw={width:w,height:h,channels:4},cell={width:192,height:192,channels:4}
const save=async(f,p,s=cell)=>sharp(p,{raw:s}).png({compressionLevel:9}).toFile(path.join(out,f))
const poses=[[67,68],[69,71],[72,74],[75,76],[77,79],[80,81],[82,83],[84,84],[85,86],[87,89],[90,92],[93,95]]
// Visual centre of belt, in original source coordinates. No implied change to the physical body.
const belt=[[200,163],[446,153],[693,140],[939,139],[200,416],[446,425],[692,432],[935,435],[200,702],[447,722],[686,745],[938,720]]
const clamp=x=>Math.max(0,Math.min(1,x))
function removeBackground(p){
 const light=i=>.21*p[i*4]+.72*p[i*4+1]+.07*p[i*4+2]
 const paper=i=>light(i)>197&&p[4*i]-p[4*i+2]<28
 const bg=new Uint8Array(w*h)
 for(let t=0;t<w*h;t++)if(!bg[t]&&paper(t)){
  const q=[t];bg[t]=1
  for(let i=0;i<q.length;i++)for(let d of [-1,1,-w,w]){
   const j=q[i]+d
   if(j>=0&&j<w*h&&!bg[j]&&Math.abs(j%w-q[i]%w)<=1&&paper(j)){bg[j]=1;q.push(j)}
  }
  if(t>0&&(t<w*80||q.length<10))for(let j of q)bg[j]=2
 }
 for(let t=0;t<w*h;t++)if(bg[t]===1)p.fill(0,4*t,4*t+4)
 else if([t-1,t+1,t-w,t+w].some(k=>bg[k]===1)){
  const a=Math.max(.10,clamp((234-light(t))/184))
  for(let c=0;c<3;c++)p[4*t+c]=Math.round(255*clamp((p[4*t+c]-234*(1-a))/(a*255)))
  p[4*t+3]=Math.round(255*a)
 }
 return p
}
function bounds(p,x0=0,y0=0,x1=191,y1=191){
 let x=[],y=[]
 for(let j=y0;j<=y1;j++)for(let i=x0;i<=x1;i++)if(p[(192*j+i)*4+3]>=128){x.push(i);y.push(j)}
 return [Math.min(...x),Math.min(...y),Math.max(...x),Math.max(...y)]
}
;(async()=>{
 fs.mkdirSync(out,{recursive:true})
 const source=fs.readFileSync(path.join(__dirname,'../gait_original/jump-gemini.webp'))
 assert.equal(sha(source),'0697503c82d78988940fba7f347044f09d159690684f5283cc465b7a11289bd7')
 const padded=await sharp(source).extend({top:0,left:0,right:0,bottom:30,background:'#ebe8e0'}).png().toBuffer()
 const frames=[],cells=[]
 for(let [i,[cx,cy]] of belt.entries()){
  const crop={left:cx-98,top:cy-126,width:w,height:h}
  const p=removeBackground(await sharp(padded).extract(crop).ensureAlpha().raw().toBuffer())
  await save('source-'+i+'.png',p,raw)
  // Far shin and sole on the two ground poses only. Hold knee, nearer leg and upper body.
  if(i>=10){
   const src=Buffer.from(p),split=i===10?102:101
   for(let y=155;y<h;y++)for(let x=split;x<w;x++){
    const shift=9*clamp((y-155)/51)*clamp((x-split)/10)
    const v=y-shift,k=Math.floor(v),frac=v-k
    for(let c=0;c<4;c++)p[(y*w+x)*4+c]=Math.round(src[(k*w+x)*4+c]*(1-frac)+src[((k+1)*w+x)*4+c]*frac)
   }
  }
  const shift=[0,0,0,0,0,0,0,0,0,2,11,4][i],top=76+shift
  const tiny=await sharp(p,{raw}).resize(56,76,{kernel:'lanczos3'}).raw().toBuffer()
  const b=Buffer.alloc(192*192*4)
  for(let y=0;y<76;y++)tiny.copy(b,((top+y)*192+68)*4,y*224,y*224+224)
  for(let j=0;j<b.length;j+=4)if(b[j+3]<8)b.fill(0,j,j+4)
  require('../gait_pack/mask.cjs').clean(b,192)
  await save('cell-'+i+'.png',b)
  cells.push(b)
  const body=bounds(b),helmet=bounds(b,70,body[1],124,body[1]+8)
  frames.push({index:i,poseInclusive:poses[i],crop,beltSource:[cx,cy],beltCell:[96,top+36],body,helmet,lowerLeft:bounds(b,70,137,98,170),lowerRight:bounds(b,99,137,125,170),farBootShiftSource:i>=10?9:0})
  console.log(i+1,body,helmet,frames.at(-1).lowerLeft,frames.at(-1).lowerRight)
 }
 for(const f of frames.slice(-2)){
  assert.equal(f.lowerLeft[3],150);assert.equal(f.lowerRight[3],150)
 }
 for(const f of frames.slice(0,9))assert.equal(f.body[1],82)
 for(let pose=67;pose<=95;pose++)assert.equal(frames.filter(f=>pose>=f.poseInclusive[0]&&pose<=f.poseInclusive[1]).length,1)
 const tiles=[]
 for(let [i,b] of cells.entries())tiles.push({input:await sharp(b,{raw:cell}).extract({left:66,top:74,width:60,height:82}).resize(180,246,{kernel:'nearest'}).png().toBuffer(),left:i%4*182,top:Math.floor(i/4)*248})
 await sharp({create:{width:726,height:742,channels:3,background:'#8aa3ae'}}).composite(tiles).png().toFile(out+'/proof.png')
 await require('../breathing_pack/common.cjs')(out,'jump',cells,4,{source:sha(source),hz:60,landingPoses:[90,91,92,93,94,94,95,95],frames})
})().catch(e=>{console.error(e);process.exitCode=1})

'use strict'
const sharp=require('sharp'),assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path')
const sha=b=>require('node:crypto').createHash('sha256').update(b).digest('hex')
const out=path.resolve(process.argv[2]||'forward-review')
const source=fs.readFileSync(path.join(__dirname,'../gait_original/jump-forward-gemini.gif'))
assert.equal(sha(source),'2a98d8edefb825b36d3d058c30f251da76fb0ca2f757643011729c5c2f0cb6bc')
const poses=require('../jump_pack/frames.json').frames
// [index, belt centre x, y, target height of belt in cell]. One stride only.
const marks=[[6,311,191,111],[7,310,176,110],[8,310,167,110],[9,310,162,110],[10,310,159,110],[11,310,157,110],[12,310,158,110],[13,310,163,110],[14,310,172,110],[15,310,183,111],[16,312,200,0],[19,316,200,0]]
const cell={width:192,height:192,channels:4}
function removePaper(p,top){
 const width=640,n=640*360
 const light=i=>p[i*4]*.21+p[i*4+1]*.72+p[i*4+2]*.07
 const bg=new Uint8Array(n)
 for(let t=0;t<n;t++)if(!bg[t]&&light(t)>197&&p[t*4]-p[t*4+2]<28){
  const q=[t];bg[t]=1
  for(let i=0;i<q.length;i++)for(let d of [-1,1,-width,width]){
   const j=q[i]+d
   if(j>=0&&j<n&&!bg[j]&&Math.abs(j%width-q[i]%width)<=1&&light(j)>197&&p[j*4]-p[j*4+2]<28){bg[j]=1;q.push(j)}
  }
  if(t>0&&(t<width*(top+36)||q.length<12))for(let j of q)bg[j]=2
 }
 for(let t=0;t<n;t++){
  if(bg[t]===1)p.fill(0,4*t,4*t+4)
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
 assert(main.length>6000)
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
function measure(b){
 let top=360,bottom=-1,lo=640,hi=0
 for(let i=0;i<640*360;i++)if(b[4*i+1]<160){
  const y=Math.floor(i/640),x=i%640
  top=Math.min(top,y);bottom=y
  if(y-top<32){lo=Math.min(lo,x);hi=Math.max(hi,x)}
 }
 return {top,bottom,height:bottom+1-top,hat:hi+1-lo}
}
;(async()=>{
 fs.mkdirSync(out,{recursive:true})
 const im=sharp(source,{animated:true}),info=await im.metadata()
 assert.equal(info.pages,30);assert(info.delay.every(d=>d===100));assert.equal(info.width,640);assert.equal(info.pageHeight,360)
 const data=await im.ensureAlpha().raw().toBuffer(),cells=[],frames=[],survey=[],tiles=[]
 for(let i=0;i<30;i++){
  const p=data.subarray(i*921600,(i+1)*921600)
  const m=measure(p)
  survey.push({i,...m,rgba:sha(p)})
  const row=marks.find(r=>r[0]===i)
  if(!row)continue
  const [,x,y,target]=row
  // Erase grey horizon without erasing dark shoe leather across that line.
  for(let j=335*640;j<341*640;j++)if(p[4*j+1]>106&&p[4*j]-p[4*j+2]<24){
   p[4*j]=237;p[4*j+1]=234;p[4*j+2]=228
  }
  const scale=(14.4/m.hat+29.8/(y-m.top))/2
  const len=Math.round(96/scale)+(i===7?9:0)
  const left=x-Math.floor(len/2),top=m.top-12
  const part=await sharp(Buffer.concat([removePaper(p,m.top),Buffer.alloc(640*180*4)]),{raw:{width:640,height:540,channels:4}})
    .extract({left,top,width:len,height:len}).resize(96,96,{kernel:'lanczos3'}).raw().toBuffer()
  const b=Buffer.alloc(192*192*4)
  let bottom=95
  while(bottom>0&&!part.subarray(bottom*384,(bottom+1)*384).some((a,k)=>k%4===3&&a>=128))bottom--
  const oy=target?Math.min(150-bottom,Math.round(target-(y-top)*96/len)):150-bottom
  for(let r=0;r<96;r++)part.copy(b,((oy+r)*192+48)*4,r*384,(r+1)*384)
  for(let j=0;j<b.length;j+=4)if(b[j+3]<8)b.fill(0,j,j+4)
  require('../gait_pack/mask.cjs').clean(b,192)
  const body=bbox(b),helmet=bbox(b,body[1],body[1]+8),legs=bbox(b,130)
  const f={index:cells.length,sourceIndex:i,poseInclusive:poses[cells.length].poseInclusive,
    beltSource:[x,y],crop:[left,top,len,len],scale:96/len,origin:[48,oy],
    beltY:Math.round((oy+(y-top)*96/len)*10)/10,body,helmet,legs}
  console.log(i,body,helmet[2]-helmet[0]+1,f.beltY,legs)
  if(i>=16)assert.equal(body[3],150)
  const index=cells.length
  tiles.push({input:await sharp(b,{raw:cell}).extract({left:60,top:74,width:72,height:82}).resize(216,246,{kernel:'nearest'}).png().toBuffer(),left:index%4*217,top:Math.floor(index/4)*247})
  await sharp(b,{raw:cell}).png().toFile(out+'/cell-'+index+'.png')
  cells.push(b);frames.push(f)
 }
 assert.equal(new Set(survey.map(m=>m.rgba)).size,30)
 await sharp({create:{width:868,height:741,channels:3,background:'#758996'}}).composite(tiles).png().toFile(out+'/proof.png')
 await require('../breathing_pack/common.cjs')(out,'forward',cells,4,{source:sha(source),delay:info.delay,survey,hz:60,frames})
})().catch(e=>{console.error(e);process.exitCode=1})

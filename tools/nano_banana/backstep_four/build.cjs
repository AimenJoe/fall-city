'use strict'
// Asset conversion only. Input points are in the user's full-resolution, unmodified sheet.
const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),assert=require('node:assert/strict'),sharp=require('sharp')
const source=fs.readFileSync(path.join(__dirname,'../gait_original/backstep-four-poses-user.png'))
const sha256=b=>crypto.createHash('sha256').update(b).digest('hex')
const hash='8cc04e9f363bd64262828262faf69241a1f29d0e4fc583b6773a0678513711f0'
assert.equal(sha256(source),hash)
const out=path.resolve(process.argv[2]||'.')
fs.mkdirSync(out,{recursive:true})
const pts=[
 [158,568,[158,107],[134,181],[161,300],[136,351],[279,379],[145,567],[211,557]],
 [551,568,[547,118],[518,189],[539,311],[505,356],[650,384],[490,567],[610,556]],
 [907,568,[901,110],[875,182],[905,300],[875,351],[1018,375],[902,567],[1003,548]],
 [1290,569,[1285,107],[1256,181],[1285,300],[1256,351],[1397,379],[1233,568],[1364,556]]]
const names=['crown','collar','belt','grip','tip','rearSole','frontSole']
const Q=v=>Math.round(v*100)/100
const fmt=(width,height,channels=4)=>({raw:{width,height,channels}})
const side=520,k=80/side,cell=192,px=96,py=151
function matte(b,xWorld){
 const n=side*side,seen=new Uint8Array(n),work=new Int32Array(n),dst=Buffer.alloc(4*n)
 // Trace the external field and negative spaces through connected warm pixels.
 // Helmet highlights are inside the ink contour and are not keyed.
 const d=i=>Math.max(0,234-b[3*i],230-b[3*i+1],220-b[3*i+2])
 let end=0
 function add(i){if(i>=0&&i<n&&!seen[i]&&d(i)<115){seen[i]=1;work[end++]=i}}
 for(let x=0;x<side;x++){add(x);add(n-1-x);add(x*side);add(x*side+side-1)}
 if(xWorld===158)add(413*side+256)
 for(let p=0;p<end;p++){
  const i=work[p];add(i-side);add(i+side);if(i%side)add(i-1);if(i%side<side-1)add(i+1)
 }
 for(let i=0;i<n;i++){
  const a=seen[i]?Math.min(1,Math.max(0,(d(i)-22)/118)):1
  if(a<=0)continue
  for(let j=0;j<3;j++)dst[4*i+j]=Math.round(Math.min(255,Math.max(0,(b[3*i+j]-(1-a)*[234,230,220][j])/a)))
  dst[i*4+3]=Math.round(255*a)
 }
 return dst
}
;(async()=>{
 const im=await sharp(source).removeAlpha().raw().toBuffer({resolveWithObject:true})
 const {width:w,height:h}=im.info
 assert.deepEqual([w,h,source.length],[1493,640,996610])
 const pixels=Buffer.alloc(cell*cell*4*4),poses=[]
 for(const [f,[x,y,...marks]]of pts.entries()){
  // Local opaque crop only. No adjacent figure, logo, or page margin is used.
  const raw=Buffer.alloc(3*side*side)
  for(let r=0;r<side*side;r++)raw.set([234,230,220],3*r)
  const y0=y-481, x0=x-260
  for(let j=0;j<side;j++){
   const l=x-128,r=x+155
   im.data.copy(raw,3*(j*side+l-x0),3*((y0+j)*w+l),3*((y0+j)*w+r))
  }
  const tile=await sharp(matte(raw,x),fmt(side,side)).resize(80,80,{kernel:'lanczos3'}).raw().toBuffer()
  const bbox=[192,192,0,0]
  for(let i=0;i<6400;i++){
   const a=i%80+56,b=Math.floor(i/80)+77,A=tile[4*i+3]
   if(A<10)continue
   if(A>=128){bbox[0]=Math.min(bbox[0],a);bbox[1]=Math.min(bbox[1],b);bbox[2]=Math.max(bbox[2],a+1);bbox[3]=Math.max(bbox[3],b+1)}
   tile.copy(pixels,4*(b*768+f*192+a),4*i,4*i+4)
  }
  const map=([u,v])=>[Q(px+(u-x)*k),Q(py+(v-y)*k)]
  const pack=m=>Object.fromEntries(names.map((n,i)=>[n,m[i]]))
  const a=pack(marks.map(map)),offset=([u,v])=>[Q(u-px),Q(v-py)]
  const grip=[...offset(a.grip),...offset(a.tip)].map(v=>Math.round(v/.42))
  poses.push({pose:f+1,frame:[192*f,0,192,192],sourceRoot:[x,y],source:pack(marks),cell:a,alpha128BoundsExclusive:bbox,neckOffset:offset(a.collar),gripI16:grip,bladeRad:Q(Math.atan2(a.tip[1]-a.grip[1],a.tip[0]-a.grip[0]))})
 }
 const png=await sharp(pixels,fmt(768,192)).png({compressionLevel:9}).toBuffer()
 fs.writeFileSync(path.join(out,'backstep.png'),png)
 const meta={source:'../gait_original/backstep-four-poses-user.png',sourceSha256:hash,atlasSha256:sha256(png),rgbaSha256:sha256(pixels),cellSize:[192,192],pivot:[px,py],base:41,scale:k,alpha:'straight RGBA8',poseIds:'one-based',active:[1,2,3,3,3,3,3,3,4,4],restIfStill:[4,4,4,4,1,1],poses}
 fs.writeFileSync(path.join(out,'frames.json'),JSON.stringify(meta,null,2)+'\n')
})().catch(e=>{console.error(e);process.exitCode=1})

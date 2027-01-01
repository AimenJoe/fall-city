'use strict'
// Reproducible cutouts of the two supplied grounded poses. No repainting or retiming.
const fs=require('node:fs'),path=require('node:path'),sharp=require('sharp'),assert=require('node:assert/strict')
const sha=b=>require('node:crypto').createHash('sha256').update(b).digest('hex')
const file='../gait_original/armed-transition-C229-C186-gemini.webp',source=fs.readFileSync(path.join(__dirname,file))
assert.equal(sha(source),'28e381868de6bbfc79d8acf9f5f26de504f8a0951e68b32b02bb8d855be0aca2')
const out=path.resolve(process.argv[2]||__dirname)
fs.mkdirSync(out,{recursive:true})
const W=1344,H=756,side=800,scale=.12
const data=[
 {cel:229,span:[100,575],root:[350,673],crown:[413,126],ear:[395,194],collar:[368,220],belt:[353,388],wrist:[250,386],grip:[245,415],tip:[435,554],rearSole:[195,670],frontSole:[449,673]},
 {cel:186,span:[835,1199],root:[1012,681],crown:[1030,95],ear:[1014,162],collar:[986,196],belt:[1011,361],wrist:[923,393],grip:[926,422],tip:[1196,524],rearSole:[918,681],frontSole:[1121,669]}]
const Q=n=>Math.round(n*100)/100
function separate(b){
 const seen=new Uint8Array(W*H),matte=new Uint8Array(W*H),q=new Int32Array(W*H)
 const base=[243,240,232]
 // White background components include two enclosed bent elbows and a gap near the guard.
 // The light helmet and both blade faces are bounded by dark ink and retained.
 let end
 const add=i=>{
  if(i<0||i>=W*H||seen[i])return
  const j=3*i
  if(Math.min(b[j],b[j+1],b[j+2])<=142)return
  seen[i]=1;q[end++]=i
 }
 for(let i=0;i<seen.length;i++){
  if(seen[i])continue
  end=0;add(i);let paper=0
  for(let h=0;h<end;h++){
   const p=q[h],j=3*p
   if(base.every((v,c)=>Math.abs(b[j+c]-v)<8))paper++
   if(p%W)add(p-1)
   if(p%W<W-1)add(p+1)
   add(p-W);add(p+W)
  }
  if(paper>20&&paper/end>.35)for(let h=0;h<end;h++)matte[q[h]]=1
 }
 return (x,y,pix,t)=>{
  const i=W*y+x,j=3*i
  const alpha=matte[i]?Math.min(1,Math.max(0,(Math.max(243-b[j],240-b[j+1],232-b[j+2])-15)/145)):1
  if(!alpha)return
  for(let c=0;c<3;c++)pix[t+c]=Math.max(0,Math.min(255,Math.round((b[j+c]-(1-alpha)*base[c])/alpha)))
  pix[t+3]=Math.round(255*alpha)
 }
}
async function main(){
 const {data:b,info}=await sharp(source).removeAlpha().raw().toBuffer({resolveWithObject:true})
 assert.deepEqual([info.width,info.height,info.channels],[W,H,3])
 const plot=separate(b),poses=[],layers=[]
 for(const [k,p]of data.entries()){
  const raw=Buffer.alloc(side*side*4)
  const [rx,ry]=p.root
  for(let y=68;y<707;y++)for(let x=p.span[0];x<p.span[1];x++)plot(x,y,raw,4*((y-ry+650)*side+x-rx+400))
  const tile=await sharp(raw,{raw:{width:side,height:side,channels:4}}).resize(96,96,{kernel:'lanczos3'}).extend({top:73,bottom:23,left:48,right:48,background:'#00000000'}).png().toBuffer()
  const body=await sharp(tile).raw().toBuffer()
  let x0=192,x1=0,y0=192,y1=0,maxBelow=0,count=0
  for(let i=0;i<192*192;i++){
   const x=i%192,y=Math.floor(i/192),a=body[4*i+3]
   if(y>=151)maxBelow=Math.max(maxBelow,a)
   if(a<128)continue
   x0=Math.min(x0,x);x1=Math.max(x1,x+1);y0=Math.min(y0,y);y1=Math.max(y1,y+1);count++
  }
  const cell={}
  for(const [key,pair] of Object.entries(p).slice(2))cell[key]=[Q(96+(pair[0]-rx)*scale),Q(151+(pair[1]-ry)*scale)]
  const dx=p.tip[0]-p.grip[0],dy=p.tip[1]-p.grip[1]
  const entry={cel:p.cel,rect:[192*k,0,192,192],source:p,cell,neckOffset:[Q(cell.collar[0]-96),Q(cell.collar[1]-151)],grip042:[...cell.grip,...cell.tip].map((a,j)=>Math.round((a-(j%2?151:96))/.42)),angleDown:Q(Math.atan2(dy,dx)*180/Math.PI),gripToTip:Q(Math.hypot(dx,dy)*scale),bounds128:[x0,y0,x1,y1],count128:count,maxBelow}
  poses.push(entry)
  assert.equal(y1,151)
  assert(maxBelow<128)
  layers.push({input:tile,top:0,left:k*192})
  fs.writeFileSync(path.join(out,'C'+p.cel+'.png'),tile)
 }
 const png=await sharp({create:{width:384,height:192,channels:4,background:'#00000000'}}).composite(layers).png().toBuffer()
 fs.writeFileSync(path.join(out,'candidate.png'),png)
 const meta={source:file,sourceSHA256:sha(source),atlasSHA256:sha(png),rgbaSHA256:sha(await sharp(png).raw().toBuffer()),status:'QA only, not approved for runtime',size:[384,192],pivot:[96,151],scale,alpha:'straight RGBA8',coordinates:'top left, x right, y down. Hand-picked source landmarks, not collision data.',poses}
 fs.writeFileSync(path.join(out,'frames.json'),JSON.stringify(meta,null,2)+'\n')
 console.log(meta.atlasSHA256)
}
main().catch(e=>{console.error(e);process.exitCode=1})

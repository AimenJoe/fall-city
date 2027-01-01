'use strict'
const sharp=require('sharp'),fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict')
const sha=b=>require('node:crypto').createHash('sha256').update(b).digest('hex')
const out=path.resolve(process.argv[2]||'idle-export')
const write=(f,b)=>fs.writeFileSync(path.join(out,f),b)
const width=276,height=690,raw={width,height,channels:4},png={compressionLevel:9}
const clip=n=>Math.max(0,Math.min(1,n))
async function cell(buf){
 const rgba=await sharp(buf,{raw}).resize(30,75,{kernel:'lanczos3'}).raw().toBuffer()
 const data=Buffer.alloc(192*192*4)
 for(let i=0;i<75;i++)rgba.copy(data,((76+i)*192+81)*4,i*120,i*120+120)
 for(let j=0;j<data.length;j+=4)if(data[j+3]<8)data.fill(0,j,j+4)
 require('../gait_pack/mask.cjs').clean(data,192)
 return data
}
function stats(data,left=0,right=191,from=0,to=191){
 let xs=[],ys=[]
 for(let y=from;y<=to;y++)for(let x=left;x<=right;x++)if(data[4*(192*y+x)+3]>=128){xs.push(x);ys.push(y)}
 return [Math.min(...xs),Math.min(...ys),Math.max(...xs),Math.max(...ys)]
}
;(async()=>{
fs.mkdirSync(out,{recursive:true})
const input=fs.readFileSync(path.join(__dirname,'../gait_original/idle-gemini.webp'))
assert.equal(sha(input),'c1331d179784f50065c55bfebb380c75cbc706518f59a7a98ace7f766e6dbaeb')
const p=await sharp(input).extract({left:516,top:31,width,height}).ensureAlpha().raw().toBuffer()
const bg=new Uint8Array(width*height),q=[0,(620-31)*width+653-516];for(const i of q)bg[i]=1
const light=i=>p[i*4]*.21+p[i*4+1]*.72+p[i*4+2]*.07
for(let j=0;j<q.length;j++)for(let d of [-width,-1,1,width]){
 const i=q[j]+d;if(i>=0&&i<bg.length&&!bg[i]&&light(i)>197){bg[i]=1;q.push(i)}
}
for(let i=0;i<bg.length;i++){
 if(bg[i])p.fill(0,i*4,i*4+4)
 else if(bg[i-1]||bg[i+1]||bg[i-width]||bg[i+width]){
 const a=Math.max(.10,clip((234-light(i))/184))
 for(let j=0;j<3;j++)p[i*4+j]=Math.round(255*clip((p[i*4+j]-234*(1-a))/(a*255)))
 p[i*4+3]=Math.round(255*a)
 }}
// Lift the perspective offset only on the far leg. The near boot occludes its heel.
const adjusted=Buffer.from(p)
for(let y=456;y<=720;y++)for(let x=646;x<=788;x++){
 const split=668-11*clip((y-531)/24)
 const blend=clip((y-485)/38),weight=clip((x-648)/33)*(1-blend)+clip((x-split+1)/2)*blend
 const near=y>=681&&x<=(y<685?664:y<689?676:y<694?683:y<700?686:690)
 if(near||!weight)continue
 const src=y-13*weight*clip((y-456)/203)
 const floor=Math.floor(src),a=src-floor
 const dst=((y-31)*width+x-516)*4,offset=((floor-31)*width+x-516)*4
 if(floor===y)continue
 for(let j=0;j<4;j++)adjusted[dst+j]=Math.round((1-a)*p[offset+j]+a*p[offset+width*4+j])
}
const original=await cell(p),idle=await cell(adjusted)
const render=b=>sharp(b,{raw:{width:192,height:192,channels:4}}).png(png).toBuffer()
const result=await render(idle)
write('idle.png',result);write('uncorrected.png',await render(original))
write('cutout.png',await sharp(p,{raw}).png(png).toBuffer())
write('adjusted.png',await sharp(adjusted,{raw}).png(png).toBuffer())
function info(b){return {body:stats(b),nearBoot:stats(b,87,98,139),farBoot:stats(b,101,110,139),helm:stats(b,80,110,75,84)}}
const meta={sourceSha256:sha(input),cellSha256:sha(result),cell:[192,192],foot:[96,151],below:41,crop:[516,31,276,690],resize:[30,75],paste:[81,76],scale:30/276,farBootDownSourcePx:13,uncorrected:info(original),corrected:info(idle),bounds:'inclusive at alpha >=128',changedPixels:0}
for(let i=0;i<idle.length;i+=4)if(!idle.subarray(i,i+4).equals(original.subarray(i,i+4)))meta.changedPixels++
assert.equal(meta.corrected.nearBoot[3],150);assert.equal(meta.corrected.farBoot[3],150)
write('idle.json',JSON.stringify(meta,null,2)+'\n');console.log(meta)
})().catch(e=>{console.error(e);process.exitCode=1})

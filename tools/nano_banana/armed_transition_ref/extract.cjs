// Static reference extraction only. No pose synthesis or runtime edits.
'use strict'
const fs=require('node:fs'),path=require('node:path'),hash=b=>require('node:crypto').createHash('sha256').update(b).digest('hex')
const sharp=require('sharp'),assert=require('node:assert/strict')
const target=path.resolve(process.argv[2]||__dirname)
fs.mkdirSync(target,{recursive:true})
function input(name,sha){
 const data=fs.readFileSync(path.resolve(__dirname,'../../..',name));assert.equal(hash(data),sha)
 return data
}
const ref=input('tools/nano_banana/gait_original/backstep-four-poses-user.png','8cc04e9f363bd64262828262faf69241a1f29d0e4fc583b6773a0678513711f0')
const src=input('assets/hook/cels.png','2319c8e040f75b6661b49ddb573f6e929655dad01bd0c0f0cc95c0da5c4b1bb6')
const gr=JSON.parse(input('src/hook/cel_map.rs','ea6d12eed176cfdf0d8aa48f897fb80139798685d1cc4a62667d77488df6a9d7').toString().split('const GRIP: ')[1].split(' = ')[1].split(';')[0])
const save=async (n,b)=>{fs.writeFileSync(path.join(target,n),b);console.log(hash(b),n)}
async function main(){
 const rect={left:0,top:48,width:324,height:552}
 const cut=await sharp(ref).extract(rect).png().toBuffer()
 assert((await sharp(cut).raw().toBuffer()).equals(await sharp(ref).extract(rect).raw().toBuffer()))
 await save('Identity-01.png',cut)
 const layers=[],anchors=[]
 const hip=process.argv[3]==='C229'
 for(const i of [hip?229:31,186]){
  const p=gr[i],x=i%20*192,y=Math.floor(i/20)*192
  const mask=await sharp(src).extract({left:x+48,top:y+59,width:96,height:112}).extractChannel('alpha').raw().toBuffer()
  const rgb=Buffer.alloc(mask.length*3)
  for(let k=0;k<mask.length;k++){
   const color=mask[k]>=128?[61,78,91]:[244,243,238]
   for(let z=0;z<3;z++)rgb[k*3+z]=color[z]
  }
  const input=await sharp(rgb,{raw:{width:96,height:112,channels:3}}).resize(768,896,{kernel:'nearest'}).png().toBuffer()
  layers.push({input,left:layers.length*768,top:0})
  const pair=p.map((n,k)=>+(n*.42+(k%2?151:96)).toFixed(2))
  anchors.push({physicalCell:i,xywh:[x,y,192,192],sourceGripTip:pair,angleDownDegrees:+(Math.atan2(p[3]-p[1],p[2]-p[0])*180/Math.PI).toFixed(2)})
 }
 await save(hip?'Motion-C229-C186.png':'Motion-C31-C186.png',await sharp({create:{width:1536,height:896,channels:3,background:'#f4f3ee'}}).composite(layers).png().toBuffer())
 await save(hip?'hip.json':'anchors.json',JSON.stringify({cell:192,foot:[96,151],identityCrop:rect,referencePivot:[[384,736],[1152,736]],old:anchors,neutral:[92.62,117.62,114.62,121.92],proposedGripTip:{...(hip?{C229:[99,119,110.2,138]}:{C31:[98,118,114.6,132.5]}),C186:[96.3,120,116.5,129.1]},proposalOnly:true},null,2)+'\n')
}
main().catch(e=>{console.error(e);process.exitCode=1})

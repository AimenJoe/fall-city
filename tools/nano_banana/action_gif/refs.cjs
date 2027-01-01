// Extract original rig cells, enlarged without any new drawing.
'use strict'
const path=require('node:path'),fs=require('node:fs'),sharp=require('sharp')
const out=path.resolve(process.argv[2]||'refs')
;(async()=>{
 fs.mkdirSync(out,{recursive:true})
 const img=sharp(path.resolve(__dirname,'../../../assets/hook/cels.png'))
 const id=await sharp(path.resolve(__dirname,'../gait_original/armed-wide-reference.png')).extract({left:249,top:115,width:166,height:242}).resize(249,363).png().toBuffer()
 for(const [group,indices] of Object.entries({back:[63,65],dash:[73]})){
  const tiles=[{input:id,left:15,top:15}]
  for(const [i,c] of indices.entries()){
   const ref=await img.clone().extract({left:c%20*192+38,top:Math.floor(c/20)*192+66,width:112,height:96}).resize(448,384,{kernel:'nearest'}).png().toBuffer()
   fs.writeFileSync(path.join(out,'C'+c+'.png'),ref)
   tiles.push({input:ref,left:280+i*448,top:0})
  }
  await sharp({create:{width:280+indices.length*448,height:384,channels:3,background:'#eae7df'}}).composite(tiles).png().toFile(path.join(out,group+'.png'))
 }
})().catch(e=>{console.error(e);process.exitCode=1})

'use strict'
const sharp=require('sharp'),path=require('node:path'),fs=require('node:fs'),assert=require('node:assert/strict')
const root=path.resolve(process.argv[2]||'idle-export'),png={compressionLevel:9}
const read=file=>sharp(file).ensureAlpha().raw().toBuffer()
;(async()=>{
 const g=await read(path.join(__dirname,'../gait_pack/gait-bare.png'))
 if(process.argv[3])assert((await read(process.argv[3])).subarray(g.length).equals(g))
 const a=await read(root+'/idle.png'),old=await read(root+'/uncorrected.png')
 assert.equal(a.length,192*192*4)
 assert(a.subarray(0,192*115*4).equals(old.subarray(0,192*115*4)))
 const bands=[[],[]]
 for(let j=0;j<33;j++){
 const data=j===0?a:Buffer.alloc(a.length)
 if(j)for(let y=0;y<192;y++){
 const k=(((j-1>>4)*192+y)*3072+((j-1)%16)*192)*4
 g.copy(data,y*768,k,k+768)}
 let top=192,bottom=0,l=192,r=0
 for(let y=0;y<192;y++)for(let x=0;x<192;x++)if(data[(y*192+x)*4+3]>=128){
 top=Math.min(top,y);bottom=Math.max(bottom,y);l=Math.min(l,x);r=Math.max(r,x)}
 if(j)bands[(j-1)>>4].push([r-l+1,bottom-top+1,bottom])
 }
 console.log(bands.map(rows=>[0,1,2].map(i=>[Math.min(...rows.map(r=>r[i])),Math.max(...rows.map(r=>r[i]))])))
 const pic=[]
 for(const [col,b] of [old,a].entries())pic.push({input:await sharp(b,{raw:{width:192,height:192,channels:4}}).extract({left:64,top:74,width:64,height:80}).resize(256,320,{kernel:'nearest'}).png().toBuffer(),left:col*256,top:0})
 for(let row=0;row<2;row++)for(let k=0;k<16;k++){
 let input=await sharp(g,{raw:{width:3072,height:384,channels:4}}).extract({left:k*192+60,top:row*192+73,width:72,height:80}).png().toBuffer()
 pic.push({input,left:512+(k%8)*72,top:(row*2+(k>>3))*80})}
 const base=Buffer.alloc(1088*320*3)
 for(let y=0;y<320;y++)for(let x=0;x<1088;x++){
 const line=x<512?y===308:y%80===78
 base.writeUIntBE(line?0xffdb82:(x<512?0x859eb1:0xa7b9bc),3*(y*1088+x),3)}
 await sharp(base,{raw:{width:1088,height:320,channels:3}}).composite(pic).png(png).toFile(root+'/proof.png')
})().catch(e=>{console.error(e);process.exitCode=1})

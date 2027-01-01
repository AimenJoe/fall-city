const fs=require('node:fs'),sharp=require('sharp'),assert=require('node:assert/strict'),path=require('node:path')
const sha=b=>require('node:crypto').createHash('sha256').update(b).digest('hex')
module.exports=async function exportSheet(out,name,cells,cols,meta){
 const width=cols*192,height=Math.ceil(cells.length/cols)*192
 const data=Buffer.alloc(width*height*4)
 const seen=new Set()
 for(const [i,b] of cells.entries()){
  assert.equal(b.length,192*192*4)
  const x=i%cols*192,y=Math.floor(i/cols)*192
  let lo=192,hi=0,top=192,end=0
  for(let row=0;row<192;row++){
   b.copy(data,((row+y)*width+x)*4,row*768,(row+1)*768)
   for(let u=0;u<192;u++)if(b[(row*192+u)*4+3]){
    lo=Math.min(lo,u);hi=Math.max(hi,u);top=Math.min(top,row);end=Math.max(end,row)
   }
  }
  assert(Math.min(lo,top)>4&&Math.max(hi,end)<187)
  const rgbaSHA256=sha(b)
  seen.add(rgbaSHA256)
  Object.assign(meta.frames[i],{atlas:[x,y,192,192],alphaInclusive:[lo,top,hi,end],rgbaSHA256})
 }
 assert.equal(seen.size,cells.length)
 const bytes=await sharp(data,{raw:{width,height,channels:4}}).png({compressionLevel:9,adaptiveFiltering:false}).toBuffer()
 assert((await sharp(bytes).raw().toBuffer()).equals(data))
 fs.writeFileSync(path.join(out,name+'.png'),bytes)
 const result={name,width,height,cols,cell:[192,192],pivot:[96,151],alpha:'straight',atlasSHA256:sha(bytes),...meta}
 fs.writeFileSync(path.join(out,'frames.json'),JSON.stringify(result,null,2)+'\n')
 console.log(name,sha(bytes))
}

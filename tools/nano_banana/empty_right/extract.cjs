// Node 24.22.3, sharp 0.35.5. Run from this folder.
const sharp = require('sharp'), assert = require('node:assert/strict')
async function build() {
  const {data,info:{width:w,height:h,channels}} = await sharp('source.png').raw().toBuffer({resolveWithObject:true})
  assert.deepEqual([w,h,channels],[864,1152,4])
  const keep = new Uint8Array(w*h), queue = [500*w+416]
  keep[queue[0]]=1
  for(let t=0;t<queue.length;t++){
    const i=queue[t],x=i%w,y=Math.floor(i/w)
    for(let v=Math.max(0,y-1);v<=Math.min(h-1,y+1);v++)
      for(let u=Math.max(0,x-1);u<=Math.min(w-1,x+1);u++){
        const j=v*w+u
        if(!keep[j] && data[4*j+3]){ keep[j]=1; queue.push(j) }
      }
  }
  assert.equal(queue.length,147435)
  const bounds = [w,h,0,0]
  for(let i=0;i<keep.length;i++){
    if(!keep[i]) {data.fill(0,4*i,4*i+4);continue}
    const x=i%w,y=Math.floor(i/w)
    bounds[0]=Math.min(bounds[0],x); bounds[1]=Math.min(bounds[1],y)
    bounds[2]=Math.max(bounds[2],x); bounds[3]=Math.max(bounds[3],y)
  }
  assert.deepEqual(bounds,[316,42,551,1121])
  const cut = sharp(data,{raw:{width:w,height:h,channels}}).extract({left:270,top:35,width:300,height:1110})
  await cut.clone().png().toFile('body.png')
  const cell = await cut.resize(20,74,{fit:'fill',kernel:'lanczos3'}).extend({left:87,right:85,top:79,bottom:39,background:'#00000000'}).png().toBuffer()
  const m=await sharp(cell).metadata()
  assert.deepEqual([m.width,m.height],[192,192])
  require('node:fs').writeFileSync('idle-study.png',cell)
}
build().catch(err=>{console.error(err);process.exitCode=1})

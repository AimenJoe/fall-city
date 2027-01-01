const sharp=require('sharp'),fs=require('fs'),hash=b=>require('crypto').createHash('sha256').update(b).digest('hex')
const data={units:'world, y down. rect = x,y,w,h. anchor normalized. straight alpha sRGB, clamp linear, no mips',atlas:[1024,1024],edgeExtrude:2,outerClear:2,sprites:{},instances:[],solidReferences:[[40,1080,800,40],[40,1400,600,40],[360,1360,40,40],[800,1120,40,320],[160,1680,720,40]],opening:[40,1120,760,320],fadeY:[1380,1436],drop:[640,1400,160,280],refCamera:[-200,1099],cameraFormula:'world to screen = (world - camera.left)*scale. Parallax displacement = (camera.left - refCamera)*(1-factor), then clip.',sources:{}}
const slots=[
['sky','air',[0,0,2172,724],[4,4,1008,336]],
['arch','stationParts',[66,0,662,416],[4,348,600,377]],
['winch','stationParts',[787,0,749,510],[612,348,407,277]],
['door','stationParts',[877,517,595,484],[4,733,340,277]],
['rail','transfer',[2,514,168,110],[352,733,168,110]],
['signal','transfer',[514,514,50,93],[528,733,50,93]],
['seat','transfer',[258,770,70,53],[586,733,70,53]],
['window','stationParts',[925,520,258,471],[664,636,172,314]]]
const place=(key,x,y,w,pass,tint=[255,255,255,255],factor=[1,1],enabled=true)=>{
const [,,a,b]=data.sprites[key].src; data.instances.push({key,pass,at:[x,y],anchor:[.5,1],size:[w,+(w*b/a).toFixed(4)],factor,tint,collision:false,enabled})}
;(async()=>{
let atlas=sharp({create:{width:1024,height:1024,channels:4,background:'#00000000'}}),put=[],reduced=[]
for(let [key,file,[left,top,width,height],[x,y,w,h]] of slots){
let path='src/'+file+'.png';let input=file==='transfer'?'../../assets/painted/transfer.png':path;data.sources[path]=hash(fs.readFileSync(input))
let buf=await sharp(input).extract({left,top,width,height}).resize(w,h,{fit:'fill'}).ensureAlpha().png({compressionLevel:9}).toBuffer()
fs.writeFileSync('png/'+key+'.png',buf);data.sprites[key]={file,sourceRect:[left,top,width,height],src:[x,y,w,h],bytes:buf.length}
let pal=await sharp(buf).png({palette:true,colours:256,dither:.35,effort:7}).toBuffer();reduced.push({left:x-2,top:y-2,input:await sharp(pal).extend({top:2,left:2,bottom:2,right:2,extendWith:"copy"}).png().toBuffer()})
put.push({left:x-2,top:y-2,input:await sharp(buf).extend({top:2,left:2,bottom:2,right:2,extendWith:'copy'}).png().toBuffer()})
}
let master=await atlas.composite(put).png({compressionLevel:9}).toBuffer();if(process.argv.includes('--master'))fs.writeFileSync('master.png',master);let result=await sharp({create:{width:1024,height:1024,channels:4,background:'#00000000'}}).composite(reduced).png({compressionLevel:9}).toBuffer();fs.writeFileSync('station.png',result)
data.upload={bytes:result.length,rgba:4194304,sha256:hash(result)}
place('sky',420,1500,1200,'far',[255,255,255,255],[.92,1])
place('winch',414,1450,372,'far',[242,244,249,207],[.86,1])
place('arch',418,1640,1180,'mid')
place('rail',474,1400,90,'mid',[161,182,197,228])
place('rail',564,1400,90,'mid',[161,182,197,228])
place('seat',228,1400,50,'mid',[136,166,187,255])
place('signal',592,1400,38,'mid',[136,166,187,255])
place('window',-23,1400,126,'wall',[224,220,204,244])
place('door',-82,1392,224,'wall',[193,194,190,228],[1,1],false)
fs.writeFileSync('station.json',JSON.stringify(data,null,2))
console.log(data.upload)
})()

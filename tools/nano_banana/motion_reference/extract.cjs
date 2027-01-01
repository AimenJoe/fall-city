const fs=require('node:fs'),sharp=require('sharp')
const map=fs.readFileSync('src/hook/cel_map.rs','utf8')
function array(n){return JSON.parse(map.split('const '+n+': ')[1].split(' = ')[1].split(';')[0])}
const dir='tools/nano_banana/motion_reference/'
fs.mkdirSync(dir,{recursive:true})
const rows=[['run',48,51,54,56],['back',62,63,64,65,66,67,68,69],['dash',71,72,73,74,75,76,77],['palm',0,2,3,6,10,16],['second',0,2,4,7,11,16],['third',17,20,22,25,28,33,40]]
const anchors=['group,source,index,width,height,pivotX,pivotY,gripX,gripY,tipX,tipY,neckRigX,neckRigY,neckAngle']
;(async()=>{
for(const [name,...indices] of rows){
const source={run:'tools/nano_banana/gait-runtime',back:'assets/hook/cels',dash:'assets/hook/cels',palm:'assets/hook/palm'}[name]||'assets/hook/followups'
const isCut=source.endsWith('palm')||source.endsWith('followups'),w=isCut?288:192,h=source.endsWith('followups')?224:192
const img=sharp(source+'.png'),cols=(await img.metadata()).width/w
let tiles=[]
for(const [i,c] of indices.entries()){
const p=await img.clone().extract({left:c%cols*w,top:Math.floor(c/cols)*h,width:w,height:h}).png().toBuffer()
tiles.push({input:p,left:i*w,top:0})
if(name=='run')continue
const idx=c+(h===224?17:0),pref=isCut?'COMBO':'',k=isCut?.56:.42
const [x,y,u,v]=array(pref+'GRIP')[idx],n=array(pref+'NECK')[idx]
anchors.push([name,source,c,w,h,w/2,h-41,...[w/2+x*k,h-41+y*k,w/2+u*k,h-41+v*k].map(v=>v.toFixed(2)),...n].join(','))
}
const raw=Buffer.alloc(w*indices.length*h*4)
for(const {input,left} of tiles){
 const p=await sharp(input).raw().toBuffer()
 for(let y=0;y<h;y++)p.copy(raw,(y*w*indices.length+left)*4,y*w*4,(y+1)*w*4)
}
await sharp(raw,{raw:{width:w*indices.length,height:h,channels:4}}).png().toFile(dir+name+'.png')
}
fs.writeFileSync(dir+'anchors.csv',anchors.join('\n')+'\n')
})()

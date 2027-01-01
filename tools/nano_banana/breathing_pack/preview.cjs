// Silent QA offline rendering, not an engine recording.
const {createCanvas,loadImage}=require('@napi-rs/canvas')
const {spawn}=require('node:child_process'),{once}=require('node:events')
const fs=require('node:fs'),path=require('node:path')
const root=path.resolve(process.argv[2]||'export')

const bg='#142535',gold='#ffd389',cream='#fff2d8',grey='#a3c6cf'
async function encode(name,w,h,hz,n,paint){
 const canvas=createCanvas(w,h),c=canvas.getContext('2d')
 const ff=spawn('ffmpeg',['-loglevel','error','-y','-f','rawvideo','-pixel_format','rgba','-video_size',w+'x'+h,'-framerate',String(hz),'-i','-','-an','-c:v','libx264','-threads','3','-crf','10','-pix_fmt','yuv420p','-movflags','+faststart',root+'/'+name+'.mp4'],{stdio:['pipe','inherit','inherit']})
 const done=once(ff,'exit')
 for(let i=0;i<n;i++){
  c.save();c.fillStyle=bg;c.fillRect(0,0,w,h);paint(c,i,w,h);c.restore()
  if(!ff.stdin.write(canvas.data()))await once(ff.stdin,'drain')
 }
 ff.stdin.end()
 const [code]=await done
 if(code!==0)throw Error(name+' failed')
}
function txt(c,s,x,y,size,color=cream,align='left'){
 c.font='500 '+size+'px "Noto Sans CJK KR"';c.fillStyle=color;c.textAlign=align;c.fillText(s,x,y)
}
const jump=require('../jump_pack/frames.json')
function trace(release){
 const result=[]
 let y=0,vy=-12.8
 while(result.length<90){
  if(result.length>=release)vy=Math.max(-6.4,vy)
  vy=Math.min(17,vy+(vy<0 ? .52 : .62))
  y+=vy
  if(y>=0)break
  const pose=78+Math.round(11*vy/(vy<0?12.8:17))
  result.push({pose,y})
 }
 for(let pose of jump.landingPoses)result.push({pose,y:0})
 return result
}
;(async()=>{
 fs.mkdirSync(root,{recursive:true})
 const breath=await loadImage(path.join(__dirname,'breathing.png'))
 const air=await loadImage(path.join(__dirname,'../jump_pack/jump.png'))
 const full=trace(999),short=trace(1)
 console.log('held',full.map(p=>p.pose).join(','),'tap',short.map(p=>p.pose).join(','))
 const seq=[]
 for(let t=0;t<216;t++)seq.push({idle:t%108})
 for(const a of [full,short])for(let j=0;j<2;j++){
  seq.push(...a.map(x=>({...x,full:a===full})))
  for(let t=0;t<90-a.length;t++)seq.push({idle:t})
 }
 for(const [w,h] of [[844,390],[568,320]])await encode('Motion-'+w,w,h,60,seq.length,(c,i)=>{
  const {idle,pose,y,full}=seq[i],airborne=pose!==undefined
  const index=airborne?jump.frames.find(f=>f.poseInclusive[0]<=pose&&f.poseInclusive[1]>=pose).index:Math.floor(idle/18)
  let name=airborne?(pose>=90?'착지':full?'점프':'짧은 점프'):'대기 호흡'
  const im=airborne?air:breath,col=airborne?4:6
  const centre=Math.floor(w*.53),floor=h-68
  txt(c,'FALL CITY    /    '+name,16,30,18,gold)
  txt(c,'60 fps   ·   게임 미적용',w-16,29,15,grey,'right')
  c.fillStyle='#b0c2c6';c.fillRect(0,47,centre-1,floor-47)
  c.fillStyle='#6f8b9c';c.fillRect(centre+1,47,w-centre-1,floor-47)
  c.fillStyle='#e8c384';c.fillRect(0,floor,w,2)
  function paint(x,ground,s){
   c.drawImage(im,index%col*192,Math.floor(index/col)*192,192,192,x-96*s,ground-151*s,s*192,s*192)
  }
  paint(centre/2,floor+h/540*(y||0),1.1*h/540)
  c.imageSmoothingEnabled=false
  const mag=h>350?3:2.5
  paint((w+centre)/2,floor,mag)
  txt(c,w+' × '+h+'   ·   110%',centre/2,h-39,16,cream,'center')
  txt(c,'표시 크기 환산',centre/2,h-15,14,grey,'center')
  txt(c,'피벗 고정   ·   셀 '+mag+'배',(w+centre)/2,h-39,16,cream,'center')
  txt(c,(airborne?'자세 '+pose:'호흡 '+idle+'틱')+'    /    '+(index+1)+'번 그림',(w+centre)/2,h-15,14,grey,'center')
 })
})().catch(e=>{console.error(e);process.exitCode=1})

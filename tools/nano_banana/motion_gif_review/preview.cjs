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
// City vertical motion. Frame choice then goes through Show::air, which uses HOOK constants.
function trace(release){
 const seq=[]
 let y=0,v=-13.2
 while(seq.length<90){
  const held=seq.length<release
  if(!held)v=Math.max(-13.2*.62,v)
  v=Math.min(18,v+(held&&Math.abs(v)<1.25 ? .38 : v<0 ? .62 : .84))
  y+=v
  if(y>=0)break
  const pose=Math.round(Math.max(67,Math.min(89,78+11*v/(v<0?12.8:17))))
  seq.push({pose,y})
 }
 for(let pose of jump.landingPoses)seq.push({pose,y:0})
 return seq
}
;(async()=>{
 const air=await Promise.all([path.join(__dirname,'../jump_pack/jump.png'),root+'/jump/trial-only.png'].map(p=>loadImage(p)))
 const breath=await Promise.all([path.join(__dirname,'../breathing_pack/breathing.png'),root+'/breath/breathing.png'].map(p=>loadImage(p)))
 let seq=[]
 for(let t=0;t<216;t++)seq.push({t:t%108})
 for(let release of [999,1]){
  let arc=trace(release)
  console.log(release,Math.min(...arc.map(p=>p.y)),arc.map(p=>p.pose).join('/'))
  for(let i=0;i<2;i++){
   seq.push(...arc.map(p=>({...p,release})))
   for(let t=0;t<84-arc.length;t++)seq.push({t})
  }
 }
 for(let [w,h] of [[844,390],[568,320]]){
  const ground=h-65,scale=1.1*h/540
  function paint(c,i){
   const {pose,y=0,t,release}=seq[i]
   const index=pose?jump.frames.find(f=>f.poseInclusive[0]<=pose&&f.poseInclusive[1]>=pose).index:Math.floor(t/18)
   const cols=pose?4:6,ims=pose?air:breath
   const staff=pose?(pose>=90?'착지':release===1?'짧은 점프':'제자리 점프'):'대기 호흡'
   txt(c,staff+'   /   '+w+' × '+h,16,28,17,gold)
   txt(c,'110%   ·   게임 미적용',w-16,28,15,grey,'right')
   c.fillStyle='#b5c4c6';c.fillRect(0,43,w,ground-43)
   c.fillStyle='#546e7a';c.fillRect(w/2,43,1,ground-43)
   c.fillStyle=gold;c.fillRect(0,ground,w,2)
   for(let side of [0,1]){
    const x=w*(side ? .75 : .25)
    c.drawImage(ims[side],index%cols*192,Math.floor(index/cols)*192,192,192,x-96*scale,ground+y*h/540-151*scale,192*scale,192*scale)
    txt(c,side?'GIF 선별':'기존 시트',x,h-38,17,cream,'center')
    txt(c,pose?'자세 '+pose+'  /  '+(side?require(root+'/jump/frames.json').frames[index].gifFrame:index)+'번':'호흡 '+t+'틱',x,h-15,14,grey,'center')
   }
  }
  const canvas=createCanvas(w,h),ctx=canvas.getContext('2d')
  for(let i of [0,54,238,250,259,262]){
   ctx.fillStyle=bg;ctx.fillRect(0,0,w,h);paint(ctx,i)
   fs.writeFileSync(root+'/'+w+'-'+i+'.png',canvas.toBuffer('image/png'))
  }
  if(!process.env.STILLS)await encode('Compare-'+w,w,h,60,seq.length,paint)
 }
})().catch(e=>{console.error(e);process.exitCode=1})

// Native 100 ms source cadence. Playback aid only.
const {createCanvas,loadImage}=require('@napi-rs/canvas')
const {spawn}=require('node:child_process'),{once}=require('node:events')
const path=require('node:path'),root=path.resolve(process.argv[2]||'export'),meta=require(root+'/frames.json')
;(async()=>{
 const ff=spawn('ffmpeg',['-loglevel','error','-y','-f','rawvideo','-pix_fmt','rgba','-s','640x432','-r','10','-i','-','-an','-c:v','libx264','-threads','3','-crf','14','-pix_fmt','yuv420p','-movflags','+faststart',root+'/Loop.mp4'],{stdio:['pipe','inherit','inherit']})
 const end=once(ff,'exit'),canvas=createCanvas(640,432),c=canvas.getContext('2d')
 for(const tag of ['walk','run']){
  const loop=meta.modes[tag].nativeLoop,imgs=await Promise.all(loop.frames.map(i=>loadImage(root+'/'+tag+'/rgba640/'+String(i).padStart(2,'0')+'.png')))
  for(let i=0;i<imgs.length*3;i++){
   c.fillStyle='#142535';c.fillRect(0,0,640,432)
   c.fillStyle='#96abb8';c.fillRect(0,42,640,360)
   c.fillStyle='#fbe0b1';c.fillRect(0,42+(tag==='walk'?340:336),640,1)
   c.drawImage(imgs[i%imgs.length],0,42)
   c.font='500 18px "Noto Sans CJK KR"';c.fillStyle='#ffcf85'
   c.fillText('FALL CITY    /    '+(tag==='walk'?'걷기':'달리기')+'    ·    '+imgs.length+'장    /    '+(loop.ms/1000)+'초',18,28)
   c.fillStyle='#e2eced';c.fillText('게임 미적용',526,28)
   c.font='16px "Noto Sans CJK KR"';c.fillText('원본 속도  10 fps    ·    반복 '+(1+Math.floor(i/imgs.length))+' / 3',18,423)
   if(!ff.stdin.write(canvas.data()))await once(ff.stdin,'drain')
  }
 }
 ff.stdin.end();if((await end)[0])throw Error('ffmpeg')
})().catch(e=>{console.error(e);process.exitCode=1})

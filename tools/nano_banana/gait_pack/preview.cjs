// Silent QA offline rendering, not an engine recording.
const {createCanvas,loadImage}=require('@napi-rs/canvas')
const {spawn}=require('node:child_process'),{once}=require('node:events')
const sharp=require('sharp'),fs=require('node:fs'),path=require('node:path')
const root=path.resolve(process.argv[2]||'export'),m=require(root+'/frames.json')
const id=i=>String(i).padStart(2,'0')
const bg='#142535',gold='#ffd389',cream='#fff2d8',grey='#a3c6cf'
async function encode(name,w,h,hz,n,paint){
 const canvas=createCanvas(w,h),c=canvas.getContext('2d')
 const ff=spawn('ffmpeg',['-loglevel','error','-y','-f','rawvideo','-pixel_format','rgba','-video_size',w+'x'+h,'-framerate',String(hz),'-i','-','-an','-c:v','libx264','-threads','3','-crf','14','-pix_fmt','yuv420p','-movflags','+faststart',root+'/'+name+'.mp4'],{stdio:['pipe','inherit','inherit']})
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
function floor(c,y,w,d,spacing){
 c.fillStyle='#273f50';c.fillRect(0,y,w,19)
 c.fillStyle='#ffdfa5';c.fillRect(0,y,w,1)
 c.fillStyle='#7392a0';for(let x=w/2-(d%spacing)-Math.ceil(w/2/spacing)*spacing;x<w;x+=spacing)c.fillRect(Math.round(x),y+3,2,9)
}
;(async()=>{
 let original=[],cut=[]
 for(const tag of ['walk','run']){
 const data=await sharp(path.join(__dirname,'../gait_original',tag+'.gif'),{animated:true}).ensureAlpha().raw().toBuffer()
 for(let j=0;j<30;j++){
  const b=await sharp(data.subarray(j*921600,(j+1)*921600),{raw:{width:640,height:360,channels:4}}).png().toBuffer()
  original.push(await loadImage(b));cut.push(await loadImage(root+'/'+tag+'/rgba640/'+id(j)+'.png'))
 }}
 await encode('Original-Cutout',844,460,10,120,(c,i,w,h)=>{
  let run=i>=60,masked=i%60>=30,k=i%30+(run?30:0)
  txt(c,'FALL CITY    /    '+(run?'달리기':'걷기')+'    ·    '+(masked?'배경 분리':'사용자 원본'),24,34,22,gold)
  txt(c,'10 fps    /    1×    /    게임 미적용',820,34,18,grey,'right')
  c.fillStyle='#8ba5b3';c.fillRect(0,50,w,360)
  if(masked)floor(c,50+(run?336:340),w,0,48)
  c.drawImage((masked?cut:original)[k],102,50)
  txt(c,'640 × 360     /     Nano Banana',24,442,18,cream)
  txt(c,id(i%30+1)+'  /  30',820,442,19,gold,'right')
 })
 const sheet=await loadImage(root+'/gait-bare.png')
 for(let [w,h] of [[844,390],[568,320]])await encode('Scale-'+w,w,h,60,360,(c,i)=>{
  const run=i>=180,t=i%180,rate=run?4.5:1.65,dist=t*rate,cycle=run?132:66,k=h/540
  const frame=Math.floor((Math.round(dist*32/cycle)%32)/2)
  const p=dist/(cycle/16)+.25,r=Math.floor(p)%8
  const shift=run?(.5-p%1)*(cycle/16)*([0,4].includes(r)?.25:r<=3?.5:0):0
  let ground=Math.round(h*.63)
  txt(c,'FALL CITY    /    '+(run?'달리기':'걷기'),20,35,20,gold)
  txt(c,w+' × '+h+'    ·    게임 미적용',w-20,35,16,grey,'right')
  c.fillStyle='#8da7b4';c.fillRect(0,58,w,ground-58)
  floor(c,ground,w,dist*k,33*k)
  c.drawImage(sheet,frame*192,run?192:0,192,192,w/2+(shift-96)*k,ground-151*k,192*k,192*k)
  txt(c,'60 fps     /     '+rate+' 월드 단위/틱     /     한 주기 '+cycle,20,h-46,16,cream)
  txt(c,'현재 이동 속도를 가정한 표시 크기 시험',20,h-19,15,grey)
 })
 const canvas=createCanvas(844,774),c=canvas.getContext('2d')
 c.fillStyle=bg;c.fillRect(0,0,844,774)
 txt(c,'FALL CITY    /    빈손 길잡이',26,41,26,gold)
 txt(c,'사용자 GIF에서 분리   ·   게임 미적용',818,40,18,grey,'right')
 for(let [j,tag] of ['walk','run'].entries()){
   const y=65+j*340
   txt(c,j?'달리기   /   14장 중 두 자세를 한 칸씩 더 유지':'걷기   /   17장 중 16장 선택',26,y+24,20,cream)
   let v=m.modes[tag]
   for(let i=0;i<16;i++){
    let x=26+i%8*100,top=y+41+Math.floor(i/8)*138
    c.fillStyle=j?'#b8c1bd':'#8ca3b3';c.fillRect(x,top,93,107)
    c.fillStyle='#ffde9c';c.fillRect(x,top+96,93,1)
    c.drawImage(sheet,i*192+52,j*192+72,88,86,x-3,top+7,99,96.75)
    txt(c,id(v.cycle[i].source)+(v.cycle[i].held?'  유지':''),x+46,top+125,15,v.cycle[i].held?gold:grey,'center')
   }
 }
 txt(c,'숫자는 0부터 센 GIF 원본 번호입니다.   /   192 × 192 셀의 인물 영역을 확대했습니다.',26,751,17,grey)
 fs.writeFileSync(root+'/Guide.png',canvas.toBuffer('image/png'))
})().catch(e=>{console.error(e);process.exitCode=1})

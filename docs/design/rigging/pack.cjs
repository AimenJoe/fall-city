// 원화의 각 칸에서 외곽선을 찾아 여백 2픽셀을 남기고 한 장에 배치한다.
const {execFileSync:run}=require('node:child_process'), fs=require('node:fs')
const sheets={
 forge:[['spear',88,134,249],['hammer',58,144,246],['reel',54,317,253],['bolt',14,250,263],['return',12,252,250],['compass',36,256,295]],
 tower:[['bell',58,256,109],['lit',58,256,109],['frame',110,258,169],['gear',82,256,254],['lamp',18,256,83],['flag',39,68,260]],
 masonry:[['arch',104,257,490],['gate',48,256,477],['deck',128,255,250],['stone',40,256,90],['spring',106,256,166],['chain',11,256,75]],
 clamp:[['rest',55,301,234],['bite',55,303,238],['held',59,293,211],['leg',12,316,166],['dummy',48,242,467],['hit',66,213,467]]
}
const pieces=[]
for(const [sheet,rows] of Object.entries(sheets)){
 const file='original/'+sheet+'.webp'
 const bounds=run('convert',[file,'-alpha','extract','-threshold','49%','-crop','512x512','+repage','-format','%@ ','info:']).toString().trim().split(' ')
 if(bounds.length!==6)throw Error(file)
 rows.forEach(([id,width,px,py],i)=>{
  const [w,h,x,y]=bounds[i].split(/[x+]/).map(Number)
  if(Math.min(x,y,512-x-w,512-y-h)<4)throw Error(id)
  const sw=w+4,sh=h+4, scale=width*3/sw
  const W=width*3,H=Math.round(sh*scale)
  const pivot=[Math.round((px-x+2)*scale),Math.round((py-y+2)*H/sh)]
  pieces.push({id,file,crop:[x-2+512*(i%3),y-2+512*Math.floor(i/3),sw,sh],pivot,W,H})
 })
}
const used=[]
const args=['-size','1024x896','xc:none'], data={}
for(const p of pieces.sort((a,b)=>b.H-a.H)){
 const {id,file,crop:[cx,cy,cw,ch],W,H,pivot}=p
 let x=2,y=Infinity
 for(const a of [2,...used.map(r=>r[2]+4)]) for(const b of [2,...used.map(r=>r[3]+4)]){
  if(a+W>1022 || b>y || (b===y && a>=x)) continue
  if(used.every(([l,t,r,d])=>a+W+4<=l||b+H+4<=t||a>=r+4||b>=d+4)){x=a;y=b}
 }
 if(y+H>894)throw Error('overflow '+id)
 data[id]={rect:[x,y,W,H],pivot}
 args.push('(',file,'-crop',cw+'x'+ch+'+'+cx+'+'+cy,'+repage','-channel','A','-level','12%,100%','+channel','-resize',W+'x'+H+'!',')','-geometry','+'+x+'+'+y,'-composite')
 used.push([x,y,x+W,y+H])
}
run('convert',[...args,'-strip','-define','webp:lossless=true','-define','webp:exact=true','atlas.webp'])
fs.writeFileSync('atlas.json',JSON.stringify({density:3,sprites:data},null,2)+'\n')
console.log(Object.keys(data).length,Math.max(...used.map(r=>r[3])))
// 축이 잘려 나가거나 보간 시 이웃한 그림이 번지지 않도록 확인한다.
const assert=require('node:assert/strict'), list=Object.values(data)
assert.equal(list.length,24)
for(const [i,{rect:[x,y,w,h],pivot:[p,q]}] of list.entries()){
 assert(x>=2&&y>=2&&x+w<=1022&&y+h<=894&&p>=0&&p<w&&q>=0&&q<h)
 for(const {rect:[a,b,u,v]} of list.slice(i+1))assert(x+w+4<=a||a+u+4<=x||y+h+4<=b||b+v+4<=y)
}
assert.deepEqual(data.bell.pivot,data.lit.pivot)

// 기준점은 원화 한 칸 안에서 잰 좌표. 생략하면 바닥 가운데를 쓴다.
const {execFileSync:run}=require('node:child_process'), fs=require('node:fs')
const sheets={
 stone:[['span',112,225,118],['pillar',40],['cargo',52,190,99],['plank',100,220,174],['brace',50,112,105],['grate',52],['rubble',56],['ladder',40],['rail',84]],
 hoist:[['wheel',54,218,211],['motor',110,208,205],['pulley',27,206,74],['weight',48,216,96],['lift',108,209,56],['hook',25,208,80],['lever',30],['signal',25],['sluice',62]],
 market:[['awning',148],['stall',112],['kettle',28],['tank',48],['scale',39],['oranges',41],['bowls',23],['seat',35],['sign',51,205,80]],
 loft:[['line',152,213,113],['machine',46],['bolts',71],['iron',23],['basket',43],['peg',15],['shears',31],['table',118],['sock',61]]
}
const pieces=[]
for(const [sheet,rows] of Object.entries(sheets)){
 const file='original/'+sheet+'.webp'
 const bounds=run('convert',[file,'-alpha','extract','-threshold','49%','-crop','418x418','+repage','-format','%@ ','info:']).toString().trim().split(' ')
 if(bounds.length!==9)throw Error(file)
 rows.forEach(([id,width,px,py],i)=>{
  const [w,h,x,y]=bounds[i].split(/[x+]/).map(Number)
  if(Math.min(x,y,418-x-w,418-y-h)<4)throw Error(id)
  const sw=w+4,sh=h+4, scale=width*2/sw
  const W=width*2,H=Math.round(sh*scale)
  px??=x+w/2;py??=y+h
  const pivot=[Math.round((px-x+2)*scale),Math.min(H-1,Math.round((py-y+2)*H/sh))]
  pieces.push({id,file,crop:[x-2+418*(i%3),y-2+418*Math.floor(i/3),sw,sh],pivot,W,H})
 })
}
const used=[]
const args=['-size','1024x704','xc:none'], data={}
for(const p of pieces.sort((a,b)=>b.H-a.H)){
 const {id,file,crop:[cx,cy,cw,ch],W,H,pivot}=p
 let x=2,y=Infinity
 for(const a of [2,...used.map(r=>r[2]+4)]) for(const b of [2,...used.map(r=>r[3]+4)]){
  if(a+W>1022 || b>y || (b===y && a>=x)) continue
  if(used.every(([l,t,r,d])=>a+W+4<=l||b+H+4<=t||a>=r+4||b>=d+4)){x=a;y=b}
 }
 if(y+H>702)throw Error('overflow '+id)
 data[id]={rect:[x,y,W,H],pivot}
 args.push('(',file,'-crop',cw+'x'+ch+'+'+cx+'+'+cy,'+repage','-channel','A','-level','12%,100%','+channel','-resize',W+'x'+H+'!',')','-geometry','+'+x+'+'+y,'-composite')
 used.push([x,y,x+W,y+H])
}
run('convert',[...args,'-strip','-define','webp:lossless=true','-define','webp:exact=true','atlas.webp'])
fs.writeFileSync('atlas.json',JSON.stringify({density:2,sprites:data},null,2)+'\n')
console.log(Object.keys(data).length,Math.max(...used.map(r=>r[3])))
// 축이 잘려 나가거나 보간 시 이웃한 그림이 번지지 않도록 확인한다.
const assert=require('node:assert/strict'), list=Object.values(data)
assert.equal(list.length,36)
for(const [i,{rect:[x,y,w,h],pivot:[p,q]}] of list.entries()){
 assert(x>=2&&y>=2&&x+w<=1022&&y+h<=702&&p>=0&&p<w&&q>=0&&q<h)
 for(const {rect:[a,b,u,v]} of list.slice(i+1))assert(x+w+4<=a||a+u+4<=x||y+h+4<=b||b+v+4<=y)
}

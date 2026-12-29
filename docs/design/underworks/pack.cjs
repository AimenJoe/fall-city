// 원화마다 칸 경계가 다르다. 밧줄, 닻과 날개 끝을 포함해 지정한다.
const {execFileSync:run}=require('node:child_process'),fs=require('node:fs')
const sets={
 people:['moru soyo ol mender courier keeper',[82,102,86,78,94,89],[[0,500,972,1536],[0,506,1536]],[0,506,1024]],
 fauna:['iron thimble chime ironReady thimbleReady chimeReady',[58,44,34,56,52,66],[[0,532,985,1536]],[0,501,1024]],
 boss:['warden maestro maw wardenReady maestroReady mawReady',[121,104,128,138,126,139],[[0,509,990,1536],[0,534,994,1536]],[0,501,1024]],
 shop:['potion goggles map meter spool boot glass reel gem',Array(9).fill(52),[[0,400,831,1254]],[0,409,816,1254]],
 works:['solid crack breach debris wheel housing pipe bend gauge',[42,42,42,47,38,60,70,49,32],[[0,418,836,1254]],[0,418,836,1254]]
}
const pieces=[]
for(const [group,[names,sizes,columns,rows]] of Object.entries(sets)){
 const file='original/'+group+'.webp',level=group==='fauna'?'91%,96%':'18%,100%'
 const width=columns[0][3]
 const mask=run('convert',[file,'-alpha','extract','-depth','8','gray:-'],{maxBuffer:3000000})
 names.split(' ').forEach((id,i)=>{
  const j=Math.floor(i/3),k=i%3,xs=columns[j]||columns[0]
  if(id==='maestroReady')xs[1]=516
  let left=width,top=width,right=0,bottom=0
  for(let y=rows[j];y<rows[j+1];y++)for(let x=xs[k];x<xs[k+1];x++){
   if((id==='wardenReady'&&x>=516&&y<805)||(id==='maestroReady'&&x<534&&y>=805))continue
   if(mask[y*width+x]<(group==='fauna'?236:128))continue
   left=Math.min(left,x);top=Math.min(top,y);right=Math.max(right,x);bottom=Math.max(bottom,y)
  }
  const pad=Math.min(left-xs[k],top-rows[j],xs[k+1]-right-1,rows[j+1]-bottom-1)
  if(pad<2)throw Error(id+' '+[left,top,right,bottom])
  const cw=right-left+5,ch=bottom-top+5
  let scale=sizes[i]*2/(group==='people'?ch:group==='shop'?Math.max(cw,ch):cw)
  let W=Math.round(cw*scale),H=Math.round(ch*scale)
  if(group==='works'&&i<3)H=W
  const pivot=[Math.round(W/2),group==='people'||['iron','ironReady','thimble','thimbleReady','warden','wardenReady'].includes(id)?H-1:Math.round(H/2)]
  pieces.push({id,file,level,crop:[left-2,top-2,cw,ch],W,H,pivot})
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
 const hide=id==='wardenReady'?'18x304+516+501':id==='maestroReady'?'18x219+516+805':null
 args.push('(',file,...(hide?['-region',hide,'-channel','A','-evaluate','set','0','+channel','+region']:[]),'-crop',cw+'x'+ch+'+'+cx+'+'+cy,'+repage','-channel','A','-level',p.level,'+channel','-resize',W+'x'+H+'!',')','-geometry','+'+x+'+'+y,'-composite')
 used.push([x,y,x+W,y+H])
}
run('convert',[...args,'-strip','-define','webp:lossless=true','-define','webp:exact=true','atlas.webp'])
fs.writeFileSync('atlas.json',JSON.stringify({density:2,sprites:data},null,2)+'\n')
console.log(Object.keys(data).length,Math.max(...used.map(r=>r[3])))
// 축이 잘려 나가거나 보간 시 이웃한 그림이 번지지 않도록 확인한다.
const assert=require('node:assert/strict'), list=Object.values(data)
assert.equal(list.length,36)
for(const [i,{rect:[x,y,w,h],pivot:[p,q]}] of list.entries()){
 assert(x>=2&&y>=2&&x+w<=1022&&y+h<=894&&p>=0&&p<w&&q>=0&&q<h)
 for(const {rect:[a,b,u,v]} of list.slice(i+1))assert(x+w+4<=a||a+u+4<=x||y+h+4<=b||b+v+4<=y)
}

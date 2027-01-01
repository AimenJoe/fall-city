function isolate(p,w,h){
 const n=w*h, L=Float32Array.from({length:n},(_,k)=>p[k*4]*.21+p[k*4+1]*.72+p[k*4+2]*.07)
 const line=[]
 for(let y=h-55;y<h;y++){
  let count=0
  for(let x=0;x<w;x++)count+=L[y*w+x]<215
  if(count>w*.435)line.push(y)
 }
 if(!line.length||line.length>5)throw Error('inspect baseline')
 const floor=line.at(-1),low=line[0]
 const mask=Uint8Array.from(L,(v,i)=>+(v<198&&i<w*low))
 for(let y=low;y<=floor;y++)for(let i=w*y;i<w*(y+1);i++)mask[i]=+(mask[i-w]&&L[i]<103)
 function comp(bits,mode=4){
  const vis=new Uint8Array(n),list=[]
  for(let i=0;i<n;i++)if(bits[i]&&!vis[i]){
   const todo=[i];vis[i]=1
   for(let j=0;j<todo.length;j++){
    const t=todo[j]
    for(let d of (mode==4?[-w,-1,1,w]:[-w-1,-w,-w+1,-1,1,w-1,w,w+1]))
     if(bits[t+d]&&!vis[t+d]&&Math.abs((t+d)%w-t%w)<2){todo.push(t+d);vis[t+d]=1}
   }list.push(todo)
  }
  return list.sort((a,b)=>b.length-a.length)
 }
 const regions=comp(mask,8),main=regions[0]
 if(!main||main.length<9000)throw Error('inspect body')
 mask.fill(0)
 for(let i of main)mask[i]=1
 const top=Math.floor(main[0]/w)
 for(let hole of comp(mask.map(v=>1-v))){
  if(hole[0]===0||hole.length>2900)continue
  if(hole.length<13||hole.every(i=>i<w*(top+55)))for(let i of hole)mask[i]=1
 }
 const output=Buffer.alloc(n*4)
 let min=w,max=0,bottom=0
 for(let i=0;i<n;i++)if(mask[i]){
  min=Math.min(min,i%w);max=Math.max(max,i%w);bottom=Math.max(bottom,Math.floor(i/w))
  const edge=!mask[i-w]||!mask[i-1]||!mask[i+1]||!mask[i+w]
  const a=edge&&L[i]>86?Math.max(0.18,Math.min(1,(235-L[i])/158)):1
  for(let j=0;j<3;j++)output[4*i+j]=Math.max(0,Math.min(255,Math.round((p[4*i+j]-235*(1-a))/a)))
  output[4*i+3]=Math.round(255*a)
 }
 return {output,measure:{line,top,bottom,min,max,main:main.length,other:regions[1]?.length||0}}
}
module.exports=isolate

// Remove isolated source/resize flecks at two alpha thresholds, only outside the main body.
module.exports.clean=function clean(p,w){
 const n=p.length/4
 for(const threshold of [128,8]){
  const a=new Uint8Array(n)
  for(let i=0;i<n;i++)a[i]=+(p[i*4+3]>=threshold)
  for(let i=0;i<n;i++)if(a[i]){
   const q=[i];a[i]=0
   for(let j=0;j<q.length;j++)for(let d of [-w-1,-w,-w+1,-1,1,w-1,w,w+1]){
    const k=q[j]+d
    if(a[k]&&Math.abs(k%w-q[j]%w)<2){a[k]=0;q.push(k)}
   }
   if(q.length<=3)for(let k of q)p.fill(0,k*4,k*4+4)
   else if(q.length<500)throw Error('inspect disconnected component')
  }
 }
}

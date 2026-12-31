// Coordinates are measured on the reference sheet, not inferred from changing silhouettes.
const run=require('node:child_process').execFileSync
const rows=[
 ['warden',0,340,[0,358,721,1080,1448],[[111,323],[474,323],[826,323],[1148,323]]],
 ['maestro',340,675,[0,358,731,1088,1448],[[195,495],[549,510],[905,500],[1272,509]]],
 ['courier',675,1086,[0,365,725,1070,1448],[[163,1036],[524,1036],[881,1036],[1220,1036]]]
]
const args=['-size','768x576','xc:none'],frames={}
for(const [r,[name,y,end,x,pivots]] of rows.entries()){
 frames[name]=pivots.map(([a,b],i)=>{
  const w=x[i+1]-x[i],h=end-y,u=192*i,v=192*r
  const dx=Math.floor((192-Math.round(w/2))/2),dy=Math.floor((192-Math.round(h*.44))/2)
  const scale=r===2?.44:.5
  const left=r===2?10:dx,top=r===2?dy:Math.floor((192-h/2)/2)
  const W=Math.round(w*scale),H=Math.round(h*scale)
  if(left<2||top<2||left+W>190||top+H>190)throw Error(name+i)
  args.push('(','poses.webp','-crop',w+'x'+h+'+'+x[i]+'+'+y,'+repage','-channel','A','-level','12%,100%','+channel','-resize',W+'x'+H+'!',')','-geometry','+'+(u+left)+'+'+(v+top),'-composite')
  return {rect:[u,v,192,192],pivot:[left+(a-x[i])*W/w,top+(b-y)*H/h]}
 })
}
run('convert',[...args,'-strip','-define','webp:lossless=true','cells.webp'])
require('node:fs').writeFileSync('cells.json',JSON.stringify(frames,null,2)+'\n')

// Expand the paper only. Every source RGB value, including the blade and grip, stays intact.
const fs=require('node:fs'), path=require('node:path'), assert=require('node:assert/strict')
const {PNG}=require('pngjs')
const src=fs.readFileSync(path.join(__dirname,'../armed_transition_ref/Identity-01.png'))
assert.equal(require('node:crypto').createHash('sha256').update(src).digest('hex'),'19d4554d119f1f4762a3b4fa67815ccfcb0b8f322ce34bc805a4a0825dfa56d8')
const a=PNG.sync.read(src), b=new PNG({width:1152,height:648}), L=392,T=42
assert.equal(a.width,324)
assert.equal(a.height,552)
const paper=[235,231,222]
for(let y=0;y<b.height;y++)for(let x=0;x<b.width;x++){
 const u=Math.max(0,Math.min(x-L,a.width-1)),v=Math.max(0,Math.min(y-T,a.height-1))
 const linear=Math.min(1,Math.hypot(x-L-u,y-T-v)/35)
 const t=linear*linear*(3-2*linear)
 const i=4*(u+v*a.width),j=4*(x+y*b.width)
 for(let c=0;c<3;c++) b.data[j+c]=Math.round((1-t)*a.data[i+c]+t*paper[c])
 b.data[j+3]=255
}
const out=PNG.sync.write(b,{colorType:2})
const decoded=PNG.sync.read(out)
for(let y=0;y<a.height;y++){
 const i=y*a.width*4,j=((y+T)*b.width+L)*4
 assert(a.data.subarray(i,i+4*a.width).equals(decoded.data.subarray(j,j+4*a.width)))
}
fs.writeFileSync(path.join(__dirname,'First-Cut-Wide.png'),out)

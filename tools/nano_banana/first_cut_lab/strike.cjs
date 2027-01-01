const {launch,store,history:h,width:w,height:l,assert,fs}=require('./host.cjs')
const dest=process.argv[4],x=+process.argv[5],frames=[]
store.set('fallcity.dev.save',fs.readFileSync(__dirname+'/checkpoint.txt','utf8'))
let q=launch(),s
const step=()=>s=q.step(), wait=n=>{while(n-->0)step()}
function until(f){for(let i=0;i<400;i++){if(f())return;step()}throw Error('unreachable '+x)}
function click(x,y){for(let tag of ['down','up'])q.press(tag,x,y,3)}
const hit=()=>click(w-65*l/390,321*l/390)
wait(12)
const r=q.rows['이어하기']
click((r.x+r.w/2)*w,(r.y+r.h/2)*l)
wait(8);until(()=>s.y===2032&&s.grounded);wait(15)
q.press('down',126*l/390,318*l/390,1);until(()=>s.x>=x);q.press('up',126*l/390,318*l/390,1)
wait(5)
fs.mkdirSync(dest,{recursive:true})
for(let i=-1;i<42;i++){
 if(i===0||i===8)hit()
 if(process.env.FR)global.shot=dest+'/'+String(i+1).padStart(2,'0')
 step()
 let a=h.at(-1),cel=a[11].filter(d=>d[0]===1728).map(d=>(d[1]===576?'P':'F')+d[2]).join('-')||'_'
 frames.push([i,s.tick,s.x,s.y,s.attack,s.hp,cel,a[12]])
}
console.log('swaps',global.swaps,'cells',frames.map(r=>r[6]).join(' '))
assert.equal(global.swaps,1)
fs.writeFileSync(dest+'/timeline.json',JSON.stringify(frames))

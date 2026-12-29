// Read the same self-contained route model used by the browser.
const fs=require('node:fs')
const source=fs.readFileSync(__dirname+'/index.html','utf8').split('<script id="model">')[1].split('</script>')[0]
const {rows,edges,names,path,arrive}=require('node:vm').runInNewContext(source+';({rows,edges,names,path,arrive})')
const assert=require('node:assert/strict')
const ids=rows.map(r=>r[0])
assert.equal(new Set(ids).size,21)
for(const [a,b] of edges)assert(ids.includes(a)&&ids.includes(b))
function run(route,optional=false){
 const state=new Set()
 let pos='hub'
 for(const next of route.split(' ')){
  assert(path(pos,next,state),pos+' -> '+next)
  arrive(next,state,optional)
  assert(path(next,'hub',state),'stranded at '+next)
  pos=next
 }
 return state
}
for(const [route,open,closed] of [['hub','market','shop'],['hub cargo','press','loft'],['hub market','loft','press']]){
 const s=run(route)
 assert(path('hub',open,s))
 for(const key of [closed,'bag','sky','shop'])assert(!path('hub',key,s))
}
let count=0
for(const first of ['market loft cargo','cargo press market'])
 for(const bolts of ['loft press','press loft']){
  const start='hub '+first+' '+bolts
  assert(!path('hub','shop',run(start.split(' ').slice(0,-1).join(' '))))
  assert(!path('hub','bag',run(start)))
  const mid=start+' shop hub market sky'
  assert(path('hub','bag',run(mid)))
  for(const second of ['rail eye','cargo water shaft']){
   assert(!path('hub','tower',run(mid+' '+second)))
   const other=second==='rail eye'?'cargo water shaft':'rail eye'
   const s=run(mid+' '+second+' '+other+' tower moon')
   assert(s.has('@moon'))
   for(const row of rows.filter(r=>r[4]==='✦'))assert(!s.has('@'+row[0]))
   count++
  }
 }
// Collect everything reachable except the withheld skill, including optional rewards.
function closure(without){
 const s=new Set()
 let n
 do{
  n=s.size
  for(const id of ids)if(path('hub',id,s)){
   arrive(id,s)
   s.delete(without)
  }
 }while(n!==s.size)
 return s
}
const full=closure(null)
for(const key of Object.keys(names))assert(full.has(key),key)
for(const id of ids)assert(full.has('@'+id),id)
const locks={dash:'press',up:'loft',hook:'bag',double:'ticket',slash:'dye',down:'water',jump:'rail',pull:'shaft',throw:'scale',parry:'guard',air:'eye',strike:'cable',heavy:'yard',combo:'signal',echo:'tower'}
for(const [key,id] of Object.entries(locks))assert(!closure(key).has('@'+id),key+' bypass to '+id)
console.log(count,'routes,',ids.length,'places,',edges.length,'links,',Object.keys(locks).length,'exclusive rooms')

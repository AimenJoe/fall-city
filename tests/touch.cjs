const vm=require('node:vm'),fs=require('node:fs'),assert=require('node:assert/strict');
let handlers={}, env={};
const host={addEventListener:(k,f)=>handlers[k]=f, setPointerCapture(){},getBoundingClientRect:()=>({left:0,top:0,width:800,height:400})};
vm.runInNewContext(fs.readFileSync('web/touch.js','utf8'),{window:host,document:{...host,querySelector:()=>host},miniquad_add_plugin:p=>p.register_plugin({env})});
function fire(kind,id,x){handlers[kind]({pointerId:id,pointerType:'touch',clientX:x,clientY:200,preventDefault(){}})}
function pop(){let q=[0,1,2,3].map(i=>env.pointer_sample(i));env.pointer_sample(4);return q}
for(let i=0;i<6;i++){fire('pointerdown',1,400);fire('pointerup',1,400);assert.deepEqual(pop(),[1,1,.5,.5]);assert.equal(pop()[0],3)}
fire('pointerdown',1,50);fire('pointerdown',2,720);fire('pointermove',1,200);fire('pointercancel',1,200);
assert.deepEqual([pop()[1],pop()[1],pop()[2],pop()[0]],[1,2,.25,4]);
handlers.blur();assert.equal(pop()[0],5);fire('pointermove',2,500);assert.equal(pop()[0],0);

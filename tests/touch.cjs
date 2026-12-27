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
// A physical mouse announces itself once so a touch laptop can leave the touch
// layout, and must keep its default action or the browser drops mousedown.
let kept=true;const mouse=k=>handlers[k]({pointerId:9,pointerType:'mouse',clientX:400,clientY:200,preventDefault(){kept=false}});
mouse('pointermove');assert.equal(pop()[0],0);
mouse('pointerdown');mouse('pointerup');assert.equal(pop()[0],6);assert.equal(pop()[0],0);assert(kept);
// The end of a touch is cancelled, so no emulated click follows it, and a tap never reports a mouse.
let stopped=0;handlers.touchend({preventDefault(){stopped++}});assert.equal(stopped,1);
fire('pointerdown',1,400);fire('pointerup',1,400);assert.deepEqual([pop()[0],pop()[0],pop()[0]],[1,3,0]);
// Adjacent large IDs collapse when sent directly as floats. Releasing either
// contact must not interrupt the other, even if explicit capture fails.
host.setPointerCapture=()=>{throw new Error('capture unavailable')};
assert.equal(Math.fround(16777216),Math.fround(16777217));
for(const end of ['pointerup','pointercancel','lostpointercapture'])for(const x of [100,700]){
 fire('pointerdown',16777216,x);fire('pointerdown',16777217,800-x);
 const a=Math.fround(pop()[1]),b=Math.fround(pop()[1]);assert.notEqual(a,b);
 fire(end,16777216,x);fire('pointermove',16777217,300);
 assert.deepEqual(pop().slice(0,2),[end==='pointerup'?3:4,a]);assert.equal(pop()[1],b);
 fire('pointerdown',16777218,x);assert.notEqual(pop()[1],b);
 fire('pointerup',16777218,x);assert.equal(pop()[0],3);
 fire('pointercancel',16777217,300);assert.equal(pop()[1],b);
}

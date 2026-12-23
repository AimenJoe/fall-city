const assert=require('node:assert/strict'),vm=require('node:vm'),fs=require('node:fs');
const frames=[],keys=[];
class Target {
 constructor(){this.listeners={};this.children=[];this.dataset={};const s=new Set();this.classList={contains:k=>s.has(k),add:k=>s.add(k),remove:k=>s.delete(k),toggle:(k,b)=>b?s.add(k):s.delete(k)};}
 addEventListener(t,f){(this.listeners[t]??=[]).push(f)}
 dispatchEvent(e){for(const f of this.listeners[e.type]||[])f(e)}
 focus(){}
 closest(){return this}
 hasPointerCapture(){return false}
 append(b){this.children.push(b)}
 querySelectorAll(){return Object.values(buttons)}
}
const win=new Target(),doc=new Target(),media=new Target(),buttons={};
const els=Object.fromEntries(['canvas','#controls','#rooms','#select','#compare'].map(k=>[k,new Target()]));
doc.body=new Target();doc.querySelector=k=>els[k];doc.createElement=()=>new Target();
win.fallCityState={scenario:7};
class Key{constructor(type,opts){this.type=type;Object.assign(this,opts)}}
vm.runInNewContext(fs.readFileSync('dist/touch.js','utf8'),{window:win,document:doc,navigator:{maxTouchPoints:5},matchMedia:()=>media,requestAnimationFrame:f=>frames.push(f),KeyboardEvent:Key,Event:Key});
for(const t of ['keydown','keyup'])els.canvas.addEventListener(t,e=>keys.push([t,e.code]));
function down(id,code){
 const b=buttons[code]??=new Target();b.dataset.code=code;
 els['#controls'].dispatchEvent({type:'pointerdown',pointerId:id,target:b,preventDefault(){}});
}
function up(id,type='pointerup'){win.dispatchEvent({type,pointerId:id})}
function tick(){frames.splice(0).forEach(f=>f())}
down(1,'KeyD');down(2,'Space');up(2);tick();assert.equal(keys.length,3);tick();
assert.deepEqual(keys.pop(),['keyup','Space']);up(1,'pointercancel');assert.deepEqual(keys.pop(),['keyup','KeyD']);
down(4,'KeyK');down(5,'KeyK');up(4);tick();tick();assert.deepEqual(keys.at(-1),['keydown','KeyK']);up(5,'lostpointercapture');assert.deepEqual(keys.at(-1),['keyup','KeyK']);
for(const code of ['KeyK','KeyJ','KeyA','KeyR']){down(1,code);up(1);tick();tick();assert.deepEqual(keys.slice(-2),[['keydown',code],['keyup',code]])}
down(3,'KeyJ');media.dispatchEvent({type:'change'});assert.deepEqual(keys.at(-1),['keyup','KeyJ']);
down(6,'KeyA');win.dispatchEvent({type:'blur'});assert.deepEqual(keys.at(-1),['keyup','KeyA']);
for(let i=0;i<9;i++){els['#select'].onclick();els['#rooms'].children[i].onclick();tick();tick();assert.deepEqual(keys.at(-1),['keyup','Digit'+(i+1)])}
console.log('Input adapter OK');

win.fallCityState.tick=7;
down(9,'KeyD');up(9);tick();assert.deepEqual(keys.at(-1),['keydown','KeyD']);
win.fallCityState.tick=8;tick();assert.deepEqual(keys.at(-1),['keyup','KeyD']);
down(10,'KeyA');win.fallCityState.tick++;up(10);assert.deepEqual(keys.at(-1),['keyup','KeyA']);

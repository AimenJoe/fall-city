const vm=require('node:vm'),fs=require('node:fs'),assert=require('node:assert/strict');
const env={},store=new Map(),memory={buffer:new ArrayBuffer(256)};
let blocked=false;
const guard=f=>(...a)=>{if(blocked)throw new Error('storage blocked');return f(...a)};
const localStorage={getItem:guard(k=>store.get(k)??null),setItem:guard((k,v)=>store.set(k,v)),removeItem:guard(k=>store.delete(k))};
let plugin;
vm.runInNewContext(fs.readFileSync('web/save.js','utf8'),{localStorage,TextEncoder,TextDecoder,Uint8Array,wasm_memory:memory,miniquad_add_plugin:p=>{plugin=p;p.register_plugin({env})}});
assert.deepEqual([plugin.name,plugin.version],['fall_city_save',1]);
const write=(cell,s)=>{const b=new TextEncoder().encode(s);new Uint8Array(memory.buffer).set(b,16);return env.fall_city_save_write(cell,16,b.length)};
const read=cell=>{const n=env.fall_city_save_len(cell);env.fall_city_save_read(cell,64,n);return new TextDecoder().decode(new Uint8Array(memory.buffer,64,n))};
for(let cell=0;cell<4;cell++){
 assert.equal(read(cell),'');
 assert.equal(write(cell,`v=1\nplace=회랑${cell}\n`),1);
}
// Production and development never share a cell, and lengths are UTF-8 bytes.
assert.deepEqual([...store.keys()].sort(),['fallcity.dev.save','fallcity.dev.settings','fallcity.save','fallcity.settings']);
for(let cell=0;cell<4;cell++)assert.equal(read(cell),`v=1\nplace=회랑${cell}\n`);
memory.buffer=new ArrayBuffer(512);
assert.equal(read(1),'v=1\nplace=회랑1\n');
assert.equal(write(0,''),1);assert.equal(read(0),'');assert.equal(store.size,3);
blocked=true;
assert.equal(env.fall_city_save_len(1),0);
assert.equal(write(1,'v=1\n'),0);assert.equal(write(1,''),0);
blocked=false;
assert.equal(read(1),'v=1\nplace=회랑1\n');

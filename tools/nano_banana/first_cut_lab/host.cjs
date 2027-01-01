const fs=require('fs'),vm=require('vm'),crypto=require('crypto'),assert=require('assert/strict');
const width=Number(process.argv[2]),height=width===568?320:390,game=process.argv[3]||'both/dist',raw=fs.readFileSync(game+'/game.wasm')
process.env.MESA_SHADER_CACHE_DISABLE="true"; const {egl,hook}=require("./gl.cjs"),dump=egl(width,height);global.shot=""
const mod=new WebAssembly.Module(raw),store=new Map,history=[]
console.log('WASM',crypto.createHash('sha256').update(raw).digest('hex'))
function launch(otherGame=null){
 let src=otherGame??game, artifact=otherGame?fs.readFileSync(src+'/game.wasm'):raw,code=otherGame?new WebAssembly.Module(artifact):mod
 console.log('instance',src,crypto.createHash('sha256').update(artifact).digest('hex'))
 let id=0,sec=123456789,mem,w,frames=0,draw=[],audio=[],tid=0,buf=0,active=33984
 let tex=new Map,attrs=new Map,env={},listeners={},canvas={clientWidth:width,clientHeight:height,getBoundingClientRect:()=>({width,height,left:0,top:0}),addEventListener:(k,f)=>listeners[k]=f}
 const ptr=(p,n)=>new Uint8Array(mem.buffer,p,n),text=(p,n)=>new TextDecoder().decode(ptr(p,n))
 const next=()=>++id,gen=(n,p)=>{for(let i=0;i<n;i++)new Uint32Array(mem.buffer,p+i*4,1)[0]=next()}
 const glstat=(s,q,p)=>new Int32Array(mem.buffer,p,1)[0]=q===0x8b84?0:1
 for(const {name} of WebAssembly.Module.imports(code))env[name]=name.startsWith('glGen')?gen:()=>0
 function record(){
  let t=tex.get(tid),a=attrs.get(buf)
  if(!t||!a||![3072,3840,3456,1728].includes(t[0]))return
  let [W,H]=t,u=Math.min(a[3],a[13],a[23],a[33]),v=Math.min(a[4],a[14],a[24],a[34])
  draw.push([W,H,W===1728?Math.round(u*6)+Math.round(v*H/(H===576?192:224))*6:Math.round(u*W/192)+Math.round(v*H/192)*W/192,a[0],a[1]])
 }
 Object.assign(env,{console_log:(p,n)=>console.warn(text(p,n)),console_warn:(p,n)=>console.warn(text(p,n)),now:()=>sec,
 canvas_width:()=>width,canvas_height:()=>height,dpi_scale:()=>1,init_webgl:()=>1,glGetString:()=>{let s=Buffer.from('WebGL 2.0\0'),p=w.allocate_vec_u8(s.length);ptr(p,s.length).set(s);return p},
 glGetIntegerv:(q,p)=>new Int32Array(mem.buffer,p,1)[0]=q===0x0d33?16384:0,glCheckFramebufferStatus:()=>0x8cd5,
 glGetProgramiv:glstat,glGetShaderiv:glstat,glCreateProgram:next,glCreateShader:next,glGetAttribLocation:()=>0,glGetUniformLocation:next,glGenerateMipmap:()=>{},
 glActiveTexture:k=>active=k,glBindTexture:(k,t)=>{if(active===33984&&k===3553)tid=t},glTexImage2D:(k,l,f,x,y)=>{if(l===0)tex.set(tid,[x,y])},glBindBuffer:(k,b)=>{if(k===34962)buf=b},glBufferSubData:(k,off,n,p)=>{if(k===34962&&off===0&&n>=160)attrs.set(buf,new Float32Array(mem.buffer,p,40).slice())},glDrawElementsInstanced:record,
 audio_source_is_loaded:()=>1,audio_add_buffer:next,audio_play_buffer:i=>audio.push(i)})
 const c={window:{addEventListener(){}},document:{querySelector:()=>canvas,addEventListener(){}},TextEncoder,TextDecoder,Uint8Array,localStorage:{getItem:k=>store.get(k)??null,setItem:(k,v)=>store.set(k,v),removeItem:k=>store.delete(k)},miniquad_add_plugin:p=>p.register_plugin({env}),UTF8ToString:text,navigator:{maxTouchPoints:5}}
 for(const name of ['touch.js','save.js'])vm.runInNewContext(fs.readFileSync(src+'/'+name,'utf8'),c)
const observe=Object.fromEntries(["glActiveTexture","glBindTexture","glTexImage2D","glBindBuffer","glBufferSubData","glDrawElementsInstanced"].map(k=>[k,env[k]]))
hook(env,()=>mem,()=>!!global.shot)
for (const [n,log] of Object.entries(observe)){let real=env[n];env[n]=(...args)=>{log(...args);return real(...args)}}
 w=new WebAssembly.Instance(code,{env}).exports;c.wasm_memory=mem=w.memory;w.main();w.resize(width,height)
 const step=(ms=1000/60)=>{draw=[];audio=[];sec+=ms/1000;w.frame();frames++;if(global.shot){dump(global.shot);global.shot=""}let s=c.window.fallCityState;if(s)history.push([frames,ms,s.tick,s.x,s.y,s.vx,s.vy,s.grounded,s.attack,s.dialogue,s.tips,draw,audio]);return s}
 function press(type,x,y,i=1){listeners['pointer'+type]({pointerType:'touch',pointerId:16777216+i,clientX:x,clientY:y,preventDefault(){}})}
 return {step,press,get state(){return c.window.fallCityState},get rows(){return c.window.fallCityRows}}
}
module.exports={launch,store,history,width,height,fs,assert}
if(require.main===module){let q=launch();for(let i=0;i<12;i++)q.step();console.log(q.state,q.rows,history.at(-1))}

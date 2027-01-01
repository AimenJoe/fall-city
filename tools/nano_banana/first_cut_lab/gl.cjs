const k=require('koffi'),lib=k.load('libEGL.so.1'),gl=k.load('libGL.so.1'),fs=require("fs"),assert=require('node:assert')
const sig=(lib,name,t='void',args='')=>lib.func(name,t,args.split('').map(q=>({i:'int',p:'void *',f:'float',a:'intptr_t',s:'str'}[q])))
function egl(w,h) {
 process.env.EGL_PLATFORM="surfaceless";process.env.LIBGL_ALWAYS_SOFTWARE="true";process.env.LP_NUM_THREADS="2"
 const fn=(name,t,types,...args)=>sig(lib,'egl'+name,t,types)(...args)
 let d=fn('GetDisplay','void *','p',null);assert(fn('Initialize','int','ppp',d,null,null));assert(fn('BindAPI','int','i',0x30a0))
 let box=new BigUint64Array(1),qty=new Int32Array(1)
 let arr=(...a)=>new Int32Array(a.concat(0x3038))
 assert(fn('ChooseConfig','int','pppip',d,arr(0x3033,1,0x3040,64,0x3024,8,0x3023,8,0x3022,8,0x3021,8),box,1,qty));assert(qty[0])
 const conf=k.decode(box,"void *")
 let c=fn('CreateContext','void *','pppp',d,conf,null,arr(0x3098,3)),s=fn('CreatePbufferSurface','void *','ppp',d,conf,arr(0x3057,w,0x3056,h));assert(s&&c);assert(fn('MakeCurrent','int','pppp',d,s,s,c))
 console.log('renderer',sig(gl,'glGetString','str','i')(0x1f01))
 const read=sig(gl,'glReadPixels','void','iiiiiip'),err=sig(gl,'glGetError','int','')
 return path=>{let buf=Buffer.alloc(w*h*4);read(0,0,w,h,6408,5121,buf);let e=err();if(e)console.log('glError',e);fs.writeFileSync(path+'.rgba',buf)}
}
function hook(env,mem,on){
 const custom={GetIntegerv:'ip',GetProgramiv:'iip',GetShaderiv:'iip',GetAttribLocation:'ip',GetUniformLocation:'ip',BufferData:'iapi',BufferSubData:'iaap',TexImage2D:'iiiiiiiip',TexSubImage2D:'iiiiiiiip',ReadPixels:'iiiiiip',DrawBuffers:'ip',VertexAttribPointer:'iiiiia',VertexAttribIPointer:'iiiia',DrawElementsInstanced:'iiiai',ClearColor:'ffff',ClearDepthf:'f',UniformMatrix4fv:'iiip',GetShaderInfoLog:'iipp',GetProgramInfoLog:'iipp'}
 let ptr=p=>p?new Uint8Array(mem().buffer,p):null
 const source=sig(gl,'glShaderSource','void','iipp')
 for(let name in env){
 if(!name.startsWith('gl')||name==='glGetString')continue
 let key=name.slice(2)
 if(key==='ShaderSource'){env[name]=(id,n,p,len)=>{assert.equal(n,1);let addr=new Uint32Array(mem().buffer,p,1)[0];source(id,1,new BigUint64Array([BigInt(k.address(k.load("libc.so.6").func("void *memchr(void*, int, size_t)")(ptr(addr),ptr(addr)[0],1)))]),ptr(len))};continue}
 let args=custom[key]??(/^Gen(?!erate)|^Delete(?!Shader|Program)/.test(key)?'ip':/^Uniform[1-4][fi]v/.test(key)?'iip':null),f
 let ret=/^Create|^GetAttribLocation|^GetUniformLocation|^CheckFramebuffer/.test(key)?'int':'void'
 env[name]=(...a)=>{
 if(key==='DrawElementsInstanced'&&!on())return
 args??='i'.repeat(a.length)
 if(!f)f=sig(gl,name,ret,args)
 if(args.includes('p'))for(let i=0;i<a.length;i++)if(args[i]==='p')a[i]=ptr(a[i])
 if(key==='TexImage2D'&&a[1]===0&&a[3]===1728&&a[4]===576&&a[8]){
  const original=fs.readFileSync(process.env.CEL_OUT+'/release.rgba')
  assert(Buffer.from(a[8].subarray(0,original.length)).equals(original),'unexpected atlas')
  a[8]=fs.readFileSync(process.env.CEL_OUT+'/'+process.env.VARIANT+'.rgba')
  global.swaps=(global.swaps||0)+1
 }
 return f(...a)
 }
 }
}
module.exports={egl,hook}

// Saved text lives in localStorage. Rust owns the format, this file only moves bytes.
(() => {
 const keys=['fallcity.save','fallcity.settings','fallcity.dev.save','fallcity.dev.settings'];
 // Reading or writing can throw when the browser blocks storage or it is full.
 const bytes=cell=>{
  try{return new TextEncoder().encode(localStorage.getItem(keys[cell])??'')}catch{return new Uint8Array()}
 };
 // The view is rebuilt on every call because wasm memory may have grown.
 const view=(ptr,len)=>new Uint8Array(wasm_memory.buffer,ptr,len);
 miniquad_add_plugin({name:'fall_city_save',version:1,register_plugin(i){
  const env=i.env;
  env.fall_city_save_len=cell=>bytes(cell).length;
  env.fall_city_save_read=(cell,ptr,len)=>view(ptr,len).set(bytes(cell).subarray(0,len));
  env.fall_city_save_write=(cell,ptr,len)=>{
   try{
    if(len)localStorage.setItem(keys[cell],new TextDecoder().decode(view(ptr,len).slice()));
    else localStorage.removeItem(keys[cell]);
    return 1;
   }catch{return 0}
  };
 }});
})();

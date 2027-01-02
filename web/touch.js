// The DOM transports pointer samples only. Rust owns hit testing and layout.
(() => {
 const canvas=document.querySelector("canvas"), points=[], ids=new Map();
 // WASM samples are f32. Allocate compact IDs per live contact, including on Safari.
 function acquire(id){
  let slot=1;
  while([...ids.values()].includes(slot))slot++;
  ids.set(id,slot);
 }
 const push=(type,event)=>{
  const r=canvas.getBoundingClientRect();
  const point=[type,ids.get(event.pointerId),(event.clientX-r.left)/r.width,(event.clientY-r.top)/r.height];
  const prev=points.at(-1);
  if(type===2&&prev?.[0]===2&&prev[1]===point[1])points.pop();
  points.push(point);
 };
 for(const [name,type] of [['pointerdown',1],['pointermove',2],['pointerup',3],['pointercancel',4],['lostpointercapture',4]]){
  canvas.addEventListener(name,e=>{
   // Only a physical mouse opens a mouse pointer. Emulated clicks after a touch never get here.
   if(e.pointerType==='mouse'){if(type===1)points.push([6,0,0,0]);return}
   if(type===1){
    if(ids.has(e.pointerId))return;
    acquire(e.pointerId);
    try{canvas.setPointerCapture(e.pointerId)}catch{/* Implicit touch capture may still deliver moves. */}
   }
   if(!ids.has(e.pointerId))return;
   push(type,e);if(type>2)ids.delete(e.pointerId);
   e.preventDefault();
  });
 }
 for(const event of ['contextmenu','dblclick','touchend','dragstart','selectstart'])
  canvas.addEventListener(event,e=>e.preventDefault(),{passive:false});
 function cancel(){ids.clear();points.length=0;points.push([5,0,0,0]);}
 window.addEventListener('blur',cancel);
 // Layout can settle after the orientation event, especially with Safari toolbars.
 let last='';
 function syncSurface(){
  const key=[canvas.clientWidth,canvas.clientHeight,window.devicePixelRatio].join('/');
  if(!canvas.clientWidth||!canvas.clientHeight||typeof wasm_exports==='undefined'||!wasm_exports?.resize)return;
  if(last && key!==last)cancel();
  last=key;
  resize(canvas,wasm_exports.resize);
 }
 if(typeof ResizeObserver!=='undefined')new ResizeObserver(syncSurface).observe(canvas);
 window.addEventListener('resize',syncSurface);
 window.visualViewport?.addEventListener('resize',syncSurface);
 window.addEventListener('orientationchange',()=>{cancel();requestAnimationFrame(syncSurface)});
 window.addEventListener('pageshow',syncSurface);
 document.addEventListener('visibilitychange',()=>{if(document.hidden)cancel()});
 miniquad_add_plugin({name:"fall_city_probe",version:1,register_plugin(i){
  const env=i.env;
  env.concourse_state=(tick,x,y,grounded,claim)=>{window.fallCityState={tick,x,y,grounded,claim}};
  env.pointer_sample=k=>k===4?(points.shift(),0):points[0]?.[k]??0;
  // 0 asks for less motion; 1 and 2 are the shares of the width covered on the left and right.
  env.surroundings=k=>window.fallCityAround?.[k]??0;
  env.has_touch=()=>navigator.maxTouchPoints>0?1:0;
  env.fall_city_state=(scenario,tick,x,y,hp,enemy_hp,attack,dash,windup,phase,room,flags,lifts,deaths,vx,vy,grounded,uses,ready,paused,dev,menu,touch,swap,size,gaze,aim,look,dashCut,lesson,tips,weapon,holding,moves,enemyAge,dialogue,read)=>{
   window.fallCityState={scenario,tick,x,y,hp,enemy_hp,attack,dash,windup,phase,room,flags,lifts,deaths,vx,vy,grounded,uses,ready,paused,dev,menu,touch,swap,size,gaze,aim,look,dashCut,lesson,tips,weapon,holding,moves,enemyAge,dialogue,read,version:"0.2.1"};
   window.fallCityRows={};
  };
  // Menu rows by their label, as shares of the canvas. Tests press these instead of fixed coordinates.
  env.fall_city_row=(name,len,x,y,w,h)=>{window.fallCityRows[UTF8ToString(name,len)]={x,y,w,h}};
  // CEL pose and tether state share the exploration clock.
  env.fall_city_hook=(tick,x,y,vx,vy,ground,hanging,hooks,flings,throws,bells,hp,holding,paused,pose,chain)=>{
   window.fallCityHook={tick,x,y,vx,vy,ground,hanging,hooks,flings,throws,bells,hp,holding,paused,pose,chain};
  };
 }});
})();

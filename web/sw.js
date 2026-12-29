// 오프라인 실행. 받을 수 있으면 늘 새 파일을 쓰고, 망이 끊겼거나 서버가 고장(5xx)일 때만 마지막으로 받은 파일을 쓴다.
// 한 번 열 때 모든 파일을 새로 확인하므로 옛 판과 새 판이 섞이지 않는다. 저장(localStorage)은 건드리지 않는다.
const CACHE='fall-city';
const FILES=['./','boot.js','cover.js','game.wasm','gamepads.js','icons/icon-192.png','icons/sky.webp','icons/title.png','manifest.webmanifest','mq_js_bundle.js','save.js','shell.js','touch.js'];
self.addEventListener('install',e=>e.waitUntil(
 // 방금 게임이 받은 것은 바뀌지 않았는지만 확인한다.
 caches.open(CACHE).then(c=>c.addAll(FILES.map(f=>new Request(f,{cache:'no-cache'}))))
));
self.addEventListener('fetch',e=>{
 if(e.request.method!=='GET'||new URL(e.request.url).origin!==location.origin)return;
 e.respondWith((async()=>{
  const cache=await caches.open(CACHE);
  const kept=async()=>await cache.match(e.request,{ignoreSearch:true})||(e.request.mode==='navigate'&&await cache.match('./'))||null;
  let res;
  try{res=await fetch(e.request)}
  catch(error){
   const old=await kept();
   if(old)return old;
   throw error;
  }
  if(res.status>=500)return await kept()||res;
  if(res.status===200&&!res.redirected)e.waitUntil(cache.put(e.request,res.clone()).catch(()=>{}));
  return res;
 })());
});

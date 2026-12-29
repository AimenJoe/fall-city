// 오프라인 실행. 받을 수 있으면 늘 새 파일을 쓰고, 망이 끊겼거나 서버가 고장(5xx)일 때만 마지막으로 받은 파일을 쓴다.
// 한 번 열 때 모든 파일을 새로 확인하므로 옛 판과 새 판이 섞이지 않는다. 저장(localStorage)은 건드리지 않는다.
const CACHE='fall-city';
const FILES=['./','boot.js','cover.js','game.wasm','gamepads.js','icons/icon-192.png','icons/sky.webp','icons/title.png','manifest.webmanifest','mq_js_bundle.js','save.js','shell.js','touch.js'];
// 물음표 뒤를 뗀 주소로 적고 찾는다. 함께 적으면 `./`와 `./?a`의 사본이 따로 생겨 옛 첫 페이지와 새 파일이 섞인다.
const bare=url=>{const at=new URL(url);at.search=at.hash='';return at.href};
self.addEventListener('install',e=>e.waitUntil(
 // 방금 게임이 받은 것은 바뀌지 않았는지만 확인한다.
 caches.open(CACHE).then(c=>c.addAll(FILES.map(f=>new Request(f,{cache:'no-cache'}))))
));
// 앞의 판이 물음표째 적어 둔 사본을 지운다. 떼고 적은 것은 install이 방금 새로 받았다.
self.addEventListener('activate',e=>e.waitUntil(
 caches.open(CACHE).then(async c=>{for(const r of await c.keys())if(r.url!==bare(r.url))await c.delete(r)})
));
self.addEventListener('fetch',e=>{
 if(e.request.method!=='GET'||new URL(e.request.url).origin!==location.origin)return;
 e.respondWith((async()=>{
  const cache=await caches.open(CACHE);
  const opens=e.request.mode==='navigate';
  const kept=async why=>{
   const old=await cache.match(bare(e.request.url))||(opens&&await cache.match('./'))||null;
   if(old&&opens)console.info('Fall City: 받아 둔 판으로 연다 ('+why+')');
   return old;
  };
  let res;
  try{res=await fetch(e.request)}
  catch(error){
   const old=await kept('망이 끊김');
   if(old)return old;
   throw error;
  }
  if(res.status>=500)return await kept('서버 '+res.status)||res;
  if(res.status===200&&!res.redirected)e.waitUntil(cache.put(bare(e.request.url),res.clone()).catch(()=>{}));
  return res;
 })());
});

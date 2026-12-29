// 로딩 화면, 홈 화면 앱, 오프라인 실행. 게임보다 먼저 읽는다. 결정 기록은 docs/decisions/0009-pwa.md.
(() => {
 const cover=document.getElementById('cover'),bar=document.getElementById('bar'),stop=document.getElementById('stop');
 const wasmBytes=0; // tools/assemble_web.py가 실제 크기로 바꾼다. 압축 전송이면 Content-Length를 믿을 수 없다.
 let live=true,stall=0;
 function go(p,ms){
  bar.style.setProperty('--ms',ms+'ms');bar.style.setProperty('--p',p);
  bar.setAttribute('aria-valuenow',Math.round(p*100));
  clearTimeout(stall);stall=setTimeout(()=>say('생각보다 오래 걸리고 있어요.'),30000);
 }
 function say(text){
  if(!live)return;
  clearTimeout(stall);stop.querySelector('p').textContent=text;cover.classList.add('stop');
 }
 const fail=()=>say('게임을 켜지 못했어요. 다시 시도하거나 다른 브라우저로 열어 주세요.');
 stop.querySelector('button').addEventListener('click',()=>location.reload());

 // 받은 바이트가 막대의 앞 60%다. 그 뒤의 컴파일과 첫 그리기는 알 수 없어서 끝 쪽으로 천천히 다가간다.
 const plain=window.fetch;
 window.fetch=async(input,init)=>{
  const res=await plain.call(window,input,init);
  if(!/\.wasm$/.test(String(input))||!res.ok||!res.body||!window.TransformStream)return res;
  let got=0;
  const count=new TransformStream({
   transform(chunk,out){got+=chunk.byteLength;go(.03+.57*Math.min(1,got/Math.max(wasmBytes,got)),200);out.enqueue(chunk)},
   flush(){go(.96,6000)},
  });
  return new Response(res.body.pipeThrough(count),{status:res.status,headers:res.headers});
 };

 function done(){
  live=false;clearTimeout(stall);cover.classList.remove('stop');cover.classList.add('done');
  splash();
  // 첫 실행의 내려받기와 겹치지 않게 게임이 뜬 뒤에 건다.
  if('serviceWorker' in navigator&&(location.protocol==='https:'||['localhost','127.0.0.1'].includes(location.hostname)))
   navigator.serviceWorker.register('sw.js').catch(()=>{});
 }
 function start(run){
  let gl=null;
  try{const c=document.createElement('canvas');gl=c.getContext('webgl')||c.getContext('webgl2')}catch{/* 아래에서 알린다 */}
  if(!gl)return say('이 브라우저에서는 그래픽(WebGL)을 쓸 수 없어요. 다른 브라우저로 열어 주세요.');
  gl.getExtension('WEBGL_lose_context')?.loseContext();
  // 번들은 시작 실패를 console.error로만 알린다. 첫 프레임 안의 오류는 이벤트로 온다.
  const log=console.error;
  console.error=(...a)=>{if(a[0] instanceof Error)fail();log.apply(console,a)};
  window.addEventListener('error',fail);window.addEventListener('unhandledrejection',fail);
  go(.03,200);run();
  // touch.js가 상태를 적으면 그 프레임에 첫 화면이 그려진다. 한 프레임 뒤에 걷어야 빈 화면이 비치지 않는다.
  requestAnimationFrame(function watch(){requestAnimationFrame(window.fallCityState?done:watch)});
 }

 // Android는 누르면 전체 화면에서 가로로 잠글 수 있다. iPhone에는 이 API가 없어서 돌려야 한다.
 cover.addEventListener('click',async e=>{
  if(e.target.closest('button')||!matchMedia('(orientation:portrait) and (pointer:coarse)').matches)return;
  try{await document.documentElement.requestFullscreen();await screen.orientation.lock('landscape')}catch{/* 안내는 그대로 남는다 */}
 });

 // iPhone 홈 화면 앱의 높이가 lvh로도 모자라면 화면 크기로 채운다.
 if(navigator.standalone&&/iPhone|iPod/.test(navigator.userAgent)){
  const parts=[document.documentElement,document.querySelector('canvas'),cover];
  const fill=()=>{
   const side=matchMedia('(orientation:portrait)').matches?Math.max(screen.width,screen.height):Math.min(screen.width,screen.height);
   for(const e of parts)e.style.height='';
   if(parts[0].clientHeight<side-1)for(const e of parts)e.style.height=side+'px';
  };
  fill();
  window.addEventListener('resize',()=>setTimeout(fill,60));
  window.addEventListener('orientationchange',()=>setTimeout(fill,300));
  for(const ms of [200,700,1500,3000])setTimeout(fill,ms);
 }

 // iPhone은 앱을 여는 순간의 그림을 매니페스트가 아니라 화면과 크기가 똑같은 그림에서 가져온다.
 // Safari 탭에서 두 방향을 만들어 두면 홈 화면에 추가할 때 함께 담긴다.
 function splash(){
  if(navigator.standalone!==false)return;
  const title=cover.querySelector('img'),dpr=window.devicePixelRatio||1;
  // 가로로 들었을 때 노치가 가리는 폭. 세로에서는 위에서 가리는 만큼이 그 값이다.
  const notch=Math.max(...sides());
  const long=Math.max(screen.width,screen.height),short=Math.min(screen.width,screen.height);
  for(const [side,w,h] of [['portrait',short,long],['landscape',long,short]]){
   const c=document.createElement('canvas'),g=c.getContext('2d'),tall=h>w;
   c.width=w*dpr;c.height=h*dpr;g.scale(dpr,dpr);
   g.fillStyle='#071621';g.fillRect(0,0,w,h);
   const u=tall?Math.min(w*.9/470,1.2):Math.min(w/960,h/540);
   g.drawImage(title,tall?w/2-235*u:Math.max(54*u,notch+26*u),tall?h*.55:h/2-178*u,470*u,150*u);
   const link=document.createElement('link');
   link.rel='apple-touch-startup-image';link.media=`(orientation: ${side})`;link.href=c.toDataURL();
   document.head.append(link);
  }
 }
 // 메뉴가 묻는 것: 움직임을 줄일지, 왼쪽과 오른쪽이 화면 너비의 얼마만큼 가려지는지.
 const probe=document.createElement('i'),still=matchMedia('(prefers-reduced-motion:reduce)');
 probe.style.cssText='position:fixed;visibility:hidden;pointer-events:none;padding:env(safe-area-inset-top,0px) env(safe-area-inset-right,0px) 0 env(safe-area-inset-left,0px)';
 document.body.append(probe);
 function sides(){const s=getComputedStyle(probe);return [s.paddingLeft,s.paddingRight,s.paddingTop].map(v=>parseFloat(v)||0)}
 function look(){
  const [left,right]=sides(),wide=Math.max(1,window.innerWidth);
  window.fallCityAround=[+still.matches,left/wide,right/wide];
 }
 look();
 still.addEventListener?.('change',look);
 window.addEventListener('resize',look);
 window.addEventListener('orientationchange',()=>setTimeout(look,300));
 window.fallCityCover={start};
})();

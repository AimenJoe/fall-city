// 웹뷰 개발판 앱에서만 일한다. Android WebView는 패드를 Gamepad API로 넘기지 않아 앱이 대신 읽어 준다.
// 브라우저에는 FallCityApp이 없어 아무것도 바뀌지 않는다. 결정 기록은 docs/decisions/0020-dev-apks.md.
(() => {
 const app=window.FallCityApp;
 if(!app)return;
 let last='',pad=null;
 // 글자의 차례는 android-web의 Pad.state()와 같다: 버튼비트 왼X 왼Y 오른X 오른Y 왼트리거 오른트리거.
 function read(){
  const now=app.pad();
  if(now===last)return pad;
  last=now;
  if(!now)return pad=null;
  const [bits,lx,ly,rx,ry,lt,rt]=now.split(' ').map(Number);
  const buttons=Array.from({length:17},(_,i)=>{
   const pressed=(bits>>i&1)===1;
   return {pressed,touched:pressed,value:Math.max(+pressed,i===6?lt:i===7?rt:0)};
  });
  return pad={id:'Fall City app',index:0,connected:true,mapping:'standard',timestamp:performance.now(),axes:[lx,ly,rx,ry],buttons};
 }
 Object.defineProperty(navigator,'getGamepads',{configurable:true,value:()=>[read(),null,null,null]});
})();

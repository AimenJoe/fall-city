(() => {
  const canvas = document.querySelector('canvas');
  const controls = document.querySelector('#controls');
  const rooms = document.querySelector('#rooms');
  const play=document.querySelector('#play');
  const lesson=document.querySelector('#lesson');
  const initialHint=lesson?.textContent;
  // Keep Safari's tap recognizer out of play. Pointer handlers own gameplay.
  // A canceled touchend suppresses the compatibility click, so explicitly
  // activate a menu button once, only when released inside that same button.
  if(play){
    const suppress=e=>{if(e.cancelable)e.preventDefault();};
    for(const type of ['dblclick','selectstart','dragstart','contextmenu']){
      play.addEventListener(type,suppress,{passive:false});
    }
    play.addEventListener('touchend',e=>{
      if(!e.cancelable || e.defaultPrevented)return;
      const button=e.target.closest('button');
      if(!button && !controls.contains(e.target))return;
      e.preventDefault();
      if(!button || button.dataset.code || e.changedTouches.length!==1)return;
      const t=e.changedTouches[0];
      if(button.contains(document.elementFromPoint(t.clientX,t.clientY)))button.click();
    },{passive:false});
  }
  function updateHint(s){
    if(!lesson || !s)return;
    let hint='';
    if(s.scenario===6)hint='금색 빗금에 착지하면 자동으로 튀어 올라요.';
    if(s.scenario===7){
      if(s.room===4)hint=s.flags&1?'바닥 활성화! 금색 빗금에 착지해 보세요.':'오른쪽 금색 마름모를 지나 바닥을 켜세요.';
      else if(s.room===2 && !(s.flags&1))hint='바닥은 아직 잠겨 있어요. 오른쪽으로 가서 C방을 찾으세요.';
      else if(s.room===5 || (s.room===2 && (s.flags&2)))hint='금색 빗금에 착지하세요. 윗발판에 내려서 왼쪽으로 가세요.';
    }
    if(s.room===3)hint='공격 후 잔상으로 복귀하면 지난 1.5초의 공격을 재현해요.';
    if(s.room===6)hint='왼쪽은 선택 보상 · 오른쪽은 출구';
    if(s.paused)hint='금색 테두리가 현재 위치예요. 지도를 다시 눌러 계속하세요.';
    if(lesson.textContent!==(hint||initialHint)){
      lesson.textContent=hint||initialHint;
      lesson.classList.toggle('lift',Boolean(hint));
    }
  }
  const held = new Map();
  const active = new Set();
  const compare=document.querySelector('#compare');
  const directions=new Map();
  const left=document.querySelector('[data-code="KeyA"]');
  const right=document.querySelector('[data-code="KeyD"]');
  let axis=null;
  let steeringTick;
  // Only a sub-tick tap needs a deferred release. Drag and cancel always win.
  let tap=null;
  function endTap(){
    if(tap){release(tap.code);tap=null;}
  }
  function steer(shortTap=false) {
    const next=Array.from(directions.values()).at(-1) || null;
    if(next===axis)return;
    endTap();
    if(axis){
      axis.classList.remove('down');
      if(shortTap && !next && steeringTick!==undefined && steeringTick===window.fallCityState?.tick){
        tap={code:axis.dataset.code,tick:steeringTick,deadline:frame+3};
      }else release(axis.dataset.code);
    }
    axis=next;steeringTick=window.fallCityState?.tick;
    if(axis){axis.classList.add('down');press(axis.dataset.code);}
  }
  window.addEventListener('pointermove',e=>{
    if(!directions.has(e.pointerId))return;
    const a=left.getBoundingClientRect(), b=right.getBoundingClientRect();
    const x=e.clientX,y=e.clientY,mid=(a.right+b.left)/2;
    const outside=x<a.left-20||x>b.right+20||y<a.top-18||y>a.bottom+22;
    const next=outside||Math.abs(x-mid)<4?null:x<mid?left:right;
    directions.set(e.pointerId,next);steer();
  },true);
  const physical = new Set();
  const queued = new Map();
  let frame = 0;
  const touchMode = () => {
    if (!document.body.classList.contains('touch')) {
      document.body.classList.add('touch');
      requestAnimationFrame(() => window.dispatchEvent(new Event('resize')));
    }
  };
  if (navigator.maxTouchPoints || matchMedia('(pointer:coarse)').matches) touchMode();
  window.addEventListener('pointerdown', e => { if(e.pointerType === 'touch') touchMode(); },true);
  const send = (code, down) => {
    canvas.dispatchEvent(new KeyboardEvent(down ? 'keydown' : 'keyup', {
      code, key:code==='Space'?' ':code.replace(/^(Key|Digit)/,'').toLowerCase(),
      bubbles:true,cancelable:true
    }));
  };
  // A tap spanning no game frame still reaches the next input poll.
  function press(code) {
    queued.delete(code);
    if(active.has(code)) return;
    active.add(code);
    if(!physical.has(code)) send(code,true);
  }
  function release(code) {
    if (!active.delete(code)) return;
    if(!physical.has(code)) send(code,false);
  }
  function poll() {
    frame++;
    const state=window.fallCityState;
    updateHint(state);
    if(tap && (state?.tick!==tap.tick || frame>=tap.deadline))endTap();
    if(state?.dev!==undefined){
      const echo=document.querySelector('[data-code=KeyL]');
      echo.classList.toggle('ready',!!state.ready);
      if(!state.dev){
        compare.hidden=true;
        document.querySelector('#select').textContent=state.paused?'계속':'지도';
      }
    }
    if(state && compare && state.scenario===7 && state.dev){
      compare.dataset.mode='map';
      compare.textContent=state.paused?'계속':'지도';
    }else if(state && compare && compare.dataset.mode!==String(state.modern)){
      compare.dataset.mode=String(state.modern);
      compare.classList.toggle('old',!state.modern);
      compare.textContent=state.modern?'NEW ⇄ 비교':'OLD ⇄ 비교';
    }
    for(const [code,due] of queued) if(frame>=due) {
      queued.delete(code);release(code);
    }
    requestAnimationFrame(poll);
  }
  poll();
  for (const type of ['keydown','keyup']) canvas.addEventListener(type,e=>{
    if(!e.isTrusted) return;
    if(type==='keydown') physical.add(e.code);
    else {physical.delete(e.code);if(active.has(e.code)) e.stopImmediatePropagation();}
  },true);
  function finish(e) {
    if(directions.delete(e.pointerId)){steer(e.type==='pointerup');return;}
    const b=held.get(e.pointerId);
    if(!b) return;
    held.delete(e.pointerId);
    if([...held.values()].includes(b))return;
    b.classList.remove('down');
    const code=b.dataset.code;
    if(e.type==='pointerup' && code!=='Space') queued.set(code,frame+2);
    else release(code);
  }
  function reset() {
    endTap();directions.clear();steer();held.clear();queued.clear();
    controls.querySelectorAll('.down').forEach(b=>b.classList.remove('down'));
    for(const code of active) release(code);
    rooms.hidden=true;
  }
  window.addEventListener('blur',()=>{
    for(const code of physical) send(code,false);
    physical.clear();reset();
  });
  document.addEventListener('visibilitychange',reset);
  window.addEventListener('pagehide',reset);
  window.addEventListener('orientationchange',reset);
  matchMedia('(orientation:portrait)').addEventListener('change',reset);
  controls.addEventListener('contextmenu',e=>e.preventDefault());
  controls.addEventListener('pointerdown',e=>{
    const b=e.target.closest('button[data-code]');
    if(!b || (!window.fallCityState && !canvas.onkeydown))return;
    e.preventDefault();
    canvas.focus({preventScroll:true});
    if(b.hasPointerCapture(e.pointerId) || e.isTrusted)b.setPointerCapture(e.pointerId);
    if(b.dataset.code==='KeyA'||b.dataset.code==='KeyD'){
      directions.set(e.pointerId,b);steer();return;
    }
    held.set(e.pointerId,b);b.classList.add('down');
    press(b.dataset.code);
  });
  for(const t of ['pointerup','pointercancel','lostpointercapture']) window.addEventListener(t,finish,true);
  function switchMotion(){
    rooms.hidden=true;
    canvas.focus({preventScroll:true});
    release('KeyM');press('KeyM');queued.set('KeyM',frame+2);
  }
  function map(){
    reset();canvas.focus({preventScroll:true});press('KeyP');queued.set('KeyP',frame+2);
  }
  compare.onclick=()=>compare.dataset.mode==='map'?map():switchMotion();
  document.querySelector('#select').onclick=()=>{
    if(window.fallCityState?.dev===0){map();return;}
    reset();
    [...rooms.children].forEach((b,i)=>b.classList.toggle('current',window.fallCityState?.scenario===i));
    rooms.hidden=false;
  };
  ['연습 인형','순찰자','도약수','감시자','문지기','혼합 전투','탄성 바닥','탐험','이동 연습','OLD ⇄ NEW','닫기'].forEach((label,i)=>{
    const b=document.createElement('button');
    b.textContent=i>=9?label:(i+1)+' · '+label;
    b.onclick=()=>{
      reset();canvas.focus({preventScroll:true});
      if(i===10)return;if(i===9){switchMotion();return;}
      const code='Digit'+(i+1);press(code);queued.set(code,frame+2);
    };
    rooms.append(b);
  });
})();

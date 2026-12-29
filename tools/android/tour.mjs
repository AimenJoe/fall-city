// 켜져 있는 에뮬레이터에 개발판 APK를 깔고 실제로 해 본다. 빌드와 서명 검사를 다 지나도 켜자마자 죽을 수 있다.
//   node tools/android/smoke.mjs native fall-city-dev.apk shots
//   node tools/android/smoke.mjs web 시험용.apk shots [올릴.apk]
// web의 첫 APK는 이 커밋의 웹을 이 컴퓨터의 8382에서 읽는다. 둘째는 올릴 그대로이고 개발판 웹을 연다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync, readdirSync, writeFileSync} from 'node:fs';

const [kind, apk, out, real] = process.argv.slice(2);
const pkg = {native: 'io.github.aimenjoe.dev.fall_city', web: 'io.github.aimenjoe.dev.fallcityweb'}[kind];
const sleep = ms => new Promise(done => setTimeout(done, ms));
const adb = (...args) => execFileSync('adb', args, {maxBuffer: 1 << 28});
const sh = line => adb('shell', line).toString().trim();
// 가로로 든 크기.
const [H, W] = sh('wm size').match(/(\d+)x(\d+)/).slice(1).map(Number).sort((a, b) => a - b);
const pid = () => { try { return sh(`pidof ${pkg}`); } catch { return ''; } };
mkdirSync(out, {recursive: true});

async function until(what, check, seconds) {
 const end = Date.now() + seconds * 1000;
 for (let last; ; await sleep(400)) {
  try { last = await check(); if (last) return last; } catch (error) { last = error; }
  if (Date.now() > end) throw new Error(`${what}: ${seconds}초 안에 되지 않았다 (${last})`);
 }
}
function shot(name) {
 const png = adb('exec-out', 'screencap', '-p');
 writeFileSync(`${out}/${name}.png`, png);
 return png.length;
}
const launch = () => sh(`monkey -p ${pkg} -c android.intent.category.LAUNCHER 1`);
const alive = when => { assert(pid(), `${when} 죽었다`); console.log(when, 'alive'); };
// 같은 이름의 앱을 잇달아 깔 때 서명이 다르면 거절되므로 늘 지우고 깐다.
function install(file) {
 try { adb('uninstall', pkg); } catch { /* 처음이면 없다. */ }
 adb('install', '-g', file);
}
async function leaveAndReturn() {
 sh('input keyevent 3');
 await sleep(3000);
 launch();
 await sleep(4000);
 alive('내려갔다 돌아온 뒤');
}

// 다른 앱에 다녀와도 시스템 막대가 숨어 있어야 한다.
function bars(when) {
 const shown = sh('dumpsys window').split('\n').filter(l => /InsetsSource .*(navigationBars|statusBars|ITYPE_NAVIGATION_BAR|ITYPE_STATUS_BAR).*visible=true/.test(l));
 console.log(when, 'bars', shown);
}


async function native() {
 sh('cmd overlay enable com.android.internal.display.cutout.emulation.tall');
 await sleep(4000);
 install(apk);
 launch();
 await until('첫 화면', () => pid() && shot('n00-title') > 300_000, 120);
 await sleep(4000);
 shot('n00-title');
 const key = async (code, long) => { sh(`input keyevent ${long ? '--longpress ' : ''}${code}`); };
 await key(20); await key(66); await sleep(2500); shot('n01-settings');
 await key(4); await sleep(1500); await key(19); await key(66); await sleep(5000); shot('n02-stand');
 const quick = async (name, code, long) => { const p = new Promise(ok => { import('node:child_process').then(({spawn}) => { const c = spawn('adb', ['shell', `input keyevent ${long ? '--longpress ' : ''}${code}`]); c.on('close', ok); }); }); await sleep(250); shot(name + 'a'); shot(name + 'b'); await p; await sleep(1500); };
 await quick('n03-run', 32, true);
 await quick('n04-slash', 38); await quick('n05-hook', 37); await quick('n06-evade', 39);
 await key(4); await sleep(2500); shot('n07-pause');
 await key(4); await sleep(1000);
 sh('input keyevent 12'); await sleep(2000); // 다섯째 장면: 문지기
 for (let i = 0; i < 14; i++) { await sleep(2500); shot('n08-fall' + String(i).padStart(2, '0')); }
 bars('놀이 중');
 await leaveAndReturn(); shot('n09-return'); bars('돌아온 뒤');
 alive('끝');
}

// 앱 안의 페이지에 개발자 도구로 붙어 게임이 알리는 상태를 읽는다.
let socket, turn = 0;
const waiting = new Map();
async function attach() {
 socket?.close();
 adb('forward', 'tcp:9333', `localabstract:webview_devtools_remote_${pid()}`);
 const pages = await (await fetch('http://127.0.0.1:9333/json/list')).json();
 socket = new WebSocket(pages.find(p => p.type === 'page').webSocketDebuggerUrl);
 await new Promise((ok, no) => { socket.onopen = ok; socket.onerror = () => no(new Error('devtools')); });
 socket.onmessage = e => { const m = JSON.parse(e.data); waiting.get(m.id)?.(m); waiting.delete(m.id); };
}
function ask(expression) {
 const id = ++turn;
 return new Promise((ok, no) => {
  const late = setTimeout(() => no(new Error('페이지가 답하지 않는다')), 15000);
  waiting.set(id, m => {
   clearTimeout(late);
   if (m.result?.exceptionDetails || m.error) no(new Error(JSON.stringify(m)));
   else ok(m.result.result.value);
  });
  socket.send(JSON.stringify({id, method: 'Runtime.evaluate', params: {expression, awaitPromise: true, returnByValue: true}}));
 });
}
const state = () => ask('window.fallCityState');
const menu = (n, seconds = 20) => until(`menu ${n}`, async () => (await state())?.menu === n, seconds);
async function open(what) {
 launch();
 await until(what, async () => {
  if (!pid()) return false;
  if (socket?.readyState !== 1) await attach();
  return ask('!!document.querySelector("#cover.done")&&window.fallCityState?.menu===1');
 }, 240);
 await sleep(1500);
}

const HOOK = `(() => {
 const seen = window.__tex = {max: 0, over: [], log: [], lim: 0};
 for (const C of [window.WebGLRenderingContext, window.WebGL2RenderingContext]) { if (!C) continue;
  const old = C.prototype.texImage2D;
  C.prototype.texImage2D = function (...a) {
   const big = a.length >= 9 ? [a[3], a[4]] : [a[5]?.width, a[5]?.height];
   seen.lim ||= this.getParameter(3379);
   const m = Math.max(...big); if (m > seen.max) seen.max = m;
   if (m > seen.lim) seen.over.push(big.join('x'));
   if (m >= 512) seen.log.push([Math.round(performance.now()), big.join('x')]);
   return old.apply(this, a);
  };
 }
 const raf = window.requestAnimationFrame.bind(window);
 window.requestAnimationFrame = f => raf(t => { f(t); window.__after?.(); });
 window.burst = (n, every, w = 640) => new Promise(done => {
  const out = [], c = document.createElement('canvas'), g = document.querySelector('canvas'); let k = 0;
  c.width = w; c.height = Math.round(w * g.height / g.width); const x = c.getContext('2d');
  window.__after = () => {
   if (k++ % every) return;
   x.drawImage(g, 0, 0, c.width, c.height);
   const s = window.fallCityState, h = window.fallCityHook ?? {};
   out.push([c.toDataURL('image/jpeg', .7).split(',')[1], [s.tick, 'pose', h.pose, 'atk', s.attack, 'dash', s.dash, 'hp', s.hp, 'hang', h.hanging, 'deaths', s.deaths].join(' ')]);
   if (out.length >= n) { window.__after = null; done(out); }
  };
 });
 window.key = (code, down) => document.querySelector('canvas').dispatchEvent(new KeyboardEvent(down ? 'keydown' : 'keyup', {code, key: code, bubbles: true}));
})()`;
function send(method, params = {}) {
 const id = ++turn;
 return new Promise(ok => { waiting.set(id, ok); socket.send(JSON.stringify({id, method, params})); });
}
async function film(name, n, every, act) {
 const wait = ask(`burst(${n},${every})`);
 await act?.();
 const frames = await wait;
 frames.forEach(([jpg, what], i) => { const f = `${name}-${String(i).padStart(2, '0')}`; writeFileSync(`${out}/${f}.jpg`, Buffer.from(jpg, 'base64')); console.log('FRAME', f, what); });
}
const down = c => ask(`key('${c}',true)`), up = c => ask(`key('${c}',false)`);
const press = async (c, ms = 90) => { await down(c); await sleep(ms); await up(c); };
const tex = async when => console.log('TEX', when, JSON.stringify(await ask('({max:__tex.max,lim:__tex.lim,over:__tex.over,log:__tex.log.filter(e=>!["1672x941"].includes(e[1])).slice(-14)})')));

async function web() {
 const dense = process.env.DENSE === '1';
 if (dense) { sh('cmd overlay enable com.android.internal.display.cutout.emulation.tall'); await sleep(5000); }
 adb('reverse', 'tcp:8382', 'tcp:8382');
 install(apk);
 await open('첫 화면');
 await send('Page.enable');
 await send('Page.addScriptToEvaluateOnNewDocument', {source: HOOK});
 await send('Page.reload');
 await sleep(3000);
 await until('다시 연 첫 화면', () => ask('!!window.__tex&&!!document.querySelector("#cover.done")&&window.fallCityState?.menu===1'), 240);
 await sleep(2000);
 console.log('VIEW', JSON.stringify(await ask('({w:innerWidth,h:innerHeight,dpr:devicePixelRatio,cw:document.querySelector("canvas").width,ch:document.querySelector("canvas").height,around:fallCityAround,agent:navigator.userAgent.match(/Chrome.[0-9.]+/)[0]})')));
 await tex('첫 화면');
 shot('a0-title');
 const names = () => ask('Object.keys(window.fallCityRows)');
 const view = await ask('({h:innerHeight,dpr:devicePixelRatio})');
 const unit = view.h / 390 * view.dpr;
 const at = (px, py) => `${Math.round(px < 320 ? px * unit : W + (px - 844) * unit)} ${Math.round(py * unit)}`;
 const pick = async name => {
  await sleep(1200);
  const row = await until(name, () => ask(`window.fallCityRows[${JSON.stringify(name)}]`), 15);
  sh(`input tap ${Math.round((row.x + row.w * .3) * W)} ${Math.round((row.y + row.h / 2) * H)}`);
 };
 const tour = async tag => {
  // 첫 화면에서 열리는 것
  for (const [name, page] of [['설정', 4], ['연습실', 5]]) { await pick(name); await menu(page, 40); await sleep(1500); shot(`${tag}1-${page}`); await press('Escape'); await menu(1, 40); }
  await pick('탐험 시작'); await menu(0, 40); await sleep(1500); shot(`${tag}2-play`);
  sh(`input tap ${at(792, 43)}`); await menu(2, 40); await sleep(1500); shot(`${tag}3-pause`);
  for (const [name, page] of [['지도', 3], ['무기와 기술', 8], ['조작 안내', 9], ['설정', 4]]) { await pick(name); await menu(page, 40); await sleep(1500); shot(`${tag}4-${page}`); await press('Escape'); await menu(2, 40); }
  await tex(tag + ' 메뉴 모두');
 };
 await tour('b');
 if (dense) {
  // 열쇠말이 키보드, 패드로 바뀐 글자까지
  await press('Escape'); await menu(0, 40); await press('KeyD', 500); await press('Escape'); await menu(2, 40);
  for (let i = 0; i < 3; i++) { await press('ArrowDown'); await sleep(400); }
  await press('Enter'); await sleep(2000); shot('c1-keys');
  sh('input gamepad keyevent KEYCODE_BUTTON_START'); await sleep(1500);
  await tex('키보드 뒤');
  for (const n of ['Digit1', 'Digit2', 'Digit3', 'Digit4', 'Digit5', 'Digit6', 'Digit7', 'Digit8', 'Digit9', 'Digit0']) { await press(n); await sleep(2500); }
  await tex('장면 열 뒤'); shot('c2-scenes');
  await press('Escape'); await sleep(2500); shot('c3-pause');
  await pick('무기와 기술').catch(() => {}); await sleep(2500); shot('c4-armory');
  await tex('끝');
  return;
 }
 await press('Escape'); await menu(0, 40);
 await film('d1-stand', 2, 20);
 await down('KeyD'); await sleep(200); await film('d2-run', 6, 3); await up('KeyD'); await sleep(1200);
 await press('Digit1'); await sleep(1500);
 await film('d3-slash', 14, 3, async () => { for (let i = 0; i < 3; i++) { await press('KeyJ'); await sleep(260); } });
 await sleep(1200);
 await down('ArrowUp'); await film('d4-upcut', 6, 3, () => press('KeyJ')); await up('ArrowUp'); await sleep(1000);
 await press('Digit8'); await sleep(2000);
 await down('ArrowUp'); await film('d5-hook', 12, 4, () => press('KeyI')); await up('ArrowUp');
 await film('d6-off', 6, 4, () => press('Space')); await sleep(1500);
 await film('d7-evade', 7, 3, () => press('KeyK')); await sleep(1200);
 await tex('동작 뒤');
 // 문지기 앞에 서서 쓰러진다.
 for (const scene of ['Digit5', 'Digit6']) {
  await press(scene); await sleep(1200);
  await down('KeyD'); await sleep(1100); await up('KeyD');
  const fell = await until('쓰러짐', async () => (await state()).hp === 0, 100).catch(e => (console.log(String(e)), false));
  if (fell) { await film('d8-fall-' + scene, 12, 4); break; }
 }
 await tex('끝');
 console.log('hero tour OK');
}

sh('settings put secure immersive_mode_confirmations confirmed');
adb('root');
adb('wait-for-device');
adb('logcat', '-c');
try {
 await {native, web}[kind]();
 console.log('smoke OK', readdirSync(out).join(' '));
} catch (error) {
 try { shot('stopped'); } catch { /* 에뮬레이터가 이미 꺼졌다. */ }
 throw error;
} finally {
 socket?.close();
 const log = adb('logcat', '-d').toString();
 writeFileSync(`${out}/logcat.txt`, log);
 console.log(log.split('\n').filter(l => /panicked|RustStdout|UnsatisfiedLink|Fatal signal|AndroidRuntime|FallCityWeb|SAPP/.test(l)).slice(-60).join('\n'));
}
process.exit(process.exitCode ?? 0);

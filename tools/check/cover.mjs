// 앞의 웹뷰 앱 위에 다음 판을 지우지 않고 깔아, 앱에 쌓인 저장이 남는지 본다. 둘 다 올라간 그대로이고 개발판 웹을 연다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync, writeFileSync} from 'node:fs';
const sleep = ms => new Promise(d => setTimeout(d, ms));
const adb = (...a) => execFileSync('adb', a, {maxBuffer: 1 << 28});
const sh = l => { try { return adb('shell', l).toString().trim(); } catch (e) { return `!${e.stdout}`; } };
const pkg = 'io.github.aimenjoe.dev.fallcityweb';
mkdirSync('shots', {recursive: true});
sh('settings put secure immersive_mode_confirmations confirmed');
const shot = n => writeFileSync(`shots/${n}.png`, adb('exec-out', 'screencap', '-p'));
let socket, turn = 0; const waiting = new Map();
async function attach() {
 socket?.close(); adb('forward', 'tcp:9333', `localabstract:webview_devtools_remote_${sh(`pidof ${pkg}`)}`);
 const pages = await (await fetch('http://127.0.0.1:9333/json/list')).json();
 socket = new WebSocket(pages.find(p => p.type === 'page').webSocketDebuggerUrl);
 await new Promise((ok, no) => { socket.onopen = ok; socket.onerror = () => no(new Error('devtools')); });
 socket.onmessage = e => { const m = JSON.parse(e.data); waiting.get(m.id)?.(m); waiting.delete(m.id); };
}
const ask = expression => new Promise((ok, no) => {
 const id = ++turn, late = setTimeout(() => no(new Error('late')), 15000);
 waiting.set(id, m => { clearTimeout(late); m.error || m.result.exceptionDetails ? no(new Error(JSON.stringify(m))) : ok(m.result.result.value); });
 socket.send(JSON.stringify({id, method: 'Runtime.evaluate', params: {expression, awaitPromise: true, returnByValue: true}}));
});
async function open() {
 sh(`monkey -p ${pkg} -c android.intent.category.LAUNCHER 1`);
 for (let i = 0; i < 200; i++) {
  try {
   if (socket?.readyState !== 1) await attach();
   if (await ask('!!document.querySelector("#cover.done")&&window.fallCityState?.menu===1')) return sleep(1500);
  } catch { /* 아직 뜨지 않았다. */ }
  await sleep(1000);
 }
 throw new Error('열리지 않았다');
}
const close = async () => { sh('input keyevent 3'); await sleep(8000); sh(`am force-stop ${pkg}`); socket.close(); };
const ver = () => sh(`dumpsys package ${pkg} | grep -E "versionName|versionCode"`).replace(/\s+/g, ' ');
const read = () => ask('JSON.stringify([localStorage.getItem("fallcity.dev.save"),localStorage.getItem("fallcity.dev.settings"),Object.keys(fallCityRows)])');
const save = 'v=1\nat=g\nbell=3\nbells=8\nseen=ag\ndeaths=2\n';
adb('install', '-g', 'old.apk'); await open();
await ask(`localStorage.setItem('fallcity.dev.save',${JSON.stringify(save)});localStorage.setItem('fallcity.dev.settings',${JSON.stringify('v=1\nquiet=1\n')});1`);
await close(); await open(); shot('1-old');
const before = await read(); console.log('COVER old', ver(), before); assert(before.includes('이어하기'));
await close();
console.log('COVER install', adb('install', '-r', 'new.apk').toString().trim().replace(/\n/g, ' '), ver());
await open(); shot('2-new');
const after = await read(); console.log('COVER after', after); assert.equal(after, before);
sh('input gamepad keyevent KEYCODE_BUTTON_A'); await sleep(5000); shot('3-play');
const s = await ask('({room:fallCityState.room,menu:fallCityState.menu,deaths:fallCityState.deaths})');
console.log('COVER play', JSON.stringify(s)); assert.equal(s.deaths, 2); assert.equal(s.menu, 0);
console.log('COVER OK'); process.exit(0);

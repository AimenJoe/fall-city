// 켜져 있는 에뮬레이터에 개발판 APK를 깔고 실제로 해 본다. 빌드와 서명 검사를 다 지나도 켜자마자 죽을 수 있다.
//   node tools/android/smoke.mjs native fall-city-dev.apk shots
//   node tools/android/smoke.mjs web 시험용.apk shots [올릴.apk]
// web의 첫 APK는 이 커밋의 웹을 이 컴퓨터의 8382에서 읽는다. 둘째는 올릴 그대로이고 개발판 웹을 연다.
import assert from 'node:assert/strict';
import {execFileSync, spawn} from 'node:child_process';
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
 const before = pid();
 sh('input keyevent 3');
 await sleep(3000);
 launch();
 await sleep(4000);
 alive('내려갔다 돌아온 뒤');
 assert.equal(pid(), before, '아이콘으로 돌아오니 앱이 새로 켜졌다');
}

// 켜 둔 채 기기의 설정이 바뀌어도 앱이 그대로 남아야 한다. 매니페스트의 configChanges에서 빠지면 화면이 다시 만들어진다.
async function settings() {
 const sdk = +sh('getprop ro.build.version.sdk');
 const paint = JSON.stringify({'android.theme.customization.system_palette': 'B52755', 'android.theme.customization.accent_color': 'B52755', 'android.theme.customization.color_source': 'preset'});
 const before = pid(), front = () => sh('dumpsys activity activities').split('\n').some(l => /ResumedActivity/.test(l) && l.includes(pkg));
 for (const [name, on, off] of [
  ['어두운 테마', 'cmd uimode night yes', 'cmd uimode night no'],
  ['글자 크기', 'settings put system font_scale 1.3', 'settings put system font_scale 1.0'],
  ['글자 굵기', 'settings put secure font_weight_adjustment 300', 'settings delete secure font_weight_adjustment'],
  ['화면 배율', 'wm density 280', 'wm density reset'],
  // 배경 화면을 바꾸면 Android 12부터 시스템이 그 색으로 꾸밈을 갈아 끼운다.
  ['배경 화면의 색', `settings put secure theme_customization_overlay_packages '${paint}'`, 'settings delete secure theme_customization_overlay_packages'],
  ...sdk >= 33 ? [['언어', `cmd locale set-app-locales ${pkg} --user 0 --locales ko-KR`, `cmd locale set-app-locales ${pkg} --user 0 --locales en-US`]] : [],
 ]) for (const line of [on, off]) {
  sh(line);
  await sleep(2500);
  assert.equal(pid(), before, `${name} 바뀔 때 꺼졌다`);
  assert(front(), `${name} 바뀔 때 앞에서 사라졌다`);
 }
 console.log('settings OK');
}

// 다른 앱에 다녀와도 시스템 막대가 숨어 있어야 한다.
function bars(when) {
 const shown = sh('dumpsys window').split('\n').filter(l => /InsetsSource .*(navigationBars|statusBars|ITYPE_NAVIGATION_BAR|ITYPE_STATUS_BAR).*visible=true/.test(l));
 console.log(when, 'bars', shown);
}

async function native() {
 install(apk);
 // 설치 화면의 "열기"처럼 켠다. 나중에 아이콘으로 다시 들어와도 겹쳐 켜지지 않아야 한다.
 sh(`am start -n ${pkg}/.MainActivity`);
 // 빈 화면은 PNG로 아주 작다. 첫 화면에는 도시 그림이 있다.
 await until('첫 화면', () => pid() && shot('native-1-title') > 300_000, 90);
 await sleep(3000);
 shot('native-1-title');
 // 첫 화면의 뒤로는 앱을 끄지 않는다.
 sh('input keyevent 4');
 await sleep(1500);
 alive('첫 화면에서');
 bars('첫 화면');
 // 설정의 첫 줄을 바꿔 저장을 남긴다.
 for (const key of [20, 66]) { sh(`input keyevent ${key}`); await sleep(1500); }
 sh('input keyevent 66');
 await sleep(1500);
 shot('native-2-settings');
 const saved = sh(`ls /data/data/${pkg}/files`);
 assert.match(saved, /dev-settings\.txt/, `저장이 없다: ${saved}`);
 sh('input keyevent 4');
 await sleep(1500);
 sh('input keyevent 19');
 await sleep(500);
 sh('input keyevent 66');
 await sleep(6000);
 shot('native-3-play');
 sh(`input swipe ${W * .15} ${H * .8} ${W * .25} ${H * .8} 1500`);
 shot('native-4-moved');
 alive('탐험을 시작한 뒤');
 sh('input keyevent 4');
 await sleep(2000);
 shot('native-5-back');
 alive('뒤로 뒤에');
 // 길게 눌러도 한 번이다: 멈춤에서 놀이로 돌아온 채 남는다.
 sh('input keyevent --longpress 4');
 await sleep(2000);
 shot('native-5-back-long');
 await leaveAndReturn();
 await settings();
 shot('native-6-return');
 bars('돌아온 뒤');
 sh(`am force-stop ${pkg}`);
 launch();
 await until('다시 켠 첫 화면', () => pid() && shot('native-7-again') > 300_000, 90);
 await sleep(3000);
 shot('native-7-again');
 sh('input gamepad keyevent KEYCODE_BUTTON_A');
 await sleep(6000);
 shot('native-8-pad');
 alive('패드로 이어 한 뒤');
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

// 화면에 보이는 앱의 글자.
const words = () => { sh('rm -f /sdcard/words.xml; uiautomator dump /sdcard/words.xml'); return sh('cat /sdcard/words.xml').match(/text="[^"]*"/g)?.join(' ') ?? ''; };
const says = (what, text) => until(what, () => words().includes(text), 40);

// 처음 켤 때 게임을 받지 못하면 까닭을 알리고, 뒤로는 앱을 닫고, 받을 수 있게 되면 스스로 연다.
async function first() {
 install(apk);
 launch();
 await says('망이 없다는 안내', '게임을 받지 못했어요');
 shot('web-0-offline');
 // 누른 뒤의 글은 0.6초만 보여 그림으로만 남긴다.
 sh(`input tap ${W / 2} ${Math.round(H * .575)}; screencap -p /sdcard/again.png`);
 writeFileSync(`${out}/web-0-again.png`, adb('exec-out', 'cat', '/sdcard/again.png'));
 await says('다시 알리기', '게임을 받지 못했어요');
 sh('input keyevent 4');
 await until('뒤로 닫기', () => !sh('dumpsys activity activities').split('\n').some(l => /ResumedActivity/.test(l) && l.includes(pkg)), 10);
 // adb를 기다리는 동안 이 프로세스는 답하지 못하므로 따로 띄운다.
 const broken = spawn(process.execPath, ['-e', "require('http').createServer((q, r) => r.writeHead(500).end('broken')).listen(8383, '127.0.0.1')"]);
 adb('reverse', 'tcp:8382', 'tcp:8383');
 launch();
 await says('서버가 고장 났다는 안내', '개발판이 열리지 않아요');
 shot('web-0-broken');
 broken.kill();
 // 답이 늦는 서버: 빈 화면 대신 받는 중이라고 알린다.
 const late = spawn(process.execPath, ['-e', "require('http').createServer(() => {}).listen(8384, '127.0.0.1')"]);
 adb('reverse', 'tcp:8382', 'tcp:8384');
 sh(`am force-stop ${pkg}`);
 launch();
 await says('받는 중이라는 안내', '게임을 받는 중이에요');
 shot('web-0-slow');
 // 끝내 답이 없으면 단추가 나온다. 이때는 스스로 다시 하지 않으므로, 열리면 단추가 한 일이다.
 await says('다시 해 볼 단추', '다시 해 보기');
 shot('web-0-stuck');
 adb('reverse', 'tcp:8382', 'tcp:8382');
 await sleep(4000);
 assert(words().includes('다시 해 보기'), '누르기 전에 바뀌었다');
 sh(`input tap ${W / 2} ${Math.round(H * .575)}`);
 await open('단추로 연 첫 화면');
 late.kill();
 socket.close();
 sh(`am force-stop ${pkg}`);
 console.log('notice OK');
}

async function web() {
 await first();
 adb('reverse', 'tcp:8382', 'tcp:8382');
 await open('첫 화면');
 const view = await ask('({w:innerWidth,h:innerHeight,dpr:devicePixelRatio,agent:navigator.userAgent})');
 console.log(view, 'texture', await ask('document.createElement("canvas").getContext("webgl").getParameter(3379)'));
 assert(Math.abs(view.w * view.dpr - W) < 3 && Math.abs(view.h * view.dpr - H) < 3, '화면을 다 쓰지 않는다');
 shot('web-1-title');

 // 첫 화면의 뒤로는 앱을 끄지 않는다.
 sh('input keyevent 4');
 await sleep(1500);
 await menu(1);
 bars('첫 화면');

 // 패드: A로 시작하고 방향 패드로 걷는다.
 sh('input gamepad keyevent KEYCODE_BUTTON_A');
 await menu(0);
 await until('첫 땅', async () => (await state()).grounded, 20);
 let x = (await state()).x;
 await until('방향 패드로 걷기', async () => {
  sh('input gamepad keyevent --longpress KEYCODE_DPAD_RIGHT');
  return (await state()).x > x + 5;
 }, 30);
 console.log('pad OK');
 shot('web-2-pad');

 // 뒤로: 멈추고, 한 번 더 누르면 돌아온다. 앱은 닫히지 않는다.
 sh('input keyevent 4');
 await menu(2);
 shot('web-3-back');
 // 길게 눌러도 한 번이다.
 sh('input keyevent --longpress 4');
 await menu(0);
 await sleep(1500);
 assert.equal((await state()).menu, 0, '길게 누른 뒤로가 되풀이됐다');

 // 터치: 왼쪽 스틱을 밀고, 멈춤 단추와 메뉴 줄을 누른다. 자리는 tests/release.py와 같다.
 const unit = view.h / 390 * view.dpr;
 const at = (px, py) => `${Math.round(px < 320 ? px * unit : W + (px - 844) * unit)} ${Math.round(py * unit)}`;
 x = (await state()).x;
 await until('스틱으로 걷기', async () => {
  sh(`input swipe ${at(100, 318)} ${at(160, 318)} 1200`);
  return Math.abs((await state()).x - x) > 20;
 }, 30);
 assert.equal((await state()).touch, 1);
 shot('web-4-touch');
 const pick = async name => {
  await sleep(1000);
  const row = await until(name, () => ask(`window.fallCityRows[${JSON.stringify(name)}]`), 10);
  sh(`input tap ${Math.round((row.x + row.w * .3) * W)} ${Math.round((row.y + row.h / 2) * H)}`);
 };
 const pause = async () => { sh(`input tap ${at(792, 43)}`); await menu(2); };
 // 지도와 설정의 뒤로는 멈춤 메뉴로 돌아온다.
 await pause();
 for (const [name, page] of [['지도', 3], ['설정', 4]]) {
  await pick(name);
  await menu(page);
  await sleep(600);
  sh('input keyevent 4');
  await menu(2);
 }
 console.log('back OK');
 await pick('계속하기');
 await menu(0);
 console.log('touch OK');

 await leaveAndReturn();
 await until('돌아온 화면', state, 20);
 const page = await ask('performance.timeOrigin');
 await settings();
 assert.equal(await ask('performance.timeOrigin'), page, '설정이 바뀔 때 게임을 다시 받았다');
 shot('web-5-return');
 bars('돌아온 뒤');

 // 저장과 오프라인: 설정을 바꾸고 앱을 끈다. 웹 서버를 끊은 뒤 다시 켜도 게임과 설정이 남아야 한다.
 await pause();
 await pick('설정');
 await menu(4);
 await pick('플레이 안내');
 await until('안내 끄기', async () => (await state()).tips === 0, 10);
 // WebView는 localStorage를 몇 초 모았다가 적는다. 홈으로 나가 그만큼 둔 뒤 끈다.
 await until('오프라인 파일', () => ask('caches.match("game.wasm").then(Boolean)'), 60);
 sh('input keyevent 3');
 await sleep(6000);
 sh(`am force-stop ${pkg}`);
 socket.close();
 adb('reverse', '--remove', 'tcp:8382');
 await open('끊긴 채 켠 첫 화면');
 assert.equal((await state()).tips, 0, '저장이 사라졌다');
 shot('web-6-offline');
 console.log('offline and save OK');

 if (!real) return;
 socket.close();
 install(real);
 await open('올릴 앱의 첫 화면');
 console.log('real', await ask('({at:location.href,version:fallCityState.version,dev:fallCityState.dev})'));
 shot('web-7-real');
 alive('개발판 웹을 연 뒤');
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
 console.log(log.split('\n').filter(l => /panicked|RustStdout|UnsatisfiedLink|Fatal signal|E AndroidRuntime|FallCityWeb|SAPP/.test(l)).slice(-60).join('\n'));
}
process.exit(process.exitCode ?? 0);

import {execFileSync} from 'node:child_process';
import {mkdirSync, writeFileSync} from 'node:fs';
const pkg = 'io.github.aimenjoe.dev.fall_city';
const sleep = ms => new Promise(done => setTimeout(done, ms));
const adb = (...a) => execFileSync('adb', a, {maxBuffer: 1 << 28});
const sh = l => { try { return adb('shell', l).toString().trim(); } catch (e) { return 'ERR ' + e.message.slice(0, 80); } };
mkdirSync('shots', {recursive: true});
const launch = () => sh(`monkey -p ${pkg} -c android.intent.category.LAUNCHER 1`);
sh('settings put secure immersive_mode_confirmations confirmed');
adb('root'); adb('wait-for-device');
const size = sh('wm size').match(/(\d+)x(\d+)/).slice(1).map(Number); const W = Math.max(...size), H = Math.min(...size);
let kept = 0;
async function count(tag, n, gap) {
 const row = [];
 for (let i = 0; i < n; i++) {
  const png = adb('exec-out', 'screencap', '-p'); const dark = png.length < W * H * .06;
  row.push(Math.round(png.length / 1000) + (dark ? '!' : ''));
  if (dark && kept < 3) { kept++; writeFileSync(`shots/${tag}-${i}.png`, png); }
  await sleep(gap);
 }
 console.log('BLINK', tag, row.filter(r => r.endsWith('!')).length + '/' + n, row.join(' '));
}
for (const hole of [false, true]) {
 sh(`cmd overlay ${hole ? 'enable' : 'disable'} com.android.internal.display.cutout.emulation.tall`); await sleep(4000);
 for (const file of ['with', 'without']) {
  const tag = `${file}-${hole ? 'hole' : 'plain'}`;
  try { adb('uninstall', pkg); } catch {}
  adb('install', '-g', `dev/${file}.apk`); adb('logcat', '-c');
  launch(); await sleep(20000);
  await count(tag + '-title', 12, 200);
  sh('input keyevent 66'); await sleep(5000);
  await count(tag + '-play', 20, 200);
  if (tag.startsWith('with-')) { const w = sh('dumpsys window'); console.log('SRC', w.split('\n').filter(l => /InsetsSource .*(avigation|tatus)/.test(l)).map(l => l.trim()).filter((l, i, a) => a.indexOf(l) === i).slice(0, 8).join(' | ')); }
  for (let r = 0; r < 3; r++) { sh('input keyevent 3'); await sleep(2500); launch(); await sleep(2500); await count(tag + '-back' + r, 8, 300); }
  console.log('LAYERS', sh('dumpsys SurfaceFlinger | grep -A6 -i "fall_city" | grep -iE "activeBuffer|frame|visible" | head -8'));
  console.log('LOG', adb('logcat', '-d').toString().split('\n').filter(l => /SAPP|eglSwap|EGL_BAD|BufferQueue|dequeue/i.test(l)).slice(-6).join(' || '));
 }
}
console.log('blink done');
process.exit(0);

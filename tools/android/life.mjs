import {execFileSync} from 'node:child_process';
import {mkdirSync, writeFileSync} from 'node:fs';
const sleep = ms => new Promise(d => setTimeout(d, ms));
const adb = (...a) => execFileSync('adb', a, {maxBuffer: 1 << 28});
const sh = l => { try { return adb('shell', l).toString().trim(); } catch (e) { return ''; } };
mkdirSync('shots', {recursive: true});
for (let i = 0; i < 5; i++) try { adb('root'); break; } catch { await sleep(3000); }
adb('wait-for-device'); await sleep(2000);
sh('settings put secure immersive_mode_confirmations confirmed');
const api = +sh('getprop ro.build.version.sdk');
const pkg = 'io.github.aimenjoe.dev.fall_city';
const pid = () => sh(`pidof ${pkg}`);
const list = [
 ['theme', 'cmd uimode night yes', 'cmd uimode night no'],
 ['font', 'settings put system font_scale 1.3', 'settings put system font_scale 1.0'],
 ['bold', 'settings put secure font_weight_adjustment 300', 'settings delete secure font_weight_adjustment'],
 ['density', 'wm density 280', 'wm density reset'],
 ['size', 'wm size 720x1400', 'wm size reset'],
 ['locale', `cmd locale set-app-locales ${pkg} --user 0 --locales ko-KR`, `cmd locale set-app-locales ${pkg} --user 0 --locales en-US`],
 ['car', 'cmd uimode car yes', 'cmd uimode car no'],
 ['overlay', 'cmd overlay enable com.android.internal.display.cutout.emulation.tall', 'cmd overlay disable com.android.internal.display.cutout.emulation.tall'],
 ['multi', `am start -n ${pkg}/.MainActivity --windowingMode 6 --activity-single-top`, 'input keyevent 0'],
];
const start = async () => { sh(`am force-stop ${pkg}`); await sleep(500); sh(`monkey -p ${pkg} -c android.intent.category.LAUNCHER 1`); await sleep(12000); sh('input keyevent 66'); await sleep(4000); };
for (const which of ['old', 'new']) {
 try { adb('uninstall', pkg); } catch {}
 adb('install', '-g', `dev/${which}.apk`); await start();
 for (const [name, on, off] of list) {
  let out = [];
  for (const [k, line] of [['on', on], ['off', off]]) {
   const p = pid(); adb('logcat', '-c'); sh(line); await sleep(4000);
   const q = pid(), log = adb('logcat', '-d').toString();
   const ch = [...log.matchAll(/Config changes=([0-9a-f]+)/g)].map(m => m[1]).join(',');
   const re = /finishDrawing of relaunch|wm_relaunch|Relaunching|surfaceDestroyed/.test(log) ? ' relaunch?' : '';
   out.push(`${k}:${q && q === p ? 'stays' : 'DIED'}[${ch}]${re}`);
   if (which === 'old' && name === 'theme' && k === 'on' || which === 'new' && k === 'on') writeFileSync(`shots/${which}-${name}.png`, adb('exec-out', 'screencap', '-p'));
   if (q !== p) await start();
  }
  console.log('LIFE', api, which, name, out.join(' '));
 }
}
process.exit(0);

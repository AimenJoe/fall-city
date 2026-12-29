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
const paint = JSON.stringify({'android.theme.customization.system_palette': 'B52755', 'android.theme.customization.accent_color': 'B52755', 'android.theme.customization.color_source': 'preset'});
const list = [
 ['paint', `settings put secure theme_customization_overlay_packages '${paint}'`, 'settings delete secure theme_customization_overlay_packages'],
 ['bold', 'settings put secure font_weight_adjustment 300', 'settings put secure font_weight_adjustment 0'],
 ['again', `monkey -p ${pkg} -c android.intent.category.LAUNCHER 1`, 'input keyevent 0'],
];
const start = async () => { sh(`am force-stop ${pkg}`); await sleep(500); sh(`am start -n ${pkg}/.MainActivity`); await sleep(12000); sh('input keyevent 66'); await sleep(4000); };
for (const which of ['old', 'mid', 'new']) {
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

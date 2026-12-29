// 앞의 네이티브 앱 위에 다음 판을 지우지 않고 깔아, 앱이 쓴 저장이 남는지 본다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync, writeFileSync} from 'node:fs';
const sleep = ms => new Promise(d => setTimeout(d, ms));
const adb = (...a) => execFileSync('adb', a, {maxBuffer: 1 << 28});
const sh = l => { try { return adb('shell', l).toString().trim(); } catch (e) { return `!${e.stdout}`; } };
const pkg = 'io.github.aimenjoe.dev.fall_city', dir = `/data/data/${pkg}/files`;
mkdirSync('shots', {recursive: true});
for (let i = 0; i < 5; i++) try { adb('root'); break; } catch { await sleep(3000); }
adb('wait-for-device'); await sleep(2000);
sh('settings put secure immersive_mode_confirmations confirmed');
const shot = n => writeFileSync(`shots/${n}.png`, adb('exec-out', 'screencap', '-p'));
const start = async () => { sh(`monkey -p ${pkg} -c android.intent.category.LAUNCHER 1`); await sleep(20000); assert(/^\d/.test(sh(`pidof ${pkg}`)), '죽었다'); };
const read = () => sh(`cat ${dir}/dev-save.txt ${dir}/dev-settings.txt`);
const ver = () => sh(`dumpsys package ${pkg} | grep -E "versionName|versionCode"`).replace(/\s+/g, ' ');
adb('install', '-g', 'old.apk'); await start(); shot('1-old-title');
// 설정의 첫 줄을 바꾸면 앱이 스스로 설정을 쓴다.
for (const k of [20, 66]) { sh(`input keyevent ${k}`); await sleep(1500); }
sh('input keyevent 66'); await sleep(1500); shot('2-old-settings');
sh(`am force-stop ${pkg}`);
// 하던 탐험을 앱의 주인으로 놓고, 앞의 앱이 한 번 이어 하게 한다.
sh(`cp ${dir}/dev-settings.txt ${dir}/dev-save.txt && printf 'v=1\\nat=g\\nbell=3\\nbells=8\\nseen=ag\\ndeaths=2\\n' > ${dir}/dev-save.txt && chown $(stat -c %u:%g ${dir}/dev-settings.txt) ${dir}/dev-save.txt && restorecon ${dir}/dev-save.txt`);
await start(); shot('3-old-continue'); sh('input keyevent 66'); await sleep(6000); shot('4-old-play');
sh(`am force-stop ${pkg}`);
const before = read(); console.log('COVER old', ver()); console.log('COVER saved', before.replace(/\n/g, ' '));
assert(/bell=3/.test(before) && /quiet|swap|large|hide_tips/.test(before), before);
console.log('COVER install', adb('install', '-r', 'new.apk').toString().trim().replace(/\n/g, ' '));
console.log('COVER new', ver()); assert.equal(read(), before);
await start(); shot('5-new-title'); sh('input keyevent 66'); await sleep(6000); shot('6-new-play');
const after = read(); console.log('COVER after', after.replace(/\n/g, ' '));
assert(/bell=3/.test(after) && /deaths=2/.test(after));
console.log('COVER OK'); process.exit(0);

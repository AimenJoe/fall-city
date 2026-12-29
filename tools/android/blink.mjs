import {execFileSync, spawn} from 'node:child_process';
import {mkdirSync, writeFileSync} from 'node:fs';
const pkg = 'io.github.aimenjoe.dev.fall_city';
const sleep = ms => new Promise(done => setTimeout(done, ms));
const adb = (...a) => execFileSync('adb', a, {maxBuffer: 1 << 28});
const sh = l => { try { return adb('shell', l).toString().trim(); } catch (e) { return 'ERR ' + e.message.slice(0, 80); } };
mkdirSync('shots', {recursive: true});
const launch = () => sh(`monkey -p ${pkg} -c android.intent.category.LAUNCHER 1 | tail -1`);
const front = () => sh('dumpsys activity activities | grep -E "ResumedActivity|topResumedActivity" | head -1').replace(/.*u0 /, '').slice(0, 90);
const pid = () => sh(`pidof ${pkg}`);
const snap = n => { try { writeFileSync(`shots/${n}.png`, adb('exec-out', 'screencap', '-p')); } catch {} };
const config = () => (sh('dumpsys activity activities | grep -m1 -E "mGlobalConfig|GlobalConfiguration|CurrentConfiguration"') + ' ' + sh('am get-config | head -1')).slice(0, 420);
const why = () => adb('logcat', '-d').toString().split('\n').filter(l => /Config changes=|Relaunch|relaunch|SAPP|FATAL|Fatal signal|F DEBUG|Force finishing|has died|onfiguration.*fall_city|am_proc_died|wm_destroy|input.*(added|removed)|Device added/i.test(l)).map(l => l.slice(6, 230));
const mark = async (tag, act, wait = 6000) => {
 adb('logcat', '-c'); const p = pid(); await act(); await sleep(wait); snap(tag);
 console.log('LIFE', tag, 'pid', p, '->', pid(), '| front', front()); for (const l of why().slice(0, 14)) console.log('WHY', tag, l);
};
sh('settings put secure immersive_mode_confirmations confirmed');
adb('root'); adb('wait-for-device');
console.log('CONFIG', config()); console.log('INPUT', sh('dumpsys input | grep -E "^    [0-9-]+: |Sources:" | head -40').replace(/\s+/g, ' '));
adb('install', '-g', 'dev/with.apk');
const play = async () => { sh(`am force-stop ${pkg}`); await sleep(500); launch(); await sleep(14000); sh('input keyevent 66'); await sleep(4000); };
// 1 구멍을 흉내 낸 뒤 처음 켜기
for (let i = 0; i < 3; i++) {
 sh('cmd overlay disable com.android.internal.display.cutout.emulation.tall'); await sleep(3000);
 sh('cmd overlay enable com.android.internal.display.cutout.emulation.tall'); await sleep(4000);
 adb('uninstall', pkg); adb('install', '-g', 'dev/with.apk');
 await mark('hole-first' + i, async () => console.log('MONKEY', launch()), 18000);
}
sh('cmd overlay disable com.android.internal.display.cutout.emulation.tall'); await sleep(4000);
// 2 놀이 중에 기기 설정이 바뀌기
await play(); snap('play'); console.log('PLAY', pid(), front());
await mark('night', () => sh('cmd uimode night yes')); await play();
await mark('font', () => sh('settings put system font_scale 1.3')); await play();
// 3 놀이 중에 패드 잇기: 십자 단추가 축인 것과 키인 것
const pads = {
 hat: {vid: 0x045e, pid: 0x0b13, d: '05010905a10105091901291015002501750195108102050109300931093209351581257f7508950481020939150025073500463b016514750495018142750495018103c0'},
 keys: {vid: 0x18d1, pid: 0x9400, d: '05010905a10105091901291015002501750195108102050109300931093209351581257f750895048102c0'},
};
for (const [n, p] of Object.entries(pads)) {
 const hid = spawn('adb', ['shell', 'hid', '-']); hid.stdout.on('data', d => console.log('HID', n, d.toString().trim().slice(0, 200))); hid.stderr.on('data', d => console.log('HIDERR', n, d.toString().trim().slice(0, 200)));
 await mark('pad-' + n, () => hid.stdin.write(JSON.stringify({id: 1, command: 'register', name: 'Test Pad ' + n, vid: p.vid, pid: p.pid, bus: 'bluetooth', descriptor: [...Buffer.from(p.d, 'hex')]}) + '\n'));
 console.log('DEV', n, sh('dumpsys input | grep -A12 -E "Test Pad" | head -24').replace(/\s+/g, ' ').slice(0, 700)); console.log('CONFIG', n, config());
 await mark('pad-off-' + n, () => hid.stdin.end()); hid.kill(); await play();
}
// 4 화면을 180도 돌리기, 화면 끄고 켜기
await mark('lock', async () => { sh('input keyevent 223'); await sleep(3000); sh('input keyevent 224'); sh('wm dismiss-keyguard'); });
console.log('blink done');
process.exit(0);

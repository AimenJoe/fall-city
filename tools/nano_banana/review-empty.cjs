// Offline review. Reads three real rig poses, emits one standalone HTML outside the game.
const fs = require('node:fs');
const assert = require('node:assert/strict');
const sharp = require('sharp');
const output = process.argv[2];
assert(output && output.endsWith('.html'), 'node review-empty.cjs /tmp/guide.html');
const path = require("node:path").resolve(output);
process.chdir(__dirname);
const inline = bytes => 'data:image/png;base64,' + bytes.toString('base64');

async function review() {
  const body = await sharp('empty_right/body.png').raw().toBuffer();
  const sample = (x, y) => {
    const at = 4 * (300 * y + x);
    assert.equal(body[at+3], 255);
    return [...body.subarray(at, at+3)];
  };
  // Existing CEL tones and matching material samples on the approved side view.
  // No material IDs survive palette packing. Use exact colour matches only.
  const swatch = new Map();
  function map(keys, x, y) {
    for (const key of keys.split(' ')) swatch.set(parseInt(key,16), sample(x,y));
  }
  map('e8d5b2 e5cbac f5e7c9', 143,37);
  map('344265 313d61', 108,256);
  map('451c2e', 138,1012);
  map('744432', 148,975);
  map('6a392e 543431', 118,958);
  const cases = [];
  for (const [file, n, label] of [['empty',0,'대기'],['gait',32,'걸음'],['gait',48,'달리기']]) {
    const raw = {width:192, height:192, channels:4};
    const pixels = await sharp('../../assets/hook/'+file+'.png')
      .extract({left:n%16*192, top:Math.floor(n/16)*192, width:192, height:192})
      .ensureAlpha().raw().toBuffer();
    const study = Buffer.from(pixels);
    let changed = 0;
    for (let i=0; i<pixels.length; i+=4) {
      const colour = swatch.get(pixels.readUIntBE(i,3));
      if (!colour || pixels[i+3]<192) continue;
      study.set(colour,i);
      changed++;
    }
    assert(changed>0);
    for (let i=3;i<pixels.length;i+=4) assert.equal(study[i],pixels[i]);
    const pair = await Promise.all([pixels,study].map(async image =>
      inline(await sharp(image,{raw}).png().toBuffer())));
    cases.push({label,pair});
    console.log(file,n,changed,'recoloured, alpha unchanged');
  }
  const images = [inline(fs.readFileSync('empty_right/idle-study.png')),...cases.flatMap(c=>c.pair)];
  const rows = ['정측면 원본 축소','대기','걸음','달리기'];
  const html = `<!doctype html><html lang="ko"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>길잡이 · 빈손 재질 비교</title>
<style>
body{margin:16px auto;max-width:620px;padding:0 12px;color:#e8edf4;background:#112032;font:15px/1.6 system-ui}
h1{font-size:22px}p{color:#c1cede}button{min-height:44px;margin:2px;border:1px solid #7e99ae;border-radius:8px;padding:0 10px;background:#273f50;color:white}
button[aria-pressed=true]{background:#ffd995;color:#182332}canvas{width:100%;display:block;margin:12px auto} 
</style>
<h1>길잡이 · 빈손 재질 비교</h1>
<p>첫 줄은 사용자가 제공한 옆모습입니다. 아래 세 줄은 기존 자세에서 헬멧·천·가죽의 일부 색만 바꿔 본 정지 비교입니다. 게임에는 적용하지 않았습니다.</p>
<div id="sizes"></div>
<button id="mirror">좌우 반전</button><button id="light">밝은 바탕</button>
<canvas aria-label="왼쪽 기존, 오른쪽 색상 시험. 동일한 발 기준선에 대기와 걸음, 달리기 자세를 표시합니다."></canvas>
<p>발끝과 어깨의 외곽선은 양쪽이 같습니다. 정측면에서 겹치는 장갑과 뒷발은 다른 각도의 원화가 필요합니다. 화면 폭이 좁을 때에는 확대보다 두 표시 크기를 먼저 보세요.</p>
<script>
const canvas=document.querySelector('canvas'),c=canvas.getContext('2d');
const panels=${JSON.stringify(rows)}, images=${JSON.stringify(images)}.map(src=>{const i=new Image();i.src=src;return i});
let k=568/960,flip=false,bright=false;
function render(){
 const w=canvas.clientWidth,d=devicePixelRatio||1,h=72*k+32;
 canvas.style.height=(4*h+54)+'px';canvas.width=w*d;canvas.height=(4*h+54)*d;c.scale(d,d);
 c.fillStyle=bright?'#e7d6ae':'#23374b';c.fillRect(0,0,w,4*h+54);
 c.textAlign='center';c.font='bold 13px system-ui';
 const text=(t,x,y)=>{c.fillStyle=bright?'#222737':'#fff';c.fillText(t,x,y)};
 text('기존',w*.39,26);text('색상 시험',w*.78,26);
 for(let i=0;i<4;i++){
   const y=32+h*(i+1)-10;
   c.fillStyle=bright?'#a79977':'#80939f';c.fillRect(0,y,w,1);
   text(i?panels[i]:'원본',32,y-13);
   for(const j of (i?[0,1]:[.5])){
    c.save();c.translate(w*(.39+.39*j),y);c.scale(flip?-k:k,k);
    c.drawImage(images[i?2*i-1+j:0],-96,-151);c.restore();
   }
 }
}
for(const [name,scale] of [['568 × 320',568/960],['844 × 390',390/540],['확대',2]]){
 const b=document.createElement('button');b.textContent=name;sizes.append(b);
 b.setAttribute('aria-pressed',scale===k);
 b.onclick=()=>{k=scale;for(const a of sizes.children)a.setAttribute('aria-pressed',a===b);render()};
}
mirror.onclick=()=>{flip=!flip;render()};light.onclick=()=>{bright=!bright;light.textContent=bright?'어두운 바탕':'밝은 바탕';render()};
Promise.all(images.map(i=>i.decode())).then(()=>{render();window.onresize=render});
</script></html>`;
  return html;
}
review().then(html=>fs.writeFileSync(path,html,{flag:'wx'})).catch(e=>{console.error(e);process.exitCode=1});

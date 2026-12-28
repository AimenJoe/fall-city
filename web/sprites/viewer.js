const names = ["cels", "palm", "followups", "arc", "clamp"],
  ink = "#10182c",
  red = "#f24325",
  cream = "#fff1cc";
const $ = (s) => document.querySelector(s),
  canvas = $("canvas"),
  c = canvas.getContext("2d");
const sheets = {};
for (const n of names) {
  const im = new Image();
  im.src = n + ".png";
  sheets[n] = im;
}
const labels = [
  "대기",
  "달리기",
  "점프",
  "매달리기",
  "베기",
  "잡기",
  "들기",
  "던지기",
  "피격",
  "돌진",
  "3연격",
  "위 베기",
  "아래 베기",
  "공중 회전",
  "운반 달리기",
  "운반 점프",
  "멈춰 서기",
  "돌아서기",
  "줄 끌며 뛰기",
  "매달려 베기",
  "공중 던지기",
  "검 다시 뽑기",
  "맞고 뜨기",
  "쓰러지기",
];
// Snapshot the earliest three-button route with a hit on each first active tick.
clips.push(["combo", 67, 1, false]);
for (const name of ["up", "down", "spin"]) clips.push([name, 17, 1, false]);
clips.push(["carryRun", 32, 1, true], ["carryAir", 16, 1, true]);
// 게임이 `cels.png`의 칸을 직접 고르는 몸짓. 칸마다 머무는 틱을 적는다.
const strips = [
  ["stop", { 183: 3, 184: 5, 185: 3, 186: 4, 0: 12 }],
  ["turn", { 172: 4, 173: 4, 174: 6, 0: 10 }],
  ["tow", Object.fromEntries([...Array(16)].map((_, i) => [101 + i, 1])), true],
  ["hangCut", arcs.map((a) => 147 + a), false, 34],
  ["airThrow", { 175: 9, 176: 1, 177: 1, 178: 1, 179: 1, 180: 1, 181: 1, 182: 2 }, false, 34],
  ["draw", { 59: 1, 60: 1, 61: 2, 62: 5, 63: 2, 64: 2, 68: 3, 69: 3, 0: 8 }],
  ["flung", { 159: 6, 160: 6, 161: 14 }, false, 34],
  [
    "fall",
    { 159: 4, 160: 4, 161: 4, 162: 4, 163: 4, 164: 4, 165: 3, 166: 4, 167: 3, 168: 6, 169: 6, 170: 6, 171: 14 },
  ],
].map(([name, held, again = false, lift = 0]) => {
  const list = Array.isArray(held)
    ? held
    : Object.entries(held)
        .sort(([a], [b]) => (a === "0") - (b === "0"))
        .flatMap(([cell, n]) => Array(n).fill(Number(cell)));
  clips.push([name, list.length, name === "tow" ? 2 : 1, again]);
  return { list, lift };
});
function combo(t) {
  const hit = t < 16 ? 1 : t < 33 ? 2 : 3;
  const local = t - [0, 0, 16, 33][hit];
  const wind = hit === 3 ? 6 : 3;
  const age = local - Math.min(Math.max(0, local - wind), [0, 5, 6, 10][hit]);
  return { hit, age, frame: Math.floor((age * 32) / (hit === 3 ? 24 : 17)) };
}
// 게임의 목도리는 그림이 아니라 매달린 천이다. 여기서는 목에서 뒤로 날리는 모습만 그린다.
function scarf([x, y], t, lift) {
  c.save();
  c.scale(2.4, 2.4);
  c.lineCap = "round";
  for (const [k, len, half] of [
    [1, 38, 2.3],
    [0, 51, 3],
  ]) {
    const at = (u) => {
      const wave = Math.sin(t * 0.17 - u * 5.4 - k * 0.9);
      const down = lift ? 0.75 : 0.32;
      return [x - len * u * (1 - down * 0.35), y + len * u * down + (2 + 5 * u) * u * wave];
    };
    for (const [grow, color] of [
      [1.2, "#0a1224"],
      [0, "#a81b2f"],
      [-1.4, "#e9322e"],
    ]) {
      c.strokeStyle = color;
      for (let i = 0; i < 16; i++) {
        const u = i / 16;
        c.lineWidth = Math.max(0.1, 2 * (half * (1 - 0.52 * u ** 3) + grow));
        c.beginPath();
        c.moveTo(...at(u));
        c.lineTo(...at(u + 1 / 16));
        c.stroke();
      }
    }
  }
  c.restore();
}
let action = 1,
  frame = 0,
  playing = false,
  since = 0;
const active = (id) => $(id).getAttribute("aria-pressed") === "true";
function render(k, f) {
  const bright = active("#light"),
    dir = active("#flip") ? -1 : 1,
    size = Math.min(
      k >= 10 ? 1.48 : k === 4 ? 2 : 2.4,
      Number($("#zoom").value),
    );
  const extra = k;
  const sample = f;
  if (k === 14 || k === 15) k = k === 14 ? 1 : 2;
  const strip = strips[extra - 16];
  const chain = k === 10 ? combo(f) : null;
  if (chain) {
    k = 4;
    f = chain.frame;
  }
  const id = clips.slice(0, k).reduce((a, b) => a + b[1], 0) + f;
  const g = c.createLinearGradient(0, 0, 0, 220);
  g.addColorStop(0, bright ? "#ecd2a7" : "#14253a");
  g.addColorStop(1, bright ? "#ffeed7" : "#40707a");
  c.fillStyle = g;
  c.fillRect(0, 0, 768, 272);
  c.fillStyle = bright ? "#a86e48" : "#eac68e";
  for (let i = 0; i < 44; i++)
    c.fillRect((i * 193) % 768, ((i * 61) % 197) + 5, i % 3 ? 1 : 2, 2);
  c.fillStyle = bright ? "#edd3b5" : "#2f5363";
  for (let i = 0; i < 23; i++) {
    let x = i * 36 - 20,
      y = 140 + ((i * 53) % 76);
    c.fillRect(x, y, 27, 220 - y);
    c.fillRect(x + 6, y - 15, 15, 18);
    c.fillRect(x + 12, y - 24, 2, 10);
  }
  c.fillStyle = bright ? "#d2ae90" : "#233f50";
  for (let x = 0; x < 768; x += 64) {
    c.fillRect(x, 180, 64, 7);
    c.fillRect(x + 26, 187, 12, 34);
  }
  c.fillStyle = "#132433";
  c.fillRect(0, 220, 768, 52);
  c.fillStyle = "#c4aa7d";
  c.fillRect(0, 220, 768, 2);
  const x = canvas.width / 2;
  c.fillStyle = "#f9d59d";
  c.font = "bold 20px sans-serif";
  c.textAlign = "center";
  c.fillText("CEL", x, 253);
  c.fillStyle = "#0c122570";
  c.beginPath();
  c.ellipse(x, 219, size * 22, 5, 0, 0, Math.PI * 2);
  c.fill();
  const y =
    220 -
    (strip
      ? strip.lift
      : k === 13
      ? 34
      : k === 2
        ? Math.round(Math.sin((Math.min(f, 26) * Math.PI) / 26) * size * 21)
        : k === 3
          ? Math.round(size * 13)
          : 0);
  c.save();
  c.translate(x, y);
  c.scale((dir * size) / 2.4, size / 2.4);
  if (k === 3) {
    c.beginPath();
    c.moveTo(7, -197);
    c.lineTo(94, -500);
    for (const [w, color] of [
      [9, ink],
      [5, red],
      [1, cream],
    ]) {
      c.lineWidth = w;
      c.strokeStyle = color;
      c.stroke();
    }
  }
  if (extra >= 11 && extra <= 13) {
    const cell = ticks[extra - 11][sample];
    const scale = 2.4 * 0.76;
    scarf(cutneck[cell], sample, extra === 13);
    c.drawImage(
      sheets.arc,
      (cell % 6) * 288,
      Math.floor(cell / 6) * 224,
      288,
      224,
      -144 * scale,
      (extra === 13 ? -147 : -183) * scale,
      288 * scale,
      224 * scale,
    );
  } else if (k === 4) {
    const hit = chain?.hit ?? 1;
    const age = chain?.age ?? Math.floor((f * 17) / 32);
    const cell = hit === 3 ? 17 + age : age;
    const height = hit === 1 ? 192 : 224;
    const scale = 2.4 * 0.76;
    c.drawImage(
      hit === 1 ? sheets.palm : sheets.followups,
      (cell % 6) * 288,
      Math.floor(cell / 6) * height,
      288,
      height,
      -144 * scale,
      (41 - height) * scale,
      288 * scale,
      height * scale,
    );
  } else {
    const swing =
      k === 3 ? Math.round(2.5 * (1 - Math.cos((f * Math.PI) / 16))) : 0;
    const cell = strip
      ? strip.list[f]
      : cells[extra === 14 ? 256 + f : extra === 15 ? 288 + f : id] + swing;
    scarf(neck[cell], sample, k === 2 || k === 3 || strip?.lift);
    c.scale(2.4, 2.4);
    c.drawImage(
      sheets.cels,
      (cell % 10) * 192,
      Math.floor(cell / 10) * 192,
      192,
      192,
      -96,
      -151,
      192,
      192,
    );
    if (k === 5 || k === 6 || (k === 7 && f < 8) || (!strip && extra >= 14)) {
      const [gx, gy] = grasp[Math.min(7, cell - 38)];
      c.translate(gx, -gy + 2 * Math.sin(f * 0.6));
      c.rotate(0.19 * Math.sin(f * 0.6));
      c.drawImage(
        sheets.clamp,
        (Math.floor(f / 2) % 8) * 160,
        256,
        160,
        128,
        -30,
        -24,
        60,
        48,
      );
    }
  }
  c.restore();
}
function show() {
  render(action, frame);
  $("input").value = frame;
  $("output").textContent = 1 + frame + " / " + clips[action][1];
}
function toggle(on) {
  playing = on;
  since = performance.now();
  $("#play").textContent = playing ? "정지" : "재생";
}
function choose(i) {
  action = i;
  frame = 0;
  $("input").max = clips[i][1] - 1;
  Array.from($("nav").children).forEach((b, j) =>
    b.setAttribute("aria-pressed", j === i),
  );
  toggle(true);
  show();
}
function step(n) {
  toggle(false);
  const count = clips[action][1];
  frame = (n + count) % count;
  show();
}
function loop(time) {
  if (playing) {
    const wait = (1000 * clips[action][2]) / 60 / Number($("#speed").value);
    if (time - since >= wait) {
      const elapsed = Math.floor((time - since) / wait);
      since += elapsed * wait;
      frame = (frame + elapsed) % clips[action][1];
      show();
    }
  }
  requestAnimationFrame(loop);
}
Promise.all(Object.values(sheets).map((im) => im.decode()))
  .then(() => {
    labels.forEach((text, i) => {
      const b = document.createElement("button");
      b.textContent = text;
      b.onclick = () => choose(i);
      $("nav").append(b);
    });
    $("#play").onclick = () => toggle(!playing);
    $("#prev").onclick = () => step(frame - 1);
    $("#next").onclick = () => step(frame + 1);
    $("input").oninput = (e) => step(Number(e.target.value));
    for (const id of ["#light", "#flip"])
      $(id).onclick = () => {
        $(id).setAttribute("aria-pressed", !active(id));
        show();
      };
    $("#zoom").onchange = show;
    choose(location.hash === "#combo" ? 10 : 1);
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) toggle(false);
    requestAnimationFrame(loop);
  })
  .catch(() => {
    $("aside").textContent =
      "그림을 불러오지 못했습니다. 연결을 확인한 뒤 새로고침해 주세요.";
  });

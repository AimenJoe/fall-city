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
  "줄 놓고 날기",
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
  ["flung", { 160: 12, 161: 14 }, false, 34],
  [
    "fall",
    { 159: 4, 160: 4, 161: 4, 162: 4, 163: 4, 164: 4, 165: 3, 166: 4, 167: 3, 168: 6, 169: 6, 170: 6, 171: 14 },
  ],
  ["soar", { 201: 3, 202: 14, 203: 4, 204: 4, 188: 8 }, false, 34],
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
// 게임의 목도리는 그림이 아니라 매달린 천이다. cloth.rs와 같은 굽이와 빛으로 칠한다.
const PAGE = 136,
  FINE = PAGE * 2;
const page = document.createElement("canvas");
page.width = page.height = PAGE;
const ramps = {
  red: [0x661831, 0xa52032, 0xe83431, 0xff6946],
  fold: [0x441628, 0x831629, 0xb51627, 0xef4231],
  hem: [0x5e2c40, 0x9c4a52, 0xd9907c, 0xf0b09a],
};
function tail(k, wave, pitch) {
  const len = 0.154 - 0.02 * k,
    rad = Math.PI / 180,
    { sin, cos } = Math;
  let at = [0, 0.045 * k, 0];
  return [...Array(9)].map((_, i) => {
    const u = Math.min(i, 7) / 7;
    const w = wave - (4.3 - 0.62 * k) * u - 0.83 * k;
    const p = rad * (pitch + 13 * k + 12 * u + 30 * (0.26 + 0.87 * u) * sin(w) + 8 * u * sin(2 * w + 0.64 * k));
    const y = rad * (178 - 11 * k + 6 * u * cos(w)),
      r = rad * 31 * u * sin(w + 0.8);
    const put = ([a, b, c]) => {
      [b, c] = [b * cos(r) - c * sin(r), b * sin(r) + c * cos(r)];
      [a, c] = [a * cos(p) + c * sin(p), c * cos(p) - a * sin(p)];
      return [at[0] + a * cos(y) - b * sin(y), at[1] + a * sin(y) + b * cos(y), at[2] + c];
    };
    const wide = (0.068 - 0.024 * k) * (1 - 0.38 * (i / 8) ** 3);
    const row = [-1, -0.78, 0.8, 1].map((v) => put([i === 8 ? len + 0.053 * v : 0, 0.016 * v * v, wide * v]));
    at = put([len, 0, 0]);
    return row;
  });
}
function weave(t, pitch) {
  const near = new Float32Array(FINE * FINE).fill(9),
    dye = new Uint32Array(FINE * FINE),
    lanes = [-1, -0.78, 0.8, 1];
  const mul = (a, k) => a.map((v) => v * k),
    add = (...v) => [0, 1, 2].map((i) => v.reduce((s, a) => s + a[i], 0)),
    cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]],
    unit = (a) => mul(a, 1 / (Math.hypot(...a) || 1));
  for (const k of [0, 1]) {
    const rows = tail(k, t * 0.12, pitch);
    const row = (i, w) =>
      i < 0 ? add(mul(rows[0][w], 2), mul(rows[1][w], -1)) : i > 8 ? add(mul(rows[8][w], 2), mul(rows[7][w], -1)) : rows[i][w];
    for (let n = 0; n <= 200; n++) {
      const s = n / 25,
        i = Math.min(7, Math.floor(s)),
        q = s - i,
        r = 1 - q;
      const lane = [0, 1, 2, 3].map((w) => {
        const [a, b, c, d] = [-1, 0, 1, 2].map((j) => row(i + j, w));
        return [
          add(mul(a, r ** 3 / 6), mul(b, (3 * q ** 3 - 6 * q * q + 4) / 6), mul(c, (-3 * q ** 3 + 3 * q * q + 3 * q + 1) / 6), mul(d, q ** 3 / 6)),
          add(mul(a, -r * r), mul(b, 3 * q * q - 4 * q), mul(c, 1 + 2 * q - 3 * q * q), mul(d, q * q)),
        ];
      });
      const across = unit(add(lane[3][0], mul(lane[0][0], -1)));
      for (let j = 0; j < 3; j++)
        for (let m = 0; m < 9; m++) {
          const f = (m + 0.5) / 9,
            w = lanes[j] + (lanes[j + 1] - lanes[j]) * f;
          const [p, along] = [0, 1].map((e) => add(mul(lane[j][e], 1 - f), mul(lane[j + 1][e], f)));
          let up = unit(add(mul(across, 0.47 * w), mul(unit(cross(across, along)), -1)));
          if (up[1] > 0) up = mul(up, -1);
          const light = 0.48 * up[0] - 0.38 * up[1] + 0.79 * up[2];
          const ramp = j === 0 ? ramps.fold : j === 2 && s >= 6.2 ? ramps.hem : ramps.red;
          const at = Math.floor(PAGE - p[2] * 84) * FINE + Math.floor(PAGE + p[0] * 84);
          if (p[1] < near[at]) {
            near[at] = p[1];
            dye[at] = ramp[(light >= 0.12) + (light >= 0.46) + (light >= 0.84)];
          }
        }
    }
  }
  const cover = new Float32Array(PAGE * PAGE),
    out = new ImageData(PAGE, PAGE);
  const spot = (x, y) => [0, 1, FINE, FINE + 1].map((d) => dye[y * 2 * FINE + x * 2 + d]);
  for (let y = 0; y < PAGE; y++) for (let x = 0; x < PAGE; x++) cover[y * PAGE + x] = spot(x, y).filter(Boolean).length / 4;
  for (let y = 2; y < PAGE - 2; y++)
    for (let x = 2; x < PAGE - 2; x++) {
      const top = (r) => {
        let best = 0;
        for (let v = y - r; v <= y + r; v++) for (let h = x - r; h <= x + r; h++) best = Math.max(best, cover[v * PAGE + h]);
        return Math.min(1, best * 2);
      };
      const rim = (top(1) * 0.71 + top(2) * 0.29) * 0.86,
        a = cover[y * PAGE + x],
        all = a + rim * (1 - a);
      if (all < 0.01) continue;
      const c = [16, 8, 0].map((s) => spot(x, y).reduce((sum, d) => sum + ((d >> s) & 255), 0) / 4);
      out.data.set([10, 18, 36].map((v, i) => (c[i] + v * rim * (1 - a)) / all).concat(all * 255), (y * PAGE + x) * 4);
    }
  return out;
}
function scarf([x, y], t, lift) {
  page.getContext("2d").putImageData(weave(t, lift ? 30 : 9), 0, 0);
  c.save();
  c.scale(2.4, 2.4);
  c.imageSmoothingEnabled = false;
  c.drawImage(page, x - PAGE / 2, y - PAGE / 2);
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
      (cell % cols[1]) * 288,
      Math.floor(cell / cols[1]) * 224,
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
    const row = cols[hit === 1 ? 2 : 3];
    scarf(comboneck[hit === 1 ? cell : 17 + cell], sample);
    c.drawImage(
      hit === 1 ? sheets.palm : sheets.followups,
      (cell % row) * 288,
      Math.floor(cell / row) * height,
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
      (cell % cols[0]) * 192,
      Math.floor(cell / cols[0]) * 192,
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

// Draw in hook-world units. The ground anchor is (0, 0); positive x faces right.
const clips = [
  ["idle", 8, 9, true],
  ["run", 8, 4, true],
  ["jump", 8, 4, false],
  ["hook", 8, 5, true],
  ["slash", 8, 3, false],
  ["grab", 4, 3, false],
  ["hold", 4, 7, true],
  ["throw", 4, 3, false],
  ["hurt", 4, 4, false],
  ["dash", 8, 2, false],
].map(([key, n, t, loop]) => [key, n * 4, t / 4, loop]);
const names = ["guide", "lamp", "sail", "action"];
const ink = "#10182c",
  navy = "#1b3047",
  blue = "#29516a",
  cream = "#fff1cc",
  tan = "#dba973",
  brass = "#f5a32e",
  gold = "#ffe384",
  rust = "#913e24",
  red = "#f24325",
  soot = "#161929",
  shade = "#35334a",
  light = "#fffad2";
const rad = Math.PI / 180;
function drawHero(c, skin, action, f) {
  const sharp = skin === 3,
    a = skin === 0 || sharp,
    b = skin === 1,
    d = skin === 2;
  c.lineJoin = c.lineCap = "round";
  function group(x, y, r, paint) {
    c.save();
    c.translate(x, y);
    c.rotate(rad * r);
    paint();
    c.restore();
  }
  function paint(p, fill, w, col) {
    if (fill) {
      c.fillStyle = fill;
      c.fill(p);
    }
    if (w) {
      c.strokeStyle = col;
      c.lineWidth = w;
      c.stroke(p);
    }
  }
  function shape(s, color, w = 1.6, line = ink) {
    paint(new Path2D(s), color, w, line);
  }
  function line(s, col, w = 1) {
    shape(s, null, w, col);
  }
  function oval(x, y, rx, ry, color, w = 0, edge = ink) {
    let p = new Path2D();
    p.ellipse(x, y, rx, ry, 0, 0, Math.PI * 2);
    paint(p, color, w, edge);
  }
  function path(pts, col, width) {
    let p = new Path2D();
    p.moveTo(...pts[0]);
    for (let v of pts.slice(1)) p.lineTo(...v);
    paint(p, null, width, col);
  }
  const move = action;
  if (move === "carryRun" || move === "carryAir") action = "hold";
  const hook = action === "hook",
    air = action === "jump",
    hit = action === "slash",
    dash = action === "dash",
    hurt = action === "hurt",
    hold = action === "hold",
    grab = action === "grab",
    toss = action === "throw";
  const pose = sample(action, f % (action === "hold" ? 16 : 32));
  if (move === "carryRun") {
    pose.feet = sample("run", f).feet;
    pose.lean += 7;
    pose.spread = 0.75;
  } else if (move === "carryAir") {
    pose.feet = sample("jump", 7 + f).feet;
    pose.spread = 0.7;
  }
  // Articulate the taller guide around the existing foot and grip targets.
  if (sharp) {
    const loaded = grab || hold || toss;
    pose.hip -= loaded ? 4 : hook ? 7 : hit ? 5 : 8;
    pose.lean += action === "run" ? 8 : hit ? pose.lean * 0.22 : 0;
    pose.tilt -= action === "run" ? 6 : 0;
    if (!loaded) {
      pose.arm[0] *= 1.23;
      pose.arm[1] -= 7;
      if (!hook) pose.front[1] -= 7;
      if (action === "idle") {
        pose.feet = [
          [-12, 0, 0],
          [11, 0, 0],
        ];
        pose.front[0] += 4;
        pose.lean += 6;
      }
      if (hit) {
        pose.feet = [
          [-21, 0, 0],
          [19, 0, 0],
        ];
        pose.arm[0] *= 0.82;
      }
      if (air || hook) {
        for (const foot of pose.feet) foot[0] *= 1.32;
      }
    }
  }
  const { hip, lean, tilt, spread, feet, arm, front, angle, crab, s, q, wave } =
    pose;
  function boot([x, y, r], near) {
    const knee = [
      x * 0.55 + Math.min(11, Math.max(3, 21 - (y - hip) * 0.85)),
      (y + hip) * 0.5 - 1,
    ];
    if (sharp) {
      const [kx, ky] = knee;
      const top = near ? -4 : 3;
      path([[top, hip], knee, [x, y - 5]], ink, 10);
      shape(
        `M${top - 6} ${hip - 2}L${top + 5} ${hip - 3}L${kx + 6} ${ky - 2}L${kx + 3} ${ky + 3}L${kx - 5} ${ky + 2}Z`,
        near ? "#484666" : navy,
        1.4,
      );
      path(
        [
          [kx, ky],
          [x, y - 5],
        ],
        near ? "#59353b" : soot,
        6,
      );
      path(
        [
          [kx - 3, ky + 2],
          [kx + 3, ky],
        ],
        tan,
        2,
      );
      line(
        `M${top + 2} ${hip}L${kx + 4} ${ky - 2}l-5 -2`,
        near ? "#aba4bb" : blue,
        1.3,
      );
      group(x, y, r, () => {
        shape(
          "M-5 -10L3 -11L4 -5L10 -3L11 -0.8H-5Z",
          near ? "#583735" : soot,
          1.6,
        );
        line("M-4 -8L3 -9M4 -4L8 -3", near ? gold : tan, 1.4);
        line("M-4 -2L5 -2", ink, 2);
      });
      return;
    }
    let u = near ? shade : navy;
    path([[near ? -3 : 3, hip], knee, [x, y - 5]], ink, 10);
    path([[near ? -3 : 3, hip], knee], u, 9);
    path([knee, [x, y - 5]], b ? tan : u, 6);
    group(x, y, r, () => {
      shape("M-4 -8L3 -8L4 -4Q10 -4 9 -1L-4 -1Z", near ? "#3c2930" : soot, 1.8);
      line("M-2 -2L7 -2", "#976044", 0.9);
      if (near) oval(0, -6, 1.3, 1.3, brass);
    });
  }
  const torso = sharp ? 18 : 14,
    hx = torso * Math.sin(lean * rad),
    hy = hip - torso * Math.cos(lean * rad);
  function blade([x, y]) {
    group(x, y, angle, () => {
      if (sharp) {
        shape("M0 -2L8 -3L23 -1L24 0L9 3L0 2Z", brass, 1.6);
        shape("M6 -2L24 0L6 0Z", light, 0);
        line("M4 -5L3 4", ink, 3);
        line("M4 -5L3 4", gold, 1.4);
        return;
      }
      shape("M1 -1.6L13 -2L23 0L13 2L1 1.6Z", brass);
      line("M5 -1H14L20 0", light, 1.4);
      oval(4, 0, 3.4, 3.4, gold, 1.3);
      oval(4, 0, 1.6, 1.6, rust);
    });
  }
  function armTo(hand, near) {
    let x = hx + (near ? -6 : 4),
      y = hy + 3;
    let el = [
      (hand[0] + x) / 2 +
        (-3 +
          (near ? -2 : 7) * Math.min(1, Math.max(0, (hy + 6 - hand[1]) / 12))),
      (hand[1] + y) / 2 + 3,
    ];
    let pts = [[x, y], el, hand];
    path(pts, ink, 9);
    path(pts, d ? cream : b ? tan : near ? blue : navy, 6);
    const cuff = [(el[0] + hand[0] * 2) / 3, (el[1] + hand[1] * 2) / 3];
    path([el, cuff], d ? tan : cream, 6);
    if (sharp) {
      group(...hand, Math.atan2(hand[1] - el[1], hand[0] - el[0]) / rad, () => {
        shape("M-11 -5L-3 -4L2 0L-4 4L-12 5Z", navy);
        line("M-10 -5L-11 4M-9 -4L-4 -3", gold, 2);
        shape("M-5 -4L1 -5L5 -2L4 3L-2 5L-5 1Z", "#5c3c42");
        line("M-3 -3L1 -4L3 -2", tan, 1.4);
      });
      return;
    }
    oval(...hand, 4, 4, soot, 1.3);
    oval(hand[0] + 0.4, hand[1] - 1, 2.8, 1.7, "#51404a");
  }
  function scarf() {
    const back = 31 + 9 * spread,
      rise = 8 * spread;
    group(hx, hy, 0, () => {
      for (let k of [1, 0]) {
        let y = 6 + k * 9 + wave * 4 + q * k * 2 - rise * (1 + 0.7 * k),
          x = -back - 4 * k;
        if (sharp) {
          x = Math.max(-47 - hx, x - 8);
          y -= 7 + 5 * spread;
        }
        if (air) y += s * 10;
        const m = y * 0.42 - 3 + s * 3;
        shape(
          `M-2 0Q-14 ${m - 8} -22 ${m - 3} T${x} ${y} L${x + 7} ${y + 1}L${x + 3} ${y + 5} Q-21 ${m + 3} -15 ${m + 4} L-2 4Z`,
          k ? "#bc2820" : red,
          1.4,
        );
        if (sharp && !k)
          line(
            `M-4 -1Q-19 ${m - 10} -25 ${m - 4}L${x + 5} ${y}`,
            "#ff9860",
            1.6,
          );
        if (k) shape(`M${x + 1} ${y}l7 -1l2 2l-6 3l3 -3Z`, cream, 0);
      }
    });
  }
  function helm() {
    if (sharp) c.scale(0.58, 0.56);
    if (a) {
      shape("M-14 2Q-16 -14 -1 -15Q10 -15 13 -3L8 9L-10 11Z", cream, 2);
      shape("M-13 -2L-4 -7L8 3L-7 10L-12 6Z", tan, 0);
      line("M-10 -7L-6 -6M-7 -11L-4 -9M-3 -14L0 -12", red, 1.7);
      shape("M-4 -4L13 -4Q18 11 4 11L-4 8Z", soot, 1.8);
      shape("M-4 -2L2 -8L18 -3L18 -2Z", brass, 1.4);
      line("M2 -7L13 -4", gold, 1.3);
      oval(-8, 2, 5, 5, rust, 1.4);
      oval(-8, 1, 4, 4, brass);
      oval(-8, 1, 2.5, 2.5, "#b36024");
      // A riveted rescue helmet with a hooded work light and a winch at the hip.
      line("M-13 -8 Q-12 -16 -2 -17 L4 -16", ink, 2.5);
      line("M-13 -8 Q-12 -16 -2 -17 L4 -16", brass, 1);
      oval(10, -8, 5, 4.4, ink, 1);
      oval(11, -8, 3.5, 3, brass);
      oval(12, -8, 2.2, 2, light);
      line("M-11 4 L-9 9 L-3 11", soot, 2.4);
      shape("M3 0L13 1L12 4L4 3Z", light, 0);
    } else if (b) {
      if (!crab) {
        line("M-6 -10Q-5 -21 0 -21Q6 -21 6 -10", ink, 4);
        line("M-6 -10Q-5 -21 0 -21Q6 -21 6 -10", brass, 2);
      }
      shape("M-11 -8L11 -8L8 10H-8Z", "#733922", 2);
      shape("M-3 -7L9 -7L6 8L-2 8Z", "#c35215", 0);
      shape("M1 -6H7L5 7H2Z", light, 0);
      line("M-4 -6L-3 8M-8 9L8 9", brass, 1.6);
      shape("M-15 -7L-4 -14H4L17 -7Z", brass, 1.7);
      line("M-9 -9L-1 -12L9 -10", gold, 1.5);
    } else {
      oval(1, 3, 12, 9, ink);
      shape("M-20 -8L-8 -6L-3 -15L6 -7L19 -13L11 -2L-10 4Z", cream, 1.9);
      shape("M-17 -7L-10 2L6 -6L-5 -4Z", tan, 0);
      line("M-8 -6L-3 -5L6 -7", rust, 0.9);
      line("M-15 -4L-11 -5M-12 -1L-8 -2", red, 1.6);
      oval(8, 3, 2.3, 3.3, light);
    }
  }
  if (sharp) {
    group(0, hip, 0, () => {
      const tip = -22 - 13 * spread;
      const lift = 12 - 13 * spread + wave * 3;
      shape(
        `M-5 -11L${tip} ${lift}L${tip + 11} ${lift + 1}l-3 5L7 1Z`,
        navy,
        2,
      );
      shape(`M-4 -7L${tip + 4} ${lift - 1}L-6 2Z`, cream, 0);
      line(`M-6 -4L${tip + 7} ${lift + 3}`, red, 1.5);
    });
  }
  boot(feet[0], false);
  boot(feet[1], true);
  if (a) scarf();
  if (d)
    group(hx - 12, hy + 5, lean, () => {
      oval(0, 0, 9, 11, brass, 1.8);
      oval(-1, 0, 6.5, 10, red, 1.2);
      line("M-2 -8Q-7 0 -2 8M2 -8Q-2 0 2 8", rust, 1.1);
      line("M-5 5Q-16 19 1 9", ink, 3);
      line("M-5 5Q-16 19 1 9", red, 1.6);
    });
  if (hit) armTo(front, false);
  else armTo(arm, true);

  group(0, hip, lean, () => {
    shape("M-7 -16L6 -17L12 2L-12 3Z", b ? navy : blue, 2);
    shape("M-6 -14L-1 -11L-3 1L-10 2Z", navy, 0);
    if (b) {
      let x = -20 - spread * 12,
        y = 2 - spread * 6 + wave * 3;
      shape(
        `M2 -17Q-10 -14 ${x} ${y - 5}L${x + 5} ${y}L-2 7L11 1L6 -15Z`,
        navy,
        1.7,
      );
      line(
        `M${x + 3} ${y - 4}L-2 3L9 -2M${x + 7} ${y - 6}L-2 -1L8 -6`,
        cream,
        1.8,
      );
    } else if (a) {
      line("M-10 2L9 1M2 -12L4 1", tan, 1.5);
      line("M-6 -2L8 -3", soot, 4);
      oval(-6, -2, 5.2, 5.2, brass, 1.5);
      oval(-6, -2, 3.2, 3.2, soot);
      line("M-8 -3L-4 -1", cream, 1.3);
    } else {
      shape("M-7 -12L6 -12L11 3L-10 5Z", navy, 1);
      line("M-6 3L9 1", cream, 1);
      shape("M2 -3L8 -5L10 1L4 2Z", red, 0);
    }
    oval(4, -8, 1.6, 1.6, brass, 0.7);
    oval(4, -3, 1.5, 1.5, brass, 0.7);
    if (sharp) {
      shape("M-9 -16L-5 -22L7 -21L11 -13L6 -4L-6 -5Z", navy);
      shape("M-8 -16L-6 -20L4 -20L-1 -13Z", cream, 0);
      line("M7 -18L-6 -3", ink, 5);
      line("M7 -18L-6 -3", tan, 2.5);
      oval(2, -12, 2.5, 2.5, brass, 1);
      shape("M-2 0L8 -3L14 6L8 4L9 8Z", cream, 1.2);
    }
    group(1, sharp ? -27 : b ? -22 : -25, tilt, helm);
    if (sharp) {
      shape("M-10 -22L-2 -19L9 -21L8 -16L1 -13L-10 -16Z", red, 1.5);
      line("M-8 -20L1 -17L7 -19", "#ff9d54", 1.5);
    } else if (!b)
      shape("M-10 -17Q-3 -13 9 -17L10 -11L3 -8L-9 -12Z", a ? red : cream, 1.6);
    if (a) {
      oval(3, -12, 1.5, 1.5, brass, 0.8);
      oval(7, -13, 1.5, 1.5, brass, 0.8);
    }
  });
  if (hit) armTo(arm, true);
  else armTo(front, false);
  if (hit) blade(arm);
  else if (!hook && !hold && !grab && !toss) blade(front);
  if (crab)
    group(...crab, toss ? 10 : hold ? 10 * s : 0, () => {
      if (sharp) {
        c.scale(0.67, 0.62);
        clampBeast(c, (f * Math.PI) / 4, 0.45 + 0.35 * s, true);
        return;
      }
      for (let dx of [-13, -7, 8, 14])
        path(
          [
            [dx, 1],
            [dx * 1.22 + (hold ? 3 * q : 0), 5],
            [
              dx * 1.32 + (hold ? 4 * s : 0),
              9 + (hold ? 5 * Math.sin((f * Math.PI) / 4 + dx) : 0),
            ],
          ],
          ink,
          2.5,
        );
      if (hold)
        for (const side of [-1, 1]) {
          const lift = side * s * 4;
          path(
            [
              [side * 9, 0],
              [side * 19, 2 + lift],
              [side * 22, -4 + lift],
            ],
            ink,
            4,
          );
          oval(side * 22, -4 + lift, 4, 3, brass, 1.2);
        }
      oval(0, 0, 13, 7, soot, 1.6);
      for (let dx = -4; dx <= 6; dx += 3) oval(dx, -5, 2.6, 4, brass, 1);
      shape("M-18 -7L11 -4L11 2L-18 -3ZM-18 6L10 -1L12 4L-18 10Z", cream, 1.6);
      oval(10, 0, 5, 5, brass, 1.6);
      oval(10, 0, 2, 2, rust);
      oval(-5, 1, 4, 4, red, 1.5);
      oval(-5, 1, 2, 2, gold);
    });
  return { hand: hit ? arm : front, carry: crab };
}

function keyPose(action, f) {
  const t = (f * Math.PI) / (action === "hold" ? 2 : 4),
    s = Math.sin(t),
    q = Math.cos(t),
    wave = Math.sin(t - 1);
  const run = action === "run",
    hook = action === "hook",
    air = action === "jump",
    hit = action === "slash",
    dash = action === "dash",
    hurt = action === "hurt",
    hold = action === "hold",
    grab = action === "grab",
    toss = action === "throw";
  let hip = -21 + s * 1.25,
    lean = 3,
    tilt = 0,
    spread = 0,
    feet = [
      [-7, 0, 0],
      [8, 0, 0],
    ],
    arm = [-12, -22 + s * 1.6],
    front = [14, -24 + s * 1.3],
    angle = 28 + q * 5,
    crab = null;
  if (run) {
    hip = -20 + 2.6 * Math.sin(2 * t);
    lean = 17 + 3 * Math.cos(2 * t - 0.45);
    tilt = -10 - 3 * Math.cos(2 * t - 0.9);
    spread = 1;
    const cycle = [
      [16, 0, 0],
      [5, 0, 0],
      [-6, 0, 0],
      [-17, -2, 14],
      [-19, -10, 58],
      [-12, -14, 55],
      [4, -13, 24],
      [14, -7, -15],
    ];
    feet = [cycle[f], cycle[(f + 4) % 8]];
    arm = [-2 - 13 * q, -25 - 5 * q * q];
    front = [14 + 8 * q, -25 - 5 * q];
    angle = -6 + q * 7;
  }
  if (air) {
    hip = [-14, -22, -22, -19, -19, -20, -22, -13][f];
    lean = [21, 12, 3, -5, 0, 7, 10, 27][f];
    tilt = [-8, -19, -20, -9, 8, 11, 10, -9][f];
    spread = 0.6;
    if (f > 0 && f < 7) {
      feet = [
        [-12, -9 - 6 * s, 35],
        [10, -9 - 5 * s, 15],
      ];
      arm = [-19, -27 + 9 * s];
      front = [23, -31 - 7 * s];
      angle = -60 + 10 * f;
    }
  }
  if (hook) {
    hip = -17 + 2.3 * s;
    lean = 1 + 9 * wave;
    tilt = -19 - 6 * q;
    spread = 1;
    feet = [
      [-14 - 8 * q, -11 + 6 * wave, 48 + 20 * s],
      [-2 + 9 * wave, -7 - 5 * s, 20 - 19 * q],
    ];
    arm = [-18 + 4 * q, -25 + 7 * wave];
    front = [25, -47];
  }
  if (hit) {
    lean = [-11, -18, -2, 21, 31, 30, 20, 7][f];
    hip = [-18, -17, -19, -18, -16, -17, -18, -20][f];
    spread = 0.8;
    tilt = -lean * 0.64;
    arm = [
      [-15, -24],
      [-22, -35],
      [-19, -51],
      [17, -52],
      [26, -27],
      [24, -18],
      [19, -19],
      [14, -22],
    ][f];
    front = [-10, -28];
    angle = [-84, -100, -80, -42, -5, 28, 42, 36][f];
    feet = [
      [-12, 0, 0],
      [12, 0, 0],
    ];
  }
  if (dash) {
    let v = [0.28, 0.78, 1, 1, 1, 0.9, 0.62, 0.25][f];
    hip = -20 + v * 7;
    lean = 41 * v;
    tilt = -lean * 0.58;
    spread = v;
    feet = [
      [-9 - v * 15, -6 * v, 60 * v],
      [8 + 4 * v, 0, -9 * v],
    ];
    arm = [-11, -23 + v * 7];
    front = [13 + v * 12, -24 + v * 9];
    angle = 3;
  }
  if (hurt) {
    lean = [-22, -30, -15, 0][f];
    hip = [-23, -19, -16, -19][f];
    tilt = -8;
    arm = [-17, -38 + s * 6];
    front = [11, -24];
    angle = 12;
    feet = [
      [-10, 0, 0],
      [13, -s * 6, -10],
    ];
  }
  if (grab || hold || toss) {
    if (grab) {
      hip = [-13, -11, -15, -20][f];
      lean = [32, 38, 18, 1][f];
      tilt = [-12, -14, -15, -8][f];
      crab = [
        [21, -51],
        [18, -58],
        [11, -65],
        [2, -73],
      ][f];
    } else if (hold) {
      hip = -18 + 1.8 * Math.sin(t);
      lean = -4 - 6 * q;
      tilt = -4;
      crab = [4 * q, hip - 54 + 0.55 * wave];
    } else {
      hip = [-16, -20, -16, -17][f];
      lean = [-13, 7, 31, 19][f];
      tilt = -lean * 0.6;
      if (f < 2)
        crab = [
          [-7, -69],
          [19, -65],
        ][f];
    }
    feet = [
      [-11, 0, 0],
      [11, 0, 0],
    ];
    arm = crab
      ? [crab[0] - 16, crab[1] + 7]
      : [[0], [0], [23, -29], [13, -24]][f];
    front = crab
      ? [crab[0] + 14, crab[1] + 7]
      : [[0], [0], [31, -36], [22, -28]][f];
  }

  return { hip, lean, tilt, spread, feet, arm, front, angle, crab, s, q, wave };
}

// Interpolate joint coordinates and angles, then draw the connected limbs.
// For single actions the last key lands exactly on the last sample.
function sample(action, frame) {
  const [, count, , loop] = clips.find((row) => row[0] === action),
    n = count / 4;
  const phase = loop ? frame / 4 : (frame * (n - 1)) / (count - 1);
  const i = Math.floor(phase),
    u = phase - i;
  const keys = [-1, 0, 1, 2].map((j) =>
    keyPose(
      action,
      loop ? (i + j + n) % n : Math.min(n - 1, Math.max(0, i + j)),
    ),
  );
  function blend(a, b, c, d) {
    if (b == null || c == null) return u < 0.5 ? b : c;
    if (Array.isArray(b))
      return b.map((v, k) => blend(a?.[k] ?? v, v, c[k], d?.[k] ?? c[k]));
    const p = (c - a) * 0.5,
      q = (d - b) * 0.5;
    return (
      b +
      (c - b) * u * u * (3 - 2 * u) +
      p * u * (1 - u) ** 2 -
      q * u * u * (1 - u)
    );
  }
  const result = Object.fromEntries(
    Object.keys(keys[1]).map((k) => [k, blend(...keys.map((key) => key[k]))]),
  );
  if (action === "run") {
    // Ground contact travels exactly 11 units per key against the 88-unit stride.
    result.feet.forEach((foot, j) => {
      const at = (phase + j * 4) % 8;
      if (at <= 2) result.feet[j] = [16 - at * 11, 0, 0];
      else if (at < 3) foot[0] = 16 - at * 11;
    });
  }
  // Plant both feet on landing. The head trails the change of hip height.
  if (action === "jump" && frame >= 26) {
    const j = frame - 26;
    result.hip = [-21, -18, -15, -13, -16, -20][j];
    result.lean = [10, 16, 23, 27, 20, 7][j];
    result.tilt = [8, 2, -6, -12, -13, -4][j];
    result.feet = [
      [-7, 0, 0],
      [8, 0, 0],
    ];
    result.front = [14, -24 + (result.hip + 21) * 0.65];
    result.arm = [-12, -22 + (result.hip + 21) * 0.65];
    result.angle = 25;
    result.spread = 0.6 * (1 - j / 5);
  }
  return result;
}

// Hinged salvage clamp. Origin is the centre of its shell, facing left.
function clampBeast(c, phase, open, carried = false) {
  c.save();
  c.lineJoin = c.lineCap = "round";
  const paint = (path, fill, edge = ink, width = 1.6) => {
    const p = new Path2D(path);
    if (fill) {
      c.fillStyle = fill;
      c.fill(p);
    }
    if (width) {
      c.lineWidth = width;
      c.strokeStyle = edge;
      c.stroke(p);
    }
  };
  const disc = (x, y, r, color) => {
    c.beginPath();
    c.arc(x, y, r, 0, 2 * Math.PI);
    c.fillStyle = color;
    c.fill();
  };
  for (let i = 0; i < 4; ++i) {
    const side = i % 2 ? 1 : -1;
    const swing = phase + (i * Math.PI) / 2;
    const x = side * (i < 2 ? 10 : 19) + Math.cos(swing) * 4;
    const y = 19 - Math.max(0, Math.sin(swing)) * (carried ? 18 : 5);
    const k = x + side * 3;
    paint(
      `M${side * 7} -1L${k} 4L${x + side * 4} ${y}L${k - side * 4} 8L0 3Z`,
      navy,
    );
    disc(k, 5, 3, ink);
    disc(k, 5, 1.8, brass);
  }
  if (!carried) {
    for (const [color, w] of [
      [ink, 6],
      [tan, 3.5],
      [light, 1],
    ])
      paint("M10 -10C5 -27 24 -27 18 -10", null, color, w);
  }
  paint("M-15 3L-4 -11L16 -13L28 -6L21 6L9 9Z", navy);
  paint("M17 -10L27 -6L19 -5L12 0Z", red);
  for (let i = 0; i < 4; i++) {
    const x = i * 4;
    paint(`M${x - 4} -6l5 -8l3 1l-4 8Z`, brass, ink, 1);
  }
  for (const side of [-1, 1]) {
    c.save();
    c.translate(9, 0);
    c.scale(1, side);
    c.rotate(-open * 0.42);
    paint(
      "M2 0L-6 6L-29 11L-41 10L-35 4L-33 6L-30 3L-28 5L-22 2L-21 4L-8 0Z",
      tan,
    );
    paint("M-5 5L-29 10L-39 9L-27 7Z", cream, ink, 0);
    paint("M-34 5L-31 10M-30 5L-27 10", null, red, 2);
    c.restore();
  }
  for (const [x, y, r, color] of [
    [9, 0, 7, ink],
    [9, 0, 5.5, brass],
    [9, 0, 3, rust],
    [-10, -1, 6, ink],
    [-10, -1, 4.4, red],
    [-11, -2, 2.4, light],
  ])
    disc(x, y, r, color);
  c.restore();
}

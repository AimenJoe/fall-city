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

function bakeClamp() {
  const sheet = document.createElement("canvas");
  sheet.width = 8 * 160;
  sheet.height = 2 * 128;
  const c = sheet.getContext("2d");
  for (let row = 0; row < 2; row++)
    for (let i = 0; i < 8; i++) {
      c.save();
      c.translate(80 + 160 * i, 64 + 128 * row);
      c.scale(2, 2);
      clampBeast(
        c,
        (i * Math.PI) / 4,
        row ? i / 7 : 0.11 + 0.09 * Math.sin((i * Math.PI) / 4),
      );
      c.restore();
    }
  const rgba = c.getImageData(0, 0, sheet.width, sheet.height).data;
  for (let y = 0; y < sheet.height; y++)
    for (let x = 0; x < sheet.width; x++) {
      if (
        rgba[(y * sheet.width + x) * 4 + 3] &&
        Math.min(x % 160, 159 - (x % 160), y % 128, 127 - (y % 128)) < 2
      )
        throw Error("Clamp crosses frame at " + x + "," + y);
    }
  return sheet.toDataURL().split(",")[1];
}

function bake(skin, extra = false) {
  const sheet = document.createElement("canvas");
  sheet.width = 2048;
  sheet.height = extra ? 384 : 2048;
  const actions = extra
    ? [
        ["carryRun", 32, 1, true],
        ["carryAir", 16, 1, true],
      ]
    : clips;
  const ctx = sheet.getContext("2d");
  const data = {
    image: names[skin] + (extra ? "-carry" : "") + ".png",
    size: [sheet.width, sheet.height],
    cell: [128, 128],
    density: 1.2,
    anchor: [64, 110],
    fps: 60,
    facing: "right",
    clips: {},
    frames: [],
  };
  const toPx = ([x, y]) => [
    Math.round(64 + x * 1.2),
    Math.round(110 + y * 1.2),
  ];
  for (const [action, length, ticks, loop] of actions) {
    data.clips[action] = { start: data.frames.length, length, ticks, loop };
    for (let i = 0; i < length; i++) {
      const id = data.frames.length,
        x = (id % 16) * 128,
        y = Math.floor(id / 16) * 128;
      ctx.save();
      ctx.translate(x + 64, y + 110);
      ctx.scale(1.2, 1.2);
      const { hand, carry } = drawHero(ctx, skin, action, i);
      ctx.restore();
      data.frames.push({
        action,
        index: i,
        rect: [x, y, 128, 128],
        hand: toPx(hand),
        carry: carry && toPx(carry),
      });
    }
  }
  if (data.frames.length !== (extra ? 48 : 256))
    throw Error("Invalid frame count");
  const rgba = ctx.getImageData(0, 0, sheet.width, sheet.height).data;
  for (const {
    rect: [x, y],
    action,
    index,
  } of data.frames) {
    let painted = false;
    for (let row = 0; row < 128; row++)
      for (let col = 0; col < 128; col++) {
        if (!rgba[((row + y) * 2048 + x + col) * 4 + 3]) continue;
        painted = true;
        if (Math.min(row, col, 127 - row, 127 - col) < 2)
          throw Error(action + " " + index + " crosses safe margin");
      }
    if (!painted) throw Error("Missing frame " + action + " " + index);
  }
  return [data, sheet.toDataURL().split(",")[1]];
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

// Align individual painted cels before sampling. Contact is measured at the
// planted sole for locomotion and at the closed glove for hanging.
function bakeCels(run, air, passing, swing, slash, rise, finish) {
  const sheet = document.createElement("canvas");
  sheet.width = 192 * 6;
  sheet.height = 192 * 7;
  const c = sheet.getContext("2d");
  c.imageSmoothingQuality = "high";
  // Each tuple locates a sole (running), body baseline (air), or closed fist.
  // Raise the airborne stride just enough to clear the ground.
  const contacts = [
    [262, 478],
    [265, 481],
    [250, 480],
    [257, 475],
    [265, 478],
    [267, 476],
  ];
  const passingFeet = [
    [273, 472],
    [251, 474],
    [260, 462],
    [261, 468],
    [265, 469],
    [276, 460],
  ];
  const airborne = [
    [286, 478],
    [265, 471],
    [263, 469],
    [284, 489],
  ];
  const fists = [
    [449, 33],
    [438, 33],
    [407, 33],
    [430, 36],
    [415, 36],
    [405, 36],
  ];
  const planes = [run, passing, air, swing, slash, rise, finish];
  const poses = contacts.flatMap((a, i) => [
    [0, i, a],
    [1, i, passingFeet[i]],
  ]);
  airborne.forEach((a, i) => poses.push([2, i, a]));
  // Leave two spare cells before the contiguous six-frame swing.
  fists.forEach((a, i) => (poses[18 + i] = [3, i, a]));
  const boots = [
    [273, 478],
    [259, 478],
    [251, 478],
    [247, 470],
    [231, 470],
    [260, 470],
  ];
  boots.forEach((a, i) => (poses[24 + i] = [4, i, a]));
  const lift = [239, 257, 210, 251, 268, 273];
  const chop = [256, 245, 209, 196, 241, 269];
  lift.forEach((x, i) => (poses[30 + i] = [5, i, [x, 444]]));
  chop.forEach((x, i) => (poses[36 + i] = [6, i, [x, 442]]));
  poses.forEach(([source, frame, [x, y]], i) => {
    const w = i % 6,
      row = Math.floor(i / 6);
    const grip = source === 3;
    const scale = source === 5 ? 0.324 : source === 6 ? 0.29 : grip ? 0.246 : source === 2 ? 0.26 : 0.276;
    const dx = 192 * w + 96 + (grip ? 45 : 0) - x * scale;
    const dy = 192 * row + 151 - (grip ? 84.6 : 0) - y * scale;
    c.drawImage(
      planes[source],
      512 * (frame % 3),
      512 * Math.floor(frame / 3),
      512,
      512,
      dx,
      dy,
      512 * scale,
      512 * scale,
    );
  });
  for (let col = 0; col < 6; col++) {
    if (c.getImageData(192 * col + 141, 192 * 3 + 66, 1, 1).data[3] < 180)
      throw Error("Missing gripping hand " + col);
  }
  const rgba = c.getImageData(0, 0, sheet.width, sheet.height).data;
  for (let y = 0; y < sheet.height; y++)
    for (let x = 0; x < sheet.width; x++) {
      if (
        rgba[(y * sheet.width + x) * 4 + 3] > 100 &&
        Math.min(x % 192, 191 - (x % 192), y % 192, 191 - (y % 192)) < 2
      )
        throw Error("unsafe margin " + x + "," + y);
    }
  return sheet.toDataURL().split(",")[1];
}

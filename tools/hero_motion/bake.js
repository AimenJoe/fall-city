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

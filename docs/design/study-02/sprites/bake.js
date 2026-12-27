function bake(skin) {
  const sheet = document.createElement("canvas");
  sheet.width = sheet.height = 2048;
  const ctx = sheet.getContext("2d");
  const data = {
    image: names[skin] + ".png",
    size: [2048, 2048],
    cell: [256, 256],
    density: 2.4,
    anchor: [128, 220],
    fps: 60,
    facing: "right",
    clips: {},
    frames: [],
  };
  const toPx = ([x, y]) => [
    Math.round(128 + x * 2.4),
    Math.round(220 + y * 2.4),
  ];
  for (const [action, length, ticks, loop] of clips) {
    data.clips[action] = { start: data.frames.length, length, ticks, loop };
    for (let i = 0; i < length; i++) {
      const id = data.frames.length,
        x = (id % 8) * 256,
        y = Math.floor(id / 8) * 256;
      ctx.save();
      ctx.translate(x + 128, y + 220);
      ctx.scale(2.4, 2.4);
      const { hand, carry } = drawHero(ctx, skin, action, i);
      ctx.restore();
      data.frames.push({
        action,
        index: i,
        rect: [x, y, 256, 256],
        hand: toPx(hand),
        carry: carry && toPx(carry),
      });
    }
  }
  if (data.frames.length !== 64) throw Error("Expected 64 frames");
  const rgba = ctx.getImageData(0, 0, 2048, 2048).data;
  for (const {
    rect: [x, y],
    action,
    index,
  } of data.frames) {
    let painted = false;
    for (let row = 0; row < 256; row++)
      for (let col = 0; col < 256; col++) {
        if (!rgba[((row + y) * 2048 + x + col) * 4 + 3]) continue;
        painted = true;
        if (Math.min(row, col, 255 - row, 255 - col) < 4)
          throw Error(action + " " + index + " crosses safe margin");
      }
    if (!painted) throw Error("Missing frame " + action + " " + index);
  }
  return [data, sheet.toDataURL().split(",")[1]];
}

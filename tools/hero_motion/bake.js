function bake(skin) {
  const sheet = document.createElement("canvas");
  sheet.width = sheet.height = 2048;
  const ctx = sheet.getContext("2d");
  const data = {
    image: names[skin] + ".png",
    size: [2048, 2048],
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
  for (const [action, length, ticks, loop] of clips) {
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
  if (data.frames.length !== 256) throw Error("Expected 256 frames");
  const rgba = ctx.getImageData(0, 0, 2048, 2048).data;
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

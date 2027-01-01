// Runtime only. Keep the reference sheets and #156 baseline intact.
const sharp = require("sharp");
const { readFileSync } = require("node:fs");
const assert = require("node:assert/strict");
process.chdir(__dirname);
const baseline = require("../station_slice/station.json");
const layout = require("./placement.json");

async function pack() {
  const size = 1024;
  const atlas = Buffer.alloc(size * size * 4);
  const occupied = new Uint8Array(size * size);
  function put(data, x, y, width, height) {
    assert.equal(data.length, width * height * 4);
    for (let j = -2; j < height + 2; j++) {
      for (let i = -2; i < width + 2; i++) {
        const src = Math.max(0, Math.min(height - 1, j)) * width +
                    Math.max(0, Math.min(width - 1, i));
        const dst = (y + j) * size + x + i;
        assert(x + i >= 0 && x + i < size && occupied[dst] === 0);
        occupied[dst] = 1;
        data.copy(atlas, dst * 4, src * 4, src * 4 + 4);
      }
    }
  }
  for (const name of ["sky", "arch", "rail"]) {
    const [left, top, width, height] = baseline.sprites[name].src;
    const data = await sharp("../station_slice/station.png")
      .extract({ left, top, width, height }).ensureAlpha().raw().toBuffer();
    put(data, left, top, width, height);
  }
  for (const [n, {file, sourceXYWH}] of layout.station.entries()) {
    const [, , width, height] = sourceXYWH;
    const input = readFileSync(file);
    const pal = await sharp(input).png({palette:true, colours:256, dither:0.35, effort:7}).toBuffer();
    const data = await sharp(pal).ensureAlpha().raw().toBuffer();
    // Extend visible RGB into transparent neighbours, keeping alpha unchanged.
    for (let i = 0; i < width * height; i++) {
      if (data[i*4+3]) continue;
      for (const j of [i-1,i+1,i-width,i+width]) {
        if (Math.abs(i%width-j%width)>1 || !data[j*4+3]) continue;
        data.copy(data,i*4,j*4,j*4+3);
        break;
      }
    }
    put(data,612,n===0?348:766,width,height);
  }
  await sharp(atlas,{raw:{width:size,height:size,channels:4}})
    .png({compressionLevel:9}).toFile("station-runtime.png");
}
pack().catch(e => { console.error(e); process.exitCode=1; });

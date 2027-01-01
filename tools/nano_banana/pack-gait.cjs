// Keep one 16×4 GPU sheet. Replace whole rows, including fully transparent pixels.
'use strict'
const assert = require('node:assert/strict')
const path = require('node:path')
const sharp = require('sharp')
const here = name => path.resolve(__dirname, name)
const target = here('gait-runtime.png')
async function rows(name, height) {
  const {data, info} = await sharp(here(name)).ensureAlpha().raw().toBuffer({resolveWithObject:true})
  assert.deepEqual([info.width, info.height, info.channels], [3072, height, 4])
  return data
}
async function pack() {
  const armed = await rows('../../assets/hook/gait.png', 768)
  const bare = await rows('gait_pack/gait-bare.png', 384)
  const pixels = Buffer.concat([armed.subarray(0, bare.length), bare])
  if (process.argv.includes('--write')) {
    await sharp(pixels, {raw:{width:3072,height:768,channels:4}})
      .png({compressionLevel:9}).toFile(target)
  }
  assert.ok((await rows(target, 768)).equals(pixels), 'Gait sheet is stale. Rebuild with --write.')
}
pack().catch(e => { console.error(e); process.exitCode = 1 })

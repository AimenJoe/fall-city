const fs=require('fs'),sharp=require('sharp'),assert=require('node:assert/strict')
;(async()=>{
const src=fs.readFileSync(process.argv[2])
const input=sharp(src)
const crop={left:249,top:115,width:166,height:242}
const rgba=await input.clone().extract(crop).removeAlpha().raw().toBuffer()
const tile=await input.clone().extract(crop).png().toBuffer()
const at={left:279,top:69}
const background=await input.clone().extract({left:240,top:100,width:1,height:1}).removeAlpha().raw().toBuffer()
const [r,g,b]=background
const wide=await sharp({create:{width:640,height:360,channels:3,background:{r,g,b}}}).composite([{input:tile,...at}]).png().toBuffer()
assert((await sharp(wide).extract({...crop,...at}).removeAlpha().raw().toBuffer()).equals(rgba))
fs.writeFileSync('Neutral-Backstep.png',wide)
})()

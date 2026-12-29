# Fall City assets
- descent.png is an original generated background for this game, encoded as an indexed PNG. Character, UI and enemy vector shapes are drawn in Rust. Effects are synthesized.
- Gowun Batang Bold and Gowun Dodum Regular, glyph subsets under SIL OFL 1.1. See type/*OFL.txt. Sources https://github.com/google/fonts/tree/main/ofl/gowunbatang and https://github.com/google/fonts/tree/main/ofl/gowundodum .
- miniquad 0.4.11 includes the Android/iOS controller patch reused from AimenJoe/knellroot (1786ce5b), MIT or Apache-2.0. See third_party/miniquad/PATCHED.md and license files.
- web/icons is drawn by tools/icons/make_icons.py. sky.webp is descent.png re-encoded.
- title/ is made by tools/menu_art: descent.png cut into layers, and the name set in Gowun Batang (also web/icons/title.png).
- Development only. tools/hook_art assembles the terrain, guard and hook (guard and hook sourced from the game's own study in PR 13) and draws the clamp creature. Its cracked pillar is cut from docs/design/skyworks/original/stone.webp, generated for this game with ChatGPT Image Generation. tools/hero_motion/rig renders the CEL hero.
- district.png is the indexed runtime atlas of the original scenery in docs/design/sky-district/plates.png.
- painted/flyer.png is cut by tools/painted from the original sheet in docs/design/sail-eye, generated for this game with ChatGPT Image Generation. Its C2PA record stays in that original.
- painted/kit.png holds the bells, bell frame, bolts, planks, chain, door and gate packed by tools/painted/kit.py from the sheet in docs/design/rigging, generated for this game with ChatGPT Image Generation from the Sail Eye reference. The originals stay in that folder.

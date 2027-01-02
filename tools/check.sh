#!/usr/bin/env bash
set -euo pipefail
cargo fmt --check
python3 tools/hero_motion/rig/pack.py --check
node tests/touch.cjs
node tests/save.cjs
node tests/sw.cjs
node tests/shell.cjs
python3 tests/test_glyphs.py
python3 tests/test_layers.py
for flags in '' '--no-default-features'; do
  cargo test --locked $flags
  cargo clippy --locked --all-targets $flags -- -D warnings
done
for flavor in production dev; do
  bundle=()
  flags=''
  if [ "$flavor" = production ]; then flags=--no-default-features; fi
  if [ "$flavor" = dev ]; then
    # Keep the regular game as the final cargo output and the default entry.
    cargo build --locked --release --target wasm32-unknown-unknown --features concourse
    bundle=(--concourse)
    mkdir -p dist/concourse
    cp target/wasm32-unknown-unknown/release/fall_city.wasm dist/concourse/game.wasm
  fi
  cargo build --locked --release --target wasm32-unknown-unknown $flags
  python3 tools/assemble_web.py
  python3 tools/package.py "$flavor" "${bundle[@]}"
done

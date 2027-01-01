#!/usr/bin/env bash
# Run only from a separate writable study folder. Supply the three archived Web files externally.
set -euo pipefail
lab="$(cd "$(dirname "$0")" && pwd)"
: "${WASM:?Set WASM to the extracted web directory}"
: "${RIG:?Set RIG to the absolute path of tools/hero_motion/rig at the study base}"
: "${CEL_OUT:?Set CEL_OUT to an empty scratch directory}"
export WASM RIG CEL_OUT
mkdir -p "$CEL_OUT"
test ! -e "$CEL_OUT/measure.json"
(cd "$WASM"; sha256sum -c "$lab/web.sha256")
export BLENDER_USER_CONFIG="$CEL_OUT/config"
mkdir -p "$BLENDER_USER_CONFIG"
blender -b -t 3 --factory-startup --python-exit-code 1 -P "$lab/render.py"
python "$lab/pack.py"
bash "$lab/replay.sh"
cp "$CEL_OUT/measure.json" "$lab/"
for w in 568 844;do
 for x in 2100 2220;do
  cp "$CEL_OUT/$w-$x-A/timeline.json" "$lab/trace-$w-$x.json"
 done
done
python "$lab/strip.py"
python "$lab/compare.py"

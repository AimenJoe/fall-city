#!/usr/bin/env bash
# 원본을 자르거나 다시 그리지 않고 시트의 지정 칸만 게임 해상도로 묶는다.
set -eu
cd "$(dirname "$0")/../.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
i=0
for cell in skyworks/{line,machine,bolts,basket,pillar,awning,table,sign,signal,rail} underworks/{ol,moru,mender,pipe} rigging/{arch,lamp} underworks/{soyo,map} skyworks/{lever,machine}; do
  atlas="docs/design/${cell%/*}/atlas"
  rect=$(node -e 'const [x,y,w,h]=require("./"+process.argv[1]).sprites[process.argv[2]].rect;console.log(w+"x"+h+"+"+x+"+"+y)' "$atlas.json" "${cell#*/}")
  convert "$atlas.webp" -crop "$rect" +repage -resize '184x184>' -gravity center -background none -extent 192x192 "$tmp/$(printf '%02d' "$i").png"
  i=$((i+1))
done
montage "$tmp"/*.png -tile 4x5 -geometry +0+0 -background none -strip assets/painted/concourse.png

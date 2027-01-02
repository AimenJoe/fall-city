#!/usr/bin/env bash
# Original daylight plate, without its foreground arcade. Feather into the sky
# above the windmills and into the cloud bank below the piers.
set -eu
cd "$(dirname "$0")/../.."
convert docs/design/sky-district/plates.png -crop 640x512+300+0 +repage \
  \( -size 640x512 xc:black -fill white -draw 'polygon 28,222 85,172 185,125 260,89 373,70 411,36 472,1 492,1 554,46 593,100 592,390 534,465 252,472 70,416 52,341' -blur 0x18 -level 10%,100% \) \
  -alpha off -compose CopyOpacity -composite -strip assets/painted/vista.png

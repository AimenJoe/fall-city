#!/bin/sh
set -eu
cd "$(dirname "$0")"
echo '3023f9ef2e57086abc6c033f3721cb3c94dc58fc09577f494f93c87709b513d2  station-backplane-original.webp' | sha256sum -c -
# Glass and brass only. Leave out the unused lower void and bottom right logo.
convert station-backplane-original.webp -crop 1344x648+0+0 +repage -resize 1008x486 -strip PNG24:../../../assets/painted/arcade.png
echo '169a3835bf1da24000b5d6617d8a136b4446635cf87885a4bbeaaa0894531161  lower-laundry-backplane-original.webp' | sha256sum -c -
convert lower-laundry-backplane-original.webp -crop 1344x704+0+0 +repage -resize 1008x528 -strip PNG24:../../../assets/painted/courts.png
echo 'dbcc492cddbeff852782b079796d37bdc8bf40ab6eacd059dd2186407e8e21ac  market-backplane-original.webp' | sha256sum -c -
convert market-backplane-original.webp -crop 1344x640+0+0 +repage -resize 1008x480 -strip PNG24:../../../assets/painted/market-hall.png

#!/bin/sh
# Assemble the working laundry from the house on the right of the lower court.
# Pixel pivot (96,162). Open sash [48,136) × [84,176) is painted at runtime.
set -eu
cd "$(dirname "$0")"
source=lower-laundry-backplane-original.webp
echo "169a3835bf1da24000b5d6617d8a136b4446635cf87885a4bbeaaa0894531161  $source" | sha256sum -c -
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
magick "$source" -crop 240x380+740+260 +repage "$tmp/house.png"
# Keep the irregular outline of the chimney, eaves and three braces.
piece() {
    magick "$tmp/house.png" \
        \( -size 240x380 xc:black -fill white -draw "polygon $3" \) \
        -alpha off -compose CopyOpacity -composite -trim +repage -resize "$2!" "$tmp/$1.png"
}
piece roof 170x83 '47,122 53,89 143,89 143,76 147,74 148,58 160,58 161,73 167,74 166,89 175,89 196,140 193,144 66,144 60,109 54,121'
piece west 26x106 '65,141 84,141 84,219 66,219'
piece east 28x106 '172,141 188,141 188,219 172,219'
piece awning 158x29 '67,219 187,219 198,242 192,245 78,244'
piece sill 139x42 '76,296 193,296 194,322 182,326 173,350 167,351 170,326 153,326 144,353 139,353 143,326 119,326 110,353 104,353 109,326 89,326 81,352 75,352 79,326 70,321'
magick -size 192x256 xc:none "$tmp/west.png" -geometry +22+79 -composite "$tmp/east.png" -geometry +136+79 -composite \
    "$tmp/roof.png" -geometry +6+2 -composite \
    "$tmp/sill.png" -geometry +25+193 -composite \
    "$tmp/awning.png" -geometry +15+175 -composite \
    \( -size 192x256 xc:none -fill white -draw 'rectangle 48,84 135,175' \) \
    -compose DstOut -composite -strip -depth 8 PNG32:../../../assets/painted/laundry.png

#!/bin/sh
# Station study, original pixels. Masks trace the openings, never the skyline or steps.
set -eu
cd "$(dirname "$0")"
art=../original/station.jpg
echo "5fbfdb60069a23cadbc4ded16b8c446d6f020644369a55787eb90979408847a8  $art" | sha256sum -c -
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
piece() {
    magick "$art" -crop "$2+$3" +repage \
       \( -size "$2" xc:black -fill white -draw "polygon $4" \) \
       -alpha off -compose CopyOpacity -composite "$tmp/$1.png"
}
piece porch 410x455 0+0 '0,0 397,0 350,11 315,18 288,29 264,45 253,78 302,92 322,103 352,101 370,94 409,95 409,111 369,101 331,119 353,135 328,131 275,104 252,112 241,109 238,141 264,141 275,148 261,151 247,149 234,150 231,215 224,219 222,340 202,378 200,447 219,447 219,454 0,454'
piece spring 600x92 420+452 '0,0 599,0 599,60 580,79 579,91 538,91 532,80 514,61 493,48 463,42 440,44 417,56 403,72 398,91 376,91 365,73 350,65 334,56 315,47 287,44 263,48 241,60 226,77 215,91 90,91 76,71 58,55 31,46 9,44 0,48'
piece beam 530x104 212+568 '0,0 529,0 529,41 517,41 517,77 529,77 529,91 520,91 520,110 514,110 514,91 508,91 508,43 468,43 438,49 422,61 409,83 409,111 320,111 317,85 304,60 282,44 261,39 231,40 214,47 203,60 187,78 178,111 108,111 102,87 86,63 66,49 44,41 20,41 0,46'
piece pier 102x205 946+455 '0,0 101,0 101,90 92,99 89,204 8,204 8,98 2,86 2,64 0,56'
piece soffit 356x166 948+0 '0,0 355,0 355,165 307,165 297,122 291,92 270,57 248,40 217,28 188,24 164,30 143,41 125,58 110,82 97,129 95,165 42,165 38,126 28,93 0,54'
magick -size 1024x480 xc:none \
 "$tmp/porch.png" -geometry +2+2 -composite \
 "$tmp/spring.png" -geometry +418+2 -composite \
 "$tmp/beam.png" -geometry +418+98 -composite \
 "$tmp/pier.png" -geometry +418+214 -composite \
 "$tmp/soffit.png" -geometry +524+214 -composite \
 -depth 8 -strip PNG32:../../../assets/painted/section.png

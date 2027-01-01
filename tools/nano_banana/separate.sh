#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
mkdir -p proof
png(){ magick "$@" -strip -depth 8 -define png:exclude-chunks=date,time "PNG32:proof/$out.png"; }
pose(){
 out=$1
 png original/guide.jpg -crop 600x530+744+146 +repage \( -size 600x530 xc:black -fill white -draw "polygon $2" \) -alpha off -compose CopyOpacity -composite -compose Over -background white -alpha remove -alpha off -fuzz 12% -fill none -draw "color 0,0 floodfill $4" -crop "$3" +repage \( +clone -alpha extract -threshold 50% -define connected-components:area-threshold=8 -define connected-components:mean-color=true -connected-components 8 -background black -alpha remove \) -alpha off -compose CopyOpacity -composite
}
pose run '0,187 33,146 48,30 270,6 270,145 320,205 320,232 240,265 230,515 0,515 0,407 62,354 46,292 0,277' 329x495+0+15 'color 85,187 floodfill'
pose cut '272,24 580,15 580,525 254,525 254,250 323,239 323,195 270,144' 318x500+251+26 ''
out=tower
png original/station.jpg -crop 400x410+590+0 +repage \( -size 400x410 xc:black -fill white -draw 'polygon 126,0 171,0 171,44 225,50 224,0 256,0 256,74 282,65 301,76 313,119 340,123 344,151 333,153 333,184 348,188 355,206 344,213 344,335 395,335 395,344 377,348 374,404 357,404 357,356 343,350 326,363 326,402 301,403 294,358 278,358 268,390 204,383 170,357 140,353 118,360 86,333 51,325 1,351 1,282 49,260 49,206 59,198 59,182 96,173 96,104 120,99 126,96' -fill black -draw 'polygon 239,233 254,211 272,219 275,309 260,308 255,295 245,290 245,274 239,264 polygon 312,217 327,239 328,322 313,320' \) -alpha off -compose CopyOpacity -composite \( -size 400x410 xc:white -sparse-color Barycentric '0,230 white 0,326 black' -alpha copy \) -compose DstIn -composite
out=corbel
png original/station.jpg -crop 84x87+530+459 +repage \( -size 84x87 xc:black -fill white -draw 'polygon 6,15 32,15 32,0 52,0 52,15 75,15 75,32 65,32 53,52 53,85 28,85 28,52 16,32 6,32' \) -alpha off -compose CopyOpacity -composite

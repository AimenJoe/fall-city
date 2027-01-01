#!/bin/bash
set -eu
export FR=1
for size in 568x320 844x390; do
 width=${size%x*}
 for x in 2100 2220; do
 for k in A B C release;do
 d="$CEL_OUT/$width-$x-$k"
 VARIANT=$k node "$(dirname "$0")/strike.cjs" "$width" "$WASM" "$d" "$x"
 cmp "$d/timeline.json" "$CEL_OUT/$width-$x-A/timeline.json"
 ffmpeg -loglevel error -threads 1 -y -framerate 60 -f rawvideo -pixel_format rgba -video_size "$size" -i "concat:$(printf '%s|' "$d"/*.rgba |sed 's/|$//')" -vf vflip -c:v ffv1 -level 3 -threads 2 "$d/raw.mkv"
 test "$(ffprobe -v error -count_frames -show_entries stream=nb_read_frames -of csv=p=0 "$d/raw.mkv")" = "43"
 for i in "$d"/*.rgba; do unlink "$i";done
 done
 done
done

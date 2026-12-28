set -eu
blender -b Followups.blend -t 3 --python-exit-code 1 -P audit_followups.py
blender -b Followups.blend -t 3 --python-exit-code 1 -P render_followups.py
magick montage -background none follow/0??.png -tile 6x7 -geometry +0+0 -crop 432x336+0+33 +repage follow/grid.png
magick follow/grid.png -resize 1728x1568! -depth 8 followups.png

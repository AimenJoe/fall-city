import bpy as b
from pathlib import Path
s=b.context.scene
s.camera=b.data.objects['Side']
s.render.use_persistent_data=True
s.render.resolution_percentage=75
for i in range(41):
    s.frame_set(i+1)
    s.render.filepath=str(Path.cwd()/'follow'/f'{i:03}.png')
    b.ops.render.render(write_still=True)

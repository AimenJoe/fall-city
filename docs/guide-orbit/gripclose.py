import bpy as b
from mathutils import Vector as V
from pathlib import Path
s=b.context.scene;c=s.camera
s.render.use_persistent_data=True
s.render.resolution_x=480;s.render.resolution_y=410
s.cycles.samples=7
c.data.type='ORTHO';c.data.ortho_scale=2.38
offset=V((4.8,-8,2.4));c.rotation_euler=(-offset).to_track_quat('-Z','Y').to_euler()
s.render.film_transparent=False
s.world=b.data.worlds.new('Studio')
s.world.color=(.012,.027,.059)
for i in list(range(3,11))+list(range(17,37)):
 s.frame_set(i+1)
 P=lambda name:b.data.objects['Guide'].pose.bones[name].matrix.translation
 c.location=offset+P('Helm').lerp(P('Hand.R'),.46)+V((.13,0,.04))
 s.render.filepath=str(Path.cwd()/'grip'/('%03d.png'%i))
 b.ops.render.render(write_still=True)

import bpy as b
from mathutils import Vector as V
from pathlib import Path
s=b.context.scene;c=s.camera
s.render.use_persistent_data=True
s.render.resolution_x=480;s.render.resolution_y=410
s.cycles.samples=7
c.data.type='ORTHO';c.data.ortho_scale=1.04
offset=V((2,-8,0.4));c.rotation_euler=(-offset).to_track_quat('-Z','Y').to_euler()
s.render.film_transparent=False
s.world=b.data.worlds.new('Studio')
s.world.color=(.012,.027,.059)
for i in (3,4,6,10,19,22,23,24):
 s.frame_set(i+1)
 P=lambda name:b.data.objects['Guide'].pose.bones[name].matrix.translation
 offset=V((2,-8,-2.8 if i<9 else 2.8));c.rotation_euler=(-offset).to_track_quat('-Z','Y').to_euler()
 c.location=offset+P('Hand.L').lerp(P('Hand.R'),1 if i<9 else .5)
 s.render.filepath=str(Path.cwd()/'hand'/('%03d.png'%i))
 b.ops.render.render(write_still=True)

import bpy as b
from mathutils import Vector
s=b.context.scene
rig=b.data.objects['Guide']
base=None
mins=[];slip=[];xs=[];v=[]
for i in range(65):
 s.frame_set(i+1)
 P=lambda n:rig.pose.bones[n].matrix
 l=P('Boot.L');r=P('Boot.R')
 soles=[l@Vector((x,0,-.108)) for x in (-.115,.231)]+[r@Vector((.231,0,-.108))]
 if base is None:base=soles
 slip.append(max((a-b).length for a,b in zip(soles,base)))
 mins.append(min((o.matrix_world@w.co).z for o in b.data.objects if o.type=='MESH' and o.parent_bone.startswith(('Boot','Shin','Thigh','Hand')) for w in o.data.vertices))
 tip=P('Hand.R')@Vector((.793,0,.014));xs.append(tip.x)
 v.append(tip)
 if i%4==0:print('FRAME',i,tuple(round(x,3) for x in tip),round(mins[-1],4))
print('slip',max(slip),'floor',min(mins),'apex',xs.index(max(xs)), 'max tip radius',max(x.length for x in v))
assert max(slip)<.001 and min(mins)>-.001
from mathutils.bvhtree import BVHTree as Tree
def tree(o):
 return Tree.FromPolygons([o.matrix_world@v.co for v in o.data.vertices],[f.vertices[:] for f in o.data.polygons])
s=b.context.scene
for i in range(65):
 s.frame_set(i+1)
 weapons=[tree(o) for o in b.data.objects if o.type=='MESH' and o.name.startswith(('Bevel','Point'))]
 for o in b.data.objects:
  if o.type!='MESH' or o.parent_bone in ('Hand.R','Forearm.R') or not o.parent_bone:continue
  a=tree(o)
  assert not any(k.overlap(a) for k in weapons), (i,o.name,o.parent_bone)
assert len(weapons)==8 and 20<=xs.index(max(xs))<=22
assert all(x<1.10 for x in xs[28:])
print("Foot contact, blade clearance and single extension OK")

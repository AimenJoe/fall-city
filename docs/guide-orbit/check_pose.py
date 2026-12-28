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

# Measure shaft vs forearm, not the anatomical wrist angle.
from math import degrees, acos
angles=[];gaps=[];steps=[]
previous=None
for frame in range(1,66):
 s.frame_set(frame)
 arm=P('Forearm.R');hand=P('Hand.R')
 axis=arm.to_3x3()@Vector((0,0,1))
 blade=hand.to_3x3()@Vector((1,0,0))
 angles.append(degrees(axis.angle(blade)))
 pommel=hand@Vector((-.078,0,0))
 pos=max(0,min(.2625,axis.dot(pommel-arm.translation)))
 gaps.append((pommel-arm.translation-axis*pos).length)
 q=arm.to_quaternion().rotation_difference(hand.to_quaternion())
 if previous is not None:steps.append(degrees(2*acos(min(1,abs(q.dot(previous))))))
 previous=q
print('Forearm / blade peak, pommel to bracer axis, hand step',max(angles),min(gaps),max(steps))
assert max(angles)<65 and min(gaps)>.066+.023 and max(steps)<26

# Contact and early follow-through, in the character's frame of reference.
# Measure the visible thumb pad against the direction of the tip's sweep.
for frame in range(21,26):
 s.frame_set(frame)
 rot=P('Hand.R').to_3x3()
 palm=rot@Vector((0,1,0))
 thumb=rot@Vector((.024,.055,.049))
 sweep=(v[frame]-v[frame-2]).normalized()
 print('Grip',frame,palm.z,thumb.dot(sweep))
 assert palm.z>.99 and thumb.dot(sweep)<0

import bpy as b
from mathutils import Vector as V
from mathutils.bvhtree import BVHTree as Tree
from math import degrees
s=b.context.scene
rig=b.data.objects['Guide']
def tree(o):
    return Tree.FromPolygons([o.matrix_world@v.co for v in o.data.vertices],[f.vertices[:] for f in o.data.polygons])
def P(key):return rig.pose.bones[key].matrix
for o in b.data.objects:
    if o.type=="MESH" and not o.name.startswith(("Scarf","Shoulder seam")):
        assert o.parent==rig and o.parent_bone,o.name
tips=[]
for i in range(41):
    s.frame_set(i+1)
    soles=[P('Boot.L')@V((x,0,-.108)) for x in (-.115,.231)]+[P('Boot.R')@V((.231,0,-.108))]
    if i==0:base=soles
    if 18<=i<=22:
        assert min(p.z for p in soles)>.06
    else:
        assert max((p-q).length for p,q in zip(base,soles))<.001
    h=P('Hand.R')
    v=h@V((.793,0,.014))
    tips.append(v)
    a=P('Forearm.R').to_3x3()@V((0,0,1))
    angle=degrees(a.angle(h.to_3x3()@V((1,0,0))))
    weapons=[tree(o) for o in b.data.objects if o.name.startswith(('Bevel','Point'))]
    hit=[]
    for o in b.data.objects:
        if o.type!='MESH' or o.parent_bone in ('Hand.R', ''):continue
        obj=tree(o)
        if any(k.overlap(obj) for k in weapons):hit.append(o.parent_bone)
    print(i,round(v.x,2),round(v.z,2),round(angle),*set(hit))
    assert len(weapons)==8 and not hit and angle<65 and v.z>0.1
    assert min((o.matrix_world@w.co).z for o in b.data.objects if o.type=='MESH' and o.parent_bone.startswith(('Boot','Shin','Thigh','Hand')) for w in o.data.vertices)>-.001
    # Check each palm against its intended station, including the frozen hit.
    if i in range(9,12) or i in range(17,30):
        assert (P('Hand.L').translation-h@V((-.183,0,0))).length < .001
        left=P('Forearm.L').to_3x3()@V((0,0,1))
        assert degrees(left.angle(h.to_3x3()@V((1,0,0))))<70
    if 3<=i<=10 or 20<=i<=24:
        sweep=(tips[-1]-tips[-2]).normalized()
        for side in (['R'] if i<9 else ['L','R']):
            thumb=b.data.objects['Thumb.'+side+'.joint']
            center=sum((thumb.matrix_world@w.co for w in thumb.data.vertices),V())/len(thumb.data.vertices)
            assert (center-P("Hand."+side).translation).dot(sweep)<0
            print('Thumb',i,side,(center-P('Hand.'+side).translation).dot(sweep))
    if i in (16,40):
        assert (P('Hand.L').translation-h.translation).length>.5
    helmet=[tree(o) for o in b.data.objects if o.parent_bone=='Helm' and o.type=='MESH']
    for o in b.data.objects:
        if o.type=='MESH' and o.parent_bone.startswith(('Hand','Forearm')):
            mesh=tree(o)
            assert not any(mesh.overlap(k) for k in helmet),(i,o.name)
idx=[8,9,10,17,18,19]
assert all(0 < tips[a].x-tips[b].x < .27 for a,b in zip(idx,idx[1:]))
assert (tips[16]-tips[40]).length<.001
assert all(tips[i].z<tips[i+1].z for i in range(2,7))
assert all(tips[i].z>tips[i+1].z for i in range(21,25))
assert all(tips[i].x>1.8 and .75<tips[i].z<.9 for i in [3,23])
print('Support, clearance, contact, link and recovery passed')

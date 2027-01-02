"""Scratch-source adapter; reuses original renderer and motions without editing the repo.
Examples:
 blender -b --factory-startup -P cel_skin_full_bake.py -- anchors gait-anchors
 blender -b --factory-startup -P cel_skin_full_bake.py -- moves attacks empty gait
The second example is not run by this review. Explicit output folder required.
"""
from pathlib import Path
import sys,os,json
base=Path(__file__).resolve().parent;origin=base/'rig'/'bake.py'
sys.path.insert(0,str(base));sys.path.insert(0,str(base/'rig'))
if 'CEL_OUT' not in os.environ:raise SystemExit('Set CEL_OUT to a separate scratch output folder; no live game writes.')
flags=set(sys.argv[sys.argv.index('--')+1:]) if '--' in sys.argv else set()
allowed={'anchors','gait-anchors','moves','attacks','empty','gait'}
if not flags or not flags<=allowed:raise SystemExit('Specify explicit original bake families after --.')
source=origin.read_text()
def swap(before,after,tag):
    global source
    assert source.count(before)==1,(tag,source.count(before))
    source=source.replace(before,after)
swap('    yoke.rotation_mode = "QUATERNION"\n',
'''    yoke.rotation_mode = "QUATERNION"
from cel_common_skin import apply_skin, gear_visibility, neutral_idle
common_skin_collar, common_skin_changes=apply_skin()
def helmet_point(p):
    pivot=V((0,0,-.185))
    return pivot+(V(p)-pivot)*.83
''','skin init')
swap('    bind(B)\n    carry(B, armed)\n',
'''    before_weapon=(group=="empty" or (group=="gait" and i>=32))
    if group=="empty" and (i<8 or 117<=i<141):
        B=neutral_idle(i,legs,boot)
    bind(B)
    carry(B, armed)
    gear_visibility(common_skin_collar,not before_weapon)
''','equipment and preweapon idle only')
# The original visor glow/occlusion geometry must follow the smaller helmet. Do not
# modify any original grip, sword-tip sweep or motion functions for this visual edit.
swap('for p in [h @ V(point)] for v in (p.x, -p.z)]','for p in [h @ helmet_point(point)] for v in (p.x, -p.z)]','scaled brow')
swap('hides(h @ p, *l)','hides(h @ helmet_point(p), *l)','scaled occlusion test points')
exec(compile(source,str(origin),'exec'),globals())
# Dedicated unarmed neutral-idle anchors; original moving/armed anchors still emitted
# by original cloth(). Integrator must choose these when using these specific idle cells.
result={}
for i in [*range(8),*range(117,141)]:
    B=neutral_idle(i,legs,boot);h=B['Helm'];C=B['Chest']
    p=C@V((-.122,.0225,.426));up=C.to_3x3()@V((0,0,1))
    result[str(i)]={'brow':[round(v*100) for q in ((0,0,0),(.3,0,.01),(0,0,.21)) for p in [h@helmet_point(q)] for v in (p.x,-p.z)],
                    'neck':[round(p.x*42,1),round(-p.z*42,1),round(m.atan2(up.x,up.z),2)],
                    'veil':0,'body_pose':'preweapon relaxed idle with original breath cadence'}
Path(os.environ['CEL_OUT'],'neutral-idle-anchors.json').write_text(json.dumps(result,indent=2))
Path(os.environ['CEL_OUT'],'common-skin-log.json').write_text(json.dumps(common_skin_changes,indent=2))
print('CEL skin adapter complete; flags:',sorted(flags),flush=True)

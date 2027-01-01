"""Isolated animation comparison. No changes to game files or source rig tables on disk."""
from pathlib import Path
import sys, os, math, json, copy
sys.path.insert(0,os.environ['RIG'])
import bake as r, combo as c
out=Path(os.environ['CEL_OUT'])
baseline=[r.attack(1,i) for i in range(17)]
def positions(B):
    def pt(v):return [round(144+v.x*56,3),round(151-v.z*56,3)]
    h=B['Hand.R'].translation
    e=B['Forearm.R'].translation
    a=B['Arm.R'].translation
    edge=B['Hand.R']@r.V((.793,0,0))
    return {**{k:pt(B[k].translation) for k in ['Helm','Pelvis','Arm.R','Forearm.R','Hand.R','Boot.L','Boot.R']},
       'tip':pt(edge),'reach':round(edge.x,6),'elbow':round(math.degrees((a-e).angle(h-e)),2),
       'wrist':round(math.degrees((h-e).angle(edge-h)),2)}
def variant(k):
    if k=='A':return
    c.SWORD[3]=(3,-20,-11,.96,-.2,-.5,-1,11,-21,66)
    if k=='B':return
    c.BODY[1:7]=[
        (1,-.24,.57,-41,-79,14,4),
        (2,.08,.60,19,-2,24,2),
        (3,.45,.61,49,69,36,-4),
        (4,.43,.55,60,91,31,-6),
        (5,.39,.54,64,102,23,-7),
        (6,.34,.54,65,109,19,-7)]
    # Match world hand and blade at contact from the new shoulder.
    shoulder=c.swing(1,3)['Arm.R'].translation
    d=baseline[3]['Hand.R'].translation-shoulder
    a=math.degrees(math.atan2(d.y,d.x))
    b=math.degrees(math.asin(d.z/d.length))
    c.SWORD[3]=(3,a,b,d.length/sum(c.ARM),-.2,-.5,-1,11,-21,66)
    print('LOCK',c.SWORD[3],flush=True)
    assert .84<c.SWORD[3][3]<.982
    assert (c.swing(1,3)['Hand.R'].translation-baseline[3]['Hand.R'].translation).length<1e-5
    c.SWORD[4]=(4,42,-17,.91,.3,-.5,-1,69,-10,66)
    c.SWORD[6]=(6,114,-24,.84,1,.2,-.7,161,3,80)
scans={}
for k in 'ABC':
    variant(k)
    poses=[r.attack(1,i) for i in range(17)]
    scans[k]=[positions(B) for B in poses]
    print('P3',k,scans[k][3],flush=True)
    assert scans[k][3]['reach']>2.1
    for i,B in enumerate(poses):
        for boot in ('Boot.R','Boot.L'):assert (B[boot].translation-baseline[i][boot].translation).length<1e-6
    assert all((poses[11][n].translation-r.attack(2,0)[n].translation).length<.002 for n in ['Hand.R','Chest','Hand.L','Forearm.R'])
    if not os.environ.get('DRY'):
        r.dest=out/k
        r.dest.mkdir(exist_ok=True)
        for i in ([3] if k=='B' else [1,2,3,4,6,7]):
            if not (r.dest/f'palm{i:03}.png').exists():r.render(poses[i],'palm',i)
scans['F0']=positions(r.attack(2,0))
(out/'measure.json').write_text(json.dumps(scans,indent=1))

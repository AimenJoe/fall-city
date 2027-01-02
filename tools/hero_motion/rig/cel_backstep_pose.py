"""One authored grounded defensive backstep, only canonical C62..69 direct cells.
Original Forge rig and draw/physics/timing untouched; no other move() families modified.
"""
from mathutils import Vector as V
import forge as F
from scarf import flutter

def backstep_pose(i, original_move, legs, boot):
    assert 62<=i<=69
    ready=original_move(0)
    if i==69:return ready
    t=i-62
    # Lean stays over pelvis. Local centre travel max .015m; actual game retreat moves actor.
    # x, pelvis-height, torso lean, torso yaw, pelvis twist, near cuff pitch.
    body=[
        (-.030,.776,7,-18,-7,-17),
        (-.042,.744,4,-16,-7,-30),
        (-.045,.744,3,-14,-7,-27),
        (-.040,.728,5,-15,-7,-13),
        (-.032,.738,7,-16,-7,4),
        (-.031,.759,8,-17,-7,14),
        (-.030,.777,9,-18,-7,23),
    ][t]
    x,z,lean,yaw,turn,pitch=body
    root=V((x,0,z));C=F.T(root+V((0,0,.08)))@F.Y(lean)@F.Z(yaw)
    B={'Chest':C,'Pelvis':F.T(root)@F.Z(turn),'Helm':F.at(C@V((.038,0,.583)),yaw*.28-9,lean*.44)}
    # Rear boot support stays fixed. Front boot retracts modestly, then replants before recovery.
    front=[(.29,0,0),(.25,.035,-4),(.19,.06,-6),(.24,.025,-3),(.29,0,0),(.29,0,0),(.29,0,0)][t]
    boots=[boot(-1,-.38),boot(1,*front)]
    rw=ready['Hand.R'].translation
    wrist_x=[.21,.19,.20,.22,.24,.25,.26][t]
    wrist_z=[.90,.90,.87,.84,.84,.85,.86][t]
    for j,side,shoe in zip([-1,1],'RL',boots):
        legs(B,j,shoe)
        s=C@V((0,j*.204,.313))
        if j<0:
            target=V((wrist_x,rw.y,wrist_z))
        else:
            reference=ready['Hand.L'].translation.copy()
            target=reference+V((-.015 if t<4 else -.005,0,z-.784+(.025 if t<4 else 0)))
        e,w=F.bend(s,target,V((-.69,j*.84,-1)),.319,.398)
        B['Arm.'+side]=F.link(s,e);B['Forearm.'+side]=F.link(e,w)
        B['Hand.'+side]=F.at(w,-14 if j<0 else 33,pitch if j<0 else 12,8)
    flutter(B,t*.38,11+3*t/6,32)
    return B

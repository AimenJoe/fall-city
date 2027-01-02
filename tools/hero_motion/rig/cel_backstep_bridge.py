"""Six dedicated grounded retreat entry cells; direct rendering only.
Original eight accepted body cells and shared C241 are unchanged.
"""
import math
from mathutils import Vector as V
import forge as F
from cel_backstep_pose import backstep_pose
L=.793

def seg_dist(p,a,b):
 d=b-a;u=max(0,min(1,(p-a).dot(d)/max(d.dot(d),1e-12)));return (p-(a+d*u)).length

def blade_clear(B,R):
 # Coarse visibility/collision diagnostic, not a full mesh intersection test.
 A=R@V((.16,0,0));Z=R@V((L,0,0));head=B['Helm']@V((.015,0,-.035))
 chest=B['Chest']@V((0,0,.21))
 return {'blade_to_helm_center_m':seg_dist(head,A,Z),'blade_to_chest_center_m':seg_dist(chest,A,Z),'hand_to_helm_center_m':(R.translation-head).length}

def midpoint(H0,H1,B):
 p0=H0.translation;p1=H1.translation;p=p0.lerp(p1,.5)
 tip=(H0@V((L,0,0))).lerp(H1@V((L,0,0)),.5)
 dx,dz=(tip-p).x,(tip-p).z
 assert dx*dx+dz*dz<=L*L+1e-8
 y=math.sqrt(max(0,L*L-dx*dx-dz*dz))
 q=H0.to_quaternion().slerp(H1.to_quaternion(),.5)
 forward=q@V((1,0,0))
 candidates=[]
 for sign in (-1,1):
  target=V((dx,sign*y,dz)).normalized()
  # Preserve smooth hand roll from original motion; rotate interpolated local sword axis
  # just enough to match the exact projected midpoint while maintaining fixed sword length.
  rot=forward.rotation_difference(target)@q
  R=F.T(p)@rot.to_matrix().to_4x4()
  c=blade_clear(B,R)
  # Prefer a natural outside-body sweep and avoid helmet/torso crossings.
  violation=max(0,.15-c['blade_to_helm_center_m'])+max(0,.15-c['blade_to_chest_center_m'])
  score=violation*100+(forward.angle(target))
  candidates.append((score,R,c,target))
 return min(candidates,key=lambda x:x[0])[1]

def bridge_pose(i,move,legs,boot):
 assert i in (256,257,258,259,292,293)
 b62=backstep_pose(62,move,legs,boot);b63=backstep_pose(63,move,legs,boot)
 # All entry bodies use the accepted retreat profile, before or on front-toe recoil.
 B=b63 if i in (257,292) else b62
 if i in (256,259):
  # Keep the published high/behind source wrist orientation AND sword endpoint in world space.
  R=move(i)['Hand.R'].copy()
 elif i==257:
  R=midpoint(move(256)['Hand.R'],b63['Hand.R'],B)
 elif i==258:
  R=midpoint(move(0)['Hand.R'],b63['Hand.R'],B)
 elif i==292:
  R=midpoint(move(259)['Hand.R'],b63['Hand.R'],B)
 else:
  R=midpoint(move(241)['Hand.R'],b62['Hand.R'],B)
 s=B['Arm.R'].translation;target=R.translation
 e,w=F.bend(s,target,V((-.69,-.84,-1)),.319,.398)
 assert (w-target).length<.0001,(i,(w-target).length,(target-s).length)
 B['Arm.R']=F.link(s,e);B['Forearm.R']=F.link(e,w);B['Hand.R']=R
 audit={'upper_arm_m':(e-s).length,'forearm_m':(target-e).length,'sword_m':(R@V((L,0,0))-target).length,
        'grip_target_error_m':(w-target).length,'clearance':blade_clear(B,R)}
 return B,audit

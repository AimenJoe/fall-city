"""Approved five-key direction; only first ground horizontal strike.
Four approved key matrices kept exact, P8 relaxed slightly. Fixed original boot
transforms; original published P0/P11/P16 untouched. Continuous articulated path.
"""
from mathutils import Vector as V
import forge as F
from first_cut_keys_v2 import pose as approved_pose,KEYS as ORIGINAL_KEYS
ARM=(.319,.405)
# P8 slight opening of elbow, body/sword orientation and visible downward composition unchanged.
KEYS=dict(ORIGINAL_KEYS)
body,hand,lrel,lpole=KEYS[8]
KEYS[8]=(body,(.63,-.20,.87,*hand[3:]),lrel,lpole)
BODY_EXTRA={
 0:(-.12,.74,-22,-46,10,2),
 1:(-.14,.72,-29,-55,8,2),
 4:(.25,.69,44,38,12,-4),
 5:(.265,.69,50,50,9,-4),
 7:(.255,.675,53,71,6,-4),
 9:(.25,.62,50,80,8,-4),
 11:(.26,.56,45,88,15,-4),
 12:(.20,.63,33,67,12,-2),
 13:(.13,.70,19,44,10,0),
 14:(.06,.75,2,17,9,1),
 15:(0,.79,-5,-7,9,1),
 16:(-.03,.80,-7,-18,9,0)
}
HAND_EXTRA={
 1:(-.45,-.43,.77,-172,15,68,-.55,-.6,-.65),
 4:(.86,-.25,1.00,3,35,78,.7,-.8,-.75),
 5:(.77,-.19,.97,20,34,78,.8,-.65,-.75),
 7:(.655,-.17,.90,54,40,70,.8,-.1,-.7),
 9:(.49,.015,.79,125,42,45,.9,.32,-.35)
}
L_EXTRA={
 1:((.34,.13,-.34),(-.45,.65,-1)),
 4:((-.12,.12,-.42),(-.5,.65,-1)),
 5:((-.07,.13,-.39),(-.4,.68,-1)),
 7:((.04,.13,-.35),(-.28,.7,-1))
}
def read(rows,t):
 return [F.herm(t,[(k[0],k[c]) for k in rows]) for c in range(1,len(rows[0]))]
def chest(body):
 x,z,turn,yaw,lean,bank=body;root=V((x,0,z))
 C=F.T(root+V((0,0,.08)))@F.X(bank)@F.Y(lean)@F.Z(yaw)
 return root,C
def _prior_authored(t,attack,legs):
 old=attack(1,t)
 if t in (0,11,16):return old
 if t in (2,3,6,10):return approved_pose(int(t),attack,legs)
 body_rows=sorted([(i,*r[0])for i,r in KEYS.items()]+[(i,*r)for i,r in BODY_EXTRA.items()])
 vals=read(body_rows,t);root,C=chest(vals);x,z,turn,yaw,lean,bank=vals
 B={'Pelvis':F.T(root)@F.Z(turn),'Chest':C,'Helm':F.at(C@V((.038,0,.583)),yaw*.28-9,lean*.44)}
 for j,s in [(-1,'R'),(1,'L')]:legs(B,j,old['Boot.'+s].copy())
 # Relaxed, low counterweight left arm. At the linked P11 leave original upper matrices intact.
 shoulder=C@V((0,.204,.313))
 if t<11:
  B0=attack(1,0);B11=attack(1,11)
  v0=B0['Hand.L'].translation-B0['Arm.L'].translation
  v11=B11['Hand.L'].translation-B11['Arm.L'].translation
  _,c10=chest(KEYS[10][0]);s10=c10@V((0,.204,.313))
  v10=B11['Hand.L'].translation+V((.045,.025,-.065))-s10
  v8=V(KEYS[8][2]);v9=v8.lerp(v10,.5)
  lrows=[(0,*v0,-.36,1,-1),(11,*v11,-1,.3,.4),(9,*v9,-.45,.8,-.75),(10,*v10,*KEYS[10][3])]
  for i,k in KEYS.items():
   if i!=10:lrows.append((i,*k[2],*k[3]))
  for i,(v,p)in L_EXTRA.items():lrows.append((i,*v,*p))
  v=read(sorted(lrows),t);target=shoulder+V(v[:3]);e,w=F.bend(shoulder,target,V(v[3:]),*ARM)
  B['Hand.L']=F.at(w,32,28,5)
 else:
  # Original left wrist recovery rhythm, elbow relaxes down then smoothly returns ready.
  os,oe,ow=(old[n].translation for n in ('Arm.L','Forearm.L','Hand.L'))
  target=shoulder+(ow-os);original_pole=(oe-os).normalized()
  mix=max(0,min(.75,1-abs(t-13.5)/3.3))
  pole=original_pole.lerp(V((-.4,.65,-1)).normalized(),mix)
  e,w=F.bend(shoulder,target,pole,*ARM)
  B['Hand.L']=old['Hand.L'].copy();B['Hand.L'].translation=w
 B['Arm.L']=F.link(shoulder,e);B['Forearm.L']=F.link(e,w)
 shoulder=C@V((0,-.204,.313))
 if t<11:
  a0=attack(1,0)['Hand.R'].translation;a11=attack(1,11)['Hand.R'].translation
  rows=[(0,*a0,-160,14,34,-.4,-.5,-1),(11,*a11,179,14,14,1,.4,0)]
  rows += [(i,*k[1])for i,k in KEYS.items()]
  rows += [(i,*k)for i,k in HAND_EXTRA.items()]
  hx,hy,hz,wy,wp,wr,px,py,pz=read(sorted(rows),t)
  target=V((hx,hy,hz));e,w=F.bend(shoulder,target,V((px,py,pz)),*ARM)
  B['Hand.R']=F.at(w,wy,wp,wr)
 else:
  # Existing coherent recovery blade path retained, except P13's small clearance
  # improvement, easing toward exact ready. Blend actual old hand position/rotation
  # for P12..14 with one centered key so there is no single-frame replacement pop.
  oldR=old['Hand.R']
  if 12<=t<=14:
   mix=max(0,1-abs(t-13.))
   target=oldR.translation.lerp(V((.47,.025,.79)),mix)
   goal=F.at(target,75,44,20)
   q=oldR.to_quaternion().slerp(goal.to_quaternion(),mix)
   desired=F.T(target)@q.to_matrix().to_4x4()
  else:
   target=oldR.translation;desired=oldR.copy()
  pole=old['Forearm.R'].translation-old['Arm.R'].translation
  e,w=F.bend(shoulder,target,pole,*ARM);B['Hand.R']=desired;B['Hand.R'].translation=w
 B['Arm.R']=F.link(shoulder,e);B['Forearm.R']=F.link(e,w)
 return B

def authored(t,attack,legs):
 """Only P9 changes. Existing active sweep and all other exact frames untouched."""
 B=_prior_authored(t,attack,legs)
 if t != 9:return B
 C=B['Chest'];old=attack(1,11)
 # Same low behind-waist wrap direction as approved P10, but the earliest
 # legal second strike starts at F0, so match its low trailing weapon target.
 s=C@V((0,-.204,.313));target=V((.25,.38,.65))
 e,w=F.bend(s,target,V((1,.4,-.1)),*ARM)
 assert (w-target).length<.001
 B['Arm.R']=F.link(s,e);B['Forearm.R']=F.link(e,w);B['Hand.R']=F.at(w,174,14,24)
 # Counterweight moves nearer the low P10 wrist; the elbow remains bent low
 # rather than jumping prematurely to the exact shared F0 high elbow.
 s=C@V((0,.204,.313));target=old['Hand.L'].translation+V((.10,.04,-.04))
 e,w=F.bend(s,target,V((-.55,.82,-.40)),*ARM)
 B['Arm.L']=F.link(s,e);B['Forearm.L']=F.link(e,w);B['Hand.L']=F.at(w,32,28,5)
 return B

"""Five authored whole-body first horizontal cut composition keys. No full strip, no other actions."""
from mathutils import Vector as V
import forge as F
ARM=(.319,.405)
# body: (center x, hip height, pelvis yaw, chest yaw, lean, bank)
# hand: (world x/depth/z, blade yaw/pitch/roll, elbow pole)
KEYS={
 2: ((-.045,.725,12,-28,7,1),(-.18,-.43,.78,-155,12,76,.92,-.6,-.5),(.18,.10,-.36),(-.3,.65,-1)),
 3: ((.225,.685,37,23,16,-3),(.915,-.32,1.02,-12,31,78,.65,-.9,-.7),(-.15,.12,-.42),(-.58,.65,-1)),
 6: ((.27,.685,54,64,7,-5),(.68,-.14,.94,38,32,78,.8,-.45,-.75),(.0,.14,-.35),(-.3,.70,-1)),
 8: ((.24,.655,52,76,5,-4),(.55,-.12,.94,68,48,62,.8,.1,-.7),(.07,.12,-.36),(-.25,.7,-1)),
10: ((.26,.585,48,84,12,-4),(.31,.25,.72,155,8,28,1,.4,-.1),None,(-.6,.85,-.55)),
}
def pose(i,old_attack,legs):
 assert i in KEYS
 old=old_attack(1,i);linked=old_attack(1,11)
 (x,z,turn,yaw,lean,bank),hand,lrel,lpole=KEYS[i]
 root=V((x,0,z));C=F.T(root+V((0,0,.08)))@F.X(bank)@F.Y(lean)@F.Z(yaw)
 B={'Pelvis':F.T(root)@F.Z(turn),'Chest':C,'Helm':F.at(C@V((.038,0,.583)),yaw*.28-9,lean*.44)}
 # Preserve every original grounded/raised foot transform; change posture above the soles.
 for j,side in [(-1,'R'),(1,'L')]:legs(B,j,old['Boot.'+side].copy())
 # Non-weapon arm relaxed low as counterweight with a down/out elbow pole;
 # P10 eases hand toward the locked linked pose, not an invented high hook.
 s=C@V((0,.204,.313))
 if lrel is None:
  end=linked['Hand.L'].translation.copy()+V((.045,.025,-.065))
 else:end=s+V(lrel)
 e,w=F.bend(s,end,V(lpole),*ARM)
 B['Arm.L']=F.link(s,e);B['Forearm.L']=F.link(e,w);B['Hand.L']=F.at(w,32,28,5)
 # Sword side. Torso/hip drive is keyed separately from hand and sword; the arm
 # genuinely bends, weapon dimensions and grip remain exactly original.
 hx,hy,hz,wy,wp,wr,px,py,pz=hand;s=C@V((0,-.204,.313));end=V((hx,hy,hz))
 e,w=F.bend(s,end,V((px,py,pz)),*ARM)
 assert (end-w).length<.001,(i,(end-w).length)
 B['Arm.R']=F.link(s,e);B['Forearm.R']=F.link(e,w);B['Hand.R']=F.at(w,wy,wp,wr)
 return B

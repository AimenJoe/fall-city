"""Run in this folder with Blender 4.3. Shares the courier and binding with forge.py."""
from pathlib import Path
source=Path('forge.py').read_text()
exec(source[:source.index('prev={}')])
# tick, torso, pelvis, weight, hips, lean, heel, arm azimuth, reach, wrist height,
# blade yaw, pitch, roll, offhand, scarf lift
ready=(0,-18,-7,-.03,.80,9,0,-28,.329,.851,-14,31,8,33,-7)
high=(10,-32,-18,-.086,.785,-15,0,-40,.244,1.67,-10,-118,5,155,-28)
rise=[
(0,51,23,.114,.62,26,33,38,.34,.76,71,24,24,140,4),
(1,30,13,.08,.531,39,33,18,.415,.649,47,34,15,158,15),
(2,13,7,.097,.554,40,38,2,.55,.641,20,34,5,170,25),
(3,8,5,.136,.661,31,42,-6,.629,.88,2,4,0,181,15),
(4,3,1,.113,.738,17,36,-9,.603,1.245,-6,-27,0,191,-2),
(6,-13,-7,.018,.805,-4,21,-18,.426,1.61,-12,-74,3,185,-33),
(8,-26,-15,-.071,.797,-14,7,-32,.264,1.695,-13,-106,4,170,-38),
high,
(12,-29,-15,-.073,.749,-6,0,-45,.38,1.446,-21,-77,14,106,-16),
(14,-21,-9,-.042,.735,12,0,-34,.44,.978,-20,-3,16,48,12),
(16,*ready[1:])]
slam=[
(0,*high[1:]),
(2,-43,-23,-.126,.729,-23,0,-68,.23,1.537,-12,-132,7,107,-21),
(3,-28,-9,-.059,.695,-15,9,-55,.25,1.562,-10,-132,5,124,-16),
(4,-8,13,.049,.726,6,30,-24,.427,1.64,-8,-109,3,149,0),
(5,17,27,.146,.682,28,43,-12,.594,1.38,-4,-66,0,171,24),
(6,34,35,.211,.583,48,56,-5,.574,.737,-2,-4,0,193,44),
(7,41,38,.238,.49,57,59,-7,.484,.461,-4,20,0,198,60),
(9,43,33,.219,.455,59,51,-12,.422,.401,-6,20,2,184,26),
(12,32,27,.166,.523,47,36,-18,.378,.484,-12,24,6,157,-19),
(15,12,9,.093,.61,30,24,-26,.327,.648,-21,33,13,103,-21),
(19,-13,-6,-.018,.781,11,4,-32,.336,.824,-19,27,12,44,12),
(23,*ready[1:])]
def follow(keys,t):
    def channel(col,time):
        return herm(time,[(row[0],row[col]) for row in keys])
    yaw,turn,x,z,lean,heel,hand,reach,height,blade,tilt,roll,back,_=[channel(i,t) for i in range(1,15)]
    root=V((x,0,z))
    C=T(root+V((0,0,.08)))@Y(lean)@Z(yaw)
    B={'Pelvis':T(root)@Z(turn),'Chest':C,'Helm':at(C@V((.038,0,.583)),yaw*.28-9,lean*.44)}
    for side,j in [('R',-1),('L',1)]:
        hip=B['Pelvis']@V((0,.105*j,0))
        pivot=V((.231,0,-.108))
        lift=heel if j<0 else 0
        foot=T((j*.466,j*.135,.108))@Z(j*12)@T(pivot)@Z(lift*.36)@Y(lift)@T(-pivot)
        knee,end=bend(hip,foot.translation,V((1,j*.56,0)),.445,.45)
        assert (end-foot.translation).length<.001,(t,side,(hip-foot.translation).length)
        B['Thigh.'+side]=link(hip,knee)
        B['Shin.'+side]=link(knee,end)
        B['Boot.'+side]=foot
        shoulder=C@V((0,j*.204,.313))
        if j<0:
            target=shoulder+Z(hand)@V((reach,0,0))
            target.z=height
            elbow,wrist=bend(shoulder,target,V((-.48,-.42,-1)),.319,.322)
            grip=at(wrist,blade,tilt,roll)
            grip.translation+=.083*(wrist-elbow).normalized()+grip.to_3x3()@V((.033,0,0))
            B['Hand.R']=grip
        else:
            target=shoulder+Z(back)@V((.484,0,-.17))
            elbow,wrist=bend(shoulder,target,V((-.42,1,-1)),.319,.322)
            B['Hand.L']=at(wrist,back,12)
        B['Arm.'+side]=link(shoulder,elbow)
        B['Forearm.'+side]=link(elbow,wrist)
    for k in (0,1):
        p=C@V((-.122,.045*k,.426))
        for i in range(8):
            lag=t-(.38*i+.36*k)*min(1,max(0,(keys[-1][0]-t)/3))
            Q=T(p)@Z(180+channel(1,lag)*.34-12*k)@Y(-channel(14,lag)+18*k+10*sin(i*.96-lag*.73))
            B[f'Ribbon{k}.{i}']=Q
            p=Q@V((.154-.02*k,0,0))
    return B
s.frame_end=41
frames=[follow(keys,t) for keys,n in [(rise,17),(slam,24)] for t in range(n)]
bind=source[source.index('    for name,P in B.items():'):source.index('for label,frame')]
exec('prev={}\nfor i,B in enumerate(frames):\n'+bind)
exec(source[source.index('def camera('):source.index('s.camera=side')])
s.camera=side;s.frame_set(4)
for name,t in [('Rise',1),('Lift contact',4),('High',11),('Slam',18),('Drop contact',24),('Brace',27),('Ready',41)]:
    s.timeline_markers.new(name,frame=t)
b.ops.wm.save_as_mainfile(filepath=str(out/'Followups.blend'),compress=True)

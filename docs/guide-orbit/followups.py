"""Run in this folder with Blender 4.3. Shares the courier and binding with forge.py."""
from pathlib import Path
source=Path('forge.py').read_text()
long_hilt=True
exec(source[:source.index('prev={}')])
added=len(parts)
# Rear wrap and pommel, rigidly bound to the sword hand.
bone='Hand.R'
band((-.181,0,0),(.025,.025),.225,hide,Y(90))
for x in (-.107,-.154,-.201,-.248):band((x,0,0),(.027,.027),.009,navy,Y(90))
ball((-.298,0,0),(.028,.037,.037),gold)
bone='Forearm.L'
lathe('Support cuff',[(.248,.055,.055),(.327,.051,.051),(.383,.045,.045)],ink)

# The original forge has already parented its meshes. Attach the new
# rear grip and support cuff to the same pose bones before animation.
for obj,name in parts[added:]:
    obj.parent=actor
    obj.parent_type='BONE'
    obj.parent_bone=name
    obj.matrix_basis=T((0,-rig.bones[name].length,0))

# tick, torso, pelvis, weight, hips, lean, heel, arm azimuth, reach, wrist height,
# blade yaw, pitch, roll, offhand, scarf lift
ready=(0,-18,-7,-.03,.80,9,0,-28,.329,.851,-14,31,8,33,-7)
high=(10,-31,-18,-.086,.785,-15,0,-40,.244,1.67,-10,-116,149,155,-28)
rise=[
(0,51,23,.114,.62,26,33,38,.34,.76,71,24,55,140,4),
(1,30,13,.08,.531,39,33,18,.415,.649,47,34,106,158,15),
(2,13,7,.097,.554,40,38,2,.55,.641,20,34,158,170,25),
(3,8,5,.136,.661,31,42,-6,.629,.88,2,4,180,181,15),
(4,3,1,.113,.738,17,36,-9,.603,1.245,-6,-27,180,191,-2),
(6,-13,-7,.018,.805,-4,21,-18,.426,1.61,-12,-72,176,185,-33),
(8,-26,-15,-.071,.797,-14,7,-32,.264,1.695,-13,-106,163,170,-38),
high,
(12,-29,-15,-.073,.749,-6,0,-45,.38,1.446,-21,-77,60,106,-16),
(14,-21,-9,-.042,.735,12,0,-34,.44,.978,-20,-3,16,48,12),
(16,*ready[1:])]
slam=[
(0,-36,-20,-.104,.774,-18,0,-45,.237,1.64,-11,-124,119,140,-26),
(2,-43,-23,-.126,.729,-23,0,-68,.23,1.537,-12,-132,42,107,-21),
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
    # Let the left hand intercept the moving grip, then lock both arms to
    # one rigid hilt. The two endings share the catch but release separately.
    linked=keys is slam
    time=t+11 if linked else t
    mix=herm(t,[(0,1),(12,1),(17,0)]) if linked else herm(t,[(0,0),(3,0),(9,1),(11,1),(16,0)])
    if mix>0:
        path=[
            (3,.99,-.21,.898),(4,.92,-.2,1.25),(6,.54,-.127,1.666),
            (8,.32,-.074,1.845),(10,.087,-.047,1.875)]
        if linked:
            path.extend([(11,-.039,-.077,1.881),(13,-.216,-.14,1.84),
                (14,-.089,-.075,1.802),(15,.53,-.038,1.71),
                (16,.977,-.04,1.39),(17,1.10,-.047,.776),
                (18,1.04,-.068,.48),(20,.976,-.081,.427),(23,.91,-.089,.523),
                (28,.597,-.184,.789)])
        else:
            path.extend([(11,.142,-.061,1.81),(12,.314,-.149,1.514),
                         (14,.643,-.235,1.016),(16,.47,-.34,.87)])
        desired=V([herm(time,[(row[0],row[k]) for row in path]) for k in (1,2,3)])
        grip.translation=grip.translation.lerp(desired,mix)
        axis=grip.to_3x3()@V((1,0,0))
        spacing=.183
        tuck=mix*max(0,min(1,(desired.z-1.05)/.54))
        B['Helm'].translation+=V((-.097,0,-.067))*tuck
        def shoulder_base(j):
            return C@V((0,j*.204,.313))+V((.155,j*.044,.090))*tuck
        # Each shoulder must reach its own handle station, even at contact.
        for _ in range(5):
            for j in [-1,1]:
                start=shoulder_base(j)
                end=grip.translation-(axis*spacing if j>0 else V())
                travel=end-start
                if travel.length>.714:grip.translation-=(travel.length-.714)*travel.normalized()
        for side,j in [('R',-1),('L',1)]:
            start=shoulder_base(j)
            free=B['Hand.'+side]
            if j<0:point=grip.translation
            else:
                catch=grip@V((-spacing,0,0))
                # The supporting hand leads with the elbow outside the helm.
                point=free.translation.lerp(catch,mix)+V((.32,.18,.08))*4*mix*(1-mix)
                # Pre-align the free glove to the catch, then turn both hands
                # with the hilt as it passes over the helmet.
                destination=grip@X(155)
                if not linked and t<9:
                    destination=at(point,-12,-112,315)
                rot=free.to_quaternion().slerp(destination.to_quaternion(),mix)
                B['Hand.L']=T(point)@rot.to_matrix().to_4x4()
            height_mix=max(0,min(1,(point.z-1.1)/.54))
            pole=V((-.42+1.43*height_mix,j*(.83+1.5*height_mix),-1))
            elbow,end=bend(start,point,pole,.319,.322+mix*.076)
            B['Hand.'+side].translation=end
            B['Arm.'+side]=link(start,elbow)
            B['Forearm.'+side]=link(elbow,end)
    for k in (0,1):
        p=C@V((-.122,.045*k,.426))
        for i in range(8):
            lag=t-(.38*i+.36*k)*min(1,max(0,(keys[-1][0]-t)/3))
            Q=T(p)@Z(180+channel(1,lag)*.34-12*k)@Y(-channel(14,lag)+18*k+10*sin(i*.96-lag*.73))
            B[f'Ribbon{k}.{i}']=Q
            p=Q@V((.154-.02*k,0,0))
    if linked:
        # Visual jump only. Compress on the last planted pose, arc through
        # five airborne samples, then plant on the existing hit frame.
        air=max(0,t*(6-t)/9)
        dz=(.19*air-.065*(1-air)) if t<6 else 0
        for name in B:
            B[name].translation.z+=dz
        for side,j in [('R',-1),('L',1)]:
            boot=B['Boot.'+side]
            boot.translation.z-=dz
            boot.translation+=air*V((.088 if j>0 else -.069,0,.29 if j>0 else .32))
            boot=boot@Y((12 if j>0 else 31)*air)
            hip=B['Pelvis']@V((0,j*.105,0))
            knee,end=bend(hip,boot.translation,V((1,j*.56,0)),.445,.45)
            assert (end-boot.translation).length<.001
            B['Thigh.'+side]=link(hip,knee)
            B['Shin.'+side]=link(knee,end)
            B['Boot.'+side]=boot
    return B
s.frame_end=41
frames=[follow(keys,t) for keys,n in [(rise,17),(slam,24)] for t in range(n)]
bind=source[source.index('    for name,P in B.items():'):source.index('for label,frame')]
exec('prev={}\nfor i,B in enumerate(frames):\n'+bind)
exec(source[source.index('def camera('):source.index('s.camera=side')])
# Close the sleeve from chest to shoulder as the collarbones rise.
for side,j in [('R',-1),('L',1)]:
    yoke=ball((0,0,0),(.096,.096,1),blue)
    yoke.name='Shoulder seam.'+side
    yoke.rotation_mode='QUATERNION'
    prev_rot=None
    for frame,B in enumerate(frames,1):
        start=B['Chest']@V((0,j*.13,.295))
        end=B['Arm.'+side].translation
        yoke.location=(start+end)*.5
        rot=(end-start).to_track_quat('Z','Y')
        if prev_rot and rot.dot(prev_rot)<0:rot.negate()
        yoke.rotation_quaternion=rot
        prev_rot=rot
        yoke.scale.z=(end-start).length*.5+.058
        for prop in ['location','rotation_quaternion','scale']:
            yoke.keyframe_insert(data_path=prop,frame=frame)
s.camera=b.data.objects['Side'];s.frame_set(4)
for name,t in [('Rise',1),('Lift contact',4),('High',11),('Slam',18),('Lift off',19),('Apex',21),('Drop contact',24),('Brace',27),('Ready',41)]:
    s.timeline_markers.new(name,frame=t)
b.ops.wm.save_as_mainfile(filepath=str(out/'Followups.blend'),compress=True)

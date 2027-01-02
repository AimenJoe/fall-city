"""Fall City one common procedural CEL skin. Skin-only; original forge/bake motions unchanged."""
import math
from mathutils import Vector as V
import forge as F
from scarf import flutter
def apply_skin():
    # Material-only choices on original body meshes. The sword uses its original materials.
    brass=F.mat('Courier subdued buckles','30271f 67513b a08355 c8a976')
    cloth=F.mat('Courier navy canvas','101929 26364a 41516a 64738a')
    clothdeep=F.mat('Courier dark canvas','101827 253447 39495f 576880')
    lining=F.mat('Courier canvas wraps','172235 2c3b50 44576d 63758b')
    leather=F.mat('Courier leather','271f20 49382e 73543e 9b7a57')
    glove=F.mat('Courier gloves','171b25 282d39 3c4553 566070')
    glass=F.mat('Courier dark visor','13151c 24232c 3c414d 535965')
    collar=[];changes=[]
    for obj,bone in F.parts:
        if obj in F.weapon or obj.name.startswith('Scarf') or not obj.data.materials:continue
        name=obj.name.split('.')[0]; m=obj.data.materials[0]; sx=sy=sz=1.; pivot=V((0,0,0));dest=m
        if bone=='Helm':
            # The lowest mask/neck junction is fixed; shrink full helmet around it.
            sx=sy=sz=.83;pivot=V((0,0,-.185))
            if m==F.gold:dest=brass
            if m==F.ink:dest=glass
            # Keep light and original ivory enamel.
        elif bone=='Chest':
            if m==F.red:
                collar.append(obj);sx=sy=.82;sz=.77;pivot=V((0,0,.41))
            else:
                sx,sy=.91,.86
                if m==F.gold:dest=leather
                elif m==F.hide:dest=leather
                elif m==F.navy:dest=clothdeep
                elif m==F.blue:dest=cloth
                # Reduce the segmented chest pocket/strip protrusion, not the diagonally arranged harness.
                if name=='Panel' and m in (F.navy,F.gold):sy*=.84
        elif bone=='Pelvis':
            sx,sy=.91,.86
            if name in ('Storm flap','Piping'):
                sx=.46;sy=.78;sz=.65;dest=clothdeep
            elif m==F.gold:
                # Original belts and hardware read as dark leather rather than gilded armor.
                dest=brass if name=='Panel' else leather
            elif m==F.hide:dest=leather
            elif m in (F.navy,F.blue):dest=clothdeep
        elif bone.startswith('Thigh.'):
            sx=sy=.84
            dest=clothdeep if m in (F.navy,F.blue,F.gold) else leather
        elif bone.startswith('Shin.'):
            sx,sy=.79,.82
            if name in ('Wraps','Gaiter') or m in (F.ivory,F.gold,F.blue,F.navy):dest=lining if name=='Wraps' else clothdeep
            elif m==F.hide:dest=leather
        elif bone.startswith('Arm.'):
            sx=sy=.81
            if name=='Shoulder cap' or (name=='Band' and m==F.gold):sx=sy=.68
            dest=cloth if m in (F.blue,F.ivory) else clothdeep
        elif bone.startswith('Forearm.'):
            sx,sy=.77,.79
            if name=='Vambrace':dest=clothdeep
            elif m==F.gold:dest=leather
            elif m in (F.hide,F.navy,F.ink):dest=glove
        elif bone.startswith('Hand.'):
            # Never change the authored hand or sword grip dimensions.
            dest=leather if m in (F.hide,F.gold) else glove
        elif bone.startswith('Boot.'):
            sx,sy=.79,.77;sz=1.
            # Sole height and physical ground anchor unchanged.
            dest=leather if m in (F.gold,F.hide) else F.ink
        for v in obj.data.vertices:
            q=v.co-pivot;v.co=pivot+V((q.x*sx,q.y*sy,q.z*sz))
        obj.data.materials[0]=dest
        changes.append({'object':obj.name,'bone':bone,'xyz':[sx,sy,sz],'pivot':list(pivot),'material_before':m.name,'after':dest.name})
    for side in 'RL':
        o=F.b.data.objects.get('Seam'+side)
        if o:o.scale.x=.82;o.scale.y=.82
    return collar,changes
def gear_visibility(collar,has_weapon):
    # Weapon may be stowed or drawn by original carry; ownership visibility is separate.
    for obj in F.weapon+collar:obj.hide_render=not has_weapon
def neutral_idle(i,legs,boot):
    """Only pre-weapon relaxed idle, from original idle cadence/breathing phase.
    Original bone lengths and planted boot/position functions; do not modify attacks."""
    phase=(i if i<8 else i-109)*math.tau/64
    wave=math.sin(phase*2)
    r=V((-.01,0,.963+.004*wave))
    lean=2+.8*wave;yaw=-8+1.2*wave
    C=F.T(r+V((0,0,.08)))@F.Y(lean)@F.Z(yaw)
    B={'Chest':C,'Pelvis':F.T(r)@F.Z(-4),'Helm':F.at(C@V((.038,0,.583)),yaw*.28-9,lean*.44)}
    for j,side,x in [(-1,'R',-.07),(1,'L',.08)]:
        legs(B,j,boot(j,x))
        shoulder=C@V((0,j*.204,.313))
        target=shoulder+V((.025+(.015*wave*j),j*.04,-.683))
        elbow,wrist=F.bend(shoulder,target,V((-.69,j*.84,-1)),.319,.398)
        B['Arm.'+side]=F.link(shoulder,elbow);B['Forearm.'+side]=F.link(elbow,wrist)
        B['Hand.'+side]=F.at(wrist,-14 if j<0 else 33,80 if j<0 else -78,8)
    flutter(B,2*phase,11+5*wave,32)
    return B

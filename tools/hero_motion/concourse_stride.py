"""CEL_OUT=/tmp/promenade blender -b -t 4 -P concourse_stride.py -- gait-anchors
Then CEL_OUT=/tmp/promenade python3 concourse_stride.py (Pillow, numpy).
The promenade owns this one unarmed page. Never rewrite the shared sheets.
"""
import os, sys, runpy, math
from pathlib import Path
from math import cos, sin, tau

base = Path(__file__).resolve().parent
out = Path(os.environ["CEL_OUT"])
sys.path.insert(0, str(base / "rig"))


# Partial bakes preserve unrelated indexed cells verbatim.
cells = [int(i) for i in os.getenv("CEL_SLOTS","").split(",") if i] or range(92)

def pack():
    from PIL import Image
    from outline import silhouette
    import numpy as np
    assets = base.parents[1] / "assets/hook"
    ref = Image.open(assets / "gait.png")
    lut = Image.frombytes("P", (256, 1), bytes(range(256)))
    lut.putpalette(ref.getpalette())
    lut.info.update(ref.info)
    def weight(x):
        a = x.astype("f4")
        a[:, :3] *= a[:, 3:] / 255
        return a
    palette = weight(np.asarray(lut.convert("RGBA"))[0])
    page = Image.new("P", (3264, 1152))
    page.putpalette(ref.getpalette())
    if len(cells) != 92:
        page.paste(Image.open(assets / "promenade.png"), (0,0))
    for n in cells:
        im = Image.open(out / f"gait{32+n:03}.png").convert("RGBA")
        im = silhouette(im.resize((192,192), Image.Resampling.LANCZOS))
        unique, inv = np.unique(np.asarray(im).reshape(-1, 4), axis=0, return_inverse=True)
        nearest = ((weight(unique)[:,None] - palette)**2).sum(2).argmin(1)
        page.paste(Image.fromarray(nearest[inv].reshape(192,192).astype("uint8")),
                   (n%17*192, n//17*192))
    page.save(assets / "promenade.png", transparency=ref.info["transparency"], optimize=True)


if "gait-anchors" not in sys.argv:
    pack()
    sys.exit()

rig = runpy.run_path(str(base/"cel_skin_full_bake.py"), run_name="__main__")
from forge import V,T,Y,Z,at,bend,link
from moves import flutter
boot, legs = rig["boot"], rig["legs"]


def flight(n):
    # Each tread spans six samples. In the moving root's coordinates the
    # planted ankle travels exactly 22 across and 12 down (up on return).
    facing = 1 if n < 80 else -1
    phase = tau * ((n-68)%12) / 12
    soles,hands = {},{}
    for j in (-1, 1):
        f = ((n-68) + (6 if j<0 else 0)) % 12
        u = f / 6
        if f <= 6:
            x = (.5-u)*22
            z = -facing*(.5-u)*12
        else:
            t = u-1
            blend = t*t*(3-2*t)
            x = (-.5-t+2*blend)*22
            z = facing*(.5+t-2*blend)*12 + sin(math.pi*t)*(13 if facing>0 else 16)
        soles[j] = boot(j,x/47.04,z/47.04)
        arm = -j*cos(phase-.25)
        hands[j] = (.045+.342*arm,-.573+.077*arm+.046*arm**2)
    z = .856 - .019*cos(2*phase)
    return skeleton(z, 6 if facing>0 else 13, -8+11*cos(phase),-10*cos(phase),phase,soles,hands,False)


def pose(n):
    if n >= 68:
        return flight(n)
    # 24 walking and 32 running samples. Heel and toe roll about fixed
    # contacts. The rear foot folds, passes under the hip, then opens.
    run = n >= 24
    settle = n >= 56
    phase = tau * ((n-24)/32 if run else n/24)
    launch = n>=64
    if launch:
        k = (n-63)/4
        z = .963-.069*k
        yaw, hip, lean = -8-12*k, -4+14*k, 2+8*k
    elif settle:
        # First four absorb forward momentum, last four turn across the lens.
        k = (n-56)%4 / 3
        turn = n >= 60
        z = .876 + .087*k if not turn else .897 - .034*sin(math.pi*k)
        lean = -5 + 7*k if not turn else 2
        yaw = -9 if not turn else -18 - 68*k
        hip = -6 if not turn else yaw*.72
    else:
        z = .964-.034*cos(phase*2-.56) if not run else .877-.052*cos(phase*2-1.12)
        lean = (2 if not run else 16) + (1.1 if not run else 2)*sin(phase*2)
        yaw = -7 + (18 if not run else 19)*cos(phase-.4)
        hip = -(15 if not run else 15)*cos(phase)
    soles,hands = {},{}
    for j,side in [(-1,"R"),(1,"L")]:
        if launch:
            shoe = boot(j,.08-.32*k,0,18*k) if j>0 else boot(j,-.07+.36*k,.08*sin(math.pi*k*.84),10-13*k)
            dx,dz=.025+j*.25*k,-.68+.18*k
        elif settle:
            shoe = boot(j,j*(.31-.235*k if not turn else .22-.14*k))
            dx, dz = .025-j*(1-k)*.18, -.61-.07*k
        else:
            f = ((n-24 if run else n) + ((16 if run else 12) if j<0 else 0)) % (32 if run else 24)
            if run:
                x,h,p = (.36-f*120/42/32,0,[-10,-4,0,0,0,0,5,16,32,51][f]) if f<10 else [
                    (-.52,.058,61),(-.58,.13,71),(-.6,.215,79),(-.58,.29,85),
                    (-.52,.35,88),(-.44,.385,86),(-.34,.395,81),(-.23,.392,74),
                    (-.106,.379,65),(.02,.354,55),(.135,.33,45),(.234,.30,35),
                    (.32,.27,26),(.39,.236,18),(.45,.202,11),(.49,.17,4),
                    (.515,.14,-3),(.52,.112,-8),(.51,.084,-12),(.484,.055,-14),
                    (.45,.03,-14),(.409,.011,-13)][f-10]
            else:
                x,h,p = (.355-f*60/42/24,0,[-8,-4,0,0,0,0,0,0,0,2,6,13,23,32][f]) if f<14 else [
                    (-.38,.046,36),(-.29,.092,38),(-.18,.138,34),(-.056,.157,26),
                    (.065,.147,17),(.16,.097,10),(.275,.077,1),(.36,.054,-7),
                    (.404,.032,-11),(.398,.013,-11)][f-14]
            shoe = boot(j,x,h,p)
            arm = -j*cos(phase-(.38 if run else .18))
            dx = (.045+.441*arm) if not run else (.094+.449*arm)
            dz = (-.676+.148*arm**2+.063*arm) if not run else (-.51+.157*arm+.082*arm**2)
        hands[j] = dx,dz
        soles[j] = shoe
    return skeleton(z,lean,yaw,hip,phase,soles,hands,settle)


def skeleton(z,lean,yaw,hip,phase,soles,hands,settle):
    root = V((-.015,0,z))
    C = T(root+V((0,0,.08))) @ Y(lean) @ Z(yaw)
    B = {"Pelvis":T(root)@Z(hip), "Chest":C,
         "Helm":at(C@V((.038,0,.583)),yaw if settle else -9+yaw*.22,lean*.41)}
    # Keep the hips as high as the shorter reach allows without stretching a leg.
    for j,shoe in soles.items():
        offset = shoe.translation - B["Pelvis"] @ V((0,j*.105,0))
        dz = offset.z + math.sqrt(.893**2 - offset.x**2 - offset.y**2)
        if dz < 0:
            for matrix in B.values():
                matrix.translation.z += dz
    C = B["Chest"]
    for j,side in [(-1,"R"),(1,"L")]:
        dx,dz = hands[j]
        legs(B,j,soles[j])
        a=C@V((0,j*.204,.313))
        b,c=bend(a,a+V((dx,j*.088,dz)),V((-1,j*.4,-.52)),.319,.398)
        B['Arm.'+side], B['Forearm.'+side] = link(a,b),link(b,c)
        B['Hand.'+side]=at(c,-14 if j<0 else 33,76 if j<0 else -76,8)
    flutter(B,phase,8,26)
    return B


# Keep the near cuff legible over the dark coat without a screen-space glow.
import forge
cuff=forge.mat("Sunlit leather","4f392a 92613c c58c52 efcb80")
canvas=forge.mat("Daylight twill","27394d 45617b 6888a0 a4b3bb")
glove=forge.mat("Oiled hide","46342d 845b3b bd8b52 deb771")
shadow=forge.mat("Away from light","101829 1c283d 31435a 4a5e79")
original = [(ob, ob.data.materials[0]) for ob,bone in forge.parts if ob.data.materials]
for ob,bone in forge.parts:
    if bone in ("Arm.R","Thigh.R","Shin.R") and ob.name.startswith(("Breeches","Wraps","Sleeve","Shoulder cap")):
        ob.data.materials[0]=canvas
    if bone in ("Arm.L","Thigh.L","Shin.L") and ob.name.startswith(("Breeches","Wraps","Sleeve","Shoulder cap")):
        ob.data.materials[0]=shadow
    if bone=="Hand.R" or (bone=="Boot.R" and ob.name.startswith("Boot")):
        ob.data.materials[0]=glove
    if bone=="Forearm.R" and ob.name.startswith("Vambrace"):
        ob.data.materials[0]=cuff
for obj in rig["weapon"]:
    obj.hide_render=True
legacy=forge.mat("Idle leather","382a26 614631 95694a be965b")
palette = [(ob, old, ob.data.materials[0]) for ob,old in original if ob.data.materials[0]!=old]
for i in cells:
    # The existing launch, turn and stop poses share the neutral idle colours.
    for ob,old,new in palette:
        ob.data.materials[0] = (legacy if ob.name.startswith("Vambrace") else old) if 56 <= i < 68 else new
    bones = pose(i)
    rig["render"](bones,"gait",32+i)

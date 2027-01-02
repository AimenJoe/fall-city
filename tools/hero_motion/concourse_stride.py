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
    page = Image.new("P", (3264, 768))
    page.putpalette(ref.getpalette())
    for n in range(68):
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


def pose(n):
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
        z = .942-.046*cos(phase*2-.28) if not run else .877-.052*cos(phase*2-1.12)
        lean = (4 if not run else 16) + (1.1 if not run else 2)*sin(phase*2)
        yaw = -7 + (13 if not run else 19)*cos(phase-.4)
        hip = -(11 if not run else 15)*cos(phase)
    root = V((-.015,0,z))
    C = T(root+V((0,0,.08))) @ Y(lean) @ Z(yaw)
    B = {"Pelvis":T(root)@Z(hip), "Chest":C,
         "Helm":at(C@V((.038,0,.583)),yaw if settle else -9+yaw*.22,lean*.41)}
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
                    (-.42,.034,39),(-.36,.071,42),(-.25,.10,38),(-.12,.115,31),
                    (.018,.112,21),(.16,.097,10),(.275,.077,1),(.36,.054,-7),
                    (.404,.032,-11),(.398,.013,-11)][f-14]
            shoe = boot(j,x,h,p)
            arm = -j*cos(phase-.38)
            dx = (.043+.323*arm) if not run else (.094+.407*arm)
            dz = (-.66+.092*arm**2) if not run else (-.49+.175*arm+.097*arm**2)
        legs(B,j,shoe)
        a=C@V((0,j*.204,.313))
        b,c=bend(a,a+V((dx,j*.088,dz)),V((-1,j*.4,-.52)),.319,.398)
        B['Arm.'+side], B['Forearm.'+side] = link(a,b),link(b,c)
        B['Hand.'+side]=at(c,-14 if j<0 else 33,76 if j<0 else -76,8)
    flutter(B,phase,8,26)
    return B


# Keep the near cuff legible over the dark coat without a screen-space glow.
import forge
cuff=forge.mat("Sunlit leather","382a26 614631 95694a be965b")
for ob,bone in forge.parts:
    if bone=="Forearm.R" and ob.name.startswith("Vambrace"):
        ob.data.materials[0]=cuff
for obj in rig["weapon"]:
    obj.hide_render=True
frames=[pose(i) for i in range(68)]
for i, bones in enumerate(frames):
    rig["render"](bones,"gait",32+i)
